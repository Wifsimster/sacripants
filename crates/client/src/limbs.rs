//! Les membres : deux os, une articulation, et la main ou le pied va où on lui dit.
//! Et la démarche, où un pied posé ne glisse pas.
//!
//! Tout se mesure en corps d'adulte : un pantin fait 1 de haut avant d'être mis à sa taille.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use world::noise::{mix, smooth};

/// De la hanche au genou, puis du genou à la cheville. Les longueurs de `tools/models/lib/assets/people.ts`.
pub const LEG: [f32; 2] = [0.1, 0.1];
/// De l'épaule au coude, puis du coude au creux de la main.
pub const ARM: [f32; 2] = [0.08, 0.094];
/// La cheville, au-dessus de la semelle.
pub const ANKLE: f32 = 0.048;

/// Cinématique inverse à deux os. `to` est la cible vue de l'attache, `long` la longueur des os, `front` le côté
/// vers lequel le membre regarde quand il pend. `knee` vaut 1 pour un genou, qui pointe devant, et -1 pour un coude.
/// Rend l'orientation du premier os, qui pend le long de -y, et la flexion du second autour de son axe x.
/// Trop loin, le membre se tend vers la cible.
pub fn reach(to: Vec3, long: [f32; 2], front: Vec3, knee: f32) -> (Quat, f32) {
    let [a, b] = long;
    let dir = to.try_normalize().unwrap_or(Vec3::NEG_Y);
    let d = to.length().clamp((a - b).abs() + 0.004, (a + b) * 0.999);
    let x = front.cross(dir).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
    let hang = Quat::from_mat3(&Mat3::from_cols(x, -dir, x.cross(-dir)));
    let angle =
        |near: f32, side: f32, across: f32| ((near * near + side * side - across * across) / (2.0 * near * side)).clamp(-1.0, 1.0).acos();
    (hang * Quat::from_rotation_x(-knee * angle(d, a, b)), knee * (PI - angle(a, b, d)))
}

/// Les deux os d'un membre, posés dans la scène.
pub fn bones(root: Transform, (bone, bend): (Quat, f32), long: f32) -> [Transform; 2] {
    let first = root * Transform::from_rotation(bone);
    [first, first * Transform::from_xyz(0.0, -long, 0.0).with_rotation(Quat::from_rotation_x(bend))]
}

/// Un pied : où est la cheville, et de combien le talon se lève (la pointe, si c'est négatif).
#[derive(Clone, Copy, Default, Debug)]
pub struct Tread {
    pub at: Vec3,
    pub tip: f32,
}

impl Tread {
    /// Posé en `x`, `z`, et basculé sur la pointe ou sur le talon sans que l'appui bouge.
    pub fn on(x: f32, z: f32, tip: f32) -> Self {
        let pivot = if tip > 0.0 { 0.06 } else { -0.045 };
        let (s, c) = tip.sin_cos();
        Self { at: vec3(x, ANKLE * c + pivot * s, z + pivot * (1.0 - c) + ANKLE * s), tip }
    }
}

/// La longueur d'un cycle de marche, deux pas, en corps : plus on va vite, plus on allonge.
pub fn cycle(pace: f32, size: f32) -> f32 {
    let v = brisk(pace, size);
    0.28 + 0.2 * v.min(1.0) + 0.42 * (v - 1.0).max(0.0)
}

/// L'allure ressentie : un géant flâne là où un lutin galope.
pub fn brisk(pace: f32, size: f32) -> f32 {
    pace * 5.0 / size.sqrt()
}

/// Une démarche.
pub struct Gait {
    /// Ce que le corps parcourt en un cycle.
    pub long: f32,
    /// La part du cycle que chaque pied passe à terre.
    pub down: f32,
    /// 0 on marche, 1 on court : les deux pieds quittent le sol.
    pub run: f32,
    pub lift: f32,
}

