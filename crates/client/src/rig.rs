//! Les personnages : des pantins faits de pièces, animés entièrement par le calcul.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
pub use game::{Looks, Stance};
use world::noise::Dice;

use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece, repaint};

pub const SKIN: [u32; 6] = [0xffd9b8, 0xf3c29b, 0xd9a074, 0xb9835a, 0x8f5f41, 0x6b4430];
pub const HAIR: [u32; 9] = [0x5a3a22, 0x2e2a28, 0xc98a3a, 0xe8c66a, 0xa14a2a, 0x8d8d99, 0xf1f1ee, 0xe06aa0, 0x4f9ad0];
pub const CLOTH: [u32; 10] = [0xe4572e, 0x4f86c6, 0x76b041, 0xe8a93a, 0xa56cc1, 0x3fb8af, 0xe77fa1, 0x8a6f4d, 0x3c4a6e, 0xf0ead8];
pub const HAIRS: u8 = 8;
pub const TORSOS: u8 = 3;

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

/// Quelqu'un, tel qu'il faut le montrer à cet instant.
#[derive(Component)]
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
    /// Où est ce qu'on tient, par rapport à soi. De quoi attacher un fil au bout d'une canne.
    pub grip: Transform,
    pub scarf: bool,
    pub cape: bool,
    /// Le sac des garnements, avec le carnet qui dépasse.
    pub pack: bool,
    pub shades: bool,
    /// Ce que le soleil a fait de la peau : 0 rien, 3 doré, 4 écrevisse.
    pub tan: u8,
    /// Allongé, de combien le dos est relevé.
    pub recline: f32,
    /// En selle : l'angle du pédalier et celui du guidon.
    pub crank: f32,
    pub steer: f32,
    pub size: f32,
    /// Tête énorme : un code secret y pense.
    pub big_head: f32,
    /// Écrasement après un saut : positif aplati, négatif étiré.
    pub squash: f32,
    pub seed: f32,
    joints: Joints,
    /// La pose d'avant, et l'instant où l'on en a changé.
    was: (Stance, f32),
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
            grip: Transform::IDENTITY,
            scarf: false,
            cape: false,
            pack: false,
            shades: false,
            tan: 0,
            recline: 0.0,
            crank: 0.0,
            steer: 0.0,
            size: if child { 1.25 } else { 1.7 },
            big_head: 1.0,
            squash: 0.0,
            seed,
            joints: Joints::default(),
            was: (Stance::Stand, 0.0),
        }
    }
    /// Avance le pas de la distance parcourue.
    pub fn walk(&mut self, speed: f32, dt: f32) {
        self.stride = (self.stride + speed * dt * 3.4 / self.size.sqrt()) % TAU;
        let pace = (speed / 5.0).clamp(0.0, 1.3);
        self.pace += (pace - self.pace) * (1.0 - (-12.0 * dt).exp());
    }
}

/// Les angles d'un pantin. Un tableau, pour passer en douceur de l'un à l'autre.
#[derive(Clone, Copy, Default)]
struct Joints {
    hip: f32,
    lean: f32,
    twist: f32,
    roll: f32,
    legs: [f32; 2],
    arms: [f32; 2],
    outs: [f32; 2],
    nod: f32,
    look: f32,
    /// Bascule du corps entier autour des hanches.
    pitch: f32,
}

impl Joints {
    fn towards(&mut self, to: &Self, f: f32) {
        let ease = |a: &mut f32, b: f32| *a += (b - *a) * f;
        ease(&mut self.hip, to.hip);
        ease(&mut self.lean, to.lean);
        ease(&mut self.twist, to.twist);
        ease(&mut self.roll, to.roll);
        ease(&mut self.nod, to.nod);
        ease(&mut self.look, to.look);
        ease(&mut self.pitch, to.pitch);
        for k in 0..2 {
            ease(&mut self.legs[k], to.legs[k]);
            ease(&mut self.arms[k], to.arms[k]);
            ease(&mut self.outs[k], to.outs[k]);
        }
    }
}

const HIP: f32 = 0.25;
const SHOULDER: Vec3 = vec3(0.125, 0.2, 0.0);
const NECK: f32 = 0.25;
const HAND: Vec3 = vec3(0.012, -0.172, 0.02);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Torso,
    LegR,
    LegL,
    ArmR,
    ArmL,
    Head,
    Eyes,
    EyesShut,
    Smile,
    Sad,
    Talk,
    Hair,
    Beard,
    Hat,
    Scarf,
    Cape,
    Pack,
    Shades,
    Hold,
}

