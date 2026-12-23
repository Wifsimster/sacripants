//! Ce qui est dur : le sol, les murs, les toits. Et comment un enfant court là-dessus.

use std::collections::HashMap;

use glam::{Quat, Vec2, Vec3, vec2, vec3};
use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::parry::query::{DefaultQueryDispatcher, ShapeCastOptions};
use rapier3d::parry::shape::TriMeshFlags;
use rapier3d::parry::utils::Array2;
use rapier3d::prelude::*;

use crate::island::{CELLS, DEEP, HALF, Island, Solid};
use crate::models::{Model, models};

/// Posé sur un collisionneur : on rebondit dessus.
pub const BOUNCE: u128 = 1;

pub const RADIUS: f32 = 0.3;
pub const TALL: f32 = 1.2;
pub const GRAVITY: f32 = 23.0;
pub const WALK: f32 = 3.4;
/// Des pieds du nageur jusqu'à la surface.
pub const AFLOAT: f32 = 0.86;
pub const RUN: f32 = 7.6;
const JUMP: f32 = 8.7;

pub struct Hit {
    pub far: f32,
    pub normal: Vec3,
    pub on: ColliderHandle,
}

/// Le monde solide, avec l'île déjà dedans.
pub struct Scene {
    pub world: PhysicsWorld,
}

fn scaled(m: &Model, s: f32) -> Vec<Vec3> {
    m.pos.iter().map(|p| Vec3::from(*p) * s).collect()
}

impl Scene {
    pub fn new(island: &Island) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = vec3(0.0, -GRAVITY, 0.0);
        let n = CELLS + 1;
        let grid = Array2::from_fn(n, n, |i, j| island.heights()[i * n + j]);
        world.insert_collider(ColliderBuilder::heightfield(grid, vec3(2.0 * HALF, 1.0, 2.0 * HALF)).friction(0.9), None);
        // Chaque forme n'est calculée qu'une fois par modèle et par échelle.
        let mut shapes: HashMap<(String, u32), Option<SharedShape>> = HashMap::new();
        for t in &island.things {
            let pose = |up: f32| Pose::from_parts(t.at + Vec3::Y * up, Quat::from_rotation_y(t.yaw));
            let collider = match t.solid {
                Solid::None => continue,
                Solid::Post(r, h) => ColliderBuilder::cylinder(h / 2.0, r).position(pose(h / 2.0)),
                Solid::Mesh | Solid::Hull | Solid::Bounce => {
                    let shape = shapes.entry((t.model.clone(), t.scale.to_bits())).or_insert_with(|| {
                        let all = models();
                        let m = if t.solid == Solid::Mesh { all.body(&t.model) } else { all.get(&t.model) };
                        let pts = scaled(m, t.scale);
                        if t.solid == Solid::Mesh {
                            let idx: Vec<[u32; 3]> = m.idx.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
                            SharedShape::trimesh_with_flags(
                                pts,
                                idx,
                                TriMeshFlags::MERGE_DUPLICATE_VERTICES | TriMeshFlags::DELETE_DEGENERATE_TRIANGLES,
                            )
                            .ok()
                        } else {
                            SharedShape::convex_hull(&pts)
                        }
                    });
                    let Some(shape) = shape else { continue };
                    ColliderBuilder::new(shape.clone()).position(pose(0.0))
                }
            };
            let tag = if t.solid == Solid::Bounce { BOUNCE } else { 0 };
            world.insert_collider(collider.friction(0.8).user_data(tag), None);
        }
        // Les marches du toboggan sont trop serrées pour un pied : une rampe invisible les recouvre.
        let side = (island.stairs[1] - island.stairs[0]).cross(Vec3::Y).normalize() * 0.6;
        let ramp = island.stairs.iter().flat_map(|p| [*p - side, *p + side]).collect();
        if let Ok(ramp) = ColliderBuilder::trimesh(ramp, vec![[0, 1, 2], [1, 3, 2]]) {
            world.insert_collider(ramp.friction(0.8), None);
        }
        // Un pas à vide range tout dans l'arbre de recherche.
        world.step();
        Self { world }
    }

    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Hit> {
        self.ray_with(from, dir, max, QueryFilter::default())
    }
    pub fn ray_with(&self, from: Vec3, dir: Vec3, max: f32, filter: QueryFilter) -> Option<Hit> {
        let (on, hit) = self.world.cast_ray_and_get_normal(&Ray::new(from, dir), max, true, filter)?;
        Some(Hit { far: hit.time_of_impact, normal: hit.normal, on })
    }
    /// La distance libre pour une boule qui avance : sert à la caméra.
    pub fn sweep(&self, from: Vec3, dir: Vec3, radius: f32, max: f32) -> f32 {
        let q = self.world.broad_phase.as_query_pipeline(
            &DefaultQueryDispatcher,
            &self.world.bodies,
            &self.world.colliders,
            QueryFilter::only_fixed(),
        );
        let options = ShapeCastOptions { max_time_of_impact: max, stop_at_penetration: false, ..Default::default() };
        q.cast_shape(&Pose::from_translation(from), dir, &Ball::new(radius), options).map_or(max, |(_, h)| h.time_of_impact)
    }
    /// Le dessus de ce qui porte à cet endroit, en partant d'un peu au-dessus.
    pub fn floor(&self, at: Vec3) -> Option<f32> {
        self.ray(at + Vec3::Y * 1.1, Vec3::NEG_Y, 40.0).map(|h| at.y + 1.1 - h.far)
    }
    /// Rien ne gêne un enfant debout à cet endroit.
    pub fn free(&self, feet: Vec3, filter: QueryFilter) -> bool {
        let q = self.world.broad_phase.as_query_pipeline(&DefaultQueryDispatcher, &self.world.bodies, &self.world.colliders, filter);
        let body = Capsule::new_y(TALL / 2.0 - RADIUS, RADIUS * 0.9);
        q.intersect_shape(Pose::from_translation(feet + Vec3::Y * (TALL / 2.0 + 0.06)), &body).next().is_none()
    }
}

