//! L'atelier des sons : tout est calculé au démarrage, il n'y a aucun fichier audio.

use std::f32::consts::{PI, TAU};

use world::noise::Dice;

pub const RATE: f32 = 44_100.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Wave {
    Sine,
    Tri,
    Saw,
    /// Carré adouci : consoles d'autrefois, sifflets.
    Square,
    /// Anche : accordéon, bêtes, voix.
    Reed,
}

impl Wave {
    /// `p` : la phase, de 0 à 1 ; `step` : ce dont elle avance à chaque échantillon.
    pub fn at(self, p: f32, step: f32) -> f32 {
        // Arrondit le saut des ondes anguleuses, sinon elles grésillent dans l'aigu.
        let blep = |p: f32| {
            if p < step {
                let x = p / step;
                x + x - x * x - 1.0
            } else if p > 1.0 - step {
                let x = (p - 1.0) / step;
                x * x + x + x + 1.0
            } else {
                0.0
            }
        };
        match self {
            Wave::Sine => (p * TAU).sin(),
            Wave::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
            Wave::Saw => 2.0 * p - 1.0 - blep(p),
            Wave::Square => ((p * TAU).sin() * 4.0).tanh() * 0.8,
            Wave::Reed => {
                let a = p * TAU;
                (a.sin() + 0.62 * (2.0 * a).sin() + 0.5 * (3.0 * a).sin() + 0.26 * (4.0 * a).sin() + 0.2 * (5.0 * a).sin()) * 0.45
            }
        }
    }
}

/// La fréquence d'une note MIDI.
pub fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// Un filtre à deux pôles : grave, bande, aigu.
#[derive(Clone, Copy, Default)]
pub struct Sieve {
    low: f32,
    band: f32,
}

impl Sieve {
    pub fn pass(&mut self, x: f32, hz: f32, q: f32) -> (f32, f32, f32) {
        let f = 2.0 * (PI * hz.clamp(10.0, RATE * 0.22) / RATE).sin();
        let mut out = (0.0, 0.0, 0.0);
        // Deux passes : stable même dans l'aigu.
        for _ in 0..2 {
            let f = f * 0.5;
            self.low += f * self.band;
            let high = x - self.low - self.band / q;
            self.band += f * high;
            out = (self.low, self.band, high);
        }
        out
    }
}

/// Enveloppes : `u` va de 0 à 1 sur la durée du son.
pub fn ping(u: f32) -> f32 {
    (1.0 - u) * (-4.5 * u).exp()
}
pub fn swell(u: f32) -> f32 {
    (PI * u).sin()
}
pub fn hold(u: f32) -> f32 {
    ((1.0 - u) * 8.0).min(1.0)
}

pub struct Clip {
    pub data: Vec<f32>,
    dice: Dice,
}

impl Clip {
    pub fn new(seconds: f32, seed: u32) -> Self {
        Self { data: vec![0.0; (seconds * RATE) as usize], dice: Dice::new(seed) }
    }

    fn spread(&self, at: f32, seconds: f32) -> (usize, usize) {
        let from = ((at * RATE) as usize).min(self.data.len());
        (from, ((seconds * RATE) as usize).min(self.data.len() - from))
    }

    /// Une note : hauteur et force suivent `u`, de 0 à 1.
    pub fn tone(mut self, at: f32, seconds: f32, amp: f32, wave: Wave, pitch: impl Fn(f32) -> f32, shape: impl Fn(f32) -> f32) -> Self {
        let (from, n) = self.spread(at, seconds);
        let mut p = 0.0;
        for k in 0..n {
            let u = k as f32 / n as f32;
            let step = pitch(u) / RATE;
            p = (p + step).fract();
            // Deux millièmes de seconde pour naître sans claquer.
            let soft = (k as f32 / (RATE * 0.002)).min(1.0) * ((n - k) as f32 / (RATE * 0.004)).min(1.0);
            self.data[from + k] += wave.at(p, step) * shape(u) * amp * soft;
        }
        self
    }

    /// Un souffle : du bruit passé au tamis autour de `band(u)` = (fréquence, finesse).
    pub fn hiss(mut self, at: f32, seconds: f32, amp: f32, band: impl Fn(f32) -> (f32, f32), shape: impl Fn(f32) -> f32) -> Self {
        let (from, n) = self.spread(at, seconds);
        let mut sieve = Sieve::default();
        for k in 0..n {
            let u = k as f32 / n as f32;
            let (hz, q) = band(u);
            let x = self.dice.next() * 2.0 - 1.0;
            let soft = (k as f32 / (RATE * 0.001)).min(1.0) * ((n - k) as f32 / (RATE * 0.004)).min(1.0);
            self.data[from + k] += sieve.pass(x, hz, q).1 * shape(u) * amp * soft;
        }
        self
    }

