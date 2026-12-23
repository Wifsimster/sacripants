//! De la voix aux trames, et retour : Opus, vingt millisecondes à la fois, en mono à 48 kHz. La musique que l'on passe à
//! l'autoradio prend le même chemin, avec plus d'octets.

use game::talk::{MAX_MUSIC, MAX_VOICE, VOICE_MS};
use net::Slice;
use opus_pure::{Application, OpusDecoder, OpusEncoder, Signal, packet};

pub const RATE: u32 = 48_000;
/// Échantillons dans une trame.
pub const FRAME: usize = RATE as usize / 1000 * VOICE_MS;

pub type Pcm = [f32; FRAME];

/// De quoi faire des trames, et les octets que l'hôte accepte dans chacune.
pub struct Packer(OpusEncoder, usize);

impl Packer {
    /// Une voix claire à 24 kbit/s, et dans chaque trame de quoi rattraper la précédente si elle s'est perdue.
    pub fn new() -> Option<Self> {
        let mut opus = OpusEncoder::new(RATE as i32, 1, Application::Voip).ok()?;
        (opus.bitrate_bps, opus.complexity) = (24_000, 5);
        (opus.use_inband_fec, opus.packet_loss_perc) = (true, 10);
        Some(Self(opus, MAX_VOICE))
    }

    /// De la musique à 64 kbit/s, graves et aigus compris.
    pub fn music() -> Option<Self> {
        let mut opus = OpusEncoder::new(RATE as i32, 1, Application::Audio).ok()?;
        (opus.bitrate_bps, opus.signal_type) = (64_000, Some(Signal::Music));
        Some(Self(opus, MAX_MUSIC))
    }

    /// Jamais plus long que ce que l'hôte accepte. `None` si le codec n'en veut pas.
    pub fn pack(&mut self, pcm: &Pcm) -> Option<Vec<u8>> {
        let mut out = vec![0; self.1];
        let n = self.0.encode(pcm, FRAME, &mut out).ok()?;
        out.truncate(n);
        proper(&out, self.1).then_some(out)
    }
}

/// Une trame comme les nôtres : une seule, mono, de vingt millisecondes. Le reste vient d'ailleurs, et n'est pas ouvert.
fn proper(p: &[u8], most: usize) -> bool {
    !p.is_empty()
        && p.len() <= most
        && packet::frame_count(p).is_ok_and(|n| n == 1)
        && packet::channels(p).is_ok_and(|n| n == 1)
        && packet::samples(p, RATE as i32).is_ok_and(|n| n == FRAME)
}

pub struct Unpacker(OpusDecoder, usize);

impl Unpacker {
    pub fn new() -> Option<Self> {
        Some(Self(OpusDecoder::new(RATE as i32, 1).ok()?, MAX_VOICE))
    }

    pub fn music() -> Option<Self> {
        Some(Self(Self::new()?.0, MAX_MUSIC))
    }

