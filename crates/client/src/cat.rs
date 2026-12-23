//! Les chats, muscle par muscle. L'hôte dit où est le chat et de quelle humeur il est ; tout le reste se passe ici :
//! les quatre pattes trouvent le sol, le dos se plie, la queue suit, et les yeux vont où il se passe quelque chose.
//!
//! Tout se mesure dans le repère du modèle, `SIZE` fois plus petit que le monde : une posture (`Frame`) dit où sont les
//! os, et `rig` en tire la place de chaque pièce. D'une humeur à l'autre, on fond une posture dans la suivante.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{BodyId, Item, Mood, PlayerId, State};
use world::noise::{hash, mix, smooth};

use crate::casino::Shining;
use crate::cast::{Body, Crowd};
use crate::eye::Eye;
use crate::limbs::{bones, reach};
use crate::look::library::{Library, piece};
use crate::look::sky::darkness;
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Paints};
use crate::party::Party;
use crate::rig::Figure;
use crate::scenery::Gull;
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

/// Les mêmes longueurs que dans `tools/models/cat.ts` : épaule, coude, poignet ; hanche, genou, jarret, bout du pied.
const FORE: [f32; 2] = [0.15, 0.145];
const HIND: [f32; 2] = [0.145, 0.145];
const HOCK: f32 = 0.105;
/// Le poignet, au-dessus du sol.
const WRIST: f32 = 0.034;
const LINK: f32 = 0.085;
const TAIL: usize = 6;
const EYE: Vec3 = vec3(0.044, 0.047, 0.022);
/// L'échelle du modèle : `Item::Cat.look()`.
const SIZE: f32 = 0.8;
/// Où on le tient, dans le repère du buste : sous les bras, contre soi.
const LAP: Vec3 = vec3(0.0, 0.1, 0.17);
/// Au-delà, un chat n'est plus qu'une tache assise.
const DETAIL: f32 = 48.0;

/// Les pièces, dans l'ordre où `rig` les place. Les paires vont de gauche à droite.
const PIECES: [&str; 37] = [
    "hips", "belly", "chest", "neck", "collar", "medal", "head", "jaw", "ear0", "ear1", "eye", "eye", "pupil", "pupil", "lid", "lid",
    "arm", "forearm", "paw", "arm", "forearm", "paw", "thigh", "shin", "hock", "paw", "thigh", "shin", "hock", "paw", "tail", "tail",
    "tail", "tail", "tail", "tip", "grin",
];
const HEAD: usize = 6;
const GRIN: usize = 36;

/// Pelage, ventre et chaussettes, yeux, collier.
fn coat(item: Item) -> [u32; 4] {
    match item {
        Item::BlackCat => [0x3a3542, 0x4a4454, 0xffd23e, 0x7a4fd0],
        Item::GreyCat => [0xa9a7b0, 0xfbf7ef, 0x74c8e8, 0x3f9a5a],
        _ => [0xef9a3c, 0xfff3dd, 0xa8d64e, 0xd8362e],
    }
}

/// Une posture.
#[derive(Clone, Copy)]
struct Frame {
    hips: (Vec3, Quat),
    chest: (Vec3, Quat),
    /// De combien le milieu du dos s'écarte de la ligne droite.
    arch: Vec3,
    head: (Vec3, Quat),
    /// Les poignets, puis le bout des pattes arrière ; et leur bascule.
    fore: [Vec3; 2],
    hind: [Vec3; 2],
    tip: [f32; 4],
    /// L'inclinaison du jarret : 0 debout, un quart de tour quand il est assis dessus.
    heel: [f32; 2],
    /// Lacet et tangage de chaque maillon de la queue, par rapport au précédent.
    tail: [Vec2; TAIL],
    lid: f32,
    jaw: f32,
    /// Couchées en arrière, puis écartées.
    ear: Vec2,
    /// La part de la tête qui suit ce qu'il regarde.
    heed: f32,
    fluff: f32,
}

fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

impl Frame {
    fn mix(&self, to: &Frame, f: f32) -> Frame {
        let bone = |a: (Vec3, Quat), b: (Vec3, Quat)| (a.0.lerp(b.0, f), a.1.slerp(b.1, f));
        let pair = |a: [Vec3; 2], b: [Vec3; 2]| [a[0].lerp(b[0], f), a[1].lerp(b[1], f)];
        Frame {
            hips: bone(self.hips, to.hips),
            chest: bone(self.chest, to.chest),
            arch: self.arch.lerp(to.arch, f),
            head: bone(self.head, to.head),
            fore: pair(self.fore, to.fore),
            hind: pair(self.hind, to.hind),
            tip: std::array::from_fn(|k| mix(self.tip[k], to.tip[k], f)),
            heel: std::array::from_fn(|k| mix(self.heel[k], to.heel[k], f)),
            tail: std::array::from_fn(|k| self.tail[k].lerp(to.tail[k], f)),
            lid: mix(self.lid, to.lid, f),
            jaw: mix(self.jaw, to.jaw, f),
            ear: self.ear.lerp(to.ear, f),
            heed: mix(self.heed, to.heed, f),
            fluff: mix(self.fluff, to.fluff, f),
        }
    }
    /// Descend tout le corps d'un cran, pattes au sol.
    fn sink(&mut self, front: f32, back: f32) {
        self.chest.0.y -= front;
        self.head.0.y -= front;
        self.hips.0.y -= back;
    }
}

/// Une queue qui monte de tant, se courbe de tant par maillon, et bat la mesure.
fn tail(rise: f32, curl: f32, side: f32, beat: f32) -> [Vec2; TAIL] {
    std::array::from_fn(|k| {
        let whip = beat * (0.35 + 0.13 * k as f32);
        if k == 0 { vec2(side * 0.4 + whip, rise) } else { vec2(side + whip, curl) }
    })
}

/// Ce qu'il faut savoir pour prendre la pose.
#[derive(Clone, Copy, Default)]
struct Now {
    /// L'heure, et depuis quand il a cette humeur.
    t: f32,
    since: f32,
    /// L'allure en longueurs de modèle par seconde, et où en est le pas.
    pace: f32,
    phase: f32,
    /// Vitesse verticale.
    rise: f32,
    seed: f32,
}

