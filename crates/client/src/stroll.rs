//! Se promener : le clavier et la souris mènent l'enfant, la caméra le suit.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use world::rapier::prelude::QueryFilter;
use world::{Did, Intent, Scene, Walker};

use crate::eye::Eye;
use crate::look::Land;
use crate::look::specks::Specks;
use crate::rig::{Figure, Looks, Stance};

/// Le monde solide.
#[derive(Resource)]
pub struct Solid(pub Scene);

/// Celui ou celle qu'on dirige.
#[derive(Resource)]
pub struct Hero {
    pub walker: Walker,
    pub body: Entity,
}

pub struct StrollPlugin;

impl Plugin for StrollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, arrive).add_systems(Update, (grab_mouse, steer).chain());
    }
}

fn arrive(mut commands: Commands, land: Res<Land>) {
    let island = &land.0;
    let at = vec3(3.0, island.ground(3.0, 9.0), 9.0);
    let body = commands.spawn((Looks::default(), Figure::new(true, 0.3), Transform::from_translation(at), Visibility::default())).id();
    commands.insert_resource(Solid(Scene::new(island)));
    commands.insert_resource(Hero { walker: Walker::new(at, 0.0), body });
}

fn grab_mouse(mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    let Ok(mut c) = cursor.single_mut() else { return };
    if mouse.just_pressed(MouseButton::Left) && c.visible {
        c.visible = false;
        c.grab_mode = CursorGrabMode::Locked;
    }
    if keys.just_pressed(KeyCode::Escape) {
        c.visible = true;
        c.grab_mode = CursorGrabMode::None;
    }
}

fn steer(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    land: Res<Land>,
    solid: Res<Solid>,
    mut hero: ResMut<Hero>,
    mut eye: ResMut<Eye>,
    mut specks: ResMut<Specks>,
    mut bodies: Query<(&mut Transform, &mut Figure)>,
) {
    let dt = time.delta_secs().min(0.1);
    if cursor.single().is_ok_and(|c| !c.visible) {
        eye.yaw -= motion.delta.x * 0.0032;
        eye.pitch = (eye.pitch + motion.delta.y * 0.0028).clamp(-0.5, 1.35);
        eye.far = (eye.far - scroll.delta.y * 0.6).clamp(2.6, 12.0);
    }
    // Les touches par leur place : ZQSD sur un clavier français, WASD ailleurs.
    let axis = |a: [KeyCode; 2], b: [KeyCode; 2]| keys.any_pressed(a) as i32 as f32 - keys.any_pressed(b) as i32 as f32;
    let go = axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]);
    let side = axis([KeyCode::KeyD, KeyCode::ArrowRight], [KeyCode::KeyA, KeyCode::ArrowLeft]);
    let ahead = eye.ahead();
    let dir = (ahead * go + vec2(-ahead.y, ahead.x) * side).normalize_or_zero();
    let intent = Intent { dir, run: !keys.pressed(KeyCode::ShiftLeft), jump: keys.just_pressed(KeyCode::Space), held: keys.pressed(KeyCode::Space), glide: false, speed: 1.0 };
    let mut did = vec![];
    hero.walker.step(&solid.0, &land.0, intent, QueryFilter::default(), dt, &mut did);
    let w = &hero.walker;

    let Ok((mut at, mut f)) = bodies.get_mut(hero.body) else { return };
    at.translation = w.at;
    at.rotation = Quat::from_rotation_y(w.yaw);
    let speed = vec2(w.vel.x, w.vel.z).length();
    f.walk(if w.grounded || w.swimming { speed } else { 0.0 }, dt);
    f.stance = match () {
        _ if w.climbing() => Stance::Climb,
        _ if w.swimming => Stance::Swim,
        _ if !w.grounded && w.air > 0.08 && w.vel.y < -9.0 => Stance::Fall,
        _ if !w.grounded && w.air > 0.08 => Stance::Air,
        _ => Stance::Walk,
    };
    for d in did {
        match d {
            Did::Jump => {
                f.squash = -0.45;
                specks.dust(w.at, 4, 1.0);
            }
            Did::Bounce => {
                f.squash = -0.8;
                specks.stars(w.at, 6, 0xffd84a);
            }
            Did::Land(v) => {
                f.squash = (v / 16.0).min(0.9);
                specks.dust(w.at, (v * 0.8) as usize, 1.6);
                if v > 14.0 {
                    eye.shake = 1.0;
                }
            }
            Did::Splash(v) => specks.splash(vec3(w.at.x, land.0.water(w.at.x, w.at.z).unwrap_or(0.0), w.at.z), (v / 14.0).min(1.4)),
            Did::Climb => f.squash = -0.2,
        }
    }

    // L'œil suit avec souplesse, sans jamais passer à travers un mur.
    let goal = w.at + Vec3::Y * 1.35;
    if eye.target.distance(goal) > 8.0 {
        eye.target = goal;
    }
    let (f, fy) = (1.0 - (-18.0 * dt).exp(), 1.0 - (-9.0 * dt).exp());
    let gap = goal - eye.target;
    eye.target += gap * vec3(f, fy, f);
    let from = eye.target + eye.back() * eye.far;
    let low = land.0.ground(from.x, from.z).max(land.0.water(from.x, from.z).unwrap_or(-99.0)) + 0.25;
    if from.y < low {
        eye.pitch = ((low - eye.target.y) / eye.far).clamp(-0.9, 0.95).asin().max(eye.pitch);
    }
    let room = solid.0.sweep(eye.target, eye.back(), 0.22, eye.far).max(0.6);
    // Se rapproche d'un coup, s'éloigne doucement.
    let k = if room < eye.now { 1.0 } else { 1.0 - (-4.0 * dt).exp() };
    eye.now += (room - eye.now) * k;
}
