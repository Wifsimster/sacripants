//! Les poses : où sont les hanches, le buste, les mains et les pieds, à chaque instant.
//!
//! On les écrit debout, les pieds sur y = 0 et le visage vers +z, en corps d'adulte. Le membre 0 est du côté +x,
//! le membre 1 du côté -x ; un `x` donné pour un membre s'éloigne toujours du corps.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game::Stance;
use world::noise::{mix, smooth};
use world::phys::AFLOAT;

use crate::limbs::{ANKLE, ARM, Gait, LEG, Tread, bones, reach};
use crate::rig::Figure;

/// L'écart des hanches, puis la place des épaules et du cou au-dessus d'elles.
const WIDE: f32 = 0.066;
const SHOULDER: Vec3 = vec3(0.128, 0.2, 0.0);
pub const NECK: f32 = 0.25;
/// Où l'on tient les choses, depuis le coude.
pub const HAND: Vec3 = vec3(0.0, -0.092, 0.02);

/// Une pose entière. On passe de l'une à l'autre avec `towards`.
#[derive(Clone, Copy)]
pub struct Joints {
    pub hip: Vec3,
    /// Le bassin : penché en avant, tourné vers +x, penché vers -x.
    pub pelvis: Vec3,
    /// Le buste, par rapport au bassin.
    pub chest: Vec3,
    pub nod: f32,
    pub look: f32,
    pub tilt: f32,
    /// Bascule du corps entier autour des hanches : couché, à la nage.
    pub pitch: f32,
    pub feet: [Tread; 2],
    /// Le genou et la pointe du pied, ouverts vers l'extérieur.
    pub knees: [f32; 2],
    pub arms: [Quat; 2],
    pub elbows: [f32; 2],
    /// Des bras aussi courts s'allongent un peu pour attraper ce qui est loin.
    pub long: [f32; 2],
    /// Et de combien les jambes en ont le droit : une pédale en bas, c'est loin.
    pub stretch: f32,
}

impl Default for Joints {
    fn default() -> Self {
        Self {
            hip: vec3(0.0, 0.238, 0.0),
            pelvis: Vec3::ZERO,
            chest: Vec3::ZERO,
            nod: 0.0,
            look: 0.0,
            tilt: 0.0,
            pitch: 0.0,
            feet: [0, 1].map(|k| Tread::on(0.07 * side(k), 0.0, 0.0)),
            knees: [0.2; 2],
            arms: [Quat::IDENTITY; 2],
            elbows: [0.0; 2],
            long: [1.0; 2],
            stretch: 1.0,
        }
    }
}

fn side(k: usize) -> f32 {
    if k == 0 { 1.0 } else { -1.0 }
}

/// Penché en avant, tourné vers +x, penché vers -x.
fn tilt(v: Vec3) -> Quat {
    Quat::from_rotation_y(v.y) * Quat::from_rotation_x(v.x) * Quat::from_rotation_z(v.z)
}

impl Joints {
    /// Le chemin vers une autre pose. Au-delà de 1, on dépasse un peu avant de revenir.
    fn towards(&self, to: &Self, f: f32) -> Self {
        Self {
            hip: self.hip.lerp(to.hip, f),
            pelvis: self.pelvis.lerp(to.pelvis, f),
            chest: self.chest.lerp(to.chest, f),
            nod: mix(self.nod, to.nod, f),
            look: mix(self.look, to.look, f),
            tilt: mix(self.tilt, to.tilt, f),
            pitch: mix(self.pitch, to.pitch, f),
            feet: [0, 1].map(|k| Tread { at: self.feet[k].at.lerp(to.feet[k].at, f), tip: mix(self.feet[k].tip, to.feet[k].tip, f) }),
            knees: [0, 1].map(|k| mix(self.knees[k], to.knees[k], f)),
            arms: [0, 1].map(|k| self.arms[k].lerp(to.arms[k], f)),
            elbows: [0, 1].map(|k| mix(self.elbows[k], to.elbows[k], f)),
            long: [0, 1].map(|k| mix(self.long[k], to.long[k], f)),
            stretch: mix(self.stretch, to.stretch, f),
        }
    }

    /// Le bassin, dans le repère du corps.
    pub fn hips(&self) -> Transform {
        Transform::from_translation(self.hip).with_rotation(tilt(self.pelvis))
    }
    /// Le buste. Penché, il s'avance un peu : sans quoi les cuisses passeraient à travers l'habit.
    pub fn trunk(&self) -> Transform {
        let lean = self.pelvis.x + self.chest.x;
        self.hips() * Transform::from_xyz(0.0, 0.0, lean.abs() * 0.08).with_rotation(tilt(self.chest))
    }

    /// Un bras par ses angles : levé devant, écarté, l'avant-bras rentré vers l'intérieur, le coude plié.
    fn arm(&mut self, k: usize, up: f32, out: f32, inward: f32, bend: f32) {
        self.arms[k] = Quat::from_rotation_x(-up) * Quat::from_rotation_z(out * side(k)) * Quat::from_rotation_y(-inward * side(k));
        (self.elbows[k], self.long[k]) = (-bend, 1.0);
    }
    fn both(&mut self, up: f32, out: f32, inward: f32, bend: f32) {
        self.arm(0, up, out, inward, bend);
        self.arm(1, up, out, inward, bend);
    }
    /// La main va là, dans le repère du buste ; le coude pointe par là.
    pub fn hand(&mut self, k: usize, at: Vec3, elbow: Vec3) {
        self.stretched(k, at, elbow, 1.3);
    }
    fn stretched(&mut self, k: usize, at: Vec3, elbow: Vec3, most: f32) {
        let (s, to) = (vec3(side(k), 1.0, 1.0), at - SHOULDER);
        self.long[k] = (to.length() / (ARM[0] + ARM[1]) * 1.02).clamp(1.0, most);
        (self.arms[k], self.elbows[k]) = reach(to * s, ARM.map(|l| l * self.long[k]), -elbow * s, -1.0);
    }
    fn hands(&mut self, at: Vec3, elbow: Vec3) {
        self.hand(0, at, elbow);
        self.hand(1, at, elbow);
    }
    /// La main serre ce point du corps, quoi que fasse le buste. À appeler une fois celui-ci en place.
    fn clasp(&mut self, k: usize, at: Vec3, elbow: Vec3, most: f32) {
        let trunk = self.trunk();
        let at = trunk.rotation.inverse() * (at - trunk.translation);
        self.stretched(k, at * vec3(side(k), 1.0, 1.0), elbow, most);
    }
    /// La main droite tient un outil, l'avant-bras levé de `total` : c'est lui qui donne son angle à l'objet.
    fn grip(&mut self, total: f32, bend: f32, out: f32, inward: f32) {
        self.arm(0, total - bend, out, inward, bend);
    }
    /// L'autre main rejoint l'outil, là où se trouve `at` sur son modèle, incliné de `lean` dans la main.
    fn second(&mut self, at: Vec3, lean: f32, elbow: Vec3) {
        let [_, fore] = self.sleeve(Transform::IDENTITY, 0);
        let at = fore * (HAND * vec3(1.0, self.long[0], 1.0) + Quat::from_rotation_x(lean) * at);
        self.hand(1, at * vec3(-1.0, 1.0, 1.0), elbow);
    }
    /// La cheville va là, debout devant soi ; `tip` lève le talon, ou la pointe s'il est négatif.
    pub fn foot(&mut self, k: usize, at: Vec3, tip: f32) {
        self.feet[k] = Tread { at: at * vec3(side(k), 1.0, 1.0), tip };
    }
    /// Le pied par terre, à plat ou basculé sur la pointe ou le talon.
    fn stand(&mut self, k: usize, x: f32, z: f32, tip: f32) {
        self.feet[k] = Tread::on(x * side(k), z, tip);
    }

