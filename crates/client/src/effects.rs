//! Ce qui éclabousse, fume, explose ou scintille quand il se passe quelque chose.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game::{BodyId, Event, FOLK, Find, Fx, GATES, Item, PRIZES, Rank, Shot};
use world::island::DEEP;
use world::{Growth, Island, Soil};

use crate::casino::glint;
use crate::cast::Shown;
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::party::{Heard, Party};
use crate::rig::CLOTH;
use crate::scenery::Fixtures;

/// Qui voit trente-six chandelles, et jusqu'à quand.
#[derive(Resource, Default)]
pub struct Dazed(pub HashMap<BodyId, f32>);

/// Une boule de neige ou d'énergie : chacun refait la trajectoire de son côté.
struct Flight {
    id: u16,
    shot: Shot,
    vel: Vec3,
    left: f32,
    entity: Entity,
}

struct Rocket {
    at: Vec3,
    vel: Vec3,
    left: f32,
    color: u32,
}

#[derive(Resource, Default)]
struct Flying {
    shots: Vec<Flight>,
    rockets: Vec<Rocket>,
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dazed>().init_resource::<Flying>().add_systems(Update, (listen, fly, snowfall).chain());
    }
}

const FIRES: [u32; 6] = [0xff5a4a, 0xffd23a, 0x5ad0ff, 0x8aea5a, 0xff8ad0, 0xc08aff];

/// La couleur de ce qui s'écrase.
fn juice(item: Item) -> u32 {
    match item {
        Item::Tomato => 0xe2382e,
        Item::Pie => 0xb8326a,
        Item::Apple => 0xe8e0a0,
        Item::Pumpkin => 0xf08a2a,
        Item::Carrot => 0xf59a3a,
        Item::Cheese => 0xf5c84a,
        _ => 0xd8c8a8,
    }
}

/// La couleur de ce que l'on retourne à cet endroit.
fn earth(island: &Island, at: Vec3) -> u32 {
    match island.soil(at.x, at.z) {
        _ if game::sandy(island, at) => 0xe9d29a,
        Some(Soil::Snow) => 0xffffff,
        _ => 0x9a6a3e,
    }
}

impl Specks {
    /// Des éclats qui retombent.
    pub fn bits(&mut self, at: Vec3, n: usize, size: f32, force: f32, color: u32) {
        for _ in 0..n {
            let (a, up) = (self.dice.range(0.0, TAU), self.dice.range(0.4, 1.3));
            let mut s = Speck::new(Sort::Flake, at, size * self.dice.range(0.6, 1.5), self.dice.range(0.5, 0.9), color);
            s.vel = vec3(a.sin(), up, a.cos()) * force * self.dice.range(0.5, 1.1);
            s.fall = 13.0;
            self.add(s);
        }
    }
    /// Un anneau qui s'élargit d'un coup.
    pub fn ring(&mut self, at: Vec3, size: f32, grow: f32, life: f32, color: u32) {
        let mut s = Speck::new(Sort::Ring, at, size, life, color);
        s.grow = grow;
        s.alpha = 0.9;
        self.add(s);
    }
    /// Un gros nuage.
    pub fn cloud(&mut self, at: Vec3, n: usize, size: f32, push: Vec3, spread: f32, color: u32) {
        for _ in 0..n {
            let d = vec3(self.dice.range(-1.0, 1.0), self.dice.range(-0.6, 1.0), self.dice.range(-1.0, 1.0));
            let mut s = Speck::new(Sort::Smoke, at + d * size * 0.5, size * self.dice.range(0.5, 1.0), self.dice.range(0.7, 1.5), color);
            s.vel = push * self.dice.range(0.3, 1.0) + d * spread;
            (s.drag, s.grow, s.alpha, s.angle, s.spin) = (2.6, size * 0.8, 0.8, d.x * 4.0, d.z);
            self.add(s);
        }
    }
}

/// Le bouquet d'une fusée.
fn bouquet(specks: &mut Specks, at: Vec3, color: u32) {
    specks.sparks(at, 70, 13.0, color);
    specks.sparks(at, 26, 7.0, 0xfff2c0);
    let mut s = Speck::new(Sort::Halo, at, 7.0, 0.5, color);
    s.alpha = 0.7;
    specks.add(s);
}

