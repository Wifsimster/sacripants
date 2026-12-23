//! Les voix en chemin : ce que le réseau apporte d'un côté, ce que la carte son vient chercher de l'autre.
//!
//! Les trames arrivent en paquets, en retard ou pas du tout. Chaque joueur a sa file : on y prend un peu d'avance avant
//! de commencer, on remet dans l'ordre, et l'on dit franchement ce qui manque. Rien ici ne sait ce que contient une trame.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use game::talk::{MAX_MUSIC, MAX_VOICE};
use game::{MAX_PLAYERS, PlayerId, Voice};

/// Comment une file se tient, selon ce qui y passe.
#[derive(Clone, Copy)]
struct How {
    /// Trames d'avance avant de commencer.
    ahead: usize,
    /// Trames gardées au plus. Au-delà, mieux vaut sauter que finir en retard.
    deep: usize,
    /// Octets dans une trame, au plus.
    most: usize,
    /// L'avance qui ne sert plus est rendue en sautant une trame. Dans une musique, cela s'entendrait.
    skips: bool,
}

/// Soixante millisecondes d'avance, ce qu'un Wi-Fi ordinaire fait varier, et une demi-seconde au plus : on se répond.
const TALK: How = How { ahead: 3, deep: 25, most: MAX_VOICE, skips: true };
/// Trois cents millisecondes : personne ne répond à une chanson, et un trou s'y remarque bien plus.
const TUNE: How = How { ahead: 15, deep: 75, most: MAX_MUSIC, skips: false };

/// Trames comblées d'affilée avant d'admettre que plus rien ne vient.
const PATCHED: u8 = 5;
/// Sur tant de trames, on regarde ce que l'avance avait de trop.
const WATCH: u8 = 50;
/// Après ce silence, la numérotation a pu repartir d'ailleurs : quelqu'un est revenu, ou s'est rapproché.
const QUIET: Duration = Duration::from_millis(800);
/// Celui dont on a reçu quelque chose depuis moins que cela est en train de parler.
const FRESH: Duration = Duration::from_millis(250);

/// Ce qu'il y a à jouer pendant les vingt prochaines millisecondes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Slice {
    /// Personne ne parle.
    Rest,
    Sound(Vec<u8>),
    /// Une trame s'est perdue ou se fait attendre. La suivante, si elle est déjà là, aide à la reconstruire.
    Hole(Option<Vec<u8>>),
}

struct Lane {
    how: How,
    /// Le numéro de la première place de `slots`.
    next: u16,
    slots: VecDeque<Option<Vec<u8>>>,
    rolling: bool,
    patched: u8,
    /// La plus petite avance vue dernièrement, et sur combien de trames.
    low: usize,
    seen: u8,
    /// Ce que cette avance avait de trop, ou de trop peu, au dernier compte.
    spare: isize,
    last: Option<Instant>,
    /// La dernière trame reçue disait « j'ai fini ».
    over: bool,
}

impl Default for Lane {
    fn default() -> Self {
        Self::new(TALK)
    }
}

impl Lane {
    fn new(how: How) -> Self {
        let slots = VecDeque::new();
        Self { how, next: 0, slots, rolling: false, patched: 0, low: usize::MAX, seen: 0, spare: 0, last: None, over: false }
    }

    fn push(&mut self, v: Voice, now: Instant) {
        let quiet = self.last.is_none_or(|t| now.duration_since(t) > QUIET);
        let ahead = v.nth.wrapping_sub(self.next) as i16 as isize;
        if quiet || ahead >= self.how.deep as isize {
            self.slots.clear();
            self.next = v.nth;
        } else if ahead < 0 {
            // Trop tard pour celle-là, sauf si l'on n'a pas encore commencé.
            let back = ahead.unsigned_abs();
            if self.rolling || self.slots.is_empty() || back + self.slots.len() > self.how.deep {
                return;
            }
            (0..back).for_each(|_| self.slots.push_front(None));
            self.next = v.nth;
        }
        let k = v.nth.wrapping_sub(self.next) as usize;
        if self.slots.len() <= k {
            self.slots.resize(k + 1, None);
        }
        (self.last, self.over) = (Some(now), v.sound.is_empty());
        self.slots[k] = Some(v.sound);
    }

