//! Un morceau qui passe : son propre fil l'ouvre, le décode, en fait des trames et les envoie au rythme où il se joue.
//!
//! Le fichier ne quitte jamais cet ordinateur. Tordu au point de faire trébucher le décodeur, il n'arrête que lui-même.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError, channel, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, sleep};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use game::Voice;
use net::{Song, Unread};

use super::songs;
use crate::voice::codec::{FRAME, Packer, Pcm, RATE, Sieve};

/// Ce que l'on envoie d'avance, d'un coup, au début : ceux qui écoutent n'attendent pas de l'avoir réuni. C'est aussi tout
/// ce que l'on rattrape quand cet ordinateur a eu un moment d'absence.
const LEAD: Duration = Duration::from_millis(300);
/// Trames préparées avant leur heure, deux secondes : un disque qui se réveille ou qui peine ne s'entend pas.
const READY: usize = 100;
const FRAME_LASTS: Duration = Duration::from_millis(game::talk::VOICE_MS as u64);
/// Sans rien à envoyer, on regarde si l'aiguille est levée toutes les tant.
const GLANCE: Duration = Duration::from_millis(50);

/// Où en est l'envoi : le numéro de la trame suivante, et l'heure à laquelle elle part. Il passe d'un morceau à l'autre,
/// si bien que l'on entend la même chanson continue.
pub struct Belt {
    nth: u16,
    due: Instant,
}

