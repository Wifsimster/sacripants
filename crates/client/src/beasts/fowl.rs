//! Les postures de ceux qui ont des ailes : poules, oie, canards.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use world::noise::{mix, smooth};

use super::body::{Frame, Gait, Skeleton, beat};
use super::{Deed, Kind, Now, bump, dart};

pub fn pose(deed: Deed, x: &Now, s: &Skeleton) -> Frame {
    let mut f = match deed {
        Deed::Look => look(x, s),
        Deed::Peck => peck(x, s),
        Deed::Scratch => scratch(x, s),
        Deed::Preen => preen(x, s),
        Deed::Shake => shake(x, s),
        Deed::Flap => flap(x, s),
        Deed::Dabble => dabble(x, s),
        Deed::Fly => fly(x, s),
        Deed::Held => held(x, s),
        Deed::Glide => glide(x, s),
        Deed::Soar => soar(x, s),
        Deed::Cry => cry(x, s),
        _ if x.wet => still(x, s),
        _ => gait(x, s),
    };
    if x.wet && !matches!(deed, Deed::Fly | Deed::Held | Deed::Glide | Deed::Soar) {
        swim(&mut f, x, s);
    }
    f
}

/// Ce que l'oie fait la tête en bas et les ailes ouvertes : elle charge.
fn cross(x: &Now) -> f32 {
    if x.kind == Kind::Goose { smooth(3.2, 4.4, x.pace) } else { 0.0 }
}

/// Deux pattes, une tête qui reste en place pendant que le corps avance, et des ailes qui s'ouvrent quand il faut filer.
pub fn gait(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let g = Gait::new(x.pace, h);
    let run = smooth(1.7, 2.7, g.brisk);
    let walk = g.go * (1.0 - run);
    let mut f = still(x, s);
    for k in 0..2 {
        let (at, tip) = g.step(x.phase - 0.5 * k as f32, h * mix(0.3, 0.55, run));
        (f.feet[k], f.toes[k]) = (at, tip * 1.3);
    }
    let push = TAU * (x.phase - g.down * 0.5);
    let two = (2.0 * push).cos();
    // Plus on est large, plus on se dandine. Le poids va sur la patte qui porte.
    let waddle = match x.kind {
        Kind::Hen => 0.05,
        Kind::Goose => 0.11,
        Kind::Gull => 0.08,
        _ => 0.16,
    };
    f.tilt = vec3(0.3 * run, waddle * 0.6 * walk * push.sin(), waddle * g.go * push.cos());
    f.shift = vec3(-h * 0.12 * walk * push.cos(), -h * (0.05 * g.go + 0.045 * g.go * two), 0.0);
    // La tête attend, puis rattrape le corps d'un coup : c'est ainsi qu'une poule voit net.
    let u = (2.0 * x.phase + 0.1).fract();
    let slip = (g.long * 0.5).min(h * 0.75) * 0.65;
    let hold = if u < 0.65 { 0.5 - u / 0.65 } else { smooth(0.65, 1.0, u) - 0.5 };
    f.head = vec3(0.0, -h * 0.08 * g.go, h * 0.12 * g.go + slip * hold * walk) + vec3(0.0, -0.42, 0.55) * h * run;
    f.nod.x = 0.12 * run;
    let hurry = beat(0.42 * run, 0.35 * run, x.t * 6.5);
    f.wings = [hurry, hurry];
    f.tail[0] += vec2(0.25 * run, 0.12 * walk * push.sin());
    let cross = cross(x);
    if cross > 0.0 {
        let neck = s.skull().y;
        f.head = f.head.lerp(vec3(0.07 * (x.t * 7.0).sin(), -0.44 * neck, 0.36 * neck), cross);
        f.nod.x = mix(f.nod.x, 0.05, cross);
        f.jaw.x = 0.32 * cross;
        f.wings = f.wings.map(|w| w.lerp(beat(0.85, 0.4, x.t * 3.6), cross));
    }
    f
}

/// Sur place, un oiseau ne tient pas en place : la tête va d'un point à l'autre par saccades.
fn still(x: &Now, _: &Skeleton) -> Frame {
    let breath = (x.t * 2.6 + x.seed).sin();
    let mut f = Frame { fluff: 0.008 * breath, ..Frame::default() };
    let u = (x.t * 0.21 + x.seed * 0.9).fract();
    f.tail[0].y = 0.35 * bump(u, 0.0, 0.14) * (x.t * 38.0).sin();
    f
}

