//! La voix d'un ami, telle que la carte son la boit : elle vient chercher elle-même les trames, au rythme où elle joue.

use std::num::NonZero;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, SystemTime};

use bevy::audio::{ChannelCount, Decodable, SampleRate, Source};
use bevy::prelude::*;
use game::PlayerId;
use net::{Slice, Voices};

use super::codec::{FRAME, Pcm, RATE, Unpacker, loudness};

/// Ce que le jeu règle et lit pendant que cela joue : la force dans chaque oreille, et celle de la voix elle-même.
#[derive(Default)]
pub struct Knobs {
    left: AtomicU32,
    right: AtomicU32,
    loud: AtomicU32,
}

impl Knobs {
    pub fn set(&self, ears: Vec2) {
        self.left.store(ears.x.to_bits(), Relaxed);
        self.right.store(ears.y.to_bits(), Relaxed);
    }
    fn ears(&self) -> Vec2 {
        vec2(f32::from_bits(self.left.load(Relaxed)), f32::from_bits(self.right.load(Relaxed)))
    }
    pub fn loud(&self) -> f32 {
        f32::from_bits(self.loud.load(Relaxed))
    }
}

#[derive(Asset, TypePath, Clone)]
pub struct Throat {
    pub voices: Voices,
    pub who: PlayerId,
    pub knobs: Arc<Knobs>,
    /// Les essais mesurent ce qui arrive.
    pub probe: bool,
}

impl Decodable for Throat {
    type Decoder = Tongue;
    fn decoder(&self) -> Tongue {
        Tongue {
            from: self.clone(),
            ear: Ear::new(Unpacker::new),
            pcm: [0.0; FRAME],
            k: FRAME * 2,
            ears: Vec2::ZERO,
            next: Vec2::ZERO,
            probe: Probe::default(),
        }
    }
}

/// Ouvre les trames de quelqu'un, l'une après l'autre. Une trame trafiquée ne coûte que lui : ni le fil de la carte son, ni
/// ce que disent les autres.
pub struct Ear {
    make: fn() -> Option<Unpacker>,
    /// Seulement pour qui s'est déjà fait entendre.
    unpacker: Option<Unpacker>,
    unpack: fn(&mut Unpacker, &Slice, &mut Pcm) -> bool,
    /// Une de ses trames a fait paniquer le décodeur : il n'en ouvrira plus aucune de cette personne.
    broken: bool,
    talks: bool,
}

impl Ear {
    pub fn new(make: fn() -> Option<Unpacker>) -> Self {
        Self { make, unpacker: None, unpack: Unpacker::unpack, broken: false, talks: false }
    }

    /// Remplit la trame, et rend ce qui a été ouvert avec sa force. `None` : c'est le silence, et il dure.
    pub fn open(&mut self, who: PlayerId, slice: Slice, pcm: &mut Pcm) -> Option<(Slice, f32)> {
        let rest = self.broken || slice == Slice::Rest;
        if rest && !self.talks {
            pcm.fill(0.0);
            return None;
        }
        let first = !std::mem::replace(&mut self.talks, !rest);
        if self.unpacker.is_none() {
            self.unpacker = (self.make)();
        }
        // La fin d'une phrase s'éteint sur sa lancée, au lieu de claquer.
        let slice = if rest { Slice::Hole(None) } else { slice };
        let unpack = || self.unpacker.as_mut().is_some_and(|u| (self.unpack)(u, &slice, pcm));
        let done = catch_unwind(AssertUnwindSafe(unpack));
        if done.is_err() {
            warn!("son de {who} : trame illisible, on ne l'écoute plus");
            (self.broken, self.talks, self.unpacker) = (true, false, None);
        }
        if !done.unwrap_or(false) {
            pcm.fill(0.0);
        }
        for (k, s) in pcm.iter_mut().enumerate() {
            let f = k as f32 / FRAME as f32;
            *s *= match () {
                _ if rest => (1.0 - f).powi(2),
                _ if first => (f * 4.0).min(1.0),
                _ => 1.0,
            };
        }
        Some((slice, if rest { 0.0 } else { loudness(pcm) }))
    }
}

/// Deux oreilles, l'une après l'autre.
pub struct Tongue {
    from: Throat,
    ear: Ear,
    pcm: Pcm,
    /// Où l'on en est, en demi-échantillons.
    k: usize,
    /// La force au début de la trame, et à la fin : quelqu'un qui court passe d'une oreille à l'autre sans grésiller.
    ears: Vec2,
    next: Vec2,
    probe: Probe,
}

