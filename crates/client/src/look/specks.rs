//! Fumée, étincelles, pétales, flammes : tout ce qui vole et ne dure pas.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use world::island::{DEEP, LAKE, LAKE_EDGE, LAKE_Y};
use world::noise::Dice;

use super::Paints;

/// Les genres de `speck.wesl`.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Sort {
    Smoke,
    Flake,
    Petal,
    Spark,
    Star,
    Flame,
    Halo,
    Ring,
    Ripple,
    Note,
    Bubble,
}

#[derive(Clone, Copy)]
pub struct Speck {
    pub sort: Sort,
    pub at: Vec3,
    pub vel: Vec3,
    /// Pesanteur, puis freinage de l'air.
    pub fall: f32,
    pub drag: f32,
    pub size: f32,
    /// Taille gagnée par seconde.
    pub grow: f32,
    pub angle: f32,
    pub spin: f32,
    pub life: f32,
    pub color: u32,
    pub alpha: f32,
    pub stretch: f32,
}

impl Speck {
    pub fn new(sort: Sort, at: Vec3, size: f32, life: f32, color: u32) -> Self {
        Self {
            sort,
            at,
            vel: Vec3::ZERO,
            fall: 0.0,
            drag: 0.0,
            size,
            grow: 0.0,
            angle: 0.0,
            spin: 0.0,
            life,
            color,
            alpha: 1.0,
            stretch: 1.0,
        }
    }
}

struct Live {
    s: Speck,
    age: f32,
    seed: f32,
}

#[derive(Resource)]
pub struct Specks {
    live: Vec<Live>,
    /// Redonnés à chaque image : flammes et halos qui restent en place.
    steady: Vec<(Speck, f32)>,
    mesh: Handle<Mesh>,
    pub dice: Dice,
}

impl Specks {
    pub fn add(&mut self, s: Speck) {
        if self.live.len() < 3000 {
            let seed = self.dice.next();
            self.live.push(Live { s, age: 0.0, seed });
        }
    }
    pub fn hold(&mut self, s: Speck, seed: f32) {
        self.steady.push((s, seed));
    }
    fn around(&mut self) -> Vec3 {
        let a = self.dice.next() * TAU;
        let y = self.dice.range(-1.0, 1.0);
        let r = (1.0 - y * y).sqrt();
        vec3(a.sin() * r, y, a.cos() * r)
    }

    /// De la poussière sous les pieds.
    pub fn dust(&mut self, at: Vec3, n: usize, force: f32) {
        for _ in 0..n {
            let d = self.around();
            let mut s = Speck::new(
                Sort::Smoke,
                at + vec3(d.x, 0.15, d.z) * 0.2,
                0.16 + self.dice.next() * 0.14,
                0.45 + self.dice.next() * 0.3,
                0xe9dcc0,
            );
            s.vel = vec3(d.x, 0.35 + d.y.abs() * 0.5, d.z) * force;
            s.drag = 3.5;
            s.grow = 0.55;
            s.alpha = 0.6;
            s.angle = d.x * 3.0;
            self.add(s);
        }
    }
    /// Une gerbe d'eau.
    pub fn splash(&mut self, at: Vec3, force: f32) {
        for _ in 0..(10.0 + force * 14.0) as usize {
            let d = self.around();
            let mut s = Speck::new(Sort::Flake, at, 0.05 + self.dice.next() * 0.09, 0.9, 0xeafaff);
            s.vel = vec3(d.x * 1.6, 2.0 + self.dice.next() * 3.4, d.z * 1.6) * (0.5 + force);
            s.fall = 12.0;
            s.alpha = 0.9;
            self.add(s);
        }
        self.ripple(at, 0.5 + force);
    }
    pub fn ripple(&mut self, at: Vec3, force: f32) {
        let mut s = Speck::new(Sort::Ripple, at + Vec3::Y * 0.05, 0.25, 1.1, 0xffffff);
        s.grow = 1.4 * force;
        s.alpha = 0.7;
        self.add(s);
    }
    /// Des étoiles de dessin animé, pour un choc ou une réussite.
    pub fn stars(&mut self, at: Vec3, n: usize, color: u32) {
        for _ in 0..n {
            let d = self.around();
            let mut s = Speck::new(Sort::Star, at, 0.13 + self.dice.next() * 0.13, 0.7 + self.dice.next() * 0.4, color);
            s.vel = d * 3.4 + Vec3::Y * 2.0;
            s.fall = 6.0;
            s.drag = 1.2;
            s.spin = d.x * 7.0;
            self.add(s);
        }
    }
    pub fn confetti(&mut self, at: Vec3, n: usize) {
        for _ in 0..n {
            let d = self.around();
            let color = *self.dice.pick(&[0xf0483e, 0xffc83a, 0x3fb8e8, 0x6cc84a, 0xff7ab8, 0xa56cf0]);
            let mut s = Speck::new(Sort::Petal, at, 0.1 + self.dice.next() * 0.08, 2.6 + self.dice.next() * 1.8, color);
            s.vel = vec3(d.x * 3.4, 4.0 + self.dice.next() * 4.5, d.z * 3.4);
            s.fall = 5.0;
            s.drag = 1.7;
            s.spin = d.y * 9.0;
            self.add(s);
        }
    }
    pub fn sparks(&mut self, at: Vec3, n: usize, speed: f32, color: u32) {
        for _ in 0..n {
            let d = self.around();
            let mut s = Speck::new(Sort::Spark, at, 0.12 + self.dice.next() * 0.12, 0.8 + self.dice.next() * 0.9, color);
            s.vel = d * speed * (0.6 + 0.4 * self.dice.next());
            s.fall = 3.5;
            s.drag = 1.1;
            self.add(s);
        }
    }
}

