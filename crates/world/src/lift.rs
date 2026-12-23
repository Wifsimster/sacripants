//! Le téléphérique : trois gares, un câble qui fait la boucle, et des cabines qui ne s'arrêtent jamais tout à fait. Tout se
//! calcule à partir de l'heure : l'hôte et les joueurs voient la même cabine au même endroit sans rien se dire.

use std::f32::consts::PI;

use glam::{Vec2, Vec3, vec2, vec3};

use crate::noise::smooth;

/// Le village, le sommet et le col.
pub const STATIONS: [Vec2; 3] = [vec2(3.6, -37.1), vec2(-75.5, -70.4), vec2(-110.0, -87.0)];
pub const CABINS: u8 = 8;
/// Places dans une cabine.
pub const PLACES: u8 = 4;
/// Le plancher d'une gare au-dessus du sol, puis celui d'une cabine sous le câble.
pub const DECK: f32 = 0.5;
pub const DROP: f32 = 3.3;
/// Du milieu de la ligne à chacune des deux voies.
pub const LANE: f32 = 1.75;
/// Demi-longueur d'une gare.
pub const HALL: f32 = 5.0;
/// Où est la grande roue, derrière le milieu des gares du bout.
pub const WHEEL: f32 = 2.0;
/// Du pied à la poutre du pylône modèle ; les autres s'étirent.
pub const MAST: f32 = 7.0;
const FAST: f32 = 7.5;
const SLOW: f32 = 1.1;
/// Ce qu'une cabine garde sous elle en pleine ligne.
const CLEAR: f32 = 3.2;
/// Jamais plus loin d'un pylône au suivant.
const SPAN: f32 = 24.0;
/// Un point de câble tous les vingt-cinq centimètres, un instant tous les vingtièmes de seconde.
const STITCH: f32 = 0.25;
const TICK: f32 = 0.05;

/// Une cabine : le milieu de son plancher, vers où elle va, et à quelle allure.
#[derive(Clone, Copy, Debug)]
pub struct Cabin {
    pub at: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
}

impl Cabin {
    /// Une place sur les deux banquettes face à face, et vers où l'on y regarde.
    pub fn place(&self, k: u8) -> (Vec3, f32) {
        let (side, back) = (if k & 1 == 0 { -0.33 } else { 0.33 }, k < 2);
        let (s, c) = self.yaw.sin_cos();
        let z = if back { -0.66 } else { 0.66 };
        (self.at + vec3(side * c + z * s, 0.46, z * c - side * s), if back { self.yaw } else { self.yaw + PI })
    }

    /// Elle passe au ralenti le long du quai : on peut monter, ou descendre sans se faire peur.
    pub fn docked(&self) -> bool {
        vec2(self.vel.x, self.vel.z).length() < SLOW + 0.9
    }

    /// L'élan de qui saute dehors, toujours du côté du quai ou du vide, jamais vers l'autre voie.
    pub fn way_out(&self) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        self.vel + vec3(-c * 2.6, 3.0, s * 2.6)
    }
}

/// Un pylône : son pied, la hauteur du câble au-dessus, et le sens de la ligne.
#[derive(Clone, Copy, Debug)]
pub struct Pylon {
    pub at: Vec3,
    pub tall: f32,
    pub yaw: f32,
}

#[derive(Default)]
pub struct Lift {
    pub pylons: Vec<Pylon>,
    /// Le câble, d'un bout à l'autre de sa boucle.
    pub rope: Vec<Vec3>,
    /// Les mètres parcourus à chaque instant d'un tour.
    clock: Vec<f32>,
}

/// Un point de la ligne, vue de dessus, et le côté droit de qui la remonte.
fn along(u: f32) -> (Vec2, Vec2) {
    let [a, b, c] = STATIONS;
    let first = a.distance(b);
    let (d1, d2) = ((b - a) / first, (c - b).normalize());
    let at = if u < first { a + d1 * u } else { b + d2 * (u - first) };
    // Le câble tourne un peu au sommet : les deux voies tournent avec lui.
    let d = d1.lerp(d2, smooth(first - HALL, first + HALL, u)).normalize();
    (at, vec2(-d.y, d.x))
}

/// La hauteur, à tant de mètres du départ, d'un câble tendu entre ces nœuds.
fn level(knots: &[(f32, f32)], u: f32) -> f32 {
    let k = knots.partition_point(|k| k.0 < u).clamp(1, knots.len() - 1);
    let ((ua, ya), (ub, yb)) = (knots[k - 1], knots[k]);
    ya + (yb - ya) * ((u - ua) / (ub - ua).max(0.01)).clamp(0.0, 1.0)
}

