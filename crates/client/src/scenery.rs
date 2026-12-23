//! Ce qui bouge tout seul sur l'île : ailes du moulin, cloche, feux, fumées, bouées, mouettes.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use world::Spot;
use world::island::facing;
use world::noise::{hash, smooth};

use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints, sky};

/// Ce qui se voit au loin : modèle, position, échelle.
const HORIZON: [(&str, [f32; 3], f32); 5] = [
    ("skullIsle", [-270.0, -3.0, 500.0], 1.05),
    ("volcano", [420.0, -4.0, 640.0], 1.4),
    ("archIsle", [760.0, -3.0, -120.0], 1.3),
    ("archIsle", [-240.0, -3.0, -780.0], 1.1),
    ("skyIsle", [-590.0, 88.0, 215.0], 1.15),
];

/// L'état du décor que la partie peut changer.
#[derive(Resource)]
pub struct Fixtures {
    /// Élan de la cloche, qui s'éteint seul.
    pub bell: f32,
    /// Portail de l'enclos : 0 fermé, 1 grand ouvert.
    pub gate: f32,
    pub gate_goal: f32,
    /// Paupières du géant : 1 fermées.
    pub lids: f32,
    pub lids_goal: f32,
    pub fire: bool,
    pub moustache: bool,
    /// Où pointe le canon : lacet et hauteur.
    pub cannon: (f32, f32),
}

impl Default for Fixtures {
    fn default() -> Self {
        Self { bell: 0.0, gate: 0.0, gate_goal: 0.0, lids: 1.0, lids_goal: 1.0, fire: true, moustache: false, cannon: (0.0, 0.75) }
    }
}

/// Une mouette : les chats la suivent des yeux.
#[derive(Component)]
pub struct Gull;

#[derive(Component)]
enum Moving {
    Sails(Quat),
    Bell(Quat),
    Rope(Quat),
    Gate(f32),
    Lids,
    Buoy(Vec3),
    Gull {
        center: Vec2,
        radius: f32,
        height: f32,
        rate: f32,
        seed: f32,
    },
    /// Un voilier qui fait le tour de l'île, au large.
    Yacht {
        radius: f32,
        rate: f32,
        seed: f32,
    },
    Wing(f32),
    Tube,
    Moustache,
}

/// De la fumée ou des flammes, à un endroit fixe.
struct Vent {
    at: Vec3,
    fire: bool,
    seed: f32,
}

#[derive(Resource)]
struct Vents(Vec<Vent>);

pub struct SceneryPlugin;

impl Plugin for SceneryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fixtures>().add_systems(Startup, build).add_systems(Update, (sway, breathe));
    }
}

