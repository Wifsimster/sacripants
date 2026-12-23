//! Le circuit de la ferme : une boucle de goudron, sa bosse, ses turbos, sa grille de départ. Tout se mesure en mètres depuis la
//! ligne, dans le sens de la course.

use glam::{Vec2, Vec3, vec2, vec3};

use crate::island::Spot;
use crate::noise::smooth;

pub const WIDTH: f32 = 6.5;
/// Par où l'on passe ; la ligne d'arrivée est au premier.
const BENDS: [(f32, f32); 26] = [
    (49.5, 0.0),
    (49.3, -8.0),
    (50.0, -15.0),
    (53.5, -20.8),
    (60.0, -23.0),
    (67.0, -22.5),
    (75.0, -21.3),
    (82.0, -23.0),
    (90.0, -22.0),
    (97.0, -18.5),
    (101.5, -12.0),
    (101.0, -4.5),
    (97.5, 1.5),
    (98.0, 8.0),
    (102.0, 14.0),
    (102.5, 21.5),
    (100.0, 29.0),
    (94.0, 35.0),
    (86.0, 37.5),
    (77.0, 37.0),
    (69.0, 37.0),
    (61.0, 37.0),
    (54.5, 34.0),
    (50.5, 28.0),
    (49.5, 20.0),
    (49.5, 10.0),
];
/// D'un point de la ligne au suivant, à peu près.
const STITCH: f32 = 0.5;
/// La bosse : où elle culmine, et de combien.
const HUMP: (f32, f32) = (41.0, 1.2);
/// Les plaques de turbo : à quelle distance du départ, et de combien elles sont à droite du milieu.
pub const PADS: [(f32, f32); 4] = [(31.0, 0.0), (88.0, 1.5), (144.0, -1.5), (174.0, 1.5)];
/// Le milieu des quatre grands virages, tous à droite.
pub(crate) const CORNERS: [f32; 4] = [22.5, 71.0, 121.0, 170.0];
/// Demi-largeur et demi-longueur d'une plaque.
pub const PAD: (f32, f32) = (1.1, 1.3);
/// Autant de places sur la grille que de bolides au paddock.
pub const GRID: u8 = 8;
/// Le paddock : la première place, et l'écart entre deux.
const STALLS: (Vec2, f32) = (vec2(44.1, 9.6), 1.75);

#[derive(Default, Debug)]
pub struct Track {
    /// Une boucle fermée, à pas égaux ; le dernier point précède le premier.
    pub line: Vec<Vec3>,
    pub length: f32,
}

/// La boucle vue de dessus, à pas égaux.
pub(crate) fn outline() -> Vec<Vec2> {
    let n = BENDS.len();
    let bend = |k: usize| Vec2::from(BENDS[k % n]);
    let mut fine = vec![];
    for k in 0..n {
        let (a, b, c, d) = (bend(k + n - 1), bend(k), bend(k + 1), bend(k + 2));
        for i in 0..40 {
            let t = i as f32 / 40.0;
            let (t2, t3) = (t * t, t * t * t);
            fine.push(0.5 * ((2.0 * b) + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3));
        }
    }
    let m = fine.len();
    let whole: f32 = (0..m).map(|k| fine[k].distance(fine[(k + 1) % m])).sum();
    let many = (whole / STITCH).round();
    let step = whole / many;
    let (mut out, mut left) = (vec![], 0.0);
    for k in 0..m {
        let (a, b) = (fine[k], fine[(k + 1) % m]);
        let d = a.distance(b);
        while left < d && out.len() < many as usize {
            out.push(a.lerp(b, left / d));
            left += step;
        }
        left -= d;
    }
    out
}

/// Ce que la bosse ajoute au terrain : une rampe, une crête, et le vide derrière.
pub(crate) fn hump(s: f32) -> f32 {
    let (at, high) = HUMP;
    high * smooth(at - 7.0, at, s) * (1.0 - smooth(at + 0.6, at + 4.5, s))
}

impl Track {
    pub fn new(ground: impl Fn(f32, f32) -> f32) -> Self {
        let line: Vec<_> = outline().into_iter().map(|p| vec3(p.x, ground(p.x, p.y), p.y)).collect();
        let n = line.len();
        let length = (0..n).map(|k| flat(line[k]).distance(flat(line[(k + 1) % n]))).sum();
        Self { line, length }
    }

    fn stitch(&self) -> f32 {
        self.length / self.line.len() as f32
    }

    /// Le milieu de la piste à cette distance du départ, et vers où l'on y roule.
    pub fn at(&self, s: f32) -> (Vec3, Vec2) {
        let n = self.line.len();
        let x = s.rem_euclid(self.length) / self.stitch();
        let k = x as usize % n;
        let (a, b) = (self.line[k], self.line[(k + 1) % n]);
        let way = |k: usize| (flat(self.line[(k + 1) % n]) - flat(self.line[(k + n - 1) % n])).normalize_or_zero();
        (a.lerp(b, x.fract()), way(k).lerp(way((k + 1) % n), x.fract()).normalize_or_zero())
    }

