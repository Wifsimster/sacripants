//! Les modèles prêts à dessiner, et l'île posée dans la scène.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use world::island::{CELLS, HALF, LAKE, LAKE_EDGE, LAKE_Y};
use world::models::{Model, models};

use super::{Land, Paints};

/// Un maillage et sa boîte.
#[derive(Clone)]
pub struct Shape {
    pub mesh: Handle<Mesh>,
    pub bounds: Aabb,
}

#[derive(Resource)]
pub struct Library(HashMap<String, Shape>);

/// `snow` : la neige tient dessus. Seulement sur le décor, pas sur ceux qui passent.
fn mesh_of(m: &Model, snow: f32) -> Mesh {
    let byte = |b: u8| b as f32 / 255.0;
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.pos.clone())
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            m.nrm.iter().map(|n| [n[0] as f32 / 127.0, n[1] as f32 / 127.0, n[2] as f32 / 127.0]).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, m.mat.iter().map(|v| [byte(v[0]), byte(v[2])]).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, m.mat.iter().map(|v| [byte(v[3]), byte(v[1]) * snow]).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, m.col.iter().map(|c| c.map(byte)).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(m.idx.clone()))
}

impl FromWorld for Library {
    fn from_world(world: &mut World) -> Self {
        let decor: std::collections::HashSet<String> = world.resource::<Land>().0.things.iter().map(|t| t.model.clone()).collect();
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let all = models();
        let shape = |n: &str| {
            let snow = decor.contains(n.trim_end_matches('~')) as u8 as f32;
            Shape { mesh: meshes.add(mesh_of(all.get(n), snow)), bounds: Aabb::from_min_max(all.get(n).lo, all.get(n).hi) }
        };
        let mut shape = shape;
        // Les corps ne se voient pas : ils servent à se cogner.
        Self(all.names().filter(|n| !n.ends_with('^')).map(|n| (n.to_string(), shape(n))).collect())
    }
}

impl Library {
    pub fn get(&self, name: &str) -> &Shape {
        self.0.get(name).unwrap_or_else(|| panic!("modèle inconnu : {name}"))
    }
    pub fn far(&self, name: &str) -> Option<&Shape> {
        self.0.get(&format!("{name}~"))
    }
}

/// Deux teintes serrées dans une étiquette : le shader les déplie.
pub fn tag(a: u32, b: u32) -> MeshTag {
    let short = |c: u32| {
        let [_, r, g, b] = c.to_be_bytes().map(|v| v as f32 / 255.0);
        ((r * 31.0).round() as u32) << 11 | ((g * 63.0).round() as u32) << 5 | (b * 31.0).round() as u32
    };
    MeshTag::new(short(a) | short(b) << 16)
}

/// Change la seconde teinte sans toucher à la première.
pub fn repaint(what: &mut MeshTag, b: u32) {
    what.value = what.value & 0xffff | tag(0, b).value;
}

pub const WHITE: u32 = 0xffffff;

/// Tout ce qu'il faut pour dessiner un modèle.
pub fn piece(library: &Library, paints: &Paints, name: &str, a: u32, b: u32) -> impl Bundle + use<> {
    let shape = library.get(name);
    (Mesh3d(shape.mesh.clone()), MeshMaterial3d(paints.thing.clone()), shape.bounds, tag(a, b))
}

/// Une baie ou un champignon, par son numéro dans `Island::wild` : une fois mangé, il disparaît le temps de repousser.
#[derive(Component)]
pub struct Growing(pub u16);

/// Ce que la partie anime elle-même : inutile de le figer dans le décor.
fn animated(model: &str) -> bool {
    matches!(model, "buoy" | "questionBlock")
}