impl Lift {
    /// Vers où l'on regarde en tournant le dos à la grande roue d'une gare du bout, ou en suivant la ligne au sommet.
    pub fn heading(k: usize) -> f32 {
        let [a, b, c] = STATIONS;
        let to = [b - a, c - a, b - c][k];
        to.x.atan2(to.y)
    }

    /// `ground` donne la hauteur du sol, `path` la distance au chemin le plus proche.
    pub fn new(ground: impl Fn(Vec2) -> f32, path: impl Fn(Vec2) -> f32) -> Self {
        let [a, b, c] = STATIONS;
        let halts = [0.0, a.distance(b), a.distance(b) + b.distance(c)];
        let whole = halts[2];
        let deck = STATIONS.map(|s| ground(s) + DECK + DROP);
        // La hauteur du câble : tendu d'une gare à l'autre, avec un pylône partout où la montagne le touche.
        let mut knots: Vec<(f32, f32)> = vec![];
        let mut feet = vec![];
        for leg in 0..2 {
            // Il reste à plat un peu au-delà du quai, que les cabines n'y raclent pas le ventre.
            let (from, to) = (halts[leg] + HALL + 2.2, halts[leg + 1] - HALL - 2.2);
            let need = |u: f32| {
                let (at, side) = along(u);
                let top = [-1.0, 0.0, 1.0].map(|k| ground(at + side * k * LANE)).into_iter().fold(f32::MIN, f32::max);
                // Au ras d'une gare, le câble part droit : un pylône n'aurait pas la place.
                let edge = (u - from).min(to - u);
                if edge < 2.0 { f32::MIN } else { top + DROP + CLEAR.min(DECK + 0.45 * edge) }
            };
            let n = (to - from).ceil() as usize;
            let mut hull = vec![(from, deck[leg])];
            for k in 1..=n {
                let u = from + (to - from) * k as f32 / n as f32;
                let p = (u, if k == n { deck[leg + 1] } else { need(u) });
                while let [.., o, q] = hull[..]
                    && (q.1 - o.1) * (p.0 - o.0) <= (p.1 - o.1) * (q.0 - o.0)
                {
                    hull.pop();
                }
                hull.push(p);
            }
            // Deux pylônes côte à côte ne servent à rien : le plus haut suffit.
            let mut k = 1;
            while k + 2 < hull.len() {
                if hull[k + 1].0 - hull[k].0 < 9.0 {
                    let q = hull.remove(k + 1);
                    if q.1 > hull[k].1 {
                        hull[k] = q;
                    }
                } else {
                    k += 1;
                }
            }
            // Celui qui reste monte jusqu'à ce que plus rien ne dépasse de part et d'autre.
            for _ in 0..12 {
                let low = |k: usize| {
                    let u = from + (to - from) * k as f32 / n as f32;
                    (u, need(u) - level(&hull, u))
                };
                let (u, by) = (1..n).map(low).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default();
                let last = hull.len() - 1;
                let near = hull[1..last].iter_mut().min_by(|a, b| (a.0 - u).abs().total_cmp(&(b.0 - u).abs()));
                match near.filter(|_| by > 0.05) {
                    Some(knot) => knot.1 += by,
                    None => break,
                }
            }
            // Une longue portée se fait soutenir, et le câble y remonte un peu.
            for k in (1..hull.len()).rev() {
                let ((ua, ya), (ub, yb)) = (hull[k - 1], hull[k]);
                let parts = ((ub - ua) / SPAN).ceil();
                for j in (1..parts as usize).rev() {
                    // Personne ne plante un pylône au milieu d'un chemin.
                    let u = ua + (ub - ua) * j as f32 / parts;
                    let tries = [0.0, -2.0, 2.0, -4.0, 4.0, -6.0, 6.0].map(|d| u + d);
                    let u = tries.into_iter().find(|u| path(along(*u).0) > 1.6).unwrap_or(u);
                    let f = (u - ua) / (ub - ua);
                    hull.insert(k, (u, ya + (yb - ya) * f + 1.6 * f * (1.0 - f)));
                }
            }
            feet.extend(hull[1..hull.len() - 1].iter().map(|k| k.0));
            knots.extend(hull);
        }
        // Les cabines passent les galets en douceur.
        let soft = |u: f32| (-6..=6).map(|k| level(&knots, u + k as f32 * 0.35)).sum::<f32>() / 13.0;
        // Chaque pylône tient le câble là où il passe pour de bon.
        let plant = |u: f32| {
            let (at, side) = along(u);
            let foot = ground(at);
            Pylon { at: vec3(at.x, foot, at.y), tall: soft(u) - foot, yaw: (-side.y).atan2(side.x) }
        };
        let pylons = feet.into_iter().map(plant).collect();

        // La boucle : on monte à droite, on fait le tour de la roue, on redescend de l'autre côté.
        let mut rope = vec![];
        let run = whole + WHEEL * 2.0;
        let straight = (run / STITCH) as usize;
        let bend = (PI * LANE / STITCH) as usize;
        for back in [false, true] {
            for k in 0..straight {
                let u = run * k as f32 / straight as f32 - WHEEL;
                let u = if back { whole - u } else { u };
                let (at, side) = along(u);
                let at = at + side * if back { -LANE } else { LANE };
                rope.push(vec3(at.x, soft(u), at.y));
            }
            let u = if back { -WHEEL } else { whole + WHEEL };
            let (hub, side) = along(u);
            let on = vec2(side.y, -side.x) * if back { -1.0 } else { 1.0 };
            let side = side * if back { -1.0 } else { 1.0 };
            for k in 0..bend {
                let (s, c) = (PI * k as f32 / bend as f32).sin_cos();
                let at = hub + side * c * LANE + on * s * LANE;
                rope.push(vec3(at.x, soft(u), at.y));
            }
        }

        // L'horloge : lentement en gare, vite entre deux.
        let pace = |p: Vec3| {
            let near = STATIONS.map(|s| s.distance(vec2(p.x, p.z))).into_iter().fold(f32::MAX, f32::min);
            SLOW + (FAST - SLOW) * smooth(HALL - 1.0, HALL + 9.0, near)
        };
        let (mut clock, mut s) = (vec![], 0.0);
        let long = rope.len() as f32 * STITCH;
        while s < long {
            clock.push(s);
            s += pace(rope[(s / STITCH) as usize % rope.len()]) * TICK;
        }
        clock.push(long);
        Self { pylons, rope, clock }
    }

