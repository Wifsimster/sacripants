//! Les personnages : des pantins faits de pièces, animés entièrement par le calcul.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
pub use game::{Looks, Stance};
use world::noise::Dice;

use crate::cast::Placed;
use crate::face::{self, Face};
use crate::limbs::cycle;
use crate::look::library::{Library, WHITE, piece, repaint};
use crate::look::{Land, Paints};
use crate::poses::{HAND, Memory, NECK};
use crate::sway::{self, Sway};

pub const SKIN: [u32; 6] = [0xffd9b8, 0xf3c29b, 0xd9a074, 0xb9835a, 0x8f5f41, 0x6b4430];
pub const HAIR: [u32; 9] = [0x5a3a22, 0x2e2a28, 0xc98a3a, 0xe8c66a, 0xa14a2a, 0x8d8d99, 0xf1f1ee, 0xe06aa0, 0x4f9ad0];
pub const CLOTH: [u32; 10] = [0xe4572e, 0x4f86c6, 0x76b041, 0xe8a93a, 0xa56cc1, 0x3fb8af, 0xe77fa1, 0x8a6f4d, 0x3c4a6e, 0xf0ead8];
pub const HAIRS: u8 = 8;
pub const TORSOS: u8 = game::prizes::PLAIN;

/// Un enfant tiré au sort.
pub fn anyone(dice: &mut Dice) -> Looks {
    let mut one = |n: usize| dice.index(n) as u8;
    Looks {
        skin: one(SKIN.len()),
        hair: one(HAIRS as usize),
        hair_color: one(HAIR.len()),
        cloth: one(CLOTH.len()),
        torso: one(TORSOS as usize),
        ..default()
    }
}

/// La tête et la tenue de quelqu'un.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct Wears(pub Looks);

/// Ce que touche quelqu'un à vélo, par rapport à lui : les pédales et les poignées, ou la taille de celui de devant.
#[derive(Clone, Copy, Default)]
pub struct Mount {
    pub feet: [Vec3; 2],
    pub hands: [Vec3; 2],
    /// L'angle du pédalier et celui du guidon.
    pub crank: f32,
    pub steer: f32,
}

/// Quelqu'un, tel qu'il faut le montrer à cet instant.
#[derive(Component)]
#[require(Face, Sway)]
pub struct Figure {
    pub stance: Stance,
    /// 0 immobile, 1 à la course.
    pub pace: f32,
    pub stride: f32,
    pub talking: bool,
    pub sad: bool,
    /// Tourne la tête : lacet et hochement, par rapport au corps.
    pub gaze: Vec2,
    pub hat: Option<&'static str>,
    pub hold: Option<&'static str>,
    /// Longueur en mètres de ce qu'on tient, pour ce qui vient de l'eau : il y en a de toutes les tailles.
    pub hold_size: f32,
    /// Ce qu'on tient est vivant, et se place tout seul au bout des bras.
    pub alive: bool,
    /// Porte quelqu'un à bout de bras.
    pub lifts: bool,
    /// Où est ce qu'on tient, par rapport à soi. De quoi attacher un fil au bout d'une canne.
    pub grip: Transform,
    /// Où sont la tête et le tronc, par rapport à soi : le visage et ce qui flotte s'y accrochent.
    pub head: Transform,
    pub trunk: Transform,
    pub scarf: bool,
    pub cape: bool,
    /// Le sac des garnements, avec le carnet qui dépasse.
    pub pack: bool,
    pub shades: bool,
    /// Du givre sur les épaules.
    pub frost: bool,
    /// Ce que le soleil a fait de la peau : 0 rien, 3 doré, 4 écrevisse.
    pub tan: u8,
    /// Allongé, de combien le dos est relevé.
    pub recline: f32,
    pub mount: Mount,
    pub size: f32,
    /// Tête énorme : un code secret y pense.
    pub big_head: f32,
    /// Écrasement après un saut : positif aplati, négatif étiré.
    pub squash: f32,
    pub seed: f32,
    pub memory: Memory,
}