fn look(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let (yaw, nod) = (dart(x.since * 1.5, x.seed, 1.0), dart(x.since * 1.1, x.seed + 5.0, 1.0));
    f.nod = vec3(0.12 * nod, yaw, 0.28 * dart(x.since * 0.8, x.seed + 9.0, 1.0));
    f.head = vec3(0.1 * yaw, 0.03 * nod - 0.04, 0.05 - 0.08 * yaw.abs()) * h;
    f
}

/// Le corps bascule sur les hanches, le bec frappe trois fois, et l'on relève la tête pour avaler.
fn peck(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let u = (x.since / 1.9).fract();
    let down = smooth(0.0, 0.14, u) * (1.0 - smooth(0.72, 0.9, u));
    let tap = (u * TAU * 5.0).cos().max(0.0).powi(2) * down;
    let aim = 0.35 * dart((x.since / 1.9).floor() + 0.9, x.seed, 1.0);
    f.tilt.x = 0.62 * down;
    f.nod = vec3(mix(-0.12, 1.0, down) - 0.25 * (1.0 - tap) * down, aim * down, 0.0);
    // Là où le cou arrive : un peu devant les pattes.
    let far = s.neck[0].z + (s.skull().y - s.neck[0].y) * 0.95 + h * 0.3;
    let spot = vec3(aim * h * 0.8, 0.012 + h * 0.5 * (1.0 - tap), far);
    f.head = (s.touch(spot, f.nod) * down).lerp(vec3(0.0, 0.02, -0.02) * h, 1.0 - down);
    f.jaw.x = 0.35 * (1.0 - tap) * down + 0.3 * bump(u, 0.9, 1.0) * (u * 160.0).sin().abs();
    f.tail[0].x += 0.35 * down;
    f
}

/// Un pied, puis l'autre, raclent la terre vers l'arrière ; puis on recule voir ce qu'il y a dessous.
fn scratch(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let u = (x.since / 1.5).fract();
    let on = smooth(0.0, 0.1, u) * (1.0 - smooth(0.62, 0.74, u));
    let k = ((u * 6.0) as usize) % 2;
    let v = (u * 6.0).fract();
    let away = smooth(0.0, 0.25, v) * (1.0 - smooth(0.85, 1.0, v));
    f.feet[k] = vec3(0.0, h * 0.28 * bump(v, 0.0, 0.42), h * mix(0.42, -0.62, smooth(0.25, 0.7, v)) * away) * on;
    f.toes[k] = 0.7 * smooth(0.35, 0.7, v) * away * on;
    f.shift = vec3(h * 0.12 * (if k == 0 { 1.0 } else { -1.0 }) * on, -h * 0.1 * on, 0.0);
    f.tilt = vec3(0.42, 0.08 * (v * PI).sin() * on, 0.0);
    f.nod = vec3(0.75, 0.0, 0.0);
    f.head = vec3(0.0, -0.95 - 0.25 * (1.0 - on), 0.75) * h;
    f.tail[0].x += 0.3;
    f
}

/// Le bec fouille sous l'aile, qui s'entrouvre.
fn preen(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let k = ((x.seed * 7.0 + x.since / 2.6).floor() as i32).rem_euclid(2) as usize;
    let side = k as f32 * 2.0 - 1.0;
    let nibble = (x.t * 15.0).sin() * bump((x.t * 0.7).fract(), 0.1, 0.8);
    let long = s.neck[0].distance(s.skull());
    f.nod = vec3(0.55 + 0.08 * nibble, side * 2.35, side * 0.2);
    f.head = vec3(side * long * 0.62, -long * 0.42 + 0.02 * nibble * long, -long * 0.42);
    f.tilt = vec3(-0.06, side * 0.1, 0.0);
    f.wings[k] = vec3(0.16, 0.12 + 0.03 * nibble, 0.0);
    f.fluff += 0.045;
    f.jaw.x = 0.16 + 0.12 * nibble;
    f.lid = 0.55;
    f
}

/// Toutes les plumes gonflent, et ça secoue du bec à la queue.
fn shake(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let wave = |late: f32| bump(x.since, 0.15 + late, 0.9 + late) * ((x.since - late) * 38.0).sin();
    f.fluff += 0.11 * bump(x.since, 0.0, 1.2);
    f.tilt.z = 0.1 * wave(0.08);
    f.nod = vec3(0.1, 0.35 * wave(0.0), 0.3 * wave(0.0));
    f.tail[0].y = 0.9 * wave(0.2);
    let loose = 0.14 * bump(x.since, 0.0, 1.2);
    f.wings = [vec3(loose, 0.1 * wave(0.1), 0.0), vec3(loose, -0.1 * wave(0.1), 0.0)];
    f.lid = 0.9 * bump(x.since, 0.05, 1.1);
    f
}