fn listen(
    mut commands: Commands,
    (time, land, library, paints): (Res<Time>, Res<Land>, Res<Library>, Res<Paints>),
    (party, shown): (Res<Party>, Res<Shown>),
    (mut specks, mut eye, mut fix): (ResMut<Specks>, ResMut<Eye>, ResMut<Fixtures>),
    (mut dazed, mut flying): (ResMut<Dazed>, ResMut<Flying>),
    mut heard: MessageReader<Heard>,
) {
    let now = time.elapsed_secs();
    let island = &*land.0;
    dazed.0.retain(|_, until| *until > now);
    let here = eye.target;
    // Plus c'est loin, moins ça secoue.
    let mut jolt = |at: Vec3, force: f32| eye.shake = eye.shake.max((force * (1.0 - at.distance(here) / 45.0)).clamp(0.0, 1.0));
    let body = |id: BodyId| shown.0.get(&id).copied();
    let player = |id: u8| body(id as BodyId);
    for Heard(e) in heard.read() {
        match e {
            Event::Splat { at, item } => {
                let at = Vec3::from(*at);
                specks.bits(at, 22, 0.1, 4.0, juice(*item));
                specks.bits(at, 8, 0.07, 3.2, 0xfff0d8);
                specks.ring(at, 0.15, 3.0, 0.25, juice(*item));
            }
            Event::Thud { at, force } => {
                let at = Vec3::from(*at);
                specks.dust(at, (4.0 + force * 14.0) as usize, 1.2 + force * 2.0);
                jolt(at, force * 0.5);
            }
            Event::Splash { at, force } => specks.splash(Vec3::from(*at), *force),
            Event::Goal { at } => {
                specks.confetti(Vec3::from(*at) + Vec3::Y, 90);
                specks.stars(Vec3::from(*at), 14, 0xffd84a);
            }
            Event::Punch { by, at, hit } => {
                let at = Vec3::from(*at);
                if *hit {
                    specks.stars(at, 7, 0xffd84a);
                    specks.ring(at, 0.2, 5.0, 0.18, 0xffffff);
                    jolt(at, if *by == party.me { 0.35 } else { 0.15 });
                } else {
                    specks.ring(at, 0.12, 1.8, 0.14, 0xffffff);
                }
            }
            Event::Ko { id } => {
                dazed.0.insert(*id, now + 2.1);
                if let Some(at) = body(*id) {
                    specks.stars(at + Vec3::Y * 1.2, 16, 0xffd84a);
                    jolt(at, 0.6);
                }
            }
            // Le bouchon et son fil sont l'affaire de `rod.rs`.
            Event::Shot { shot: Shot::Lure, .. } | Event::Burst { shot: Shot::Lure, .. } => {}
            // Bien plus que huit joueurs n'en lancent à la fois.
            Event::Shot { .. } if flying.shots.len() > 200 => {}
            Event::Shot { id, shot, from, vel, .. } => {
                let (model, size) = if *shot == Shot::Snow { ("snowball", 0.17) } else { ("energy", 0.42) };
                let at = Transform::from_translation(Vec3::from(*from)).with_scale(Vec3::splat(size));
                let entity = commands.spawn((piece(&library, &paints, model, WHITE, WHITE), at)).id();
                flying.shots.push(Flight { id: *id, shot: *shot, vel: Vec3::from(*vel), left: shot.life(), entity });
                if *shot == Shot::Energy {
                    specks.ring(Vec3::from(*from), 0.3, 7.0, 0.3, 0x8ae0ff);
                    jolt(Vec3::from(*from), 0.4);
                }
            }
            Event::Burst { id, shot, at } => {
                let at = Vec3::from(*at);
                if let Some(k) = flying.shots.iter().position(|f| f.id == *id) {
                    commands.entity(flying.shots.swap_remove(k).entity).despawn();
                }
                if *shot == Shot::Snow {
                    specks.bits(at, 16, 0.09, 3.4, 0xffffff);
                    specks.cloud(at, 5, 0.28, Vec3::ZERO, 1.2, 0xffffff);
                } else {
                    specks.sparks(at, 30, 7.0, 0x8ae0ff);
                    specks.ring(at, 0.4, 11.0, 0.35, 0x8ae0ff);
                    specks.cloud(at, 8, 0.6, Vec3::Y, 2.0, 0xd8f2ff);
                    jolt(at, 0.8);
                }
            }
            Event::Vworp { at } => {
                let at = Vec3::from(*at);
                for k in 0..4 {
                    specks.ring(at + Vec3::Y * (0.4 + k as f32 * 0.9), 0.5, 2.6, 0.9 + k as f32 * 0.25, 0x6aa8ff);
                }
                specks.sparks(at + Vec3::Y * 1.6, 24, 3.0, 0xbcd8ff);
            }
            Event::Cross { at } => {
                let at = Vec3::from(*at);
                specks.ring(at, 0.4, 6.0, 0.4, 0x9ae6ff);
                specks.bits(at, 18, 0.08, 3.6, 0xc8f4ff);
                specks.sparks(at, 14, 4.0, 0x7ad8ff);
            }
            Event::Vortex => jolt(island.spot(if here.y < DEEP { "anneauB" } else { "anneauA" }).at, 1.0),
            Event::Bong { ring } => {
                let spot = island.spot(if *ring == 0 { "anneauA" } else { "anneauB" });
                let at = spot.at + Vec3::Y * 1.6 + spot.ahead() * 0.3;
                specks.sparks(at, 40, 6.5, 0xffc04a);
                specks.ring(at, 0.5, 9.0, 0.35, 0xffe0a0);
                specks.stars(at, 8, 0xffd84a);
                jolt(at, 0.9);
            }
            Event::Cannon => {
                let (yaw, pitch) = fix.cannon;
                let dir = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
                let mouth = island.spot("canon").at + dir * 2.6;
                specks.cloud(mouth, 34, 0.9, dir * 13.0, 1.8, 0xf2ece2);
                specks.sparks(mouth, 26, 9.0, 0xffb03a);
                jolt(mouth, 1.0);
            }
            Event::Sneeze { at } => {
                let at = Vec3::from(*at);
                let out = island.spot("geant").ahead();
                specks.cloud(at, 40, 1.4, out * 26.0 + Vec3::Y * 4.0, 3.0, 0xffffff);
                specks.bits(at + out, 30, 0.12, 9.0, 0xd8f2ff);
                jolt(at, 1.0);
            }
            Event::Rocket { at, color } => {
                let (x, z) = (specks.dice.range(-2.0, 2.0), specks.dice.range(-2.0, 2.0));
                let rise = specks.dice.range(24.0, 31.0);
                let color = FIRES[*color as usize % FIRES.len()];
                flying.rockets.push(Rocket { at: Vec3::from(*at), vel: vec3(x, rise, z), left: 1.35, color });
                specks.cloud(Vec3::from(*at), 6, 0.4, Vec3::Y, 1.6, 0xf2ece2);
            }
            Event::Bell { .. } => fix.bell = 1.0,
            Event::Button { k, .. } => {
                if let Some(at) = game::buttons(island).get(*k as usize) {
                    specks.stars(*at, 10, 0xffd84a);
                    specks.ring(*at, 0.2, 3.0, 0.3, 0xffe9a0);
                }
            }
            Event::Dig { at, find: Find::Stone, .. } => specks.sparks(Vec3::from(*at) + Vec3::Y * 0.1, 12, 3.4, 0xffd08a),
            Event::Dig { at, find, .. } => {
                let at = Vec3::from(*at);
                specks.bits(at, 26, 0.12, 4.6, earth(island, at));
                specks.dust(at, 8, 1.8);
                match find {
                    Find::Chest | Find::Hoard => {
                        specks.confetti(at + Vec3::Y, 90);
                        specks.sparks(at + Vec3::Y * 0.8, 50, 7.0, 0xffd84a);
                        jolt(at, 0.5);
                    }
                    Find::Worm | Find::Button | Find::Junk(_) => specks.stars(at + Vec3::Y * 0.6, 7, 0xffd84a),
                    Find::Stone | Find::Nothing => {}
                }
            }
            Event::Forage { k, .. } => {
                if let Some(w) = island.wild.get(*k as usize) {
                    let color = match w.kind {
                        Growth::Berries => 0xc8325a,
                        Growth::Shroom(s) => [0xe2382e, 0x4a86d8, 0xf0b83a, 0x9a5ac8, 0xa9713f][s as usize % 5],
                    };
                    specks.bits(w.at + Vec3::Y * 0.5, 16, 0.07, 2.6, color);
                }
            }
            Event::Sand { at, crushed, .. } => {
                let at = Vec3::from(*at) + Vec3::Y * 0.15;
                specks.bits(at, if *crushed { 60 } else { 14 }, 0.08, if *crushed { 5.0 } else { 2.2 }, 0xe9d29a);
                if *crushed {
                    specks.cloud(at, 12, 0.5, Vec3::Y, 2.2, 0xf0dfb4);
                    jolt(at, 0.4);
                }
            }
            Event::Pet { at } => {
                let at = Vec3::from(*at) + Vec3::Y * 0.7;
                for _ in 0..7 {
                    let (x, z) = (specks.dice.range(-0.5, 0.5), specks.dice.range(-0.5, 0.5));
                    let mut s = Speck::new(Sort::Petal, at + vec3(x, 0.0, z), 0.12, 1.4, 0xff7aa8);
                    (s.vel, s.spin) = (vec3(x * 0.4, 1.3, z * 0.4), x * 5.0);
                    specks.add(s);
                }
            }
            Event::Sign { k, .. } => {
                let at = island.nth("signe", *k).at + Vec3::Y * 0.95;
                specks.sparks(at, 34, 4.5, 0x7ad8ff);
                specks.ring(at, 0.3, 5.0, 0.5, 0x9ae6ff);
            }
            Event::Star { k, .. } => {
                let at = island.nth("etoile", *k).at + Vec3::Y * 0.5;
                specks.stars(at, 20, 0xffa53a);
                specks.sparks(at, 24, 5.0, 0xffc04a);
            }
            Event::Block { k } => {
                let at = island.nth("bloc", *k).at;
                specks.stars(at + Vec3::Y * 0.9, 9, 0xffd84a);
                specks.dust(at - Vec3::Y * 0.4, 5, 1.0);
            }
            Event::Pad { k, good } => {
                let at = game::pads(island)[*k as usize % 4] + Vec3::Y * 0.3;
                specks.sparks(at, 18, 4.0, if *good { 0xffe07a } else { 0xff5a4a });
                specks.ring(at, 0.8, 3.0, 0.4, if *good { 0xffe07a } else { 0xff5a4a });
            }
            Event::Eat { player: id, item } => {
                if let Some(at) = player(*id) {
                    specks.bits(at + Vec3::Y * 0.95, 14, 0.055, 1.9, juice(*item));
                }
            }
            Event::Grab { player: id, .. } => {
                if let Some(at) = player(*id) {
                    specks.dust(at, 4, 1.0);
                }
            }
            Event::Caught { player: id, .. } => {
                if let Some(at) = player(*id) {
                    specks.cloud(at + Vec3::Y * 0.6, 14, 0.5, Vec3::Y, 2.4, 0xe9dcc0);
                    specks.stars(at + Vec3::Y, 8, 0xffd84a);
                }
            }
            Event::Prank { player: id, .. } | Event::Secret { player: id, .. } => {
                if let Some(at) = player(*id) {
                    specks.confetti(at + Vec3::Y * 1.3, 26);
                }
            }
            Event::Checkpoint { player: id, k } if *id == party.me && (1..=GATES.len()).contains(&(*k as usize)) => {
                let (x, z) = GATES[*k as usize - 1];
                specks.confetti(vec3(x, island.ground(x, z) + 1.5, z), if *k as usize == GATES.len() { 120 } else { 24 });
            }
            Event::Wish { player: id, .. } => {
                if let Some(at) = player(*id) {
                    specks.sparks(at + Vec3::Y, 60, 7.0, 0xffd84a);
                }
            }
            Event::Plop { at } => specks.splash(Vec3::from(*at), 0.12),
            // Les lots du casino dont on se sert. La boule à facettes a ses propres lumières.
            Event::Honk { at, item: Item::Popper } => {
                specks.confetti(Vec3::from(*at) + Vec3::Y * 0.4, 110);
                specks.ring(Vec3::from(*at), 0.2, 5.0, 0.2, 0xffffff);
            }
            Event::Honk { at, item: Item::Flute } => {
                for k in 0..6 {
                    let (x, z) = (specks.dice.range(-0.4, 0.4), specks.dice.range(-0.4, 0.4));
                    let color = [0x8aea5a, 0xffd84a, 0x5ad0ff][k % 3];
                    let mut s = Speck::new(Sort::Note, Vec3::from(*at) + vec3(x, 0.3, z), 0.16, 1.7 + k as f32 * 0.1, color);
                    s.vel = vec3(x * 1.4, 0.9 + k as f32 * 0.12, z * 1.4);
                    specks.add(s);
                }
            }
            Event::Honk { at, item: Item::Wand } => {
                specks.sparks(Vec3::from(*at) + Vec3::Y * 0.5, 46, 5.0, 0xc08aff);
                specks.stars(Vec3::from(*at) + Vec3::Y * 0.5, 14, 0xffe07a);
            }
            Event::Honk { at, item: Item::BigButton } => {
                specks.sparks(Vec3::from(*at), 90, 8.0, 0xffd84a);
                specks.stars(Vec3::from(*at) + Vec3::Y, 30, 0xffc22e);
                specks.ring(Vec3::from(*at), 0.4, 12.0, 0.5, 0xffe9a0);
            }
            Event::Won { player: id, prize } => {
                if let (Some(at), Some(lot)) = (player(*id), PRIZES.get(*prize as usize)) {
                    specks.confetti(at + Vec3::Y * 1.3, 20 + 30 * lot.tier as usize);
                    specks.stars(at + Vec3::Y * 1.2, 8, glint(lot.tier));
                }
            }
            Event::Bite { player: id } => {
                if let Some(at) = player(*id) {
                    specks.stars(at + Vec3::Y * 1.7, 5, 0xff5a4a);
                }
            }
            Event::Catch { player: id, fish, record, .. } => {
                if let Some(at) = player(*id) {
                    specks.splash(at + Vec3::Y * 0.7, 0.5);
                    let rank = fish.kind().rank;
                    if rank >= Rank::Rare || *record {
                        specks.confetti(at + Vec3::Y * 1.4, if rank == Rank::Legend { 130 } else { 50 });
                        specks.sparks(at + Vec3::Y * 1.6, 30, 5.0, crate::rod::tint(rank));
                    }
                }
            }
            Event::Slap { at, .. } => {
                let at = Vec3::from(*at);
                specks.bits(at, 16, 0.06, 3.6, 0xcdefff);
                specks.stars(at, 10, 0xffd84a);
                specks.ring(at, 0.25, 6.5, 0.2, 0xcdefff);
                jolt(at, 0.5);
            }
            Event::Teleport { at, .. } => specks.dust(Vec3::from(*at), 5, 1.2),
            Event::Dragon { on } => {
                specks.sparks(here + Vec3::Y * 9.0, 90, 16.0, if *on { 0xffd84a } else { 0x8aea5a });
                jolt(here, if *on { 1.0 } else { 0.4 });
            }
            _ => {}
        }
    }
}