impl Figure {
    pub fn new(child: bool, seed: f32) -> Self {
        Self {
            stance: Stance::Stand,
            pace: 0.0,
            stride: 0.0,
            talking: false,
            sad: false,
            gaze: Vec2::ZERO,
            hat: None,
            hold: None,
            hold_size: 1.0,
            alive: false,
            lifts: false,
            grip: Transform::IDENTITY,
            head: Transform::IDENTITY,
            trunk: Transform::IDENTITY,
            scarf: false,
            cape: false,
            pack: false,
            shades: false,
            frost: false,
            tan: 0,
            recline: 0.0,
            mount: Mount::default(),
            size: if child { 1.25 } else { 1.7 },
            big_head: 1.0,
            squash: 0.0,
            seed,
            memory: Memory::default(),
        }
    }
    /// Avance le pas de la distance parcourue : c'est ce qui tient les pieds au sol.
    pub fn walk(&mut self, speed: f32, dt: f32) {
        let pace = (speed / 5.0).clamp(0.0, 1.3);
        self.pace += (pace - self.pace) * (1.0 - (-12.0 * dt).exp());
        self.stride = (self.stride + speed * dt * TAU / (cycle(self.pace, self.size) * self.size)) % TAU;
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Torso,
    /// Les membres vont par deux : 0 du côté +x, 1 du côté -x.
    Thigh(usize),
    Shin(usize),
    Foot(usize),
    Arm(usize),
    Forearm(usize),
    Head,
    Hair,
    Beard,
    Hold,
}

/// Ce qui est dans les mains ou sur la peau, et qui change en cours de route.
#[derive(Component, Default, PartialEq, Clone)]
struct Worn {
    hold: Option<&'static str>,
    alive: bool,
    tan: u8,
}

/// La peau, après quelques heures de soleil.
pub fn tanned(skin: u32, tan: u8) -> u32 {
    let mix = |c: [f32; 3]| {
        let [_, r, g, b] = skin.to_be_bytes().map(f32::from);
        [r * c[0], g * c[1], b * c[2]]
    };
    let [r, g, b] = match tan {
        0 => return skin,
        1 => mix([0.96, 0.89, 0.82]),
        2 => mix([0.91, 0.78, 0.66]),
        3 => mix([0.85, 0.67, 0.52]),
        _ => {
            let [r, g, b] = mix([0.55, 0.45, 0.45]);
            [r + 0.45 * 240.0, g + 0.45 * 84.0, b + 0.45 * 66.0]
        }
    };
    u32::from_be_bytes([0, r as u8, g as u8, b as u8])
}

/// Où se pose un chapeau, dans le repère de la tête.
pub fn hat_fit(name: &str) -> Transform {
    let on = |y: f32, z: f32, s: f32| Transform::from_xyz(0.0, y, z).with_scale(Vec3::splat(s));
    match name {
        "topHat" => on(0.45, -0.01, 0.72).with_rotation(Quat::from_rotation_z(-0.1)),
        "kepi" => on(0.41, 0.0, 1.0),
        "crown" => on(0.43, 0.0, 0.85).with_rotation(Quat::from_rotation_z(0.08)),
        "underpants" => on(0.4, 0.02, 0.86).with_rotation(Quat::from_rotation_x(-0.25)),
        "bucket" => on(0.5, 0.0, 0.95).with_rotation(Quat::from_rotation_x(PI)),
        "pumpkin" => on(0.36, 0.0, 0.66),
        "pie" => on(0.44, 0.0, 0.8).with_rotation(Quat::from_rotation_z(0.15)),
        "crate" => on(0.42, 0.0, 0.5),
        "chicken0" | "chicken1" | "chicken2" => on(0.4, 0.0, 1.3),
        _ => Transform::from_scale(vec3(1.1, 1.06, 1.1)),
    }
}

/// Longueur d'une canne à pêche, en mètres.
const ROD: f32 = 1.9;

/// Le bout de la canne, dans le repère de son modèle. Même courbe que dans `tools/models/fish.ts`.
fn rod_tip(bent: bool) -> Vec3 {
    let (n, bend) = (14, if bent { 2.1 } else { 0.12 });
    (0..n).fold(Vec3::ZERO, |p, k| {
        let a: f32 = bend * ((k as f32 + 0.5) / n as f32).powi(2);
        p + vec3(0.0, a.cos(), a.sin()) / n as f32
    })
}

impl Figure {
    /// Le bout de la canne que tient quelqu'un, dans la scène.
    pub fn tip(&self, body: &Transform) -> Option<Vec3> {
        let bent = self.hold == Some("rodBent");
        (bent || self.hold == Some("rod")).then(|| *body * self.grip * rod_tip(bent))
    }
}

/// Dans la main droite (`true`), ou devant soi quand il faut les deux bras.
fn hold_fit(name: &str, size: f32, long: f32) -> (bool, Transform) {
    // Les objets sont en mètres : on annule la taille du porteur.
    let at = |x: f32, y: f32, z: f32, s: f32| Transform::from_xyz(x, y, z).with_scale(Vec3::splat(s / size));
    match name {
        "cowbell" | "lantern" | "trophy" | "sword" | "rocket" | "carrot" => {
            (true, at(0.0, 0.0, 0.0, 0.75).with_rotation(Quat::from_rotation_x(1.2)))
        }
        // La pelle se tient à mi-manche, la corne par son embouchure.
        "shovel" => (true, at(0.0, 0.0, 0.0, 0.6).with_rotation(Quat::from_rotation_x(1.2)) * Transform::from_xyz(0.0, -0.2, 0.0)),
        "horn" => (true, at(0.0, 0.0, 0.0, 0.75).with_rotation(Quat::from_rotation_x(1.2)) * Transform::from_xyz(0.0, 0.13, 0.2)),
        "hammer" => (true, at(0.0, 0.0, 0.0, 0.62).with_rotation(Quat::from_rotation_x(1.9))),
        // La poignée est un demi-mètre sous son milieu : on le tient droit, au-dessus de la tête.
        "umbrella" => (true, at(0.0, 0.42 / size, 0.0, 0.85)),
        "popper" | "wand" | "flute" => {
            let turn = Quat::from_rotation_x(1.2);
            (true, Transform { translation: turn * Vec3::Y * 0.12 / size, rotation: turn, scale: Vec3::splat(0.9 / size) })
        }
        "snowball" => (true, at(0.0, -0.02, 0.05, 0.16)),
        "spoon" => (true, at(0.0, 0.0, 0.02, 1.0).with_rotation(Quat::from_rotation_x(1.9))),
        "rod" | "rodBent" => (true, at(0.0, 0.0, 0.0, ROD).with_rotation(Quat::from_rotation_x(1.85))),
        // Une prise se montre de profil. Une pièce de monnaie aussi, quitte à la grossir un peu.
        n if n.starts_with("fish:") => {
            let s = long.clamp(0.3, 4.0);
            (false, at(0.0, 0.06, 0.23 + 0.16 * s / size, s).with_rotation(Quat::from_rotation_y(PI / 2.0)))
        }
        n if n.starts_with("tool:") => (true, Transform::from_rotation(Quat::from_rotation_x(PI / 2.0 - 0.5))),
        "gnome" | "idol" | "heartCrate" => (false, at(0.0, 0.0, 0.32, 0.9)),
        "chestBase" => (false, at(0.0, 0.0, 0.5, 0.75)),
        "tomato" | "apple" | "fish" | "oldBoot" => (true, at(0.0, -0.05, 0.05, 1.0)),
        "sheep" => (false, at(0.0, 0.02, 0.33, 2.7).with_rotation(Quat::from_rotation_y(PI / 2.0))),
        "chicken0" | "chicken1" | "chicken2" => (false, at(0.0, 0.0, 0.26, 2.6)),
        "crate" | "keg" | "cheese" | "pumpkin" => (false, at(0.0, 0.1, 0.45, 0.9)),
        "teddy" => (false, at(0.0, 0.07, 0.33, 0.82)),
        "bigButton" => (false, at(0.0, 0.1, 0.32, 0.72)),
        _ => (false, at(0.0, 0.08, 0.28, 1.0)),
    }
}

fn both_arms(hold: Option<&str>) -> bool {
    hold.is_some_and(|h| !hold_fit(h, 1.0, 1.0).0)
}

pub struct RigPlugin;

impl Plugin for RigPlugin {
    fn build(&self, app: &mut App) {
        let look = (dress, accessorize, face::dress, sway::dress, face::feel, face::look, animate, face::show, sway::swing);
        // Une fois tout le monde à sa place, et les cyclistes sur leur selle.
        app.add_systems(PostUpdate, look.chain().after(Placed).before(TransformSystems::Propagate));
    }
}

/// Une pièce du corps ; au loin, sa version allégée si elle en a une.
pub fn wear(c: &mut ChildSpawnerCommands, library: &Library, paints: &Paints, part: impl Component + Copy, model: &str, a: u32, b: u32) {
    const NEAR: f32 = 16.0;
    const FAR: f32 = 170.0;
    let mut put = |model: &str, from: f32, to: f32| {
        c.spawn((part, piece(library, paints, model, a, b), Transform::default(), VisibilityRange::abrupt(from, to)));
    };
    if library.far(model).is_some() {
        put(model, 0.0, NEAR);
        put(&format!("{model}~"), NEAR, FAR);
    } else {
        put(model, 0.0, FAR);
    }
}

/// Habille ceux qui viennent d'apparaître ou de changer de tête.
fn dress(
    mut commands: Commands,
    library: Res<Library>,
    paints: Res<Paints>,
    changed: Query<(Entity, &Wears, Option<&Children>), Changed<Wears>>,
    parts: Query<&Part>,
) {
    for (who, Wears(l), children) in &changed {
        for c in children.into_iter().flatten() {
            if parts.contains(*c) {
                commands.entity(*c).despawn();
            }
        }
        let l = l.honest();
        let (skin, cloth) = (SKIN[l.skin as usize % SKIN.len()], CLOTH[l.cloth as usize % CLOTH.len()]);
        let hair = HAIR[l.hair_color as usize % HAIR.len()];
        let n = l.outfit();
        let (torso, locks) = (format!("torso{n}"), format!("hair{}", l.hair % HAIRS));
        // Une tenue gagnée a aussi ses manches, ses jambes et ses chaussures.
        let own = if n < TORSOS { String::new() } else { n.to_string() };
        let [thigh, shin, foot, arm, forearm] = ["thigh", "shin", "foot", "arm", "forearm"].map(|m| format!("{m}{own}"));
        let mut set = vec![(Part::Torso, torso.as_str(), cloth), (Part::Head, "head", cloth), (Part::Hair, locks.as_str(), hair)];
        for k in 0..2 {
            set.extend([
                (Part::Thigh(k), thigh.as_str(), cloth),
                (Part::Shin(k), shin.as_str(), cloth),
                (Part::Foot(k), foot.as_str(), cloth),
                (Part::Arm(k), arm.as_str(), cloth),
                (Part::Forearm(k), forearm.as_str(), cloth),
            ]);
        }
        if l.beard {
            set.push((Part::Beard, "beard", hair));
        }
        commands.entity(who).insert(Worn::default()).with_children(|c| {
            for (part, model, a) in set {
                wear(c, &library, &paints, part, model, a, skin);
            }
        });
    }
}

/// Met et retire ce qu'on tient, et bronze.
fn accessorize(
    mut commands: Commands,
    library: Res<Library>,
    paints: Res<Paints>,
    mut all: Query<(Entity, &Figure, &Wears, &mut Worn, &Children)>,
    mut parts: Query<(&Part, &mut MeshTag)>,
) {
    for (who, f, Wears(l), mut worn, children) in &mut all {
        let now = Worn { hold: f.hold, alive: f.alive, tan: f.tan };
        if *worn == now {
            continue;
        }
        let skin = tanned(SKIN[l.skin as usize % SKIN.len()], f.tan);
        for c in children {
            match parts.get_mut(*c) {
                Ok((Part::Hold, _)) => commands.entity(*c).despawn(),
                Ok((_, mut tag)) if worn.tan != now.tan => repaint(&mut tag, skin),
                _ => {}
            }
        }
        // Une bête ne se tient pas : elle se débat. `cat::prowl` et `beasts::roam` s'en chargent.
        if let Some(model) = now.hold.filter(|_| !f.alive) {
            commands.entity(who).with_children(|c| wear(c, &library, &paints, Part::Hold, model, WHITE, WHITE));
        }
        *worn = now;
    }
}

/// La pente du sol où l'on se tient, vers +x et vers +z. Sur un pont ou un toit, rien.
fn slope(f: &Figure, at: &Transform, land: &Land) -> Vec2 {
    let here = at.translation;
    if (land.0.ground(here.x, here.z) - here.y).abs() > 0.12
        || !matches!(f.stance, Stance::Stand | Stance::Walk | Stance::Sneak | Stance::Ninja)
    {
        return Vec2::ZERO;
    }
    let up = at.rotation.inverse() * land.0.normal(here.x, here.z);
    -up.xz() / up.y.max(0.3)
}

fn animate(
    time: Res<Time>,
    land: Res<Land>,
    mut all: Query<(&mut Figure, &Transform, &Children, &Wears), Without<Part>>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let turned = |x: f32| Quat::from_rotation_x(x);
    for (mut f, here, children, looks) in &mut all {
        let mut memory = f.memory;
        let mut j = memory.pose(&f, both_arms(f.hold), here, slope(&f, here, &land), t, dt);
        f.memory = memory;
        f.squash *= (-9.0 * dt).exp();
        let breath = (t * 2.1 + f.seed * 20.0).sin();
        // Chaque pied trouve le sol, plus haut ou plus bas que celui où l'on se tient.
        let hill = memory.hill;
        let under = j.feet.map(|q| hill.dot(q.at.xz()).clamp(-0.12, 0.12));
        for (foot, up) in j.feet.iter_mut().zip(under) {
            foot.at.y += up;
            foot.tip -= hill.y.atan();
        }
        j.hip.y += under[0].min(under[1]).min(0.0) * 0.8;

        // Les genoux amortissent déjà : on s'aplatit moins qu'on ne s'étire. En selle, ce sont les bras et les jambes.
        let flat = match f.stance {
            Stance::Pedal | Stance::Pillion | Stance::Drive => 0.0,
            _ if f.squash > 0.0 => 0.55 * f.squash,
            _ => f.squash,
        };
        let wide = 1.0 + flat * 0.35;
        let base = Transform::from_scale(vec3(wide, 1.0 - flat * 0.5, wide) * f.size).with_rotation(Quat::from_rotation_z(memory.bank()));
        // Tout bascule autour des hanches.
        let body = base * Transform::from_translation(j.hip).with_rotation(turned(j.pitch)) * Transform::from_translation(-j.hip);
        let (hips, trunk) = (j.hips(), body * j.trunk());
        let legs = [0, 1].map(|k| j.stem(body, hips, k));
        let arms = [0, 1].map(|k| j.sleeve(trunk, k));
        let long = |k: usize| Transform::from_scale(vec3(1.0, j.long[k], 1.0));
        let right = arms[0][1] * Transform::from_translation(HAND * vec3(1.0, j.long[0], 1.0));
        let big = if looks.0.child { 1.16 } else { 1.0 } * f.big_head;
        let head = trunk
            * Transform::from_xyz(0.0, NECK, 0.006)
                .with_rotation(
                    Quat::from_rotation_y(j.look) * turned(j.nod - (j.pelvis.x + j.chest.x) * 0.6) * Quat::from_rotation_z(j.tilt),
                )
                .with_scale(Vec3::splat(big));
        (f.head, f.trunk) = (head, trunk);
        if let Some(name) = f.hold {
            f.grip = match hold_fit(name, f.size, f.hold_size) {
                _ if f.stance == Stance::Glide => {
                    let (y, scale) = if name == "umbrella" { (0.4 + 0.46 / f.size, 1.0) } else { (0.62, 2.9) };
                    trunk * Transform::from_xyz(0.0, y, 0.02).with_scale(Vec3::splat(scale / f.size))
                }
                // Quoi que fasse le bras, un parapluie reste droit, à peine penché au-dessus de la tête.
                (true, fit) if name == "umbrella" => {
                    right * Transform::from_rotation(right.rotation.inverse() * Quat::from_rotation_z(0.16)) * fit
                }
                // Bras levé, on brandit la chose à l'endroit.
                (true, fit) if f.stance == Stance::Cheer => {
                    right * Transform::from_rotation((trunk.rotation.inverse() * right.rotation).inverse() * turned(-1.2)) * fit
                }
                (true, fit) => right * fit,
                // Une belle prise se montre à bout de bras.
                (false, fit) if f.stance == Stance::Cheer => {
                    trunk * Transform { translation: Vec3::Y * (0.8 + 0.5 * fit.scale.y * 0.3), ..fit }
                }
                (false, fit) => trunk * fit,
            };
        }

        for c in children {
            let Ok((part, mut at)) = parts.get_mut(*c) else { continue };
            *at = match part {
                Part::Torso => trunk * Transform::from_scale(vec3(1.0, 1.0 + breath * 0.012, 1.0)),
                Part::Thigh(k) => legs[*k][0],
                Part::Shin(k) => legs[*k][1],
                Part::Foot(k) => legs[*k][2],
                Part::Arm(k) => arms[*k][0] * long(*k),
                Part::Forearm(k) => arms[*k][1] * long(*k),
                // Sous une perruque, les cheveux s'aplatissent.
                Part::Hair if sway::wig(f.hat) => {
                    let skull = Transform::from_xyz(0.0, 0.205, 0.0);
                    head * skull * Transform::from_scale(Vec3::splat(0.82)) * Transform::from_translation(-skull.translation)
                }
                Part::Head | Part::Hair | Part::Beard => head,
                Part::Hold => f.grip,
            };
        }
    }
}
