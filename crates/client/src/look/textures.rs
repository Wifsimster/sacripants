//! Les cartes que lisent les shaders, calculées au démarrage : aucun fichier image.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use half::f16;
use world::Island;
use world::island::{HALF, MAP};
use world::noise::{Dice, smooth};

fn sampler(repeat: bool) -> ImageSampler {
    let mode = if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: if repeat { 8 } else { 1 },
        ..default()
    })
}

/// Une image RGBA8 carrée qui se répète, avec ses réductions pour rester propre au loin.
fn tiled(n: usize, data: Vec<u8>) -> Image {
    let mut all = data.clone();
    let (mut level, mut size, mut count) = (data, n, 1);
    while size > 1 {
        let half = size / 2;
        let mut next = vec![0_u8; half * half * 4];
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let at = |i: usize, j: usize| level[((y * 2 + j) * size + x * 2 + i) * 4 + c] as u32;
                    next[(y * half + x) * 4 + c] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4) as u8;
                }
            }
        }
        all.extend_from_slice(&next);
        (level, size, count) = (next, half, count + 1);
    }
    let mut image = Image::new_uninit(
        Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = count;
    image.data = Some(all);
    image.sampler = sampler(true);
    image
}

/// Grands lavis, lavis moyens, grain fin, cellules.
pub fn noise() -> Image {
    const N: usize = 256;
    let mut dice = Dice::new(77);
    let mut lattice = |cells: usize| -> (usize, Vec<f32>) { (cells, (0..cells * cells).map(|_| dice.next()).collect()) };
    let read = |l: &(usize, Vec<f32>), x: usize, y: usize| {
        let c = l.0;
        let (u, v) = (x as f32 / N as f32 * c as f32, y as f32 / N as f32 * c as f32);
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f32, v - j as f32);
        let (su, sv) = (fu * fu * (3.0 - 2.0 * fu), fv * fv * (3.0 - 2.0 * fv));
        let at = |a: usize, b: usize| l.1[(b % c) * c + a % c];
        (at(i, j) * (1.0 - su) + at(i + 1, j) * su) * (1.0 - sv) + (at(i, j + 1) * (1.0 - su) + at(i + 1, j + 1) * su) * sv
    };
    let a: Vec<_> = [4, 8, 16, 32, 64].into_iter().map(&mut lattice).collect();
    let b: Vec<_> = [5, 10, 20, 40].into_iter().map(&mut lattice).collect();
    let step = N as f32 / 10.0;
    let cells: Vec<Vec2> = (0..100).map(|k| vec2(((k % 10) as f32 + dice.next()) * step, ((k / 10) as f32 + dice.next()) * step)).collect();
    let mut out = vec![0_u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let sum = |set: &[(usize, Vec<f32>)]| {
                let (mut s, mut w, mut all) = (0.0, 1.0, 0.0);
                for l in set {
                    s += read(l, x, y) * w;
                    all += w;
                    w *= 0.55;
                }
                (((s / all - 0.5) * 1.75 + 0.5).clamp(0.0, 1.0) * 255.0) as u8
            };
            let k = (y * N + x) * 4;
            out[k] = sum(&a);
            out[k + 1] = sum(&b);
            out[k + 2] = (dice.next() * 255.0) as u8;
            let (ci, cj) = ((x as f32 / step) as i32, (y as f32 / step) as i32);
            let mut near = f32::MAX;
            for j in -1..=1 {
                for i in -1..=1 {
                    let c = cells[((cj + j).rem_euclid(10) * 10 + (ci + i).rem_euclid(10)) as usize];
                    let mut d = (c - vec2(x as f32, y as f32)).abs();
                    d = d.min(Vec2::splat(N as f32) - d);
                    near = near.min(d.length_squared());
                }
            }
            out[k + 3] = ((near.sqrt() / (N as f32 / 11.0)).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    tiled(N, out)
}

/// Les pavés : la distance au joint, et un ton par pierre.
pub fn cobble() -> Image {
    const N: usize = 256;
    const SIDE: usize = 11;
    let mut dice = Dice::new(5);
    let unit = N as f32 / SIDE as f32;
    let stones: Vec<Vec3> = (0..SIDE * SIDE)
        .map(|k| {
            let (i, j) = ((k % SIDE) as f32, k / SIDE);
            vec3(
                (i + 0.5 + (j % 2) as f32 * 0.5 + (dice.next() - 0.5) * 0.4) * unit,
                (j as f32 + 0.5 + (dice.next() - 0.5) * 0.35) * unit,
                dice.next(),
            )
        })
        .collect();
    let mut out = vec![255_u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let (mut one, mut two, mut tone) = (f32::MAX, f32::MAX, 0.0);
            for s in &stones {
                let mut d = (s.truncate() - vec2(x as f32, y as f32)).abs();
                d = d.min((Vec2::splat(N as f32) - d).abs());
                let d = d.length();
                if d < one {
                    (two, one, tone) = (one, d, s.z);
                } else if d < two {
                    two = d;
                }
            }
            let k = (y * N + x) * 4;
            out[k] = (((two - one) / unit).clamp(0.0, 1.0) * 255.0) as u8;
            out[k + 1] = (tone * 255.0) as u8;
        }
    }
    tiled(N, out)
}