/// Boules et fusées en vol.
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    (party, shown): (Res<Party>, Res<Shown>),
    mut specks: ResMut<Specks>,
    mut flying: ResMut<Flying>,
    mut all: Query<&mut Transform>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().min(0.05));
    let on = party.on();
    flying.shots.retain_mut(|f| {
        f.left -= dt;
        let Ok(mut at) = all.get_mut(f.entity) else { return false };
        if f.left <= 0.0 || !on {
            commands.entity(f.entity).despawn();
            return false;
        }
        f.vel.y -= f.shot.fall() * dt;
        at.translation += f.vel * dt;
        at.rotation *= Quat::from_rotation_x(dt * 9.0);
        if f.shot == Shot::Energy {
            let mut s = Speck::new(Sort::Halo, at.translation, 0.95 + (t * 50.0).sin() * 0.08, 1.0, 0x6fd0ff);
            s.alpha = 0.7;
            specks.hold(s, 0.0);
            let mut s = Speck::new(Sort::Spark, at.translation, 0.16, 0.45, 0xbfeaff);
            s.vel = -f.vel * 0.1;
            specks.add(s);
        } else if specks.dice.next() < dt * 40.0 {
            let mut s = Speck::new(Sort::Flake, at.translation, 0.05, 0.4, 0xffffff);
            s.fall = 3.0;
            specks.add(s);
        }
        true
    });
    flying.rockets.retain_mut(|r| {
        r.left -= dt;
        r.vel.y -= 7.0 * dt;
        r.at += r.vel * dt;
        if r.left <= 0.0 {
            bouquet(&mut specks, r.at, r.color);
            return false;
        }
        let mut s = Speck::new(Sort::Spark, r.at, 0.22, 0.6, 0xffd08a);
        s.fall = 4.0;
        specks.add(s);
        let mut s = Speck::new(Sort::Smoke, r.at, 0.16, 0.9, 0xf2ece2);
        (s.grow, s.alpha) = (0.4, 0.4);
        specks.add(s);
        true
    });
    // Ceux qui font tourner la tête à tout le monde laissent une traînée.
    let Some(state) = party.state.as_ref() else { return };
    for p in state.players.iter().filter(|p| p.fx == Some(game::Fx::Fast)) {
        if let Some(at) = shown.0.get(&(p.id as BodyId))
            && specks.dice.next() < dt * 24.0
        {
            let color = CLOTH[p.looks.cloth as usize % CLOTH.len()];
            let mut s = Speck::new(Sort::Smoke, *at + Vec3::Y * 0.6, 0.3, 0.5, color);
            (s.grow, s.alpha) = (0.5, 0.45);
            specks.add(s);
        }
    }
    // On reconnaît de loin qui a mangé quoi.
    for p in state.players.iter().filter(|p| p.online) {
        let (sort, color, up) = match p.fx {
            Some(Fx::Pep) => (Sort::Spark, 0xffe07a, 0.3),
            Some(Fx::Moon) => (Sort::Star, 0xfff4c0, 0.1),
            Some(Fx::Woozy) => (Sort::Petal, 0xc08aff, 1.5),
            Some(Fx::Tiny) => (Sort::Star, 0x8ac8ff, 0.4),
            Some(Fx::Starry) => (Sort::Star, 0xffd23a, 1.1),
            _ => continue,
        };
        if let Some(at) = shown.0.get(&(p.id as BodyId))
            && specks.dice.next() < dt * 13.0
        {
            let (x, z) = (specks.dice.range(-0.35, 0.35), specks.dice.range(-0.35, 0.35));
            let mut s = Speck::new(sort, *at + vec3(x, up, z), 0.1, 0.8, color);
            (s.vel, s.spin) = (vec3(x, 0.9, z), x * 9.0);
            specks.add(s);
        }
    }
    // Le point d'exclamation de ceux qui sont fâchés.
    for f in state.folk.iter().filter(|f| f.angry) {
        if let Some(at) = shown.0.get(&(FOLK + f.who as BodyId)) {
            let hop = (t * 7.0).sin().abs() * 0.12;
            for (y, size) in [(2.75, 0.17), (2.42, 0.1)] {
                let mut s = Speck::new(Sort::Star, *at + Vec3::Y * (y + hop), size, 1.0, 0xf2413f);
                s.angle = t * 3.0 + y * PI;
                specks.hold(s, 0.0);
            }
        }
    }
}