    /// Le bras, puis l'avant-bras avec sa main.
    pub fn sleeve(&self, trunk: Transform, k: usize) -> [Transform; 2] {
        bones(
            trunk * Transform::from_translation(SHOULDER * vec3(side(k), 1.0, 1.0)),
            (self.arms[k], self.elbows[k]),
            ARM[0] * self.long[k],
        )
    }
    /// La cuisse, le tibia et le pied. `body` a les pieds au sol, `pelvis` s'y rapporte.
    pub fn stem(&self, body: Transform, pelvis: Transform, k: usize) -> [Transform; 3] {
        let hip = pelvis * vec3(WIDE * side(k), 0.0, 0.0);
        let to = self.feet[k].at - hip;
        // Le genou suit la jambe : devant quand elle pend, en l'air quand elle est à l'horizontale.
        let open = Quat::from_rotation_y(self.knees[k] * side(k));
        let front = Quat::from_rotation_arc(Vec3::NEG_Y, to.try_normalize().unwrap_or(Vec3::NEG_Y)) * open * Vec3::Z;
        let long = (to.length() / (LEG[0] + LEG[1]) * 1.01).clamp(1.0, self.stretch.max(1.0));
        let [thigh, shin] = bones(body * Transform::from_translation(hip), reach(to, LEG.map(|l| l * long), front, 1.0), LEG[0] * long);
        let ankle = shin * vec3(0.0, -LEG[1] * long, 0.0);
        let foot =
            Transform { translation: ankle, rotation: body.rotation * open * Quat::from_rotation_x(self.feet[k].tip), scale: body.scale };
        let tall = Transform::from_scale(vec3(1.0, long, 1.0));
        [thigh * tall, shin * tall, foot]
    }
}

/// Ce que le corps a fait depuis l'image d'avant : son cap, sa vitesse dans le monde, et celle à laquelle il tourne.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub yaw: f32,
    pub vel: Vec3,
    pub turn: f32,
}

/// Ce que le corps retient d'une image à l'autre.
#[derive(Clone, Copy)]
pub struct Memory {
    pub shown: Joints,
    /// La pose qui s'efface, ce que l'on fait à la place, et depuis quand.
    from: Joints,
    key: Option<(Stance, bool, u8)>,
    cut: f32,
    /// Depuis quand on tient cette pose, et ce que l'on faisait avant.
    began: f32,
    before: Stance,
    /// La dernière réception : quand, et avec quelle force.
    landed: (f32, f32),
    pub motion: Motion,
    last: Option<Vec3>,
    /// Au plus vite que l'on soit tombé depuis que l'on a quitté le sol.
    fell: f32,
    /// La vitesse dans son propre repère, et la même en retard : l'écart penche le corps.
    vel: Vec3,
    late: f32,
    spin: f32,
    /// De combien le corps pique du nez, et à quelle vitesse cela change : sur une balançoire, on pousse avec.
    dip: f32,
    rock: f32,
    /// De combien on penche avec sa monture, vers -x.
    roll: f32,
    /// La pente sous les pieds, sans à-coups.
    pub hill: Vec2,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            shown: Joints::default(),
            from: Joints::default(),
            key: None,
            cut: -9.0,
            began: -9.0,
            before: Stance::Stand,
            landed: (-9.0, 0.0),
            motion: Motion::default(),
            last: None,
            fell: 0.0,
            vel: Vec3::ZERO,
            late: 0.0,
            spin: 0.0,
            dip: 0.0,
            rock: 0.0,
            roll: 0.0,
            hill: Vec2::ZERO,
        }
    }
}

/// Raideur et amortissement du passage vers une pose : sec pour un geste, souple pour s'asseoir.
fn spring(to: Stance, before: Stance) -> (f32, f32) {
    match to {
        Stance::Punch => (46.0, 0.85),
        Stance::Throw | Stance::Dig => (30.0, 0.85),
        Stance::Climb => (28.0, 0.95),
        Stance::Air | Stance::Dizzy => (20.0, 0.6),
        Stance::Fish | Stance::Reel => (15.0, 0.5),
        Stance::Wave | Stance::Cheer | Stance::Laugh | Stance::Point | Stance::Whistle | Stance::Blow => (17.0, 0.62),
        Stance::Sit | Stance::Rest | Stance::Bask | Stance::Lie | Stance::Seat => (11.0, 0.75),
        Stance::Swim | Stance::Fall | Stance::Held | Stance::Glide | Stance::Pillion => (12.0, 0.8),
        // Après un geste vif, les bras reviennent en se balançant un peu.
        _ if matches!(before, Stance::Punch | Stance::Throw | Stance::Dig | Stance::Cheer | Stance::Fish) => (15.0, 0.55),
        _ => (17.0, 0.9),
    }
}

/// Un ressort lâché à 0 et qui se pose à 1.
fn settle(t: f32, (rate, damp): (f32, f32)) -> f32 {
    let w = (1.0 - damp * damp).sqrt();
    let x = rate * t.max(0.0);
    1.0 - (-damp * x).exp() * ((w * x).cos() + damp / w * (w * x).sin())
}

/// Rien sous les pieds, et rien pour se retenir.
fn aloft(s: Stance) -> bool {
    matches!(s, Stance::Air | Stance::Fall | Stance::Glide)
}

impl Memory {
    /// La pose à montrer maintenant. `both` : ce que l'on porte prend les deux bras. `hill` : la pente du sol.
    pub fn pose(&mut self, f: &Figure, both: bool, at: &Transform, hill: Vec2, t: f32, dt: f32) -> Joints {
        self.feel(at, dt);
        self.hill += (hill - self.hill) * (1.0 - (-14.0 * dt).exp());
        let calm = if f.stance == Stance::Stand { Stance::Walk } else { f.stance };
        let key = (calm, f.talking && calm == Stance::Walk, if both { 2 } else { f.hold.is_some() as u8 });
        if self.key != Some(key) {
            let was = self.key.map(|k| k.0);
            if was != Some(calm) {
                let was = was.unwrap_or(calm);
                if aloft(was) && !aloft(calm) && !matches!(calm, Stance::Swim | Stance::Climb) {
                    // Les pieds touchent tout de suite ; c'est le reste du corps qui amortit.
                    self.landed = (t, smooth(3.0, 19.0, self.fell));
                    self.shown.feet = self.shown.feet.map(|q| Tread::on(q.at.x, q.at.z, 0.0));
                }
                if !(aloft(was) && aloft(calm)) {
                    self.began = t;
                }
                self.before = was;
            }
            // La toute première pose ne vient de nulle part.
            self.cut = if self.key.is_some() { t } else { t - 9.0 };
            (self.key, self.from) = (Some(key), self.shown);
        }
        self.fell = if aloft(calm) { self.fell.max(-self.vel.y) } else { 0.0 };
        let want = aim(f, self, both, t);
        let spent = t - self.cut;
        self.shown = if spent > 1.2 { want } else { self.from.towards(&want, settle(spent, spring(calm, self.before))) };
        self.shown
    }

    /// D'où l'on vient, où l'on va : le corps le sent passer.
    fn feel(&mut self, at: &Transform, dt: f32) {
        let ahead = at.rotation * Vec3::Z;
        let yaw = ahead.x.atan2(ahead.z);
        let was = std::mem::replace(&mut self.motion.yaw, yaw);
        let Some(from) = self.last.replace(at.translation).filter(|_| dt > 1e-4) else { return };
        let vel = (at.translation - from) / dt;
        // Un anneau franchi n'est pas un coup de vent.
        let vel = if vel.length() < 60.0 { vel } else { Vec3::ZERO };
        let turn = ((yaw - was + PI).rem_euclid(TAU) - PI) / dt;
        self.motion = Motion { yaw, vel, turn };
        let go = Quat::from_rotation_y(-yaw) * vel;
        let soft = |rate: f32| 1.0 - (-rate * dt).exp();
        self.vel += (go - self.vel) * soft(14.0);
        self.late += (self.vel.z - self.late) * soft(5.0);
        self.spin += (turn.clamp(-9.0, 9.0) - self.spin) * soft(7.0);
        self.rock += (((ahead.y - self.dip) / dt).clamp(-3.0, 3.0) - self.rock) * soft(9.0);
        self.dip = ahead.y;
        self.roll = (at.rotation * Vec3::X).y.asin();
    }

    /// L'allure vers l'avant, et ce qu'elle vient de gagner : de quoi lire un effort ou un coup de frein.
    pub fn speed(&self) -> f32 {
        self.vel.z
    }
    pub fn haste(&self) -> f32 {
        self.vel.z - self.late
    }

    /// De combien on se penche vers l'intérieur d'un virage. En selle, l'engin s'en charge.
    pub fn bank(&self) -> f32 {
        if matches!(self.key, Some((Stance::Pedal | Stance::Pillion | Stance::Drive, ..))) {
            return 0.0;
        }
        -(self.spin * self.vel.z.max(0.0) * 0.012).clamp(-0.26, 0.26)
    }
}