/// Dressé sur les pattes, le torse en avant, quelques grands battements pour le plaisir.
fn flap(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let h = s.stilt();
    let on = smooth(0.0, 0.25, x.since) * (1.0 - smooth(1.15, 1.45, x.since));
    let w = beat(on, 0.75 * on, x.since * 4.2);
    f.wings = [w, w];
    f.tilt.x = -0.42 * on;
    f.shift.y = h * on * (0.1 - 0.06 * (x.since * 4.2 * TAU).sin());
    f.head = vec3(0.0, 0.12, -0.18) * h * on;
    f.nod.x = -0.1 * on;
    f.toes = [0.3 * on; 4];
    f.tail[0].x -= 0.3 * on;
    f
}

/// La queue en l'air, la tête sous l'eau, et les pattes qui rament pour y rester.
fn dabble(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let long = s.neck[0].distance(s.skull());
    let down = smooth(0.1, 0.55, x.since) * (1.0 - smooth(2.3, 2.75, x.since));
    f.tilt = vec3(1.35 * down, 0.12 * (x.t * 2.3).sin() * down, 0.1 * (x.t * 5.0).sin() * down);
    f.shift = vec3(0.0, 0.02, -0.5 * long) * down;
    f.head = vec3(0.03 * (x.t * 6.0).sin(), -2.1 * long, 0.1 * long) * down;
    f.nod.x = 1.5 * down;
    f.tail[0].y += 0.5 * down * bump((x.t * 0.8).fract(), 0.0, 0.5) * (x.t * 34.0).sin();
    // S'essuyer d'un coup de tête en remontant.
    let wipe = bump(x.since, 2.55, 3.1);
    f.nod.y = 0.5 * wipe * (x.since * 40.0).sin();
    f
}

/// Sur l'eau : le corps s'assied à sa ligne de flottaison, et les palmes rament dessous.
fn swim(f: &mut Frame, x: &Now, s: &Skeleton) {
    let h = s.stilt();
    let g = Gait::new(x.pace, h);
    let stroke = x.t * mix(2.2, 9.0, smooth(0.0, 1.2, x.pace));
    let bob = vec3(0.0, 0.05 * (x.t * 1.9 + x.seed).sin(), 0.0) * h;
    f.shift += bob;
    f.head += bob * 0.4 + vec3(0.0, 0.0, 0.1 * (stroke * 2.0).sin() * g.go) * h;
    f.tilt += vec3(-0.05 * g.go + 0.02 * (x.t * 1.5).sin(), 0.05 * (stroke).sin() * g.go, 0.035 * (x.t * 1.3 + x.seed).sin());
    for k in 0..2 {
        let a = stroke + PI * k as f32;
        f.feet[k] = vec3(0.0, 0.3 + 0.18 * a.cos().max(0.0), -0.3 + 0.6 * a.sin()) * h + bob;
        f.toes[k] = 0.5 - 0.6 * a.cos();
    }
    let sail = cross(x);
    if sail > 0.0 {
        // Elle charge aussi sur l'eau, le cou tendu.
        let neck = s.skull().y;
        f.head = f.head.lerp(vec3(0.06 * (x.t * 7.0).sin(), -0.36 * neck, 0.36 * neck), sail);
        f.jaw.x = f.jaw.x.max(0.32 * sail);
        f.wings = f.wings.map(|w| w.lerp(beat(0.9, 0.55, x.t * 3.6), sail));
        f.tilt.x -= 0.12 * sail;
    }
}

/// Une poule en l'air : beaucoup de bruit pour peu de vol.
fn fly(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let heavy = if x.kind == Kind::Goose { 0.6 } else { 1.0 };
    let w = beat(1.0, 0.95, x.t * 7.5 * heavy + x.seed);
    let mut f = Frame { wings: [w, w], ..Frame::default() };
    f.tilt = vec3(-0.18 - (x.rise * 0.05).clamp(-0.3, 0.3), 0.0, 0.08 * (x.t * 9.0).sin());
    f.shift.y = -0.1 * h * (x.t * 7.5 * heavy * TAU).sin();
    for k in 0..2 {
        let a = x.t * 17.0 + PI * k as f32;
        f.feet[k] = vec3(0.0, 0.16 + 0.1 * a.sin(), 0.12 + 0.3 * a.cos()) * h;
        f.toes[k] = 0.8;
    }
    f.head = vec3(0.05 * (x.t * 11.0).sin(), 0.08, 0.12) * h;
    f.nod = vec3(-0.1, 0.25 * (x.t * 8.0).sin(), 0.0);
    f.jaw.x = 0.4 + 0.15 * (x.t * 25.0).sin();
    f.tail[0] = vec2(-0.35, 0.0);
    f
}