    /// Des grains de bruit semés au hasard : feu, foule, croquant.
    pub fn grains(mut self, at: f32, seconds: f32, amp: f32, count: usize, size: f32, hz: (f32, f32)) -> Self {
        for _ in 0..count {
            let when = at + self.dice.next() * seconds;
            let (f, a, s) = (self.dice.range(hz.0, hz.1), amp * self.dice.range(0.4, 1.0), size * self.dice.range(0.5, 1.4));
            self = self.hiss(when, s, a, move |_| (f, 2.5), ping);
        }
        self
    }

    /// Une corde pincée.
    pub fn pluck(mut self, at: f32, seconds: f32, amp: f32, note: f32, bright: f32) -> Self {
        let (from, n) = self.spread(at, seconds);
        let mut dice = std::mem::replace(&mut self.dice, Dice::new(0));
        string(&mut dice, note, bright, n, |k, v| self.data[from + k] += v * amp);
        self.dice = dice;
        self
    }

    /// Une barre ou une cloche : des partiels qui s'éteignent chacun à leur rythme.
    pub fn bell(mut self, at: f32, seconds: f32, amp: f32, base: f32, partials: &[(f32, f32, f32)]) -> Self {
        for (ratio, force, life) in partials {
            let f = base * ratio;
            let k = 1.0 / life.max(0.01);
            self = self.tone(at, seconds, amp * force, Wave::Sine, move |_| f, move |u| (-u * 4.0 * k).exp());
        }
        self
    }

    /// Coupe ce qui dépasse cette fréquence.
    pub fn dark(mut self, hz: f32) -> Self {
        let mut sieve = Sieve::default();
        for v in &mut self.data {
            *v = sieve.pass(*v, hz, 0.8).0;
        }
        self
    }

    /// Écrase les crêtes : plus gros, plus sale.
    pub fn crush(mut self, force: f32) -> Self {
        for v in &mut self.data {
            *v = (*v * force).tanh();
        }
        self
    }

    /// Une petite pièce autour du son.
    pub fn room(mut self, wet: f32, seconds: f32) -> Self {
        let mut r = Room::new(seconds);
        for v in &mut self.data {
            let (a, b) = r.pass(*v);
            *v += (a + b) * 0.5 * wet;
        }
        self
    }

    /// Ramène la crête à `peak`, puis fabrique le fichier.
    pub fn wav(mut self, peak: f32) -> Vec<u8> {
        level(&mut self.data, peak);
        wav(&self.data, 1)
    }

    /// Recolle la fin au début : le son peut tourner en boucle sans couture.
    pub fn looped(mut self, seam: f32) -> Self {
        let n = ((seam * RATE) as usize).min(self.data.len() / 2);
        let keep = self.data.len() - n;
        for k in 0..n {
            let u = k as f32 / n as f32;
            let tail = self.data[keep + k];
            self.data[k] = self.data[k] * (u * PI / 2.0).sin() + tail * (u * PI / 2.0).cos();
        }
        self.data.truncate(keep);
        self
    }
}

/// Corde de Karplus et Strong : un grain de bruit qui tourne dans un tuyau et s'y use.
pub fn string(dice: &mut Dice, note: f32, bright: f32, n: usize, mut out: impl FnMut(usize, f32)) {
    let period = RATE / hz(note);
    // Le tamis retarde d'un demi-échantillon : on accorde la corde en conséquence.
    let len = (period - 0.5).floor().max(2.0) as usize;
    let part = period - 0.5 - len as f32;
    let mut loop_ = vec![0.0f32; len];
    let mut last = 0.0;
    for v in &mut loop_ {
        let x = dice.next() * 2.0 - 1.0;
        last += (x - last) * bright;
        *v = last;
    }
    let mean = loop_.iter().sum::<f32>() / len as f32;
    let keep = 0.5_f32.powf(period / (RATE * 0.34)).min(0.9995);
    let (mut k, mut was, mut all) = (0, 0.0, 0.0);
    for i in 0..n {
        let v = loop_[k] - mean;
        let next = loop_[(k + 1) % len] - mean;
        // Un passe-tout pour la fraction de période.
        let mid = (v + next) * 0.5 * keep;
        let c = (1.0 - part) / (1.0 + part);
        let tuned = c * mid + was - c * all;
        (was, all) = (mid, tuned);
        loop_[k] = tuned + mean;
        k = (k + 1) % len;
        let end = ((n - i) as f32 / (RATE * 0.02)).min(1.0);
        out(i, v * end);
    }
}