impl Gait {
    pub fn new(pace: f32, size: f32) -> Self {
        let (long, v) = (cycle(pace, size), brisk(pace, size));
        let run = smooth(1.2, 4.2, v);
        Self { long, down: (mix(0.27, 0.31, run) / long).min(0.62), run, lift: mix(0.035, 0.1, run) }
    }
    /// Le pied à cet instant du cycle : 0 il se pose, `down` il quitte le sol.
    /// À terre, il recule exactement d'autant que le corps avance.
    pub fn tread(&self, x: f32, at: f32) -> Tread {
        let stay = self.long * self.down;
        let (front, strike, push) = (stay * mix(0.44, 0.4, self.run), mix(0.34, 0.16, self.run), mix(0.75, 1.0, self.run));
        if at < self.down {
            let u = at / self.down;
            let tip = push * smooth(0.5, 1.0, u) - strike * (1.0 - u / 0.22).max(0.0);
            return Tread::on(x, front - self.long * at, tip);
        }
        let u = (at - self.down) / (1.0 - self.down);
        // Il part en arrière, passe sous le corps genou plié, et revient chercher le sol.
        let speed = self.long * (1.0 - self.down);
        let (from, away, back) = (front - stay, -speed.min(0.2), -speed.min(0.16));
        let (u2, u3) = (u * u, u * u * u);
        let z = from * (2.0 * u3 - 3.0 * u2 + 1.0) + away * (u3 - 2.0 * u2 + u) + front * (3.0 * u2 - 2.0 * u3) + back * (u3 - u2);
        let tip = mix(push, -strike, smooth(0.1, 0.9, u)) + mix(0.1, 0.35, self.run) * (PI * u.powf(0.6)).sin();
        let mut t = Tread::on(x, z, tip);
        // Le talon monte tôt, derrière soi, et le pied rase le sol en revenant devant.
        t.at.y += self.lift * 9.5 * u * (1.0 - u).powi(3);
        t
    }
    /// La hauteur des hanches : basses quand le poids arrive sur la jambe, hautes au passage ou en plein vol.
    pub fn hip(&self, phase: f32, bounce: f32) -> f32 {
        let low = mix(0.08, self.down, self.run);
        mix(0.236, 0.232, self.run) - bounce * (TAU * (2.0 * phase - low)).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(to: Vec3, long: [f32; 2], front: Vec3, knee: f32) -> (Vec3, Vec3) {
        let [first, second] = bones(Transform::IDENTITY, reach(to, long, front, knee), long[0]);
        (first * vec3(0.0, -long[0], 0.0), second * vec3(0.0, -long[1], 0.0))
    }

    #[test]
    fn hands_and_feet_reach_their_target() {
        for k in 0..400 {
            let a = k as f32;
            let to = vec3((a * 1.3).sin(), (a * 0.7).cos(), (a * 2.1).sin()).normalize() * (0.03 + 0.14 * (a * 0.37).sin().abs());
            for (long, knee) in [(LEG, 1.0), (ARM, -1.0)] {
                for front in [Vec3::Z, Vec3::X, vec3(0.3, 0.8, -0.2).normalize(), to.normalize()] {
                    let (joint, hand) = end(to, long, front, knee);
                    assert!(hand.distance(to) < 1e-3, "{to} {hand}");
                    assert!((joint.length() - long[0]).abs() < 1e-4);
                }
            }
        }
    }

    #[test]
    fn a_limb_too_short_points_at_its_target() {
        let (_, hand) = end(vec3(0.0, 0.3, 0.4), ARM, Vec3::X, -1.0);
        assert!(hand.normalize().dot(vec3(0.0, 0.6, 0.8)) > 0.999);
        let (_, hand) = end(Vec3::ZERO, ARM, Vec3::Z, -1.0);
        assert!(hand.is_finite());
    }

    #[test]
    fn knees_point_forward_and_elbows_back() {
        let to = vec3(0.0, -0.15, 0.0);
        assert!(end(to, LEG, Vec3::Z, 1.0).0.z > 0.03);
        assert!(end(to, ARM, Vec3::Z, -1.0).0.z < -0.03);
    }

    #[test]
    fn a_planted_foot_never_slides() {
        for size in [0.6, 1.25, 1.7, 3.2] {
            for pace in [0.05, 0.3, 0.68, 1.3] {
                let g = Gait::new(pace, size);
                // Le point d'appui, talon ou pointe, quand le corps a parcouru `at` cycles.
                let point = |at: f32| {
                    let t = g.tread(0.0, at);
                    let pivot = if t.tip > 0.0 { 0.06 } else { -0.045 };
                    let sole = Quat::from_rotation_x(t.tip) * vec3(0.0, -ANKLE, pivot);
                    t.at + sole + Vec3::Z * (g.long * at - pivot)
                };
                let start = point(0.0);
                for k in 0..60 {
                    let p = point(g.down * k as f32 / 60.0);
                    assert!(p.distance(start) < 1e-4, "{size} {pace} {k}: {p} {start}");
                }
            }
        }
    }
}
