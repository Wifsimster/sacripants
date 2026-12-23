//! Les engins, tels qu'on les voit rouler : les roues tournent, le guidon ou le volant suit, le vélo penche dans les virages,
//! le bolide crache des étincelles, et ceux qui sont dessus avec.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::{BodyId, FOLK, Item, Seat, State, kart};
use world::drive::KART;

use crate::cast::{Body, Crowd, Shown};
use crate::eye::Eye;
use crate::karts::{FLAIRS, Flair};
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::party::Party;
use crate::rig::{CLOTH, Figure, Mount};
use crate::sound::{Noise, Play};
use crate::stroll::{Hero, Solid};

/// Les mêmes chiffres que dans `tools/models/wheels.ts` et `racers.ts`, en mètres.
struct Chassis {
    /// Rayon des roues avant, puis arrière.
    hubs: (f32, f32),
    front: f32,
    back: f32,
    /// Là où l'on s'assoit.
    seat: Vec3,
    /// L'axe autour duquel tourne ce que l'on tient.
    stem: Vec3,
}

const BIKE: Chassis =
    Chassis { hubs: (0.26, 0.26), front: 0.47, back: -0.45, seat: vec3(0.0, 0.545, -0.175), stem: vec3(0.0, 0.935, -0.353) };
const RACER: Chassis =
    Chassis { hubs: (0.19, 0.235), front: 0.62, back: -0.58, seat: vec3(0.0, 0.3, -0.16), stem: vec3(0.0, 0.48, -0.878) };

const HEAD: Vec3 = vec3(0.0, 0.66, 0.3);
/// Le moyeu du volant.
const STEER: Vec3 = vec3(0.0, 0.62, 0.2);
const CRANK: Vec3 = vec3(0.0, 0.27, -0.02);
/// La place du passager, à vélo.
const RACK: Vec3 = vec3(0.0, 0.625, -0.52);
/// Le dessus de la première pédale, autour du pédalier.
const PEDAL: Vec3 = vec3(0.125, 0.085, 0.0);
/// Où se tient celui de derrière : aux flancs de son conducteur, dans le repère de son buste.
const WAIST: Vec3 = vec3(0.1, 0.07, -0.045);
/// Tours de roue pour un tour de pédalier.
const GEAR: f32 = 2.6;
/// D'une roue à l'autre d'un même essieu, à partir du milieu.
const TRACK: f32 = 0.5;
/// Le goudron est posé un peu au-dessus de la terre.
pub const TAR: f32 = 0.035;

/// Ce qui bouge sur un engin.
enum Parts {
    Bike { fork: Entity, front: Entity, back: Entity, crank: Entity },
    Kart { wheel: Entity, front: [Entity; 2], back: [Entity; 2] },
}

/// Les pièces d'un engin, et où elles en sont.
#[derive(Component)]
pub struct Gear {
    parts: Parts,
    /// La poignée du guidon, pour un vélo.
    grip: Vec3,
    /// L'angle des roues avant et arrière, puis celui du pédalier.
    spin: (f32, f32),
    pedal: f32,
    /// Le guidon, l'inclinaison et la pente, en radians.
    turn: f32,
    lean: f32,
    pitch: f32,
    /// De combien le milieu dépasse du point où l'hôte le place.
    lift: f32,
    speed: f32,
    /// Vitesse à laquelle le cap tourne.
    swerve: f32,
    /// Où il était à l'image d'avant, et vers où il allait.
    was: Option<(Vec3, f32)>,
    /// Prochain cliquetis de la roue libre.
    tick: f32,
}

/// Ce que les moteurs ont à dire.
#[derive(Resource, Default)]
pub struct Motors {
    /// Le sien, et son régime : de 0 à l'arrêt à 1 à fond.
    pub mine: Option<(BodyId, f32)>,
    /// Le plus proche des autres, son régime, et à combien de mètres il est.
    pub near: Option<(BodyId, f32, f32)>,
    /// Les pneus crient, de 0 à 1.
    pub skid: f32,
}

