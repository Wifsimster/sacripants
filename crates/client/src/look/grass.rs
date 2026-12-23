//! L'herbe, qui pousse autour de la caméra et disparaît derrière elle.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use world::Island;
use world::island::{HALF, MAP};
use world::noise::{Dice, smooth, value};

use super::{Land, Paints};

const SIDE: f32 = 10.0;

/// Jusqu'où l'herbe se voit ; réglable selon la machine.
#[derive(Resource, Clone, Copy)]
pub struct Lawn {
    pub reach: f32,
    /// Touffes par mètre carré, tout près.
    pub dense: f32,
}
impl Default for Lawn {
    fn default() -> Self {
        Self { reach: 52.0, dense: 11.0 }
    }
}

pub enum Patch {
    Growing(Task<Option<(Mesh, Aabb)>>),
    There(Option<Entity>),
}

/// Fait pousser les carrés proches, au plus deux par image.
pub fn grow(
    mut commands: Commands,
    land: Res<Land>,
    paints: Res<Paints>,
    lawn: Res<Lawn>,
    mut meshes: ResMut<Assets<Mesh>>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut patches: Local<HashMap<IVec2, Patch>>,
) {
    let Some(eye) = eye.iter().next() else { return };
    if lawn.is_changed() {
        for p in patches.drain().map(|(_, p)| p) {
            if let Patch::There(Some(e)) = p {
                commands.entity(e).despawn();
            }
        }
    }
    let reach = lawn.reach;
    let at = eye.translation().xz();
    let near = |c: IVec2| {
        let lo = c.as_vec2() * SIDE;
        at.distance(at.clamp(lo, lo + SIDE))
    };
    patches.retain(|c, p| {
        let keep = near(*c) < reach + SIDE;
        if !keep && let Patch::There(Some(e)) = p {
            commands.entity(*e).despawn();
        }
        keep
    });
    let pool = AsyncComputeTaskPool::get();
    let (lo, hi) = (((at - reach) / SIDE).floor().as_ivec2(), ((at + reach) / SIDE).floor().as_ivec2());
    for j in lo.y..=hi.y {
        for i in lo.x..=hi.x {
            let c = IVec2::new(i, j);
            if near(c) < reach && !patches.contains_key(&c) {
                let island = land.0.clone();
                let lawn = *lawn;
                patches.insert(c, Patch::Growing(pool.spawn(async move { sow(&island, c, lawn) })));
            }
        }
    }
    let mut budget = 6;
    for p in patches.values_mut() {
        if let Patch::Growing(task) = p
            && budget > 0
            && let Some(done) = block_on(poll_once(task))
        {
            budget -= 1;
            *p = Patch::There(done.map(|(mesh, bounds)| {
                commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(paints.grass.clone()), bounds, NotShadowCaster)).id()
            }));
        }
    }
}

fn map_index(x: f32, z: f32) -> usize {
    let s = MAP as f32 / (2.0 * HALF);
    let k = |v: f32| (((v + HALF) * s) as usize).min(MAP - 1);
    k(z) * MAP + k(x)
}

fn sow(island: &Island, c: IVec2, Lawn { reach, dense }: Lawn) -> Option<(Mesh, Aabb)> {
    let mut dice = Dice::new((c.x as u32).wrapping_mul(7919) ^ (c.y as u32).wrapping_mul(104_729));
    let (mut pos, mut nrm, mut uv, mut idx) = (vec![], vec![], vec![], vec![]);
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let corner = c.as_vec2() * SIDE;
    for _ in 0..(SIDE * SIDE * dense) as usize {
        let p = corner + vec2(dice.next(), dice.next()) * SIDE;
        let (roll, seed) = (dice.next(), dice.next());
        if p.abs().max_element() > HALF - 2.0 {
            continue;
        }
        let k = map_index(p.x, p.y);
        let (shape, ways) = (island.shape[k], island.ways[k]);
        let patchy = value(p.x / 3.1, p.y / 3.1, 91);
        let mut thick = 1.0 - smooth(0.25, 0.5, shape[1]);
        thick *= 1.0 - smooth(0.12, 0.42, ways[0]);
        thick *= 1.0 - smooth(0.2, 0.7, ways[1]);
        thick *= 1.0 - smooth(0.2, 0.5, ways[2]);
        thick *= 1.0 - smooth(0.12, 0.4, island.snow[k]);
        thick *= 0.35 + 0.65 * smooth(0.25, 0.6, patchy);
        if roll > thick {
            continue;
        }
        let y = island.ground(p.x, p.y);
        if y < 0.4 {
            continue;
        }
        let foot = vec3(p.x, y, p.y);
        lo = lo.min(foot);
        hi = hi.max(foot + Vec3::Y * 0.7);
        // Plus loin, il reste moins de touffes, mais chacune garde sa taille.
        let fade = reach * (0.3 + 0.7 * dice.next().powf(0.8));
        for b in 0..3 {
            let first = pos.len() as u32;
            for v in [[-1.0, 0.0], [1.0, 0.0], [-0.55, 0.55], [0.55, 0.55], [0.0, 1.0]] {
                pos.push(foot.to_array());
                nrm.push([v[0], v[1], b as f32]);
                uv.push([seed, fade]);
            }
            idx.extend([first, first + 1, first + 2, first + 1, first + 3, first + 2, first + 2, first + 3, first + 4]);
        }
    }
    if pos.is_empty() {
        return None;
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx));
    Some((mesh, Aabb::from_min_max(lo - 0.5, hi + 0.5)))
}
