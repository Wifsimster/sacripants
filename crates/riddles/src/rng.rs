//! Générateur pseudo-aléatoire maison (SplitMix64).
//!
//! Écrit ici plutôt que pris dans `rand` pour une raison précise : une énigme est identifiée par sa
//! graine, donc la suite tirée doit rester identique d'une version à l'autre du jeu.

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // Un premier tour évite que des graines voisines donnent des premiers tirages voisins.
        let mut rng = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Entier dans `0..n`. `n` doit être non nul.
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "tirage dans un ensemble vide");
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }

    /// Entier dans `lo..=hi`.
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        assert!(lo <= hi, "bornes inversées : {lo}..={hi}");
        lo + self.below((hi - lo + 1) as usize) as i64
    }

    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn float(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }

    /// `n` éléments distincts (par position) dans un ordre aléatoire.
    pub fn sample<T: Clone>(&mut self, items: &[T], n: usize) -> Vec<T> {
        assert!(n <= items.len(), "échantillon plus grand que la source");
        let mut idx: Vec<usize> = (0..items.len()).collect();
        for i in 0..n {
            let j = i + self.below(items.len() - i);
            idx.swap(i, j);
        }
        idx[..n].iter().map(|&i| items[i].clone()).collect()
    }
}
