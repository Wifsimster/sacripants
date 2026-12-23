//! Ce qui flotte : chapeaux, écharpes, capes, sacs et mèches suivent le corps, un peu en retard.

use bevy::prelude::*;
use game::Looks;
use world::noise::smooth;

use crate::look::Paints;
use crate::look::library::Library;
use crate::poses::Motion;
use crate::rig::{CLOTH, Figure, HAIR, HAIRS, SKIN, Wears, hat_fit, wear};

/// Un ressort amorti, sur deux axes. Calculé à rebours : même à deux images par seconde, il ne s'emballe pas.
#[derive(Clone, Copy, Default, Debug)]
struct Spring {
    at: Vec2,
    vel: Vec2,
}

impl Spring {
    /// `stiff` : l'empressement ; `damp` : la mollesse.
    fn pull(&mut self, to: Vec2, stiff: f32, damp: f32, dt: f32) {
        self.vel = (self.vel + (to - self.at) * stiff * dt) / (1.0 + damp * dt + stiff * dt * dt);
        self.at += self.vel * dt;
    }
    /// Une butée : le dos, la nuque, le crâne. On s'y arrête net.
    fn keep(&mut self, lo: Vec2, hi: Vec2) -> Vec2 {
        let kept = self.at.clamp(lo, hi);
        self.vel = Vec2::select(kept.cmpeq(self.at), self.vel, self.vel * -0.2);
        self.at = kept;
        kept
    }
}

/// Ce que l'on porte, pour savoir quand cela change.
#[derive(Clone, Copy, PartialEq, Default)]
struct Attire {
    looks: Option<Looks>,
    hat: Option<&'static str>,
    scarf: bool,
    cape: bool,
    pack: bool,
    shades: bool,
    frost: bool,
}

#[derive(Component, Default)]
pub struct Sway {
    worn: Attire,
    /// Vitesse dans le monde, et rotation par seconde, un peu lissées.
    vel: Vec3,
    spin: f32,
    hat: Spring,
    lift: Spring,
    pack: Spring,
    cape: [Spring; 2],
    /// Les deux pans de l'écharpe, chacun en deux morceaux : devant, puis derrière.
    ends: [[Spring; 2]; 2],
    hair: Spring,
    twist: Spring,
}

/// Une pièce qui n'est pas cousue au corps.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Loose {
    Hat,
    Shades,
    /// Posé sur les épaules : il ne bouge pas.
    Frost,
    Scarf,
    /// Le pan de devant ou de derrière, et son morceau.
    End(usize, usize),
    Pack,
    /// Le volet de la cape, de haut en bas.
    Cape(usize),
    /// Les mèches, de leur côté.
    Lock(f32),
}

/// Le cosmonaute a déjà ses réservoirs sur le dos, et le super-héros sa cape.
const SPACE: u8 = 6;
pub const HERO: u8 = 7;

/// Ce qui remplace les cheveux.
pub fn wig(hat: Option<&str>) -> bool {
    matches!(hat, Some("hat:afro" | "hat:super"))
}

/// Sous un chapeau, un épi, un chignon ou des boucles ne dépassent pas. Sous un bocal ou une perruque, plus rien.
fn tucked(hair: u8, hat: Option<&str>) -> bool {
    match hat {
        None | Some("hat:wreath" | "crown" | "hat:visor" | "hat:bunny" | "hat:halo") => false,
        Some("hat:astro" | "hat:tv") => true,
        Some("hat:daisy") => hair == 3,
        _ => wig(hat) || matches!(hair, 0 | 3 | 4 | 6),
    }
}