/// Debout, au pas, au trot ou au galop : c'est l'allure qui choisit.
fn gait(x: &Now) -> Frame {
    let v = x.pace;
    let (go, trot, run) = (smooth(0.05, 0.7, v), smooth(2.1, 3.0, v), smooth(4.2, 5.6, v));
    let long = cycle(v);
    let stay = mix(0.29, 0.34, run);
    let down = (stay / long).min(0.62);
    // Au pas, les pattes se posent une à une ; au trot, en diagonale ; au galop, l'arrière puis l'avant.
    let beat = [mix(mix(0.25, 0.5, trot), 0.5, run), mix(mix(0.75, 1.0, trot), 0.62, run), 0.0, mix(0.5, 0.1, run)];
    let lift = mix(mix(0.05, 0.075, trot), 0.1, run);
    let step = |k: usize| {
        let at = (x.phase - beat[k]).rem_euclid(1.0);
        if at < down {
            let u = at / down;
            return vec3(0.0, stay * 0.5 - long * at, 0.75 * smooth(0.55, 1.0, u)) * go;
        }
        let u = (at - down) / (1.0 - down);
        vec3(lift * (PI * u.powf(0.8)).sin(), stay * (smooth(0.0, 1.0, u) - 0.5), mix(1.15, -0.1, smooth(0.0, 0.85, u))) * go
    };
    let s = [0, 1, 2, 3].map(step);
    let foot = |x: f32, z: f32, s: Vec3| vec3(x, WRIST + s.x, z + s.y);
    let two = (TAU * 2.0 * x.phase).cos();
    let one = TAU * (x.phase - 0.06);
    // Le dos se plie et se détend au galop, et ondule à peine au pas.
    let (bob, coil) = (0.008 * go * (1.0 - run) * two, run * one.cos());
    let breath = (x.t * 2.0 + x.seed).sin();
    let sway = (TAU * x.phase).sin() * go * (1.0 - run);
    let lash = (x.t * 1.3 + x.seed).sin();
    let mut f = Frame {
        hips: (
            vec3(0.006 * sway, 0.345 - 0.012 * go + bob + 0.035 * coil, -0.165 + 0.035 * coil),
            ry(0.1 * sway) * rx(0.16 * run * one.sin()),
        ),
        chest: (
            vec3(-0.006 * sway, 0.36 - 0.022 * go - bob - 0.02 * coil, 0.13 - 0.03 * coil),
            ry(-0.1 * sway) * rx(0.12 * run * one.sin()),
        ),
        arch: Vec3::Y * (0.03 * coil + 0.004 * breath),
        head: (vec3(0.0, 0.475 - 0.02 * go - 0.045 * run + 0.4 * bob, 0.245 + 0.02 * go + 0.03 * run), rx(0.1 * run)),
        fore: [foot(-0.05, 0.145, s[0]), foot(0.05, 0.145, s[1])],
        hind: [foot(-0.056, -0.17, s[2]), foot(0.056, -0.17, s[3])],
        tip: s.map(|s| s.z),
        heel: [s[2], s[3]].map(|s| 0.5 + 0.55 * s.z),
        tail: tail(mix(0.55, 0.15, run), mix(0.24, 0.03, run), 0.05 * lash, mix(0.1, 0.05, run) * lash + 0.1 * sway),
        lid: 0.03,
        jaw: 0.0,
        ear: vec2(0.12 * run, 0.0),
        heed: 0.75 - 0.35 * run,
        fluff: 1.0,
    };
    // En bout de queue, le point d'interrogation d'un chat content.
    f.tail[TAIL - 2].y -= 0.75 * (1.0 - run);
    f.tail[TAIL - 1].y -= 0.75 * (1.0 - run);
    f
}

/// Ce que le corps parcourt en un tour de pattes.
fn cycle(v: f32) -> f32 {
    0.5 + 0.24 * (v - 1.6).max(0.0)
}

fn sitting(x: &Now) -> Frame {
    let breath = (x.t * 2.1 + x.seed).sin();
    let flick = (x.t * 0.9 + x.seed * 3.0).sin();
    Frame {
        hips: (vec3(0.0, 0.128, -0.1), rx(-0.75)),
        chest: (vec3(0.0, 0.305 + 0.003 * breath, 0.03), rx(-1.0)),
        arch: vec3(0.0, 0.0, -0.02),
        head: (vec3(0.0, 0.45 + 0.004 * breath, 0.06), Quat::IDENTITY),
        fore: [vec3(-0.05, WRIST, 0.13), vec3(0.05, WRIST, 0.13)],
        hind: [vec3(-0.112, WRIST, 0.075), vec3(0.112, WRIST, 0.075)],
        tip: [0.0; 4],
        heel: [1.5; 2],
        // Ramenée devant les pattes ; seul le bout s'agite.
        tail: std::array::from_fn(|k| {
            let whip = if k > 3 { 0.3 * flick.powi(3) } else { 0.0 };
            if k == 0 { vec2(0.45, 0.2) } else { vec2(0.6 + whip, 0.0) }
        }),
        lid: 0.04,
        jaw: 0.0,
        ear: Vec2::ZERO,
        heed: 1.0,
        fluff: 1.0,
    }
}

/// Aplati, l'arrière-train qui frétille : quelque chose va bondir.
fn crouching(x: &Now, mut f: Frame) -> Frame {
    let wiggle = (x.t * 21.0).sin() * 0.014 * smooth(0.12, 0.3, x.since);
    f.sink(0.16, 0.12);
    f.hips.0.x += wiggle;
    f.hips.1 *= rz(wiggle * 6.0) * rx(0.12);
    f.chest.1 *= rx(-0.05);
    f.head.0 += vec3(0.0, -0.05, 0.05);
    f.fore[0].z += 0.03;
    f.fore[1].z += 0.045;
    f.hind[0].z += 0.05;
    f.hind[1].z += 0.04;
    f.heel = [1.25; 2];
    f.tail = tail(0.1, 0.02, 0.0, 0.32 * (x.t * 9.0).sin());
    f.ear = vec2(-0.15, 0.0);
    f.lid = 0.0;
    f.heed = 1.0;
    f
}

/// Une patte à la bouche, puis derrière l'oreille. Et on recommence.
fn washing(x: &Now) -> Frame {
    let mut f = sitting(x);
    let turn = x.since % 5.0;
    let lick = (x.t * 11.0).sin();
    let ear = smooth(2.7, 3.1, turn) * (1.0 - smooth(4.6, 5.0, turn));
    // La patte passe de haut en bas sur l'oreille.
    let rub = 0.5 + 0.5 * (x.t * 6.5).sin();
    let mouth = vec3(0.012, 0.42 + 0.014 * lick, 0.305);
    let behind = vec3(0.1, mix(0.5, 0.66, rub), mix(0.25, 0.13, rub));
    let up = smooth(0.0, 0.35, x.since);
    f.fore[1] = f.fore[1].lerp(mouth.lerp(behind, ear), up);
    f.tip[1] = mix(0.0, mix(2.5, 2.4, ear), up);
    f.chest.0.x -= 0.02;
    f.head.0 += vec3(-0.012, -0.012, 0.01);
    f.head.1 = ry(mix(0.1, -0.35, ear)) * rx(mix(0.24 + 0.1 * lick, 0.3 + 0.12 * rub, ear)) * rz(-0.28 * ear);
    f.jaw = (1.0 - ear) * (0.24 + 0.12 * lick) * up;
    f.lid = 1.0;
    f.ear = vec2(0.25 * ear, 0.1);
    f.heed = 0.0;
    f
}

/// L'avant s'incline, l'arrière monte, tout craque ; puis une patte arrière, pour la forme.
fn stretching(x: &Now) -> Frame {
    let mut f = gait(&Now { pace: 0.0, ..*x });
    let bow = smooth(0.0, 0.5, x.since) * (1.0 - smooth(1.35, 1.75, x.since));
    let yawn = smooth(0.35, 0.7, x.since) * (1.0 - smooth(1.1, 1.4, x.since));
    let kick = smooth(1.5, 1.85, x.since) * (1.0 - smooth(2.1, 2.4, x.since));
    f.chest.0 += vec3(0.0, -0.2, -0.02) * bow + vec3(0.0, -0.01, 0.05) * kick;
    f.chest.1 *= rx(0.32 * bow);
    f.hips.0 += vec3(0.0, 0.035, 0.0) * bow + vec3(0.0, 0.0, 0.03) * kick;
    f.hips.1 *= rx(0.22 * bow);
    f.arch.y -= 0.05 * bow;
    f.head.0 += vec3(0.0, -0.17, 0.02) * bow;
    f.head.1 = rx(-0.5 * yawn);
    for foot in &mut f.fore {
        foot.z += 0.15 * bow;
    }
    f.hind[1] += vec3(0.01, 0.07, -0.16) * kick;
    f.tip[3] = 1.5 * kick;
    f.heel[1] = mix(f.heel[1], 1.45, kick);
    f.jaw = 0.95 * yawn;
    f.lid = 0.97 * yawn.max(0.4 * bow);
    f.ear = vec2(0.45 * yawn, 0.25 * yawn);
    f.tail = tail(0.9, 0.17, 0.0, 0.05 * (x.t * 8.0).sin());
    f.heed = 1.0 - bow.max(kick);
    f
}