/// Dans les bras : une aile qui proteste, puis l'autre, et la tête qui surveille tout.
fn held(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let u = (x.t * 0.3 + x.seed * 0.6).fract();
    let fight = bump(u, 0.0, 0.3).max(1.0 - smooth(0.35, 0.95, x.since));
    let mut f = look(x, s);
    let w = beat(0.75 * fight, 0.7 * fight, x.t * 8.0);
    f.wings = [w, w];
    for k in 0..2 {
        let a = x.t * 14.0 + PI * k as f32;
        let hang = vec3(0.0, 0.05, 0.22 + 0.04 * (x.t * 2.0 + k as f32).sin());
        f.feet[k] = hang.lerp(vec3(0.0, 0.2 + 0.12 * a.sin(), 0.2 + 0.4 * a.cos()), fight) * h;
        f.toes[k] = 0.75;
    }
    f.jaw.x = 0.35 * fight * (x.t * 13.0).sin().max(0.0);
    f.fluff += 0.03;
    f
}

/// Tenue par les pattes au-dessus de quelqu'un qui plane : elle fait tout le travail.
fn glide(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let k = x.t * 4.4;
    let w = beat(1.0, 0.8, k);
    let mut f = Frame { wings: [w, w], ..Frame::default() };
    f.shift.y = h * (0.1 - 0.16 * (k * TAU).sin());
    f.tilt.x = 0.16;
    f.head = vec3(0.0, 0.05, 0.3) * h;
    f.nod = vec3(0.05, 0.12 * (x.t * 1.7).sin(), 0.0);
    f.jaw.x = 0.22 + 0.2 * (x.t * 3.1).sin().max(0.0);
    f.tail[0].x = -0.2 + 0.12 * (k * TAU).cos();
    f
}

/// Quelques battements pour monter, puis de longs planés. Avant de se poser, elle freine, le ventre en avant et les pattes tendues.
fn soar(x: &Now, s: &Skeleton) -> Frame {
    let h = s.stilt();
    let long = s.neck[0].distance(s.skull());
    let brake = 1.0 - smooth(1.6, 4.0, x.pace);
    let climb = smooth(0.2, 1.6, x.rise);
    let work = smooth(0.1, 0.6, (x.t * 0.55 + x.seed * 3.0).sin()).max(climb).max(brake);
    let k = x.t * mix(2.5, 3.6, climb.max(brake)) + x.seed;
    // Au repos, l'aile est un peu relevée et son bout retombe.
    let w = beat(1.0, 0.6 * work, k) + vec3(0.0, 0.14, -0.3 * (1.0 - work));
    let mut f = Frame { wings: [w, w], ..Frame::default() };
    f.shift.y = -0.16 * h * work * (k * TAU).sin();
    f.tilt.x = 0.06 - (x.rise * 0.07).clamp(-0.3, 0.3) - 0.6 * brake;
    for k in 0..2 {
        f.feet[k] = vec3(0.0, 0.45, -1.15).lerp(vec3(0.0, 0.05, 0.75), brake) * h;
        f.toes[k] = mix(1.5, -0.5, brake);
    }
    f.head = vec3(0.0, mix(-0.5, 0.1, brake), mix(0.42, -0.15, brake)) * long;
    f.nod = vec3(0.12 + 0.2 * brake, 0.5 * dart(x.t * 0.45, x.seed, 1.0) * (1.0 - brake), 0.0);
    f.tail[0].x = -0.45 * brake;
    f
}

/// Le bec dans la poitrine, puis au ciel, et tout le port est au courant.
fn cry(x: &Now, s: &Skeleton) -> Frame {
    let mut f = still(x, s);
    let long = s.neck[0].distance(s.skull());
    let bow = bump(x.since, 0.0, 0.75);
    let up = smooth(0.45, 0.75, x.since) * (1.0 - smooth(1.75, 2.05, x.since));
    let shout = (x.since * 20.0).sin();
    f.nod.x = 0.85 * bow - 0.8 * up;
    f.head = vec3(0.0, -0.4 * bow + 0.08 * up, 0.25 * bow - 0.12 * up) * long;
    f.jaw.x = up * (0.42 + 0.16 * shout);
    f.tilt.x = 0.14 * bow - 0.1 * up;
    f.fluff += 0.03 * up;
    f
}