    fn talks(&self, now: Instant) -> bool {
        !self.over && self.last.is_some_and(|t| now.duration_since(t) < FRESH)
    }

    fn step(&mut self) -> Option<Option<Vec<u8>>> {
        let slot = self.slots.pop_front()?;
        self.next = self.next.wrapping_add(1);
        Some(slot)
    }

    fn stop(&mut self) -> Slice {
        (self.rolling, self.patched, self.low, self.seen, self.spare) = (false, 0, usize::MAX, 0, 0);
        Slice::Rest
    }

    fn pop(&mut self) -> Slice {
        if !self.rolling {
            while self.slots.front().is_some_and(Option::is_none) {
                self.step();
            }
            // Un « oui » très court tient en deux trames : la fin annoncée vaut toutes les avances.
            let whole = self.slots.iter().flatten().any(Vec::is_empty);
            if self.slots.len() < self.how.ahead && !whole {
                return Slice::Rest;
            }
            self.stop();
            self.rolling = true;
        }
        self.low = self.low.min(self.slots.len());
        self.seen += 1;
        if self.seen >= WATCH {
            self.spare = self.low as isize - self.how.ahead as isize;
            // Le réseau s'est calmé : une trame de moins, et l'on se répond plus vite.
            if self.how.skips && self.spare > 0 && !self.slots.front().is_some_and(|s| s.as_ref().is_some_and(Vec::is_empty)) {
                self.step();
            }
            (self.low, self.seen) = (usize::MAX, 0);
        }
        match self.step() {
            Some(Some(sound)) if sound.is_empty() => self.stop(),
            Some(Some(sound)) => {
                self.patched = 0;
                Slice::Sound(sound)
            }
            // Perdue : on n'attend pas, la suite est là.
            Some(None) => Slice::Hole(self.slots.front().cloned().flatten().filter(|s| !s.is_empty())),
            // En retard, peut-être : on comble sans avancer, ce qui donne au passage un peu plus d'avance.
            None if self.patched < PATCHED => {
                self.patched += 1;
                Slice::Hole(None)
            }
            None => self.stop(),
        }
    }
}

/// Une file par joueur, partagée entre le réseau et la carte son.
#[derive(Clone, Default)]
pub struct Voices(Arc<Mutex<[Lane; MAX_PLAYERS]>>);

impl Voices {
    /// Des files pour la musique de chacun.
    pub fn tunes() -> Self {
        Self(Arc::new(Mutex::new(std::array::from_fn(|_| Lane::new(TUNE)))))
    }

    /// Les mêmes files, et non celles d'une autre partie.
    pub fn same(&self, other: &Voices) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn push(&self, who: PlayerId, v: Voice) {
        let Ok(mut all) = self.0.lock() else { return };
        if let Some(lane) = all.get_mut(who as usize).filter(|l| v.sound.len() <= l.how.most) {
            lane.push(v, Instant::now());
        }
    }

    /// N'attend jamais : la carte son n'a pas le temps. `None` : quelqu'un y touche, on repassera au prochain échantillon.
    pub fn pop(&self, who: PlayerId) -> Option<Slice> {
        Some(self.0.try_lock().ok()?.get_mut(who as usize)?.pop())
    }

    /// Rejoint le présent : on n'écoutait pas encore, et le plus vieux de ce qui attendait est du passé.
    pub fn join(&self, who: PlayerId) {
        if let Ok(mut all) = self.0.lock()
            && let Some(lane) = all.get_mut(who as usize)
        {
            lane.stop();
            while lane.slots.len() > lane.how.ahead {
                lane.step();
            }
        }
    }

