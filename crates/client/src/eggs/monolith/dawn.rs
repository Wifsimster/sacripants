//! L'aube : le soleil s'arrête pile sur la pierre, sept poules se prosternent, et l'une d'elles découvre l'os.
//! Tout est une fonction du temps de la scène : chacun voit la même chose au même instant, avec ou sans la caméra.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game::eggs::monolith::{AUDIENCE, GATE, MIDNIGHT, OPEN, SHOW, TRIP};
use world::Island;
use world::beyond::{DUSK, MOON, under};
use world::noise::{mix, smooth};

use super::{show, stone, tale};
use crate::eggs::Hush;
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints};
use crate::menu::{Menu, Page};
use crate::party::{Party, daylight};
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

// Les instants de la musique : voir `sound/choir.rs`.
const ALIGNED: f32 = 7.0;
const IDEA: f32 = 8.1;
const GRAB: f32 = 9.35;
const HITS: [f32; 3] = [9.9, 10.6, 11.6];
const TOSS: f32 = 13.5;
const CUT: f32 = 17.0;
const BACK: f32 = 23.5;

/// Les heures que la scène donne au ciel : le soleil posé sur la pierre, et la nuit.
const RED: f32 = 0.70;
const DARK: f32 = 0.86;

/// Où se tient chaque poule, en mètres devant la pierre puis à droite de qui la regarde. La première a des idées. Aucune n'est
/// dans l'axe : c'est l'ombre de la pierre, et la place de celui qui l'a touchée.
const HOMES: [Vec2; 7] =
    [vec2(3.0, 2.6), vec2(2.5, -2.4), vec2(4.3, -1.9), vec2(0.9, 2.9), vec2(0.5, -3.0), vec2(4.9, -3.4), vec2(1.9, 3.9)];
const GOURD: Vec2 = vec2(3.25, 1.62);
const LYING: Vec2 = vec2(3.12, 2.02);
/// Les poules du jeu sont grandes : on les porte à deux mains.
const HEN: f32 = 2.7;
const BONE: f32 = 0.8;
/// À quelle distance la caméra suit l'os, et où doit être le sabot pour prendre exactement sa place à l'image.
const NEAR: f32 = 2.6;
const AWAY: f32 = NEAR * 1.145 / (0.33 * BONE);

#[derive(Component)]
struct Hen(usize);
#[derive(Component, Clone, Copy, PartialEq)]
enum Prop {
    Bone,
    Clog,
    Gourd,
}
/// Les bandes noires du cinéma, en haut et en bas.
#[derive(Component)]
struct Bar;

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (stage.before(daylight), perform, cues, film));
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let hidden = (Transform::default(), Visibility::Hidden);
    for k in 0..HOMES.len() {
        commands.spawn((Hen(k), piece(&library, &paints, ["chicken0", "chicken1", "chicken2"][k % 3], WHITE, WHITE), hidden));
    }
    for (what, model) in [(Prop::Bone, "bone"), (Prop::Clog, "clog"), (Prop::Gourd, "pumpkin")] {
        commands.spawn((what, piece(&library, &paints, model, WHITE, WHITE), hidden));
    }
    for top in [true, false] {
        let (edge, other) = if top { (px(0), auto()) } else { (auto(), px(0)) };
        let node =
            Node { position_type: PositionType::Absolute, width: percent(100), height: px(0), top: edge, bottom: other, ..default() };
        commands.spawn((Bar, node, BackgroundColor(Color::BLACK), GlobalZIndex(4), Pickable::IGNORE));
    }
}

/// Le plateau : la pierre, l'astre du moment, et de quel côté l'on regarde.
#[derive(Clone, Copy)]
struct Set<'a> {
    island: &'a Island,
    stone: Vec3,
    star: Vec3,
    front: Vec3,
    side: Vec3,
}

/// Un point de vue : d'où, vers où, et l'ouverture en degrés.
type Shot = (Vec3, Vec3, f32);

/// Une poule à un instant : où, vers où elle regarde, de combien elle a quitté le sol, le bec vers le bas, et la tête penchée.
struct Pose {
    at: Vec2,
    look: Vec2,
    up: f32,
    pitch: f32,
    roll: f32,
}