/// Pose le sol, la mer, le ciel et tout le décor.
pub fn raise_island(mut commands: Commands, land: Res<Land>, paints: Res<Paints>, library: Res<Library>, mut meshes: ResMut<Assets<Mesh>>) {
    let island = &land.0;

    // Le relief, par carrés de cinquante mètres.
    const SIDE: usize = 50;
    let n = CELLS + 1;
    for cz in 0..CELLS / SIDE {
        for cx in 0..CELLS / SIDE {
            let (mut pos, mut nrm, mut idx) = (vec![], vec![], vec![]);
            let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for j in 0..=SIDE {
                for i in 0..=SIDE {
                    let (gi, gj) = (cx * SIDE + i, cz * SIDE + j);
                    let p = vec3(gi as f32 - HALF, island.heights()[gj * n + gi], gj as f32 - HALF);
                    lo = lo.min(p);
                    hi = hi.max(p);
                    pos.push(p.to_array());
                    nrm.push(island.normal(p.x, p.z).to_array());
                    if i < SIDE && j < SIDE {
                        let k = (j * (SIDE + 1) + i) as u32;
                        let row = SIDE as u32 + 1;
                        // La même diagonale que la physique.
                        idx.extend([k, k + row, k + 1, k + 1, k + row, k + row + 1]);
                    }
                }
            }
            if hi.y < -6.8 {
                continue;
            }
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
                .with_inserted_indices(Indices::U32(idx));
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(paints.ground.clone()), Aabb::from_min_max(lo, hi)));
        }
    }

    // La mer, jusqu'à l'horizon, et le lac.
    let mut sheet = |at: Vec2, half: f32, y: f32, lake: f32| {
        let corner = |x: f32, z: f32| [at.x + x * half, y, at.y + z * half];
        Mesh3d(
            meshes.add(
                Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                    .with_inserted_attribute(
                        Mesh::ATTRIBUTE_POSITION,
                        vec![corner(-1.0, -1.0), corner(1.0, -1.0), corner(-1.0, 1.0), corner(1.0, 1.0)],
                    )
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[lake, 0.0]; 4])
                    .with_inserted_indices(Indices::U32(vec![0, 2, 1, 1, 2, 3])),
            ),
        )
    };
    let (sea, lake) = (sheet(Vec2::ZERO, 1400.0, 0.0, 0.0), sheet(LAKE, LAKE_EDGE, LAKE_Y, 1.0));
    for m in [sea, lake] {
        commands.spawn((m, MeshMaterial3d(paints.water.clone()), NoFrustumCulling, NotShadowCaster));
    }

    // La voûte du ciel, toujours autour de l'œil.
    commands.spawn((Mesh3d(meshes.add(dome())), MeshMaterial3d(paints.dome.clone()), NoFrustumCulling, NotShadowCaster));

    let grows: HashMap<usize, u16> = island.wild.iter().enumerate().map(|(k, w)| (w.thing, k as u16)).collect();
    for (n, t) in island.things.iter().enumerate() {
        if animated(&t.model) {
            continue;
        }
        let at = Transform::from_translation(t.at).with_rotation(Quat::from_rotation_y(t.yaw)).with_scale(Vec3::splat(t.scale));
        let near = if t.far < 120.0 { 26.0 } else { 46.0 };
        let small = t.far < 75.0;
        let mut put = |shape: &Shape, from: f32, to: f32| {
            let mut e = commands.spawn((
                Mesh3d(shape.mesh.clone()),
                MeshMaterial3d(paints.thing.clone()),
                shape.bounds,
                at,
                tag(t.a, t.b),
                VisibilityRange::abrupt(from, to),
            ));
            if small {
                e.insert(NotShadowCaster);
            }
            if let Some(k) = grows.get(&n) {
                e.insert(Growing(*k));
            }
        };
        match library.far(&t.model) {
            Some(far) => {
                put(library.get(&t.model), 0.0, near);
                put(far, near, t.far);
            }
            None => put(library.get(&t.model), 0.0, t.far),
        }
    }
}

fn dome() -> Mesh {
    let (rows, cols) = (24, 48);
    let (mut pos, mut idx) = (vec![], vec![]);
    for j in 0..=rows {
        let up = (j as f32 / rows as f32 - 0.25).max(-0.25) * std::f32::consts::FRAC_PI_2 / 0.75;
        for i in 0..=cols {
            let a = i as f32 / cols as f32 * std::f32::consts::TAU;
            pos.push([a.sin() * up.cos(), up.sin(), a.cos() * up.cos()]);
            if j < rows && i < cols {
                let k = (j * (cols + 1) + i) as u32;
                let r = cols as u32 + 1;
                idx.extend([k, k + 1, k + r, k + 1, k + r + 1, k + r]);
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_indices(Indices::U32(idx))
}
