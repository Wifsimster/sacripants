//! Le téléphérique à l'écran : le câble, les grandes roues, et les cabines qui se balancent un peu.

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{Emote, Event, PlayerId, Seat};
use world::lift::{CABINS, Cabin, DECK, DROP, LANE, Lift, STATIONS, WHEEL};

use crate::cast::Body;
use crate::look::library::{Library, WHITE, piece};
use crate::look::{Land, Paints};
use crate::party::{Heard, Party};
use crate::rig::Figure;
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

/// Une couleur par cabine.
const COATS: [u32; CABINS as usize] = [0xd8432e, 0xf0b13a, 0x3f8fd0, 0x57a645, 0xe77fa1, 0x2fa39a, 0xf08a2c, 0x8a5fc0];
/// On voit passer les cabines depuis l'autre bout de l'île.
const FAR: f32 = 420.0;

#[derive(Component)]
pub enum Part {
    Cabin(u8),
    Wheel,
}

/// De combien chaque cabine se balance d'avant en arrière, et à quelle vitesse.
#[derive(Default)]
pub struct Sway([(f32, f32); CABINS as usize]);

impl Sway {
    /// Un pendule : elle penche en arrière quand elle accélère, puis revient en deux ou trois balancements.
    fn step(&mut self, k: u8, push: f32, dt: f32) -> f32 {
        let (lean, speed) = &mut self.0[k as usize];
        *speed += ((push * 0.045 - *lean) * 5.8 - *speed * 1.5) * dt;
        *lean = (*lean + *speed * dt).clamp(-0.3, 0.3);
        *lean
    }
}

pub struct LiftPlugin;

impl Plugin for LiftPlugin {
    fn build(&self, app: &mut App) {
        // `glide` a sa place parmi ce qui pose les corps : voir `cast`.
        app.add_systems(Startup, string);
    }
}

/// Tend le câble et accroche les cabines.
fn string(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let lift = &land.0.lift;
    let far = || VisibilityRange::abrupt(0.0, FAR);
    for (k, coat) in COATS.into_iter().enumerate() {
        commands.spawn((piece(&library, &paints, "liftCabin", coat, WHITE), Transform::default(), Part::Cabin(k as u8), far()));
    }
    for k in [0, 2] {
        let (s, yaw) = (STATIONS[k], Lift::heading(k));
        let turn = Quat::from_rotation_y(yaw);
        let at = vec3(s.x, land.0.ground(s.x, s.y) + DECK + DROP, s.y) - turn * Vec3::Z * WHEEL;
        commands.spawn((
            piece(&library, &paints, "liftWheel", WHITE, WHITE),
            Transform::from_translation(at).with_rotation(turn),
            Part::Wheel,
            far(),
        ));
    }
    // Un seul brin droit tant que le câble ne tourne pas.
    let n = lift.rope.len();
    let knot = |k: usize| lift.rope[k % n];
    let mut from = 0;
    for k in 2..=n {
        let (a, b, c) = (knot(from), knot(k - 1), knot(k));
        if k < n && (b - a).normalize_or_zero().dot((c - b).normalize_or_zero()) > 0.99995 && k - from < 160 {
            continue;
        }
        let end = if k == n { c } else { b };
        let at = Transform::from_translation((a + end) / 2.0).looking_at(end, Vec3::Y).with_scale(vec3(1.0, 1.0, a.distance(end) + 0.02));
        commands.spawn((piece(&library, &paints, "liftRope", WHITE, WHITE), at, NotShadowCaster, far()));
        from = if k == n { n } else { k - 1 };
    }
}

pub fn glide(
    time: Res<Time>,
    (land, party, hero): (Res<Land>, Res<Party>, Res<Hero>),
    (mut play, mut heard): (MessageWriter<Play>, MessageReader<Heard>),
    mut parts: Query<(&Part, &mut Transform)>,
    mut riders: Query<(Entity, Option<&Body>, &mut Transform), (With<Figure>, Without<Part>)>,
    (mut sway, mut last, mut clack): (Local<Sway>, Local<Option<Cabin>>, Local<f32>),
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.05));
    let now = if party.on() { party.clock() } else { time.elapsed_secs_f64() };
    let lift = &land.0.lift;
    let seat = |id: PlayerId| party.state.as_ref().and_then(|s| s.player(id)?.seat);
    // Qui fait le fou là-haut fait balancer tout le monde.
    for Heard(e) in heard.read() {
        if let Event::Emote { player, emote: Emote::Dance | Emote::Cheer } = e
            && let Some(Seat::Cabin(k, _)) = seat(*player)
        {
            sway.0[k as usize].1 += 0.5;
        }
    }
    let mut hung = [Transform::IDENTITY; CABINS as usize];
    for (part, mut at) in &mut parts {
        match part {
            Part::Cabin(k) => {
                let (cabin, ahead) = (lift.cabin(*k, now), lift.cabin(*k, now + 0.4));
                let push = (vec2(ahead.vel.x, ahead.vel.z).length() - vec2(cabin.vel.x, cabin.vel.z).length()) / 0.4;
                let lean = sway.step(*k, push, dt);
                let idle = ((t * 1.1 + *k as f32 * 2.1).sin() * 0.012, (t * 0.9 + *k as f32 * 1.3).sin() * 0.016);
                let turn = Quat::from_rotation_y(cabin.yaw) * Quat::from_rotation_x(lean + idle.0) * Quat::from_rotation_z(idle.1);
                // Elle pend du câble : c'est autour de lui que tout bouge.
                at.translation = cabin.at + Vec3::Y * DROP - turn * Vec3::Y * DROP;
                at.rotation = turn;
                hung[*k as usize] = *at;
            }
            Part::Wheel => at.rotate_y(-lift.cabin(0, now).vel.length().min(1.1) / LANE * dt),
        }
    }
    // Les passagers se balancent avec leur banquette.
    for (e, body, mut at) in &mut riders {
        let seat = if e == hero.body { hero.seat } else { body.and_then(|b| seat(PlayerId::try_from(b.id).ok()?)) };
        if let Some(Seat::Cabin(k, place)) = seat {
            let cabin = &hung[k as usize % hung.len()];
            let (seat, yaw) = Cabin { at: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO }.place(place);
            (at.translation, at.rotation) = (cabin.transform_point(seat), cabin.rotation * Quat::from_rotation_y(yaw));
        }
    }
    // Sous chaque pylône, les galets claquent.
    let mine = match hero.seat {
        Some(Seat::Cabin(k, _)) => Some(lift.cabin(k, now)),
        _ => None,
    };
    if let (Some(a), Some(b)) = (*last, mine) {
        let flat = |v: Vec3| vec2(v.x, v.z);
        let passes = lift.pylons.iter().any(|p| {
            let way = flat(b.vel).normalize_or_zero();
            let (was, is) = ((flat(a.at) - flat(p.at)).dot(way), (flat(b.at) - flat(p.at)).dot(way));
            flat(b.at).distance(flat(p.at)) < 4.0 && was < 0.0 && is >= 0.0
        });
        if passes {
            *clack = 0.42;
        }
    }
    *last = mine;
    if *clack > 0.0 {
        let beat = |c: f32| (c / 0.105).ceil();
        let was = beat(*clack);
        *clack -= dt;
        if beat(*clack) < was {
            play.write(Play::at(Noise::Ratchet, hero.walker.at + Vec3::Y * 2.4).loud(0.5).speed(0.62));
        }
    }
}