/// Monte de 0 à 1, tient, puis redescend.
fn bump(rise: f32, hold: f32, fall: f32, t: f32) -> f32 {
    smooth(0.0, rise, t) * (1.0 - smooth(rise + hold, rise + hold + fall, t))
}

/// Un nombre au hasard entre 0 et 1, toujours le même pour les mêmes questions.
fn chance(a: f32, b: f32) -> f32 {
    ((a * 12.9898 + b * 78.233).sin() * 43758.547).rem_euclid(1.0)
}

/// Où pointent les coudes : vers le bas, derrière, ou sur le côté.
const DOWN: Vec3 = vec3(0.35, -1.0, -0.5);
const BACK: Vec3 = vec3(0.5, -0.4, -1.0);
const OUT: Vec3 = vec3(1.0, -0.25, -0.35);
/// Le poing sur la hanche.
const HAUNCH: Vec3 = vec3(0.15, 0.035, 0.05);
/// Comment `hold_fit` incline une canne ou un outil dans la main.
const ROD: f32 = 1.85;
const TOOL: f32 = 1.2;

/// Debout : le poids passe d'une jambe à l'autre, et l'on respire.
fn rest(f: &Figure, t: f32) -> Joints {
    let s = f.seed;
    let breath = (t * 2.1 + s * 20.0).sin();
    let x = t / 5.3 + s * 7.0;
    let load = |n: f32| (0.55 + 0.45 * chance(n, s)) * if n.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
    let w = mix(load(x.floor() - 1.0), load(x.floor()), smooth(0.0, 0.2, x.fract()));
    let mut j = Joints {
        hip: vec3(0.02 * w, 0.236 + 0.002 * breath - 0.004 * w.abs(), 0.0),
        pelvis: vec3(0.0, 0.07 * w, 0.07 * w),
        chest: vec3(0.012 * breath, -0.05 * w, -0.09 * w),
        ..default()
    };
    j.stand(0, 0.072, 0.012, 0.0);
    j.stand(1, 0.072, -0.008, 0.0);
    j.both(0.06 + 0.02 * breath, 0.17 + 0.015 * breath, 0.3, 0.32);
    j
}

/// De temps en temps, une petite manie. Chacun a la sienne, à son heure.
fn fidget(rest: Joints, f: &Figure, t: f32) -> Joints {
    const EVERY: f32 = 9.0;
    let x = t / EVERY + f.seed * 13.7;
    let (n, u) = (x.floor(), x.fract() * EVERY);
    let on = bump(0.35, 1.7, 0.45, u);
    if on <= 0.0 {
        return rest;
    }
    let mut j = rest;
    let (free, pick) = (f.hold.is_none(), (chance(n, f.seed + 0.31) * 7.0) as u32);
    // Les mains prises, il reste les pieds.
    match if free { pick } else { pick % 2 } {
        0 => {
            // Le pied bat la mesure.
            j.stand(1, 0.085, 0.03, -0.42 * (u * 9.0).sin().max(0.0));
            j.hip.x += 0.016;
            if free {
                j.hands(HAUNCH, OUT);
            }
        }
        1 => {
            // Sur la pointe, sur les talons.
            let k = (u * 3.4).sin();
            for i in 0..2 {
                j.stand(i, 0.07, 0.0, if k > 0.0 { 0.45 } else { 0.3 } * k);
            }
            j.hip += vec3(0.0, 0.02 * k.max(0.0), 0.02 * k);
            j.chest.x += 0.07 * k;
            if free {
                j.hands(vec3(0.05, 0.03, -0.14), vec3(1.0, 0.0, -0.4));
            }
        }
        2 => {
            // On se gratte la joue.
            j.hand(0, vec3(0.215, 0.315 + 0.012 * (u * 17.0).sin(), 0.085), vec3(1.0, -0.8, 0.0));
            j.tilt -= 0.16;
            j.nod += 0.06;
        }
        3 => {
            // Tiens, ma main.
            j.hand(0, vec3(0.06, 0.16, 0.16), vec3(0.6, -1.0, 0.0));
            j.elbows[0] += 0.12 * (u * 7.0).sin();
            j.nod += 0.3;
            j.look = -0.12;
        }
        4 => {
            // On s'étire.
            j.both(2.5, 0.75, 0.0, 0.2 + 0.1 * (u * 12.0).sin());
            j.stand(0, 0.07, 0.0, 0.5);
            j.stand(1, 0.07, 0.0, 0.5);
            j.hip.y += 0.03;
            j.chest.x -= 0.16;
            j.nod -= 0.16;
        }
        5 => {
            // Un caillou, un coup de pied.
            let k = smooth(0.35, 0.7, u) - 2.0 * smooth(0.75, 0.87, u) + smooth(1.1, 1.7, u);
            j.stand(1, 0.07, -0.07 * k, 0.3 * k.max(0.0));
            j.feet[1].at.y += 0.03 * k.abs();
            j.hip.x += 0.018;
            j.nod += 0.2;
        }
        _ => {
            // Les bras ballants, que l'on balance.
            let k = (u * 5.0).sin();
            j.arm(0, 0.75 * k, 0.2, 0.2, 0.25 + 0.2 * k);
            j.arm(1, -0.75 * k, 0.2, 0.2, 0.25 - 0.2 * k);
            j.chest.y -= 0.25 * k;
        }
    }
    rest.towards(&j, on)
}

/// Marcher, courir : les pieds d'abord, le reste du corps suit.
fn walk(f: &Figure, m: &Memory) -> Joints {
    let g = Gait::new(f.pace, f.size);
    // Un enfant sautille et mouline des bras ; un grand pose ses pas.
    let young = smooth(1.62, 1.3, f.size);
    let (beat, mid) = (f.stride.cos(), (f.stride - PI * g.down).cos());
    let haste = (m.haste() * 0.05).clamp(-0.32, 0.3);
    let mut j = Joints {
        hip: vec3(mix(0.014, 0.006, g.run) * mid, g.hip(f.stride / TAU, mix(0.007 + 0.005 * young, 0.024, g.run)), 0.0),
        pelvis: vec3(0.03 + 0.05 * g.run, -0.17 * beat, mix(0.07, 0.05, g.run) * mid),
        chest: vec3(mix(0.05, 0.2, g.run) + haste, mix(0.27, 0.36, g.run) * beat, -mix(0.1, 0.06, g.run) * mid),
        knees: [mix(0.12, 0.02, g.run); 2],
        ..default()
    };
    for k in 0..2 {
        j.feet[k] = g.tread(side(k) * mix(0.06, 0.042, g.run), (f.stride / TAU + 0.5 * k as f32).fract());
        // Le bras part à l'opposé de la jambe, un rien en retard.
        let swing = -(f.stride + PI * k as f32 - 0.25).cos();
        let up = mix(mix(0.42, 0.62, young), mix(0.75, 0.95, young), g.run) * swing;
        let bend = mix(0.35 + 0.2 * swing, 1.45 + 0.3 * swing, g.run);
        j.arm(k, up + mix(0.05, 0.12, g.run), mix(0.14, 0.28, young), mix(0.25, 0.4, g.run), bend);
    }
    j
}