/// Une carte de l'île en demi-flottants.
pub fn chart(data: &[[f32; 4]]) -> Image {
    let bytes = data.iter().flatten().flat_map(|v| f16::from_f32(*v).to_le_bytes()).collect();
    let mut image = Image::new(
        Extent3d { width: MAP as u32, height: MAP as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = sampler(false);
    image
}

/// Les lumières de la nuit, peintes vues d'en haut ; la neige dans la quatrième couche.
pub fn glow(island: &Island) -> Image {
    let mut map = vec![[0.0_f32; 4]; MAP * MAP];
    let scale = MAP as f32 / (2.0 * HALF);
    let mut lamp = |at: Vec2, r: f32, color: Vec3| {
        let lo = ((at - r + HALF) * scale).max(Vec2::ZERO);
        let hi = ((at + r + HALF) * scale).min(Vec2::splat(MAP as f32 - 1.0));
        for j in lo.y as usize..=hi.y as usize {
            for i in lo.x as usize..=hi.x as usize {
                let p = vec2(i as f32 + 0.5, j as f32 + 0.5) / scale - HALF;
                let d = (1.0 - p.distance_squared(at) / (r * r)).max(0.0);
                let k = d * d * (0.35 + 0.65 * d) * smooth(0.0, 0.05, d);
                for c in 0..3 {
                    map[j * MAP + i][c] = (map[j * MAP + i][c] + color[c] * k).min(1.6);
                }
            }
        }
    };
    let (fire, lantern) = (vec3(1.0, 0.46, 0.14), vec3(1.0, 0.58, 0.24));
    for t in &island.things {
        let at = vec2(t.at.x, t.at.z);
        match t.model.as_str() {
            "lamp" => lamp(at, 11.0, lantern * 0.55),
            "campfire" => lamp(at, 15.0, fire),
            "casino" => lamp(at, 16.0, vec3(1.0, 0.72, 0.42) * 0.62),
            "forge" => lamp(at + vec2(-4.0, 0.0), 11.0, fire * 0.8),
            "lighthouse" => lamp(at, 26.0, lantern * 0.5),
            m if m.starts_with("house") || m.starts_with("cottage") || m.starts_with("hut") => {
                let (s, c) = t.yaw.sin_cos();
                lamp(at + vec2(s, c) * 3.4, 8.5, lantern * 0.4);
                lamp(at, 7.0, lantern * 0.16);
            }
            "hall" | "library" | "market" | "windmill" => {
                let (s, c) = t.yaw.sin_cos();
                lamp(at + vec2(s, c) * 5.0, 12.0, lantern * 0.45);
            }
            _ => {}
        }
    }
    for (m, snow) in map.iter_mut().zip(&island.snow) {
        m[3] = *snow;
    }
    chart(&map)
}
