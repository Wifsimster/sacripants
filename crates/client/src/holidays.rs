//! Ce que les vacances laissent derrière elles : des trous, des coffres ouverts, des châteaux de sable, des buissons grignotés.

use std::f32::consts::PI;

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::{BodyId, Castle, Event, Find};

use crate::cast::Shown;
use crate::hud::paint;
use crate::look::library::{Growing, Library, WHITE, piece};
use crate::look::{Land, Paints};
use crate::party::{Heard, Party};
use crate::stroll::Solid;

/// Secondes avant qu'un trou ne se rebouche, et qu'un coffre ouvert ne s'efface.
const HOLE: f32 = 75.0;
const CHEST: f32 = 16.0;
/// Trous visibles en même temps.
const MOST_HOLES: usize = 60;

/// Se creuse d'un coup, et se referme à la fin de sa vie.
#[derive(Component)]
struct Hole(f32);

/// Un coffre sorti de terre, et son couvercle qui bascule.
#[derive(Component)]
struct Loot {
    since: f32,
    /// Là où il s'arrête de monter.
    top: Vec3,
    lid: bool,
}

/// Ce qui saute hors du trou : un ver, un bouton.
#[derive(Component)]
struct Tossed {
    vel: Vec3,
    left: f32,
}

#[derive(Component)]
struct Built {
    castle: Castle,
    since: f32,
}

pub struct HolidaysPlugin;

impl Plugin for HolidaysPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dig, build, graze, settle).chain());
    }
}

/// Chaque coup de pelle laisse une trace.
fn dig(
    mut commands: Commands,
    time: Res<Time>,
    (land, library, paints, solid): (Res<Land>, Res<Library>, Res<Paints>, Res<Solid>),
    shown: Res<Shown>,
    holes: Query<(Entity, &Hole)>,
    mut heard: MessageReader<Heard>,
) {
    let now = time.elapsed_secs();
    let see = |d: f32| VisibilityRange::abrupt(0.0, d);
    for Heard(e) in heard.read() {
        let Event::Dig { player, at, find, .. } = e else { continue };
        if *find == Find::Stone {
            continue;
        }
        let at = Vec3::from(*at);
        // Le sable du bac est plus haut que la terre.
        let at = at.with_y(solid.0.floor(at).filter(|y| (y - at.y).abs() < 0.6).unwrap_or(at.y));
        let tilt = Quat::from_rotation_arc(Vec3::Y, land.0.normal(at.x, at.z));
        let spin = Quat::from_rotation_y(at.x * 7.0 + at.z * 3.0);
        let place = Transform::from_translation(at + Vec3::Y * 0.02).with_rotation(tilt * spin).with_scale(Vec3::ZERO);
        commands.spawn((piece(&library, &paints, "hole", WHITE, WHITE), place, Hole(now), see(110.0)));
        if let Some((oldest, _)) = holes.iter().min_by(|a, b| a.1.0.total_cmp(&b.1.0)).filter(|_| holes.iter().len() >= MOST_HOLES) {
            commands.entity(oldest).despawn();
        }
        let from = shown.0.get(&(*player as BodyId)).copied().unwrap_or(at + Vec3::Z);
        let yaw = (from.x - at.x).atan2(from.z - at.z);
        match find {
            Find::Chest | Find::Hoard => {
                let turn = Transform::from_translation(at - Vec3::Y).with_rotation(Quat::from_rotation_y(yaw));
                for (model, up, back) in [("chestBase", 0.0, 0.0), ("chestLid", 0.62, -0.4)] {
                    let top = at + turn.rotation * vec3(0.0, up, back);
                    let what = Loot { since: now, top, lid: up > 0.0 };
                    commands.spawn((piece(&library, &paints, model, WHITE, WHITE), turn, what, see(140.0)));
                }
            }
            Find::Worm | Find::Button => {
                let (model, size) = if *find == Find::Worm { ("worm", 4.0) } else { ("button", 0.75) };
                let place = Transform::from_translation(at + Vec3::Y * 0.2).with_scale(Vec3::splat(size));
                let vel = vec3((from.x - at.x) * 0.5, 5.2, (from.z - at.z) * 0.5);
                commands.spawn((piece(&library, &paints, model, WHITE, WHITE), place, Tossed { vel, left: 0.55 }, see(60.0)));
            }
            _ => {}
        }
    }
}