/// Passe par ces valeurs à ces instants.
fn keys(all: &[(f32, f32)], t: f32) -> f32 {
    let k = all.partition_point(|k| k.0 <= t);
    match (all.get(k.wrapping_sub(1)), all.get(k)) {
        (Some(a), Some(b)) => mix(a.1, b.1, smooth(a.0, b.0, t)),
        (a, b) => a.or(b).map_or(0.0, |k| k.1),
    }
}

/// Ce que fait la tête de l'inventrice : elle flaire, elle prend, elle frappe trois fois, elle lance.
const HEAD: [(f32, f32); 23] = [
    (ALIGNED, -0.3),
    (8.05, 0.0),
    (8.3, 0.7),
    (8.45, 0.15),
    (8.62, 0.75),
    (8.8, 0.05),
    (9.12, 0.05),
    (GRAB, 0.95),
    (9.6, -0.2),
    (9.78, -0.6),
    (HITS[0], 0.6),
    (10.1, 0.0),
    (10.45, -0.65),
    (HITS[1], 0.65),
    (10.85, 0.0),
    (11.25, -0.8),
    (11.48, -0.85),
    (HITS[2], 0.6),
    (11.9, 0.0),
    (13.05, 0.0),
    (13.32, 0.7),
    (TOSS, -0.75),
    (14.4, -0.45),
];

fn hen(k: usize, age: f32, leave: f32) -> Pose {
    let home = HOMES[k];
    let late = k as f32 * 0.37;
    let window = |a: f32, b: f32, soft: f32| smooth(a, a + soft, age) * (1.0 - smooth(b - soft, b, age));
    // Elles accourent de partout, sans se presser d'avoir l'air pressé.
    let come = smooth(0.2 + late * 0.6, 4.2 + late * 0.35, age);
    let far = (1.0 - come) * 8.0 + leave * 9.0;
    let run = (4.0 * come * (1.0 - come)).max((4.0 * leave * (1.0 - leave)).min(1.0)).sqrt();
    let beat = (age * 8.5 + k as f32 * 1.3).sin();
    let joy = window(11.75 + late * 0.12, 13.2, 0.25);
    // Prosternées, mais pas toutes au même rythme.
    let bow = window(5.0 + late * 0.12, 6.75, 0.35) * (0.95 + 0.2 * (age * 5.0 + k as f32).sin());
    let gape = window(ALIGNED - 0.1, 8.2, 0.15) + smooth(TOSS - 0.1, TOSS + 0.4, age) * (1.0 - smooth(BACK - 0.2, BACK, age));
    // Une fois l'affaire classée, elles picorent : c'est quand même le métier.
    let peck = (age * 0.35 + k as f32 * 0.29).fract();
    let idle = smooth(SHOW, SHOW + 1.0, age) * (1.0 - smooth(0.0, 0.05, leave));
    let graze = if peck < 0.4 { (peck * PI / 0.4 * 3.0).sin().abs() * 0.75 * idle } else { 0.0 };

    let mut p = Pose {
        at: home + home.normalize() * far,
        look: -home.normalize(),
        up: beat.abs() * (0.15 * run + 0.3 * joy),
        pitch: bow - 0.42 * gape + graze,
        roll: beat * (0.1 * run + 0.16 * joy),
    };
    let watch = if k == 0 { GOURD - home } else { HOMES[0] - home };
    let turn = smooth(IDEA - 0.35, IDEA + 0.35 + late * 0.2, age) * (1.0 - smooth(BACK - 0.3, BACK + 0.3, age));
    p.look = p.look.lerp(watch.normalize(), turn);
    if k == 0 && age > ALIGNED && age < BACK {
        p.pitch = keys(&HEAD, age);
        p.roll += 0.4 * window(8.72, 9.2, 0.15) - 0.3 * window(8.35, 8.62, 0.08);
        // Pour la citrouille, elle prend son élan.
        p.up += 0.42 * window(11.18, HITS[2] + 0.04, 0.2);
        p.at += watch.normalize() * 0.16 * window(11.3, 12.2, 0.25);
    } else if k > 0 {
        // Les autres essaient de comprendre, en penchant la tête d'un côté, puis de l'autre.
        p.roll += 0.3 * window(8.7, 11.4, 0.2) * if (age * 0.8 + late).fract() < 0.5 { 1.0 } else { -1.0 };
    }
    // Elles repartent comme elles sont venues.
    p.look = p.look.lerp(home.normalize(), smooth(0.0, 0.08, leave));
    p
}

