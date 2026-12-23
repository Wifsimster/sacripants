//! La pierre noire : le silence et le chœur quand on approche, l'aube des poules, le couloir de lumières, la chambre blanche.
//! L'hôte dit à quel temps on en est (voir `game::eggs::monolith`) ; ici, chacun le met en images et en sons.

mod dawn;
mod room;
mod trip;

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use game::eggs::monolith::{BOARDING, GATE, OPEN, SHOW, TRIP};
use game::eggs::{Egg, Scene};
use game::{BodyId, Event, Fx, Stance, secret};
use world::beyond::{in_room, in_rush};
use world::island::DEEP;
use world::noise::smooth;

use super::{Hush, scene};
use crate::cast::Shown;
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints};
use crate::party::{Heard, Party, daylight};
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (aura.before(daylight), gape, vanish, bubbles, orbit));
    dawn::plug(app);
    trip::plug(app);
    room::plug(app);
}

fn tale(party: &Party) -> Option<(Scene, f32)> {
    scene(party, Egg::Monolith)
}
fn stone(land: &Land) -> Vec3 {
    land.0.spot("secret0").at
}
/// Une étiquette pour `void.wesl` : quel vide, et où il en est.
fn void(mode: u32, f: f32) -> MeshTag {
    MeshTag::new(mode << 24 | (f.clamp(0.0, 1.0) * 65535.0) as u32)
}
/// Montre ou cache, sans réveiller Bevy pour rien.
fn show(v: &mut Mut<Visibility>, on: bool) {
    v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
}

/// Ce que l'on voit à travers la pierre, quand elle s'ouvre.
#[derive(Component)]
struct Gap;
/// Le satellite de ceux qui savent.
#[derive(Component)]
struct Orbiter;

fn build(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let shape = library.get("monolith");
    // Un cheveu plus grande que la pierre : elle la recouvre.
    let at = Transform::from_translation(stone(&land)).with_rotation(Quat::from_rotation_y(PI / 2.0)).with_scale(vec3(1.003, 1.001, 1.012));
    commands.spawn((
        Gap,
        Mesh3d(shape.mesh.clone()),
        MeshMaterial3d(paints.void.clone()),
        shape.bounds,
        void(0, 0.0),
        at,
        NotShadowCaster,
        Visibility::Hidden,
    ));
    commands.spawn((Orbiter, piece(&library, &paints, "clog", WHITE, WHITE), Transform::default(), NotShadowCaster, Visibility::Hidden));
}

/// Plus on approche, plus le monde se tait. De l'autre côté, il n'y a plus de monde du tout.
fn aura((party, land, eye): (Res<Party>, Res<Land>, Res<Eye>), (mut hush, mut hour): (ResMut<Hush>, ResMut<Hour>), mut away: Local<bool>) {
    if !party.on() {
        return;
    }
    let at = eye.target;
    let was = std::mem::replace(&mut *away, in_room(at) || in_rush(at));
    if *away {
        hush.ask(1.0);
        hour.staged = Some(0.3);
        return;
    }
    if was {
        // On ressort d'un coup : pas de nuit qui tombe en deux secondes.
        hour.staged = Some(party.phase());
    }
    if at.y > DEEP {
        hush.ask(smooth(26.0, 9.0, at.distance(stone(&land))));
    }
}

/// La pierre se remplit d'étoiles à la fin de l'aube, et se referme derrière le dernier entré.
fn gape(party: Res<Party>, mut gap: Single<(&mut MeshTag, &mut Visibility), With<Gap>>) {
    let open = tale(&party).map_or(0.0, |(s, age)| match s.step {
        ..OPEN => smooth(SHOW - 2.4, SHOW - 0.2, age),
        OPEN => smooth(GATE, GATE - 2.5, age),
        TRIP => smooth(BOARDING + 2.0, BOARDING, age),
        _ => 0.0,
    });
    let (tag, seen) = &mut *gap;
    show(seen, open > 0.0);
    tag.set_if_neq(void(0, open));
}

/// Les autres voient le visiteur disparaître dans la pierre, puis revenir en haut, dans une bulle.
fn vanish(
    (land, party): (Res<Land>, Res<Party>),
    mut eye: ResMut<Eye>,
    mut heard: MessageReader<Heard>,
    mut specks: ResMut<Specks>,
    mut play: MessageWriter<Play>,
) {
    let door = stone(&land) + vec3(0.5, 1.3, 0.0);
    for Heard(e) in heard.read() {
        let Event::Teleport { player, at, .. } = e else { continue };
        let at = Vec3::from(*at);
        if *player == party.me && (in_rush(at) || in_room(at)) {
            // Droit devant : le bout du couloir, ou celui qui garde la porte.
            eye.pitch = if in_room(at) { -0.03 } else { 0.08 };
        }
        // Rattrapé après être tombé de la dalle : rien à voir de dehors.
        // Le voyage a pu commencer sans que l'on en sache encore rien : la pierre a l'air seulement ouverte.
        let boards = in_rush(at) && tale(&party).is_some_and(|(s, age)| s.step == OPEN || age < BOARDING + 1.0);
        if boards {
            specks.sparks(door, 34, 3.2, 0xbfd8ff);
            specks.stars(door, 9, 0xffe9a0);
            for k in 0..3 {
                let mut s = Speck::new(Sort::Halo, door, 0.8 + k as f32 * 0.5, 0.9, 0x8fa8ff);
                (s.grow, s.alpha) = (2.6, 0.5);
                specks.add(s);
            }
            play.write(if *player == party.me { Play::new(Noise::Swallow) } else { Play::at(Noise::Swallow, door) });
        } else if at.y > DEEP && at.distance(stone(&land)) < 9.0 {
            specks.stars(at + Vec3::Y * 0.7, 16, 0xffd23a);
        }
    }
}