    /// Remplit la trame. Faux s'il n'y a rien à dire.
    pub fn unpack(&mut self, slice: &Slice, out: &mut Pcm) -> bool {
        let done = match slice {
            Slice::Rest => return false,
            Slice::Sound(p) if proper(p, self.1) => self.0.decode(p, FRAME, out),
            Slice::Hole(Some(p)) if proper(p, self.1) => self.0.decode_fec(p, FRAME, out),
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
        while self.at < 1.0 {
            out.push(between(self.last, self.at as f32));
            self.at += self.step;
        }
        self.at -= 1.0;
    }
}

/// La courbe qui passe par ces quatre points, à cet endroit entre les deux du milieu.
pub fn between([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    let bend = (3.0 * (b - c) + d - a) * t + 2.0 * a - 5.0 * b + 4.0 * c - d;
    b + 0.5 * t * (c - a + t * bend)
}

/// Ramène un morceau à 48 kHz. Une cymbale monte bien plus haut qu'une voix : chaque échantillon s'y calcule sur tous ses
/// voisins, avec des poids préparés d'avance pour chacune des places qu'il peut occuper entre deux d'entre eux.
pub struct Sieve {
    weights: Vec<f32>,
    /// Voisins regardés, places possibles, et de combien de places on avance à chaque fois.
    wide: usize,
    places: usize,
    step: usize,
    at: usize,
    past: Vec<f32>,
}

impl Sieve {
    pub fn new(rate: u32) -> Self {
        use std::f64::consts::PI;
        // Au vingt-cinquième près, personne n'entend la différence, et la table reste petite.
        let rate = ((rate + 12) / 25 * 25).max(8_000);
        let common = {
            let (mut a, mut b) = (rate, RATE);
            while b > 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let (places, step) = ((RATE / common) as usize, (rate / common) as usize);
        // Un peu en dessous de ce que la plus lente des deux cadences sait porter.
        let top = (f64::from(RATE) / f64::from(rate)).min(1.0) * 0.93;
        let wide = 32 * rate.div_ceil(RATE) as usize;
        let mut weights = Vec::with_capacity(places * wide);
        for place in 0..places {
            let one = |k: usize| {
                let d = k as f64 - (wide / 2 - 1) as f64 - place as f64 / places as f64;
                let x = PI * d * top;
                let round = 2.0 * PI * d / wide as f64;
                let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
                sinc * (0.42 + 0.5 * round.cos() + 0.08 * (2.0 * round).cos())
            };
            let all: f64 = (0..wide).map(one).sum();
            weights.extend((0..wide).map(|k| (one(k) / all) as f32));
        }
        Self { weights, wide, places, step, at: 0, past: vec![0.0; wide] }
    }

    pub fn push(&mut self, sound: &[f32], out: &mut Vec<f32>) {
        self.past.extend(sound);
        let mut from = 0;
        while from + self.wide < self.past.len() {
            let weights = &self.weights[self.at * self.wide..][..self.wide];
            out.push(weights.iter().zip(&self.past[from..]).map(|(w, x)| w * x).sum());
            self.at += self.step;
            from += self.at / self.places;
            self.at %= self.places;
        }
        // Il peut avoir sauté un peu plus loin que ce qui est arrivé : il en faut toujours assez derrière.
        self.past.drain(..from.min(self.past.len()));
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
                let mut out = [0; MAX_MUSIC];
                let pcm = tone(k, 90.0 + (k * k) as f32, 0.1 + 0.8 * (k % 7) as f32 / 7.0);
                if let Ok(n) = opus.encode(&pcm, FRAME, &mut out) {
                    real.push(out[..n].to_vec());
                }
            }
        }
        // Les seize allures dont une trame seule de vingt millisecondes peut se réclamer.
        let heads: Vec<u8> = (0..=255u8).filter(|h| proper(&[*h, 0, 0], MAX_MUSIC)).collect();
        // Celui de la musique ouvre tout ce qu'ouvre celui des voix, et des trames plus longues.
        let (mut b, mut out, mut opened) = (Unpacker::music().unwrap(), [0.0; FRAME], 0);
        let start = Instant::now();
        for k in 0..most {
            if k % 64 == 0 && start.elapsed() > long {
                break;
            }
            let mut p = match roll() % 3 {
                0 => (0..roll() % (MAX_MUSIC + 20)).map(|_| roll() as u8).collect(),
                _ => real[roll() % real.len()].clone(),
            };
            for _ in 0..roll() % 6 {
                let n = p.len().max(1);
                if let Some(x) = p.get_mut(roll() % n) {
                    *x = [0, 0xff, roll() as u8, *x ^ 1 << (roll() % 8)][roll() % 4];
                }
            }
            if roll() % 3 == 0 {
                p.truncate(roll() % MAX_MUSIC);
            }
            // Une fois sur deux, l'en-tête dit juste : le reste n'en est que plus trompeur.
            if let Some(head) = p.first_mut().filter(|_| roll() % 2 == 0) {
                *head = heads[roll() % heads.len()];
            }
            opened += proper(&p, MAX_MUSIC) as usize;
            let slice = match roll() % 8 {
                0 => Slice::Hole(None),
                1 | 2 => Slice::Hole(Some(p)),
                _ => Slice::Sound(p),
            };
            b.unpack(&slice, &mut out);
            assert!(out.iter().all(|s| s.abs() <= 1.0), "{slice:?}");
            if roll() % 500 == 0 {
                b = Unpacker::music().unwrap();
            }
        }
        opened
    }

    /// Rien de bricolé n'arrive au décodeur jusqu'à lui faire du mal. Trois secondes au plus, et toujours les mêmes trames.
    #[test]
    fn hostile_packets_are_only_noise() {
        assert!(!proper(&[], MAX_VOICE) && !proper(&[0; MAX_VOICE + 1], MAX_VOICE));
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

    /// Trois notes à la fois, dont une très haute, et du bruit : ce qui en sort leur ressemble, et tient dans la trame.
    #[test]
    fn music_keeps_its_highs_and_its_size() {
        let chord = |k: usize| -> Pcm {
            let (low, mid, high) = (tone(k, 110.0, 0.3), tone(k, 1_760.0, 0.2), tone(k, 9_000.0, 0.1));
            std::array::from_fn(|n| low[n] + mid[n] + high[n])
        };
        let (mut a, mut b, mut out) = (Packer::music().unwrap(), Unpacker::music().unwrap(), [0.0; FRAME]);
        let (mut size, mut all) = (0, vec![]);
        for k in 0..100 {
            let p = a.pack(&chord(k)).unwrap();
            size += p.len();
            assert!(b.unpack(&Slice::Sound(p), &mut out));
            all.extend(out);
        }
        assert!((100..=MAX_MUSIC * 100).contains(&size) && size / 100 < 200, "{} octets par trame", size / 100);
        // La force de chaque note, une fois séparée des autres.
        let force = |hz: f32| {
            let part = &all[RATE as usize / 2..RATE as usize * 3 / 2];
            let turn = |n: usize| TAU * hz * n as f32 / RATE as f32;
            let (x, y) = part.iter().enumerate().fold((0.0, 0.0), |(x, y), (n, s)| (x + s * turn(n).cos(), y + s * turn(n).sin()));
            2.0 * (x * x + y * y).sqrt() / part.len() as f32
        };
        for (hz, want) in [(110.0, 0.3), (1_760.0, 0.2), (9_000.0, 0.1)] {
            assert!((force(hz) - want).abs() < want * 0.2, "{hz} Hz : {} au lieu de {want}", force(hz));
        }
        assert!(Unpacker::new().unwrap().0.decode(&[], FRAME, &mut out).is_ok());
        let mut dice = 7u32;
        for _ in 0..200 {
            let noise = std::array::from_fn(|_| {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (dice >> 16) as f32 / 16384.0 - 2.0
            });
            assert!((1..=MAX_MUSIC).contains(&a.pack(&noise).unwrap().len()), "même un vacarme deux fois trop fort");
        }
    }

    #[test]
    fn any_song_ends_up_at_the_same_pace_without_losing_its_shine() {
        for rate in [8_000, 11_025, 22_050, 32_000, 44_100, 48_000, 88_200, 96_000, 192_000, 44_056] {
            for hz in [300.0, 3_000.0, 10_000.0] {
                if hz > rate as f32 * 0.4 {
                    continue;
                }
                let (mut s, mut out) = (Sieve::new(rate), vec![]);
                let sound: Vec<f32> =
                    (0..rate).map(|n| (std::f64::consts::TAU * hz as f64 * n as f64 / rate as f64).sin() as f32 * 0.5).collect();
                // Par morceaux de toutes les tailles, comme les rendent les décodeurs.
                sound.chunks(577).for_each(|c| s.push(c, &mut out));
                assert!((out.len() as i32 - RATE as i32).abs() < 60, "{rate} : {}", out.len());
                let middle = &out[4_800..43_200];
                let rises = middle.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32;
                assert!((rises - hz * 0.8).abs() < 2.0 + hz * 0.0004, "{rate}, {hz} Hz : {rises} périodes");
                assert!((loudness(middle) - 0.3535).abs() < 0.01, "{rate}, {hz} Hz : {}", loudness(middle));
            }
        }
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