/// En boule, le nez dans la queue.
fn asleep(x: &Now) -> Frame {
    let breath = (x.t * 1.5 + x.seed).sin();
    // De temps en temps, une oreille ou une patte rêve.
    let dream = smooth(0.93, 0.98, (x.t * 0.11 + x.seed).sin()) * (x.t * 26.0).sin();
    Frame {
        hips: (vec3(-0.095, 0.112 + 0.004 * breath, -0.07), ry(1.75) * rz(-0.18)),
        chest: (vec3(0.095, 0.108 + 0.004 * breath, 0.055), ry(-0.15) * rz(-0.2)),
        arch: vec3(0.055, 0.012 + 0.009 * breath, -0.07),
        head: (vec3(0.045, 0.09 + 0.004 * breath, 0.175), ry(-1.35) * rx(0.3) * rz(0.18)),
        fore: [vec3(-0.005, WRIST, 0.12), vec3(0.045, WRIST + 0.004 * dream, 0.2)],
        hind: [vec3(-0.03, WRIST, 0.03), vec3(-0.015, WRIST, 0.075)],
        tip: [0.5; 4],
        heel: [1.5; 2],
        tail: std::array::from_fn(|k| if k == 0 { vec2(0.75, -0.2) } else { vec2(0.42 + 0.02 * dream, 0.0) }),
        lid: 1.0,
        jaw: 0.0,
        ear: vec2(0.18 + 0.2 * dream.max(0.0), 0.12),
        heed: 0.0,
        fluff: 1.0,
    }
}

/// Pétrir, c'est sérieux : une patte, l'autre, les yeux mi-clos.
fn kneading(x: &Now) -> Frame {
    let mut f = gait(&Now { pace: 0.0, ..*x });
    let k = (x.t * 5.2).sin();
    f.sink(0.07 - 0.008 * k.abs(), 0.13);
    f.hips.1 = rx(-0.25);
    f.hind = [vec3(-0.085, WRIST, -0.12), vec3(0.085, WRIST, -0.12)];
    f.heel = [1.4; 2];
    for (n, k) in [k, -k].into_iter().enumerate() {
        f.fore[n].y += 0.05 * k.max(0.0);
        f.fore[n].z += 0.03;
        f.tip[n] = 0.7 * k.max(0.0);
    }
    f.chest.1 = rz(0.06 * k);
    f.head.0 += vec3(0.008 * k, -0.03, 0.01);
    f.head.1 = rx(0.14) * rz(0.05 * k);
    f.lid = 1.0;
    f.ear = vec2(0.1, 0.12);
    f.tail = tail(0.2, 0.1, 0.12, 0.06 * (x.t * 1.4).sin());
    f.heed = 0.25;
    f
}

/// Dressé, une patte tendue vers ce qu'il veut.
fn begging(x: &Now) -> Frame {
    let mut f = sitting(x);
    let sway = (x.t * 2.3).sin();
    let pat = 0.5 + 0.5 * (x.t * 7.0).sin();
    f.hips = (vec3(0.008 * sway, 0.155, -0.07), rx(-1.25));
    f.chest = (vec3(0.014 * sway, 0.435, -0.03), rx(-1.42));
    f.head.0 = vec3(0.016 * sway, 0.59, -0.005);
    f.hind = [vec3(-0.1, WRIST, 0.07), vec3(0.1, WRIST, 0.07)];
    f.fore = [vec3(-0.055, 0.35, 0.13), vec3(0.06, mix(0.42, 0.56, pat), mix(0.17, 0.215, pat))];
    f.tip = [1.7, 0.5 - 0.6 * pat, 0.0, 0.0];
    f.tail = tail(0.35, 0.02, 0.05, 0.22 * (x.t * 3.0).sin());
    f.lid = 0.0;
    f.jaw = 0.12 * smooth(0.6, 1.0, (x.t * 1.1).sin());
    f.ear = vec2(-0.1, 0.0);
    f
}

fn eating(x: &Now) -> Frame {
    let mut f = gait(&Now { pace: 0.0, ..*x });
    let chew = (x.t * 13.0).sin();
    // Un coup de tête de temps en temps, pour arracher.
    let tug = smooth(0.7, 1.0, (x.t * 2.6).sin());
    f.sink(0.135, 0.05);
    f.chest.1 = rx(0.3);
    f.head = (vec3(0.03 * tug, 0.2 + 0.03 * tug, 0.33), rx(0.62 - 0.25 * tug) * ry(0.3 * tug) * rz(0.12 * chew * tug));
    f.fore[0].z += 0.01;
    f.fore[1].z -= 0.05;
    f.jaw = 0.22 + 0.16 * chew;
    // Il ferme les yeux de plaisir, et vérifie que personne n'approche.
    f.lid = mix(1.0, 0.06, tug);
    f.ear = vec2(0.2, 0.1);
    f.tail = tail(-0.25, 0.1, 0.1, 0.05 * (x.t * 1.8).sin());
    f.heed = 0.0;
    f
}

/// En l'air : on se ramasse, on s'étire, et les pattes cherchent déjà le sol.
fn leaping(x: &Now) -> Frame {
    let mut f = gait(&Now { pace: 0.0, ..*x });
    // 1 en montant, -1 en tombant.
    let up = (x.rise / 4.5).clamp(-1.0, 1.0);
    let (rise, fall) = (up.max(0.0), (-up).max(0.0));
    f.chest.0 += vec3(0.0, 0.05 * rise - 0.03 * fall, 0.03);
    f.hips.0 += vec3(0.0, -0.03 * rise + 0.03 * fall, -0.02 * rise + 0.02 * fall);
    f.chest.1 = rx(-0.3 * rise + 0.25 * fall);
    f.hips.1 = rx(-0.25 * rise + 0.2 * fall);
    f.arch.y = 0.045 * fall - 0.01 * rise;
    f.head.0 += vec3(0.0, 0.03 * rise - 0.05 * fall, 0.03);
    f.head.1 = rx(-0.2 * rise + 0.35 * fall);
    for k in 0..2 {
        f.fore[k] += vec3(0.0, 0.16 * rise + 0.01 * fall, 0.13 * rise + 0.08 * fall);
        f.hind[k] += vec3(0.0, 0.02 * rise + 0.08 * fall, -0.14 * rise + 0.1 * fall);
        f.tip[k] = 0.8 * rise - 0.35 * fall;
        f.tip[k + 2] = 1.3 * rise - 0.2 * fall;
        f.heel[k] = 1.1 * rise + 0.8 * fall;
    }
    f.tail = tail(mix(0.15, 1.0, fall), 0.1 * fall, 0.0, 0.12 * (x.t * 13.0).sin() * fall);
    f.lid = 0.0;
    f.ear = vec2(0.3, 0.05);
    f.heed = 0.3;
    f
}

