//! Par où passer : les villageois cherchent leur chemin sur une grille d'un mètre.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use world::glam::{Vec2, Vec3, vec2, vec3};
use world::island::HALF;
use world::rapier::prelude::QueryFilter;
use world::{Island, Scene};

const N: usize = 2 * HALF as usize;

pub struct Roads {
    /// Hauteur où l'on pose le pied ; `NAN` si l'on ne peut pas s'y tenir.
    height: Vec<f32>,
    /// Les chemins coûtent moins cher que l'herbe.
    cost: Vec<f32>,
    /// Numéro du bout de terre : on ne va à pied ni d'un îlot à l'autre, ni dans une tour fermée.
    land: Vec<u16>,
}

#[derive(PartialEq)]
struct Step(f32, u32);
impl Eq for Step {}
impl Ord for Step {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0)
    }
}
impl PartialOrd for Step {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

fn center(k: usize) -> Vec2 {
    vec2((k % N) as f32 + 0.5 - HALF, (k / N) as f32 + 0.5 - HALF)
}

fn cell(p: Vec2) -> usize {
    let i = |v: f32| ((v + HALF).max(0.0) as usize).min(N - 1);
    i(p.y) * N + i(p.x)
}

impl Roads {
    pub fn new(scene: &Scene, island: &Island) -> Self {
        let mut height = vec![f32::NAN; N * N];
        let mut cost = vec![2.0; N * N];
        for k in 0..N * N {
            let p = center(k);
            let ground = island.ground(p.x, p.y);
            let water = island.water(p.x, p.y).unwrap_or(-9.0);
            // Juste au-dessus du sol, ou du ponton : jamais sur les toits. Un seul rayon passerait entre deux planches.
            let from = vec3(p.x, ground.max(water) + 1.0, p.y);
            let rays = [0.0, -0.3, 0.3].map(|z| scene.floor(from + Vec3::Z * z));
            let Some(y) = rays.into_iter().flatten().reduce(f32::max).filter(|y| *y > water - 0.35) else { continue };
            let bridge = y > ground + 0.5;
            if !bridge && (ground < -3.6 || island.normal(p.x, p.y).y < 0.7) {
                continue;
            }
            if scene.free(vec3(p.x, y, p.y), QueryFilter::only_fixed()) {
                height[k] = y;
                let map = ((p.y + HALF) * 2.0) as usize * world::island::MAP + ((p.x + HALF) * 2.0) as usize;
                cost[k] = if island.ways[map][0] > 0.4 { 1.0 } else { 2.0 };
            }
        }
        let mut roads = Self { height, cost, land: vec![0; N * N] };
        let mut lands = 0;
        for k in 0..N * N {
            if roads.land[k] == 0 && !roads.height[k].is_nan() {
                lands += 1;
                roads.land[k] = lands;
                let mut todo = vec![k];
                while let Some(k) = todo.pop() {
                    for c in roads.around(k).into_iter().flatten() {
                        if roads.land[c] == 0 {
                            roads.land[c] = lands;
                            todo.push(c);
                        }
                    }
                }
            }
        }
        roads
    }

    /// Les cases où l'on peut poser le pied depuis celle-ci : les quatre côtés, puis les quatre coins.
    fn around(&self, k: usize) -> [Option<usize>; 8] {
        let (i, j) = ((k % N) as i32, (k / N) as i32);
        let at = |x: i32, y: i32| ((0..N as i32).contains(&x) && (0..N as i32).contains(&y)).then_some(y as usize * N + x as usize);
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].map(|(di, dj)| {
            let c = at(i + di, j + dj)?;
            // On ne coupe pas les coins des murs.
            let corner = di != 0 && dj != 0 && [at(i + di, j), at(i, j + dj)].iter().flatten().any(|c| self.height[*c].is_nan());
            // Vrai aussi pour une case où l'on ne tient pas : sa hauteur n'est pas un nombre.
            let step = (self.height[c] - self.height[k]).abs() < 0.75;
            (step && !corner).then_some(c)
        })
    }

    pub fn open(&self, p: Vec2) -> bool {
        !self.height[cell(p)].is_nan()
    }

