//! De la musique que l'on décode au fil de l'eau : le flux d'une station, ou un fichier de l'ordinateur.
//!
//! Un fichier vient de n'importe où et peut être n'importe quoi. Rien n'est réservé sur sa parole, une lecture qui ne donne
//! aucun son s'arrête, et tout cela vit hors du fil du jeu.

use std::collections::VecDeque;
use std::fs::{File, symlink_metadata};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use anyhow::{Context, Result, bail, ensure};
use game::{talk::tidy_line, tidy_title};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::{MetadataOptions, StandardTag};

/// Les fichiers que l'on propose dans la liste.
pub const PLAYABLE: [&str; 6] = ["mp3", "wav", "flac", "ogg", "oga", "m4a"];

/// Paquets illisibles à la suite, deux secondes et demie environ, avant de renoncer : c'est autre chose que de la musique.
const GARBLED: u32 = 100;
/// Paquets sans aucun son à la suite. Un fichier peut en annoncer des milliards qui ne pèsent rien.
const BLANK: u32 = 20_000;
/// Au-delà, ce n'est plus un morceau.
const HUGE: u64 = 1 << 30;
/// Octets lus sans en tirer un seul son : de quoi passer une très belle pochette.
const PREAMBLE: u64 = 32 << 20;
/// Secondes décodées d'avance, pour savoir si c'est vraiment de la musique, et les paquets que l'on y pardonne.
const TASTE: f32 = 0.5;
const SPOILT: u32 = 4;

/// Un décodeur et son flux.
pub(crate) struct Reel {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    both: Vec<f32>,
    /// Paquets illisibles depuis le début.
    spoilt: u32,
}

impl Reel {
    pub fn open(stream: MediaSourceStream<'static>, kind: &str) -> Result<Self> {
        let mut hint = Hint::new();
        hint.with_extension(kind);
        let format = symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), MetadataOptions::default())?;
        let track = format.default_track(TrackType::Audio).context("aucune piste")?;
        let (id, params) = (track.id, track.codec_params.as_ref().and_then(|p| p.audio()).context("piste inconnue")?);
        let decoder = symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())?;
        Ok(Self { format, decoder, track: id, both: vec![], spoilt: 0 })
    }

    /// Ajoute la suite à `out`, sur une seule voie, et dit sa cadence. `None` : c'est fini.
    pub fn more(&mut self, out: &mut Vec<f32>) -> Result<Option<u32>> {
        let (mut garbled, mut blank) = (0, 0);
        while let Some(packet) = self.format.next_packet()? {
            blank += 1;
            ensure!(blank < BLANK, "aucun son");
            if packet.track_id != self.track {
                continue;
            }
            let heard = match self.decoder.decode(&packet) {
                Ok(h) => h,
                // Un paquet abîmé en route : un petit trou dans la musique, rien de plus. Trop à la suite, et c'est la fin.
                Err(e @ (Error::DecodeError(_) | Error::IoError(_))) => {
                    (garbled, self.spoilt) = (garbled + 1, self.spoilt.saturating_add(1));
                    if garbled > GARBLED {
                        bail!("rien de lisible : {e}");
                    }
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            let (rate, voices) = (heard.spec().rate(), heard.spec().channels().count().max(1));
            ensure!((8_000..=192_000).contains(&rate), "cadence de {rate}");
            self.both.clear();
            heard.copy_to_vec_interleaved(&mut self.both);
            if self.both.is_empty() {
                continue;
            }
            // Un fichier peut contenir des nombres qui n'en sont pas, ou de quoi crever un tympan.
            let tame = |v: f32| if v.is_finite() { v.clamp(-2.0, 2.0) } else { 0.0 };
            out.extend(self.both.chunks_exact(voices).map(|v| tame(v.iter().sum::<f32>() / voices as f32)));
            return Ok(Some(rate));
        }
        Ok(None)
    }

    /// Le titre écrit dans les étiquettes : le plus complet, car les vieilles étiquettes coupent à trente lettres.
    fn title(&mut self) -> Option<String> {
        let mut log = self.format.metadata();
        let mut best = String::new();
        loop {
            let tags = log.current().into_iter().flat_map(|r| r.media.tags.iter().chain(r.per_track.iter().flat_map(|t| &t.metadata.tags)));
            for tag in tags {
                if let Some(StandardTag::TrackTitle(t)) = &tag.std {
                    let t = tidy_line(t);
                    best = if t.len() > best.len() { t } else { best };
                }
            }
            if log.pop().is_none() {
                return (!best.is_empty()).then_some(best);
            }
        }
    }
}

/// Le fichier, avec ce qu'il lui reste à lire avant de donner un son. Rend une erreur dès que l'on n'en veut plus.
struct Shelf {
    file: File,
    long: u64,
    left: Arc<AtomicU64>,
    quit: Arc<AtomicBool>,
}

impl Read for Shelf {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let left = self.left.load(Ordering::Relaxed);
        if self.quit.load(Ordering::Relaxed) || left == 0 {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        let n = self.file.read(out)?;
        self.left.store(left.saturating_sub(n as u64), Ordering::Relaxed);
        Ok(n)
    }
}

impl Seek for Shelf {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to)
    }
}

