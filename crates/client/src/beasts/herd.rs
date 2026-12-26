//! Les postures de ceux qui vont à quatre pattes : le mouton, la vache, et le lapin.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use world::noise::{mix, smooth};

use super::body::{Frame, Gait, Skeleton};
use super::{Deed, Kind, Now, bump, dart};

pub fn pose(deed: Deed, x: &Now, s: &Skeleton) -> Frame {
    let mut f = match deed {
        Deed::Graze => graze(x, s),
        Deed::Chew => chew(x, s),
        Deed::Shake => shake(x, s),
        Deed::Fly => fly(x, s),
        Deed::Held => held(x, s),
        Deed::Look => look(x, s),
        Deed::Hop => hop(x, s),
        Deed::Preen => wash(x, s),
        Deed::Pounce => pounce(x, s),
        _ => gait(x, s),
    };
    if x.kind == Kind::Cow {
        // Elle ne s'étonne de rien.
        f.lid = f.lid.max(0.34);
        f.bell += vec2(0.12 * (x.t * 1.7 + x.seed).sin(), 0.0) + vec2(0.0, 0.35 * f.head.y.abs().min(0.4));
    }
    f
}

/// Debout ou en route : au pas, une patte après l'autre ; au trot, en diagonale ; au galop, l'arrière pousse et l'avant reçoit.
pub fn gait(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let g = Gait::new(x.pace, h);
    let (trot, run) = (smooth(0.5, 0.95, g.brisk), smooth(1.15, 1.7, g.brisk));
    let beat = [mix(mix(0.25, 0.5, trot), 0.5, run), mix(mix(0.75, 1.0, trot), 0.62, run), 0.0, mix(0.5, 0.12, run)];
    let lift = h * mix(mix(0.13, 0.22, trot), 0.4, run);
    let mut f = still(x, s);
    for (k, b) in beat.into_iter().enumerate() {
        let (at, tip) = g.step(x.phase - b, lift);
        (f.feet[k], f.toes[k]) = (at, tip * 1.2);
    }
    let push = TAU * (x.phase - g.down * 0.5 - 0.06);
    let (one, two) = (push.cos(), (2.0 * push).cos());
    let walk = g.go * (1.0 - run);
    f.shift.y = -h * (0.055 * g.go + 0.02 * walk * two) - h * 0.12 * run * two;
    f.shift.x = h * 0.035 * walk * push.sin();
    // Au galop, tout le corps se balance.
    f.tilt = vec3(-0.2 * run * one, 0.045 * walk * push.sin(), 0.04 * walk * push.sin());
    f.head = vec3(
        0.0,
        -h * (0.05 * g.go + 0.05 * walk * two + 0.12 * run) + f.shift.y * 0.5,
        h * (0.05 * g.go + 0.16 * run) + h * 0.12 * run * one,
    );
    f.nod = vec3(0.06 * walk * two + 0.16 * run + 0.12 * run * one, 0.0, 0.0);
    // Les oreilles battent la mesure.
    let flap = 0.1 * walk * two + run * 0.55 * (push + 0.9).sin();
    f.ears = f.ears.map(|e| e + vec2(flap, 0.25 * run));
    f.tail[0] += vec2(0.7 * run + 0.35 * run * one, 0.12 * walk * push.sin());
    f.tail[1] += vec2(0.55 * run, 0.0);
    f.bell = vec2(0.3 * g.go * push.sin(), 0.22 * g.go * two + 0.45 * run * one);
    f
}

/// Le souffle, la queue, une oreille qui chasse une mouche.
fn still(x: &Now, s: &Skeleton) -> Frame {
    let breath = (x.t * 1.7 + x.seed).sin();
    let mut f = Frame { fluff: 0.006 * breath, ..Frame::default() };
    f.head.y = 0.006 * breath;
    for (k, ear) in f.ears.iter_mut().enumerate() {
        let u = (x.t * 0.31 + x.seed * 0.7 + k as f32 * 0.37).fract();
        *ear = vec2(-0.05 + 0.5 * bump(u, 0.0, 0.05) * (u * 190.0).sin(), 0.25 * bump(u, 0.0, 0.05));
    }
    if s.name == "cow" {
        // La queue pend, se balance, et de temps en temps fouette d'un côté puis de l'autre.
        let u = (x.t * 0.17 + x.seed).fract();
        let whip = 1.0 * bump(u, 0.0, 0.3) * (u / 0.3 * TAU * 1.5).sin();
        let lag = |by: f32| 0.1 * (x.t * 1.3 + x.seed - by).sin();
        let late = 1.0 * bump(u, 0.03, 0.33) * ((u - 0.03) / 0.3 * TAU * 1.5).sin();
        f.tail = [
            vec2(0.12 * whip.abs(), lag(0.0) + 0.75 * whip),
            vec2(0.35 * late.abs(), lag(0.7) + 0.9 * late),
            vec2(0.3 * late.abs(), lag(1.4) + 0.8 * late),
        ];
    } else {
        // Celle du mouton frétille par petites crises.
        let u = (x.t * 0.23 + x.seed * 1.3).fract();
        f.tail[0] = vec2(0.1, 0.6 * bump(u, 0.0, 0.16) * (x.t * 26.0).sin());
    }
    f
}