/// La cape du super-héros, au repos : de quoi la pendre à un cintre.
pub fn cloak() -> [(&'static str, Vec3); 3] {
    [("cape7", Vec3::ZERO), ("cape7:mid", vec3(0.0, 0.11, CAPE[0])), ("cape7:low", vec3(0.0, -0.02, CAPE[1]))]
}

/// Met et retire tout ce qui flotte.
pub fn dress(
    mut commands: Commands,
    (library, paints): (Res<Library>, Res<Paints>),
    mut all: Query<(Entity, &Figure, &Wears, &mut Sway, Option<&Children>)>,
    loose: Query<&Loose>,
) {
    for (who, f, Wears(l), mut sway, children) in &mut all {
        let hero = l.outfit() == HERO;
        let cape = f.cape || hero;
        let pack = f.pack && !cape && !f.shades && l.outfit() != SPACE;
        let now = Attire { looks: Some(*l), hat: f.hat, scarf: f.scarf, cape, pack, shades: f.shades, frost: f.frost };
        if sway.worn == now {
            continue;
        }
        sway.worn = now;
        for c in children.into_iter().flatten().filter(|c| loose.contains(**c)) {
            commands.entity(*c).despawn();
        }
        let (skin, cloth) = (SKIN[l.skin as usize % SKIN.len()], CLOTH[l.cloth as usize % CLOTH.len()]);
        let hair = HAIR[l.hair_color as usize % HAIR.len()];
        let mut set: Vec<(Loose, &str, u32)> = vec![];
        set.extend(now.hat.map(|m| (Loose::Hat, m, cloth)));
        if now.scarf {
            set.push((Loose::Scarf, "hat:scarf", cloth));
            set.extend([(0, 0), (0, 1), (1, 0), (1, 1)].map(|(a, b)| (Loose::End(a, b), "hat:tail", cloth)));
        }
        if now.cape {
            let cloth = if hero { cloak().map(|c| c.0) } else { ["cape", "cape:mid", "cape:low"] };
            set.extend(cloth.into_iter().enumerate().map(|(k, m)| (Loose::Cape(k), m, 0xd8303a)));
        }
        set.extend(now.pack.then_some((Loose::Pack, "pack", cloth)));
        set.extend(now.shades.then_some((Loose::Shades, "sunglasses", cloth)));
        set.extend(now.frost.then_some((Loose::Frost, "frost", cloth)));
        let style = l.hair % HAIRS;
        let tail = format!("tail{style}");
        if !tucked(style, now.hat) {
            set.push((Loose::Lock(1.0), &tail, hair));
            if style == 7 {
                set.push((Loose::Lock(-1.0), &tail, hair));
            }
        }
        commands.entity(who).with_children(|c| {
            for (part, model, a) in set {
                wear(c, &library, &paints, part, model, a, skin);
            }
        });
    }
}

/// L'élan du corps, dans son propre repère.
struct Push {
    /// Vers l'avant et de côté : 1 à la course.
    ahead: f32,
    aside: f32,
    /// Vers le bas : 1 en pleine chute.
    fall: f32,
    turn: f32,
    /// Une brise, qui va et vient.
    wind: Vec2,
}

impl Sway {
    fn feel(&mut self, m: &Motion, seed: f32, t: f32, dt: f32) -> Push {
        let f = 1.0 - (-18.0 * dt).exp();
        self.vel += (m.vel - self.vel) * f;
        self.spin += (m.turn - self.spin).clamp(-20.0, 20.0) * f;
        let back = Quat::from_rotation_y(-m.yaw);
        let v = back * self.vel;
        let gust = 0.5 + 0.5 * (t * 0.7 + seed * 20.0).sin() * (t * 0.43 + seed * 7.0).sin();
        let breeze = back * vec3(0.86, 0.0, 0.5) * (0.12 + 0.3 * gust * gust);
        Push {
            ahead: (v.z / 6.5).clamp(-1.0, 1.8),
            aside: (v.x / 6.5).clamp(-1.5, 1.5),
            fall: (-v.y / 9.0).clamp(-0.8, 1.6),
            turn: (self.spin * 0.12).clamp(-1.0, 1.0),
            wind: vec2(breeze.x, breeze.z),
        }
    }

    /// Un pas de tous les ressorts. `hang` et `nod` : de combien le tronc et la tête penchent vers l'avant.
    fn swing(&mut self, f: &Figure, style: u8, p: &Push, hang: f32, nod: f32, t: f32, dt: f32) {
        let s = f.seed * 30.0;
        let flap = |rate: f32, late: f32| (t * rate + s - late).sin();
        let fast = p.ahead.abs().max(p.fall.abs()).min(1.2);
        // Couché ou à la nage, tout se pose sur le dos.
        let free = 1.0 - smooth(0.9, 1.3, hang.abs());

        // Un chapeau se soulève quand on tombe, et retombe en place.
        let snug = match f.hat {
            Some("hat:hood" | "hat:astro" | "hat:tv" | "hat:afro" | "hat:super") => 0.0,
            Some("hat:cap" | "hat:helmet" | "bucket" | "pumpkin" | "hat:visor" | "hat:bunny" | "hat:propeller" | "hat:viking") => 0.4,
            _ => 1.0,
        };
        self.lift.pull(vec2((p.fall - 0.12).max(0.0) * 0.1, 0.0) * snug, 160.0, 13.0, dt);
        let up = self.lift.keep(Vec2::ZERO, Vec2::splat(0.12)).x;
        let most = Vec2::splat(0.075 + up * 2.0);
        let tip = vec2(-p.ahead * 0.06 - up * 1.4, p.turn * 0.12 + p.aside * 0.05) + p.wind * 0.02;
        self.hat.pull(tip * snug, 190.0, 11.0, dt);
        self.hat.keep(-most, most);

        // Le sac bat contre le dos.
        let step = vec2((f.stride * 2.0).sin() * 0.016 * f.pace + p.fall * 0.035, f.stride.sin() * 0.07 * f.pace + p.turn * 0.16);
        self.pack.pull(step, 240.0, 14.0, dt);
        self.pack.keep(vec2(-0.02, -0.16), vec2(0.04, 0.16));

        // La cape : le haut suit le vent de la course, le bas suit le haut.
        let calm = (0.1 - hang * 0.7).max(0.04);
        let out = free * (calm + p.ahead.max(-0.1) * 0.8 + p.fall.max(0.0) * 1.0 + (-p.wind.y).max(0.0) * 0.5);
        self.cape[0].pull(vec2(out + flap(8.0, 0.0) * 0.07 * fast, p.turn * -0.25 - p.aside * 0.2 + p.wind.x * 0.2), 70.0, 9.0, dt);
        let top = self.cape[0].keep(vec2(0.0, -0.35), vec2(1.5, 0.35));
        let low = vec2(-top.x * 0.3 + p.ahead.max(0.0) * 0.12 + flap(8.0, 1.3) * (0.05 + 0.2 * fast), top.y * 0.6 + flap(5.0, 0.7) * 0.06);
        self.cape[1].pull(low, 90.0, 8.0, dt);
        self.cape[1].keep(vec2(-top.x - 0.02, -0.3), vec2(0.9, 0.3));

        // L'écharpe : un pan sur la poitrine, l'autre par-dessus l'épaule, au-dessus de ce qu'on a dans le dos.
        let rest = if self.worn.pack || self.worn.looks.is_some_and(|l| l.outfit() == SPACE) {
            1.32
        } else if self.worn.cape {
            1.0
        } else {
            0.12
        };
        for (k, end) in self.ends.iter_mut().enumerate() {
            let front = k == 0;
            let blown = if front { -p.ahead * 0.5 + p.wind.y } else { p.ahead * 1.25 - p.wind.y * 0.6 };
            let lean = if front { hang * 0.8 } else { -hang * 0.8 };
            let out = (lean.clamp(-0.6, 0.9) + blown + p.fall.max(0.0) * 1.6).max(0.05) + flap(9.0, k as f32) * 0.1 * fast;
            let side = -p.aside * 0.4 - p.turn * 0.5 + p.wind.x * 0.5 + flap(6.0, 2.0) * 0.12 * (0.3 + fast);
            end[0].pull(vec2(out * free, side), 85.0, 7.5, dt);
            let least = if front { 0.0 } else { rest };
            let top = end[0].keep(vec2(least, -0.7), vec2(1.9, 0.7));
            // Le bout pend, ou claque au vent.
            let droop = -top.x * (0.75 - 0.6 * fast.min(1.0)) + flap(11.0, 1.4) * 0.32 * fast;
            end[1].pull(vec2(droop, top.y * 0.3 + flap(7.0, 2.4) * 0.1), 110.0, 7.0, dt);
            end[1].keep(vec2(if front { -top.x } else { -top.x + least * 0.35 }, -0.5), vec2(1.0, 0.5));
        }

        // Les mèches pendent droit, même quand la tête penche ; celles du dessus font l'inverse.
        let drop = (-(nod + hang * 0.6)).clamp(-0.5, 0.9);
        let k = if style == 3 { 0.14 } else { 0.05 };
        let (aim, stiff, damp, lo, hi) = match style {
            0 => (vec2(-p.ahead * 0.5 + p.fall * 0.5, p.turn * 0.4 + p.wind.x * 0.4), 260.0, 9.0, vec2(-0.6, -0.4), vec2(0.5, 0.4)),
            3 | 4 | 6 => (vec2(-p.ahead * 0.12 + p.fall * 0.14, p.turn * 0.14), 320.0, 11.0, Vec2::splat(-k), Vec2::splat(k)),
            1 => (vec2(p.ahead * 0.08 + drop * 0.1, -p.aside * 0.06), 170.0, 10.0, vec2(-0.05, -0.08), vec2(0.13, 0.08)),
            5 => (
                vec2(drop * 0.7 + p.ahead * 0.35 + p.fall * 0.6, -p.aside * 0.2 - p.turn * 0.2),
                95.0,
                8.0,
                vec2(-0.04, -0.22),
                vec2(0.95, 0.22),
            ),
            7 => (
                vec2(drop * 0.8 + p.ahead * 0.55 - p.fall * 0.3, p.turn * 0.4 + p.aside * 0.3),
                120.0,
                7.5,
                vec2(-0.5, -0.5),
                vec2(1.1, 0.5),
            ),
            _ => {
                (vec2(drop + p.ahead * 0.55 + p.fall * 0.9, -p.aside * 0.4 - p.turn * 0.45), 105.0, 6.5, vec2(-0.12, -0.5), vec2(1.35, 0.5))
            }
        };
        // Chaque foulée les fait rebondir.
        let bob =
            vec2(((f.stride * 2.0).cos() * 0.1 * f.pace - p.wind.y * 0.2) * hi.x.min(1.0), flap(1.3, 0.0) * 0.12 * p.wind.length() * hi.y);
        self.hair.pull(aim + bob, stiff, damp, dt);
        self.hair.keep(lo, hi);
        self.twist.pull(vec2(-p.turn * 0.3, 0.0), 120.0, 9.0, dt);
        self.twist.keep(Vec2::splat(-0.2), Vec2::splat(0.2));
    }

    /// La place d'une pièce, dans le repère du personnage.
    fn place(&self, f: &Figure, style: u8, part: Loose) -> Transform {
        let hung = |x: f32, y: f32, z: f32, a: Vec2| {
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_x(a.x) * Quat::from_rotation_z(a.y))
        };
        /// Le bas de la nuque, dans le repère du tronc.
        const NAPE: f32 = 0.25;
        match part {
            Loose::Shades => f.head,
            Loose::Hat => {
                let tilt = Quat::from_rotation_x(self.hat.at.x) * Quat::from_rotation_z(self.hat.at.y);
                let crown = Vec3::Y * 0.3;
                f.head
                    * Transform::from_translation(crown + Vec3::Y * self.lift.at.x - tilt * crown).with_rotation(tilt)
                    * hat_fit(f.hat.unwrap_or(""))
            }
            Loose::Frost => f.trunk * Transform::from_xyz(0.0, NAPE - 0.17, 0.0),
            Loose::Scarf => f.trunk * Transform::from_xyz(0.0, NAPE, 0.0),
            Loose::End(k, piece) => {
                let [a, b] = [self.ends[k][0].at, self.ends[k][1].at];
                // Devant, s'écarter du corps se fait dans l'autre sens.
                let (root, way) =
                    if k == 0 { (vec3(0.05, NAPE + 0.004, 0.142), vec2(-1.0, 1.0)) } else { (vec3(-0.055, NAPE + 0.045, -0.1), Vec2::ONE) };
                let top = f.trunk * hung(root.x, root.y, root.z, a * way);
                if piece == 0 { top } else { top * hung(0.0, -0.084, 0.0, b * way) }
            }
            Loose::Pack => {
                let (mid, roll) = (vec3(0.0, 0.2, -0.1), Quat::from_rotation_z(self.pack.at.y));
                f.trunk * Transform::from_translation(mid + Vec3::Y * self.pack.at.x - roll * mid).with_rotation(roll)
            }
            Loose::Cape(0) => f.trunk,
            Loose::Cape(k) => {
                let mid = f.trunk * hung(0.0, 0.11, CAPE[0], self.cape[0].at);
                if k == 1 { mid } else { mid * hung(0.0, -0.13, CAPE[1] - CAPE[0], self.cape[1].at) }
            }
            Loose::Lock(s) => {
                let root = match style {
                    0 => vec3(0.0, 0.4, 0.0),
                    1 => vec3(0.0, 0.33, -0.01),
                    2 => vec3(0.0, 0.33, -0.21),
                    3 => vec3(0.0, 0.39, -0.065),
                    4 | 6 => vec3(0.0, 0.33, 0.0),
                    5 => vec3(0.0, 0.3, -0.12),
                    _ => vec3(0.225 * s, 0.155, 0.03),
                };
                let a = self.hair.at;
                // Une natte s'écarte de la joue, jamais ne la traverse.
                let a = if style == 7 { vec2(a.x, 0.1 * s + if a.y * s > 0.0 { a.y } else { a.y * 0.15 }) } else { a };
                let twist = if matches!(style, 1 | 5) { self.twist.at.x } else { 0.0 };
                f.head * Transform::from_translation(root).with_rotation(Quat::from_rotation_y(twist)) * hung(0.0, 0.0, 0.0, a)
            }
        }
    }
}