    /// La case praticable la plus proche, sur ce bout de terre s'il est donné.
    fn nearest(&self, p: Vec2, land: Option<u16>) -> Option<usize> {
        let fits = |k: usize| !self.height[k].is_nan() && land.is_none_or(|l| self.land[k] == l);
        let k = cell(p);
        if fits(k) {
            return Some(k);
        }
        let (ci, cj) = ((k % N) as i32, (k / N) as i32);
        let mut best = None;
        for r in 1..9_i32 {
            for j in -r..=r {
                for i in -r..=r {
                    let (x, y) = (ci + i, cj + j);
                    if i.abs().max(j.abs()) != r || !(0..N as i32).contains(&x) || !(0..N as i32).contains(&y) {
                        continue;
                    }
                    let c = y as usize * N + x as usize;
                    let d = center(c).distance(p);
                    if fits(c) && best.is_none_or(|(b, _)| d < b) {
                        best = Some((d, c));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        best.map(|b| b.1)
    }

    /// Un chemin en ligne brisée, du départ exclu à l'arrivée incluse.
    pub fn path(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let start = self.nearest(from, None)?;
        let goal = self.nearest(to, Some(self.land[start]))?;
        if start == goal {
            return Some(vec![to]);
        }
        let aim = center(goal);
        let mut far = vec![f32::MAX; N * N];
        let mut came = vec![u32::MAX; N * N];
        let mut heap = BinaryHeap::from([Step(0.0, start as u32)]);
        far[start] = 0.0;
        while let Some(Step(_, k)) = heap.pop() {
            let k = k as usize;
            if k == goal {
                break;
            }
            for (way, c) in self.around(k).into_iter().enumerate() {
                let Some(c) = c else { continue };
                let step = if way < 4 { 1.0 } else { 1.414 };
                let g = far[k] + step * self.cost[c];
                if g < far[c] {
                    far[c] = g;
                    came[c] = k as u32;
                    heap.push(Step(g + center(c).distance(aim), c as u32));
                }
            }
        }
        if came[goal] == u32::MAX {
            return None;
        }
        let mut cells = vec![goal];
        while let Some(&k) = cells.last()
            && k != start
        {
            cells.push(came[k] as usize);
        }
        cells.reverse();
        let mut out = vec![];
        let mut at = 0;
        while at + 1 < cells.len() {
            // Au plus loin que l'on voie sans obstacle, pour éviter les zigzags.
            let mut next = at + 1;
            for k in (at + 2)..cells.len().min(at + 12) {
                if self.straight(cells[at], cells[k]) {
                    next = k;
                }
            }
            out.push(center(cells[next]));
            at = next;
        }
        if self.open(to) {
            out.push(to);
        }
        Some(out)
    }

    fn straight(&self, a: usize, b: usize) -> bool {
        let (p, q) = (center(a), center(b));
        let n = (p.distance(q) * 2.5) as usize + 1;
        let side = (q - p).normalize().perp() * 0.35;
        (0..=n).all(|k| {
            let at = p.lerp(q, k as f32 / n as f32);
            self.open(at + side) && self.open(at - side) && self.cost[cell(at)] <= self.cost[a] + 0.1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_can_get_everywhere() {
        let island = Island::new();
        let scene = Scene::new(&island);
        let t = std::time::Instant::now();
        let roads = Roads::new(&scene, &island);
        println!("grille en {:?}", t.elapsed());
        let place = vec2(3.0, 9.0);
        for name in [
            "ponton",
            "phare",
            "potager",
            "enclos",
            "moulin",
            "clairiere",
            "campement",
            "ruines",
            "canon",
            "rive",
            "terrain",
            "epee",
            "bibliotheque",
            "forge",
            "marche",
            "tarte",
            "geant",
        ] {
            let s = island.spot(name).at;
            let t = std::time::Instant::now();
            let path = roads.path(place, vec2(s.x, s.z));
            assert!(path.is_some(), "on ne peut pas aller à {name}");
            let end = *path.as_ref().unwrap().last().unwrap();
            assert!(end.distance(vec2(s.x, s.z)) < 6.0, "{name} : on s'arrête à {} m", end.distance(vec2(s.x, s.z)));
            println!("{name} : {} étapes en {:?}", path.unwrap().len(), t.elapsed());
        }
        // Jusque sur les quais du téléphérique : monter à pied, redescendre en cabine, ou l'inverse.
        for (k, s) in world::lift::STATIONS.into_iter().enumerate() {
            let path = roads.path(place, s);
            let end = *path.unwrap_or_else(|| panic!("on ne peut pas aller à la gare {k}")).last().unwrap();
            assert!(end.distance(s) < 3.0, "gare {k} : on s'arrête à {} m", end.distance(s));
        }
    }
}