/// La pose voulue à cet instant.
fn aim(f: &Figure, m: &Memory, both: bool, t: f32) -> Joints {
    let s = f.seed;
    let wave = |rate: f32| (t * rate + s * 9.0).sin();
    let breath = (t * 2.1 + s * 20.0).sin();
    let since = t - m.began;
    let going = smooth(0.02, 0.22, f.pace);
    let mut j = match f.stance {
        Stance::Stand | Stance::Walk if f.talking => {
            // Les mains parlent aussi, chacune son tour.
            let mut j = rest(f, t).towards(&walk(f, m), going);
            let turn = smooth(-0.5, 0.5, wave(0.9));
            for (k, loud) in [turn, 1.0 - turn].into_iter().enumerate() {
                let (a, b) = (wave(5.3 + k as f32) * 0.6 + wave(3.1 - k as f32) * 0.4, wave(7.9 - 2.0 * k as f32).max(0.0));
                let bend = 1.15 + loud * (0.35 - 0.45 * a);
                j.arm(k, 0.25 + loud * (0.55 + 0.3 * a), 0.25 + 0.15 * loud, 0.35 - 0.7 * loud * b, bend);
            }
            j.nod += wave(6.0) * 0.05;
            j.tilt += wave(1.7) * 0.06;
            j.chest.x += 0.04 + 0.03 * wave(3.1);
            j
        }
        Stance::Stand | Stance::Walk if going < 1.0 => fidget(rest(f, t), f, t).towards(&walk(f, m), going),
        Stance::Stand | Stance::Walk => walk(f, m),
        Stance::Sneak => {
            // Un pas de cambrioleur : le genou haut, la pointe d'abord, les mains en avant.
            let mut j = walk(f, m);
            for (k, foot) in j.feet.iter_mut().enumerate() {
                foot.at.y += (foot.at.y - ANKLE).max(0.0) * 0.5;
                foot.at.x = side(k) * 0.06;
            }
            let k = (f.stride - 0.4).cos() * going;
            j.hip.y = 0.196 + 0.01 * (2.0 * f.stride).cos() * going;
            j.pelvis.x = 0.2;
            j.chest = vec3(0.34, 0.2 * k, 0.05 * k);
            for i in 0..2 {
                let k = k * side(i);
                j.hand(i, vec3(0.1, 0.15 + 0.035 * k, 0.15 + 0.02 * k), vec3(0.9, -0.8, -0.3));
            }
            j.nod -= 0.22;
            j.look += 0.35 * wave(1.6);
            rest(f, t).towards(&j, going.max(0.75))
        }
        Stance::Ninja => {
            // Le buste à l'horizontale, les bras qui traînent derrière.
            let mut j = walk(f, m);
            j.hip.y -= 0.02;
            j.pelvis = vec3(0.35, -0.1 * f.stride.cos(), 0.0);
            j.chest = vec3(0.42, 0.1 * f.stride.cos(), 0.0);
            for k in 0..2 {
                j.arm(k, -1.3 + 0.07 * wave(23.0 + 4.0 * k as f32), 0.28, 0.0, 0.12);
            }
            j.nod -= 0.3;
            j
        }
        Stance::Air | Stance::Fall => leap(f, m, t),
        Stance::Glide => {
            // Suspendu : tout pend, et les jambes courent dans le vide.
            let lag = (m.vel.z * 0.05).clamp(-0.2, 0.45);
            let mut j = Joints {
                hip: vec3(0.0, 0.25, 0.0),
                pelvis: vec3(0.25 * lag, 0.0, 0.08 * wave(1.7)),
                chest: vec3(0.12, 0.05 * wave(2.3), 0.05 * wave(1.7)),
                nod: -0.2,
                ..default()
            };
            for k in 0..2 {
                let a = t * 4.6 + s * 9.0 + PI * k as f32;
                j.foot(k, vec3(0.07, 0.08 + 0.045 * a.cos().max(-0.2), 0.05 * a.sin() - 0.12 * lag), 0.45 - 0.35 * a.sin());
            }
            j.hands(vec3(0.235, 0.385, 0.02), OUT);
            j
        }
        Stance::Climb => {
            // Un rebord : on s'agrippe, on se hisse, un genou passe. Une échelle : une main, un pied, et ainsi de suite.
            let (pull, rung) = (smooth(0.06, 0.26, since), smooth(0.3, 0.45, since));
            let k = (t * 9.0).sin();
            let mut j = Joints { hip: vec3(0.012 * k * rung, 0.23, 0.02), chest: vec3(0.24, 0.1 * k * rung, 0.0), nod: -0.35, ..default() };
            for i in 0..2 {
                let high = mix(1.0 - 0.8 * pull, 0.55, rung);
                let at = vec3(0.12, 0.155 + 0.15 * high + 0.06 * k * side(i) * rung, 0.14 - 0.03 * high);
                j.hand(i, at, vec3(0.8, -0.7, -0.6));
            }
            j.foot(0, vec3(0.07, 0.07 + mix(0.07 * pull, 0.05 - 0.05 * k, rung), 0.075), 0.1);
            j.foot(1, vec3(0.07, 0.05 + rung * (0.05 + 0.05 * k), mix(-0.03, 0.07, rung)), 0.5 - 0.4 * rung);
            j
        }
        Stance::Swim => {
            // Sur place, on brasse l'eau et l'on pédale. Lancé, on s'allonge et l'on tire sur ses bras.
            let k = t * 5.2 + s * 9.0;
            let level = AFLOAT / f.size;
            let mut calm = Joints { hip: vec3(0.0, level - 0.29 + wave(2.0) * 0.02, 0.0), knees: [0.5; 2], ..default() };
            let mut crawl = Joints {
                hip: vec3(0.0, level - 0.05, 0.0),
                pitch: 1.25,
                nod: -0.95,
                look: -0.4 * k.cos(),
                pelvis: vec3(0.0, 0.16 * k.cos(), 0.0),
                chest: vec3(0.0, 0.24 * k.cos(), 0.0),
                knees: [0.0; 2],
                ..default()
            };
            for i in 0..2 {
                let a = k * 0.8 + PI * i as f32;
                calm.arm(i, 0.75 + 0.25 * a.cos(), 0.85 + 0.35 * a.sin(), 0.5, 0.45 + 0.2 * a.cos());
                calm.foot(i, vec3(0.08, calm.hip.y - 0.15 + 0.03 * a.cos(), 0.045 * a.sin()), 0.5);
                // Le bras plonge devant, tire sous le ventre, et revient par-dessus, bien au large de la tête.
                let a = k + PI * i as f32;
                let over = a.sin().max(0.0);
                crawl.arm(i, -a, 0.3 + 0.35 * over, 0.0, 0.35 + 0.35 * over);
                crawl.long[i] = 1.0 + 0.3 * over;
                let kick = (k * 2.6 + PI * i as f32).sin();
                crawl.foot(i, vec3(0.06, crawl.hip.y - 0.188, 0.045 * kick), 1.15 + 0.25 * kick);
            }
            calm.towards(&crawl, smooth(0.08, 0.5, f.pace))
        }
        Stance::Sit => {
            // Par terre, les genoux remontés. Les uns les tiennent, les autres s'appuient en arrière.
            let mut j = Joints { hip: vec3(0.0, 0.078, -0.03), knees: [0.35; 2], ..default() };
            if chance(s, 0.7) > 0.5 && !both {
                j.stand(0, 0.08, 0.13, -0.3 * wave(5.0).max(0.0));
                j.stand(1, 0.08, 0.1, 0.0);
                j.hands(vec3(0.17, 0.0, -0.11), BACK);
                j.pelvis.x = -0.12;
                j.chest = vec3(-0.12 + 0.015 * breath, 0.0, 0.03 * wave(0.6));
            } else {
                j.stand(0, 0.08, 0.105, 0.0);
                j.stand(1, 0.08, 0.105, 0.0);
                j.hands(vec3(0.08, 0.09, 0.125), vec3(1.0, -0.3, -0.2));
                j.chest.x = 0.08 + 0.05 * wave(1.1);
                j.nod = -0.05;
            }
            j
        }
        Stance::Rest => {
            // Les cuisses sur le siège, les tibias qui pendent et se balancent.
            let mut j = perch(0.055, 0.05, |k| 0.32 * wave(2.3) * side(k) + 0.12);
            j.hands(vec3(0.105, 0.045, 0.085), OUT);
            j.chest = vec3(-0.03 + 0.012 * breath, 0.05 * wave(0.7), 0.03 * wave(0.5));
            if f.hold == Some("spoon") {
                // Du bol à la bouche, une cuillerée après l'autre ; en parlant, elle reste en l'air.
                let u = (t / 4.6 + f.seed).fract();
                let up = if f.talking { 0.45 } else { smooth(0.1, 0.32, u) * (1.0 - smooth(0.5, 0.75, u)) };
                j.hand(0, vec3(0.05, 0.165, 0.29).lerp(vec3(0.035, 0.27, 0.215), up), OUT);
                j.chest = vec3(0.16 - 0.05 * up, 0.0, 0.0);
                j.nod = 0.1 - 0.1 * up;
            }
            j
        }
        Stance::Seat => {
            // Aux cordes de la balançoire, on tend les jambes en montant et on les replie en descendant. Les mains ne les lâchent pas.
            let push = (m.rock * 0.9).clamp(-1.0, 1.0);
            let mut j = perch(0.035, 0.05, |_| 0.95 + 0.6 * push);
            j.chest.x = -0.1 - 0.16 * push;
            j.hands(Quat::from_rotation_x(-j.chest.x) * vec3((0.3 / f.size).max(0.2), 0.21, -0.05), DOWN);
            j.nod = 0.1 * push;
            j
        }
        Stance::Bask => {
            // Le dos à plat ou relevé, les jambes à l'horizontale, les mains sous la nuque. Un genou se relève parfois.
            let mut j = Joints { hip: vec3(0.0, 0.08, 0.0), pitch: f.recline - PI / 2.0, nod: 0.12 + breath * 0.02, ..default() };
            j.chest.x = (0.5 - f.recline).max(0.0) * 0.8;
            let up = smooth(-0.2, 0.5, wave(0.23));
            let along = |a: f32, long: f32| vec3(0.07, 0.08 - a.cos() * long, a.sin() * long);
            j.foot(0, along(f.recline + 0.05, 0.195), 0.1 + 0.12 * wave(1.9));
            j.foot(1, along(f.recline + 0.03 + 0.16 * up, 0.195 - 0.05 * up), 0.1 + 0.6 * up);
            j.hands(vec3(0.21, 0.31, -0.05), vec3(1.0, 0.5, 0.1));
            j
        }
        Stance::Lie => {
            // Une main sur le ventre, qui monte et qui descend.
            let mut j = Joints { hip: vec3(0.0, 0.13, 0.0), pitch: -PI / 2.0, chest: vec3(0.3, 0.0, 0.0), look: 0.3, ..default() };
            j.foot(0, vec3(0.075, -0.063, 0.0), 0.25);
            j.foot(1, vec3(0.07, 0.01, 0.09), 0.9);
            j.hand(0, vec3(0.03, 0.07, 0.15 + 0.008 * breath), OUT);
            j.arm(1, 0.1, 1.0, 0.0, 0.5);
            j
        }
        Stance::Dizzy => {
            // Les quatre fers en l'air, qui retombent mollement.
            let flop = (-1.5 * since).exp();
            let mut j = Joints {
                hip: vec3(0.0, 0.13, 0.0),
                pitch: -PI / 2.0 - 0.12 * flop * flop * (since * 16.0).cos(),
                chest: vec3(0.3, 0.0, 0.0),
                look: wave(5.0) * 0.6,
                tilt: wave(3.7) * 0.2,
                knees: [0.45; 2],
                ..default()
            };
            for k in 0..2 {
                let a = wave(6.5 + k as f32) * (0.4 + flop);
                j.foot(k, vec3(0.1, 0.03 + 0.02 * a, 0.12 + 0.03 * a), 0.3 + 0.3 * a);
                j.arm(k, 1.5 + 0.35 * a, 1.0, 0.0, 0.5 + 0.3 * a);
            }
            j
        }
        Stance::Ride => {
            // À califourchon : les genoux serrent, les hanches encaissent, un bras tient l'équilibre.
            let bob = wave(8.0);
            let mut j = Joints {
                hip: vec3(0.0, 0.2 + 0.018 * bob, 0.0),
                pelvis: vec3(0.1 - 0.06 * bob, 0.0, 0.04 * wave(4.0)),
                chest: vec3(0.1 + 0.08 * bob, 0.0, -0.06 * wave(4.0)),
                knees: [0.85; 2],
                ..default()
            };
            j.foot(0, vec3(0.175, 0.095 + 0.008 * bob, 0.035), -0.15);
            j.foot(1, vec3(0.175, 0.095 + 0.008 * bob, 0.035), -0.15);
            j.hand(0, vec3(0.05, 0.07 - 0.02 * bob, 0.15), OUT);
            j.arm(1, 2.2 + 0.3 * wave(9.0), 0.95 + 0.2 * wave(6.0), 0.0, 0.5 + 0.25 * bob);
            j
        }
        Stance::Pedal => {
            // Les pieds suivent les manivelles, le bassin roule de l'une à l'autre, et les mains ne lâchent pas les poignées.
            let (on, turn) = (f.mount, f.mount.crank.cos());
            let toil = smooth(0.35, 1.3, m.haste()).max(smooth(0.06, 0.2, m.dip));
            let fast = smooth(5.0, 13.0, m.speed());
            let bump = f.squash.max(0.0);
            let mut j = Joints {
                hip: vec3(-0.01 * turn, 0.002 - 0.02 * bump + 0.0015 * fast * wave(37.0), 0.035),
                pelvis: vec3(0.12, 0.05 * turn, 0.09 * turn),
                chest: vec3(0.27 + 0.16 * fast + 0.12 * toil + 0.25 * bump, -0.3 * on.steer - 0.05 * turn, -(0.07 + 0.1 * toil) * turn),
                nod: -0.12 - 0.08 * fast + 0.05 * toil * turn.abs(),
                knees: [0.12; 2],
                stretch: 1.2,
                ..default()
            };
            for k in 0..2 {
                // L'avant du pied appuie ; le talon monte quand la pédale descend.
                let tip = 0.35 - 0.25 * turn * side(k);
                j.feet[k] = Tread { at: on.feet[k] + Quat::from_rotation_x(tip) * vec3(0.0, ANKLE, -0.045), tip };
                j.clasp(k, on.hands[k], vec3(1.0, -0.7 + 0.4 * fast, -0.3), 1.4);
            }
            // La tête reste d'aplomb, et regarde déjà la sortie du virage.
            j.look = -(j.pelvis.y + j.chest.y) - 0.45 * on.steer;
            j.tilt = -(j.pelvis.z + j.chest.z) - 0.6 * m.roll;
            j
        }
        Stance::Drive => {
            // Calé au fond du baquet, les jambes sous le capot, le nez au-dessus du volant. Le corps résiste au virage, la tête y va.
            let on = f.mount;
            let bump = f.squash.max(0.0);
            let shake = 0.0015 * smooth(4.0, 14.0, m.speed()) * wave(41.0);
            let mut j = Joints {
                hip: vec3(0.0, 0.022 - 0.02 * bump + shake, 0.0),
                pelvis: vec3(-0.06, 0.0, 0.0),
                chest: vec3(0.3 + 0.2 * bump - 0.012 * m.haste().clamp(-6.0, 6.0), -0.16 * on.steer, 0.14 * on.steer),
                nod: -0.1,
                knees: [0.3; 2],
                ..default()
            };
            for k in 0..2 {
                j.foot(k, vec3(0.085, 0.05, 0.185), -0.95);
                j.clasp(k, on.hands[k], vec3(1.0, -0.8, -0.2), 1.75);
            }
            j.look = -j.chest.y - 0.5 * on.steer;
            j.tilt = -j.chest.z * 0.6;
            j
        }
        Stance::Pillion => {
            // Cramponné à la taille de celui de devant, la tête de côté pour voir la route, les jambes qui pendent.
            let mut j = perch(0.02, 0.0, |k| 0.25 + 0.16 * wave(2.6 + k as f32));
            for foot in &mut j.feet {
                foot.at.x *= 1.35;
            }
            j.pelvis.z = 0.05;
            j.chest = vec3(0.05 + 0.02 * wave(3.1), 0.0, 0.17);
            for k in 0..2 {
                j.clasp(k, f.mount.hands[k], OUT, 1.45);
            }
            j.tilt = 0.06 - 0.6 * m.roll;
            j.nod = -0.05;
            j
        }
        Stance::Fish => {
            let mut j = rest(f, t);
            j.grip(1.15 + breath * 0.03, 0.2, -0.4, 0.0);
            j.second(vec3(0.0, -0.055, 0.0), ROD, DOWN);
            j.chest.x -= 0.03;
            j
        }
        Stance::Reel => {
            // Les pieds plantés, tout le corps tire, et la main gauche mouline.
            let (tug, crank) = (wave(2.7), t * 15.0);
            let mut j = Joints {
                hip: vec3(0.01 * tug, 0.2 - 0.01 * tug, -0.045),
                pelvis: vec3(-0.12, 0.0, 0.0),
                chest: vec3(-0.17 - 0.09 * tug, 0.08 * tug, 0.05 * wave(5.1)),
                nod: 0.12,
                ..default()
            };
            j.stand(0, 0.075, 0.085, -0.18 - 0.1 * tug.max(0.0));
            j.stand(1, 0.085, -0.075, 0.0);
            j.grip(1.2 + tug * 0.12, 0.35, -0.35, 0.0);
            j.second(vec3(-0.03, 0.05 + 0.028 * crank.sin(), 0.065 + 0.028 * crank.cos()), ROD, DOWN);
            j
        }
        Stance::Dig => {
            // On lève, on plante, on fait levier, et la motte part par-dessus l'épaule.
            let k = since / 0.5;
            let (up, down) = (smooth(0.0, 0.3, k), smooth(0.3, 0.46, k));
            let (pry, toss) = (smooth(0.5, 0.68, k), smooth(0.66, 0.95, k));
            let lean = 0.1 - 0.2 * up + 0.66 * down - 0.5 * toss;
            let mut j = Joints {
                hip: vec3(0.0, 0.228 - 0.045 * down + 0.045 * toss, 0.025 * down - 0.03 * toss),
                pelvis: vec3(0.3 * lean, 0.1 * down, 0.0),
                chest: vec3(0.7 * lean, -0.15 * up + 0.65 * toss, 0.0),
                nod: 0.25 * down * (1.0 - toss),
                ..default()
            };
            j.stand(0, 0.08, 0.09, 0.0);
            j.stand(1, 0.08, -0.08, 0.55 * down * (1.0 - toss));
            // Le manche se couche vers soi à mesure que le fer soulève la terre.
            let tilt = -0.05 + 0.3 * up - 0.5 * down - 0.75 * pry - 0.25 * toss;
            let total = TOOL + lean - tilt;
            j.grip(total, total - (0.35 + 0.95 * up - 0.9 * down + 0.9 * toss), -0.25, 0.0);
            j.second(vec3(0.0, 0.11, 0.0), TOOL, vec3(1.0, 0.1, -0.3));
            j
        }
        Stance::Wave => {
            // Tout le corps s'incline avec la main, et le pied libre se soulève dans l'élan.
            let k = wave(11.0);
            let mut j = Joints { hip: vec3(-0.016, 0.234, 0.0), pelvis: vec3(0.0, 0.0, -0.05), ..rest(f, t) };
            j.stand(0, 0.078, 0.0, 0.35 * smooth(-0.2, 0.6, wave(1.9)));
            j.hand(0, vec3(0.255 + 0.035 * k, 0.33 - 0.012 * k.abs(), 0.06), vec3(1.0, -0.7, -0.1));
            j.chest.z = 0.12 + 0.02 * k;
            j.tilt = -0.1 + 0.05 * wave(5.5);
            j
        }
        Stance::Cheer => {
            // On fléchit, on saute, on recommence, les bras en l'air.
            let x = (since * 2.2 + 0.1 * s).max(0.0).fract();
            let (dip, jump) = (bump(0.16, 0.02, 0.16, x), (PI * ((x - 0.34) / 0.66).max(0.0)).sin());
            let mut j = Joints {
                hip: vec3(0.0, 0.238 - 0.045 * dip + 0.085 * jump, 0.0),
                chest: vec3(-0.1 + 0.2 * dip, 0.0, 0.0),
                nod: -0.18 + 0.15 * dip,
                tilt: 0.08 * wave(3.0),
                ..default()
            };
            for k in 0..2 {
                j.stand(k, 0.075 + 0.02 * jump, -0.01 * jump, 1.25 * jump.min(0.6));
                j.feet[k].at.y += 0.075 * jump;
                let pump = 0.5 * dip + 0.2 * wave(13.0) * side(k);
                let (up, out, bend) =
                    if both { (2.95 - 0.12 * dip, 0.12, 0.1 + 0.3 * dip) } else { (2.55 - 0.5 * dip, 0.95 - 0.1 * pump, 0.25 + 0.9 * dip) };
                j.arm(k, up, out, 0.0, bend);
            }
            j
        }
        Stance::Dance => dance(t * 7.2 + s, (t / 3.5 + s * 5.0).floor()),
        Stance::Laugh => {
            // Plié en deux, puis renversé en arrière, une main sur le ventre et l'autre qui tape la cuisse.
            let (fold, shake) = (smooth(-0.4, 0.7, wave(2.6)), wave(17.0));
            let slap = fold * bump(0.12, 0.0, 0.12, (t * 3.2 + s).fract());
            let mut j = Joints {
                hip: vec3(0.0, 0.226 - 0.02 * fold + 0.004 * shake, -0.02 * fold),
                pelvis: vec3(0.1 * fold, 0.0, 0.0),
                chest: vec3(mix(-0.24, 0.4, fold) + 0.035 * shake, 0.0, 0.05 * wave(1.3)),
                nod: mix(-0.28, 0.1, fold) + 0.03 * shake,
                ..rest(f, t)
            };
            j.hand(0, vec3(0.04, 0.075 + 0.006 * shake, 0.15), OUT);
            j.hand(1, vec3(0.05, 0.05 - 0.06 * fold, 0.145 + 0.05 * slap), OUT);
            j
        }
        Stance::Point => {
            // On ramène la main, puis on la lance, et l'on insiste.
            let go = smooth(0.1, 0.24, since);
            let nag = go * 0.12 * wave(8.0).max(0.0);
            let mut j = rest(f, t);
            j.hip.z = 0.018 * go;
            j.stand(0, 0.075, 0.055, 0.0);
            j.stand(1, 0.075, -0.045, 0.25 * go);
            j.chest = vec3(-0.06 + 0.16 * go, 0.2 - 0.42 * go, 0.0);
            j.arm(0, mix(0.5, 1.5, go), mix(0.3, 0.06, go), 0.1, mix(1.9, 0.08, go) + nag);
            j.hand(1, HAUNCH, OUT);
            j.look = 0.15 * go;
            j
        }
        Stance::Swing => {
            // Le marteau monte sans hâte, tombe d'un coup et rebondit.
            let beat = (t / 0.95 + s).fract();
            let up = smooth(0.0, 0.55, beat) * (1.0 - smooth(0.62, 0.73, beat)) + 0.12 * bump(0.05, 0.0, 0.12, beat - 0.73);
            let mut j = Joints {
                hip: vec3(0.0, 0.218 + 0.016 * up, 0.01),
                pelvis: vec3(0.1 - 0.08 * up, 0.0, 0.0),
                chest: vec3(0.24 - 0.36 * up, 0.18 * up - 0.12, 0.0),
                nod: 0.1 - 0.12 * up,
                ..default()
            };
            j.stand(0, 0.078, -0.05, 0.3 * up);
            j.stand(1, 0.078, 0.06, 0.0);
            j.grip(1.05 + 1.5 * up, 0.45 + 0.75 * up, 0.12, 0.0);
            j.arm(1, 0.45, 0.2, 0.4, 0.85);
            j
        }
        Stance::Ring => {
            // Les deux mains sur la corde : tout le poids tire, et la cloche le reprend.
            let k = wave(3.4);
            let mut j = Joints { hip: vec3(0.0, 0.215 + 0.022 * k, -0.01), nod: -0.1 - 0.1 * k, ..default() };
            for i in 0..2 {
                j.stand(i, 0.078, 0.02 * side(i), 0.35 * k.max(0.0));
                j.hand(i, vec3(0.03, 0.235 + 0.075 * k + 0.035 * side(i), 0.135), vec3(1.0, -0.6, 0.0));
            }
            j.chest.x = 0.14 - 0.16 * k;
            j
        }
        Stance::Whistle => {
            // On gonfle la poitrine, et l'on souffle.
            let puff = smooth(0.0, 0.18, since) - 1.6 * smooth(0.18, 0.3, since) + 0.6 * smooth(0.6, 1.1, since);
            let mut j = rest(f, t);
            j.hand(0, vec3(0.0, 0.3, 0.17), vec3(1.0, -0.5, 0.0));
            j.hand(1, HAUNCH, OUT);
            j.chest.x = -0.12 * puff;
            j.nod = -0.14 - 0.1 * puff;
            j
        }
        Stance::Blow => {
            let puff = wave(2.4);
            let mut j = rest(f, t);
            j.stand(0, 0.075, 0.05, 0.0);
            j.stand(1, 0.075, -0.04, 0.0);
            j.grip(1.55 + 0.05 * puff, 0.1, -0.35, 0.0);
            j.second(vec3(0.0, -0.02, 0.09), TOOL, vec3(1.0, -0.6, 0.0));
            j.chest.x = -0.12 - 0.05 * puff;
            j.nod = -0.2 - 0.05 * puff;
            j
        }
        Stance::Punch if m.before == Stance::Charge => {
            // Les deux paumes en avant, et le recul dans les genoux.
            let go = smooth(0.0, 0.08, since);
            let mut j = Joints {
                hip: vec3(0.0, 0.205, mix(-0.03, 0.03, go) - 0.03 * smooth(0.1, 0.3, since)),
                chest: vec3(0.2 * go, 0.4 * (go - 1.0), 0.0),
                ..default()
            };
            j.stand(0, 0.085, 0.09, 0.0);
            j.stand(1, 0.085, -0.1, 0.35 * go);
            j.hands(vec3(0.035, 0.18, 0.18), OUT);
            j
        }
        Stance::Punch => {
            // Le coude recule, puis le poing part avec toute l'épaule.
            let go = smooth(0.045, 0.1, since);
            let mut j = Joints {
                hip: vec3(0.0, 0.225 - 0.012 * go, mix(-0.02, 0.035, go)),
                pelvis: vec3(0.05, mix(0.12, -0.18, go), 0.0),
                chest: vec3(mix(-0.04, 0.16, go), mix(0.45, -0.42, go), 0.0),
                look: -mix(0.57, -0.6, go),
                ..default()
            };
            j.stand(0, 0.075, -0.085, 0.65 * go);
            j.stand(1, 0.075, 0.095, 0.0);
            j.hand(0, vec3(0.13, 0.1, -0.06).lerp(vec3(0.24, 0.215, 0.195), go), BACK);
            j.hand(1, vec3(0.1, 0.17, 0.13).lerp(vec3(0.15, 0.09, 0.02), go), BACK);
            j
        }
        Stance::Throw => {
            // Le bras armé derrière la tête, l'autre vise, et le pied de devant se lève.
            let mut j = Joints {
                hip: vec3(0.0, 0.228, -0.025),
                pelvis: vec3(-0.06, 0.22, 0.04),
                chest: vec3(-0.14, 0.42, 0.06),
                look: -0.55,
                ..default()
            };
            j.stand(0, 0.08, -0.07, 0.0);
            j.stand(1, 0.07, 0.09, -0.35);
            j.arm(0, 2.1, 0.95, 0.0, 1.2);
            j.arm(1, 1.45, 0.05, 0.0, 0.15);
            j
        }
        Stance::Held => {
            // À plat ventre sur la tête de quelqu'un, on se débat.
            let mut j = Joints {
                hip: vec3(0.0, 0.02, 0.0),
                pitch: PI / 2.0,
                chest: vec3(-0.15, 0.12 * wave(6.0), 0.12 * wave(6.2)),
                nod: -0.75,
                ..default()
            };
            for k in 0..2 {
                let a = t * 12.5 + s * 9.0 + PI * k as f32;
                j.foot(k, vec3(0.075, -0.05 + 0.045 * a.cos().max(0.0), -0.02 + 0.075 * a.sin()), 0.7 + 0.3 * a.sin());
                let a = a * 0.93;
                j.arm(k, 2.1 + 0.55 * a.cos(), 0.75 + 0.2 * a.sin(), 0.0, 0.45 + 0.35 * a.sin());
            }
            j
        }
        Stance::Charge => {
            // Bien campé, les paumes en coupe contre la hanche, et ça se met à trembler.
            let shake = smooth(0.4, 1.6, since) * wave(41.0) * 0.006;
            let mut j =
                Joints { hip: vec3(0.0, 0.19, -0.01), pelvis: vec3(0.0, -0.2, 0.0), chest: vec3(0.14, -0.5, 0.0), look: 0.7, ..default() };
            j.stand(0, 0.1, 0.085, 0.0);
            j.stand(1, 0.1, -0.075, 0.0);
            j.hand(0, vec3(-0.075, 0.1 + shake, 0.15), vec3(1.0, -0.3, 0.4));
            j.hand(1, vec3(0.13, 0.03 + shake, 0.12), BACK);
            j
        }
    };
    let ambling = matches!(f.stance, Stance::Stand | Stance::Walk);
    let upright = ambling || matches!(f.stance, Stance::Sneak | Stance::Ninja);
    let k = f.stride.cos() * going;
    if both && (upright || matches!(f.stance, Stance::Air | Stance::Fall | Stance::Sit)) {
        // Le ventre en avant, pour équilibrer.
        j.arm(0, 0.75 + 0.05 * k, 0.02, 0.0, 0.55);
        j.arm(1, 0.75 - 0.05 * k, 0.02, 0.0, 0.55);
        j.chest = vec3(j.chest.x - 0.07, j.chest.y * 0.3, j.chest.z);
    } else if f.lifts && (ambling || matches!(f.stance, Stance::Air | Stance::Fall)) {
        // Quelqu'un gigote là-haut : les bras passent de chaque côté de la tête.
        for i in 0..2 {
            j.arm(i, 2.95, 0.72 + 0.04 * wave(9.0) * side(i), 0.0, 0.2);
            j.long[i] = 1.3;
        }
        j.chest.y *= 0.3;
    } else if f.hold == Some("umbrella") && (upright || matches!(f.stance, Stance::Air | Stance::Fall | Stance::Sit)) {
        // Assez haut pour passer la tête dessous, assez loin pour que le manche l'évite.
        j.hand(0, vec3(0.27, 0.3 + 0.012 * k, 0.12), DOWN);
    } else if f.hold.is_some() && ambling && !f.talking {
        j.grip(0.85 - 0.12 * k, 0.6, 0.1, 0.1);
    }
    if upright {
        land(&mut j, f, m, t);
    }
    if m.before == Stance::Throw && ambling {
        // Le bras finit sa course.
        let mut thrown = j;
        thrown.arm(0, 0.75, -0.25, 0.0, 0.1);
        thrown.chest += vec3(0.25, -0.5, 0.0);
        j = j.towards(&thrown, bump(0.05, 0.03, 0.25, since));
    }
    if upright {
        // La tête ne suit ni le pas ni les épaules.
        j.look -= j.pelvis.y + j.chest.y;
        j.tilt -= 0.8 * (j.pelvis.z + j.chest.z);
    }
    if !matches!(f.stance, Stance::Bask | Stance::Lie | Stance::Dizzy | Stance::Held) {
        j.nod += breath * 0.015 + f.gaze.y;
        j.look += f.gaze.x;
    }
    if f.sad {
        j.nod += 0.22;
    }
    j
}