/// Ce qui est posé sur la tête ou dans les mains, et qui change en cours de route.
#[derive(Component, Default, PartialEq, Clone)]
struct Worn {
    hat: Option<&'static str>,
    hold: Option<&'static str>,
    scarf: bool,
    cape: bool,
    pack: bool,
    shades: bool,
    tan: u8,
}

/// La peau, après quelques heures de soleil.
fn tanned(skin: u32, tan: u8) -> u32 {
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
        "horn" | "cowbell" | "lantern" | "trophy" | "shovel" | "sword" | "rocket" | "carrot" => {
            (true, at(0.0, 0.0, 0.0, 0.75).with_rotation(Quat::from_rotation_x(1.2)))
        }
        "hammer" => (true, at(0.0, 0.1, 0.35, 0.62).with_rotation(Quat::from_rotation_x(1.35))),
        "snowball" => (true, at(0.0, -0.02, 0.05, 0.16)),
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
        _ => (false, at(0.0, 0.08, 0.28, 1.0)),
    }
}

fn both_arms(hold: Option<&str>) -> bool {
    hold.is_some_and(|h| !hold_fit(h, 1.0, 1.0).0)
}

pub struct RigPlugin;

impl Plugin for RigPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (dress, accessorize, animate).chain().before(TransformSystems::Propagate));
    }
}