impl<'a> Set<'a> {
    fn new(island: &'a Island, stone: Vec3, night: bool) -> Self {
        let star = if night { MOON } else { DUSK };
        let front = -star.with_y(0.0).normalize();
        Self { island, stone, star, front, side: vec3(front.z, 0.0, -front.x) }
    }
    fn on(&self, p: Vec2) -> Vec3 {
        let at = self.stone + self.front * p.x + self.side * p.y;
        at.with_y(self.island.ground(at.x, at.z))
    }
    fn hen(&self, k: usize, age: f32, leave: f32) -> Transform {
        let p = hen(k, age, leave);
        let look = self.front * p.look.x + self.side * p.look.y;
        let turn = Quat::from_rotation_y(look.x.atan2(look.z)) * Quat::from_rotation_x(p.pitch) * Quat::from_rotation_z(p.roll);
        let size = HEN * smooth(0.0, 0.5, age) * (1.0 - smooth(0.93, 1.0, leave));
        Transform::from_translation(self.on(p.at) + Vec3::Y * p.up).with_rotation(turn).with_scale(Vec3::splat(size.max(0.001)))
    }
    /// Vers où l'on regarde l'os : de face au départ, puis de plus en plus haut, jusqu'à côté de la lune.
    fn gaze(&self, age: f32) -> Vec3 {
        let f = smooth(TOSS + 0.1, CUT - 0.4, age);
        let from = (-self.front - self.side * 0.22 - Vec3::Y * 0.04).normalize();
        (from * (1.0 - f) + aside() * f).normalize()
    }
    /// L'os : par terre, dans un bec, puis en l'air. Après, ce n'est plus un os.
    fn bone(&self, age: f32) -> Option<Transform> {
        let lying = || {
            let way = self.side.lerp(self.front, 0.25);
            let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
            Transform::from_translation(self.on(LYING) + Vec3::Y * 0.06).with_rotation(turn).with_scale(Vec3::splat(BONE))
        };
        let held = |age: f32| {
            let hen = self.hen(0, age, 0.0);
            let turn = hen.rotation * Quat::from_rotation_y(-PI / 2.0) * Quat::from_rotation_z(0.12);
            Transform::from_translation(hen * vec3(0.0, 0.15, 0.17)).with_rotation(turn).with_scale(Vec3::splat(BONE))
        };
        let blend = |a: Transform, b: Transform, f: f32| Transform {
            translation: a.translation.lerp(b.translation, f),
            rotation: a.rotation.slerp(b.rotation, f),
            scale: a.scale,
        };
        match age {
            _ if age < TOSS => Some(blend(lying(), held(age), smooth(GRAB - 0.06, GRAB + 0.12, age))),
            _ if age < CUT => {
                let from = held(TOSS);
                // Bien plus lentement qu'une vraie chute : c'est du cinéma.
                let left = 1.0 - (age - TOSS) / (CUT - TOSS);
                let at = from.translation + Vec3::Y * 11.0 * (1.0 - left * left);
                let wheel = Transform::from_translation(at).with_rotation(wheel(self.gaze(age), age));
                Some(blend(Transform { translation: at, ..from }, wheel, smooth(TOSS, TOSS + 0.3, age)))
            }
            _ => None,
        }
    }
    /// D'où l'on filmait au moment du raccord.
    fn perch(&self) -> Vec3 {
        self.bone(CUT - 1e-4).map_or(self.stone, |b| b.translation) - aside() * NEAR
    }
    /// Le satellite : à la place de l'os, puis au loin, en passant devant la lune.
    fn clog(&self, age: f32) -> Option<Transform> {
        let t = age - CUT;
        if !(0.0..BACK - CUT).contains(&t) {
            return None;
        }
        let past = (MOON.normalize() * 2.0 - aside()).normalize();
        let f = smooth(0.0, 1.0, t / 7.4);
        let way = (aside() * (1.0 - f) + past * f).normalize();
        // Le nez dans le prolongement de l'os. Puis il roule sur lui-même, sans se presser.
        let nose = wheel(aside(), CUT) * Quat::from_rotation_y(PI / 2.0);
        let roll = t * t / (t + 0.8);
        let turn = Quat::from_axis_angle(Vec3::Y, roll * 0.16) * nose * Quat::from_rotation_z(roll * 0.42);
        let size = 1.0 - smooth(BACK - 0.4, BACK, age) * 0.999;
        Some(Transform::from_translation(self.perch() + way * (AWAY + 2.1 * roll)).with_rotation(turn).with_scale(Vec3::splat(size)))
    }
    /// La citrouille : entière, puis une couronne qui retombe sur la voisine d'en face.
    fn gourd(&self, age: f32, leave: f32) -> Transform {
        let whole = self.on(GOURD) + Vec3::Y * 0.17;
        if age < HITS[2] {
            return Transform::from_translation(whole).with_scale(Vec3::splat(0.55));
        }
        let host = self.hen(2, age, leave);
        let head = host * vec3(0.0, 0.225, 0.045);
        let f = ((age - HITS[2]) / 1.35).min(1.0);
        let arc = whole.lerp(head, f) + Vec3::Y * 1.5 * 4.0 * f * (1.0 - f);
        let turn = host.rotation * Quat::from_rotation_y(0.5) * Quat::from_rotation_x((1.0 - f) * TAU * 1.5 + 0.16);
        Transform::from_translation(arc).with_rotation(turn).with_scale(Vec3::splat(0.24) * host.scale.x / HEN)
    }