/// Assis, il tapote. Une fois, deux fois. Pour voir.
fn pawing(x: &Now) -> Frame {
    let mut f = sitting(x);
    let tap = (x.t * 8.5).sin();
    let out = smooth(0.0, 0.25, x.since);
    f.chest.0 += vec3(-0.012, -0.015, 0.03) * out;
    f.head.0 += vec3(-0.01, -0.02, 0.035) * out;
    f.fore[1] = f.fore[1].lerp(vec3(0.045, 0.2 + 0.055 * tap, 0.34 + 0.02 * tap), out);
    f.tip[1] = (0.35 - 0.4 * tap) * out;
    f.lid = 0.0;
    f.tail[4].x += 0.2 * (x.t * 7.0).sin();
    f.tail[5].x += 0.3 * (x.t * 7.0).sin();
    f
}

/// Le gros dos : de profil, on fait deux fois sa taille.
fn hissing(x: &Now) -> Frame {
    let mut f = gait(&Now { pace: 0.0, ..*x });
    let shiver = (x.t * 38.0).sin() * 0.003;
    let aside = ry(0.75);
    f.hips = (aside * vec3(shiver, 0.375, -0.105), aside * rx(-0.6));
    f.chest = (aside * vec3(-shiver, 0.37, 0.1), aside * rx(0.55));
    f.arch = Vec3::Y * 0.066;
    f.head = (aside * vec3(0.0, 0.42, 0.215), ry(0.15) * rx(0.12));
    f.fore = [aside * vec3(-0.035, WRIST, 0.095), aside * vec3(0.035, WRIST, 0.115)];
    f.hind = [aside * vec3(-0.035, WRIST, -0.1), aside * vec3(0.035, WRIST, -0.08)];
    f.heel = [0.2; 2];
    f.tail = tail(1.15, 0.12, 0.03, 0.06 * (x.t * 15.0).sin());
    f.lid = 0.16;
    f.jaw = 0.62 + 0.05 * (x.t * 31.0).sin();
    f.ear = vec2(0.95, 0.65);
    f.heed = 0.5;
    f.fluff = 1.13;
    f
}

/// Tenu sous les bras, tout le reste pend. Longtemps.
fn dangling(x: &Now) -> Frame {
    let swing = (x.t * 2.0 + x.seed).sin();
    let legs = |s: f32, d: f32| vec3(s * 0.062 + 0.015 * swing, -0.185 + d, 0.05 + 0.012 * swing);
    Frame {
        hips: (vec3(0.012 * swing, 0.13, 0.03), rz(0.05 * swing) * rx(-1.45)),
        chest: (vec3(0.0, 0.43, 0.02), rx(-1.4)),
        arch: vec3(0.006 * swing, 0.0, 0.025),
        head: (vec3(0.0, 0.565, 0.055), rx(0.06)),
        fore: [vec3(-0.115, 0.42, 0.24), vec3(0.115, 0.42, 0.24)],
        hind: [legs(-1.0, 0.0), legs(1.0, 0.02)],
        tip: [1.0, 1.0, 1.35, 1.35],
        heel: [0.35; 2],
        tail: std::array::from_fn(|k| if k == 0 { vec2(0.1 * swing, 0.1) } else { vec2(0.05 * swing, if k > 3 { 0.35 } else { 0.0 }) }),
        lid: 0.3,
        jaw: 0.0,
        ear: vec2(0.15, 0.45),
        heed: 0.8,
        fluff: 1.0,
    }
}

fn pose(mood: Mood, held: bool, x: &Now) -> Frame {
    if held {
        return dangling(x);
    }
    match mood {
        Mood::Up => gait(x),
        Mood::Sit | Mood::Grin => sitting(x),
        Mood::Groom => washing(x),
        Mood::Stretch => stretching(x),
        Mood::Nap => asleep(x),
        Mood::Knead => kneading(x),
        Mood::Rub => {
            // Il s'appuie de tout son long sur la jambe, joue comprise.
            let mut f = gait(x);
            let press = 0.75 + 0.25 * (x.t * 2.4).sin();
            for bone in [&mut f.hips, &mut f.chest] {
                bone.0.x += 0.035 * press;
                bone.1 = rz(-0.16 * press) * bone.1;
            }
            f.head.0.x += 0.06 * press;
            f.head.1 = ry(-0.25) * rx(-0.12) * rz(-0.55 * press);
            f.lid = 1.0;
            f.heed = 0.0;
            f.tail = tail(1.05, 0.08, 0.1, 0.1 * (x.t * 2.4).sin());
            f.tail[TAIL - 1].x += 0.8;
            f
        }
        Mood::Purr => {
            // La tête pousse vers la main.
            let mut f = sitting(x);
            let push = (x.t * 3.1).sin();
            f.chest.0.y += 0.012;
            f.head.0 += vec3(0.012 * push, 0.02 + 0.008 * push, 0.015);
            f.head.1 = ry(0.15 * push) * rx(-0.3 - 0.07 * push) * rz(0.2 * push);
            f.lid = 1.0;
            f.ear = vec2(0.22, 0.12);
            f.heed = 0.3;
            f
        }
        Mood::Beg => begging(x),
        Mood::Eat => eating(x),
        Mood::Hunt => {
            let f = gait(x);
            let low = crouching(&Now { since: 1.0, ..*x }, f);
            f.mix(&low, 0.75 * (1.0 - smooth(1.0, 3.0, x.pace)))
        }
        Mood::Crouch => crouching(x, gait(&Now { pace: 0.0, ..*x })),
        Mood::Leap => leaping(x),
        Mood::Paw => pawing(x),
        Mood::Hiss => hissing(x),
    }
}

// ------------------------------------------------------------ des os aux pièces

/// Ce que la posture ne dit pas : le regard, les paupières, la lumière.
#[derive(Clone, Copy)]
struct Look {
    /// Lacet et tangage de la tête, et la part qu'elle y met.
    at: Vec2,
    keen: f32,
    /// L'ouverture de la pupille : une fente au soleil, un disque la nuit.
    pupil: f32,
    blink: f32,
    twitch: [f32; 2],
    /// L'inertie de la médaille.
    swing: Vec2,
}

