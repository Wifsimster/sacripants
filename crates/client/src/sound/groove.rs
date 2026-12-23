//! Le morceau de quelqu'un, tel que la carte son le boit à l'autoradio.
//!
//! Il arrive en direct, au rythme de l'ordinateur qui l'envoie, et ce rythme n'est jamais tout à fait celui d'ici. Plutôt
//! que de sauter un bout ou d'en répéter un, on joue un tout petit peu plus vite ou plus lentement : personne ne l'entend.

use std::num::NonZero;
use std::time::Duration;

use bevy::audio::{ChannelCount, Decodable, SampleRate, Source};
use bevy::prelude::*;
use game::PlayerId;
use net::{Slice, Voices};

use crate::voice::codec::{FRAME, Pcm, RATE, Unpacker, between};
use crate::voice::throat::Ear;

/// Au plus, quatre millièmes de plus ou de moins : un quinzième de demi-ton.
const BEND: f64 = 0.004;
/// Ce que chaque trame d'avance en trop, ou en moins, change à l'allure ; en deçà de deux, on ne touche à rien.
const PER_FRAME: f64 = 0.0005;
const EASY: isize = 2;

#[derive(Asset, TypePath, Clone)]
pub struct Groove {
    pub tunes: Voices,
    pub who: PlayerId,
    /// Les essais mesurent ce qui arrive.
    pub probe: bool,
}

impl Decodable for Groove {
    type Decoder = Needle;
    fn decoder(&self) -> Needle {
        self.tunes.join(self.who);
        Needle {
            from: self.clone(),
            ear: Ear::new(Unpacker::music),
            pcm: [0.0; FRAME],
            k: FRAME,
            pace: 1.0,
            at: 0.0,
            last: [0.0; 4],
            probe: Probe::default(),
        }
    }
}

pub struct Needle {
    from: Groove,
    ear: Ear,
    pcm: Pcm,
    k: usize,
    /// L'allure, et où l'on en est entre deux échantillons.
    pace: f64,
    at: f64,
    last: [f32; 4],
    probe: Probe,
}

/// L'allure qui ramène doucement l'avance à ce qu'elle doit être.
fn pace(spare: isize) -> f64 {
    if spare.abs() <= EASY { 1.0 } else { 1.0 + (spare as f64 * PER_FRAME).clamp(-BEND, BEND) }
}

impl Needle {
    /// L'échantillon suivant, tel qu'il est arrivé. `None` si quelqu'un d'autre touche à la file en ce moment.
    fn pull(&mut self) -> Option<f32> {
        if self.k >= FRAME {
            let slice = self.from.tunes.pop(self.from.who)?;
            self.pace = pace(self.from.tunes.spare(self.from.who));
            self.k = match self.ear.open(self.from.who, slice, &mut self.pcm) {
                Some((slice, loud)) => {
                    if self.from.probe {
                        self.probe.see(self.from.who, &slice, loud, self.pace);
                    }
                    0
                }
                // On repasse dans cinq millisecondes.
                None => FRAME - RATE as usize / 200,
            };
        }
        self.k += 1;
        Some(self.pcm[self.k - 1])
    }
}

impl Iterator for Needle {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        while self.at >= 1.0 {
            // Un échantillon tenu un instant de plus ne s'entend pas ; un zéro au milieu d'une note, si.
            let x = self.pull().unwrap_or(self.last[3]);
            self.last = [self.last[1], self.last[2], self.last[3], x];
            self.at -= 1.0;
        }
        let x = between(self.last, self.at as f32);
        self.at += self.pace;
        Some(x)
    }
}

impl Source for Needle {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::MIN
    }
    fn sample_rate(&self) -> SampleRate {
        const RATE_HERE: NonZero<u32> = NonZero::new(RATE).unwrap();
        RATE_HERE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Le témoin des essais : chaque seconde de musique, ce qui est arrivé et ce qui manquait.
#[derive(Default)]
struct Probe {
    frames: u32,
    holes: u32,
    loud: f32,
}

impl Probe {
    fn see(&mut self, who: PlayerId, slice: &Slice, loud: f32, pace: f64) {
        (self.frames, self.loud) = (self.frames + 1, self.loud + loud);
        self.holes += matches!(slice, Slice::Hole(_)) as u32;
        if self.frames == 50 {
            info!("musique de {who} : 50 trames, {} trous, force {:.4}, allure {pace:.4}", self.holes, self.loud / 50.0);
            *self = Self::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use game::Voice;

    use super::*;
    use crate::voice::codec::{Packer, loudness};

    /// Une note tenue, qui commence à cette trame-là.
    fn send(tunes: &Voices, packer: &mut Packer, frames: std::ops::Range<u16>) {
        for nth in frames {
            let turn = |n: usize| std::f32::consts::TAU * 440.0 * (nth as usize * FRAME + n) as f32 / RATE as f32;
            tunes.push(1, Voice { nth, sound: packer.pack(&std::array::from_fn(|n| turn(n).sin() * 0.4)).unwrap() });
        }
    }

    fn hear(n: &mut Needle, frames: usize) -> Vec<f32> {
        n.take(frames * FRAME).collect()
    }

    #[test]
    fn it_waits_for_its_lead_then_plays_without_a_hole() {
        let (tunes, mut packer) = (Voices::tunes(), Packer::music().unwrap());
        let mut n = Groove { tunes: tunes.clone(), who: 1, probe: false }.decoder();
        send(&tunes, &mut packer, 0..10);
        assert_eq!(loudness(&hear(&mut n, 5)), 0.0, "deux cents millisecondes ne suffisent pas");
        send(&tunes, &mut packer, 10..15);
        for nth in 15..80 {
            let heard = loudness(&hear(&mut n, 1));
            assert!(nth < 18 || (heard - 0.283).abs() < 0.02, "{nth} : {heard}");
            send(&tunes, &mut packer, nth..nth + 1);
        }
        // Fini : tout s'éteint sans claquer, et rien ne reste en l'air.
        tunes.push(1, Voice { nth: 80, sound: vec![] });
        let end = hear(&mut n, 30);
        let jump = end.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.05, "{jump}");
        assert_eq!(loudness(&end[25 * FRAME..]), 0.0);
    }

    /// Une seconde d'avance de trop, ou une horloge qui traîne : l'allure change à peine, la hauteur ne bouge pas à
    /// l'oreille, et pas une trame n'est sautée.
    #[test]
    fn too_much_lead_is_used_up_without_anyone_noticing() {
        assert_eq!((pace(0), pace(2), pace(-2)), (1.0, 1.0, 1.0));
        assert!(pace(4) > 1.001 && pace(-4) < 0.999 && pace(500) == 1.0 + BEND && pace(-500) == 1.0 - BEND);
        let (tunes, mut packer) = (Voices::tunes(), Packer::music().unwrap());
        let mut n = Groove { tunes: tunes.clone(), who: 1, probe: false }.decoder();
        send(&tunes, &mut packer, 0..60);
        let mut all = vec![];
        for nth in 60..700 {
            all.extend(hear(&mut n, 1));
            send(&tunes, &mut packer, nth..nth + 1);
        }
        assert!(n.pace > 1.003, "{}", n.pace);
        let after = &all[100 * FRAME..];
        let jump = after.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.03, "aucun accroc : {jump}");
        let rises = after.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32 / (after.len() as f32 / RATE as f32);
        assert!((440.0..443.0).contains(&rises), "{rises} Hz");
        // Il en reste moins qu'au début : douze secondes à quatre millièmes en ont mangé deux ou trois.
        assert!((40..45).contains(&tunes.spare(1)), "{}", tunes.spare(1));
    }
}