/// Ce qui est à côté mérite un coup d'œil : la tête y va d'un trait, puis attend.
fn look(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let to = dart(x.since * 0.75, x.seed, 0.75);
    f.nod = vec3(-0.08 + 0.1 * dart(x.since * 0.6, x.seed + 3.0, 1.0), to, 0.12 * to);
    f.head += vec3(0.24 * to, 0.06, -0.03 * to.abs()) * h;
    f.ears = [vec2(0.25, -0.35); 2];
    f
}

/// Le nez dans l'herbe : on arrache, on mâche, on avance d'un cheveu.
fn graze(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let side = 0.22 * (x.t * 0.55 + x.seed).sin();
    let u = (x.t * 0.8 + x.seed).fract();
    let tug = bump(u, 0.62, 0.86);
    f.nod = vec3(0.72 - 0.24 * tug, side * 0.8 + 0.12 * tug, 0.0);
    let ahead = s.skull().z + h * mix(0.72, 0.5, smooth(0.6, 1.2, h));
    f.shift = vec3(0.0, -0.045 * h, 0.02 * h);
    f.tilt.x = 0.13;
    f.head = s.touch(vec3(side * h * 0.7, 0.035 + 0.06 * tug * h, ahead - 0.1 * tug * h), f.nod);
    f.jaw = munch(x.t * 1.25 + x.seed) * (1.0 - tug);
    f.lid = 0.3;
    // Une patte avancée, une patte en retrait.
    f.feet[0].z = 0.2 * h;
    f.feet[1].z = -0.12 * h;
    f.toes[1] = 0.12;
    f
}

/// La tête haute, la mâchoire qui tourne en rond.
fn chew(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    f.jaw = munch(x.t + x.seed) * 1.15;
    f.nod.z = 0.05 * (x.t * TAU + x.seed).sin();
    f.lid = 0.22;
    f
}

/// La mâchoire du bas passe d'un côté à l'autre : une bête à cornes ne mâche pas comme nous.
fn munch(t: f32) -> Vec2 {
    let a = t * TAU * 0.95;
    vec2(0.12 + 0.12 * a.sin(), 0.2 * a.cos())
}

/// Elle s'ébroue : la secousse part de la tête et finit à la queue.
fn shake(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let wave = |late: f32| bump(x.since, 0.12 + late, 0.95 + late) * ((x.since - late) * 34.0).sin();
    f.nod = vec3(0.16, 0.12 * wave(0.0), 0.42 * wave(0.0));
    f.tilt.z = 0.085 * wave(0.12);
    f.ears = [vec2(0.75 * wave(0.06), 0.2), vec2(-0.75 * wave(0.06), 0.2)];
    f.tail[0].y = 0.8 * wave(0.25);
    f.fluff += 0.035 * bump(x.since, 0.1, 1.3);
    f.lid = 0.85 * bump(x.since, 0.05, 1.1);
    f.shift.y = -0.03 * s.stilt();
    f
}

/// En l'air, on court quand même : on ne sait jamais.
fn fly(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let fall = (x.rise * 0.05).clamp(-0.35, 0.35);
    let mut f = Frame { tilt: vec3(-fall * 0.6, 0.0, 0.1 * (x.t * 5.0 + x.seed).sin()), ..Frame::default() };
    for k in 0..4 {
        let a = x.t * 19.0 + [0.0, PI, PI * 0.6, PI * 1.6][k] + x.seed;
        let (side, front) = (if k % 2 == 0 { -1.0 } else { 1.0 }, if k < 2 { 1.0 } else { -1.0 });
        f.feet[k] = vec3(side * 0.34, 0.24 + 0.16 * a.sin(), front * 0.42 + 0.3 * a.cos()) * h;
        f.toes[k] = 0.5 + 0.5 * a.cos();
    }
    f.head = vec3(0.0, 0.14, 0.05) * h;
    f.nod = vec3(-0.18, 0.18 * (x.t * 7.0).sin(), 0.0);
    f.jaw = vec2(0.42 + 0.08 * (x.t * 23.0).sin(), 0.0);
    f.ears = [vec2(0.75 + 0.2 * (x.t * 21.0).sin(), 0.1); 2];
    f.tail = [vec2(0.9, 0.3 * (x.t * 17.0).sin()), vec2(0.5, 0.0), vec2(0.4, 0.0)];
    f.bell = vec2(0.5 * (x.t * 9.0).sin(), -0.4);
    f
}