/// Mène le corps d'une personne là où elle vient d'aller. Au-delà d'une enjambée, elle a été téléportée : son corps
/// saute, sans quoi il balaierait tout le trajet en un pas et tirerait ce qui traîne à ses pieds comme un boulet.
pub fn carry(body: &mut RigidBody, to: Vec3) {
    if body.translation().distance(to) > 1.5 {
        body.set_translation(to, true);
    }
    body.set_next_kinematic_translation(to);
}

/// Ce que demande la personne au clavier.
#[derive(Clone, Copy, Default)]
pub struct Intent {
    /// Direction voulue, dans le monde, de longueur 1 au plus.
    pub dir: Vec2,
    pub run: bool,
    /// Vient d'appuyer sur saut.
    pub jump: bool,
    /// Le garde appuyé.
    pub held: bool,
    /// Accroché à une poule : on tombe tout doucement.
    pub glide: bool,
    /// 1 d'ordinaire, moins quand on porte quelque chose de lourd.
    pub speed: f32,
    /// Ressort dans les jambes : 0 d'ordinaire, 0,2 pour sauter un cinquième plus fort.
    pub spring: f32,
    /// La part du poids qui s'est envolée, de 0 à 1.
    pub light: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Did {
    Jump,
    Bounce,
    /// Vitesse de chute.
    Land(f32),
    Splash(f32),
    Climb,
    /// Se cogne la tête sous quelque chose.
    Bump,
    /// Au volant : un obstacle, et la vitesse qu'il a coûtée.
    Crash(f32),
    /// Au volant : la fin d'un dérapage donne un coup de fouet.
    Boost,
}

/// Ce qui est arrivé en chemin.
pub(crate) struct Slid {
    /// La vitesse que l'on a eue pour de bon.
    pub real: Vec3,
    /// Un mur, sur le chemin.
    pub wall: bool,
    pub bounce: bool,
    pub landed: bool,
}

#[derive(Clone, Copy)]
struct Climb {
    from: Vec3,
    to: Vec3,
    t: f32,
}

/// Quelqu'un qui marche, court, saute, nage et se hisse. `at` est sous ses pieds.
#[derive(Clone)]
pub struct Walker {
    pub at: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub grounded: bool,
    pub swimming: bool,
    /// Secondes passées en l'air.
    pub air: f32,
    /// Projeté : il faut attendre de retomber pour reprendre le contrôle.
    pub loose: f32,
    pub(crate) coyote: f32,
    pub(crate) buffer: f32,
    climb: Option<Climb>,
    jumping: bool,
}

impl Walker {
    pub fn new(at: Vec3, yaw: f32) -> Self {
        Self {
            at,
            vel: Vec3::ZERO,
            yaw,
            grounded: true,
            swimming: false,
            air: 0.0,
            loose: 0.0,
            coyote: 0.0,
            buffer: 0.0,
            climb: None,
            jumping: false,
        }
    }
    pub fn climbing(&self) -> bool {
        self.climb.is_some()
    }
    /// Envoie valser : bousculade, canon, feu d'artifice.
    pub fn launch(&mut self, vel: Vec3, loose: f32) {
        self.vel = vel;
        self.loose = loose;
        self.grounded = false;
        self.coyote = 0.0;
        self.climb = None;
        self.jumping = false;
    }

