//! De la voix aux trames, et retour : Opus, vingt millisecondes à la fois, en mono à 48 kHz.

use game::talk::{MAX_VOICE, VOICE_MS};
use net::Slice;
use opus_pure::{Application, OpusDecoder, OpusEncoder, packet};

pub const RATE: u32 = 48_000;
/// Échantillons dans une trame.
pub const FRAME: usize = RATE as usize / 1000 * VOICE_MS;

pub type Pcm = [f32; FRAME];

/// Une voix claire à 24 kbit/s, et dans chaque trame de quoi rattraper la précédente si elle s'est perdue.
pub struct Packer(OpusEncoder);

impl Packer {
    pub fn new() -> Option<Self> {
        let mut opus = OpusEncoder::new(RATE as i32, 1, Application::Voip).ok()?;
        (opus.bitrate_bps, opus.complexity) = (24_000, 5);
        (opus.use_inband_fec, opus.packet_loss_perc) = (true, 10);
        Some(Self(opus))
    }

    /// Jamais plus long que ce que l'hôte accepte. `None` si le codec n'en veut pas.
    pub fn pack(&mut self, pcm: &Pcm) -> Option<Vec<u8>> {
        let mut out = [0; MAX_VOICE];
        let n = self.0.encode(pcm, FRAME, &mut out).ok()?;
        out.get(..n).filter(|p| proper(p)).map(<[u8]>::to_vec)
    }
}

/// Une trame comme les nôtres : une seule, mono, de vingt millisecondes. Le reste vient d'ailleurs, et n'est pas ouvert.
fn proper(p: &[u8]) -> bool {
    !p.is_empty()
        && p.len() <= MAX_VOICE
        && packet::frame_count(p).is_ok_and(|n| n == 1)
        && packet::channels(p).is_ok_and(|n| n == 1)
        && packet::samples(p, RATE as i32).is_ok_and(|n| n == FRAME)
}

pub struct Unpacker(OpusDecoder);

impl Unpacker {
    pub fn new() -> Option<Self> {
        OpusDecoder::new(RATE as i32, 1).ok().map(Self)
    }

    /// Remplit la trame. Faux s'il n'y a rien à dire.
    pub fn unpack(&mut self, slice: &Slice, out: &mut Pcm) -> bool {
        let done = match slice {
            Slice::Rest => return false,
            Slice::Sound(p) if proper(p) => self.0.decode(p, FRAME, out),
            Slice::Hole(Some(p)) if proper(p) => self.0.decode_fec(p, FRAME, out),
            _ => self.0.decode(&[], FRAME, out),
        };
        if !done.is_ok_and(|n| n == FRAME) {
            out.fill(0.0);
        }
        for s in out.iter_mut() {
            *s = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 };
        }
        true
    }
}

/// La force d'une trame.
pub fn loudness(pcm: &[f32]) -> f32 {
    (pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len().max(1) as f32).sqrt()
}

/// Un micro chuchote, un autre hurle : chacun est ramené doucement à la même force, sans jamais gonfler le silence.
pub struct Leveler {
    loud: f32,
    gain: f32,
}

impl Leveler {
    const AIM: f32 = 0.11;
    /// En dessous, ce n'est pas une voix.
    const HUSH: f32 = 0.004;

    pub fn new() -> Self {
        Self { loud: Self::AIM / 2.0, gain: 2.0 }
    }

    pub fn even(&mut self, pcm: &mut Pcm) {
        let now = loudness(pcm);
        if now > Self::HUSH {
            self.loud += (now - self.loud) * if now > self.loud { 0.25 } else { 0.015 };
        }
        let (from, to) = (self.gain, (Self::AIM / self.loud.max(Self::HUSH)).clamp(0.15, 8.0));
        self.gain = to;
        for (k, s) in pcm.iter_mut().enumerate() {
            let x = *s * (from + (to - from) * k as f32 / FRAME as f32);
            // Un éclat de voix s'arrondit au lieu de craquer.
            *s = if x.abs() > 0.7 { (0.7 + 0.3 * ((x.abs() - 0.7) / 0.3).tanh()).copysign(x) } else { x };
        }
    }
}