impl Default for Belt {
    fn default() -> Self {
        Self { nth: 0, due: Instant::now() }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Pick {
    This(PathBuf),
    /// Celui qui suit dans ce dossier, le premier qui se laisse lire ; à défaut, le même.
    After(PathBuf, PathBuf),
}

/// Ce que le fil raconte.
#[derive(Clone, PartialEq, Debug)]
pub enum Word {
    /// C'est bien de la musique : lequel, et son titre. Il attend qu'on lui dise de commencer.
    Ready(PathBuf, String),
    Refused(Unread),
    /// Fini, ou illisible à partir de là.
    Over,
}

/// Lever l'aiguille, c'est la lâcher.
pub struct Needle {
    words: Mutex<Receiver<Word>>,
    go: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
}

struct Hand {
    words: Sender<Word>,
    go: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    belt: Arc<Mutex<Belt>>,
}

impl Needle {
    pub fn drop_on(pick: Pick, belt: Arc<Mutex<Belt>>, send: impl Fn(Voice) + Send + 'static) -> Self {
        let (tell, words) = channel();
        let (go, quit) = (Arc::<AtomicBool>::default(), Arc::<AtomicBool>::default());
        let hand = Hand { words: tell, go: go.clone(), quit: quit.clone(), belt };
        let body = move || {
            if catch_unwind(AssertUnwindSafe(|| play(pick, &hand, &send))).is_err() {
                warn!("platine : le décodeur a trébuché");
                let _ = hand.words.send(if hand.go.load(Relaxed) { Word::Over } else { Word::Refused(Unread::Garbled) });
            }
        };
        if let Err(e) = Builder::new().name("platine".into()).spawn(body) {
            warn!("platine : {e}");
        }
        Self { words: Mutex::new(words), go, quit }
    }

    /// L'hôte a dit oui : la musique part.
    pub fn go(&self) {
        self.go.store(true, Relaxed);
    }

    pub fn hear(&self) -> Option<Word> {
        match self.words.lock().unwrap_or_else(PoisonError::into_inner).try_recv() {
            Ok(word) => Some(word),
            Err(TryRecvError::Empty) => None,
            // Le fil n'a jamais démarré, ou s'est arrêté sans un mot.
            Err(TryRecvError::Disconnected) => Some(Word::Over),
        }
    }
}

impl Drop for Needle {
    fn drop(&mut self) {
        self.quit.store(true, Relaxed);
    }
}

/// Le premier de ceux-là qui se laisse lire.
fn find(pick: Pick, quit: &Arc<AtomicBool>) -> Result<(PathBuf, Song), Unread> {
    let list = match pick {
        Pick::This(path) => vec![path],
        Pick::After(path, dir) => after(songs(&dir).into_iter().map(|s| s.path).collect(), path),
    };
    let mut why = Unread::Missing;
    for path in list {
        match Song::open(&path, quit.clone()) {
            Ok(song) => return Ok((path, song)),
            Err(e) => why = e,
        }
    }
    Err(why)
}

/// La suite, en faisant le tour ; celui que l'on vient d'entendre en dernier.
fn after(mut list: Vec<PathBuf>, path: PathBuf) -> Vec<PathBuf> {
    if let Some(k) = list.iter().position(|p| *p == path) {
        list.rotate_left(k + 1);
        list.pop();
    }
    list.push(path);
    list
}

fn play(pick: Pick, hand: &Hand, send: &impl Fn(Voice)) {
    let since = Instant::now();
    let found = find(pick, &hand.quit);
    debug!("platine : {} après {} ms", if found.is_ok() { "prête" } else { "rien à lire" }, since.elapsed().as_millis());
    let song = match found {
        Ok((path, song)) => {
            let _ = hand.words.send(Word::Ready(path, song.title().into()));
            song
        }
        Err(why) => return drop(hand.words.send(Word::Refused(why))),
    };
    while !hand.go.load(Relaxed) {
        if hand.quit.load(Relaxed) {
            return;
        }
        sleep(Duration::from_millis(5));
    }
    // Le morceau d'avant garde le tapis jusqu'à sa dernière trame : jamais deux chansons mêlées.
    let mut belt = hand.belt.lock().unwrap_or_else(PoisonError::into_inner);
    let (ahead, ready) = sync_channel(READY);
    let mut sent = 0;
    // On n'attend jamais ce fil : il trébuche, ou se fige sur un disque qui ne répond plus, et la platine reste libre. Sinon, il
    // s'arrête à la trame suivante, quand `ready` s'en est allé.
    if let Err(e) = Builder::new().name("décodeur".into()).spawn(move || cook(song, ahead)) {
        warn!("platine : {e}");
    }
    pour(&ready, &hand.quit, |sound| {
        put(&mut belt, sound, send);
        sent += 1;
    });
    put(&mut belt, vec![], send);
    debug!("platine : {sent} trames envoyées");
    let _ = hand.words.send(Word::Over);
}

/// Prend les trames une à une, jusqu'à la dernière ou jusqu'à ce qu'on lève l'aiguille, même s'il n'en vient plus.
fn pour(ready: &Receiver<Vec<u8>>, quit: &AtomicBool, mut each: impl FnMut(Vec<u8>)) {
    while !quit.load(Relaxed) {
        match ready.recv_timeout(GLANCE) {
            Ok(sound) => each(sound),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// Prépare les trames, tant que quelqu'un les attend.
fn cook(song: Song, ahead: SyncSender<Vec<u8>>) {
    let (mut feed, mut packer) = (Feed::new(song), Packer::music());
    while let Some(pcm) = feed.next() {
        let sound = packer.as_mut().and_then(|p| p.pack(&pcm));
        if sound.is_none_or(|sound| ahead.send(sound).is_err()) {
            break;
        }
    }
}

/// Attend l'heure de cette trame, et l'envoie.
fn put(belt: &mut MutexGuard<Belt>, sound: Vec<u8>, send: &impl Fn(Voice)) {
    let now = Instant::now();
    belt.due = belt.due.max(now.checked_sub(LEAD).unwrap_or(now));
    sleep(belt.due.saturating_duration_since(now));
    send(Voice { nth: belt.nth, sound });
    (belt.nth, belt.due) = (belt.nth.wrapping_add(1), belt.due + FRAME_LASTS);
}

/// Le morceau, découpé en trames à la bonne cadence.
struct Feed {
    song: Song,
    raw: Vec<f32>,
    out: Vec<f32>,
    sieve: Option<(u32, Sieve)>,
}

impl Feed {
    fn new(song: Song) -> Self {
        Self { song, raw: vec![], out: vec![], sieve: None }
    }

    fn next(&mut self) -> Option<Pcm> {
        while self.out.len() < FRAME {
            self.raw.clear();
            let Some(rate) = self.song.more(&mut self.raw) else {
                // La dernière trame n'est pas pleine : du silence la complète.
                self.out.resize(if self.out.is_empty() { 0 } else { FRAME }, 0.0);
                break;
            };
            if rate == RATE {
                self.out.append(&mut self.raw);
                continue;
            }
            if self.sieve.as_ref().is_none_or(|s| s.0 != rate) {
                self.sieve = Some((rate, Sieve::new(rate)));
            }
            if let Some((_, sieve)) = &mut self.sieve {
                sieve.push(&self.raw, &mut self.out);
            }
        }
        let pcm = self.out.first_chunk().copied()?;
        self.out.drain(..FRAME);
        Some(pcm)
    }
}

/// Un fichier que l'on ne sait pas nommer reste sans nom : jamais son chemin.
pub fn name(path: &Path) -> String {
    game::tidy_title(&path.file_name().unwrap_or_default().to_string_lossy())
}

#[cfg(test)]
pub mod tests {
    use std::fs;

    use game::Voice;
    use net::Slice;

    use super::*;
    use crate::voice::codec::{Unpacker, loudness};

    /// Un dossier à soi, effacé en partant.
    pub struct Attic(pub PathBuf);

    impl Attic {
        pub fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("sacripants-platine-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        /// Une note de tant de secondes, en WAV, à 44 100 par seconde : celle de presque tous les disques.
        pub fn note(&self, name: &str, hz: f32, seconds: f32) -> PathBuf {
            let n = (44_100.0 * seconds) as u32;
            let mut out = b"RIFF".to_vec();
            out.extend((36 + n * 2).to_le_bytes());
            out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
            out.extend(44_100u32.to_le_bytes());
            out.extend(88_200u32.to_le_bytes());
            out.extend(b"\x02\0\x10\0data");
            out.extend((n * 2).to_le_bytes());
            let wave = |k: u32| (std::f32::consts::TAU * hz * k as f32 / 44_100.0).sin() * 0.4;
            out.extend((0..n).flat_map(|k| ((wave(k) * 32_767.0) as i16).to_le_bytes()));
            self.put(name, &out)
        }
        pub fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, bytes).unwrap();
            path
        }
    }

    impl Drop for Attic {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Une platine sans fil derrière elle : c'est l'essai qui parle à sa place.
    pub fn silent() -> (Needle, Sender<Word>) {
        let (tell, words) = channel();
        (Needle { words: Mutex::new(words), go: Arc::default(), quit: Arc::default() }, tell)
    }

    type Heard = Arc<Mutex<Vec<(Voice, Instant)>>>;

    fn start(pick: Pick, belt: &Arc<Mutex<Belt>>) -> (Needle, Heard) {
        let heard = Heard::default();
        let to = heard.clone();
        (Needle::drop_on(pick, belt.clone(), move |v| to.lock().unwrap().push((v, Instant::now()))), heard)
    }

    fn word(n: &Needle) -> Word {
        let since = Instant::now();
        loop {
            if let Some(w) = n.hear() {
                return w;
            }
            assert!(since.elapsed() < Duration::from_secs(20), "le fil ne dit rien");
            sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_song_leaves_frame_by_frame_and_sounds_like_itself() {
        let attic = Attic::new("envoi");
        let (path, belt) = (attic.note("la.wav", 440.0, 1.0), Arc::default());
        let (n, heard) = start(Pick::This(path.clone()), &belt);
        assert_eq!(word(&n), Word::Ready(path.clone(), "la".into()));
        sleep(Duration::from_millis(60));
        assert!(heard.lock().unwrap().is_empty(), "rien ne part sans l'accord de l'hôte");
        n.go();
        assert_eq!(word(&n), Word::Over);
        let heard = std::mem::take(&mut *heard.lock().unwrap());
        assert!((50..53).contains(&heard.len()), "{} trames", heard.len());
        assert!(heard.iter().enumerate().all(|(k, h)| h.0.nth == k as u16 && h.0.sound.len() <= game::talk::MAX_MUSIC));
        assert!(heard[..heard.len() - 1].iter().all(|h| !h.0.sound.is_empty()) && heard.last().unwrap().0.sound.is_empty());
        // Un peu d'avance au départ, puis au rythme de la musique : le reste prend sept dixièmes de seconde, pas moins.
        let long = heard.last().unwrap().1.duration_since(heard[0].1);
        assert!(long > Duration::from_millis(600), "{long:?}");
        let (mut u, mut out, mut all) = (Unpacker::music().unwrap(), [0.0; FRAME], vec![]);
        for (v, _) in &heard[..50] {
            assert!(u.unpack(&Slice::Sound(v.sound.clone()), &mut out));
            all.extend(out);
        }
        let middle = &all[4_800..43_200];
        let rises = middle.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!((350..355).contains(&rises) && (loudness(middle) - 0.283).abs() < 0.02, "{rises}, {}", loudness(middle));
        // Le suivant reprend la numérotation là où elle en était.
        let (n, next) = start(Pick::This(path), &belt);
        word(&n);
        n.go();
        word(&n);
        assert_eq!(next.lock().unwrap()[0].0.nth, heard.len() as u16);
    }

    #[test]
    fn lifting_the_needle_stops_at_once_and_says_so() {
        let attic = Attic::new("arret");
        let belt = Arc::default();
        let (n, heard) = start(Pick::This(attic.note("long.wav", 300.0, 20.0)), &belt);
        word(&n);
        n.go();
        sleep(Duration::from_millis(200));
        drop(n);
        // Le tapis est libre dès que le fil s'est arrêté : le morceau suivant n'attend pas.
        let since = Instant::now();
        while heard.lock().unwrap().last().is_none_or(|h| !h.0.sound.is_empty()) {
            assert!(since.elapsed() < Duration::from_secs(5), "il joue encore");
            sleep(Duration::from_millis(5));
        }
        drop(belt.lock().unwrap());
        assert!(heard.lock().unwrap().len() < 400);
    }

    #[test]
    fn a_frozen_decoder_does_not_hold_the_needle() {
        // Vivant, mais muet : un disque qui ne répond plus.
        let (ahead, ready) = sync_channel(READY);
        ahead.send(vec![1]).unwrap();
        let (quit, mut heard) = (Arc::<AtomicBool>::default(), 0);
        let hand = quit.clone();
        let lift = std::thread::spawn(move || {
            sleep(Duration::from_millis(100));
            hand.store(true, Relaxed);
        });
        let since = Instant::now();
        pour(&ready, &quit, |_| heard += 1);
        assert!(heard == 1 && since.elapsed() < Duration::from_secs(5));
        lift.join().unwrap();
        // Lui parti, c'est la fin du morceau.
        drop(ahead);
        pour(&ready, &AtomicBool::new(false), |_| heard += 1);
        assert_eq!(heard, 1);
    }

    #[test]
    fn the_next_song_skips_what_cannot_be_read_and_goes_round() {
        let attic = Attic::new("suite");
        let [a, c] = ["a.wav", "c.wav"].map(|n| attic.note(n, 440.0, 0.3));
        attic.put("b.mp3", b"rien du tout");
        attic.put("notes.txt", b"pas pour nous");
        let next = |path: &PathBuf| {
            let n = start(Pick::After(path.clone(), attic.0.clone()), &Arc::default()).0;
            word(&n)
        };
        assert_eq!(next(&a), Word::Ready(c.clone(), "c".into()));
        assert_eq!(next(&c), Word::Ready(a.clone(), "a".into()));
        // Venu d'ailleurs : on enchaîne sur le dossier. Seul au monde : il recommence.
        assert_eq!(next(&attic.0.join("ailleurs.mp3")), Word::Ready(a.clone(), "a".into()));
        fs::remove_file(&a).unwrap();
        assert_eq!(next(&c), Word::Ready(c.clone(), "c".into()));
        fs::remove_file(&c).unwrap();
        assert_eq!(next(&c), Word::Refused(Unread::Missing));
    }

    #[test]
    fn a_false_song_is_refused_by_name_only() {
        let attic = Attic::new("faux");
        let bad = attic.put("Tube de l'été.mp3", &[0x42; 9000]);
        let (n, heard) = start(Pick::This(bad.clone()), &Arc::default());
        assert_eq!(word(&n), Word::Refused(Unread::Garbled));
        n.go();
        assert_eq!(word(&n), Word::Over, "le fil est parti");
        assert!(heard.lock().unwrap().is_empty());
        assert_eq!((name(&bad), name(Path::new(".."))), ("Tube de l'été.mp3".into(), "Sans titre".into()));
    }
}