    pub fn step(&mut self, scene: &Scene, island: &Island, intent: Intent, filter: QueryFilter, dt: f32, did: &mut Vec<Did>) {
        // De petits pas : personne ne traverse un mur, même à dix images par seconde.
        let n = (dt / 0.017).ceil().clamp(1.0, 8.0);
        for k in 0..n as usize {
            let i = Intent { jump: intent.jump && k == 0, ..intent };
            self.once(scene, island, i, filter, (dt / n).min(0.034), did);
        }
    }

    fn once(&mut self, scene: &Scene, island: &Island, intent: Intent, filter: QueryFilter, dt: f32, did: &mut Vec<Did>) {
        if let Some(c) = &mut self.climb {
            c.t += dt / 0.26;
            let f = c.t.min(1.0);
            // D'abord monter, puis avancer.
            let up = (f * 1.5).min(1.0);
            let on = ((f - 0.45) / 0.55).clamp(0.0, 1.0);
            self.at = vec3(c.from.x + (c.to.x - c.from.x) * on, c.from.y + (c.to.y - c.from.y) * up, c.from.z + (c.to.z - c.from.z) * on);
            if f >= 1.0 {
                self.climb = None;
                self.vel = Vec3::ZERO;
                self.grounded = true;
            }
            return;
        }
        self.loose = (self.loose - dt).max(0.0);
        self.coyote -= dt;
        self.buffer = if intent.jump { 0.13 } else { self.buffer - dt };

        // Nager : on flotte, la tête dehors.
        let water = island.water(self.at.x, self.at.z).filter(|w| self.at.y < w - 0.62 && self.at.y > DEEP);
        if water.is_some() && !self.swimming {
            if self.vel.y < -4.0 {
                did.push(Did::Splash(-self.vel.y));
            }
            self.vel.y *= 0.3;
            self.loose = 0.0;
        }
        self.swimming = water.is_some();

        let top = if self.swimming {
            3.6
        } else if intent.run {
            RUN
        } else {
            WALK
        } * intent.speed;
        let want = intent.dir.clamp_length_max(1.0) * top;
        let flat = vec2(self.vel.x, self.vel.z);
        let grip = if self.loose > 0.0 {
            1.5
        } else if self.swimming {
            9.0
        } else if self.grounded && self.at.y > DEEP && island.icy(self.at.x, self.at.z) {
            3.2
        } else if self.grounded {
            46.0
        } else if intent.dir == Vec2::ZERO {
            8.0
        } else {
            26.0
        };
        let gap = want - flat;
        let flat = flat + gap.clamp_length_max(grip * dt);
        (self.vel.x, self.vel.z) = (flat.x, flat.y);
        if intent.dir.length_squared() > 0.01 && self.loose <= 0.0 {
            let aim = intent.dir.x.atan2(intent.dir.y);
            self.yaw = turn(self.yaw, aim, 1.0 - (-14.0 * dt).exp());
        }

        if let Some(w) = water {
            let rise = (w - AFLOAT - self.at.y).clamp(-1.0, 1.0);
            self.vel.y += (rise * 5.0 - self.vel.y) * (1.0 - (-6.0 * dt).exp());
            if self.buffer > 0.0 {
                self.vel.y = JUMP * 0.72;
                self.buffer = 0.0;
                did.push(Did::Jump);
            }
        } else {
            let gentle = if self.jumping && intent.held && self.vel.y > 0.0 {
                0.82
            } else if self.jumping && self.vel.y > 0.0 {
                1.9
            } else {
                1.0
            };
            self.vel.y -= GRAVITY * gentle * (1.0 - intent.light) * dt;
            if intent.glide {
                self.vel.y = self.vel.y.max(-1.7);
            }
            self.vel.y = self.vel.y.max(-32.0);
            if self.buffer > 0.0 && self.coyote > 0.0 && self.loose <= 0.0 {
                self.vel.y = JUMP * (1.0 + intent.spring);
                self.buffer = 0.0;
                self.coyote = 0.0;
                self.grounded = false;
                self.jumping = true;
                did.push(Did::Jump);
            }
        }

        let was = self.vel;
        let Slid { real, wall, bounce, landed } = self.slide(scene, island, (RADIUS, TALL), !self.swimming, filter, dt, did);
        if wall {
            self.vel.x = real.x;
            self.vel.z = real.z;
        }
        if bounce {
            self.vel.y = 15.5;
            self.jumping = false;
            self.grounded = false;
            self.coyote = 0.0;
            self.air = 0.0;
            did.push(Did::Bounce);
            return;
        }
        if landed {
            if !self.grounded && was.y < -3.0 {
                did.push(Did::Land(-was.y));
            }
            self.vel.y = -1.0;
            self.coyote = 0.13;
            self.air = 0.0;
            self.jumping = false;
            if self.loose > 0.0 {
                // On glisse un peu avant de se relever.
                self.loose = self.loose.min(0.35);
            }
        } else {
            self.air += dt;
        }
        self.grounded = landed;

        if !landed && self.loose <= 0.0 && intent.dir.length() > 0.3 && self.vel.y < 5.5 && !intent.glide {
            self.grab(scene, filter, intent.dir.normalize(), did);
        }
    }