/// Ramène un micro à 48 kHz, quelle que soit sa cadence, en passant une courbe par les quatre points les plus proches.
pub struct Resampler {
    step: f64,
    at: f64,
    last: [f32; 4],
    /// Au-delà de deux fois trop rapide, on fait d'abord la moyenne de tant d'échantillons.
    group: u32,
    sum: (f32, u32),
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        let group = (rate / RATE).max(1);
        Self { step: f64::from(rate / group) / f64::from(RATE), at: 0.0, last: [0.0; 4], group, sum: (0.0, 0) }
    }

    pub fn push(&mut self, x: f32, out: &mut Vec<f32>) {
        self.sum = (self.sum.0 + x, self.sum.1 + 1);
        if self.sum.1 < self.group {
            return;
        }
        let x = std::mem::take(&mut self.sum).0 / self.group as f32;
        self.last = [self.last[1], self.last[2], self.last[3], x];
        let [a, b, c, d] = self.last;
        while self.at < 1.0 {
            let t = self.at as f32;
            let bend = (3.0 * (b - c) + d - a) * t + 2.0 * a - 5.0 * b + 4.0 * c - d;
            out.push(b + 0.5 * t * (c - a + t * bend));
            self.at += self.step;
        }
        self.at -= 1.0;
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;
    use std::time::{Duration, Instant};

    use super::*;

    fn tone(k: usize, hz: f32, loud: f32) -> Pcm {
        std::array::from_fn(|n| (TAU * hz * (k * FRAME + n) as f32 / RATE as f32).sin() * loud)
    }

    /// Quatre syllabes par seconde : un son qui ne varie pas n'est pas une voix, et le codec ne le secourt pas.
    #[test]
    fn a_voice_comes_out_as_it_went_in_even_with_a_frame_lost() {
        let mut a = Packer::new().unwrap();
        let said: Vec<Pcm> = (0..80)
            .map(|k| {
                let mut pcm = tone(k, 180.0, 0.3);
                pcm.iter_mut().zip(tone(k, 4.0, 1.0)).for_each(|(s, swell)| *s *= swell.max(0.0));
                pcm
            })
            .collect();
        let all: Vec<Vec<u8>> = said.iter().map(|pcm| a.pack(pcm).unwrap()).collect();
        let size = all.iter().map(Vec::len).sum::<usize>() / all.len();
        assert!(size < 80, "{size} octets par trame");
        // Celle-ci tombe pendant que la voix monte : rien, avant elle, ne permet de la deviner.
        const LOST: usize = 52;
        let hear = |hole: Slice| {
            let (mut b, mut out) = (Unpacker::new().unwrap(), [0.0; FRAME]);
            for (k, p) in all.iter().enumerate().take(LOST + 1) {
                let whole = Slice::Sound(p.clone());
                assert!(b.unpack(if k == LOST { &hole } else { &whole }, &mut out));
                let (loud, want) = (loudness(&out), loudness(&said[k]));
                assert!(k == LOST || (loud - want).abs() < 0.06, "trame {k} : {loud} au lieu de {want}");
            }
            loudness(&out)
        };
        let whole = hear(Slice::Sound(all[LOST].clone()));
        let saved = hear(Slice::Hole(Some(all[LOST + 1].clone())));
        let guessed = hear(Slice::Hole(None));
        assert!(whole > 0.05 && saved > whole * 0.7, "la trame suivante apporte de quoi la refaire : {whole}, {saved}");
        assert!(guessed < saved, "sans elle, on prolonge ce qui précède : {guessed}");
        assert!(!Unpacker::new().unwrap().unpack(&Slice::Rest, &mut [0.0; FRAME]));
    }

    #[test]
    fn the_loudest_scream_still_fits() {
        let mut a = Packer::new().unwrap();
        let mut dice = 7u32;
        for _ in 0..200 {
            let pcm = std::array::from_fn(|_| {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (dice >> 16) as f32 / 32768.0 - 1.0
            });
            assert!((1..=MAX_VOICE).contains(&a.pack(&pcm).unwrap().len()));
        }
    }

    /// Malmène le décodeur, sans filet : une panique ici fait échouer l'essai. Rend combien de trames il a ouvertes.
    fn maul(mut dice: u64, most: usize, long: Duration) -> usize {
        let mut roll = || {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            (dice >> 20) as usize
        };
        // De vraies trames, de tout ce que ce codec sait faire : voix ou musique, grave ou large, pauvre ou riche.
        let mut real: Vec<Vec<u8>> = vec![];
        for (kind, rate, fec) in [(Application::Voip, 24_000, true), (Application::Voip, 8_000, true), (Application::Audio, 60_000, false)]
        {
            let mut opus = OpusEncoder::new(RATE as i32, 1, kind).unwrap();
            (opus.bitrate_bps, opus.use_inband_fec, opus.packet_loss_perc) = (rate, fec, if fec { 20 } else { 0 });
            for k in 0..60 {
                let mut out = [0; MAX_VOICE];
                let pcm = tone(k, 90.0 + (k * k) as f32, 0.1 + 0.8 * (k % 7) as f32 / 7.0);
                if let Ok(n) = opus.encode(&pcm, FRAME, &mut out) {
                    real.push(out[..n].to_vec());
                }
            }
        }
        // Les seize allures dont une trame seule de vingt millisecondes peut se réclamer.
        let heads: Vec<u8> = (0..=255u8).filter(|h| proper(&[*h, 0, 0])).collect();
        let (mut b, mut out, mut opened) = (Unpacker::new().unwrap(), [0.0; FRAME], 0);
        let start = Instant::now();
        for k in 0..most {
            if k % 64 == 0 && start.elapsed() > long {
                break;
            }
            let mut p = match roll() % 3 {
                0 => (0..roll() % (MAX_VOICE + 20)).map(|_| roll() as u8).collect(),
                _ => real[roll() % real.len()].clone(),
            };
            for _ in 0..roll() % 6 {
                let n = p.len().max(1);
                if let Some(x) = p.get_mut(roll() % n) {
                    *x = [0, 0xff, roll() as u8, *x ^ 1 << (roll() % 8)][roll() % 4];
                }
            }
            if roll() % 3 == 0 {
                p.truncate(roll() % MAX_VOICE);
            }
            // Une fois sur deux, l'en-tête dit juste : le reste n'en est que plus trompeur.
            if let Some(head) = p.first_mut().filter(|_| roll() % 2 == 0) {
                *head = heads[roll() % heads.len()];
            }
            opened += proper(&p) as usize;
            let slice = match roll() % 8 {
                0 => Slice::Hole(None),
                1 | 2 => Slice::Hole(Some(p)),
                _ => Slice::Sound(p),
            };
            b.unpack(&slice, &mut out);
            assert!(out.iter().all(|s| s.abs() <= 1.0), "{slice:?}");
            if roll() % 500 == 0 {
                b = Unpacker::new().unwrap();
            }
        }
        opened
    }

    /// Rien de bricolé n'arrive au décodeur jusqu'à lui faire du mal. Trois secondes au plus, et toujours les mêmes trames.
    #[test]
    fn hostile_packets_are_only_noise() {
        assert!(!proper(&[]) && !proper(&[0; MAX_VOICE + 1]));
        let opened = maul(99, 40_000, Duration::from_secs(3));
        assert!(opened > 100, "{opened} trames abîmées sont allées jusqu'au décodeur");
    }

    /// Le même, longuement et au hasard, pour qui le demande : `cargo test -p sacripants -- --ignored five_minutes`.
    #[test]
    #[ignore = "dure cinq minutes"]
    fn hostile_packets_for_five_minutes() {
        let start = Instant::now();
        let mut opened = 0;
        for k in 1.. {
            let seed = std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos() as u64 | k;
            println!("{seed}");
            opened += maul(seed, usize::MAX, Duration::from_secs(20));
            if start.elapsed() > Duration::from_secs(300) {
                break;
            }
        }
        println!("{opened} trames ouvertes");
    }

    #[test]
    fn quiet_and_loud_microphones_meet() {
        for loud in [0.03, 0.15, 0.9] {
            let mut l = Leveler::new();
            let mut last = 0.0;
            for k in 0..400 {
                let mut pcm = tone(k, 200.0, loud);
                l.even(&mut pcm);
                last = loudness(&pcm);
                assert!(pcm.iter().all(|s| s.abs() <= 1.0));
            }
            assert!((0.08..0.15).contains(&last), "{loud} donne {last}");
        }
        let mut l = Leveler::new();
        (0..400).for_each(|k| l.even(&mut tone(k, 90.0, 0.002)));
        assert!(l.gain <= 2.1, "le souffle d'une pièce vide n'est pas gonflé");
    }

    #[test]
    fn any_microphone_ends_up_at_the_same_pace() {
        for rate in [8_000, 16_000, 44_100, 48_000, 96_000, 192_000] {
            let (mut r, mut out) = (Resampler::new(rate), vec![]);
            (0..rate).for_each(|n| r.push((TAU * 300.0 * n as f32 / rate as f32).sin() * 0.5, &mut out));
            assert!((out.len() as i32 - RATE as i32).abs() < 20, "{rate} : {}", out.len());
            let rises = out.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            assert!((299..=301).contains(&rises), "{rate} : {rises} périodes");
            assert!((loudness(&out) - 0.3535).abs() < 0.01, "{rate} : {}", loudness(&out));
        }
    }
}
