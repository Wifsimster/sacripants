//! Le vélo, tel qu'on le voit rouler : les roues tournent, le guidon suit, le tout penche dans les virages, et ceux qui
//! sont dessus avec.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::{BodyId, Item, Seat};

use crate::cast::{Body, Crowd, Shown};
use crate::eye::Eye;
use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::Specks;
use crate::party::Party;
use crate::rig::{CLOTH, Figure};
use crate::sound::{Noise, Play};
use crate::stroll::{Hero, Solid};

/// Les mêmes chiffres que dans `tools/models/wheels.ts`, en mètres.
const HUB: f32 = 0.26;
const BACK: f32 = -0.45;
const FRONT: f32 = 0.47;
const HEAD: Vec3 = vec3(0.0, 0.66, 0.3);
const CRANK: Vec3 = vec3(0.0, 0.27, -0.02);
/// L'axe autour duquel tourne le guidon.
const STEM: Vec3 = vec3(0.0, 0.935, -0.353);
/// Là où l'on s'assoit, devant et derrière.
const SADDLE: Vec3 = vec3(0.0, 0.545, -0.175);
const RACK: Vec3 = vec3(0.0, 0.625, -0.52);
/// Tours de roue pour un tour de pédalier.
const GEAR: f32 = 2.6;

/// Les pièces d'un vélo, et où elles en sont.
#[derive(Component)]
pub struct Gear {
    fork: Entity,
    front: Entity,
    back: Entity,
    crank: Entity,
    /// L'angle des roues, puis celui du pédalier.
    spin: f32,
    pedal: f32,
    /// Le guidon, l'inclinaison et la pente, en radians.
    turn: f32,
    lean: f32,
    pitch: f32,
    /// De combien le milieu du vélo dépasse du point où l'hôte le place.
    lift: f32,
    speed: f32,
    /// Vitesse à laquelle le cap tourne.
    swerve: f32,
    /// Où il était à l'image d'avant, et vers où il allait.
    was: Option<(Vec3, f32)>,
    /// Prochain cliquetis de la roue libre.
    tick: f32,
}

/// Chaque vélo a sa couleur, toujours la même.
pub fn paint(item: Item, id: BodyId) -> u32 {
    match item {
        Item::BikeBanana => 0x2f5fc4,
        Item::BikeGreen => 0x4f9a3c,
        Item::BikeBasket => 0xd8362e,
        Item::BikeWoods => 0xe08a2a,
        _ => CLOTH[id as usize % CLOTH.len()],
    }
}

/// Remonte un vélo : le modèle principal est déjà là, voici ce qui bouge.
pub fn assemble(e: &mut EntityCommands, library: &Library, paints: &Paints, item: Item, color: u32) {
    let wheel = match item {
        Item::BikeGreen => "bikeWheelMud",
        Item::BikeWoods => "bikeWheelTan",
        _ => "bikeWheel",
    };
    let part = |name: &str, at: Vec3| {
        (piece(library, paints, name, color, WHITE), Transform::from_translation(at), VisibilityRange::abrupt(0.0, 110.0))
    };
    let mut c = e.commands();
    let front = c.spawn(part(wheel, vec3(0.0, HUB, FRONT) - HEAD)).id();
    let fork = c.spawn(part(&format!("{}Fork", item.look().0), HEAD)).add_child(front).id();
    let back = c.spawn(part(wheel, vec3(0.0, HUB, BACK))).id();
    let crank = c.spawn(part("bikeCrank", CRANK)).id();
    e.add_children(&[fork, back, crank]).insert(Gear {
        fork,
        front,
        back,
        crank,
        spin: 0.0,
        pedal: 0.0,
        turn: 0.0,
        lean: 0.0,
        pitch: 0.0,
        lift: 0.0,
        speed: 0.0,
        swerve: 0.0,
        was: None,
        tick: 0.0,
    });
}