fn build(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let island = &land.0;
    let spot = |n: &str| island.spot(n);
    let yaw = |s: &Spot| Quat::from_rotation_y(s.yaw);
    let far = |d: f32| VisibilityRange::abrupt(0.0, d);
    let mut put = |model: &str, at: Transform, more: Moving, see: f32| {
        commands.spawn((piece(&library, &paints, model, WHITE, WHITE), at, more, far(see))).id()
    };

    let mill = spot("moulin");
    let turn = yaw(&mill);
    put("sails", Transform::from_translation(mill.at + turn * vec3(0.0, 0.0, 3.25)).with_rotation(turn), Moving::Sails(turn), 420.0);
    let bell = spot("cloche");
    let turn = yaw(&bell);
    put("bell", Transform::from_translation(bell.at + Vec3::Y * 0.6).with_rotation(turn), Moving::Bell(turn), 200.0);
    put("rope", Transform::from_translation(bell.at + turn * vec3(0.0, -0.4, 0.0)).with_rotation(turn), Moving::Rope(turn), 120.0);
    let gate = spot("portail");
    put(
        "penGate",
        Transform::from_translation(gate.at).with_rotation(Quat::from_rotation_y(-PI / 2.0)).with_scale(vec3(1.12, 1.0, 1.0)),
        Moving::Gate(-PI / 2.0),
        160.0,
    );
    let giant = spot("geant");
    put("giantLids", Transform::from_translation(giant.at).with_rotation(yaw(&giant)).with_scale(Vec3::splat(1.25)), Moving::Lids, 300.0);
    let gun = spot("canon");
    put("cannonTube", Transform::from_translation(gun.at + Vec3::Y * 0.35).with_scale(Vec3::splat(1.25)), Moving::Tube, 260.0);
    let statue = spot("statue");
    let turn = yaw(&statue);
    put("moustache", Transform::from_translation(statue.at + turn * vec3(0.0, 0.0, 0.7)).with_rotation(turn), Moving::Moustache, 90.0);
    for t in island.things.iter().filter(|t| t.model == "buoy") {
        put("buoy", Transform::from_translation(t.at).with_scale(Vec3::splat(t.scale)), Moving::Buoy(t.at), 300.0);
    }

    // L'eau de la fontaine, dans ses deux bassins.
    let f = spot("fontaine").at;
    for (r, y) in [(2.3, 0.42), (1.22, 1.9)] {
        commands.spawn((
            piece(&library, &paints, "basin", 0x8fe6ec, WHITE),
            Transform::from_translation(f + Vec3::Y * y).with_scale(vec3(r, 1.0, r)),
            NotShadowCaster,
            far(140.0),
        ));
    }

    // L'horizon : des îles où l'on n'ira pas, mais auxquelles on pense. L'une d'elles a oublié de tomber.
    for (model, at, scale) in HORIZON {
        let at = Vec3::from(at);
        commands.spawn((
            piece(&library, &paints, model, WHITE, WHITE),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(facing(at.xz(), Vec2::ZERO)))
                .with_scale(Vec3::splat(scale)),
            NotShadowCaster,
        ));
    }
    for (radius, rate, seed) in [(235.0, 0.012, 0.3), (320.0, -0.008, 2.4), (270.0, 0.01, 4.1)] {
        commands.spawn((
            piece(&library, &paints, "sailboat", WHITE, WHITE),
            Transform::from_scale(Vec3::splat(1.5)),
            Moving::Yacht { radius, rate, seed },
            NotShadowCaster,
        ));
    }

    // Les mouettes tournent au-dessus du port et du phare.
    for k in 0..9 {
        let h = |s: u32| hash(k, 3, s);
        let center = if k < 5 { vec2(8.0, 96.0) } else { vec2(104.0, 86.0) };
        let gull = Moving::Gull {
            center: center + vec2(h(1) - 0.5, h(2) - 0.5) * 26.0,
            radius: 9.0 + h(3) * 14.0,
            height: 13.0 + h(4) * 12.0,
            rate: 0.28 + h(5) * 0.2,
            seed: h(6) * TAU,
        };
        commands
            .spawn((piece(&library, &paints, "gull", WHITE, WHITE), Transform::from_scale(Vec3::splat(3.4)), gull, Gull, far(260.0)))
            .with_children(|c| {
                for side in [1.0, -1.0] {
                    c.spawn((
                        piece(&library, &paints, "gullWing", WHITE, WHITE),
                        Transform::from_scale(vec3(side, 1.0, 1.0)),
                        Moving::Wing(side),
                    ));
                }
            });
    }

    let mut vents = vec![Vent { at: spot("campement").at + Vec3::Y * 0.3, fire: true, seed: 0.2 }];
    for (k, t) in island.things.iter().enumerate() {
        // Une cheminée sur deux fume.
        let top = match t.model.as_str() {
            m if m.starts_with("house1") || m.starts_with("cottage") => vec3(0.3, 1.52, 0.0),
            m if m.starts_with("house2") => vec3(0.3, 2.04, 0.0),
            "forge" => vec3(-0.38, 1.58, -0.2),
            _ => continue,
        };
        if t.model == "forge" || hash(k as i32, 1, 4) > 0.4 {
            vents.push(Vent { at: t.at + Quat::from_rotation_y(t.yaw) * top * t.scale, fire: false, seed: hash(k as i32, 2, 4) });
        }
    }
    commands.insert_resource(Vents(vents));
}

