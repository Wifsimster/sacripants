//! Le tube : où il se pose dans la fenêtre, ce que la souris y vise, et ce qu'en sait `tube.wesl`.

use arcade::Canvas;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;

/// Le meuble autour du tube.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Cabinet,
    Minitel,
    Computer,
}

/// Où est le tube. Tout est en hauteurs de fenêtre, depuis son milieu, vers la droite et vers le bas.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub case: Case,
    /// La fenêtre, en pixels.
    pub window: Vec2,
    pub mid: Vec2,
    pub half: Vec2,
    canvas: Vec2,
    /// Pixels d'écran par point de la toile.
    scale: f32,
}

impl Place {
    pub fn new(case: Case, window: Vec2, canvas: (i32, i32)) -> Self {
        let window = window.max(Vec2::splat(64.0));
        let canvas = vec2(canvas.0 as f32, canvas.1 as f32);
        let (share, mid) = match case {
            Case::Cabinet => (0.889, vec2(0.0, 0.007)),
            Case::Minitel => (0.84, vec2(-0.13, -0.022)),
            Case::Computer => (0.84, vec2(0.05, -0.02)),
        };
        // Une fenêtre étroite rogne le meuble, jamais l'image.
        let full = (window.y * share / canvas.y).min(window.x * 0.96 / canvas.x);
        // Des points entiers dès que cela remplit l'écran ; sinon le shader les garde nets quand même.
        let whole = full.floor();
        let scale = if whole / full > 0.86 { whole } else { full };
        let mid = if window.x / window.y < 1.6 { mid * vec2(0.0, 1.0) } else { mid };
        Self { case, window, mid, half: canvas * scale / window.y / 2.0, canvas, scale }
    }

    fn bend(&self) -> f32 {
        match self.case {
            Case::Cabinet => 0.030,
            Case::Minitel => 0.024,
            Case::Computer => 0.014,
        }
    }

    /// Le point de la toile sous ce pixel de la fenêtre : le verre est bombé, `tube.wesl` fait le même calcul.
    pub fn aim(&self, at: Vec2) -> Option<(f32, f32)> {
        let p = (at - self.window / 2.0) / self.window.y;
        let u = (p - self.mid) / self.half;
        let w = u + u * u.yx() * u.yx() * self.bend();
        let c = (w * 0.5 + 0.5) * self.canvas;
        (w.abs().max_element() <= 1.0).then_some((c.x, c.y))
    }

    pub fn glass(&self, time: f32, on: f32, light: Vec3) -> Glass {
        // Les lignes du balayage, et le halo des points : une page de texte noir sur blanc n'en veut presque pas.
        let (line, halo) = match self.case {
            Case::Cabinet => (0.30, 0.36),
            Case::Minitel => (0.16, 0.36),
            Case::Computer => (0.09, 0.06),
        };
        // Sous deux pixels et demi par point, les lignes du balayage se mettraient à onduler.
        let line = line * ((self.scale - 1.6) / 1.6).clamp(0.0, 1.0);
        Glass {
            rect: self.mid.extend(self.half.x).extend(self.half.y),
            canvas: vec4(self.canvas.x, self.canvas.y, self.scale, self.case as u8 as f32),
            tone: vec4(time, on, self.bend(), line),
            light: light.extend(halo),
        }
    }
}

#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct Glass {
    rect: Vec4,
    canvas: Vec4,
    tone: Vec4,
    light: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Tube {
    #[uniform(0)]
    pub glass: Glass,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
}

impl UiMaterial for Tube {
    fn fragment_shader() -> ShaderRef {
        "shaders/tube.wesl".into()
    }
}

/// Une image de la taille de la toile, refaite à chaque pas.
pub fn blank(canvas: &Canvas) -> Image {
    let mut image = Image::new_fill(
        Extent3d { width: canvas.w as u32, height: canvas.h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::all(),
    );
    image.sampler = ImageSampler::linear();
    image
}

/// La lumière que l'image jette dans la pièce : sa couleur moyenne, un point sur cinquante.
pub fn mean(rgba: &[u8]) -> Vec3 {
    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    for p in rgba.chunks_exact(4).step_by(53) {
        let c = vec3(p[0] as f32, p[1] as f32, p[2] as f32) / 255.0;
        sum += c * c;
        n += 1.0;
    }
    sum / f32::max(n, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [(f32, f32); 6] =
        [(1280.0, 720.0), (1600.0, 900.0), (1920.0, 1080.0), (1920.0, 1200.0), (2560.0, 1080.0), (1024.0, 768.0)];

    #[test]
    fn the_whole_picture_is_always_on_screen() {
        for (w, h) in SIZES {
            for (case, canvas) in [(Case::Cabinet, (320, 240)), (Case::Minitel, (320, 300)), (Case::Computer, (480, 360))] {
                let p = Place::new(case, vec2(w, h), canvas);
                let far = p.mid.abs() + p.half;
                assert!(far.x <= w / h / 2.0 && far.y <= 0.5, "{case:?} déborde en {w} × {h}");
                assert!(p.half.y > 0.3, "{case:?} est minuscule en {w} × {h}");
            }
        }
        let full = Place::new(Case::Cabinet, vec2(1920.0, 1080.0), (320, 240));
        assert_eq!(full.scale, 4.0);
    }

    #[test]
    fn the_mouse_hits_what_it_shows() {
        let p = Place::new(Case::Computer, vec2(1920.0, 1080.0), (480, 360));
        let mid = p.window / 2.0 + p.mid * p.window.y;
        let (x, y) = p.aim(mid).unwrap();
        assert!((x - 240.0).abs() < 0.01 && (y - 180.0).abs() < 0.01);
        // Le bord du milieu tombe juste ; les coins, eux, sont dans le noir.
        let edge = mid - vec2(p.half.x * p.window.y - 0.5, 0.0);
        assert!(p.aim(edge).unwrap().0 < 1.0);
        assert_eq!(p.aim(mid - p.half * p.window.y), None);
        assert_eq!(p.aim(Vec2::ZERO), None);
    }
}