    /// Le montage.
    fn shot(&self, age: f32, night: bool) -> Shot {
        // La lune est bien plus haute que le soleil : on se recule, pour la voir tout entière, debout sur la pierre.
        let (line, aim, wide) = if night { (self.star - Vec3::Y * 0.106, 3.4, 62.0) } else { (self.star, 2.75, 52.0) };
        let axis = self.stone + under(line, 1.05);
        match age {
            // La pierre, l'astre, et rien qui bouge que lui. La lune, elle, ne bouge pas : c'est nous qui la découvrons.
            _ if age < IDEA => {
                let low = if night { 1.0 - smooth(1.2, ALIGNED, age) } else { 0.0 };
                (axis - self.front * low * 3.0 - Vec3::Y * low * 0.45, self.stone + Vec3::Y * aim, wide)
            }
            _ if age < TOSS - 0.1 => {
                let hen = self.on(HOMES[0]);
                let push = smooth(IDEA, TOSS, age) * 0.35;
                (hen + self.front * (2.5 - push) + self.side * 0.75 + Vec3::Y * 0.5, hen - self.side * 0.62 + Vec3::Y * 0.52, 46.0)
            }
            _ if age < CUT => {
                let bone = self.bone(age).map_or(self.stone, |b| b.translation);
                let fov = mix(46.0, 40.0, smooth(TOSS, CUT - 1.0, age));
                (bone - self.gaze(age) * NEAR, bone, fov)
            }
            _ if age < BACK => {
                let at = self.perch();
                let clog = self.clog(age).map_or(at, |c| c.translation);
                // Il nous échappe un peu : on le suit avec un temps de retard.
                let follow = (clog - at).normalize().lerp(MOON.normalize(), smooth(CUT + 0.4, CUT + 4.5, age) * 0.5);
                (at, at + follow, 40.0)
            }
            _ => {
                let f = smooth(BACK, SHOW + 0.5, age);
                (axis - self.front * f * 1.6 + Vec3::Y * f * 0.25, self.stone + Vec3::Y * (aim - 0.25 * f), wide - mix(2.0, 6.0, f))
            }
        }
    }
}

/// À côté de la lune, un peu plus bas : c'est là qu'est l'os quand il change.
fn aside() -> Vec3 {
    let m = MOON.normalize();
    (Quat::from_rotation_y(0.2) * m - Vec3::Y * 0.1).normalize()
}
/// L'os qui tourne, face à qui le regarde. Il tombe juste au raccord.
fn wheel(gaze: Vec3, age: f32) -> Quat {
    Transform::IDENTITY.looking_to(gaze, Vec3::Y).rotation * Quat::from_rotation_z(0.35 + (age - CUT) * TAU * 1.5)
}

/// À quel instant de l'aube en sont les poules, et de combien elles sont déjà reparties.
fn flock(party: &Party) -> Option<(f32, f32)> {
    let (s, age) = tale(party)?;
    match s.step {
        ..OPEN => Some((age, 0.0)),
        OPEN => Some((SHOW + age, ((age - GATE + 4.0) / 4.0).clamp(0.0, 1.0))),
        // Quelqu'un est entré dedans : elles en ont assez vu.
        TRIP if age < 4.0 => Some((SHOW + 20.0 + age, (age / 4.0).clamp(0.0, 1.0))),
        _ => None,
    }
}

