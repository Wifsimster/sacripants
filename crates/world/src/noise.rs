//! Bruit et hasard reproductibles : la même île pour tout le monde, sans rien envoyer sur le réseau.

/// Petit générateur à graine.
#[derive(Clone, Debug)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761) ^ 0x9e37_79b9)
    }
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
    pub fn index(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.index(from.len())]
    }
}

pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x27d4_eb2d);
    h ^= h >> 13;
    (h >> 8) as f32 / 16_777_216.0
}

pub fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let x = ((v - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn mix(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}

/// Bruit de valeur, entre 0 et 1.
pub fn value(x: f32, y: f32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (i as i32, j as i32);
    let a = mix(hash(i, j, seed), hash(i + 1, j, seed), sx);
    let b = mix(hash(i, j + 1, seed), hash(i + 1, j + 1, seed), sx);
    mix(a, b, sy)
}

/// Plusieurs octaves, entre 0 et 1.
pub fn waves(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut weight, mut all, mut f) = (0.0, 1.0, 0.0, 1.0);
    for k in 0..octaves {
        sum += value(x * f + k as f32 * 17.3, y * f + k as f32 * 9.1, seed + k) * weight;
        all += weight;
        weight *= 0.5;
        f *= 2.03;
    }
    sum / all
}