/// Passe après `cast::show`, qui a posé les vélos et les gens à plat.
#[allow(clippy::too_many_arguments)]
pub fn roll(
    time: Res<Time>,
    (party, hero, solid, eye): (Res<Party>, Res<Hero>, Res<Solid>, Res<Eye>),
    (crowd, mut shown, mut specks): (Res<Crowd>, ResMut<Shown>, ResMut<Specks>),
    mut play: MessageWriter<Play>,
    mut bikes: Query<(&Body, &mut Gear, &mut Transform)>,
    mut people: Query<(&mut Transform, &mut Figure), Without<Gear>>,
    mut parts: Query<&mut Transform, (Without<Gear>, Without<Figure>)>,
) {
    let Some(state) = party.state.as_ref() else { return };
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let who = |id: BodyId| if id == party.me as BodyId { Some(hero.body) } else { crowd.entity(id) };
    for (body, mut g, mut at) in &mut bikes {
        let base = at.translation;
        if base.distance(eye.target) > 120.0 {
            g.was = None;
            continue;
        }
        let nose = at.rotation * Vec3::Z;
        let yaw = nose.x.atan2(nose.z);
        let driver = state.players.iter().find(|p| p.ride == Some(body.id)).map(|p| p.id as BodyId);
        let behind = state.players.iter().find(|p| p.seat == Some(Seat::Rack(body.id))).map(|p| p.id as BodyId);
        let mine = hero.drive.filter(|_| driver == Some(party.me as BodyId));
        let size = driver.and_then(who).and_then(|e| people.get(e).ok()).map_or(1.0, |(_, f)| f.size / 1.25);

        // L'allure : on connaît la sienne ; celle des autres se lit sur le chemin parcouru.
        let (from, face) = g.was.replace((base, yaw)).filter(|w| w.0.distance(base) < 4.0).unwrap_or((base, yaw));
        let vel = (base - from) / dt;
        let fresh = mine.map_or(vel.dot(nose), |d| d.speed);
        g.speed += (fresh - g.speed) * if mine.is_some() { 1.0 } else { ease(10.0) };
        let swerve = ((yaw - face + PI).rem_euclid(TAU) - PI) / dt;
        g.swerve += (swerve - g.swerve) * ease(9.0);
        let speed = g.speed;

        // Le sol sous chaque roue.
        let floor = |z: f32| solid.0.floor(base + nose * z * size).map_or(0.0, |y| (y - base.y).clamp(-0.45, 0.45));
        let under = solid.0.floor(base).unwrap_or(base.y);
        let flies = driver.is_some() && base.y - under > 0.16;
        let (pitch, lift) = if flies {
            let climb = mine.map_or(vel.y, |_| hero.walker.vel.y);
            ((climb / speed.abs().max(4.0)).clamp(-0.6, 0.5) * 0.7, 0.0)
        } else {
            let (a, b) = (floor(BACK), floor(FRONT));
            (((b - a) / ((FRONT - BACK) * size)).atan(), a + (b - a) * -BACK / (FRONT - BACK))
        };
        g.pitch += (pitch - g.pitch) * ease(if flies { 5.0 } else { 16.0 });
        g.lift += (lift - g.lift) * ease(20.0);
        // Garé, il se repose sur sa béquille.
        let (lean, turn) = match (driver, mine) {
            (None, _) => (-0.15, 0.42),
            (_, Some(d)) => (-g.swerve * speed / 9.8 * 0.7, d.wheel * (0.7 - 0.05 * speed.abs()).max(0.2)),
            _ => (-g.swerve * speed / 9.8 * 0.7, (-0.95 * g.swerve / speed.abs().max(1.6)).atan() * 1.3),
        };
        g.lean += (lean.clamp(-0.44, 0.44) - g.lean) * ease(9.0);
        g.turn += (turn.clamp(-0.75, 0.75) - g.turn) * ease(14.0);

        g.spin = (g.spin + speed * dt / (HUB * size)).rem_euclid(TAU);
        let coasts = mine.is_some() && !hero.push && !flies && speed > 2.0;
        if !coasts && speed > 0.0 {
            g.pedal = (g.pedal + speed * dt / (HUB * size * GEAR)).rem_euclid(TAU);
        }
        // En roue libre, ça cliquette.
        if coasts && now > g.tick {
            g.tick = now + (0.62 / speed).clamp(0.055, 0.25);
            play.write(Play::at(Noise::Ratchet, base).loud(0.16).speed(0.9 + speed * 0.02));
        }

        at.translation = base + Vec3::Y * g.lift;
        at.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-g.pitch) * Quat::from_rotation_z(g.lean);
        at.scale = Vec3::splat(size);
        let mut put = |e: Entity, turn: Quat| {
            if let Ok(mut t) = parts.get_mut(e) {
                t.rotation = turn;
            }
        };
        put(g.fork, Quat::from_axis_angle(STEM.normalize(), -g.turn));
        put(g.front, Quat::from_rotation_x(g.spin));
        put(g.back, Quat::from_rotation_x(g.spin));
        put(g.crank, Quat::from_rotation_x(g.pedal));

        for (id, seat) in [(driver, SADDLE), (behind.filter(|_| driver.is_some()), RACK)] {
            let Some((id, e)) = id.and_then(|id| Some((id, who(id)?))) else { continue };
            let Ok((mut t, mut f)) = people.get_mut(e) else { continue };
            (t.translation, t.rotation) = (at.transform_point(seat), at.rotation);
            (f.crank, f.steer) = (g.pedal, g.turn);
            shown.0.insert(id, t.translation - Vec3::Y * 0.3);
        }
        // Un peu de poussière derrière, davantage quand l'arrière chasse.
        let skids = mine.map_or(0.0, |d| d.slip.abs() * 40.0);
        if driver.is_some() && !flies && speed > 4.0 && specks.dice.next() < dt * (speed * 0.7 + skids) {
            specks.dust(at.transform_point(vec3(0.0, 0.03, BACK)), 1, 0.5);
        }
    }
}