    /// Avance de `vel` en glissant le long de ce qui gêne. `snap` : reste collé au sol dans les descentes.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slide(
        &mut self,
        scene: &Scene,
        island: &Island,
        (radius, tall): (f32, f32),
        snap: bool,
        filter: QueryFilter,
        dt: f32,
        did: &mut Vec<Did>,
    ) -> Slid {
        let body = Capsule::new_y(tall / 2.0 - radius, radius);
        let control = KinematicCharacterController {
            offset: CharacterLength::Absolute(0.03),
            autostep: Some(CharacterAutostep {
                max_height: CharacterLength::Absolute(0.48),
                min_width: CharacterLength::Absolute(0.12),
                include_dynamic_bodies: true,
            }),
            max_slope_climb_angle: 50_f32.to_radians(),
            min_slope_slide_angle: 52_f32.to_radians(),
            snap_to_ground: (snap && self.vel.y <= 0.01).then_some(CharacterLength::Absolute(0.34)),
            ..Default::default()
        };
        let q = scene.world.broad_phase.as_query_pipeline(&DefaultQueryDispatcher, &scene.world.bodies, &scene.world.colliders, filter);
        let middle = Pose::from_translation(self.at + Vec3::Y * (tall / 2.0 + 0.03));
        let mut wall = false;
        let mut bounce = false;
        let mut held = false;
        let move_ = control.move_shape(dt, &q, &body, &middle, self.vel * dt, |hit| {
            let c = &scene.world.colliders[hit.handle];
            let normal = hit.hit.normal1;
            if c.user_data == BOUNCE && self.vel.y < -1.0 {
                bounce = true;
            }
            if normal.y.abs() < 0.35 {
                wall = true;
            }
            held |= normal.y.abs() > 0.64;
        });
        self.at += move_.translation;
        // Le sol, quoi qu'il arrive : personne ne passe dessous.
        let ground = island.ground(self.at.x, self.at.z);
        if self.at.y < ground - 0.25 && self.at.y > DEEP {
            self.at.y = ground;
        }
        let real = move_.translation / dt;
        if self.vel.y > 0.0 && real.y < self.vel.y * 0.4 {
            if self.vel.y > 1.5 && !self.swimming {
                did.push(Did::Bump);
            }
            self.vel.y = real.y.max(0.0);
        }
        // Porté : le contrôleur le dit, ou bien la chute a été arrêtée par quelque chose d'assez plat.
        let stopped = held && real.y > self.vel.y * 0.6;
        let landed = self.vel.y <= 0.01 && (stopped || (move_.grounded && !move_.is_sliding_down_slope));
        Slid { real, wall, bounce, landed }
    }