/// Le ciel obéit à la scène : l'aube se rembobine, la nuit tombe pendant que l'os tourne.
fn stage(
    (party, land): (Res<Party>, Res<Land>),
    (mut hour, mut hush, eye): (ResMut<Hour>, ResMut<Hush>, Res<Eye>),
    mut was: Local<Option<f32>>,
) {
    let Some((s, age)) = tale(&party).filter(|(s, _)| s.step <= OPEN) else {
        *was = None;
        return;
    };
    let from = *was.get_or_insert(hour.phase);
    let night = s.step == MIDNIGHT;
    hour.staged = Some(match s.step {
        OPEN => mix(from, party.phase(), smooth(1.0, 8.0, age)),
        _ if night => mix(from, DARK, smooth(0.0, 2.2, age)),
        _ if age < 1.8 => mix(from, 0.80, smooth(0.0, 1.8, age)),
        _ if age < CUT => 0.80 + (RED - 0.80) * smooth(1.8, ALIGNED, age) + (DARK - RED) * smooth(TOSS, CUT - 0.5, age),
        _ => mix(DARK, RED, smooth(BACK, BACK + if eye.fixed.is_some() { 0.01 } else { 1.4 }, age)),
    });
    if s.step == OPEN {
        return;
    }
    if age >= BACK + 1.5 {
        // D'où il repartira, quand la pierre sera ouverte.
        *was = Some(hour.phase);
    }
    hush.ask(smooth(110.0, 40.0, eye.target.distance(stone(&land))));
}

/// Les poules, l'os, la citrouille et le sabot.
fn perform(
    (party, land): (Res<Party>, Res<Land>),
    mut hens: Query<(&Hen, &mut Transform, &mut Visibility)>,
    mut props: Query<(&Prop, &mut Transform, &mut Visibility), Without<Hen>>,
    mut night: Local<bool>,
) {
    if let Some((s, _)) = tale(&party).filter(|(s, _)| s.step < OPEN) {
        *night = s.step == MIDNIGHT;
    }
    let set = Set::new(&land.0, stone(&land), *night);
    let now = flock(&party);
    for (h, mut at, mut seen) in &mut hens {
        show(&mut seen, now.is_some());
        if let Some((age, leave)) = now {
            *at = set.hen(h.0, age, leave);
        }
    }
    for (what, mut at, mut seen) in &mut props {
        let place = now.and_then(|(age, leave)| match what {
            Prop::Bone => set.bone(age),
            Prop::Clog => set.clog(age),
            Prop::Gourd => Some(set.gourd(age, leave)),
        });
        show(&mut seen, place.is_some());
        if let Some(place) = place {
            *at = place;
        }
    }
}

/// Ce que l'on entend, et ce qui vole en éclats.
fn cues(
    (party, land, eye): (Res<Party>, Res<Land>, Res<Eye>),
    mut specks: ResMut<Specks>,
    mut play: MessageWriter<Play>,
    mut last: Local<(u32, f32)>,
) {
    let Some((s, age)) = tale(&party).filter(|(s, _)| s.step < OPEN) else { return };
    let was = if last.0 == s.since { last.1 } else { age.min(0.0) - 0.01 };
    *last = (s.since, age);
    // On n'attrape pas une musique en route.
    if age - was > 1.0 {
        return;
    }
    let now = |t: f32| was < t && t <= age;
    let set = Set::new(&land.0, stone(&land), s.step == MIDNIGHT);
    if now(0.0) {
        let near = eye.target.distance(set.stone) < AUDIENCE;
        play.write(if near { Play::new(Noise::Dawn) } else { Play::at(Noise::Dawn, set.stone + Vec3::Y * 3.0) });
    }
    for k in 0..HOMES.len() {
        let t = k as f32;
        let at = set.on(HOMES[k]);
        if now(1.4 + t * 0.52) || now(12.0 + t * 0.17) {
            play.write(Play::at(Noise::Cluck, at).loud(0.45).speed(0.9 + 0.07 * t));
        }
    }
    // La caméra est au ras de l'herbe : des miettes, et surtout pas de fumée.
    let mut burst = |at: Vec3, n: usize, force: f32, colors: &[u32]| {
        for _ in 0..n {
            let mut one = |a: f32, b: f32| specks.dice.range(a, b);
            let way = vec3(one(-1.0, 1.0), one(0.4, 1.7), one(-1.0, 1.0));
            let (size, turn) = (one(0.05, 0.12), one(-9.0, 9.0));
            let color = *specks.dice.pick(colors);
            let mut s = Speck::new(Sort::Petal, at, size * force.sqrt(), 1.5, color);
            (s.vel, s.fall, s.drag, s.spin) = (way * 2.6 * force, 7.5, 0.6, turn);
            specks.add(s);
        }
    };
    let tip = set.on(HOMES[0].lerp(GOURD, 0.75));
    for t in [HITS[0], HITS[1]] {
        if now(t) {
            play.write(Play::at(Noise::Tok, tip).speed(if t == HITS[0] { 1.0 } else { 1.12 }));
            burst(tip, 9, 0.5, &[0xa7b054, 0xd9c98a, 0x8a6f48]);
        }
    }
    if now(HITS[2]) {
        let at = set.on(GOURD) + Vec3::Y * 0.22;
        play.write(Play::at(Noise::Splat, at));
        play.write(Play::at(Noise::Tok, at).speed(0.8));
        burst(at, 40, 1.0, &[0xf5891f, 0xf5891f, 0xe06a12, 0xffb347]);
        burst(at, 14, 0.6, &[0xfff2c4]);
    }
    if now(TOSS) {
        play.write(Play::at(Noise::Whoosh, set.on(HOMES[0])));
    }
}