    /// Secondes pour un tour complet.
    pub fn lap(&self) -> f32 {
        (self.clock.len() - 1) as f32 * TICK
    }

    fn at(&self, k: u8, t: f64) -> (Vec3, Vec3) {
        let lap = f64::from(self.lap());
        let x = ((t + lap * f64::from(k) / f64::from(CABINS)).rem_euclid(lap) / f64::from(TICK)) as f32;
        let i = (x as usize).min(self.clock.len() - 2);
        let s = (self.clock[i] + (self.clock[i + 1] - self.clock[i]) * (x - i as f32)) / STITCH;
        let n = self.rope.len();
        let knot = |d: usize| self.rope[(s as usize + d) % n];
        (knot(0).lerp(knot(1), s.fract()), knot(3) - knot(n - 3))
    }

    /// Où est la cabine numéro tant à cette heure. En `f64` si l'on peut : au bout d'une soirée, un `f32` avance par à-coups.
    pub fn cabin(&self, k: u8, t: impl Into<f64>) -> Cabin {
        let t = t.into();
        let ((at, way), (next, _)) = (self.at(k, t), self.at(k, t + f64::from(TICK)));
        Cabin { at: at - Vec3::Y * DROP, yaw: way.x.atan2(way.z), vel: (next - at) / TICK }
    }

    /// De quel côté, et de combien, une cabine écarte celui qui se tient sur sa voie.
    pub fn shove(&self, at: Vec3, t: f64) -> Option<Vec3> {
        let near = |s: &Vec2| s.distance(vec2(at.x, at.z)) < HALL + 4.0;
        if !STATIONS.iter().any(near) {
            return None;
        }
        (0..CABINS).find_map(|k| {
            let cabin = self.cabin(k, t);
            let d = at - cabin.at;
            let (s, c) = cabin.yaw.sin_cos();
            let (side, ahead) = (d.x * c - d.z * s, d.x * s + d.z * c);
            // La coque, plus la carrure d'un sacripant.
            let (wide, long) = (1.12, 1.5);
            let hit = side.abs() < wide && ahead.abs() < long && (-1.4..1.0).contains(&d.y);
            // Qui saute de sa banquette sort toujours du bon côté : seul le quai du milieu repousse vers le milieu.
            let by = if side > 0.6 { wide - side } else { -wide - side };
            hit.then(|| vec3(c * by, 0.0, -s * by))
        })
    }
}