    /// Un rebord à portée de main : on s'y hisse.
    fn grab(&mut self, scene: &Scene, filter: QueryFilter, dir: Vec2, did: &mut Vec<Did>) {
        let ahead = vec3(dir.x, 0.0, dir.y);
        if scene.ray_with(self.at + Vec3::Y * 0.55, ahead, RADIUS + 0.35, filter).is_none_or(|h| h.normal.y > 0.6) {
            return;
        }
        let from = self.at + Vec3::Y * 2.0 + ahead * (RADIUS + 0.42);
        let Some(top) = scene.ray_with(from, Vec3::NEG_Y, 1.55, filter) else { return };
        if top.normal.y < 0.62 || top.far < 0.05 {
            return;
        }
        let to = from - Vec3::Y * (top.far - 0.04);
        let above = scene.ray_with(self.at + Vec3::Y * 0.6, Vec3::Y, 1.6, filter).is_none();
        if above && scene.free(to, filter) {
            self.climb = Some(Climb { from: self.at, to, t: 0.0 });
            self.vel = Vec3::ZERO;
            did.push(Did::Climb);
        }
    }
}

/// Tourne vers un angle par le plus court chemin.
pub fn turn(from: f32, to: f32, f: f32) -> f32 {
    use std::f32::consts::TAU;
    let gap = to - from;
    from + (gap - (gap / TAU).round() * TAU) * f
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(scene: &Scene, island: &Island, w: &mut Walker, intent: Intent, seconds: f32) -> Vec<Did> {
        let mut did = vec![];
        for _ in 0..(seconds * 60.0) as usize {
            w.step(scene, island, intent, QueryFilter::default(), 1.0 / 60.0, &mut did);
        }
        did
    }

    #[test]
    fn walking_jumping_swimming() {
        let island = Island::new();
        let scene = Scene::new(&island);
        let still = Intent { speed: 1.0, ..Default::default() };

        // On tient debout sur la place, et on court jusqu'au port.
        let mut w = Walker::new(vec3(0.0, island.ground(0.0, 8.0) + 0.5, 8.0), 0.0);
        run(&scene, &island, &mut w, still, 0.5);
        assert!(w.grounded, "debout sur la place : {:?}", w.at);
        assert!((w.at.y - island.ground(w.at.x, w.at.z)).abs() < 0.12, "{:?}", w.at);
        run(&scene, &island, &mut w, Intent { dir: vec2(0.03, 1.0), run: true, ..still }, 4.0);
        assert!(w.at.z > 34.0, "la route du port est dégagée : {:?}", w.at);

        // Un saut dépasse le mètre.
        let y = w.at.y;
        let hop = |spring: f32, light: f32| {
            let (mut w, mut top, mut did) = (w.clone(), y, vec![]);
            for k in 0..90 {
                let i = Intent { jump: k == 0, held: true, spring, light, ..still };
                w.step(&scene, &island, i, QueryFilter::default(), 1.0 / 60.0, &mut did);
                top = top.max(w.at.y);
            }
            top - y
        };
        let (plain, fit, moon) = (hop(0.0, 0.0), hop(0.25, 0.0), hop(0.1, 0.62));
        assert!(plain > 1.2 && plain < 2.6, "saut de {plain} m");
        assert!(fit > plain * 1.3 && moon > plain * 2.0, "en forme {fit} m, sur la Lune {moon} m");

        // Au large, on flotte.
        let mut w = Walker::new(vec3(0.0, 2.0, 130.0), 0.0);
        run(&scene, &island, &mut w, still, 3.0);
        assert!(w.swimming && w.at.y > -1.3, "{:?}", w.at);

        // On monte au toboggan sur ses deux jambes.
        let [foot, top] = island.stairs;
        let up = top - foot;
        let ahead = vec2(up.x, up.z).normalize();
        // Sans s'arrêter ou en soufflant entre deux marches, au milieu ou de travers, à toutes les cadences.
        for (fps, side, stops) in [(60.0, 0.0, false), (60.0, 0.35, true), (144.0, -0.35, false), (144.0, 0.0, true), (24.0, 0.35, false)] {
            let start = foot - vec3(ahead.x, 0.0, ahead.y) * 1.5 + vec3(-ahead.y, 0.0, ahead.x) * side + Vec3::Y * 0.2;
            let (mut w, mut did) = (Walker::new(start, 0.0), vec![]);
            for k in 0..(6.0 * fps) as usize {
                let dir = if stops && k % fps as usize > fps as usize / 2 { Vec2::ZERO } else { ahead };
                w.step(&scene, &island, Intent { dir, run: true, ..still }, QueryFilter::default(), 1.0 / fps, &mut did);
            }
            let past = (w.at - island.chute[0]).dot(vec3(ahead.x, 0.0, ahead.y));
            assert!(past > 0.0, "resté sur l'échelle du toboggan : {:?} ({fps} images/s, {side} m, arrêts : {stops})", w.at);
        }

        // Les étals : la marchandise tient sur le comptoir, et l'on en repart quel que soit le côté où l'on saute dedans.
        for k in 0..3 {
            let stall = island.spot(&format!("etal{k}"));
            for x in [-0.75, -0.25, 0.25, 0.75] {
                let top = scene.floor(stall.local(x, 0.7, 0.25)).unwrap() - stall.at.y;
                assert!((top - 0.19 * 4.6).abs() < 0.03, "le comptoir {k} est à {top}");
            }
            for side in 0..8 {
                let a = side as f32 * std::f32::consts::FRAC_PI_4;
                let from = stall.at + vec3(a.sin(), 0.0, a.cos()) * 3.2;
                let mut w = Walker::new(from.with_y(island.ground(from.x, from.z) + 0.3), 0.0);
                let dir = -vec2(a.sin(), a.cos());
                for jump in [true, false, true, true] {
                    let mut did = vec![];
                    w.step(
                        &scene,
                        &island,
                        Intent { dir, run: true, jump, held: true, ..still },
                        QueryFilter::default(),
                        1.0 / 60.0,
                        &mut did,
                    );
                    run(&scene, &island, &mut w, Intent { dir, run: true, held: true, ..still }, 0.6);
                }
                let there = w.at;
                run(&scene, &island, &mut w, Intent { dir: -dir, run: true, ..still }, 0.8);
                assert!(w.at.distance(there) > 1.5, "coincé dans l'étal {k} : {there} puis {}", w.at);
            }
        }

        // Le champignon géant fait trampoline.
        let m = island.things.iter().find(|t| t.solid == Solid::Bounce).unwrap();
        let mut w = Walker::new(m.at + Vec3::Y * 7.0, 0.0);
        let did = run(&scene, &island, &mut w, still, 1.2);
        assert!(did.contains(&Did::Bounce), "{did:?}");
    }
}