/// Chaque engin a sa couleur, toujours la même ; les bolides sont peints d'usine.
pub fn paint(item: Item, id: BodyId) -> u32 {
    match item {
        Item::Kart => WHITE,
        Item::BikeBanana => 0x2f5fc4,
        Item::BikeGreen => 0x4f9a3c,
        Item::BikeBasket => 0xd8362e,
        Item::BikeWoods => 0xe08a2a,
        _ => CLOTH[id as usize % CLOTH.len()],
    }
}

/// Le milieu de la poignée, du côté +x : chaque vélo a son guidon.
fn grip(item: Item) -> Vec3 {
    match item {
        Item::BikeBanana => vec3(0.206, 0.88, 0.095),
        Item::BikeGreen => vec3(0.202, 0.876, 0.11),
        Item::BikeWoods => vec3(0.208, 0.849, 0.14),
        _ => vec3(0.206, 0.837, 0.13),
    }
}

/// Un point de la moitié droite, et son reflet à gauche.
fn twice(p: Vec3) -> [Vec3; 2] {
    [p, p * vec3(-1.0, 1.0, 1.0)]
}

/// Où l'on pose les pieds et les mains, sur un vélo, selon l'angle du pédalier et la rotation de la fourche.
fn holds(grip: Vec3, pedal: f32, fork: Quat) -> ([Vec3; 2], [Vec3; 2]) {
    let feet = [1.0, -1.0].map(|s| CRANK + Quat::from_rotation_x(pedal) * (PEDAL * vec3(s, s, 1.0)) + Vec3::Y * 0.011);
    (feet, twice(grip).map(|p| HEAD + fork * (p - HEAD)))
}

/// L'angle du volant : il tourne plus que les roues, mais pas au point de se nouer les bras.
fn helm(turn: f32) -> Quat {
    Quat::from_axis_angle(RACER.stem.normalize(), (-turn * 1.6).clamp(-0.8, 0.8)) * Quat::from_rotation_x(0.5)
}

/// Les mains à dix heures dix, le volant dans l'angle que voilà. Les pieds, eux, se débrouillent.
fn clutch(wheel: Quat) -> [Vec3; 2] {
    [1.0, -1.0].map(|s| STEER + wheel * vec3(s * 0.14, 0.035, -0.012))
}

/// Qui tient le volant : un joueur, ou un villageois.
pub fn driver(state: &State, ride: BodyId) -> Option<BodyId> {
    let player = state.players.iter().find(|p| p.ride == Some(ride)).map(|p| p.id as BodyId);
    player.or_else(|| state.folk.iter().find(|f| f.ride == Some(ride)).map(|f| f.who.body()))
}

