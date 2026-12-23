//! Une vraie radio, captée en direct : un fil télécharge et décode, le jeu puise dans la réserve.
//!
//! Chaque joueur se branche lui-même sur la station ; rien ne passe par l'hôte. Lâcher la `Radio` coupe tout.

use std::collections::VecDeque;
use std::io::{self, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use bytes::{Buf, Bytes};
use reqwest::Response;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSourceStream, ReadOnlySource};
use symphonia::core::meta::MetadataOptions;
use tokio::runtime::Runtime;
use tokio::time::timeout;

/// Secondes d'avance avant de se faire entendre, et réserve à ne pas dépasser.
const AHEAD: f32 = 1.5;
const FULL: f32 = 6.0;
/// Une station muette aussi longtemps ne reviendra pas.
const PATIENCE: Duration = Duration::from_secs(12);
/// Paquets illisibles à la suite, deux secondes et demie environ, avant de lâcher une station : elle émet autre chose.
const GARBLED: u32 = 100;

/// Ce que le fil et le jeu se partagent.
#[derive(Default)]
struct Tank {
    /// Une seule voie : le son sort d'un petit poste, quelque part sur l'île.
    sound: Mutex<VecDeque<f32>>,
    /// Échantillons par seconde ; zéro tant que rien n'est arrivé.
    rate: AtomicU32,
    quit: AtomicBool,
    lost: AtomicBool,
}

/// Le poste allumé. S'éteint quand on le lâche.
pub struct Radio {
    tank: Arc<Tank>,
}

/// Le robinet : ce qui en sort, dans l'ordre. Du silence quand la réserve est vide.
#[derive(Clone)]
pub struct Tap {
    tank: Arc<Tank>,
    /// Pris d'un coup dans la réserve, pour ne pas la verrouiller à chaque échantillon.
    glass: Vec<f32>,
    at: usize,
    /// À sec : on attend d'avoir un peu d'avance avant de reprendre.
    dry: bool,
}

impl Radio {
    /// Se branche sur un flux MP3. Rend la main tout de suite.
    pub fn listen(url: &str) -> Self {
        Self::open(url.into(), true)
    }

    fn open(url: String, https: bool) -> Self {
        let tank = Arc::new(Tank::default());
        let mine = tank.clone();
        let body = move || {
            // Un flux abîmé qui fait trébucher le décodeur ne coupe que la radio.
            let done = catch_unwind(AssertUnwindSafe(|| receive(&url, https, &mine)));
            if let Err(e) = done.unwrap_or_else(|_| Err(anyhow::anyhow!("le décodeur a trébuché")))
                && !mine.quit.load(Ordering::Relaxed)
            {
                tracing::warn!("radio : {e:#}");
            }
            mine.lost.store(true, Ordering::Relaxed);
        };
        if let Err(e) = std::thread::Builder::new().name("radio".into()).spawn(body) {
            tracing::warn!("radio : {e}");
            tank.lost.store(true, Ordering::Relaxed);
        }
        Self { tank }
    }

    /// Prête à se faire entendre : sa cadence, en échantillons par seconde.
    pub fn ready(&self) -> Option<u32> {
        let rate = self.tank.rate.load(Ordering::Relaxed);
        let ahead = self.tank.sound.lock().map_or(0, |s| s.len());
        (rate > 0 && ahead as f32 > rate as f32 * AHEAD).then_some(rate)
    }

    /// Pas de réseau, ou la station s'est tue.
    pub fn lost(&self) -> bool {
        self.tank.lost.load(Ordering::Relaxed)
    }

    pub fn tap(&self) -> Tap {
        Tap { tank: self.tank.clone(), glass: vec![], at: 0, dry: false }
    }
}

impl Drop for Radio {
    fn drop(&mut self) {
        self.tank.quit.store(true, Ordering::Relaxed);
    }
}

impl Iterator for Tap {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.at >= self.glass.len() {
            if self.tank.quit.load(Ordering::Relaxed) {
                return None;
            }
            self.fill();
        }
        self.at += 1;
        Some(self.glass[self.at - 1])
    }
}

