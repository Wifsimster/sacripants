//! La caméra, derrière l'épaule.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use crate::look::{Sun, sky};

/// Où la personne regarde : la direction de l'œil, et ce qu'il suit.
#[derive(Resource)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    pub far: f32,
    pub target: Vec3,
    /// Distance réelle, raccourcie par les murs.
    pub now: f32,
    /// Secousse, qui s'éteint seule.
    pub shake: f32,
    /// Position imposée : cérémonie, plan de présentation.
    pub fixed: Option<(Vec3, Vec3)>,
}

impl Default for Eye {
    fn default() -> Self {
        Self { yaw: std::f32::consts::PI, pitch: 0.28, far: 6.2, target: Vec3::Y * 5.0, now: 6.2, shake: 0.0, fixed: None }
    }
}

impl Eye {
    /// Vers où l'on regarde, à plat.
    pub fn ahead(&self) -> Vec2 {
        vec2(-self.yaw.sin(), -self.yaw.cos())
    }
    /// De la cible vers l'œil.
    pub fn back(&self) -> Vec3 {
        vec3(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos())
    }
}

pub struct EyePlugin;

impl Plugin for EyePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Eye>()
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .add_systems(Startup, open)
            .add_systems(PostUpdate, place.before(TransformSystems::Propagate));
    }
}

fn open(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Fxaa::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Perspective(PerspectiveProjection { fov: 52_f32.to_radians(), near: 0.12, far: 2000.0, ..default() }),
        Bloom { intensity: 0.12, ..Bloom::NATURAL },
        sky::light(0.22, false).1,
        Transform::from_xyz(0.0, 20.0, 40.0).looking_at(Vec3::Y * 4.0, Vec3::Y),
    ));
    commands.spawn((
        Sun,
        DirectionalLight { illuminance: 10_000.0, shadow_maps_enabled: true, shadow_depth_bias: 0.05, shadow_normal_bias: 1.4, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, minimum_distance: 0.1, maximum_distance: 150.0, first_cascade_far_bound: 9.0, overlap_proportion: 0.2 }.build(),
        Transform::default(),
    ));
}

fn place(time: Res<Time>, mut eye: ResMut<Eye>, mut cam: Query<&mut Transform, With<Camera3d>>) {
    let Ok(mut at) = cam.single_mut() else { return };
    eye.shake *= (-5.0 * time.delta_secs()).exp();
    if let Some((from, to)) = eye.fixed {
        *at = Transform::from_translation(from).looking_at(to, Vec3::Y);
        return;
    }
    let from = eye.target + eye.back() * eye.now;
    let t = time.elapsed_secs() * 37.0;
    let jolt = vec3(t.sin(), (t * 1.3).cos(), (t * 0.7).sin()) * eye.shake * 0.12;
    *at = Transform::from_translation(from + jolt).looking_at(eye.target + jolt * 0.4, Vec3::Y);
}