/// Une pièce du corps ; au loin, sa version allégée si elle en a une.
fn wear(c: &mut ChildSpawnerCommands, library: &Library, paints: &Paints, part: Part, model: &str, a: u32, b: u32) {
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
        let (skin, cloth) = (SKIN[l.skin as usize % SKIN.len()], CLOTH[l.cloth as usize % CLOTH.len()]);
        let hair = HAIR[l.hair_color as usize % HAIR.len()];
        let (torso, locks) = (format!("torso{}", l.torso % TORSOS), format!("hair{}", l.hair % HAIRS));
        let mut set = vec![
            (Part::Torso, torso.as_str(), cloth),
            (Part::LegR, "leg", cloth),
            (Part::LegL, "leg", cloth),
            (Part::ArmR, "arm", cloth),
            (Part::ArmL, "arm", cloth),
            (Part::Head, "head", cloth),
            (Part::Eyes, "eyes", cloth),
            (Part::EyesShut, "eyesShut", cloth),
            (Part::Smile, "mouth:smile", cloth),
            (Part::Sad, "mouth:sad", cloth),
            (Part::Talk, "mouth:talk", cloth),
            (Part::Hair, locks.as_str(), hair),
        ];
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

/// Met et retire chapeaux, écharpes et objets tenus.
fn accessorize(
    mut commands: Commands,
    library: Res<Library>,
    paints: Res<Paints>,
    mut all: Query<(Entity, &Figure, &Wears, &mut Worn, &Children)>,
    mut parts: Query<(&Part, &mut MeshTag)>,
) {
    for (who, f, Wears(l), mut worn, children) in &mut all {
        let pack = f.pack && !f.cape && !f.shades;
        let now = Worn { hat: f.hat, hold: f.hold, scarf: f.scarf, cape: f.cape, pack, shades: f.shades, tan: f.tan };
        if *worn == now {
            continue;
        }
        let (skin, cloth) = (tanned(SKIN[l.skin as usize % SKIN.len()], f.tan), CLOTH[l.cloth as usize % CLOTH.len()]);
        for c in children {
            match parts.get_mut(*c) {
                Ok((Part::Hat | Part::Hold | Part::Scarf | Part::Cape | Part::Pack | Part::Shades, _)) => commands.entity(*c).despawn(),
                Ok((_, mut tag)) if worn.tan != now.tan => repaint(&mut tag, skin),
                _ => {}
            }
        }
        let set = [
            now.hat.map(|m| (Part::Hat, m, cloth, skin)),
            now.hold.map(|m| (Part::Hold, m, WHITE, WHITE)),
            now.scarf.then_some((Part::Scarf, "hat:scarf", cloth, skin)),
            now.cape.then_some((Part::Cape, "cape", 0xd8303a, skin)),
            now.pack.then_some((Part::Pack, "pack", cloth, skin)),
            now.shades.then_some((Part::Shades, "sunglasses", cloth, skin)),
        ];
        commands.entity(who).with_children(|c| {
            for (part, model, a, b) in set.into_iter().flatten() {
                wear(c, &library, &paints, part, model, a, b);
            }
        });
        *worn = now;
    }
}

/// Les yeux se ferment un instant, de temps en temps.
pub fn blinks(t: f32, seed: f32) -> bool {
    (t * 0.27 + seed).fract() > 0.968
}

/// La pose voulue à cet instant.
fn aim(f: &Figure, t: f32) -> Joints {
    let s = f.seed;
    let breath = (t * 2.1 + s * 20.0).sin();
    let run = f.pace;
    let swing = f.stride.sin() * 0.85 * run.min(1.1);
    let bob = f.stride.cos().abs();
    let mut j = Joints {
        hip: HIP + bob * 0.04 * run,
        lean: 0.06 * run + 0.12 * (run - 0.7).max(0.0),
        twist: swing * 0.14,
        legs: [swing, -swing],
        arms: [-swing * 0.9, swing * 0.9],
        outs: [0.2 + 0.1 * run; 2],
        nod: breath * 0.015 + f.gaze.y,
        look: f.gaze.x + (t * 0.35 + s * 40.0).sin() * 0.3 * (1.0 - run).max(0.0),
        ..default()
    };
    let wave = |rate: f32| (t * rate + s * 9.0).sin();
    match f.stance {
        Stance::Stand | Stance::Walk => {
            if f.talking {
                // Les mains parlent aussi.
                j.arms = [1.5 + wave(5.3) * 0.55, 0.35 + wave(3.7) * 0.25];
                j.outs = [0.35; 2];
                j.nod += wave(6.0) * 0.05;
            } else if run < 0.05 && (t * 0.09 + s).fract() > 0.94 {
                // De temps en temps, on s'étire.
                j.arms = [2.9; 2];
                j.lean = -0.12;
            }
        }
        Stance::Sneak => {
            j.hip = 0.19 + bob * 0.02 * run;
            j.lean = 0.5;
            j.legs = [swing * 1.2 + 0.35, 0.35 - swing * 1.2];
            j.arms = [1.15 + swing * 0.3, 1.15 - swing * 0.3];
            j.outs = [0.35; 2];
            j.nod -= 0.25;
        }
        Stance::Air => {
            j.legs = [0.75, -0.55];
            j.arms = [2.3, 2.1];
            j.outs = [0.75; 2];
        }
        Stance::Fall => {
            j.legs = [0.35 + wave(9.0) * 0.3, -0.2 - wave(9.0) * 0.3];
            j.arms = [2.5 + wave(17.0) * 0.4, 2.5 - wave(17.0) * 0.4];
            j.outs = [0.9; 2];
            j.lean = 0.16;
        }
        Stance::Climb => {
            j.arms = [2.6, 2.3];
            j.outs = [0.05; 2];
            j.legs = [0.9, 0.2];
            j.lean = 0.2;
        }
        Stance::Swim => {
            let k = t * 5.0 + s * 9.0;
            let on = run.min(0.7) / 0.7;
            j.pitch = 0.95 * on;
            j.lean = 0.0;
            j.arms = [1.9 + k.sin() * 1.1, 1.9 - k.sin() * 1.1];
            j.outs = [0.5 + 0.2 * k.cos(); 2];
            j.legs = [(k * 1.4).sin() * 0.5, -(k * 1.4).sin() * 0.5];
            j.nod -= 0.7 * on;
            j.hip = 0.3 + wave(2.0) * 0.03 + 0.12 * on;
        }
        Stance::Glide => {
            j.arms = [3.05, 3.05];
            j.outs = [-0.1; 2];
            j.legs = [0.35 + wave(4.0) * 0.25, 0.1 - wave(4.0) * 0.25];
            j.lean = 0.15;
            j.nod -= 0.2;
        }
        Stance::Sit => {
            j.hip = 0.17;
            j.legs = [1.35, 1.25];
            j.arms = [0.9, 0.8];
            j.outs = [0.05; 2];
        }
        Stance::Rest => {
            // Sur un siège, les jambes pendent et se balancent.
            j.hip = 0.05;
            j.legs = [1.3 + wave(2.3) * 0.13, 1.3 - wave(2.3) * 0.13];
            j.arms = [0.42, 0.42];
            j.outs = [0.12; 2];
            j.lean = -0.04;
            j.twist = 0.0;
        }
        Stance::Bask => {
            // Le dos à plat ou relevé, les jambes à l'horizontale, les mains sous la nuque.
            j.pitch = f.recline - PI / 2.0;
            j.hip = 0.08;
            j.legs = [f.recline + 0.1, f.recline - 0.02];
            j.arms = [2.75, 2.75];
            j.outs = [0.7; 2];
            j.look *= 0.5;
            j.nod = 0.12 + breath * 0.02;
        }
        Stance::Dig => {
            // On lève, on plante, on retourne la motte par-dessus l'épaule.
            let k = (t - f.was.1) / 0.5;
            let step = world::noise::smooth;
            let (up, down, back) = (step(0.0, 0.32, k), step(0.32, 0.5, k), step(0.6, 1.0, k));
            j.hip = HIP - 0.045 * down + 0.03 * back;
            j.lean = 0.12 - 0.24 * up + 0.72 * down - 0.46 * back;
            j.arms = [0.95 + 0.95 * up - 1.35 * down + 1.0 * back, 0.8 + 0.9 * up - 1.2 * down + 0.9 * back];
            j.outs = [-0.1, -0.38];
            j.twist = -0.15 + 0.55 * back;
            j.legs = [0.42, -0.34];
            j.nod += 0.2 * down;
        }
        Stance::Ride => {
            j.hip = 0.2;
            j.legs = [0.9, 0.9];
            j.arms = [1.2 + wave(8.0) * 0.1, 2.6 + wave(9.0) * 0.35];
            j.outs = [0.1, 0.5];
            j.lean = 0.1;
        }
        Stance::Pedal => {
            // Chaque pied vise sa pédale, qui tourne ; les mains suivent le guidon.
            let (up, on) = (0.085 * f.crank.cos(), 0.085 * f.crank.sin());
            j.hip = 0.02;
            j.legs = [(0.155 + on).atan2(0.29 - up), (0.155 - on).atan2(0.29 + up)];
            j.lean = 0.38;
            j.twist = -f.steer * 0.5;
            j.arms = [2.12; 2];
            j.outs = [0.2; 2];
            j.look = f.gaze.x - f.steer * 0.7;
        }
        Stance::Pillion => {
            // On s'accroche à ce que l'on peut.
            j.hip = 0.02;
            j.legs = [0.8 + wave(2.6) * 0.1, 0.8 - wave(2.6) * 0.1];
            j.lean = 0.12;
            j.twist = 0.0;
            j.arms = [1.5; 2];
            j.outs = [-0.12; 2];
        }
        Stance::Lie => {
            j.pitch = -PI / 2.0;
            j.hip = 0.16;
            j.legs = [0.18, -0.12];
            j.arms = [0.5, 0.2];
            j.look = 0.3;
        }
        Stance::Dizzy => {
            j.pitch = -PI / 2.0;
            j.hip = 0.16;
            j.legs = [0.8 + wave(11.0) * 0.3, 0.6 - wave(11.0) * 0.3];
            j.arms = [2.4; 2];
            j.outs = [1.0; 2];
            j.look = wave(5.0) * 0.6;
        }
        Stance::Fish => {
            j.arms = [1.15 + breath * 0.04, 1.0];
            j.outs = [-0.1; 2];
        }
        Stance::Reel => {
            // Les pieds plantés, tout le corps tire, et la main gauche mouline.
            let crank = t * 15.0;
            j.hip = 0.225;
            j.legs = [0.45, -0.32];
            j.lean = -0.26 + wave(2.7) * 0.07;
            j.arms = [1.2 + wave(2.7) * 0.14, 1.12 + crank.sin() * 0.16];
            j.outs = [-0.1, -0.42 + crank.cos() * 0.1];
            j.nod += 0.12;
        }
        Stance::Wave => {
            j.arms = [2.7, 0.1];
            j.outs = [0.35 + wave(11.0) * 0.4, 0.2];
            j.nod += wave(5.5) * 0.06;
        }
        Stance::Cheer => {
            j.arms = [2.9 + wave(13.0) * 0.25, 2.9 - wave(13.0) * 0.25];
            j.outs = [0.45; 2];
            j.hip += wave(13.0).abs() * 0.09;
            j.nod -= 0.15;
        }
        Stance::Dance => {
            let k = t * 7.2 + s;
            j.hip += k.sin().abs() * 0.06;
            j.twist = (k * 0.5).sin() * 0.6;
            j.roll = k.sin() * 0.16;
            j.arms = [1.6 + k.sin(), 1.6 - k.sin()];
            j.outs = [0.6; 2];
            j.legs = [(k * 0.5).sin() * 0.4, -(k * 0.5).sin() * 0.4];
        }
        Stance::Laugh => {
            j.lean = -0.2 + wave(16.0) * 0.09;
            j.nod -= 0.2;
            j.arms = [0.95; 2];
            j.outs = [-0.45; 2];
        }
        Stance::Point => {
            j.arms = [1.55, 0.2];
            j.outs = [0.0, 0.3];
            j.lean += 0.08;
        }
        Stance::Swing => {
            let beat = (t / 0.95 + s).fract();
            let up = if beat < 0.62 { world::noise::smooth(0.0, 0.55, beat) } else { 1.0 - world::noise::smooth(0.62, 0.74, beat) };
            j.arms = [1.05 + 1.5 * up, 0.7];
            j.outs = [0.12; 2];
            j.lean = 0.34 - 0.42 * up;
            j.legs = [0.22, -0.26];
        }
        Stance::Ring => {
            let k = wave(3.4);
            j.arms = [2.5 + k * 0.4; 2];
            j.outs = [-0.15; 2];
            j.hip += k * 0.04 - 0.03;
            j.lean = 0.12 - k * 0.1;
        }
        Stance::Whistle => {
            j.arms = [2.35, 1.6];
            j.outs = [-0.5, 0.2];
            j.lean = -0.06;
            j.nod -= 0.1;
        }
        Stance::Punch => {
            j.arms = [1.6, -0.5];
            j.outs = [-0.12, 0.35];
            j.twist = 0.55;
            j.lean = 0.24;
            j.legs = [-0.65, 0.6];
            j.hip = 0.225;
        }
        Stance::Throw => {
            j.arms = [3.35, 1.35];
            j.outs = [0.85, 0.3];
            j.twist = -0.5;
            j.lean = -0.2;
            j.legs = [-0.45, 0.6];
            j.hip = 0.235;
        }
        Stance::Held => {
            j.pitch = PI / 2.0;
            j.hip = 0.1;
            j.arms = [2.3 + wave(12.0) * 0.6, 2.3 - wave(14.0) * 0.6];
            j.outs = [0.6; 2];
            j.legs = [wave(13.0) * 0.6, -wave(13.0) * 0.6];
            j.nod = -0.75;
        }
        Stance::Ninja => {
            j.lean = 0.72;
            j.hip = HIP - 0.02 + bob * 0.03;
            j.legs = [swing * 1.35, -swing * 1.35];
            j.arms = [-1.25; 2];
            j.outs = [0.12; 2];
            j.twist = 0.0;
            j.nod -= 0.25;
        }
        Stance::Charge => {
            j.hip = 0.2;
            j.legs = [0.55, -0.5];
            j.twist = -0.75;
            j.arms = [0.75 + breath * 0.05, 1.0];
            j.outs = [0.1, -0.75];
            j.lean = 0.1;
            j.look += 0.7;
        }
        Stance::Seat => {
            j.hip = 0.02;
            j.legs = [1.3, 1.2];
            j.arms = [2.0; 2];
            j.outs = [0.42; 2];
        }
        Stance::Blow => {
            j.arms = [1.9, 1.75];
            j.outs = [-0.42; 2];
            j.lean = -0.12;
            j.nod -= 0.22;
        }
    }
    if both_arms(f.hold) && matches!(f.stance, Stance::Stand | Stance::Walk | Stance::Air | Stance::Fall | Stance::Sneak | Stance::Ninja) {
        j.arms = [1.3 + swing * 0.08, 1.3 - swing * 0.08];
        j.outs = [-0.02; 2];
    } else if f.hold.is_some() && matches!(f.stance, Stance::Stand | Stance::Walk) && !f.talking {
        j.arms[0] = 0.85 + swing * 0.15;
    }
    if f.sad {
        j.nod += 0.22;
    }
    j
}

fn animate(time: Res<Time>, mut all: Query<(&mut Figure, &Children, &Wears)>, mut parts: Query<(&Part, &mut Transform, &mut Visibility)>) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let turned = |x: f32| Quat::from_rotation_x(x);
    for (mut f, children, looks) in &mut all {
        if f.was.0 != f.stance {
            f.was = (f.stance, t);
        }
        let want = aim(&f, t);
        // Le pas reste précis ; tout le reste s'enchaîne en douceur.
        let rate = match f.stance {
            // Sinon les pieds traîneraient derrière les pédales.
            Stance::Pedal if t - f.was.1 > 0.3 => 80.0,
            Stance::Dig => 26.0,
            Stance::Walk if f.pace > 0.3 => 26.0,
            _ => 15.0,
        };
        f.joints.towards(&want, 1.0 - (-rate * dt).exp());
        f.squash *= (-9.0 * dt).exp();
        let j = f.joints;
        let breath = (t * 2.1 + f.seed * 20.0).sin();

        let wide = 1.0 + f.squash * 0.35;
        let base = Transform::from_scale(vec3(wide, 1.0 - f.squash * 0.5, wide) * f.size);
        let pelvis = base * Transform::from_xyz(0.0, j.hip, 0.0).with_rotation(turned(j.pitch) * Quat::from_rotation_z(j.roll));
        let trunk = pelvis * Transform::from_rotation(Quat::from_rotation_y(j.twist) * turned(j.lean));
        let arm = |side: f32, up: f32, out: f32| {
            trunk
                * Transform::from_translation(SHOULDER * vec3(side, 1.0, 1.0))
                    .with_rotation(turned(-up) * Quat::from_rotation_z(out * side))
        };
        let leg = |side: f32, up: f32| pelvis * Transform::from_xyz(0.066 * side, 0.0, 0.0).with_rotation(turned(-up));
        let right = arm(1.0, j.arms[0], j.outs[0]);
        let big = if looks.0.child { 1.16 } else { 1.0 } * f.big_head;
        let head = trunk
            * Transform::from_xyz(0.0, NECK, 0.006)
                .with_rotation(Quat::from_rotation_y(j.look) * turned(j.nod - j.lean * 0.6))
                .with_scale(Vec3::splat(big));

        let shut = matches!(f.stance, Stance::Lie | Stance::Laugh | Stance::Bask) || blinks(t, f.seed);
        let speaking = (f.talking && (t * 15.0 + f.seed * 9.0).sin() > -0.2)
            || matches!(f.stance, Stance::Laugh | Stance::Fall | Stance::Cheer | Stance::Dizzy | Stance::Held | Stance::Throw);
        for c in children {
            let Ok((part, mut at, mut seen)) = parts.get_mut(*c) else { continue };
            let show = match part {
                Part::Eyes => !shut,
                Part::EyesShut => shut,
                Part::Talk => speaking,
                Part::Smile => !speaking && !f.sad,
                Part::Sad => !speaking && f.sad,
                _ => true,
            };
            *at = match part {
                Part::Torso => trunk * Transform::from_scale(vec3(1.0, 1.0 + breath * 0.012, 1.0)),
                Part::LegR => leg(1.0, j.legs[0]),
                Part::LegL => leg(-1.0, j.legs[1]),
                Part::ArmR => right,
                Part::ArmL => arm(-1.0, j.arms[1], j.outs[1]),
                Part::Head
                | Part::Hair
                | Part::Beard
                | Part::Eyes
                | Part::EyesShut
                | Part::Talk
                | Part::Smile
                | Part::Sad
                | Part::Shades => head,
                Part::Hat => head * hat_fit(f.hat.unwrap_or("")),
                Part::Scarf => trunk * Transform::from_xyz(0.0, NECK, 0.0),
                // Il ballotte à chaque pas.
                Part::Pack => trunk * Transform::from_xyz(0.0, (f.stride * 2.0).sin() * 0.008 * f.pace, 0.0),
                Part::Cape => {
                    trunk * Transform::from_xyz(0.0, 0.02, -0.03).with_rotation(turned(0.35 * f.pace + 0.1 * (t * 9.0).sin() * f.pace))
                }
                Part::Hold if f.stance == Stance::Glide => {
                    trunk * Transform::from_xyz(0.0, 0.62, 0.02).with_scale(Vec3::splat(2.9 / f.size))
                }
                Part::Hold => match hold_fit(f.hold.unwrap_or(""), f.size, f.hold_size) {
                    // Bras levé, on brandit la chose à l'endroit.
                    (true, fit) if f.stance == Stance::Cheer => {
                        right * Transform::from_translation(HAND).with_rotation(turned(j.arms[0] - 1.2)) * fit
                    }
                    (true, fit) => right * Transform::from_translation(HAND) * fit,
                    // Une belle prise se montre à bout de bras.
                    (false, fit) if f.stance == Stance::Cheer => {
                        trunk * Transform { translation: Vec3::Y * (0.8 + 0.5 * fit.scale.y * 0.3), ..fit }
                    }
                    (false, fit) => trunk * fit,
                },
            };
            if *part == Part::Hold {
                f.grip = *at;
            }
            seen.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
}