/// Assis sur quelque chose : les cuisses à l'horizontale, les tibias à l'angle voulu avec la verticale.
fn perch(high: f32, ahead: f32, swing: impl Fn(usize) -> f32) -> Joints {
    let mut j = Joints { hip: vec3(0.0, high, ahead), knees: [0.08; 2], ..default() };
    for k in 0..2 {
        let a = swing(k);
        let knee = vec3(WIDE + 0.008, high + 0.012, ahead + LEG[0]);
        j.foot(k, knee + LEG[1] * vec3(0.0, -a.cos(), a.sin()), 0.15 - 0.8 * a);
    }
    j
}

/// En l'air : on pousse, on se groupe, on tend les jambes vers le sol. De trop haut, on mouline.
fn leap(f: &Figure, m: &Memory, t: f32) -> Joints {
    let (rise, far) = ((m.vel.y / 7.0).clamp(-1.0, 1.0), smooth(1.5, 6.0, m.vel.z));
    let (up, down, tuck) = (rise.max(0.0), (-rise).max(0.0), 1.0 - rise.abs());
    let first = (f.stride.sin() < 0.0) as usize;
    let mut j = Joints {
        hip: vec3(0.0, 0.245, 0.0),
        pelvis: vec3(0.08 * far, 0.0, 0.0),
        chest: vec3(0.1 * far + 0.12 * tuck - 0.06 * up, 0.12 * side(first) * far, 0.0),
        nod: 0.12 * down - 0.12 * up,
        ..default()
    };
    // Un genou part devant, l'autre jambe traîne ; en retombant, les pieds se rejoignent.
    let apart = mix(0.055, 0.1, far) * (1.0 - 0.8 * down);
    j.foot(first, vec3(0.065, 0.1 + 0.015 * tuck - 0.04 * down - 0.02 * up, apart + 0.03 * down), 0.25 * up - 0.2 * down);
    j.foot(1 - first, vec3(0.065, 0.065 + 0.055 * tuck - 0.005 * down, 0.02 * down - apart), 1.0 - 0.95 * down);
    // Les bras tirent vers le haut, puis s'ouvrent comme un balancier.
    for k in 0..2 {
        let flap = 0.12 * (t * 15.0 + PI * k as f32).sin() * down;
        j.arm(k, 2.3 * up + 1.8 * tuck + 1.7 * down + flap, 0.5 + 0.35 * tuck + 0.6 * down, 0.0, 0.35 + 0.35 * tuck);
    }
    if f.stance == Stance::Fall {
        let k = t * 13.0 + f.seed * 9.0;
        for i in 0..2 {
            let a = k + PI * i as f32;
            j.arm(i, 2.2 + 0.75 * a.sin(), 0.95 + 0.4 * a.cos(), 0.0, 0.3 + 0.3 * a.cos());
            let a = a * 0.8;
            j.foot(i, vec3(0.08, 0.115 + 0.035 * a.cos(), 0.01 + 0.085 * a.sin()), 0.35 - 0.4 * a.sin());
        }
        j.chest = vec3(0.2, 0.15 * k.sin(), 0.08 * (k * 0.5).sin());
    }
    j
}