/// Sous le bras : elle pend, et par moments tricote dans le vide.
fn held(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let u = (x.t * 0.27 + x.seed * 0.6).fract();
    let fight = bump(u, 0.0, 0.34).max(1.0 - smooth(0.4, 1.1, x.since));
    let mut f = still(x, s);
    for k in 0..4 {
        let a = x.t * 15.0 + [0.0, PI, PI, 0.0][k];
        let front = if k < 2 { 1.0 } else { -1.0 };
        let hang = vec3(0.0, 0.1 + 0.03 * (x.t * 2.1 + k as f32).sin(), front * 0.2);
        f.feet[k] = hang.lerp(vec3(0.0, 0.22 + 0.13 * a.sin(), front * 0.2 + 0.3 * a.cos()), fight) * h;
        f.toes[k] = 0.7;
    }
    f.nod = vec3(0.1 - 0.25 * fight, 0.22 * fight * (x.t * 6.0).sin(), 0.12 * (x.t * 1.1 + x.seed).sin());
    f.head = vec3(0.0, 0.05 * fight, 0.0) * h;
    f.jaw.x = 0.35 * fight * (x.t * 5.0).sin().max(0.0);
    f.tail[0].y += 0.5 * fight * (x.t * 24.0).sin();
    f.ears = f.ears.map(|e| e + vec2(0.35 * fight, 0.0));
    f
}

/// Un petit bond sur place : on s'accroupit, l'arrière pousse, l'avant reçoit, et les oreilles arrivent en dernier.
fn hop(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let u = (x.since / 0.8).fract();
    let squat = bump(u, 0.0, 0.34) + 0.8 * bump(u, 0.7, 1.0);
    let v = ((u - 0.2) / 0.54).clamp(0.0, 1.0);
    let (up, tip) = ((v * PI).sin(), (v * TAU).sin());
    f.shift = vec3(0.0, 1.3 * up - 0.2 * squat, 0.0) * h;
    f.tilt.x = -0.36 * tip + 0.06 * squat;
    f.head = f.shift * 0.95 + vec3(0.0, 0.3 * tip - 0.1 * squat, 0.1 * up) * h;
    f.nod.x = -0.16 * tip;
    for k in 0..4 {
        let reach = if k < 2 { mix(-0.35, 0.75, v) } else { mix(-1.5, 1.0, smooth(0.25, 0.9, v)) };
        f.feet[k] = vec3(0.0, if k < 2 { 1.45 } else { 1.15 }, reach) * h * up;
        f.toes[k] = if k < 2 { 0.5 * up } else { 1.1 * up * (1.0 - v) };
    }
    f.ears = [vec2(0.0, 0.75 * tip + 0.12 * up); 2];
    f
}

/// Assis, les deux pattes de devant sur le museau : une toilette irréprochable.
fn wash(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let on = smooth(0.0, 0.35, x.since) * (1.0 - smooth(2.6, 2.95, x.since));
    let rub = x.t * 13.0;
    f.tilt.x = -0.5 * on;
    f.nod = vec3(0.62 + 0.1 * rub.sin(), 0.12 * (x.t * 2.1).sin(), 0.1 * (x.t * 2.1).cos()) * on;
    f.head = vec3(0.0, 0.02, -0.45) * s.stilt() * on;
    f.lid = 0.7 * on;
    let face = s.skull() + f.head;
    for k in 0..2 {
        let side = k as f32 * 2.0 - 1.0;
        let snout = (s.muzzle - s.skull()) * 0.75;
        let paw = face + super::body::turn(f.nod) * (snout + vec3(side * 0.035, 0.03 * (rub + k as f32 * PI).sin() - 0.02, 0.0));
        f.feet[k] = (paw - s.legs[k][2]) * on;
        f.toes[k] = -0.6 * on;
    }
    f.ears = [vec2(0.0, 0.3 * on); 2];
    f
}

/// Ce n'était pas un lapin ordinaire.
fn pounce(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let v = (x.since / 0.75).clamp(0.0, 1.0);
    let up = (v * PI).sin();
    let mut f = Frame { shift: vec3(0.0, 5.5, 7.0) * h * up, ..Frame::default() };
    f.tilt.x = -0.5 * up;
    f.head = f.shift + vec3(0.0, 0.5, 0.3) * h * up;
    f.nod = vec3(-0.35, 0.25 * (x.since * 40.0).sin(), 0.0) * up;
    f.jaw.x = 1.1 * up;
    for k in 0..4 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let out = if k < 2 { vec3(side * 0.5, 0.9, 1.0) } else { vec3(side * 0.2, -0.1, -1.0) };
        f.feet[k] = f.shift + out * h * up;
        f.toes[k] = 0.8 * up;
    }
    f.ears = [vec2(0.0, 0.9 * up); 2];
    f
}