fn blank() -> Mesh {
    // Un maillage vide ne plaît pas à la carte graphique : un point invisible suffit.
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, -99.0, 0.0]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0; 3]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0; 2]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0; 2]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0; 4]; 3])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, paints: Res<Paints>) {
    let mesh = meshes.add(blank());
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paints.speck.clone()), NoFrustumCulling, NotShadowCaster));
    commands.insert_resource(Specks { live: vec![], steady: vec![], mesh, dice: Dice::new(99) });
}

/// Sous la mer ou sous le lac. L'eau se peint avant, et ne cacherait rien. Un rond posé dessus est un peu dedans : on tolère.
fn sunk(p: Vec3) -> bool {
    let top = if p.xz().distance(LAKE) < LAKE_EDGE { LAKE_Y } else { 0.0 };
    (DEEP..top - 0.05).contains(&p.y)
}

pub fn draw(time: Res<Time>, mut specks: ResMut<Specks>, mut meshes: ResMut<Assets<Mesh>>, eye: Query<&GlobalTransform, With<Camera3d>>) {
    let dt = time.delta_secs().min(0.05);
    for l in &mut specks.live {
        l.age += dt;
        l.s.vel.y -= l.s.fall * dt;
        let slow = (-l.s.drag * dt).exp();
        l.s.vel *= slow;
        l.s.at += l.s.vel * dt;
        l.s.size += l.s.grow * dt;
        l.s.angle += l.s.spin * dt;
    }
    specks.live.retain(|l| l.age < l.s.life);
    let mut all: Vec<(Speck, f32, f32)> = specks.live.iter().map(|l| (l.s, l.seed, 1.0 - (l.age / l.s.life).powi(2))).collect();
    all.extend(specks.steady.drain(..).map(|(s, seed)| (s, seed, 1.0)));
    all.retain(|(s, ..)| !sunk(s.at));
    if let Some(eye) = eye.iter().next() {
        // Du plus loin au plus près, pour que la fumée se superpose bien.
        let from = eye.translation();
        // Une étincelle ne se voit pas de loin ; le panache d'un volcan, si.
        all.retain(|(s, ..)| s.at.distance(from) < 220.0 + s.size * 100.0);
        all.sort_by(|a, b| b.0.at.distance_squared(from).total_cmp(&a.0.at.distance_squared(from)));
    }
    let Some(mut mesh) = meshes.get_mut(&specks.mesh) else { return };
    if all.is_empty() {
        *mesh = blank();
        return;
    }
    let n = all.len() * 4;
    let (mut pos, mut nrm, mut uv, mut kind, mut col, mut idx) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n * 3 / 2),
    );
    for (s, seed, left) in all {
        let k = pos.len() as u32;
        let [_, r, g, b] = s.color.to_be_bytes().map(|v| v as f32 / 255.0);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            pos.push(s.at.to_array());
            nrm.push([x, y, s.stretch]);
            uv.push([s.size, s.angle]);
            kind.push([s.sort as u8 as f32, seed]);
            col.push([r, g, b, s.alpha * left]);
        }
        idx.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, kind);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
}

#[cfg(test)]
mod tests {
    use world::island::CAVE;

    use super::*;

    #[test]
    fn drops_vanish_under_water_and_nowhere_else() {
        let lake = LAKE.extend(0.0).xzy();
        assert!(sunk(vec3(6.0, -0.4, 122.0)) && sunk(lake + Vec3::Y * (LAKE_Y - 0.4)));
        assert!(!sunk(vec3(6.0, 0.05, 122.0)) && !sunk(lake + Vec3::Y * (LAKE_Y + 0.05)));
        // La grotte est bien plus bas que la mer, et au sec.
        assert!(!sunk(CAVE + Vec3::Y));
    }
}