fn sway(time: Res<Time>, mut fix: ResMut<Fixtures>, mut all: Query<(&mut Transform, &Moving, &mut Visibility)>) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    fix.bell *= (-0.45 * dt).exp();
    let ease = 1.0 - (-6.0 * dt).exp();
    fix.gate += (fix.gate_goal - fix.gate) * ease;
    fix.lids += (fix.lids_goal - fix.lids) * ease;
    for (mut at, m, mut seen) in &mut all {
        match m {
            Moving::Sails(base) => at.rotation = *base * Quat::from_rotation_z(-t * 0.55),
            Moving::Bell(base) => at.rotation = *base * Quat::from_rotation_x((t * 4.4).sin() * fix.bell * 0.85),
            Moving::Rope(base) => at.rotation = *base * Quat::from_rotation_x((t * 4.4 - 0.8).sin() * fix.bell * 0.1),
            Moving::Gate(closed) => at.rotation = Quat::from_rotation_y(closed - fix.gate * 1.75),
            Moving::Lids => {
                // Les paupières glissent derrière le front quand il se réveille.
                at.scale = vec3(1.25, 1.25, 1.25 * fix.lids.max(0.02));
                seen.set_if_neq(if fix.lids > 0.1 { Visibility::Inherited } else { Visibility::Hidden });
            }
            Moving::Buoy(home) => {
                at.translation = *home + Vec3::Y * ((t * 1.1 + home.x).sin() * 0.14);
                at.rotation = Quat::from_rotation_z((t * 0.9 + home.x).sin() * 0.16) * Quat::from_rotation_x((t * 0.7).sin() * 0.12);
            }
            Moving::Gull { center, radius, height, rate, seed } => {
                let a = t * rate + seed;
                let r = radius * (1.0 + 0.25 * (a * 0.7).sin());
                at.translation = vec3(center.x + a.sin() * r, height + (a * 1.3).sin() * 2.0, center.y + a.cos() * r);
                at.rotation = Quat::from_rotation_y(a + PI / 2.0) * Quat::from_rotation_z(-0.35);
            }
            Moving::Yacht { radius, rate, seed } => {
                let a = t * rate + seed;
                at.translation = vec3(a.sin() * radius, (t * 0.9 + seed).sin() * 0.22, a.cos() * radius);
                let heel = Quat::from_rotation_z(0.1 + (t * 0.7 + seed).sin() * 0.05) * Quat::from_rotation_x((t * 0.9).sin() * 0.03);
                at.rotation = Quat::from_rotation_y(a + rate.signum() * PI / 2.0) * heel;
            }
            Moving::Wing(side) => {
                // Des battements, puis un long vol plané.
                let flap = smooth(0.2, 0.6, (t * 0.4 + at.translation.x).sin());
                at.rotation = Quat::from_rotation_z(side * (0.15 + (t * 9.0).sin() * 0.55 * flap));
            }
            Moving::Tube => at.rotation = Quat::from_rotation_y(fix.cannon.0) * Quat::from_rotation_x(-fix.cannon.1),
            Moving::Moustache => {
                seen.set_if_neq(if fix.moustache { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
    }
}

fn breathe(
    time: Res<Time>,
    hour: Res<Hour>,
    fix: Res<Fixtures>,
    land: Res<Land>,
    vents: Option<Res<Vents>>,
    specks: Option<ResMut<Specks>>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut clock: Local<f32>,
) {
    let (Some(vents), Some(mut specks), Some(eye)) = (vents, specks, eye.iter().next()) else { return };
    let eye = eye.translation();
    *clock += time.delta_secs();
    let puff = *clock > 0.42;
    let t = time.elapsed_secs();
    if puff {
        *clock = 0.0;
    }
    for v in &vents.0 {
        let near = v.at.distance(eye);
        if v.fire && fix.fire {
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0;
                let mut s = Speck::new(
                    Sort::Flame,
                    v.at + vec3(a.sin() * 0.22, 0.55 + k as f32 * 0.1, a.cos() * 0.22),
                    0.62 - k as f32 * 0.09,
                    1.0,
                    0xffffff,
                );
                s.stretch = 1.35;
                specks.hold(s, v.seed + k as f32 * 0.31);
            }
            let mut halo = Speck::new(Sort::Halo, v.at + Vec3::Y * 0.6, 2.6 + (t * 9.0).sin() * 0.1, 1.0, 0xff8a3a);
            halo.alpha = 0.16;
            specks.hold(halo, 0.0);
        }
        if puff && near < 130.0 {
            let lift = specks.dice.range(0.8, 1.2);
            let mut s = Speck::new(Sort::Smoke, v.at, 0.3, 5.0, if v.fire { 0xb8b0a8 } else { 0xf4eee6 });
            s.vel = vec3(0.35, lift, 0.2);
            s.grow = 0.28;
            s.alpha = 0.34;
            s.drag = 0.12;
            s.angle = lift * 7.0;
            s.spin = 0.2;
            specks.add(s);
        }
    }

    if puff {
        // Le volcan, au bout de la mer, fume lui aussi.
        let (_, [x, _, z], scale) = HORIZON[1];
        let mut s = Speck::new(Sort::Smoke, vec3(x, 62.0 * scale, z), 9.0, 26.0, 0xe9dfe0);
        s.vel = vec3(1.6, 3.6, 0.6);
        s.grow = 1.1;
        s.alpha = 0.2;
        s.angle = t;
        specks.add(s);
    }

    // Les filets d'eau de la fontaine.
    let f = land.0.spot("fontaine").at;
    if f.distance(eye) < 70.0 {
        for _ in 0..2 {
            let a = specks.dice.range(0.0, TAU);
            let (top, r) = if specks.dice.next() < 0.4 { (3.55, 0.0) } else { (1.98, 1.3) };
            let mut s =
                Speck::new(Sort::Flake, f + vec3(a.sin() * r, top, a.cos() * r), 0.055, if r > 0.0 { 0.55 } else { 0.62 }, 0xdaf8ff);
            s.vel = vec3(a.sin(), if r > 0.0 { 0.2 } else { 1.9 }, a.cos()) * if r > 0.0 { 0.7 } else { 1.1 };
            s.fall = 9.0;
            s.alpha = 0.85;
            specks.add(s);
        }
    }
    // Des lucioles la nuit, des graines qui volent le jour.
    let dark = sky::darkness(hour.phase);
    if puff {
        for _ in 0..3 {
            let p = eye + vec3(specks.dice.range(-16.0, 16.0), 0.0, specks.dice.range(-16.0, 16.0));
            let y = land.0.ground(p.x, p.z);
            if y < 0.6 {
                continue;
            }
            let up = specks.dice.range(0.4, 2.6);
            let mut s = if dark > 0.5 {
                Speck::new(Sort::Spark, vec3(p.x, y + up, p.z), 0.085, 4.5, 0xc8ff6a)
            } else {
                Speck::new(Sort::Flake, vec3(p.x, y + up, p.z), 0.028, 6.0, 0xffffff)
            };
            s.vel = vec3(specks.dice.range(-0.2, 0.5), specks.dice.range(-0.05, 0.2), specks.dice.range(-0.2, 0.4));
            s.alpha = 0.8;
            specks.add(s);
        }
    }
}