/// La profondeur des deux charnières de la cape. Même courbe que dans `tools/models/extra.ts`.
const CAPE: [f32; 2] = [-0.1648, -0.2043];

/// Une image de plus : l'élan, les ressorts, puis chaque pièce à sa place.
pub fn swing(
    time: Res<Time>,
    mut all: Query<(&Figure, &Wears, &mut Sway, &Transform, &Children)>,
    mut parts: Query<(&Loose, &mut Transform), Without<Sway>>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().min(0.1));
    for (f, Wears(l), mut sway, at, children) in &mut all {
        let style = l.hair % HAIRS;
        if dt > 0.0 {
            let m = f.memory.motion;
            let p = sway.feel(&m, f.seed, t, dt);
            // Vers l'avant, vers l'arrière : l'angle que fait une pièce avec l'aplomb.
            let lean = |q: Quat| {
                let up = Quat::from_rotation_y(-m.yaw) * at.rotation * q * Vec3::Y;
                up.z.atan2(up.y)
            };
            let hang = lean(f.trunk.rotation);
            sway.swing(f, style, &p, hang, lean(f.head.rotation) - hang, t, dt);
        }
        for c in children {
            if let Ok((part, mut at)) = parts.get_mut(*c) {
                *at = sway.place(f, style, *part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_never_run_away() {
        for (dt, stiff, damp) in [(0.05, 320.0, 6.5), (0.05, 70.0, 9.0), (0.5, 260.0, 0.0), (1.0 / 240.0, 105.0, 6.5)] {
            let mut s = Spring::default();
            let mut most = 0.0_f32;
            for k in 0..2000 {
                // On le secoue dix secondes, puis on le laisse tranquille.
                let to = if k < 1000 { vec2((k as f32 * 0.7).sin(), if k % 40 < 20 { 1.0 } else { -1.0 }) } else { vec2(0.3, -0.2) };
                s.pull(to, stiff, damp, dt);
                most = most.max(s.at.length());
            }
            assert!(most.is_finite() && most < 4.0, "{dt} : {most}");
            assert!(damp == 0.0 && dt < 0.4 || s.at.distance(vec2(0.3, -0.2)) < 0.05, "{dt} {stiff} : {:?}", s.at);
        }
    }

    #[test]
    fn stops_hold() {
        let mut s = Spring::default();
        for _ in 0..200 {
            s.pull(vec2(-3.0, 5.0), 100.0, 5.0, 0.05);
            let at = s.keep(vec2(0.0, -0.5), vec2(1.0, 0.5));
            assert!(at.x >= 0.0 && at.y <= 0.5);
        }
    }

    #[test]
    fn a_wild_day_leaves_everything_in_place() {
        let mut f = Figure::new(true, 0.4);
        (f.trunk, f.head) = (Transform::from_xyz(0.0, 0.3, 0.0), Transform::from_xyz(0.0, 0.55, 0.0));
        for (style, pack, cape) in
            [(0, true, false), (1, false, true), (2, false, false), (3, true, false), (5, true, false), (7, false, true)]
        {
            for dt in [0.05, 1.0 / 60.0] {
                let mut sway = Sway { worn: Attire { pack, cape, ..default() }, ..default() };
                let mut yaw = 0.0_f32;
                for k in 0..1200 {
                    // Course, demi-tours et chutes.
                    let t = k as f32 * dt;
                    let turn = (t * 1.9).sin() * 9.0;
                    yaw += turn * dt;
                    let vel = Quat::from_rotation_y(yaw) * vec3(0.0, (t * 3.0).sin() * 14.0, 9.0);
                    (f.pace, f.stride) = (1.2, t * 9.0);
                    let p = sway.feel(&Motion { yaw, vel, turn }, 0.4, t, dt);
                    sway.swing(&f, style, &p, 0.2, -0.1, t, dt);
                    let parts = [
                        Loose::Hat,
                        Loose::Scarf,
                        Loose::End(0, 1),
                        Loose::End(1, 1),
                        Loose::Pack,
                        Loose::Cape(2),
                        Loose::Lock(1.0),
                        Loose::Lock(-1.0),
                    ];
                    for part in parts {
                        let place = sway.place(&f, style, part);
                        assert!(place.is_finite(), "{part:?}");
                        assert!(place.translation.length() < 1.2, "{part:?} à {}", place.translation);
                    }
                    // Le chapeau ne s'enfonce pas, la cape ne passe pas devant.
                    assert!(sway.lift.at.x >= 0.0 && sway.cape[0].at.x >= 0.0);
                    assert!(sway.cape[0].at.x + sway.cape[1].at.x >= -0.03);
                }
            }
        }
    }
}