impl Tap {
    fn fill(&mut self) {
        const GLASS: usize = 1024;
        /// La réserve est prise à l'instant même : un souffle trop court pour s'entendre, et l'on y retourne.
        const BLINK: usize = 32;
        self.glass.clear();
        self.at = 0;
        // Jamais d'attente ici : c'est le fil du son qui parle.
        if let Ok(mut s) = self.tank.sound.try_lock() {
            let enough = self.tank.rate.load(Ordering::Relaxed) as f32 * AHEAD;
            self.dry = s.len() < if self.dry { enough as usize } else { GLASS };
            if self.dry {
                self.glass.resize(GLASS, 0.0);
            } else {
                self.glass.extend(s.drain(..GLASS));
            }
        } else {
            self.glass.resize(BLINK, 0.0);
        }
    }
}

/// Le flux de la station, lu comme un fichier sans fin.
struct Stream {
    rt: Runtime,
    // `Response` ne se partage pas entre fils ; ici, personne n'essaie.
    answer: Mutex<Response>,
    rest: Bytes,
    tank: Arc<Tank>,
}

impl Read for Stream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.rest.is_empty() {
            if self.tank.quit.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            let answer = self.answer.get_mut().map_err(|_| io::Error::other("flux abandonné"))?;
            match self.rt.block_on(async { timeout(PATIENCE, answer.chunk()).await }) {
                Ok(Ok(Some(bytes))) => self.rest = bytes,
                Ok(Ok(None)) => return Ok(0),
                Ok(Err(e)) => return Err(io::Error::other(e)),
                Err(_) => return Err(io::ErrorKind::TimedOut.into()),
            }
        }
        let n = out.len().min(self.rest.len());
        out[..n].copy_from_slice(&self.rest[..n]);
        self.rest.advance(n);
        Ok(n)
    }
}

fn receive(url: &str, https: bool, tank: &Arc<Tank>) -> Result<()> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let answer =
        rt.block_on(async { anyhow::Ok(crate::update::client("game-radio", https)?.get(url).send().await?.error_for_status()?) })?;
    let stream = Stream { rt, answer: Mutex::new(answer), rest: Bytes::new(), tank: tank.clone() };
    decode(MediaSourceStream::new(Box::new(ReadOnlySource::new(stream)), Default::default()), tank)
}