/// Il neige au col, et nulle part ailleurs.
fn snowfall(
    time: Res<Time>,
    land: Res<Land>,
    mut specks: ResMut<Specks>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut due: Local<f32>,
) {
    let Some(at) = eye.iter().next().map(|e| e.translation()) else { return };
    if at.y < DEEP {
        return;
    }
    *due += time.delta_secs() * land.0.snow_at(at.x, at.z).clamp(0.0, 1.0) * 95.0;
    while *due >= 1.0 {
        *due -= 1.0;
        let p = at + vec3(specks.dice.range(-17.0, 17.0), specks.dice.range(1.0, 11.0), specks.dice.range(-17.0, 17.0));
        if land.0.snow_at(p.x, p.z) < 0.15 {
            continue;
        }
        let mut s = Speck::new(Sort::Flake, p, specks.dice.range(0.025, 0.06), 5.0, 0xffffff);
        s.vel = vec3(specks.dice.range(-0.4, 0.9), specks.dice.range(-2.4, -1.4), specks.dice.range(-0.5, 0.5));
        s.alpha = 0.9;
        specks.add(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_squashy_item_has_its_juice() {
        for item in Item::ALL.iter().filter(|i| i.squashy()) {
            assert_ne!(juice(*item), 0xd8c8a8, "{item:?}");
        }
    }

    #[test]
    fn race_gates_are_on_land() {
        let island = Island::new();
        assert!(GATES.iter().all(|(x, z)| island.ground(*x, *z) > 0.0));
    }
}