impl Tongue {
    /// La trame suivante. Faux si l'on n'a pas pu regarder.
    fn refill(&mut self) -> bool {
        let Some(slice) = self.from.voices.pop(self.from.who) else { return false };
        (self.ears, self.next) = (self.next, self.from.knobs.ears());
        // Mis en sourdine, trop loin, ou toutes les voix coupées : la trame est prise et jetée sans être ouverte.
        let slice = if self.next == Vec2::ZERO { Slice::Rest } else { slice };
        let Some((slice, loud)) = self.ear.open(self.from.who, slice, &mut self.pcm) else {
            // On repasse dans cinq millisecondes : un début de phrase n'attend pas.
            self.k = (FRAME - RATE as usize / 200) * 2;
            return true;
        };
        self.k = 0;
        self.from.knobs.loud.store(loud.to_bits(), Relaxed);
        if self.from.probe {
            self.probe.see(self.from.who, loud, self.next, &slice);
        }
        true
    }
}

impl Iterator for Tongue {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.k >= FRAME * 2 && !self.refill() {
            // Rien pour les deux oreilles, puis on repasse : une seule, et la gauche deviendrait la droite.
            self.pcm[FRAME - 1] = 0.0;
            self.k = (FRAME - 1) * 2;
        }
        let (n, right) = (self.k / 2, self.k % 2 == 1);
        self.k += 1;
        let ears = self.ears.lerp(self.next, n as f32 / FRAME as f32);
        Some(self.pcm[n] * if right { ears.y } else { ears.x })
    }
}