impl MediaSource for Shelf {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.long)
    }
}

/// Pourquoi un fichier ne passera pas. Ne dit jamais où il est.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unread {
    /// Un dossier, un lien, ou plus rien à cet endroit.
    Missing,
    Huge,
    /// Pas de la musique, ou pas d'une sorte que l'on sait lire.
    Garbled,
}

/// Un morceau posé sur la platine, dont on a déjà entendu le début : c'est bien de la musique.
pub struct Song {
    reel: Reel,
    title: String,
    left: Arc<AtomicU64>,
    taste: VecDeque<(u32, Vec<f32>)>,
}

impl Song {
    /// Peut prendre du temps, et trébucher sur un fichier tordu : jamais dans le fil du jeu. `quit` arrête tout, à tout moment.
    pub fn open(path: &Path, quit: Arc<AtomicBool>) -> Result<Self, Unread> {
        // Sans suivre les liens : ce que l'on a choisi, et rien d'autre.
        let known = symlink_metadata(path).map_err(|_| Unread::Missing)?;
        if !known.is_file() {
            return Err(Unread::Missing);
        }
        if known.len() > HUGE {
            return Err(Unread::Huge);
        }
        let file = File::open(path).map_err(|_| Unread::Missing)?;
        let left = Arc::new(AtomicU64::new(PREAMBLE));
        let shelf = Shelf { file, long: known.len(), left: left.clone(), quit };
        let kind = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
        let (mut reel, taste) = taste(shelf, &kind).map_err(|e| {
            tracing::debug!("morceau illisible : {e:#}");
            Unread::Garbled
        })?;
        let name = || path.file_stem().map(|n| n.to_string_lossy().into_owned());
        let title = tidy_title(&reel.title().or_else(name).unwrap_or_default());
        Ok(Self { reel, title, left, taste })
    }

    /// Celui des étiquettes, sinon le nom du fichier. Déjà rangé.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Ajoute la suite à `out`, sur une seule voie, et dit sa cadence. `None` : c'est fini, ou cela ne se lit plus.
    pub fn more(&mut self, out: &mut Vec<f32>) -> Option<u32> {
        if let Some((rate, sound)) = self.taste.pop_front() {
            out.extend(sound);
            return Some(rate);
        }
        self.left.store(PREAMBLE, Ordering::Relaxed);
        self.reel.more(out).unwrap_or_else(|e| {
            tracing::debug!("morceau interrompu : {e:#}");
            None
        })
    }
}