/// La caméra, pour ceux qui étaient là au début. Le moindre pas la rend.
fn film(
    time: Res<Time>,
    (party, land, menu, hero): (Res<Party>, Res<Land>, Res<Menu>, Res<Hero>),
    mut eye: ResMut<Eye>,
    mut bars: Query<&mut Node, With<Bar>>,
    // Le montage que l'on regarde, ou que l'on a déjà quitté ; le dernier plan ; et la hauteur des bandes.
    (mut seat, mut last, mut wide): (Local<(u32, bool)>, Local<Option<(Vec3, Vec3)>>, Local<f32>),
) {
    let now = tale(&party).filter(|(s, _)| s.step < OPEN);
    if let Some((s, age)) = now.filter(|n| n.0.since != seat.0 && menu.page == Page::Play) {
        let near = hero.walker.at.distance(stone(&land)) < AUDIENCE;
        *seat = (s.since, near && age < 1.5 && eye.fixed.is_none());
        if seat.1 {
            eye.glide(1.1);
        }
    }
    // Un pas, un choc ou un défi qui nous emmène ailleurs.
    let gone = hero.walker.vel.with_y(0.0).length() > 1.2 || hero.stun > 0.0;
    let gone = gone && now.is_some_and(|n| n.1 > 1.6) || hero.walker.at.distance(stone(&land)) > AUDIENCE + 6.0;
    // Quelqu'un d'autre a pu prendre la caméra entre-temps : la cérémonie, le menu. Alors, on la lui laisse.
    let ours = eye.fixed.is_some() && eye.fixed == *last;
    if seat.1 && (now.is_none() || gone || menu.page != Page::Play || (last.is_some() && !ours)) {
        seat.1 = false;
        if ours {
            eye.glide(1.3);
            eye.fixed = None;
        }
        // Le titre et la cérémonie règlent aussi l'ouverture. Une pause, non.
        if ours || menu.page == Page::Play {
            eye.fov = Eye::default().fov;
        }
    }
    *last = now.filter(|_| seat.1).map(|(s, age)| {
        let night = s.step == MIDNIGHT;
        let (from, to, fov) = Set::new(&land.0, stone(&land), night).shot(age, night);
        (eye.fixed, eye.fov) = (Some((from, to)), fov);
        (from, to)
    });
    let want = seat.1 as u8 as f32;
    *wide += (want - *wide) * (1.0 - (-5.0 * time.delta_secs()).exp());
    for mut bar in &mut bars {
        let height = percent((*wide * 12.0 * 50.0).round() / 50.0);
        if bar.height != height {
            bar.height = height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::sky;
    use world::beyond::TALL;

    fn sets(island: &Island) -> [(Set<'_>, bool); 2] {
        let stone = island.spot("secret0").at;
        [false, true].map(|night| (Set::new(island, stone, night), night))
    }

    /// La ligne de vue est écrite dans `world`, le ciel ici : ils doivent dire la même chose.
    #[test]
    fn the_sun_and_the_moon_sit_on_the_stone() {
        let dusk = sky::light(RED, false).0;
        assert!(dusk.sun.xyz().dot(DUSK.normalize()) > 0.9999, "{}", dusk.sun);
        assert!(dusk.sun_col.xyz().length() > 0.5, "il éclaire encore");
        assert!(sky::light(DARK, false).0.moon.xyz().dot(MOON.normalize()) > 0.9999);
        let island = Island::new();
        for (set, night) in sets(&island) {
            let (eye, _, _) = set.shot(ALIGNED + 0.3, night);
            let (top, star) = ((set.stone + Vec3::Y * TALL - eye).normalize(), set.star.normalize());
            let above = (star.y.asin() - top.y.asin()).to_degrees();
            assert!(top.with_y(0.0).normalize().dot(star.with_y(0.0).normalize()) > 0.9995, "l'astre est à côté de la pierre");
            // Le soleil s'y pose à moitié ; la lune, tout entière.
            assert!(if night { (4.0..8.0).contains(&above) } else { above.abs() < 1.5 }, "l'astre est à {above}° du sommet");
            // On l'a d'abord cachée derrière la pierre.
            let (eye, _, _) = set.shot(1.0, night);
            assert!(!night || (set.stone + Vec3::Y * TALL - eye).normalize().y > star.y + 0.04);
        }
    }

    /// Le raccord : même endroit de l'image, même taille, même inclinaison.
    #[test]
    fn the_bone_becomes_the_clog_without_moving() {
        let island = Island::new();
        for (set, night) in sets(&island) {
            let (bone, clog) = (set.bone(CUT - 0.001).unwrap(), set.clog(CUT).unwrap());
            let ((a, _, wide), (b, _, close)) = (set.shot(CUT - 0.001, night), set.shot(CUT, night));
            assert!(a.distance(b) < 0.1 && (wide - close).abs() < 1.0);
            let (to, too) = (bone.translation - a, clog.translation - b);
            assert!(to.normalize().dot(too.normalize()) > 0.9995);
            let (small, big) = (0.33 * BONE / to.length(), 1.145 / too.length());
            assert!((small / big - 1.0).abs() < 0.05, "{small} puis {big}");
            assert!((bone.rotation * Vec3::X).dot(clog.rotation * Vec3::Z).abs() > 0.99, "ils ne sont pas dans le même sens");
            assert!(set.bone(CUT).is_none() && set.clog(CUT - 0.01).is_none());
        }
    }

    #[test]
    fn he_passes_in_front_of_the_moon() {
        let island = Island::new();
        for (set, _) in sets(&island) {
            let nearest = (0..60)
                .filter_map(|k| set.clog(CUT + k as f32 * 0.1))
                .map(|c| (c.translation - set.perch()).normalize().dot(MOON.normalize()));
            assert!(nearest.fold(0.0, f32::max) > 0.995);
        }
    }

    /// Elles arrivent, s'arrêtent devant la pierre sans se marcher dessus, et la regardent toutes quand le soleil y est.
    #[test]
    fn hens_know_their_places() {
        for k in 0..HOMES.len() {
            assert!(HOMES[k].distance(vec2(1.6, 0.0)) > 1.5, "la poule {k} est dans les pieds de l'enfant");
            assert!((0..k).all(|j| HOMES[j].distance(HOMES[k]) > 0.8));
            assert!(hen(k, 0.0, 0.0).at.distance(HOMES[k]) > 6.0 && hen(k, ALIGNED, 0.0).at.distance(HOMES[k]) < 0.1);
            assert!(hen(k, ALIGNED + 0.3, 0.0).look.normalize().dot(-HOMES[k].normalize()) > 0.95);
            assert!(hen(k, SHOW + 20.0, 1.0).at.length() > 8.0, "elles repartent");
        }
        assert!(hen(1, 6.0, 0.0).pitch > 0.7, "elles se prosternent");
        assert!(HITS.iter().all(|t| hen(0, *t, 0.0).pitch > 0.4 && hen(0, *t - 0.15, 0.0).pitch < 0.0), "elle frappe en mesure");
    }

    #[test]
    fn the_camera_never_goes_underground() {
        let island = Island::new();
        for (set, night) in sets(&island) {
            for k in 0..260 {
                let (from, to, _) = set.shot(k as f32 * 0.1, night);
                let high = from.y - island.ground(from.x, from.z);
                assert!(high > 0.2 && from.distance(to) > 0.5, "à {} s, la caméra est à {high} m du sol", k as f32 * 0.1);
            }
        }
    }
}
