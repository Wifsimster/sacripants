//! Tout ce qui fait l'image : matières, ciel, herbe, eau.

pub mod grass;
pub mod library;
pub mod sky;
pub mod specks;
mod textures;

use bevy::asset::AssetEventSystems;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;
use world::Island;
use world::beyond::{ROOM, RUSH};
use world::island::{CASINO, CAVE, CRYSTALS, ROOM as NOWHERE};

pub use sky::Hour;

/// Le ciel du moment, tel que le lisent tous les shaders. Mêmes champs que `Sky` dans `common.wesl`.
#[derive(Clone, Copy, ShaderType, Default, Debug)]
pub struct Sky {
    pub sun: Vec4,
    pub sun_col: Vec4,
    pub top: Vec4,
    pub gnd: Vec4,
    pub haze: Vec4,
    pub zenith: Vec4,
    pub wind: Vec4,
    pub grass_a: Vec4,
    pub grass_b: Vec4,
    pub grass_c: Vec4,
    pub sand: Vec4,
    pub earth: Vec4,
    pub shallow: Vec4,
    pub deep: Vec4,
    pub moon: Vec4,
    pub ring: Vec4,
    /// Ce qui passe sous l'eau : où, vers où, et à quel point on le devine. Négatif, il monte à la verticale.
    pub beast: Vec4,
    pub gate: Vec4,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Thing,
    Ground,
    Grass,
    Water,
    Dome,
    Speck,
    /// L'intérieur de la pierre noire, et le couloir de lumières.
    Void,
}

const KINDS: [Kind; 7] = [Kind::Thing, Kind::Ground, Kind::Grass, Kind::Water, Kind::Dome, Kind::Speck, Kind::Void];

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Kind)]
pub struct Paint {
    #[uniform(0)]
    pub sky: Sky,
    #[texture(1)]
    #[sampler(2)]
    noise: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    shape: Handle<Image>,
    #[texture(5)]
    ways: Handle<Image>,
    #[texture(6)]
    glow: Handle<Image>,
    #[texture(7)]
    cobble: Handle<Image>,
    kind: Kind,
}

impl From<&Paint> for Kind {
    fn from(p: &Paint) -> Self {
        p.kind
    }
}

fn shader_of(kind: Kind) -> Handle<Shader> {
    // Un identifiant fixe par matière : `specialize` ne peut rien aller chercher ailleurs.
    let id = 0x5ac2_1fa7_0000_4000_8000_0000_0000_0000_u128 + kind as u128;
    Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(id), std::marker::PhantomData)
}

impl Material for Paint {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(shader_of(Kind::Thing))
    }
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(shader_of(Kind::Thing))
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.kind {
            Kind::Water => AlphaMode::Blend,
            Kind::Speck => AlphaMode::Premultiplied,
            _ => AlphaMode::Opaque,
        }
    }
    /// Bevy range les transparences par leur milieu. Celui de la mer est dans le dos de qui regarde le large :
    /// sans ce coup de pouce, elle se peindrait par-dessus l'écume et les lumières.
    fn depth_bias(&self) -> f32 {
        if self.kind == Kind::Speck { 10_000.0 } else { 0.0 }
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let shadow = descriptor.label.as_ref().is_some_and(|l| l.contains("prepass") || l.contains("shadow"));
        if !shadow {
            descriptor.vertex.shader = shader_of(key.bind_group_data);
            if let Some(f) = &mut descriptor.fragment {
                f.shader = shader_of(key.bind_group_data);
            }
            if key.bind_group_data != Kind::Thing && key.bind_group_data != Kind::Ground {
                descriptor.primitive.cull_mode = None;
            }
        }
        Ok(())
    }
}

/// L'étalonnage final, porté par la caméra.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Grade {
    pub tint: Vec4,
    pub warm: Vec4,
    pub lens: Vec4,
    pub trip: Vec4,
}

impl FullscreenMaterial for Grade {
    fn fragment_shader() -> ShaderRef {
        "shaders/grade.wesl".into()
    }
}

/// Une matière par sorte de chose.
#[derive(Resource)]
pub struct Paints {
    pub thing: Handle<Paint>,
    pub ground: Handle<Paint>,
    pub grass: Handle<Paint>,
    pub water: Handle<Paint>,
    pub dome: Handle<Paint>,
    pub speck: Handle<Paint>,
    pub void: Handle<Paint>,
}

impl Paints {
    fn all(&self) -> [&Handle<Paint>; 7] {
        [&self.thing, &self.ground, &self.grass, &self.water, &self.dome, &self.speck, &self.void]
    }
}

/// À quelle allure défilent les rubans du couloir (en tours de la carte de bruit par seconde, huit taches par tour), et les
/// carreaux de sa nappe (par seconde). Rien n'y bat plus de trois fois par seconde : certains yeux ne le supportent pas.
pub const RUSH_FLOW: f32 = 0.2;
pub const RUSH_BEAT: f32 = 1.7;

#[derive(Component)]
pub struct Sun;

/// L'île partagée par le dessin, la physique et la partie.
#[derive(Resource, Clone)]
pub struct Land(pub std::sync::Arc<Island>);

pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MaterialPlugin::<Paint>::default(), FullscreenMaterialPlugin::<Grade>::default()));
        // Les cristaux de la grotte éclairent : leurs places viennent de l'île elle-même.
        let list = |f: &dyn Fn(&(f32, f32, f32, u32)) -> String| CRYSTALS.iter().map(f).collect::<Vec<_>>().join(", ");
        let places = list(&|(x, z, s, _)| format!("vec4<f32>({:?}, {:?}, {:?}, {s:?})", CAVE.x + x, CAVE.y, CAVE.z + z));
        let glows = list(&|(.., color)| {
            let c = Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, *color as u8).to_linear();
            format!("vec3<f32>({:?}, {:?}, {:?})", c.red, c.green, c.blue)
        });
        let n = CRYSTALS.len();
        // De quoi savoir où l'on est de l'autre côté de la pierre noire, où elle se dresse, et où est la pièce qui n'existe pas.
        let point = |name: &str, p: Vec3| format!("const {name} = vec3<f32>({:?}, {:?}, {:?});\n", p.x, p.y, p.z);
        let stone = &world::secrets::SECRETS[game::secret::MONOLITH];
        let stone = point("STONE", vec3(stone.x, 0.0, stone.z));
        let beyond = [point("RUSH", RUSH), point("ROOM", ROOM), stone, point("NOWHERE", NOWHERE)].concat();
        let common = format!(
            "{}\nconst CRYSTALS = array<vec4<f32>, {n}>({places});\nconst CRYSTAL_GLOW = array<vec3<f32>, {n}>({glows});\nconst HALL = vec2<f32>({:?}, {:?});\n{beyond}const RUSH_FLOW = {RUSH_FLOW:?};\nconst RUSH_BEAT = {RUSH_BEAT:?};\n",
            include_str!("shaders/common.wesl"),
            CASINO.x,
            CASINO.y,
        );
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        for kind in KINDS {
            let (name, own) = match kind {
                Kind::Thing => ("thing", include_str!("shaders/thing.wesl")),
                Kind::Ground => ("ground", include_str!("shaders/ground.wesl")),
                Kind::Grass => ("grass", include_str!("shaders/grass.wesl")),
                Kind::Water => ("water", include_str!("shaders/water.wesl")),
                Kind::Dome => ("dome", include_str!("shaders/dome.wesl")),
                Kind::Speck => ("speck", include_str!("shaders/speck.wesl")),
                Kind::Void => ("void", include_str!("shaders/void.wesl")),
            };
            let shader = Shader::from_wesl(format!("{common}{own}"), format!("embedded://sacripants/{name}.wesl"));
            let _ = shaders.insert(&shader_of(kind), shader);
        }
        app.insert_resource(Hour { phase: 0.22, wink: 0.0, ring: Vec4::ZERO, gate: Vec4::ZERO, staged: None })
            .init_resource::<library::Library>()
            .init_resource::<grass::Lawn>()
            .add_systems(PreStartup, mix_paints)
            .add_systems(Startup, (library::raise_island, specks::setup))
            .add_systems(Update, (paint_sky, grass::grow))
            // Une fois tout le monde en place : sinon les flammes d'un turbo traînent une image derrière le pot.
            .add_systems(PostUpdate, specks::draw.after(crate::cast::Placed).before(AssetEventSystems));
    }
}

fn mix_paints(mut commands: Commands, land: Res<Land>, mut images: ResMut<Assets<Image>>, mut paints: ResMut<Assets<Paint>>) {
    let (noise, cobble) = (images.add(textures::noise()), images.add(textures::cobble()));
    let (shape, ways) = (images.add(textures::chart(&land.0.shape)), images.add(textures::chart(&land.0.ways)));
    let glow = images.add(textures::glow(&land.0));
    let sky = sky::light(0.22, false).0;
    let mut make = |kind| {
        paints.add(Paint {
            sky,
            noise: noise.clone(),
            shape: shape.clone(),
            ways: ways.clone(),
            glow: glow.clone(),
            cobble: cobble.clone(),
            kind,
        })
    };
    commands.insert_resource(Paints {
        thing: make(Kind::Thing),
        ground: make(Kind::Ground),
        grass: make(Kind::Grass),
        water: make(Kind::Water),
        dome: make(Kind::Dome),
        speck: make(Kind::Speck),
        void: make(Kind::Void),
    });
}

/// Le ciel change lentement : deux fois par seconde suffisent, et les matières ne sont pas refaites à chaque image.
fn paint_sky(
    time: Res<Time>,
    hour: Res<Hour>,
    eye: Res<crate::eye::Eye>,
    paints: Res<Paints>,
    mut materials: ResMut<Assets<Paint>>,
    mut sun: Query<(&mut Transform, &mut DirectionalLight), With<Sun>>,
    mut cameras: Query<&mut Grade>,
    mut last: Local<Option<(f32, f32, bool, [Vec4; 2], f32)>>,
) {
    let now = time.elapsed_secs();
    let wink = hour.wink > now;
    for mut g in &mut cameras {
        g.lens.w = now;
    }
    let due = last.is_none_or(|(t, phase, w, ring, wide)| {
        w != wink
            || ring != [hour.ring, hour.gate]
            || wide != eye.wide
            || (hour.phase - phase).abs() > 0.01
            || (now - t > 0.5 && hour.phase != phase)
    });
    if !due {
        return;
    }
    *last = Some((now, hour.phase, wink, [hour.ring, hour.gate], eye.wide));
    let (mut sky, grade) = sky::light(hour.phase, wink);
    (sky.ring, sky.gate) = (hour.ring, hour.gate);
    sky.grass_a.w = eye.wide;
    for handle in paints.all() {
        if let Some(mut m) = materials.get_mut(handle) {
            m.sky = Sky { beast: m.sky.beast, ..sky };
        }
    }
    for (mut at, mut light) in &mut sun {
        *at = Transform::default().looking_to(-sky.sun.xyz(), Vec3::Y);
        light.shadow_maps_enabled = sky.sun_col.xyz().length() > 0.05;
    }
    for mut g in &mut cameras {
        g.tint = grade.tint;
        g.warm = grade.warm;
        g.lens.x = grade.lens.x;
    }
}