/// La réception : les genoux cèdent d'autant plus que l'on tombe de haut, puis on se relève.
fn land(j: &mut Joints, f: &Figure, m: &Memory, t: f32) {
    let (when, force) = m.landed;
    let c = force * bump(0.06, 0.05 + 0.1 * force, 0.22 + 0.25 * force, t - when) * (1.0 - 0.6 * smooth(0.1, 0.7, f.pace));
    if c <= 0.0 {
        return;
    }
    let mut low = *j;
    low.hip += vec3(0.0, -0.095, -0.035);
    low.pelvis.x += 0.2;
    low.chest.x += 0.5;
    low.nod -= 0.3;
    low.knees = [0.4; 2];
    for k in 0..2 {
        low.feet[k].at.x += 0.02 * side(k);
        if f.hold.is_none() {
            low.arm(k, -0.55, 0.65, 0.0, 0.35);
        }
    }
    if force > 0.85 && f.hold.is_none() {
        // De vraiment haut, une main touche terre.
        low.hip.y -= 0.02;
        low.hand(0, vec3(0.07, 0.03, 0.17), OUT);
    }
    *j = j.towards(&low, c);
}

/// Trois pas de danse, qui s'enchaînent toutes les huit mesures.
fn dance(k: f32, bar: f32) -> Joints {
    let sway = k.sin();
    let mut j = Joints {
        hip: vec3(0.028 * sway, 0.228 + 0.012 * (2.0 * k).cos(), 0.0),
        pelvis: vec3(0.0, 0.0, 0.13 * sway),
        chest: vec3(0.05 * (2.0 * k).cos(), 0.0, -0.2 * sway),
        tilt: 0.12 * sway,
        knees: [0.4; 2],
        ..default()
    };
    for i in 0..2 {
        // Le pied qui ne porte rien se lève.
        let free = (-sway * side(i)).max(0.0);
        j.stand(i, 0.078, -0.03 * free, 0.5 * free);
        j.feet[i].at.y += 0.012 * free;
    }
    let up = smooth(-0.35, 0.35, (k * 0.5).sin());
    match bar.rem_euclid(3.0) as u32 {
        0 => {
            // Les bras en l'air, l'un puis l'autre.
            for i in 0..2 {
                let a = sway * side(i);
                j.arm(i, 2.1 + 0.35 * a, 0.95, 0.0, 0.75 - 0.6 * a);
            }
        }
        1 => {
            // Le twist : le bassin d'un côté, les épaules de l'autre.
            j.hip.y -= 0.018;
            j.pelvis.y = 0.4 * sway;
            j.chest.y = -0.75 * sway;
            for i in 0..2 {
                let a = sway * side(i);
                j.stand(i, 0.07, 0.0, 0.4);
                j.knees[i] = 0.2 + 0.4 * a;
                j.arm(i, 0.55 + 0.35 * a, 0.4, 0.2, 1.4);
            }
        }
        _ => {
            // Un doigt vers le ciel, l'autre vers la piste.
            for (i, up) in [up, 1.0 - up].into_iter().enumerate() {
                j.arm(i, mix(0.15, 2.45, up), mix(0.55, 0.9, up), 0.0, 0.12 + 0.3 * sway.abs());
            }
            j.chest.y = 0.35 * (0.5 - up);
        }
    }
    j
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::Mount;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn no_pose_breaks_the_body() {
        for (n, &stance) in Stance::ALL.iter().enumerate() {
            for case in 0..24 {
                let mut f = Figure::new(case % 2 == 0, case as f32 / 24.0);
                (f.size, f.talking, f.lifts) = ([0.6, 1.25, 1.7, 3.2][case % 4], case % 3 == 0, case % 5 == 0);
                f.hold = [None, Some("rod"), Some("shovel")][case % 3];
                let (mut memory, mut at) = (Memory::default(), Transform::IDENTITY);
                for k in 0..240 {
                    // On arrive de n'importe quelle pose, on repart vers n'importe quelle autre, en tournant.
                    f.stance = if (40..180).contains(&k) { stance } else { Stance::ALL[(n + case) % Stance::ALL.len()] };
                    let speed = [0.0, 2.0, 7.6][case % 3];
                    f.walk(speed, DT);
                    at.translation += at.rotation * vec3(0.0, (k as f32 * 0.1).sin() * 0.1, speed * DT);
                    at.rotate_y(0.05);
                    f.mount = Mount {
                        feet: [0, 1].map(|i| {
                            vec3(0.1 * side(i), -0.21 + 0.068 * f.stride.cos() * side(i), 0.124 + 0.068 * f.stride.sin() * side(i))
                        }),
                        hands: [0, 1].map(|i| vec3(0.165 * side(i), 0.23, 0.24)),
                        crank: f.stride,
                        steer: f.stride.sin(),
                    };
                    let j = memory.pose(&f, case % 4 == 1, &at, Vec2::ZERO, k as f32 * DT, DT);
                    let hips = Transform::from_translation(j.hip);
                    let ends = [0, 1].map(|i| (j.stem(Transform::IDENTITY, hips, i), j.sleeve(hips, i)));
                    let bones = ends.iter().flat_map(|(leg, arm)| leg.iter().chain(arm));
                    assert!(bones.clone().all(|b| b.is_finite()), "{stance:?} {case} {k}");
                    assert!(bones.clone().all(|b| b.translation.length() < 1.6 / f.size.min(1.0)), "{stance:?} {case} {k}");
                    assert!(
                        [j.nod, j.look, j.tilt, j.pitch, j.pelvis.length(), j.chest.length()].iter().all(|a| a.abs() < 2.5),
                        "{stance:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn feet_on_the_ground_stay_there() {
        for (size, speed) in [(1.25, 2.0), (1.25, 7.0), (1.7, 2.1), (3.2, 5.0)] {
            let mut f = Figure::new(true, 0.2);
            (f.size, f.stance) = (size, Stance::Walk);
            let (mut memory, mut at, mut before) = (Memory::default(), Transform::IDENTITY, [(0, [0.0; 2]); 2]);
            let mut planted = 0;
            for k in 0..360 {
                f.walk(speed, DT);
                at.translation.z += speed * DT;
                let j = memory.pose(&f, false, &at, Vec2::ZERO, k as f32 * DT, DT);
                for (foot, before) in j.feet.iter().zip(&mut before) {
                    // La pointe et le talon.
                    let sole = [0.06, -0.045].map(|z| foot.at + Quat::from_rotation_x(foot.tip) * vec3(0.0, -ANKLE, z));
                    let now = sole.map(|p| at.translation.z + p.z * size);
                    let (since, was) = *before;
                    let since = if sole[0].y.min(sole[1].y).abs() < 1e-5 { since + 1 } else { 0 };
                    // Une fois lancé et le pied posé, le corps avance et ce qui touche le sol ne bouge plus.
                    if k > 120 && since > 2 {
                        let slip = (now[0] - was[0]).abs().min((now[1] - was[1]).abs());
                        planted += 1;
                        assert!(slip < 0.01 * speed * DT, "{size} {speed} : {slip}");
                    }
                    *before = (since, now);
                }
            }
            assert!(planted > 10, "{size} {speed} : {planted}");
        }
    }

    #[test]
    fn a_hand_goes_where_it_is_told() {
        let mut j = Joints::default();
        for (k, x) in [(0, 1.0), (1, -1.0)] {
            j.hand(k, vec3(0.2, 0.1, 0.12), DOWN);
            let [_, fore] = j.sleeve(Transform::IDENTITY, k);
            let palm = fore * vec3(0.0, -ARM[1] * j.long[k], 0.0);
            assert!(palm.distance(vec3(0.2 * x, 0.1, 0.12)) < 1e-3, "{palm}");
        }
    }
}