/// Les châteaux de la partie, et eux seuls.
fn build(
    mut commands: Commands,
    time: Res<Time>,
    (library, paints, party): (Res<Library>, Res<Paints>, Res<Party>),
    all: Query<(Entity, &Built)>,
) {
    let castles = party.state.as_ref().map_or(&[][..], |s| &s.fixtures.castles);
    for (e, b) in &all {
        if !castles.contains(&b.castle) {
            commands.entity(e).despawn();
        }
    }
    for c in castles.iter().filter(|c| all.iter().all(|(_, b)| b.castle != **c)) {
        let color = party.state.as_ref().and_then(|s| s.player(c.by)).map_or(WHITE, paint);
        let model = format!("castle{}", c.stage.clamp(1, Castle::DONE));
        let at = Transform::from_translation(Vec3::from(c.at) - Vec3::Y * 0.02).with_rotation(Quat::from_rotation_y(c.yaw));
        let built = Built { castle: *c, since: time.elapsed_secs() };
        commands.spawn((piece(&library, &paints, &model, color, WHITE), at, built, VisibilityRange::abrupt(0.0, 120.0)));
    }
}

/// Ce qui a été mangé n'est plus là.
fn graze(party: Res<Party>, mut was: Local<Vec<u16>>, mut all: Query<(&Growing, &mut Visibility)>) {
    let eaten = party.state.as_ref().map_or(&[][..], |s| &s.fixtures.eaten);
    if *was == eaten {
        return;
    }
    *was = eaten.to_vec();
    for (g, mut seen) in &mut all {
        seen.set_if_neq(if eaten.contains(&g.0) { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// Un ressort : dépasse un peu son but avant de s'y poser.
fn spring(t: f32, seconds: f32) -> f32 {
    let f = (t / seconds).clamp(0.0, 1.0);
    f + (f * PI).sin() * 0.22 * (1.0 - f)
}

type Mine<'w, 's, T, X, Y, Z> = Query<'w, 's, (Entity, &'static mut T, &'static mut Transform), (Without<X>, Without<Y>, Without<Z>)>;

/// Tout cela apparaît, bouge un instant, et disparaît en son temps.
fn settle(
    mut commands: Commands,
    (time, party): (Res<Time>, Res<Party>),
    mut holes: Mine<Hole, Loot, Tossed, Built>,
    mut loot: Mine<Loot, Hole, Tossed, Built>,
    mut tossed: Mine<Tossed, Hole, Loot, Built>,
    mut built: Mine<Built, Hole, Loot, Tossed>,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().min(0.05));
    let on = party.on();
    let wane = |age: f32, life: f32| ((life - age) / 1.2).clamp(0.0, 1.0);
    for (e, h, mut at) in &mut holes {
        let age = now - h.0;
        if age > HOLE || !on {
            commands.entity(e).despawn();
        }
        at.scale = Vec3::splat(0.55 * spring(age, 0.22) * wane(age, HOLE));
    }
    for (e, l, mut at) in &mut loot {
        let age = now - l.since;
        if age > CHEST || !on {
            commands.entity(e).despawn();
        }
        at.translation = l.top - Vec3::Y * (1.0 - spring(age, 0.45)) * 0.9;
        at.scale = Vec3::splat(wane(age, CHEST));
        if l.lid {
            // Le couvercle s'ouvre une fois le coffre sorti.
            let yaw = at.rotation.to_euler(EulerRot::YXZ).0;
            at.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-1.5 * spring(age - 0.5, 0.35));
        }
    }
    for (e, mut t, mut at) in &mut tossed {
        t.left -= dt;
        t.vel.y -= 16.0 * dt;
        at.translation += t.vel * dt;
        at.rotation = Quat::from_rotation_y(now * 11.0);
        if t.left <= 0.0 || !on {
            commands.entity(e).despawn();
        }
    }
    for (_, b, mut at) in &mut built {
        let k = spring(now - b.since, 0.24);
        at.scale = vec3(1.1 - 0.1 * k, 0.72 + 0.28 * k, 1.1 - 0.1 * k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::models::models;

    #[test]
    fn a_spring_ends_where_it_should() {
        assert_eq!((spring(-1.0, 0.3), spring(0.3, 0.3), spring(9.0, 0.3)), (0.0, 1.0, 1.0));
        assert!(spring(0.2, 0.3) > 0.7);
    }

    #[test]
    fn everything_left_behind_has_its_model() {
        let stages: Vec<_> = (1..=Castle::DONE).map(|k| format!("castle{k}")).collect();
        let names: Vec<_> = models().names().collect();
        for n in ["hole", "chestBase", "chestLid", "worm", "button", "sunglasses"].into_iter().chain(stages.iter().map(String::as_str)) {
            assert!(names.contains(&n), "{n}");
        }
    }
}