impl Source for Tongue {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        const TWO: NonZero<u16> = NonZero::new(2).unwrap();
        TWO
    }
    fn sample_rate(&self) -> SampleRate {
        const PACE: NonZero<u32> = NonZero::new(RATE).unwrap();
        PACE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Le témoin des essais : la voix de synthèse commence à chaque seconde de l'horloge, il note quand elle arrive.
#[derive(Default)]
struct Probe {
    still: u32,
    sum: Vec2,
    frames: u32,
    holes: u32,
}

impl Probe {
    fn see(&mut self, who: PlayerId, loud: f32, ears: Vec2, slice: &Slice) {
        self.holes += matches!(slice, Slice::Hole(_)) as u32;
        if loud < 0.02 {
            if self.still == 0 && self.frames > 0 {
                let (mean, n) = (self.sum / self.frames as f32, self.frames);
                info!("voix de {who} : {n} trames, {} trous, force à gauche {:.4}, à droite {:.4}", self.holes, mean.x, mean.y);
                (self.sum, self.frames, self.holes) = (Vec2::ZERO, 0, 0);
            }
            self.still += 1;
            return;
        }
        if std::mem::take(&mut self.still) > 8 {
            let ms = SystemTime::UNIX_EPOCH.elapsed().map_or(0, |d| d.subsec_millis());
            info!("voix de {who} : entendue {ms} ms après avoir été dite");
        }
        self.sum += ears * loud;
        self.frames += 1;
    }
}

/// La force dans chaque oreille : `side` va de -1, tout à gauche, à 1. Les deux entendent toujours un peu.
pub fn pan(loud: f32, side: f32) -> Vec2 {
    let a = (side.clamp(-1.0, 1.0) * 0.8 + 1.0) * std::f32::consts::FRAC_PI_4;
    vec2(a.cos(), a.sin()) * loud
}

#[cfg(test)]
mod tests {
    use game::Voice;

    use super::super::codec::Packer;
    use super::*;

    fn speak(voices: &Voices, from: u16, n: u16) {
        let mut packer = Packer::new().unwrap();
        for k in 0..n {
            let pcm = std::array::from_fn(|n| (std::f32::consts::TAU * 200.0 * n as f32 / RATE as f32).sin() * 0.3);
            voices.push(1, Voice { nth: from + k, sound: packer.pack(&pcm).unwrap() });
        }
        voices.push(1, Voice { nth: from + n, sound: vec![] });
    }

    fn ears(t: &mut Tongue, frames: usize) -> Vec2 {
        let all: Vec<f32> = t.take(frames * FRAME * 2).collect();
        let side = |k: usize| loudness(&all.iter().skip(k).step_by(2).copied().collect::<Vec<_>>());
        vec2(side(0), side(1))
    }

    #[test]
    fn it_plays_what_was_said_on_the_right_side_then_stops() {
        let knobs = Arc::new(Knobs::default());
        let voices = Voices::default();
        let mut t = Throat { voices: voices.clone(), who: 1, knobs: knobs.clone(), probe: false }.decoder();
        assert_eq!(ears(&mut t, 4), Vec2::ZERO, "personne ne parle");
        knobs.set(pan(1.0, -1.0));
        speak(&voices, 0, 20);
        let heard = ears(&mut t, 15);
        assert!(heard.x > 0.12 && heard.x > heard.y * 4.0 && heard.y > 0.01, "{heard}");
        assert!(knobs.loud() > 0.1);
        // Il s'éloigne au milieu de sa phrase : plus rien, sans attendre la fin.
        knobs.set(Vec2::ZERO);
        ears(&mut t, 1);
        assert_eq!(ears(&mut t, 2), Vec2::ZERO);
        ears(&mut t, 5);
        assert_eq!(knobs.loud(), 0.0, "il a fini");
        assert_eq!(ears(&mut t, 10), Vec2::ZERO);
    }

    /// On n'ouvre pas ce que l'on n'entend pas : ni quelqu'un en sourdine, ni personne quand les voix sont coupées.
    #[test]
    fn whom_one_does_not_hear_is_not_decoded() {
        let knobs = Arc::new(Knobs::default());
        let voices = Voices::default();
        let mut t = Throat { voices: voices.clone(), who: 1, knobs: knobs.clone(), probe: false }.decoder();
        t.ear.unpack = |_, slice, _| panic!("ouverte : {slice:?}");
        speak(&voices, 0, 20);
        assert_eq!(ears(&mut t, 30), Vec2::ZERO);
        assert!(!t.ear.broken && t.ear.unpacker.is_none() && voices.pop(1) == Some(Slice::Rest), "elles sont quand même passées");
        // On lui rend la parole : sa phrase suivante s'entend, depuis le début.
        t.ear.unpack = Unpacker::unpack;
        knobs.set(Vec2::ONE);
        speak(&voices, 21, 20);
        assert!(ears(&mut t, 15).x > 0.12);
        // Et on la lui coupe au milieu : une trame pour s'éteindre, puis plus rien n'est ouvert.
        knobs.set(Vec2::ZERO);
        ears(&mut t, 2);
        t.ear.unpack = |_, slice, _| panic!("ouverte : {slice:?}");
        assert_eq!(ears(&mut t, 10), Vec2::ZERO);
        assert!(!t.ear.broken && knobs.loud() == 0.0);
    }

    #[test]
    fn a_frame_that_makes_the_decoder_panic_silences_only_its_author() {
        let voices = Voices::default();
        let throat = |who| {
            let knobs = Arc::new(Knobs::default());
            knobs.set(Vec2::ONE);
            Throat { voices: voices.clone(), who, knobs, probe: false }.decoder()
        };
        let (mut bad, mut good) = (throat(2), throat(1));
        bad.ear.unpack = |_, _, _| panic!("trame piégée");
        speak(&voices, 0, 20);
        (0..20).for_each(|nth| voices.push(2, Voice { nth, sound: vec![nth as u8 + 1; 40] }));
        assert_eq!(ears(&mut bad, 10), Vec2::ZERO);
        assert!(bad.ear.broken && bad.ear.unpacker.is_none());
        bad.ear.unpack = |_, _, _| panic!("on ne devait plus rien ouvrir");
        assert_eq!(ears(&mut bad, 10), Vec2::ZERO);
        assert!(ears(&mut good, 15).x > 0.12, "les autres s'entendent toujours");
    }

    /// Quelqu'un touche aux files au moment où la carte son y vient : rien ne se joue, mais chaque oreille garde sa place.
    #[test]
    fn a_missed_turn_never_swaps_the_ears() {
        let knobs = Arc::new(Knobs::default());
        knobs.set(vec2(1.0, 0.0));
        let voices = Voices::default();
        // La place 200 n'existe pas : regarder y échoue toujours, comme quand le verrou est pris.
        let mut t = Throat { voices: voices.clone(), who: 200, knobs, probe: false }.decoder();
        for n in 1..=7 {
            assert_eq!(t.next(), Some(0.0));
            assert_eq!(t.k % 2, n % 2, "après {n} échantillons");
        }
        t.next();
        t.from.who = 1;
        speak(&voices, 0, 20);
        let heard = ears(&mut t, 15);
        assert!(heard.x > 0.12 && heard.y == 0.0, "{heard}");
    }

    #[test]
    fn no_click_at_either_end() {
        let knobs = Arc::new(Knobs::default());
        knobs.set(Vec2::ONE);
        let voices = Voices::default();
        speak(&voices, 0, 10);
        let t = Throat { voices, who: 1, knobs, probe: false }.decoder();
        let left: Vec<f32> = t.take(FRAME * 2 * 16).step_by(2).collect();
        // Un son de 200 Hz à cette force ne bouge jamais plus vite que cela d'un échantillon à l'autre.
        let jump = left.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.04, "{jump}");
    }

    #[test]
    fn left_is_left() {
        assert!(pan(1.0, -1.0).x > pan(1.0, -1.0).y && pan(1.0, 1.0).y > pan(1.0, 1.0).x);
        assert!((pan(1.0, 0.0).length() - pan(1.0, 1.0).length()).abs() < 1e-5, "aussi fort de face que de côté");
        assert_eq!(pan(0.0, 0.7), Vec2::ZERO);
    }
}