#[cfg(test)]
mod tests {
    use rapier3d::prelude::QueryFilter;

    use super::*;
    use crate::{Island, Scene};

    #[test]
    fn a_cabin_never_touches_anything() {
        let island = Island::new();
        let scene = Scene::new(&island);
        let lift = &island.lift;
        for step in 0..(lift.lap() * 5.0) as usize {
            let cabin = lift.cabin(0, step as f32 / 5.0);
            let near = STATIONS.iter().map(|s| s.distance(vec2(cabin.at.x, cabin.at.z))).fold(f32::MAX, f32::min);
            let under = cabin.at.y - island.ground(cabin.at.x, cabin.at.z);
            // Un cycliste passe dessous sans baisser la tête.
            let road = island.path_distance(vec2(cabin.at.x, cabin.at.z)) < 0.3;
            let least = if road {
                2.4
            } else if near < HALL + 5.0 {
                0.35
            } else {
                1.9
            };
            assert!(under > least, "{under} m sous {}, à {near} m d'une gare", cabin.at);
            for k in 0..PLACES {
                let (seat, _) = cabin.place(k);
                assert!(scene.free(seat, QueryFilter::default()), "la place {k} traverse quelque chose à {seat}");
            }
        }
        assert!(lift.pylons.iter().all(|p| island.path_distance(vec2(p.at.x, p.at.z)) > 1.0), "{:?}", lift.pylons);
        // Une descente, pas un plongeon.
        let steep = lift.rope.windows(2).map(|w| (w[1].y - w[0].y).abs() / vec2(w[1].x - w[0].x, w[1].z - w[0].z).length());
        let steep = steep.fold(0.0, f32::max).atan().to_degrees();
        assert!(steep < 40.0, "le câble plonge à {steep}°");
    }

    #[test]
    fn it_still_runs_smoothly_late_at_night() {
        let lift = &Island::new().lift;
        // Après huit heures de partie, à 240 images par seconde.
        for k in 0..2000 {
            let t = 28_800.0 + f64::from(k) / 240.0;
            let (a, b) = (lift.cabin(3, t), lift.cabin(3, t + 1.0 / 240.0));
            let (gone, want) = (a.at.distance(b.at), a.vel.length() / 240.0);
            assert!((gone - want).abs() < 0.004, "{gone} m au lieu de {want}");
        }
    }

    #[test]
    fn every_cabin_stops_by_every_station() {
        let lift = &Island::new().lift;
        for k in 0..CABINS {
            for s in STATIONS {
                let ticks = (0..(lift.lap() * 10.0) as usize).map(|i| lift.cabin(k, i as f32 / 10.0));
                let slow = ticks.filter(|c| c.docked() && s.distance(vec2(c.at.x, c.at.z)) < HALL).count();
                assert!(slow > 40, "la cabine {k} ne reste que {} s en {s}", slow as f32 / 10.0);
            }
        }
        // Et jamais deux à la fois au même endroit.
        for i in 0..(lift.lap() * 2.0) as usize {
            let t = i as f32 / 2.0;
            for k in 0..CABINS {
                let gap = lift.cabin(k, t).at.distance(lift.cabin((k + 1) % CABINS, t).at);
                assert!(gap > 3.0, "{gap} m entre deux cabines");
            }
        }
    }

    #[test]
    fn one_leaves_by_the_platform() {
        let lift = &Island::new().lift;
        let cabin = (0..900).map(|i| lift.cabin(0, i as f32 / 10.0)).find(|c| c.docked()).unwrap();
        let side = |p: Vec3| {
            let d = p - cabin.at;
            d.x * cabin.yaw.cos() - d.z * cabin.yaw.sin()
        };
        assert!(side(cabin.at + cabin.way_out()) < -2.0);
        // Où que l'on soit assis, on est poussé du même côté que son élan.
        for k in 0..PLACES {
            let (at, _) = cabin.place(k);
            let t = (0..900).map(|i| f64::from(i) / 10.0).find(|t| lift.cabin(0, *t).docked()).unwrap();
            assert!(side(cabin.at + lift.shove(at, t).unwrap()) < 0.0, "place {k}");
        }
    }
}