    /// Les trames d'avance que l'on a de trop, ou qui manquent, vu ce que le réseau fait subir. N'attend jamais non plus.
    pub fn spare(&self, who: PlayerId) -> isize {
        self.0.try_lock().ok().and_then(|all| Some(all.get(who as usize)?.spare)).unwrap_or(0)
    }

    /// Ce joueur parle, et on est à portée.
    pub fn talks(&self, who: PlayerId) -> bool {
        let Ok(all) = self.0.lock() else { return false };
        all.get(who as usize).is_some_and(|l| l.talks(Instant::now()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Wire {
        lane: Lane,
        now: Instant,
    }

    impl Wire {
        fn new() -> Self {
            Self { lane: Lane::default(), now: Instant::now() }
        }
        fn push(&mut self, nth: u16) {
            self.lane.push(Voice { nth, sound: nth.to_le_bytes().into() }, self.now);
        }
        fn all<const N: usize>(&mut self, list: [u16; N]) {
            list.into_iter().for_each(|k| self.push(k));
        }
        fn end(&mut self, nth: u16) {
            self.lane.push(Voice { nth, sound: vec![] }, self.now);
        }
        fn wait(&mut self, ms: u64) {
            self.now += Duration::from_millis(ms);
        }
        /// Le numéro joué ; -1 pour un trou, -2 pour rien.
        fn pop(&mut self) -> i32 {
            match self.lane.pop() {
                Slice::Sound(s) => u16::from_le_bytes([s[0], s[1]]) as i32,
                Slice::Hole(_) => -1,
                Slice::Rest => -2,
            }
        }
        fn pops(&mut self, n: usize) -> Vec<i32> {
            (0..n).map(|_| self.pop()).collect()
        }
    }

    #[test]
    fn it_takes_a_little_lead_and_sorts_things_out() {
        let mut w = Wire::new();
        w.push(1);
        w.push(5);
        assert_eq!(w.pop(), 1, "cinq places d'un coup : l'avance est prise");
        let mut w = Wire::new();
        w.push(5);
        assert_eq!(w.pop(), -2);
        w.all([3, 4, 4]);
        assert_eq!(w.pops(3), [3, 4, 5], "dans l'ordre, et les doublons ne comptent pas");
        w.all([3, 7, 6]);
        assert_eq!(w.pops(2), [6, 7], "trop tard pour la troisième");
    }

    #[test]
    fn a_lost_frame_is_a_hole_and_the_next_one_helps() {
        let mut w = Wire::new();
        w.all([1, 3, 5]);
        assert_eq!(w.pop(), 1);
        assert_eq!(w.lane.pop(), Slice::Hole(Some(vec![3, 0])));
        assert_eq!(w.pop(), 3);
    }

    #[test]
    fn silence_ends_the_talk_and_the_end_is_heard_at_once() {
        let mut w = Wire::new();
        w.all([1, 3, 2]);
        w.pops(3);
        assert_eq!(w.pops(8), [-1, -1, -1, -1, -1, -2, -2, -2], "cent millisecondes de patience");
        // « Oui. » Deux trames, puis fini : pas besoin d'attendre la troisième.
        let mut w = Wire::new();
        w.push(1);
        w.end(2);
        assert_eq!(w.pops(3), [1, -2, -2]);
        // La prise de parole suivante continue la même numérotation.
        w.all([3, 4, 5]);
        assert_eq!(w.pops(3), [3, 4, 5]);
    }

    #[test]
    fn a_late_burst_is_caught_up() {
        let mut w = Wire::new();
        (0..3).for_each(|k| w.push(k));
        w.pops(3);
        assert_eq!(w.pops(2), [-1, -1]);
        // Quinze trames retenues par un trou de réseau arrivent ensemble, puis tout va bien.
        (3..18).for_each(|k| w.push(k));
        for k in 18..1500 {
            w.wait(20);
            w.push(k);
            assert_ne!(w.pop(), -1, "{k}");
        }
        assert!(w.lane.slots.len() <= TALK.ahead + 1, "{} trames de retard", w.lane.slots.len());
    }

    #[test]
    fn numbers_wrap_and_strangers_start_anywhere() {
        let mut w = Wire::new();
        for k in 0..200u16 {
            w.wait(20);
            w.push(65_450u16.wrapping_add(k));
            let _ = (k > 5).then(|| assert!(w.pop() >= 0, "{k}"));
        }
        // Parti, revenu : son jeu a recommencé à zéro.
        w.wait(3000);
        w.all([0, 1, 2]);
        assert_eq!(w.pops(3), [0, 1, 2]);
    }

    /// Rien de ce qu'un hôte trafiqué invente ne remplit la mémoire ni ne coince la file.
    #[test]
    fn nonsense_never_piles_up() {
        let mut w = Wire::new();
        let mut dice = 12345u32;
        for _ in 0..20_000 {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            w.push((dice >> 16) as u16);
            assert!(w.lane.slots.len() <= TALK.deep + 1);
            if dice & 7 == 0 {
                w.pop();
            }
        }
        w.wait(1000);
        w.all([40, 41, 42]);
        w.lane.stop();
        assert_eq!(w.pops(3), [40, 41, 42]);
        let all = Voices::default();
        all.push(200, Voice { nth: 0, sound: vec![1] });
        all.push(1, Voice { nth: 0, sound: vec![1; MAX_VOICE + 1] });
        assert!(!all.talks(1) && !all.talks(200) && all.pop(200).is_none());
    }

    /// La musique prend plus d'avance, la garde, et dit de combien elle en a trop ou trop peu : c'est à qui la joue de
    /// presser un peu le pas, sans que rien ne saute.
    #[test]
    fn a_tune_takes_a_longer_run_up_and_never_skips() {
        let mut w = Wire { lane: Lane::new(TUNE), now: Instant::now() };
        for k in 0..14 {
            w.push(k);
            assert_eq!(w.pop(), -2, "pas encore assez d'avance");
        }
        (14..45).for_each(|k| w.push(k));
        for k in 45..400u16 {
            w.wait(20);
            w.push(k);
            assert_eq!(w.pop(), k as i32 - 45, "aucune trame sautée");
        }
        assert_eq!(w.lane.spare, 46 - 15);
        // Un quart de seconde sans réseau : personne n'a rien remarqué.
        let played = w.pops(12);
        assert!(played.iter().all(|k| *k >= 0), "{played:?}");
        let all = Voices::tunes();
        for nth in 0..15 {
            all.push(1, Voice { nth, sound: vec![1; MAX_MUSIC] });
        }
        all.push(2, Voice { nth: 0, sound: vec![1; MAX_MUSIC + 1] });
        assert!(all.talks(1) && !all.talks(2));
        assert!(matches!(all.pop(1), Some(Slice::Sound(_))) && all.spare(1) == 0 && all.spare(200) == 0);
        // On s'approche au milieu d'une chanson : on l'entend tout de suite, et là où elle en est.
        (15..70).for_each(|nth| all.push(1, Voice { nth, sound: vec![nth as u8] }));
        all.join(1);
        all.join(200);
        assert_eq!(all.pop(1), Some(Slice::Sound(vec![55])));
    }

    #[test]
    fn one_talks_until_one_says_so_or_goes_quiet() {
        let mut w = Wire::new();
        assert!(!w.lane.talks(w.now));
        w.push(0);
        w.wait(200);
        assert!(w.lane.talks(w.now));
        w.wait(100);
        assert!(!w.lane.talks(w.now), "plus rien ne vient");
        w.push(1);
        assert!(w.lane.talks(w.now));
        w.end(2);
        assert!(!w.lane.talks(w.now), "il a fini");
    }
}
