//! La caméra, derrière l'épaule.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Hdr, ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::PrimaryWindow;
use world::noise::smooth;

use crate::look::grass::Lawn;
use crate::look::{Sun, sky};
use crate::settings::Settings;

/// Où la personne regarde : la direction de l'œil, et ce qu'il suit.
#[derive(Resource)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    /// De combien l'œil s'est décalé tout seul autour de nous, sans changer ce que l'on appelle « devant ».
    pub orbit: f32,
    /// Prend de la hauteur quand un mur la serre de trop près.
    pub lift: f32,
    pub far: f32,
    pub target: Vec3,
    /// Distance réelle, raccourcie par les murs.
    pub now: f32,
    /// Secondes écoulées depuis que l'on a tourné la tête : assez longtemps, et l'œil d'un cycliste se range derrière lui.
    pub still: f32,
    /// Secousse, qui s'éteint seule.
    pub shake: f32,
    /// Penche la tête, en radians : le monde tangue.
    pub roll: f32,
    /// De combien l'œil a reculé pour voir un géant : les feuillages s'effacent d'autant plus loin.
    pub wide: f32,
    /// Position imposée : cérémonie, menu, plan de présentation.
    pub fixed: Option<(Vec3, Vec3)>,
    /// Ouverture verticale, en degrés.
    pub fov: f32,
    /// Ce que la vitesse y ajoute, quand l'œil suit quelqu'un.
    pub rush: f32,
    /// Glisse vers son nouveau point de vue : secondes écoulées, durée.
    gliding: Option<(f32, f32)>,
    /// D'où elle est partie.
    left: (Transform, f32),
}

impl Default for Eye {
    fn default() -> Self {
        Self {
            yaw: std::f32::consts::PI,
            pitch: 0.28,
            orbit: 0.0,
            lift: 0.0,
            far: 6.2,
            target: Vec3::Y * 5.0,
            now: 6.2,
            still: 0.0,
            shake: 0.0,
            roll: 0.0,
            wide: 1.0,
            fixed: None,
            fov: 52.0,
            rush: 0.0,
            gliding: None,
            left: (Transform::IDENTITY, 52.0),
        }
    }
}

impl Eye {
    /// D'où l'on regarde. Pendant un plan, ce que l'œil suit d'habitude peut être à l'autre bout de l'île.
    pub fn seat(&self) -> Vec3 {
        self.fixed.map_or_else(|| self.target + self.back() * self.now, |f| f.0)
    }
    /// Vers où l'on regarde, à plat.
    pub fn ahead(&self) -> Vec2 {
        vec2(-self.yaw.sin(), -self.yaw.cos())
    }
    /// À appeler avant de changer de point de vue : l'œil s'y rend en douceur au lieu de sauter.
    pub fn glide(&mut self, seconds: f32) {
        self.gliding = Some((0.0, seconds));
    }
    /// De la cible vers l'œil.
    pub fn back(&self) -> Vec3 {
        self.tilted(self.pitch + self.lift)
    }
    /// Pareil, à une autre hauteur.
    pub fn tilted(&self, pitch: f32) -> Vec3 {
        let yaw = self.yaw + self.orbit;
        vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
    }
    /// Là où l'on vise.
    pub fn look(&self) -> Vec3 {
        let flat = self.ahead() * self.pitch.cos();
        vec3(flat.x, -self.pitch.sin(), flat.y)
    }
}

pub struct EyePlugin;

impl Plugin for EyePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Eye>()
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .add_systems(Startup, open)
            .add_systems(Update, (tune, shrink))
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
        crate::sound::ears(),
    ));
    commands.spawn((
        Sun,
        DirectionalLight {
            illuminance: 10_000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.05,
            shadow_normal_bias: 1.4,
            ..default()
        },
        cascades(4, 150.0),
        Transform::default(),
    ));
}

/// Les ombres sont découpées en tranches, de plus en plus grossières avec la distance.
fn cascades(n: usize, far: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: n,
        minimum_distance: 0.1,
        maximum_distance: far,
        first_cascade_far_bound: 9.0,
        overlap_proportion: 0.2,
    }
    .build()
}