    /// Un point à droite, ou à gauche, du milieu ; et le lacet de qui roule droit.
    pub fn beside(&self, s: f32, side: f32) -> Spot {
        let (at, way) = self.at(s);
        Spot { at: at + vec3(-way.y, 0.0, way.x) * side, yaw: way.x.atan2(way.y) }
    }

    /// Où l'on en est du tour, et de combien l'on est à droite du milieu.
    pub fn find(&self, p: Vec2) -> (f32, f32) {
        let n = self.line.len();
        let k =
            (0..n).min_by(|a, b| flat(self.line[*a]).distance_squared(p).total_cmp(&flat(self.line[*b]).distance_squared(p))).unwrap_or(0);
        let a = flat(self.line[k]);
        let way = (flat(self.line[(k + 1) % n]) - flat(self.line[(k + n - 1) % n])).normalize_or_zero();
        let d = p - a;
        ((k as f32 * self.stitch() + d.dot(way)).rem_euclid(self.length), d.dot(vec2(-way.y, way.x)))
    }

    /// Les quatre roues sur le goudron.
    pub fn on(&self, at: Vec3) -> bool {
        let p = flat(at);
        // De loin, inutile de chercher plus.
        (44.0..108.0).contains(&p.x) && (-29.0..44.0).contains(&p.y) && self.find(p).1.abs() < WIDTH / 2.0 + 0.2
    }

    /// La plaque de turbo sous ces roues.
    pub fn pad(&self, at: Vec3) -> Option<usize> {
        if !self.on(at) {
            return None;
        }
        let (s, side) = self.find(flat(at));
        PADS.iter().position(|p| (s - p.0).abs() < PAD.1 && (side - p.1).abs() < PAD.0 + 0.3)
    }

    /// Le portique, à cheval sur la ligne.
    pub(crate) fn at_line(&self) -> Spot {
        self.beside(0.0, 0.0)
    }

    /// Une place sur la grille : deux de front, en quinconce, la meilleure d'abord.
    pub fn grid(&self, k: u8) -> Spot {
        self.beside(self.length - 2.2 - f32::from(k) * 1.45, if k.is_multiple_of(2) { -1.35 } else { 1.35 })
    }

    /// Combien la piste tourne devant soi, en radians par mètre.
    pub fn bend(&self, s: f32) -> f32 {
        (0..4).map(|k| self.at(s + k as f32 * 2.5).1.angle_to(self.at(s + 4.0 + k as f32 * 2.5).1).abs() / 4.0).fold(0.0, f32::max)
    }
}

/// L'auvent du paddock : ses cases s'alignent sur les places.
pub(crate) fn paddock() -> Spot {
    let middle = STALLS.0 + vec2(-0.35, STALLS.1 * f32::from(GRID - 1) / 2.0);
    Spot { at: vec3(middle.x, 0.0, middle.y), yaw: std::f32::consts::FRAC_PI_2 }
}

/// Une place du paddock, face à la piste.
pub(crate) fn stall(k: u8) -> (Vec2, f32) {
    (STALLS.0 + vec2(0.0, STALLS.1 * f32::from(k)), std::f32::consts::FRAC_PI_2)
}

fn flat(v: Vec3) -> Vec2 {
    vec2(v.x, v.z)
}

#[cfg(test)]
mod tests {
    use rapier3d::prelude::QueryFilter;

    use super::*;
    use crate::{Island, Scene};

    #[test]
    fn the_circuit_is_wide_open() {
        let island = Island::new();
        let scene = Scene::new(&island);
        let track = &island.track;
        assert!((190.0..260.0).contains(&track.length), "{} m", track.length);
        let mut bad = vec![];
        for k in 0..track.length as usize {
            let s = k as f32;
            for side in [-2.6, -1.3, 0.0, 1.3, 2.6] {
                let at = track.beside(s, side).at;
                let y = island.ground(at.x, at.z);
                if !scene.free(vec3(at.x, y, at.z), QueryFilter::default()) {
                    bad.push(format!("quelque chose barre la piste à {s} m ({at})"));
                }
                if (y - at.y).abs() > 0.3 {
                    bad.push(format!("la piste penche à {s} m : {}", y - at.y));
                }
                if island.water(at.x, at.z).is_some() {
                    bad.push(format!("la piste est dans l'eau à {s} m"));
                }
                let (found, off) = track.find(flat(at));
                let gap = (found - s).abs();
                if gap.min(track.length - gap) > 0.6 || (off - side).abs() > 0.3 {
                    bad.push(format!("perdu à {s} m, {side} : {found}, {off}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_grid_and_the_paddock_have_room() {
        let island = Island::new();
        let scene = Scene::new(&island);
        let grid = (0..GRID).map(|k| island.track.grid(k));
        let all: Vec<_> = grid.chain((0..GRID).map(|k| island.spot(&format!("kart{k}")))).collect();
        for (k, a) in all.iter().enumerate() {
            let y = island.ground(a.at.x, a.at.z);
            assert!(scene.free(vec3(a.at.x, y, a.at.z), QueryFilter::default()), "place {k} prise en {}", a.at);
            assert!(all[k + 1..].iter().all(|b| b.at.distance(a.at) > 1.6), "place {k} trop serrée");
        }
    }
}