/// Regarde le long de `z`, le dos vers `up`.
fn along(z: Vec3, up: Vec3) -> Quat {
    let z = z.normalize_or(Vec3::Z);
    let x = up.cross(z).try_normalize().unwrap_or_else(|| z.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

fn at(p: Vec3, r: Quat) -> Transform {
    Transform::from_translation(p).with_rotation(r)
}

/// Une paupière à moitié tirée n'est pas une visière : elle est profonde comme l'œil l'est à cet endroit.
fn drawn(shut: f32) -> Vec3 {
    let shut = shut.clamp(0.015, 1.0);
    vec3(1.0, shut, (1.0 - (1.0 - 2.0 * shut).max(0.0).powi(2)).sqrt())
}

/// La place de chaque pièce. `floor` : la queue traîne par terre au lieu de passer au travers.
fn rig(f: &Frame, look: &Look, floor: bool) -> [Transform; PIECES.len()] {
    let mut out = [Transform::IDENTITY; PIECES.len()];
    let wide = Vec3::splat(f.fluff);
    let (hips, chest) = (at(f.hips.0, f.hips.1), at(f.chest.0, f.chest.1));
    let spine = f.chest.0 - f.hips.0;
    // Un dos rond est plus long que la ligne droite.
    let stretch = (spine.length().hypot(2.0 * f.arch.y) / 0.295).clamp(0.62, 1.7);
    let back = (f.hips.1 * Vec3::Y + f.chest.1 * Vec3::Y).normalize_or(Vec3::Y);
    let slim = f.fluff / stretch.sqrt();
    out[0] = hips.with_scale(wide);
    out[1] = at((f.hips.0 + f.chest.0) * 0.5 + f.arch, along(spine, back)).with_scale(vec3(slim, slim, stretch));
    out[2] = chest.with_scale(wide);

    let nape = f.head.0;
    let withers = f.chest.0.lerp(nape, 0.35);
    let throat = nape - withers;
    let up = along(throat, f.chest.1 * Vec3::Y);
    out[3] = at(withers, up).with_scale(vec3(1.0, 1.0, (throat.length() / 0.106).clamp(0.5, 1.8)));
    let ring = at(withers.lerp(nape, 0.62), up * rx(PI / 2.0));
    out[4] = ring;
    // La médaille pend, quoi que fasse le chat.
    out[5] = at(ring * vec3(0.0, 0.0, 0.094), rx(look.swing.y) * rz(look.swing.x));

    let gaze = ry(look.at.x) * rx(-look.at.y);
    let head = at(nape, f.head.1.slerp(gaze, f.heed * look.keen));
    out[HEAD] = head;
    out[7] = head * at(vec3(0.0, 0.022, 0.115), rx(f.jaw));
    for (k, s) in [-1.0, 1.0].into_iter().enumerate() {
        let (back, wide) = (f.ear.x + look.twitch[k], f.ear.y);
        out[8 + k] = head
            * at(
                vec3(s * 0.098, 0.165 - 0.02 * back, 0.035),
                ry(s * (0.35 + 0.8 * wide + 0.5 * back)) * rx(-0.08 - 0.75 * back) * rz(-s * (0.24 + 0.75 * wide)),
            );
        let eye = head * at(vec3(s * 0.078, 0.092, 0.1735), ry(s * 0.42) * rx(-0.12));
        out[10 + k] = eye;
        // La pupille va là où la tête n'arrive pas tout à fait.
        let slip = vec3((look.at.x * 0.006).clamp(-0.006, 0.006), (look.at.y * 0.006).clamp(-0.005, 0.005), 0.0) * look.keen;
        out[12 + k] = eye * Transform::from_translation(slip).with_scale(vec3(look.pupil, 0.9 + 0.1 * look.pupil, 1.0));
        out[14 + k] = eye * Transform::from_xyz(0.0, EYE.y + 0.0085, 0.0).with_scale(drawn(f.lid.max(look.blink)));
    }

    for (k, s) in [-1.0, 1.0].into_iter().enumerate() {
        // L'omoplate glisse avec la patte : c'est ce qui rend un pas de chat si long.
        let wrist = f.fore[k];
        let slide = (f.chest.1.inverse() * (wrist - f.chest.0)).z.clamp(-0.16, 0.16) * 0.3;
        let root = chest * vec3(s * 0.066, -0.045, 0.01 + slide);
        let [arm, fore] = bones(Transform::from_translation(root), reach(wrist - root, FORE, f.chest.1 * Vec3::Z, -1.0), FORE[0]);
        out[16 + 3 * k] = arm;
        out[17 + 3 * k] = fore;
        let front = f.chest.1 * Vec3::Z;
        let yaw = if front.xz().length() > 0.5 { front.x.atan2(front.z) } else { 0.0 };
        out[18 + 3 * k] = at(fore * vec3(0.0, -FORE[1], 0.0), ry(yaw) * rx(f.tip[k]));

        let toe = f.hind[k];
        let front = f.hips.1 * Vec3::Z;
        let yaw = if front.xz().length() > 0.35 { front.x.atan2(front.z) } else { 0.0 };
        let heel = toe + ry(yaw) * vec3(0.0, f.heel[k].cos(), -f.heel[k].sin()) * HOCK;
        let root = hips * vec3(s * 0.07, -0.02, -0.02);
        // Le genou pointe devant, un peu en dehors.
        let ahead = ry(yaw) * vec3(s * 0.25, 0.0, 1.0);
        let [thigh, shin] = bones(Transform::from_translation(root), reach(heel - root, HIND, ahead, 1.0), HIND[0]);
        let ankle = shin * vec3(0.0, -HIND[1], 0.0);
        let down = (toe - ankle).normalize_or(Vec3::NEG_Y);
        out[22 + 4 * k] = thigh;
        out[23 + 4 * k] = shin;
        out[24 + 4 * k] = at(ankle, Quat::from_rotation_arc(Vec3::NEG_Y, down));
        out[25 + 4 * k] = at(ankle + down * HOCK, ry(yaw) * rx(f.tip[2 + k]));
    }

    let mut joint = hips * vec3(0.0, 0.05, -0.115);
    let mut turn = f.hips.1 * ry(PI);
    let fat = 1.0 + (f.fluff - 1.0) * 5.0;
    for (k, bend) in f.tail.iter().enumerate() {
        turn *= ry(bend.x) * rx(-bend.y);
        let mut next = joint + turn * Vec3::Z * LINK;
        if floor && next.y < 0.042 {
            // Par terre, elle s'allonge au lieu de s'enfoncer.
            next.y = 0.042;
            let flat = along(next - joint, Vec3::Y);
            turn = flat;
            next = joint + turn * Vec3::Z * LINK;
        }
        let thin = (1.0 - k as f32 * 0.055) * fat;
        out[30 + k] = at(joint, turn).with_scale(vec3(thin, thin, 1.0));
        joint = next;
    }
    out[GRIN] = (head * at(vec3(0.0, 0.05, 0.215), Quat::IDENTITY)).with_scale(Vec3::ZERO);
    out
}

/// Il s'efface en commençant par le bout de la queue. Le sourire arrive avant la fin, et reste après.
fn vanish(all: &mut [Transform], since: f32) {
    // De 0, la queue, à 1, la tête.
    let rank = |k: usize| match k {
        30..=35 => 0.24 - 0.048 * (k - 30) as f32,
        22..=29 => 0.35,
        0 => 0.4,
        1 => 0.5,
        16..=21 => 0.6,
        2 => 0.68,
        3..=5 => 0.78,
        _ => 0.95,
    };
    for (k, t) in all.iter_mut().enumerate().filter(|(k, _)| *k != GRIN) {
        t.scale *= 1.0 - smooth(0.0, 0.4, since - 0.3 - 2.6 * rank(k));
    }
    let hang = 1.0 + 0.04 * (since * 2.2).sin();
    all[GRIN].scale = Vec3::splat(smooth(1.6, 2.1, since) * (1.0 - smooth(6.0, 6.4, since)) * hang);
}

// ------------------------------------------------------------ dans la scène

/// Un chat, et ce qu'il faut retenir d'une image à l'autre.
#[derive(Component)]
pub struct Puss {
    parts: Vec<Entity>,
    mood: Mood,
    held: bool,
    /// Depuis quand il a cette posture, et celle qu'il quitte.
    since: f32,
    from: Frame,
    now: Frame,
    was: Option<(Vec3, f32)>,
    pace: f32,
    phase: f32,
    rise: f32,
    swerve: f32,
    look: Vec2,
    keen: f32,
    pupil: f32,
    /// Prochain clignement, et sa durée : lent quand il vous aime bien.
    blink: (f32, f32),
    /// Le tour qu'il lui reste à faire pour retomber sur ses pattes.
    tumble: f32,
    dip: f32,
    swing: Vec2,
    fly: Vec3,
    noise: f32,
}

/// Le ronron le plus fort que l'on entende d'ici.
#[derive(Resource, Default)]
pub struct Purring(pub f32);

/// Remonte un chat : une forme lointaine, et de près toutes ses pièces.
pub fn assemble(e: &mut EntityCommands, library: &Library, paints: &Paints, item: Item) {
    let [fur, pale, iris, collar] = coat(item);
    let hidden = Transform::from_scale(Vec3::ZERO);
    let mut c = e.commands();
    let far = c
        .spawn((piece(library, paints, "cat:far", fur, pale), Transform::IDENTITY, VisibilityRange::abrupt(DETAIL, 190.0), NotShadowCaster))
        .id();
    let parts: Vec<Entity> = PIECES
        .iter()
        .map(|name| {
            let a = match *name {
                "eye" => iris,
                "collar" => collar,
                _ => fur,
            };
            let mut p = c.spawn((piece(library, paints, &format!("cat:{name}"), a, pale), hidden, VisibilityRange::abrupt(0.0, DETAIL)));
            if matches!(*name, "eye" | "pupil" | "lid" | "medal" | "jaw" | "collar" | "grin") {
                p.insert(NotShadowCaster);
            }
            p.id()
        })
        .collect();
    e.add_child(far).add_children(&parts).insert(Puss::new(parts));
}

/// Le temps de passer d'une posture à l'autre : un bond n'attend pas, une sieste s'installe.
fn blend(from: Mood, to: Mood) -> f32 {
    match (from, to) {
        (_, Mood::Leap | Mood::Hiss) => 0.13,
        (Mood::Leap, _) => 0.18,
        (_, Mood::Crouch | Mood::Paw) => 0.24,
        (_, Mood::Nap) | (Mood::Nap, _) => 0.8,
        _ => 0.36,
    }
}

impl Puss {
    fn new(parts: Vec<Entity>) -> Self {
        let rest = gait(&Now::default());
        Self {
            parts,
            mood: Mood::Up,
            held: false,
            since: 9.0,
            from: rest,
            now: rest,
            was: None,
            pace: 0.0,
            phase: 0.0,
            rise: 0.0,
            swerve: 0.0,
            look: Vec2::ZERO,
            keen: 0.0,
            pupil: 0.5,
            blink: (2.0, 0.16),
            tumble: 0.0,
            dip: 0.0,
            swing: Vec2::ZERO,
            fly: Vec3::ZERO,
            noise: 0.0,
        }
    }
    /// Change d'humeur en partant de là où il en est.
    fn shift(&mut self, mood: Mood, held: bool) {
        if (self.mood, self.held) == (mood, held) {
            return;
        }
        if self.held && !held {
            // Lâché sur le dos ou presque : c'est en route que tout se remet à l'endroit.
            self.tumble = 2.3;
        }
        if self.mood == Mood::Leap && !held {
            self.dip = (-self.rise * 0.02).clamp(0.02, 0.13);
        }
        (self.from, self.since) = (self.now, 0.0);
        (self.mood, self.held) = (mood, held);
    }
    /// La posture de cette image.
    fn advance(&mut self, fade: f32, t: f32, dt: f32, seed: f32) {
        self.since += dt;
        self.phase = (self.phase + self.pace * dt / cycle(self.pace)).rem_euclid(1.0);
        let x = Now { t, since: self.since, pace: self.pace, phase: self.phase, rise: self.rise, seed };
        let mut to = pose(self.mood, self.held, &x);
        let bend = (self.swerve * 0.05).clamp(-0.3, 0.3);
        if !self.held {
            to.chest.1 = ry(bend) * to.chest.1;
            to.hips.1 = ry(-bend * 0.7) * to.hips.1;
            for k in 0..TAIL {
                to.tail[k].x += bend * 0.35;
            }
            to.sink(self.dip, self.dip * 0.8);
        }
        self.now = self.from.mix(&to, smooth(0.0, fade, self.since));
        self.dip *= (-7.0 * dt).exp();
        self.tumble *= (-8.0 * dt).exp();
    }
}

/// Ce que regarde un chat : la luciole, puis qui tient un poisson, puis qui est là, puis les mouettes.
fn interest(state: &State, near: &[(PlayerId, Vec3)], gulls: &[Vec3], head: Vec3) -> Option<Vec3> {
    let fish = |id: PlayerId| state.player(id).and_then(|p| p.hold).and_then(|h| state.prop(h)).is_some_and(|p| p.item == Item::Fish);
    let by = |a: &&(PlayerId, Vec3), b: &&(PlayerId, Vec3)| a.1.distance_squared(head).total_cmp(&b.1.distance_squared(head));
    let close = |far: f32| near.iter().filter(move |p| p.1.distance(head) < far);
    if let Some(p) = close(12.0).filter(|p| fish(p.0)).min_by(by) {
        return Some(p.1 + Vec3::Y * 0.75);
    }
    if let Some(p) = close(6.5).min_by(by) {
        return Some(p.1 + Vec3::Y * 1.05);
    }
    gulls.iter().filter(|g| g.distance(head) < 38.0).min_by(|a, b| a.distance_squared(head).total_cmp(&b.distance_squared(head))).copied()
}

/// Passe après `rig::animate` : les bras de qui le porte sont déjà en place.
#[allow(clippy::too_many_arguments)]
pub fn prowl(
    time: Res<Time>,
    (party, hero, hour, eye): (Res<Party>, Res<Hero>, Res<Hour>, Res<Eye>),
    (crowd, shining, mut specks, mut purring): (Res<Crowd>, Res<Shining>, ResMut<Specks>, ResMut<Purring>),
    mut play: MessageWriter<Play>,
    mut cats: Query<(&Body, &mut Puss, &mut Transform, &mut Visibility)>,
    people: Query<(&Transform, &Figure, &Visibility), Without<Puss>>,
    gulls: Query<&Transform, (With<Gull>, Without<Puss>)>,
    mut parts: Query<&mut Transform, (Without<Puss>, Without<Figure>, Without<Gull>)>,
) {
    purring.0 = 0.0;
    let Some(state) = party.state.as_ref() else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let dark = darkness(hour.phase);
    let near: Vec<(PlayerId, Vec3)> = state
        .players
        .iter()
        .filter(|p| p.online)
        .filter_map(|p| Some((p.id, if p.id == party.me { hero.walker.at } else { party.at(p.id as BodyId)?.at })))
        .collect();
    let gulls: Vec<Vec3> = gulls.iter().map(|g| g.translation).collect();
    for (body, mut c, mut root, mut seen) in &mut cats {
        let seed = body.id as f32 * 1.7;
        let placed = party.at(body.id);
        let bearer = state.holder(body.id);
        let arms =
            bearer.and_then(|b| if b == party.me { Some(hero.body) } else { crowd.entity(b as BodyId) }).and_then(|e| people.get(e).ok());
        if let Some((who, f, shown)) = arms {
            // Il pend au bout des bras, face au monde.
            let chest = *who * f.trunk;
            let turn = chest.rotation;
            *root = Transform::from_translation(chest * LAP - turn * vec3(0.0, 0.4, 0.02) * SIZE)
                .with_rotation(turn)
                .with_scale(Vec3::splat(SIZE));
            // Quand la caméra est si près que l'on s'efface, il s'efface aussi.
            seen.set_if_neq(*shown);
        }
        let mood = if arms.is_some() { Mood::Up } else { placed.map_or(Mood::Up, |p| p.mood) };
        let here = root.translation;
        let nose = root.rotation * Vec3::Z;
        let yaw = nose.x.atan2(nose.z);
        let (from, face) = c.was.replace((here, yaw)).filter(|w| w.0.distance(here) < 1.2).unwrap_or((here, yaw));
        let vel = (here - from) / dt;
        let swerve = ((yaw - face + PI).rem_euclid(TAU) - PI) / dt;
        c.rise += (vel.y - c.rise) * ease(16.0);
        c.swerve += (swerve - c.swerve) * ease(8.0);
        // L'allure se lit sur le chemin parcouru : les pattes ne glissent pas.
        let speed = if arms.is_some() { 0.0 } else { vel.xz().length() / SIZE };
        c.pace += (speed.min(8.0) - c.pace) * ease(12.0);
        let before = (c.mood, c.held);
        c.shift(mood, arms.is_some());
        let fade = blend(before.0, c.mood);
        if before != (c.mood, c.held) {
            cry(&mut play, c.mood, arms.is_some(), here, seed);
        }
        let far = here.distance(eye.target);
        if far > DETAIL + 25.0 {
            continue;
        }
        c.advance(fade.max(0.05), t, dt, seed);

        // Où va le regard.
        let skull = root.transform_point(c.now.head.0 + vec3(0.0, 0.08, 0.05));
        if mood == Mood::Hunt {
            // Un papillon le jour, une luciole la nuit, une tache de lumière au sol près d'une boule à facettes : toujours un peu
            // trop loin.
            let spot = shining.0.is_some_and(|b| b.distance(here) < 15.0);
            let high = if spot { 0.06 } else { 0.55 + 0.3 * (t * 2.7).sin() };
            let wobble = vec3((t * 1.9 + seed).sin() * 0.5, high, 0.75 + 0.25 * (t * 1.3).cos());
            let goal = here + ry(yaw) * wobble;
            let follow = if c.fly.distance(goal) > 4.0 { 1.0 } else { ease(5.0) };
            c.fly = c.fly.lerp(goal, follow);
            if spot {
                let mut glow = Speck::new(Sort::Halo, c.fly, 0.3, 1.0, 0xffd84a);
                glow.alpha = 0.9;
                specks.hold(glow, 0.0);
            } else {
                flutter(&mut specks, c.fly, t, dark > 0.5);
            }
        }
        let target = if mood == Mood::Hunt { Some(c.fly) } else { interest(state, &near, &gulls, skull).filter(|_| arms.is_none()) };
        let wants = target.map(|p| {
            let d = root.rotation.inverse() * (p - skull);
            vec2(d.x.atan2(d.z), d.y.atan2(d.xz().length()))
        });
        // Dans son dos, il ne se dévisse pas la tête.
        let wants = wants.filter(|w| w.x.abs() < 2.1).map(|w| vec2(w.x.clamp(-1.25, 1.25), w.y.clamp(-0.6, 0.75)));
        let (goal, keen) = wants.map_or((Vec2::ZERO, 0.0), |w| (w, 1.0));
        let (slow, quick) = (ease(5.0), ease(if mood == Mood::Hunt { 14.0 } else { 7.0 }));
        let look = c.look;
        c.look += (goal - look) * quick;
        c.keen += (keen - c.keen) * slow;

        // La pupille : la lumière d'abord, l'envie ensuite.
        let wide = matches!(mood, Mood::Hunt | Mood::Crouch | Mood::Beg | Mood::Paw | Mood::Hiss);
        let open = if wide { mix(0.8, 1.0, dark) } else { mix(0.24, 0.95, dark) };
        c.pupil += (open - c.pupil) * ease(4.0);
        if t > c.blink.0 + c.blink.1 {
            let n = hash((t * 10.0) as i32, body.id as i32, 5);
            let fond = matches!(mood, Mood::Sit) && c.keen > 0.6 && n > 0.45;
            c.blink = (t + 1.5 + 4.5 * n, if fond { 1.3 } else { 0.16 });
        }
        let blink = (PI * ((t - c.blink.0) / c.blink.1).clamp(0.0, 1.0)).sin();
        let twitch = [0, 1].map(|k| {
            let u = (t * 0.37 + seed * 0.3 + k as f32 * 0.43).fract();
            0.55 * (PI * (u / 0.035).min(1.0)).sin() * (u * 170.0).sin().abs()
        });
        // La médaille suit avec un temps de retard.
        let pull = vec2(c.swerve * 0.05, -c.pace * 0.035 - c.rise * 0.05)
            + vec2(0.0, 0.25 * smooth(0.5, 2.0, c.pace) * (c.phase * TAU * 2.0).sin());
        let sag = c.swing;
        c.swing += (pull.clamp(Vec2::splat(-0.7), Vec2::splat(0.7)) - sag) * ease(9.0);

        let look = Look { at: c.look, keen: c.keen, pupil: c.pupil, blink, twitch, swing: c.swing };
        let floor = arms.is_none() && mood != Mood::Leap;
        let mut all = rig(&c.now, &look, floor);
        if c.tumble > 0.02 {
            // L'avant se retourne d'abord, l'arrière suit.
            let middle = Vec3::Y * 0.3;
            for (k, part) in all.iter_mut().enumerate() {
                let late = if matches!(k, 0 | 22..=35) { 1.0 } else { smooth(0.6, 2.3, c.tumble) };
                *part = at(middle, rz(c.tumble * late)) * at(-middle, Quat::IDENTITY) * *part;
            }
        }
        if mood == Mood::Grin {
            vanish(&mut all, c.since);
        }
        for (e, place) in c.parts.iter().zip(all) {
            if let Ok(mut p) = parts.get_mut(*e) {
                *p = place;
            }
        }

        // Le ronron s'entend de tout près.
        let hum = match mood {
            _ if arms.is_some() => 0.55,
            Mood::Purr | Mood::Rub => 1.0,
            Mood::Knead => 0.8,
            Mood::Nap => 0.3,
            _ => 0.0,
        };
        purring.0 = purring.0.max(hum * (1.0 - smooth(1.2, 7.0, far)));
        if mood == Mood::Eat && t > c.noise {
            c.noise = t + 0.62;
            play.write(Play::at(Noise::Kibble, here).loud(0.6).speed(0.95 + 0.1 * (t * 5.0).sin()));
        }
    }
}

/// Ce qui volette sous son nez.
fn flutter(specks: &mut Specks, at: Vec3, t: f32, night: bool) {
    if night {
        let mut glow = Speck::new(Sort::Spark, at, 0.11, 1.0, 0xd6ff7a);
        glow.alpha = 0.75 + 0.25 * (t * 9.0).sin();
        let mut halo = Speck::new(Sort::Halo, at, 0.32, 1.0, 0xa8e84a);
        halo.alpha = 0.35;
        specks.hold(glow, 0.3);
        specks.hold(halo, 0.3);
        return;
    }
    // Deux ailes qui battent : elles s'écartent et se referment.
    let open = (t * 17.0).sin().abs();
    let across = ry(t * 0.8) * Vec3::X * (0.015 + 0.035 * open);
    for (side, angle) in [(across, 0.7), (-across, -0.7)] {
        let mut wing = Speck::new(Sort::Petal, at + side, 0.05 + 0.03 * open, 1.0, 0xffe9f4);
        wing.angle = angle;
        specks.hold(wing, 0.5);
    }
}

/// Ce que l'on entend quand il change d'humeur.
fn cry(play: &mut MessageWriter<Play>, mood: Mood, held: bool, at: Vec3, seed: f32) {
    let speed = 0.94 + 0.12 * (seed * 7.0).sin().abs();
    if held {
        return;
    }
    let noise = match mood {
        Mood::Hiss => Play::at(Noise::Hiss, at).loud(0.8),
        Mood::Paw => Play::at(Noise::Chirp, at).loud(0.55),
        Mood::Stretch => Play::at(Noise::Yawn, at).loud(0.4).after(0.4),
        _ => return,
    };
    play.write(noise.speed(speed));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        Look { at: Vec2::ZERO, keen: 0.0, pupil: 1.0, blink: 0.0, twitch: [0.0; 2], swing: Vec2::ZERO }
    }
    fn every(mut check: impl FnMut(Mood, bool, &Now, &Frame, &[Transform])) {
        for mood in Mood::ALL {
            for held in [false, true] {
                for n in 0..160 {
                    let n = n as f32;
                    let x = Now {
                        t: n * 0.137,
                        since: n * 0.037,
                        pace: (n * 0.31) % 7.0,
                        phase: (n * 0.173) % 1.0,
                        rise: (n * 0.7).sin() * 6.0,
                        seed: n,
                    };
                    let f = pose(*mood, held, &x);
                    let all = rig(&f, &look(), !held);
                    check(*mood, held, &x, &f, &all);
                }
            }
        }
    }

    #[test]
    fn a_cat_stays_in_one_piece_whatever_its_mood() {
        every(|mood, held, x, f, all| {
            let what = || format!("{mood:?} tenu {held} t {} allure {} pas {}", x.t, x.pace, x.phase);
            assert!(all.iter().all(|t| t.translation.is_finite() && t.rotation.is_finite() && t.scale.is_finite()), "{}", what());
            for k in 0..2 {
                // Chaque patte part de l'épaule ou de la hanche, et arrive au bout de ses deux os.
                let paw = all[18 + 3 * k].translation;
                assert!((all[16 + 3 * k].translation.distance(paw)) < FORE[0] + FORE[1] + 1e-3, "{}", what());
                assert!(all[22 + 4 * k].translation.distance(all[24 + 4 * k].translation) < HIND[0] + HIND[1] + 1e-3, "{}", what());
                assert!((all[24 + 4 * k].translation.distance(all[25 + 4 * k].translation) - HOCK).abs() < 1e-3);
            }
            // Le dos ne se déboîte pas, la tête reste sur le cou.
            assert!((0.12..0.52).contains(&f.hips.0.distance(f.chest.0)), "dos : {} {}", f.hips.0.distance(f.chest.0), what());
            assert!((0.07..0.3).contains(&f.chest.0.distance(f.head.0)), "cou : {} {}", f.chest.0.distance(f.head.0), what());
            for k in 30..35 {
                let end = all[k] * vec3(0.0, 0.0, LINK);
                assert!(end.distance(all[k + 1].translation) < 0.02, "queue : {}", what());
            }
        });
    }

    #[test]
    fn paws_reach_the_ground_they_stand_on() {
        every(|mood, held, x, f, all| {
            if held || matches!(mood, Mood::Leap) {
                return;
            }
            for (want, k) in f.fore.iter().zip([18, 21]).chain(f.hind.iter().zip([25, 29])) {
                let gap = want.distance(all[k].translation);
                assert!(gap < 0.05, "{mood:?} : patte {k} à {gap} de sa place, allure {} pas {}", x.pace, x.phase);
                assert!(all[k].translation.y > WRIST - 0.012, "{mood:?} : patte {k} sous terre");
            }
        });
    }

    #[test]
    fn a_paw_on_the_ground_does_not_slide() {
        for v in [1.0, 1.6, 2.4, 3.4, 5.0, 6.5] {
            let (mut worst, mut down) = (0.0_f32, 0);
            let dt = 1.0 / 240.0;
            let step = |phase: f32| gait(&Now { pace: v, phase, ..Now::default() });
            for n in 0..400 {
                let phase = n as f32 * v * dt / cycle(v);
                let (a, b) = (step(phase.fract()), step((phase + v * dt / cycle(v)).fract()));
                for (p, q) in a.fore.iter().chain(&a.hind).zip(b.fore.iter().chain(&b.hind)) {
                    if p.y < WRIST + 1e-6 && q.y < WRIST + 1e-6 {
                        // Le corps avance de v dt : la patte doit reculer d'autant.
                        worst = worst.max((p.z - q.z - v * dt).abs() / dt);
                        down += 1;
                    }
                }
            }
            assert!(down > 200 && worst < 0.12 * v + 0.02, "à {v} : glisse de {worst} sur {down}");
        }
    }

    /// La même histoire à 30, 60 et 240 images par seconde finit dans la même posture.
    #[test]
    fn the_frame_rate_changes_nothing() {
        let play = |fps: u32| {
            let mut c = Puss { pace: 1.7, ..Puss::new(vec![]) };
            let dt = 1.0 / fps as f32;
            for n in 0..fps * 3 {
                let t = (n + 1) as f32 * dt;
                let mood = [Mood::Up, Mood::Sit, Mood::Leap][(n / fps) as usize];
                c.shift(mood, false);
                c.advance(0.3, t, dt, 1.0);
            }
            c.now
        };
        let sure = play(240);
        for fps in [30, 60, 144] {
            let f = play(fps);
            for (a, b) in [(f.hips.0, sure.hips.0), (f.chest.0, sure.chest.0), (f.fore[1], sure.fore[1]), (f.hind[0], sure.hind[0])] {
                assert!(a.distance(b) < 0.012, "{fps} images par seconde : {a} au lieu de {b}");
            }
        }
    }

    #[test]
    fn the_grin_outlives_the_cat() {
        let f = sitting(&Now::default());
        let mut all = rig(&f, &look(), true);
        vanish(&mut all, 4.5);
        assert!(all[GRIN].scale.x > 0.9 && (0..GRIN).all(|k| all[k].scale.length() < 0.01));
        let mut all = rig(&f, &look(), true);
        vanish(&mut all, 0.0);
        assert!(all[GRIN].scale.x == 0.0 && all[HEAD].scale.x > 0.99);
    }

    #[test]
    fn eyelids_close_all_the_way() {
        assert!(drawn(1.0) == Vec3::ONE && drawn(0.0).z < 0.3);
    }
}