/// Remonte un engin : le modèle principal est déjà là, voici ce qui bouge.
pub fn assemble(e: &mut EntityCommands, library: &Library, paints: &Paints, (item, id): (Item, BodyId), color: u32) {
    let part = |name: &str, at: Vec3| {
        (piece(library, paints, name, color, WHITE), Transform::from_translation(at), VisibilityRange::abrupt(0.0, 110.0))
    };
    let mut c = e.commands();
    let (parts, all) = if item == Item::Kart {
        let k = kart(id);
        let wheel = c.spawn(part(&format!("kart{k}Steer"), STEER)).id();
        let mut pair = |end: &str, x: f32, y: f32, z: f32| {
            let name = format!("kart{k}{end}");
            [1.0, -1.0].map(|s| c.spawn(part(&name, vec3(s * x, y, z))).id())
        };
        let front = pair("Front", 0.5, RACER.hubs.0, RACER.front);
        let back = pair("Back", 0.53, RACER.hubs.1, RACER.back);
        (Parts::Kart { wheel, front, back }, vec![wheel, front[0], front[1], back[0], back[1]])
    } else {
        let wheel = match item {
            Item::BikeGreen => "bikeWheelMud",
            Item::BikeWoods => "bikeWheelTan",
            _ => "bikeWheel",
        };
        let front = c.spawn(part(wheel, vec3(0.0, BIKE.hubs.0, BIKE.front) - HEAD)).id();
        let fork = c.spawn(part(&format!("{}Fork", item.look().0), HEAD)).add_child(front).id();
        let back = c.spawn(part(wheel, vec3(0.0, BIKE.hubs.1, BIKE.back))).id();
        let crank = c.spawn(part("bikeCrank", CRANK)).id();
        (Parts::Bike { fork, front, back, crank }, vec![fork, back, crank])
    };
    e.add_children(&all).insert(Gear {
        parts,
        grip: grip(item),
        spin: (0.0, 0.0),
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

/// Passe après `cast::show`, qui a posé les engins et les gens à plat.
#[allow(clippy::too_many_arguments)]
pub fn roll(
    time: Res<Time>,
    (party, land, hero, solid, eye): (Res<Party>, Res<Land>, Res<Hero>, Res<Solid>, Res<Eye>),
    (crowd, mut shown, mut specks, mut motors): (Res<Crowd>, ResMut<Shown>, ResMut<Specks>, ResMut<Motors>),
    mut play: MessageWriter<Play>,
    mut all: Query<(&Body, &mut Gear, &mut Transform)>,
    mut people: Query<(&mut Transform, &mut Figure), Without<Gear>>,
    mut parts: Query<&mut Transform, (Without<Gear>, Without<Figure>)>,
) {
    let last = std::mem::take(&mut *motors).near.map(|n| n.0);
    let Some(state) = party.state.as_ref() else { return };
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let who = |id: BodyId| if id == party.me as BodyId { Some(hero.body) } else { crowd.entity(id) };
    for (body, mut g, mut at) in &mut all {
        let base = at.translation;
        let far = base.distance(eye.target);
        if far > 120.0 {
            g.was = None;
            continue;
        }
        let kart = matches!(g.parts, Parts::Kart { .. });
        let c = if kart { &RACER } else { &BIKE };
        let nose = at.rotation * Vec3::Z;
        let right = at.rotation * Vec3::NEG_X;
        let yaw = nose.x.atan2(nose.z);
        let driver = driver(state, body.id);
        let behind = state.players.iter().find(|p| p.seat == Some(Seat::Rack(body.id))).map(|p| p.id as BodyId);
        let mine = hero.drive.filter(|_| driver == Some(party.me as BodyId));
        // L'engin est à la taille de l'enfant qui le mène ; les adultes, eux, se tassent.
        let child = driver.filter(|d| *d < FOLK).and_then(who).and_then(|e| people.get(e).ok());
        let size = child.map_or(1.0, |(_, f)| f.size / 1.25);

        // L'allure : on connaît la sienne ; celle des autres se lit sur le chemin parcouru.
        let (from, face) = g.was.replace((base, yaw)).filter(|w| w.0.distance(base) < 4.0).unwrap_or((base, yaw));
        let vel = (base - from) / dt;
        let fresh = mine.map_or(vel.dot(nose), |d| d.speed);
        g.speed += (fresh - g.speed) * if mine.is_some() { 1.0 } else { ease(10.0) };
        let swerve = ((yaw - face + PI).rem_euclid(TAU) - PI) / dt;
        g.swerve += (swerve - g.swerve) * ease(9.0);
        let speed = g.speed;

        // Le sol sous chaque roue.
        let floor = |by: Vec3| solid.0.floor(base + by * size).map_or(0.0, |y| (y - base.y).clamp(-0.45, 0.45));
        let under = solid.0.floor(base).unwrap_or(base.y);
        let flies = driver.is_some() && base.y - under > 0.16;
        let (pitch, lift) = if flies {
            let climb = mine.map_or(vel.y, |_| hero.walker.vel.y);
            ((climb / speed.abs().max(4.0)).clamp(-0.6, 0.5) * 0.7, 0.0)
        } else {
            let (a, b) = (floor(nose * c.back), floor(nose * c.front));
            (((b - a) / ((c.front - c.back) * size)).atan(), a + (b - a) * -c.back / (c.front - c.back))
        };
        g.pitch += (pitch - g.pitch) * ease(if flies { 5.0 } else { 16.0 });
        g.lift += (lift - g.lift) * ease(20.0);
        let (lean, most) = match driver {
            // Quatre roues : il épouse la pente, et s'écrase un peu sur l'extérieur.
            _ if kart => {
                let slope = if flies { 0.0 } else { ((floor(-right * TRACK) - floor(right * TRACK)) / (2.0 * TRACK * size)).atan() };
                (slope + (g.swerve * speed * 0.005).clamp(-0.09, 0.09), 0.5)
            }
            // Garé, un vélo se repose sur sa béquille ; lancé, il penche vers l'intérieur.
            None => (-0.15, 0.44),
            Some(_) => (-g.swerve * speed / 9.8 * 0.7, 0.44),
        };
        let turn = match (driver, mine) {
            (None, _) => {
                if kart {
                    0.0
                } else {
                    0.42
                }
            }
            (_, Some(d)) if kart => d.wheel * 0.5 - d.slip * 0.5,
            (_, Some(d)) => d.wheel * (0.7 - 0.05 * speed.abs()).max(0.2),
            _ => (-0.95 * g.swerve / speed.abs().max(1.6)).atan() * 1.3,
        };
        g.lean += (lean.clamp(-most, most) - g.lean) * ease(9.0);
        g.turn += (turn.clamp(-0.75, 0.75) - g.turn) * ease(14.0);

        let round = |hub: f32| speed * dt / (hub * size);
        g.spin = ((g.spin.0 + round(c.hubs.0)).rem_euclid(TAU), (g.spin.1 + round(c.hubs.1)).rem_euclid(TAU));
        let coasts = !kart && mine.is_some() && !hero.push && !flies && speed > 2.0;
        if !coasts && speed > 0.0 {
            g.pedal = (g.pedal + round(c.hubs.0 * GEAR)).rem_euclid(TAU);
        }
        // En roue libre, ça cliquette.
        if coasts && now > g.tick {
            g.tick = now + (0.62 / speed).clamp(0.055, 0.25);
            play.write(Play::at(Noise::Ratchet, base).loud(0.16).speed(0.9 + speed * 0.02));
        }

        let tar = if land.0.track.on(base) { TAR } else { 0.0 };
        at.translation = base + Vec3::Y * (g.lift + tar);
        at.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-g.pitch) * Quat::from_rotation_z(g.lean);
        at.scale = Vec3::splat(size);
        let mut put = |e: Entity, turn: Quat| {
            if let Ok(mut t) = parts.get_mut(e) {
                t.rotation = turn;
            }
        };
        let (feet, mut hands) = match &g.parts {
            Parts::Bike { fork, front, back, crank } => {
                let turned = Quat::from_axis_angle(c.stem.normalize(), -g.turn);
                put(*fork, turned);
                put(*front, Quat::from_rotation_x(g.spin.0));
                put(*back, Quat::from_rotation_x(g.spin.1));
                put(*crank, Quat::from_rotation_x(g.pedal));
                holds(g.grip, g.pedal, turned)
            }
            Parts::Kart { wheel, front, back } => {
                let turned = helm(g.turn);
                put(*wheel, turned);
                front.iter().for_each(|e| put(*e, Quat::from_rotation_y(-g.turn) * Quat::from_rotation_x(g.spin.0)));
                back.iter().for_each(|e| put(*e, Quat::from_rotation_x(g.spin.1)));
                ([Vec3::ZERO; 2], clutch(turned))
            }
        };

        // Le conducteur d'abord, puis celui qui s'accroche à lui.
        for (id, seat) in [(driver, c.seat), (behind.filter(|_| driver.is_some()), RACK)] {
            let Some((id, e)) = id.and_then(|id| Some((id, who(id)?))) else { continue };
            let Ok((mut t, mut f)) = people.get_mut(e) else { continue };
            (t.translation, t.rotation) = (at.transform_point(seat), at.rotation);
            let near = |p: Vec3| (p - seat) * size / f.size;
            f.mount = Mount { feet: feet.map(near), hands: hands.map(near), crank: g.pedal, steer: g.turn };
            hands = twice(WAIST).map(|p| seat + f.trunk * p / size);
            shown.0.insert(id, t.translation - Vec3::Y * 0.3);
        }
        if driver.is_none() {
            continue;
        }
        // Un peu de poussière derrière, davantage quand l'arrière chasse.
        let slip = mine.map_or_else(|| if speed > 5.0 { right.dot(vel).atan2(vel.dot(nose)) } else { 0.0 }, |d| d.slip).abs();
        let dusty = if kart && tar > 0.0 { 0.0 } else { speed * 0.7 };
        let skids = if kart { 0.0 } else { slip * 40.0 };
        if !flies && speed > 4.0 && specks.dice.next() < dt * (dusty + skids) {
            specks.dust(at.transform_point(vec3(0.0, 0.03, c.back)), 1, 0.5);
        }
        if kart {
            let pace = (speed.abs() / KART.top).min(1.5);
            let skid = if flies { 0.0 } else { ((slip - 0.12) * 3.0).clamp(0.0, 1.0) * (speed / 8.0).clamp(0.0, 1.0) };
            // Deux bolides côte à côte ne se disputent pas l'oreille : celui que l'on entendait la garde.
            let rank = |id: BodyId, far: f32| if last == Some(id) { far - 2.0 } else { far };
            if let Some(d) = mine {
                (motors.mine, motors.skid) = (Some((body.id, pace)), if d.drift != 0.0 { skid.max(0.55) } else { skid });
            } else if motors.near.is_none_or(|n| rank(body.id, far) < rank(n.0, n.2)) {
                motors.near = Some((body.id, pace, far));
            }
            let flair = &FLAIRS[game::kart(body.id)];
            let sparks = mine.filter(|d| d.drift != 0.0).map(|d| d.sparks());
            burn(&mut specks, &at, vel, flair, (skid, sparks, mine.map_or(pace > 1.08, |d| d.boost > 0.0)), (dt, now));
            if speed > 3.0 {
                flair.sow(&mut specks, &at, pace, dt);
            }
        }
    }
}

/// La gomme fume, le bitume étincelle, et le turbo crache.
fn burn(
    specks: &mut Specks,
    at: &Transform,
    vel: Vec3,
    flair: &Flair,
    (skid, sparks, turbo): (f32, Option<u8>, bool),
    (dt, now): (f32, f32),
) {
    let ahead = at.rotation * Vec3::Z;
    for side in [1.0, -1.0] {
        let tyre = at.transform_point(vec3(side * 0.53, 0.05, RACER.back - 0.1));
        if specks.dice.next() < dt * 30.0 * skid {
            // Elle monte aussi vite qu'elle gonfle : le sol ne la coupe pas.
            let mut s = Speck::new(Sort::Smoke, tyre + Vec3::Y * 0.15, 0.2, 0.7, 0xf2ece6);
            s.vel = vel * 0.25 + vec3(specks.dice.range(-0.5, 0.5), specks.dice.range(1.1, 1.7), specks.dice.range(-0.5, 0.5));
            (s.drag, s.grow, s.alpha, s.angle) = (1.5, 0.7, 0.5, specks.dice.range(-3.0, 3.0));
            specks.add(s);
        }
        // Blanches, puis bleues, puis orange : lâcher au bon moment, cela se voit.
        if let Some(rank) = sparks {
            let color = [0xfff6d8, 0x5ac0ff, 0xff8a2a][rank as usize % 3];
            for _ in 0..(dt * [40.0, 80.0, 120.0][rank as usize % 3] + specks.dice.next()) as usize {
                let mut s = Speck::new(Sort::Spark, tyre, 0.045 + 0.04 * f32::from(rank), 0.3, color);
                // Emportées par le bolide : elles giclent de la roue au lieu de rester sur place.
                s.vel = vel * 0.8 - ahead * specks.dice.range(0.0, 2.0)
                    + vec3(specks.dice.range(-2.0, 2.0), specks.dice.range(1.4, 4.2), specks.dice.range(-2.0, 2.0));
                s.fall = 11.0;
                specks.add(s);
            }
            if rank > 0 {
                let mut halo = Speck::new(Sort::Halo, tyre + Vec3::Y * 0.08, 0.5 + 0.2 * f32::from(rank), 1.0, color);
                halo.alpha = 0.4 + 0.12 * (now * 50.0 + side).sin();
                specks.hold(halo, 0.0);
                // Une étoile qui crépite contre la gomme : de derrière, on ne voit qu'elle.
                let mut star = Speck::new(Sort::Star, tyre + Vec3::Y * 0.1, 0.0, 1.0, color);
                star.size = (0.16 + 0.09 * f32::from(rank)) * specks.dice.range(0.75, 1.2);
                star.angle = specks.dice.range(0.0, TAU);
                specks.hold(star, 0.0);
            }
        }
    }
    for side in flair.sides().iter().filter(|_| turbo) {
        let pipe = at.transform_point(flair.pipe * vec3(*side, 1.0, 1.0));
        for k in 0..3 {
            let back = pipe - ahead * flair.flame * (0.3 + k as f32 * 0.4);
            let mut s = Speck::new(Sort::Flame, back, flair.flame * (1.0 - k as f32 * 0.22), 1.0, [0x9adfff, 0xffffff, 0xffffff][k]);
            s.stretch = 1.2;
            specks.hold(s, side * 0.3 + k as f32 * 0.27);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limbs::{ANKLE, ARM};
    use crate::poses::Memory;
    use game::Stance;

    #[test]
    fn feet_stay_on_the_pedals_and_hands_on_the_grips() {
        const DT: f32 = 1.0 / 60.0;
        for item in Item::GANG.into_iter().chain([Item::Bike]) {
            for steer in [-0.75, -0.3, 0.0, 0.5, 0.75_f32] {
                let mut f = Figure::new(true, 0.3);
                f.stance = Stance::Pedal;
                let (mut memory, mut at) = (Memory::default(), Transform::from_translation(BIKE.seat));
                for k in 0..300 {
                    let (pedal, fork) = (k as f32 * 0.17, Quat::from_axis_angle(BIKE.stem.normalize(), -steer));
                    let (feet, hands) = holds(grip(item), pedal, fork);
                    let near = |p: Vec3| (p - BIKE.seat) / f.size;
                    f.mount = Mount { feet: feet.map(near), hands: hands.map(near), crank: pedal, steer };
                    // On accélère, on freine : le buste bouge, pas les appuis.
                    at.translation.z += (6.0 + 5.0 * (k as f32 * 0.05).sin()) * DT;
                    let j = memory.pose(&f, false, &at, Vec2::ZERO, k as f32 * DT, DT);
                    for i in 0..2 {
                        let [.., foot] = j.stem(Transform::IDENTITY, j.hips(), i);
                        let sole = foot * vec3(0.0, -ANKLE, 0.045);
                        let palm = j.sleeve(j.trunk(), i)[1] * vec3(0.0, -ARM[1] * j.long[i], 0.0);
                        let (slip, loose) = (sole.distance(near(feet[i])) * f.size, palm.distance(near(hands[i])) * f.size);
                        assert!(slip < 0.012 && loose < 0.004, "{item:?} {steer} {pedal:.2} {i} : pied à {slip} m, main à {loose} m");
                    }
                }
            }
        }
    }
    #[test]
    fn hands_stay_on_the_steering_wheel() {
        const DT: f32 = 1.0 / 60.0;
        // Un enfant, puis un adulte qui s'est tassé.
        for size in [1.25, 1.42] {
            for steer in [-0.75, -0.3, 0.0, 0.5, 0.75_f32] {
                let mut f = Figure::new(true, 0.3);
                (f.stance, f.size) = (Stance::Drive, size);
                let near = |p: Vec3| (p - RACER.seat) / size;
                let hands = clutch(helm(steer)).map(near);
                f.mount = Mount { hands, steer, ..default() };
                let (mut memory, mut at) = (Memory::default(), Transform::from_translation(RACER.seat));
                for k in 0..200 {
                    at.translation.z += (12.0 + 6.0 * (k as f32 * 0.05).sin()) * DT;
                    let j = memory.pose(&f, false, &at, Vec2::ZERO, k as f32 * DT, DT);
                    for i in 0..2 {
                        let palm = j.sleeve(j.trunk(), i)[1] * vec3(0.0, -ARM[1] * j.long[i], 0.0);
                        let loose = palm.distance(hands[i]) * size;
                        assert!(loose < 0.02, "{size} {steer} {i} : main à {loose} m");
                    }
                }
            }
        }
    }
}