/// Écoute le début, pour en avoir le cœur net.
fn taste(shelf: Shelf, kind: &str) -> Result<(Reel, VecDeque<(u32, Vec<f32>)>)> {
    let mut reel = Reel::open(MediaSourceStream::new(Box::new(shelf), Default::default()), kind)?;
    let (mut taste, mut long) = (VecDeque::new(), 0.0);
    while long < TASTE {
        let mut sound = vec![];
        let rate = match reel.more(&mut sound) {
            Ok(Some(rate)) => rate,
            Err(e) if taste.is_empty() => return Err(e),
            // Un morceau très court, ou coupé net : ce que l'on en a déjà suffit.
            Ok(None) | Err(_) => break,
        };
        long += sound.len() as f32 / rate as f32;
        taste.push_back((rate, sound));
    }
    ensure!(!taste.is_empty() && reel.spoilt < SPOILT, "à peine lisible");
    Ok((reel, taste))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use super::*;

    /// Une note de 440 Hz, deux secondes, faite pour les essais.
    const NOTE: &[u8] = include_bytes!("../tests/la.mp3");

    /// Un dossier à soi, effacé en partant.
    struct Attic(PathBuf);

    impl Attic {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("sacripants-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        }
    }

    impl Drop for Attic {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn open(path: &Path) -> Result<Song, Unread> {
        Song::open(path, Arc::default())
    }

    /// Tout le morceau : sa cadence, et ses échantillons.
    fn play(song: &mut Song) -> (u32, Vec<f32>) {
        let (mut rate, mut out) = (0, vec![]);
        while let Some(r) = song.more(&mut out) {
            rate = r;
        }
        (rate, out)
    }

    /// La note, avec une étiquette ID3v2.3 devant.
    fn tagged(frames: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        let mut body = vec![];
        for (id, data) in frames {
            body.extend(*id);
            body.extend((data.len() as u32).to_be_bytes());
            body.extend([0, 0]);
            body.extend(data);
        }
        let n = body.len();
        let mut out = b"ID3\x03\0\0".to_vec();
        out.extend([n >> 21, n >> 14, n >> 7, n].map(|b| (b & 0x7f) as u8));
        out.extend(body);
        out.extend(NOTE);
        out
    }

    fn text(t: &str) -> Vec<u8> {
        let mut out = vec![1, 0xff, 0xfe];
        out.extend(t.encode_utf16().flat_map(u16::to_le_bytes));
        out
    }

    /// Un son en WAV. `bits` à 32 veut dire des nombres à virgule.
    fn wav(rate: u32, voices: u16, sound: &[f32], bits: u16) -> Vec<u8> {
        let data: Vec<u8> = match bits {
            32 => sound.iter().flat_map(|v| v.to_le_bytes()).collect(),
            _ => sound.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()).collect(),
        };
        let wide = voices * bits / 8;
        let mut out = b"RIFF".to_vec();
        out.extend((36 + data.len() as u32).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend((if bits == 32 { 3u16 } else { 1 }).to_le_bytes());
        out.extend(voices.to_le_bytes());
        out.extend(rate.to_le_bytes());
        out.extend((rate * wide as u32).to_le_bytes());
        out.extend(wide.to_le_bytes());
        out.extend(bits.to_le_bytes());
        out.extend(b"data");
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn a_file_is_played_to_the_end_and_knows_its_name() {
        let attic = Attic::new("lecture");
        let mut song = open(&attic.put("Ma note.mp3", NOTE)).unwrap();
        assert_eq!(song.title(), "Ma note", "sans étiquette, le nom du fichier");
        let (rate, heard) = play(&mut song);
        let long = heard.len() as f32 / rate as f32;
        assert!((1.9..2.2).contains(&long), "{long} s");
        // Un la passe par zéro 880 fois par seconde.
        let middle = &heard[rate as usize / 2..rate as usize * 3 / 2];
        let turns = middle.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        assert!((860..900).contains(&turns), "{turns}");
        assert!(song.more(&mut vec![]).is_none(), "fini, c'est fini");
    }

    #[test]
    fn wav_files_too_even_the_wild_ones() {
        let attic = Attic::new("wav");
        let sound: Vec<f32> = (0..44_100).flat_map(|k| if k % 100 < 50 { [0.5, 0.1] } else { [-0.5, -0.1] }).collect();
        let (rate, heard) = play(&mut open(&attic.put("a.wav", &wav(44_100, 2, &sound, 16))).unwrap());
        assert_eq!((rate, heard.len()), (44_100, 44_100));
        assert!((heard[10] - 0.3).abs() < 0.01, "les deux voies n'en font qu'une : {}", heard[10]);
        let odd: Vec<f32> = [f32::NAN, f32::INFINITY, 1e30, -1e30, 0.2].repeat(4000);
        let (_, heard) = play(&mut open(&attic.put("b.wav", &wav(16_000, 1, &odd, 32))).unwrap());
        assert!(heard.len() == 20_000 && heard.iter().all(|v| v.is_finite() && v.abs() <= 2.0));
        assert!(open(&attic.put("c.wav", &wav(3_000_000, 1, &odd, 32))).is_err(), "cette cadence n'existe pas");
    }

    #[test]
    fn titles_come_from_the_tags_clean_and_short() {
        let attic = Attic::new("titres");
        let title = |bytes: &[u8]| open(&attic.put("fichier.mp3", bytes)).unwrap().title().to_string();
        assert_eq!(title(&tagged(&[(b"TIT2", text("  L'été\n des \u{202e}sacripants "))])), "L'été des sacripants");
        assert_eq!(title(&tagged(&[(b"TIT2", text(" \u{200b} "))])), "fichier");
        assert_eq!(title(&tagged(&[(b"TIT2", text(&"é".repeat(300_000)))])), "é".repeat(game::talk::MAX_TITLE));
        // La vieille étiquette de la fin coupe à trente lettres : celle du début l'emporte.
        let mut old = b"TAGUn titre bien plus long que tre".to_vec();
        old.truncate(33);
        old.resize(128, 0);
        assert_eq!(title(&[NOTE, &old].concat()), "Un titre bien plus long que tr");
        let both = [tagged(&[(b"TIT2", text("Un titre bien plus long que trente lettres"))]), old].concat();
        assert_eq!(title(&both), "Un titre bien plus long que trente lettres");
    }

    #[test]
    fn a_big_cover_is_stepped_over_and_a_monstrous_one_refused() {
        let attic = Attic::new("pochette");
        let cover = |size: usize| {
            let mut data = b"\0image/png\0\x03\0".to_vec();
            data.resize(size, 0x41);
            tagged(&[(b"APIC", data), (b"TIT2", text("Avec pochette"))])
        };
        let mut song = open(&attic.put("a.mp3", &cover(6 << 20))).unwrap();
        assert_eq!(song.title(), "Avec pochette");
        assert!(play(&mut song).1.len() > 80_000);
        assert_eq!(open(&attic.put("b.mp3", &cover(48 << 20))).err(), Some(Unread::Garbled));
    }

    #[test]
    fn what_is_not_a_file_is_not_opened() {
        let attic = Attic::new("faux");
        assert_eq!(open(&attic.0.join("rien.mp3")).err(), Some(Unread::Missing));
        let dir = attic.0.join("dossier.mp3");
        std::fs::create_dir(&dir).unwrap();
        assert_eq!(open(&dir).err(), Some(Unread::Missing));
        let real = attic.put("vrai.mp3", NOTE);
        let link = attic.0.join("lien.mp3");
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&real, &link);
        // Windows réserve les liens aux administrateurs et aux développeurs : ailleurs, rien à vérifier.
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(&real, &link);
        if made.is_ok() {
            assert_eq!(open(&link).err(), Some(Unread::Missing));
        }
        assert!(open(&real).is_ok());
    }

    #[test]
    fn a_false_song_is_refused_and_a_cut_one_stops_early() {
        let attic = Attic::new("casse");
        let mut dice = 7u32;
        let mut noise = |n: usize| -> Vec<u8> {
            let mut roll = || {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (dice >> 24) as u8
            };
            (0..n).map(|_| roll()).collect()
        };
        let page = b"<html>Bonjour, je ne suis pas une chanson.</html>\n".repeat(4000);
        for (name, bytes) in [("vide.mp3", vec![]), ("page.mp3", page.clone()), ("page.flac", page), ("un.ogg", vec![b'O'])] {
            assert_eq!(open(&attic.put(name, &bytes)).err(), Some(Unread::Garbled), "{name}");
        }
        for kind in PLAYABLE {
            for size in [40, 5_000, 400_000] {
                assert_eq!(open(&attic.put(&format!("bruit.{kind}"), &noise(size))).err(), Some(Unread::Garbled), "{kind} {size}");
            }
        }
        // Coupé au milieu : on entend ce qu'il en reste.
        let cut = play(&mut open(&attic.put("coupe.mp3", &NOTE[..NOTE.len() / 2])).unwrap()).1.len();
        assert!((20_000..60_000).contains(&cut), "{cut}");
        // Abîmé n'importe où : jamais d'attente sans fin, et jamais un nombre absurde.
        let since = Instant::now();
        for _ in 0..60 {
            let mut bad = [NOTE, NOTE].concat();
            for _ in 0..40 {
                let at = noise(4).iter().fold(0usize, |n, b| n << 8 | *b as usize) % bad.len();
                bad[at] = noise(1)[0];
            }
            if let Ok(mut song) = open(&attic.put("abime.mp3", &bad)) {
                assert!(play(&mut song).1.iter().all(|v| v.abs() <= 2.0));
            }
        }
        assert!(since.elapsed() < Duration::from_secs(60));
    }

    #[test]
    fn the_needle_can_be_lifted_at_any_time() {
        let attic = Attic::new("arret");
        let quit = Arc::new(AtomicBool::new(false));
        let path = attic.put("long.mp3", &NOTE.repeat(60));
        let mut song = Song::open(&path, quit.clone()).unwrap();
        quit.store(true, Ordering::Relaxed);
        let (_, heard) = play(&mut song);
        assert!(heard.len() < 30 * 88_200, "{}", heard.len());
        assert!(Song::open(&path, quit).is_err());
    }
}