/// Une réverbération simple : quatre échos inégaux qui se renvoient le son, un peu différents à gauche et à droite.
#[derive(Clone)]
pub struct Room {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    soft: [f32; 4],
    keep: f32,
}

impl Room {
    pub fn new(seconds: f32) -> Self {
        let sizes = [1557, 1911, 2467, 3011];
        Self { lines: sizes.map(|n| vec![0.0; n]), at: [0; 4], soft: [0.0; 4], keep: 0.001_f32.powf(0.05 / seconds.max(0.1)) }
    }
    pub fn pass(&mut self, x: f32) -> (f32, f32) {
        for k in 0..4 {
            let y = self.lines[k][self.at[k]];
            self.soft[k] += (y - self.soft[k]) * 0.45;
        }
        let v = self.soft;
        // Mélange de Hadamard : rien ne s'amplifie, tout se diffuse.
        let h = [v[0] + v[1] + v[2] + v[3], v[0] - v[1] + v[2] - v[3], v[0] + v[1] - v[2] - v[3], v[0] - v[1] - v[2] + v[3]];
        for k in 0..4 {
            let at = self.at[k];
            self.lines[k][at] = x + h[k] * 0.5 * self.keep;
            self.at[k] = (at + 1) % self.lines[k].len();
        }
        ((v[0] + v[2]) * 0.6, (v[1] + v[3]) * 0.6)
    }
}

pub fn level(data: &mut [f32], peak: f32) {
    let top = data.iter().fold(0.0_f32, |a, v| a.max(v.abs()));
    if top > 1e-6 {
        let k = peak / top;
        data.iter_mut().for_each(|v| *v *= k);
    }
}

/// Un fichier WAV en mémoire, seize bits.
pub fn wav(data: &[f32], channels: u16) -> Vec<u8> {
    let bytes = data.len() as u32 * 2;
    let rate = RATE as u32;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * channels as u32 * 2).to_le_bytes());
    out.extend((channels * 2).to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for v in data {
        out.extend(((v.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La fréquence d'un son simple, comptée à ses passages par zéro.
    fn heard(data: &[f32]) -> f32 {
        let ups = data.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        ups as f32 * RATE / data.len() as f32
    }

    #[test]
    fn notes_are_in_tune() {
        assert!((hz(69.0) - 440.0).abs() < 0.01);
        let a = Clip::new(1.0, 1).tone(0.0, 1.0, 1.0, Wave::Sine, |_| 440.0, |_| 1.0);
        assert!((heard(&a.data) - 440.0).abs() < 2.0);
        // Une corde sans ses harmoniques, une fois le bruit du départ passé.
        for note in [48.0, 60.0, 67.0, 76.0] {
            let s = Clip::new(1.2, 1).pluck(0.0, 1.2, 1.0, note, 0.9).dark(hz(note) * 1.1).dark(hz(note) * 1.1).dark(hz(note) * 1.1);
            let got = heard(&s.data[(RATE * 0.3) as usize..(RATE * 0.9) as usize]);
            assert!((got / hz(note) - 1.0).abs() < 0.03, "note {note} : {got} au lieu de {}", hz(note));
        }
    }

    #[test]
    fn a_loop_has_no_seam() {
        let c = Clip::new(2.0, 3).hiss(0.0, 2.0, 1.0, |_| (300.0, 0.7), |_| 1.0).looped(0.5);
        let steps: Vec<f32> = c.data.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        let most = steps[steps.len() / 2..].iter().fold(0.0_f32, |a, v| a.max(*v));
        assert!((c.data[0] - c.data[c.data.len() - 1]).abs() <= most * 1.5);
    }

    #[test]
    fn the_room_calms_down() {
        let mut r = Room::new(1.5);
        r.pass(1.0);
        let mut last = 0.0_f32;
        for k in 0..(RATE * 4.0) as usize {
            let (a, b) = r.pass(0.0);
            assert!(a.abs() < 2.0 && b.abs() < 2.0);
            if k > (RATE * 3.5) as usize {
                last = last.max(a.abs());
            }
        }
        assert!(last < 0.01, "{last}");
    }
}