/// Qui a des étoiles dans les yeux ne pèse plus rien : la moindre descente se fait en bulle.
fn bubbles(
    time: Res<Time>,
    (party, land, hero, shown): (Res<Party>, Res<Land>, Res<Hero>, Res<Shown>),
    mut specks: ResMut<Specks>,
    mut play: MessageWriter<Play>,
    mut were: Local<[f32; game::MAX_PLAYERS]>,
) {
    let Some(state) = party.state.as_ref() else { return };
    let t = time.elapsed_secs();
    for p in state.players.iter().filter(|p| p.online) {
        let id = BodyId::from(p.id);
        let Some(at) = shown.0.get(&id).copied() else { continue };
        let up = if p.id == party.me {
            !hero.walker.grounded && hero.walker.air > 0.12
        } else {
            party.at(id).is_some_and(|b| matches!(b.stance, Stance::Air | Stance::Fall))
        };
        let near = at.y - land.0.ground(at.x, at.z) < 0.25;
        let round = &mut were[usize::from(p.id) % game::MAX_PLAYERS];
        let mid = at + Vec3::Y * 0.72;
        if p.fx == Some(Fx::Starry) && up && at.y > DEEP && !near {
            *round = (*round + time.delta_secs() * 3.0).min(1.0);
            let wobble = 1.0 + 0.035 * (t * 5.0 + f32::from(p.id)).sin();
            let mut s = Speck::new(Sort::Bubble, mid, 1.32 * smooth(0.0, 1.0, *round) * wobble, 1.0, 0xdff0ff);
            s.angle = 0.12 * (t * 1.3).sin();
            specks.hold(s, 0.21 * f32::from(p.id));
        } else if std::mem::take(round) > 0.6 {
            // Elle éclate en touchant le sol.
            specks.sparks(mid, 16, 2.4, 0xdff0ff);
            play.write(Play::at(Noise::Pop, mid));
        }
    }
}

/// Une fois la pierre trouvée, quelque chose passe dans le ciel du soir, de temps en temps. En forme de sabot.
fn orbit(
    (party, hour): (Res<Party>, Res<Hour>),
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut clog: Single<(&mut Transform, &mut Visibility), With<Orbiter>>,
    mut specks: ResMut<Specks>,
) {
    const ROUND: f64 = 75.0;
    let u = (party.clock().rem_euclid(ROUND) / 26.0) as f32;
    let knows = party.me().is_some_and(|m| m.secrets & (1 << secret::MONOLITH) != 0);
    let busy = tale(&party).is_some_and(|(s, _)| s.step < OPEN);
    let (at, seen) = &mut *clog;
    let on = knows && !busy && u < 1.0 && hour.phase > 0.62;
    show(seen, on);
    let Some(eye) = camera.iter().next().filter(|e| on && e.translation().y > DEEP) else { return };
    // D'un bout à l'autre du ciel, en passant au-dessus de la mer.
    let a = -1.35 + 2.7 * u;
    let way = vec3(a.sin(), 0.24 + 0.34 * (u * PI).sin(), a.cos()).normalize();
    let spin = Quat::from_rotation_y(a + PI / 2.0) * Quat::from_rotation_x(u * TAU * 1.5) * Quat::from_rotation_z(0.4);
    **at = Transform::from_translation(eye.translation() + way * 120.0).with_rotation(spin).with_scale(Vec3::splat(3.4));
    // Là-haut, le soleil l'éclaire encore. Sans cette lueur derrière lui, personne ne verrait un sabot dans la nuit.
    let ends = smooth(0.0, 0.06, u) * smooth(1.0, 0.94, u);
    let mut glow = Speck::new(Sort::Halo, eye.translation() + way * 122.0, 9.0, 1.0, 0xbfd4ff);
    glow.alpha = 0.5 * ends;
    specks.hold(glow, 0.0);
    let blink = (party.clock() * 2.4).sin().max(0.0) as f32;
    let mut lamp = Speck::new(Sort::Halo, eye.translation() + way * 117.5, 2.6, 1.0, 0xff8a5c);
    lamp.alpha = blink * blink * ends;
    specks.hold(lamp, 0.0);
}