/// Décode au fil de l'eau, sans prendre trop d'avance sur ce qui s'écoute.
fn decode(stream: MediaSourceStream, tank: &Tank) -> Result<()> {
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), MetadataOptions::default())?;
    let track = format.default_track(TrackType::Audio).context("aucune piste")?;
    let (id, params) = (track.id, track.codec_params.as_ref().and_then(|p| p.audio()).context("piste inconnue")?);
    let mut decoder = symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())?;
    let mut both: Vec<f32> = vec![];
    let mut garbled = 0;
    while let Some(packet) = format.next_packet()? {
        if packet.track_id != id {
            continue;
        }
        let heard = match decoder.decode(&packet) {
            Ok(h) => h,
            // Un paquet abîmé en route : un petit trou dans la musique, rien de plus. Trop à la suite, et c'est la fin.
            Err(e @ (Error::DecodeError(_) | Error::IoError(_))) => {
                garbled += 1;
                if garbled > GARBLED {
                    bail!("rien de lisible : {e}");
                }
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        garbled = 0;
        let (rate, voices) = (heard.spec().rate(), heard.spec().channels().count().max(1));
        ensure!((8_000..=192_000).contains(&rate), "cadence de {rate}");
        both.clear();
        heard.copy_to_vec_interleaved(&mut both);
        tank.rate.store(rate, Ordering::Relaxed);
        loop {
            if tank.quit.load(Ordering::Relaxed) {
                return Ok(());
            }
            let Ok(mut sound) = tank.sound.lock() else { return Ok(()) };
            if (sound.len() as f32) < rate as f32 * FULL {
                sound.extend(both.chunks_exact(voices).map(|v| v.iter().sum::<f32>() / voices as f32));
                break;
            }
            drop(sound);
            std::thread::sleep(Duration::from_millis(60));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use std::net::TcpListener;
    use std::time::Instant;

    /// Une note de 440 Hz, deux secondes, faite pour cet essai.
    const NOTE: &[u8] = include_bytes!("../tests/la.mp3");

    /// Une station de poche : le même morceau, encore et encore.
    fn station(times: usize) -> String {
        sends(NOTE.repeat(times), vec![])
    }

    /// Envoie ceci, puis cela sans fin tant que l'on écoute.
    fn sends(first: Vec<u8>, then: Vec<u8>) -> String {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/la.mp3", door.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut guest, _) = door.accept().unwrap();
            let mut asked = [0; 2048];
            let _ = guest.read(&mut asked);
            let _ = guest.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nConnection: close\r\n\r\n");
            let mut heard = guest.write_all(&first).is_ok();
            while heard && !then.is_empty() {
                heard = guest.write_all(&then).is_ok();
            }
        });
        url
    }

    fn wait(what: impl Fn() -> bool) -> bool {
        let since = Instant::now();
        while !what() {
            if since.elapsed() > Duration::from_secs(10) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        true
    }

    #[test]
    fn a_station_is_heard() {
        let radio = Radio::open(station(3), false);
        assert!(wait(|| radio.ready().is_some()), "rien n'est arrivé");
        let rate = radio.ready().unwrap() as usize;
        let heard: Vec<f32> = radio.tap().take(rate).collect();
        // Un la passe par zéro 880 fois par seconde.
        let turns = heard.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        assert!((840..920).contains(&turns), "{turns} passages par zéro");
        assert!(heard.iter().any(|v| v.abs() > 0.1));
    }

    #[test]
    fn silence_when_dry_and_the_end_when_dropped() {
        let radio = Radio::open(station(1), false);
        assert!(wait(|| radio.lost()), "la station de poche s'arrête au bout");
        let mut tap = radio.tap();
        let heard: Vec<f32> = tap.by_ref().take(200_000).collect();
        assert_eq!(heard.len(), 200_000);
        assert!(heard[190_000..].iter().all(|v| *v == 0.0));
        drop(radio);
        assert!(tap.by_ref().take(5000).count() < 5000, "le robinet se ferme avec le poste");
    }

    /// La station passe en mono au milieu d'une chanson, ce que le décodeur ne sait pas suivre : on raccroche, au lieu
    /// d'attendre en silence pour toujours.
    #[test]
    fn a_station_that_changes_its_ways_is_dropped() {
        let mut mono = NOTE.repeat(4);
        for k in 0..mono.len() - 4 {
            if mono[k] == 0xff && mono[k + 1] == 0xfb && mono[k + 3] == 0x64 {
                mono[k + 3] |= 0xc0;
            }
        }
        let radio = Radio::open(sends(NOTE.to_vec(), mono), false);
        assert!(wait(|| radio.lost()), "elle parle encore, mais plus personne ne la comprend");
        let heard = radio.tank.sound.lock().unwrap().len();
        assert!((40_000..200_000).contains(&heard), "{heard}");
    }

    #[test]
    fn nobody_answers() {
        // Une porte que personne n'ouvre, et une page qui n'est pas de la musique.
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", door.local_addr().unwrap());
        drop(door);
        let radio = Radio::open(url, false);
        assert!(wait(|| radio.lost()) && radio.ready().is_none());
        let junk = MediaSourceStream::new(Box::new(Cursor::new(b"<html>".repeat(500))), Default::default());
        assert!(decode(junk, &Tank::default()).is_err());
    }

    /// La vraie, sur Internet : `cargo test -p net radio -- --ignored --nocapture`.
    #[test]
    #[ignore = "a besoin d'Internet"]
    fn every_real_station_answers() {
        for s in &game::STATIONS {
            let radio = Radio::listen(s.url);
            assert!(wait(|| radio.ready().is_some()), "{} ne répond pas", s.name);
            let rate = radio.ready().unwrap();
            let heard: Vec<f32> = radio.tap().take(rate as usize).collect();
            let loud = (heard.iter().map(|v| v * v).sum::<f32>() / heard.len() as f32).sqrt();
            println!("{} : {rate} par seconde, force {loud:.3}", s.name);
        }
    }
}