/// La finesse des ombres et de l'herbe, choisie dans les réglages.
fn tune(
    set: Res<Settings>,
    mut lawn: ResMut<Lawn>,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut sun: Query<&mut CascadeShadowConfig, With<Sun>>,
    mut last: Local<Option<u8>>,
) {
    if *last == Some(set.image) {
        return;
    }
    let Ok(mut slices) = sun.single_mut() else { return };
    // Ce que le jeu a déjà en ouvrant.
    let opening = last.is_none() && set.image == Settings::default().image;
    *last = Some(set.image);
    if opening {
        return;
    }
    (*lawn, map.size, *slices) = match set.image {
        0 => (Lawn { reach: 40.0, dense: 8.0 }, 1024, cascades(2, 60.0)),
        1 => (Lawn::default(), 2048, cascades(4, 150.0)),
        _ => (Lawn { reach: 74.0, dense: 13.0 }, 4096, cascades(4, 190.0)),
    };
}

/// En image légère, la 3D est calculée aux deux tiers de l'écran puis agrandie : presque tout son prix tient au nombre de points.
const SMALL: f32 = 2.0 / 3.0;

/// Ce qui montre à l'écran l'image de la 3D calculée en plus petit.
#[derive(Component)]
struct Screen;

/// Les textes et les boutons restent nets : ils sont dessinés par-dessus, à la taille de l'écran.
fn shrink(
    mut commands: Commands,
    set: Res<Settings>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut eye: Query<(Entity, &mut Camera, &mut Projection), With<Camera3d>>,
    screens: Query<Entity, With<Screen>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<(UVec2, f32)>>,
) {
    let (Ok(window), Ok((eye, mut camera, mut lens))) = (window.single(), eye.single_mut()) else { return };
    let whole = window.physical_size();
    // Fenêtre réduite dans la barre : plus rien à dessiner.
    let seen = whole.min_element() > 1;
    if camera.is_active != seen {
        camera.is_active = seen;
    }
    let small = (set.image == 0).then(|| {
        let size = (whole.as_vec2() * SMALL).round().as_uvec2();
        (size, size.y as f32 / window.height())
    });
    if !seen || small == *last {
        return;
    }
    *last = small;
    for e in &screens {
        commands.entity(e).despawn();
    }
    // La caméra ne relit sa cible que si son optique a bougé.
    lens.set_changed();
    let Some((size, scale_factor)) = small else {
        commands.entity(eye).insert((RenderTarget::default(), ShadowFilteringMethod::default()));
        return;
    };
    let handle = images.add(Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None));
    commands
        .entity(eye)
        .insert((RenderTarget::Image(ImageRenderTarget { handle: handle.clone(), scale_factor }), ShadowFilteringMethod::Hardware2x2));
    // Elle ne voit rien du monde : l'interface, elle, ne connaît pas les calques.
    commands.spawn((Screen, Camera2d, Camera { order: 1, ..default() }, Msaa::Off, RenderLayers::none()));
    commands.spawn((
        Screen,
        ImageNode::new(handle),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        // Derrière tout, même les noms.
        GlobalZIndex(-2),
        Pickable::IGNORE,
    ));
}

fn place(time: Res<Time>, mut eye: ResMut<Eye>, mut cam: Query<(&mut Transform, &mut Projection), With<Camera3d>>) {
    let Ok((mut at, mut lens)) = cam.single_mut() else { return };
    let dt = time.delta_secs();
    eye.shake *= (-5.0 * dt).exp();
    let goal = if let Some((from, to)) = eye.fixed {
        Transform::from_translation(from).looking_at(to, Vec3::Y)
    } else {
        let from = eye.target + eye.back() * eye.now;
        let t = time.elapsed_secs() * 37.0;
        let jolt = vec3(t.sin(), (t * 1.3).cos(), (t * 0.7).sin()) * eye.shake * 0.12;
        let at = Transform::from_translation(from + jolt).looking_at(eye.target + jolt * 0.4, Vec3::Y);
        at.with_rotation(at.rotation * Quat::from_rotation_z(eye.roll))
    };
    let goal_fov = eye.fov + if eye.fixed.is_none() { eye.rush } else { 0.0 };
    let mut wide = goal_fov;
    if let Some((spent, whole)) = eye.gliding {
        let f = smooth(0.0, 1.0, spent / whole);
        let (from, was) = eye.left;
        *at = Transform {
            translation: from.translation.lerp(goal.translation, f),
            rotation: from.rotation.slerp(goal.rotation, f),
            scale: Vec3::ONE,
        };
        wide = was + (goal_fov - was) * f;
        eye.gliding = (spent < whole).then_some((spent + dt, whole));
    } else {
        *at = goal;
    }
    if eye.gliding.is_none() {
        eye.left = (*at, wide);
    }
    if let Projection::Perspective(p) = &mut *lens
        && (p.fov - wide.to_radians()).abs() > 1e-4
    {
        p.fov = wide.to_radians();
    }
}
