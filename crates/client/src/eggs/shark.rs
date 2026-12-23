//! Le requin : le carton d'abord, puis le baril, l'ombre, l'aileron, le silence… et la bouche.
//!
//! Tout se déduit de la scène de l'hôte : le temps, son âge, et la victime. Qui arrive au milieu voit la bête où elle en est.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::BodyId;
use game::eggs::Egg;
use game::eggs::shark::{AWAY, BALLOON, BURP, FAKE, GULP, HUSH, JOKE, LASTS, POP, RISE, SEEN, SPIT, UNDER, hoax, seaward};
use world::noise::smooth;
use world::secrets::id as secret;

use super::{Hush, scene};
use crate::cast::{Gobbled, Placed};
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paint, Paints};
use crate::party::Party;
use crate::sound::{Menace, Noise, Play, Score};
use crate::stroll::Hero;

/// Les mâchoires se referment à cet instant de `GULP` ; le bruit est réglé dessus.
const SNAP: f32 = 0.9;
/// Il rote à cet instant de `BURP`.
const BELCH: f32 = 1.55;
/// L'ardoise crisse à cet instant de `SPIT`, juste avant que Firmin ne parle.
const NAILS: f32 = 2.2;
/// Le ballon lâche tout à cet instant de `BALLOON`.
const FLY: f32 = 4.2;
/// Le baril suit au bout de sa corde, avec ce retard.
const TOW: f32 = 1.0;
/// Le creux de la bouche, dans son repère.
const MAW: Vec3 = vec3(0.0, -0.3, 3.9);

/// Un morceau du décor de la scène.
#[derive(Component, Clone, Copy, PartialEq)]
enum Part {
    Beast,
    Jaw,
    Tail,
    /// Une par personne qui l'a rencontré aujourd'hui. En se sauvant aussi, on en perd une.
    Sock(u8),
    Barrel,
    Cardboard,
    Kid(u8),
}

impl Part {
    fn model(self) -> &'static str {
        match self {
            Part::Beast => "requin",
            Part::Jaw => "requin:machoire",
            Part::Tail => "requin:queue",
            Part::Sock(_) => "chaussette",
            Part::Barrel => "tonneau",
            Part::Cardboard => "fauxAileron",
            Part::Kid(0) => "farceur:0",
            Part::Kid(_) => "farceur:1",
        }
    }
}

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (play, shade).chain()).add_systems(PostUpdate, act.before(Placed));
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let far = VisibilityRange::abrupt(0.0, 320.0);
    let make = |part: Part| (piece(&library, &paints, part.model(), WHITE, WHITE), part, far.clone());
    let hidden = (Transform::default(), Visibility::Hidden);
    commands.spawn((make(Part::Beast), hidden)).with_children(|p| {
        p.spawn((make(Part::Jaw), Transform::from_xyz(0.0, -0.25, 2.3)));
        p.spawn((make(Part::Tail), Transform::from_xyz(0.0, 0.0, -5.0)));
        for (k, at) in [vec3(0.98, -0.42, 4.2), vec3(-0.86, -0.42, 4.65), vec3(1.06, -0.4, 3.6), vec3(-1.04, -0.4, 3.75)].iter().enumerate()
        {
            p.spawn((make(Part::Sock(k as u8)), Transform::from_translation(*at), Visibility::Hidden));
        }
    });
    for part in [Part::Barrel, Part::Cardboard, Part::Kid(0), Part::Kid(1)] {
        commands.spawn((make(part), hidden));
    }
}

/// La bête à un instant : où, tournée comment, gonflée de combien, et la bouche.
#[derive(Clone, Copy, Debug)]
struct Pose {
    at: Vec3,
    turn: Quat,
    size: Vec3,
    jaw: f32,
}

/// Le nez levé de tant, face à ce cap.
fn aim(yaw: f32, up: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-up)
}

fn heading(v: Vec2) -> f32 {
    v.x.atan2(v.y)
}

fn flat(v: Vec2) -> Vec3 {
    vec3(v.x, 0.0, v.y)
}

/// Sa route pendant la montée, autour de la victime : droit du large, par-dessous, puis en cercles de plus en plus serrés.
fn route(age: f32, sea: Vec2) -> Vec2 {
    let side = sea.perp();
    let straight = sea * (60.0 - 8.5 * age) + side * (age * 0.8).sin() * 1.6;
    let t = age - SEEN;
    let turn = 0.55 * t + 0.11 * t * t.max(0.0);
    let round = Vec2::from_angle(turn).rotate(-sea) * (14.0 - 9.0 * smooth(0.0, 5.5, t));
    straight.lerp(round, smooth(8.2, 10.4, age))
}

fn course(age: f32, sea: Vec2) -> f32 {
    heading(route(age + 0.05, sea) - route(age - 0.05, sea))
}

/// Là-haut, vidé à toute vitesse : il recule, forcément, puisque l'air sort par la bouche.
fn flight(u: f32, sea: Vec2) -> Vec3 {
    let loops = vec2((u * 4.4).sin(), 0.6 * (u * 6.1).cos() - 0.6) * 5.0 * (u * 1.4).min(1.0);
    let out = sea * (3.4 * u * u + loops.y) + sea.perp() * loops.x;
    flat(out) + Vec3::Y * (6.2 * (1.0 - u / 4.6) + 11.0 * (u * 0.72).sin().max(0.0) + 1.6 * (u * 7.0).sin())
}

/// Où il est, autour de sa victime ou de l'endroit de la scène.
fn pose(step: u8, age: f32, near: Vec3, sea: Vec2) -> Option<Pose> {
    let still = |at: Vec3, turn: Quat, jaw: f32| Pose { at: near + at, turn, size: Vec3::ONE, jaw };
    // De trois quarts devant qui regarde du large.
    let face = heading(vantage(sea)) + 0.95;
    Some(match step {
        RISE => {
            let deep = -7.0 + 2.6 * smooth(4.6, 7.0, age) + 2.15 * smooth(SEEN - 0.3, SEEN + 0.8, age) - 4.5 * smooth(14.2, 15.0, age);
            still(flat(route(age, sea)).with_y(deep), aim(course(age, sea), 0.0), 0.08)
        }
        HUSH => still(Vec3::Y * -14.0, aim(face, PI / 2.0), 0.7),
        GULP => {
            // La gueule paraît d'abord et attend, grande ouverte ; puis tout le reste suit.
            let up = -14.0 + 10.6 * smooth(0.0, 0.5, age) + 1.8 * smooth(0.5, SNAP, age) + 2.6 * smooth(SNAP - 0.1, 1.35, age)
                - 8.0 * smooth(1.45, 2.2, age);
            let shut = smooth(SNAP - 0.07, SNAP, age);
            // La gorge vient sous la victime, pas le museau.
            let turn = aim(face, PI / 2.0 - 0.5 * smooth(1.5, 2.2, age));
            still(turn * vec3(0.0, -MAW.y, 0.0) + Vec3::Y * up, turn, 0.8 - 0.74 * shut)
        }
        BURP => {
            let up = -7.0 + 6.4 * smooth(0.0, 0.5, age) - 6.5 * smooth(2.4, 3.0, age);
            let chew = 0.2 * (age * 8.0).sin().abs() * smooth(0.3, 0.5, age) * (1.0 - smooth(1.15, 1.3, age));
            let burp = smooth(BELCH - 0.05, BELCH + 0.1, age) * (1.0 - smooth(BELCH + 0.8, BELCH + 0.95, age));
            still(Vec3::Y * (up + (age * 2.2).sin() * 0.1), aim(face, 0.55), 0.06 + chew + burp * (0.3 + 0.05 * (age * 60.0).sin()))
        }
        SPIT => {
            // Face au ponton, la bouche déjà grande ouverte.
            let up = -2.2 + 1.7 * smooth(0.0, 0.25, age) - 6.0 * smooth(4.6, 5.8, age);
            let lick = 0.14 * (age * 7.0).sin().abs() * smooth(1.2, 1.4, age) * (1.0 - smooth(4.2, 4.5, age));
            still(Vec3::Y * up, aim(PI, 0.6), 0.8 - 0.74 * smooth(0.35, 0.7, age) + lick)
        }
        BALLOON => {
            let grown = smooth(0.7, POP, age) * 0.22 + smooth(POP, 2.8, age) * 0.85;
            let u = (age - FLY).max(0.0);
            let left = grown * (1.0 - 0.9 * smooth(0.0, 3.6, u));
            let shiver = 0.03 * (age * 47.0).sin() * smooth(0.5, POP, age) * (1.0 - smooth(0.0, 0.3, u));
            let size = vec3(1.0 + left + shiver, 1.0 + left - shiver, 1.0 + left * 0.3);
            let gape = smooth(POP - 0.08, POP, age) * (1.0 - smooth(POP + 0.35, POP + 0.7, age));
            let flap = smooth(0.0, 0.15, u) * (0.32 + 0.2 * (age * 41.0).sin());
            let up = -7.0 + 6.4 * smooth(0.0, 0.5, age) + 6.6 * smooth(2.2, FLY, age);
            let calm = Pose { size, ..still(Vec3::Y * up, aim(face, 0.55 - 0.45 * smooth(2.2, 3.6, age)), 0.08 + 0.72 * gape + flap) };
            if u == 0.0 {
                return Some(calm);
            }
            let go = flight(u + 0.04, sea) - flight(u - 0.04, sea);
            let back = Quat::from_rotation_arc(Vec3::Z, -go.normalize_or(Vec3::NEG_Z)) * Quat::from_rotation_z(u * 5.0);
            let turn = calm.turn.slerp(back, smooth(0.0, 0.25, u));
            Pose { at: near + flight(u, sea), turn, ..calm }
        }
        AWAY => {
            let away = sea * (3.0 + 9.0 * age);
            still(flat(away).with_y(-2.4 - 4.5 * smooth(1.2, 2.8, age)), aim(heading(sea), 0.0), 0.08)
        }
        _ => return None,
    })
}

/// D'où l'on filme la bouche : du large et de côté, l'île derrière.
fn vantage(sea: Vec2) -> Vec2 {
    (sea * 0.62 + sea.perp() * 0.78).normalize()
}

/// Où flotte le baril, son cap, et combien il est enfoncé.
fn barrel(step: u8, age: f32, near: Vec3, sea: Vec2) -> Option<(Vec3, f32)> {
    let at = |v: Vec2, y: f32| near + flat(v).with_y(y);
    Some(match step {
        RISE => {
            let t = age - TOW;
            // Il plonge avec la bête pour passer dessous, et ressort derrière elle comme un bouchon.
            let deep = smooth(UNDER - 0.3, UNDER + 0.1, age) * (1.0 - smooth(SEEN + 0.5, SEEN + 0.8, age));
            let hop = 0.7 * (PI * ((age - SEEN - 0.75) / 0.7).clamp(0.0, 1.0)).sin();
            (at(route(t, sea), hop - 2.6 * deep), course(t, sea))
        }
        HUSH | GULP => {
            let t = LASTS[RISE as usize] - TOW;
            let pulled = if step == GULP { smooth(0.12, 0.4, age) } else { 0.0 };
            (at(route(t, sea) * (1.0 - 0.5 * pulled), -2.8 * pulled), course(t, sea))
        }
        BURP | BALLOON => {
            let t = age - 0.9;
            let hop = 0.9 * (PI * (t / 0.7).clamp(0.0, 1.0)).sin();
            (at(vantage(sea).perp() * 4.6 - sea * 1.5, hop - 2.8 * (1.0 - smooth(0.0, 0.2, t))), 0.6)
        }
        SPIT => (at(vec2(-4.4, 1.4), -2.8 * smooth(4.6, 5.4, age)), 0.9),
        _ => return None,
    })
}

/// La scène du moment, vue d'ici.
struct Now {
    step: u8,
    age: f32,
    since: u32,
    mine: bool,
    /// La victime tant qu'il la suit, l'endroit ensuite.
    near: Vec3,
    sea: Vec2,
}

fn now(party: &Party, hero: &Hero, land: &Land) -> Option<Now> {
    let (s, age) = scene(party, Egg::Shark)?;
    let (home, mine) = (Vec3::from(s.at), s.who == party.me);
    let live = if mine { Some(hero.walker.at) } else { party.at(BodyId::from(s.who)).map(|p| p.at) };
    let near = if matches!(s.step, FAKE | RISE) { live.unwrap_or(home).with_y(0.0) } else { home };
    Some(Now { step: s.step, age, since: s.since, mine, near, sea: seaward(&land.0, home) })
}

/// D'où l'on filme, et vers où.
type Shot = (Vec3, Vec3);

/// La scène rend la caméra, sauf si la remise des prix ou le menu vient de la prendre.
fn gives_back(ours: Option<Shot>, fixed: Option<Shot>) -> bool {
    ours.is_some() && ours == fixed
}

/// La musique, les bruits, la caméra et l'écume.
fn play(
    (party, hero, land): (Res<Party>, Res<Hero>, Res<Land>),
    (mut hush, mut menace, mut eye, mut gobbled): (ResMut<Hush>, ResMut<Menace>, ResMut<Eye>, ResMut<Gobbled>),
    (mut sound, mut specks): (MessageWriter<Play>, ResMut<Specks>),
    time: Res<Time>,
    mut was: Local<(u32, f32)>,
    mut shot: Local<Option<Shot>>,
) {
    let scene = now(&party, &hero, &land);
    gobbled.0 = scene.as_ref().filter(|n| hides(n.step, n.age)).and_then(|_| self::scene(&party, Egg::Shark)).map(|s| s.0.who);
    let rise = scene.as_ref().is_some_and(|n| n.step == RISE);
    let film = scene.as_ref().filter(|n| n.mine).and_then(|n| film(n, hero.walker.at, eye.ahead()));
    if film.is_some() {
        if shot.is_none() {
            eye.glide(if rise { 1.0 } else { 0.45 });
        }
        eye.fixed = film;
    } else if gives_back(*shot, eye.fixed) {
        eye.fixed = None;
        match &scene {
            // L'aileron vient de percer entre la plage et nous : au ras de l'eau, d'un coup, face à lui.
            Some(n) if rise => eye.yaw = heading(n.sea),
            Some(_) => eye.glide(1.1),
            // Scène coupée : on est peut-être déjà à l'autre bout de l'île.
            None => {}
        }
    }
    *shot = film;
    let Some(n) = scene else { return };
    let (step, age, near, sea) = (n.step, n.age, n.near, n.sea);
    // Pas pour qui arrive au milieu : ce qui est passé est passé.
    let last = if was.0 == n.since { was.1 } else { if age < 1.0 { -1.0 } else { age } };
    // L'heure de l'hôte se recale parfois en arrière : rien ne se rejoue pour autant.
    *was = (n.since, age.max(last));
    let cue = |at: f32| last < at && age >= at;
    let far = near.distance(eye.target);
    let close = 1.0 - smooth(70.0, 130.0, far);

    let (tense, sour) = match step {
        FAKE => (0.78 * (age / LASTS[FAKE as usize]).min(1.0), 0.0),
        JOKE if age < 1.5 => (0.78, smooth(0.15, 1.4, age)),
        RISE => (0.3 * smooth(0.0, UNDER, age) + 0.22 * smooth(UNDER, SEEN, age) + 0.48 * smooth(SEEN, 14.0, age), 0.0),
        _ => (-1.0, 0.0),
    };
    if tense >= 0.0 {
        menace.play(Score { near: tense, loud: close * (0.45 + 0.55 * tense), sour, tuba: matches!(step, FAKE | JOKE) });
    }
    if matches!(step, FAKE | RISE | HUSH | GULP) {
        hush.ask(close);
    }

    let mut heard = |at: f32, noise: Noise, place: Vec3, loud: f32| {
        if cue(at) {
            sound.write(Play::at(noise, place).loud(loud));
        }
    };
    let spot = barrel(step, age, near, sea).map_or(near, |b| b.0);
    let beast = pose(step, age, near, sea);
    let snout = beast.map_or(near, |p| p.at + p.turn * (vec3(0.0, 0.0, 5.6) * p.size));
    match step {
        RISE => {
            heard(UNDER - 0.2, Noise::Barrel, spot, 0.5);
            heard(SEEN + 0.7, Noise::Barrel, spot, 0.7);
            heard(SEEN, Noise::Splash, beast.map_or(near, |p| p.at.with_y(0.0)), 0.6);
        }
        GULP => {
            heard(0.0, Noise::Jaws, near, 1.0);
            heard(0.2, Noise::Barrel, spot, 0.6);
            heard(1.6, Noise::Splash, near, 1.0);
        }
        BURP => {
            heard(0.0, Noise::Clock, snout, 0.8);
            heard(1.1, Noise::Barrel, spot, 0.6);
            heard(BELCH, Noise::Belch, snout, 1.0);
            heard(2.6, Noise::Splash, near, 0.7);
        }
        SPIT => {
            heard(0.0, Noise::Throw, near, 1.0);
            heard(0.1, Noise::Belch, near, 0.6);
            heard(0.0, Noise::Splash, near, 1.0);
            heard(1.0, Noise::Clock, snout, 0.6);
            heard(NAILS, Noise::Nails, land.0.spot("ponton").at + Vec3::Y, 0.9);
        }
        BALLOON => {
            heard(0.0, Noise::Clock, snout, 0.8);
            heard(0.7, Noise::Swell, snout, 0.8);
            heard(POP, Noise::Rocket, snout, 1.0);
            heard(POP, Noise::Boing, snout, 0.8);
            heard(POP + 0.9, Noise::Swell, snout, 0.9);
            heard(FLY, Noise::Fizzle, snout, 1.0);
            heard(8.6, Noise::Plop, eye.target, 0.5);
        }
        _ => {}
    }

    let dt = time.delta_secs();
    match step {
        RISE | AWAY => {
            if let Some(p) = beast.filter(|p| p.at.y > -3.6) {
                let ahead = p.turn * Vec3::Z;
                wake(&mut specks, p.at.with_y(0.0) - ahead * 0.4, ahead, dt * 26.0);
            }
            if step == RISE && spot.y > -0.8 {
                let ahead = Quat::from_rotation_y(course(age - TOW, sea)) * Vec3::Z;
                wake(&mut specks, spot.with_y(0.0), ahead, dt * 22.0);
            }
            if cue(SEEN + 0.7) || cue(UNDER - 0.1) {
                foam(&mut specks, spot.with_y(0.0), 30, 1.0);
            }
        }
        JOKE if cue(0.3) => foam(&mut specks, near, 40, 0.9),
        GULP => {
            if cue(0.2) {
                foam(&mut specks, near, 50, 2.2);
            }
            if cue(SNAP - 0.05) || cue(1.7) {
                foam(&mut specks, near, 110, 3.2);
                specks.splash(near, 3.0);
            }
            if cue(SNAP) {
                specks.stars(near + Vec3::Y * 4.4, 10, 0xffe9a0);
            }
        }
        BURP => {
            if cue(0.15) || cue(2.6) {
                foam(&mut specks, near, 60, 1.8);
            }
            if (BELCH..BELCH + 0.9).contains(&age) {
                bubbles(&mut specks, snout, beast.map_or(Vec3::Y, |p| p.turn * Vec3::Z), dt * 60.0);
            }
        }
        SPIT if cue(0.0) => {
            foam(&mut specks, near, 80, 2.4);
            specks.splash(near + vec3(0.0, 1.5, -3.0), 2.4);
        }
        BALLOON => {
            if cue(0.15) {
                foam(&mut specks, near, 60, 1.8);
            }
            if cue(POP) {
                specks.sparks(snout, 60, 7.0, 0xffc85a);
                specks.stars(snout, 14, 0xffe9a0);
            }
            if age > FLY && snout.y > 0.0 {
                bubbles(&mut specks, snout, beast.map_or(Vec3::Y, |p| p.turn * Vec3::Z), dt * 45.0);
            }
        }
        _ => {}
    }
}

/// Est-il dans son ventre ?
fn hides(step: u8, age: f32) -> bool {
    match step {
        GULP => age >= SNAP,
        BURP => true,
        BALLOON => age < POP,
        _ => false,
    }
}

/// Ce que la victime ne verrait pas de ses propres yeux : les farceurs, l'ombre, la bouche, le rot, puis son retour en vol plané.
fn film(n: &Now, me: Vec3, ahead: Vec2) -> Option<Shot> {
    let from = n.near + flat(vantage(n.sea)) * 12.5 + Vec3::Y * 2.7;
    match n.step {
        JOKE if n.age < 4.0 => {
            let back = (me - n.near).with_y(0.0).normalize_or(Vec3::Z);
            Some((n.near + back * 3.0 + back.cross(Vec3::Y) * 1.5 + Vec3::Y * 1.15, n.near + Vec3::Y * 0.45))
        }
        // À la verticale, sans tourner la tête de personne.
        RISE if (UNDER - 1.1..SEEN).contains(&n.age) => Some((n.near + flat(ahead * -9.0) + Vec3::Y * 17.0, n.near + flat(ahead))),
        GULP | BURP => Some((from, n.near + Vec3::Y * 1.9)),
        BALLOON if n.age < 7.6 => {
            let to = pose(BALLOON, n.age, n.near, n.sea)?.at;
            // On recule : il prend de la place.
            let from = from + (from - n.near).with_y(1.0) * 0.6 * smooth(1.4, 3.2, n.age);
            Some((from, (n.near + Vec3::Y * 1.9).lerp(to, smooth(2.0, 3.4, n.age))))
        }
        SPIT if n.age < 1.7 => Some((n.near + vec3(-4.6, 4.4, -26.0), me + Vec3::Y * 0.9)),
        _ => None,
    }
}

/// Le sillage : deux traits d'écume qui s'écartent, et des ronds qui s'élargissent.
fn wake(specks: &mut Specks, at: Vec3, ahead: Vec3, much: f32) {
    if specks.dice.next() > much {
        return;
    }
    for side in [-1.0, 1.0] {
        let across = ahead.cross(Vec3::Y) * side;
        let mut s = Speck::new(Sort::Flake, at + across * 0.3 + Vec3::Y * 0.08, specks.dice.range(0.05, 0.13), 1.1, 0xf4fbff);
        s.vel = across * specks.dice.range(0.7, 1.3) + ahead * 0.5 + Vec3::Y * specks.dice.range(0.2, 0.9);
        (s.fall, s.drag) = (2.2, 0.8);
        specks.add(s);
    }
    if specks.dice.next() < 0.3 {
        specks.ripple(at, 0.9);
    }
}

/// Une gerbe : des gouttes de toutes les tailles, et la mer qui s'ouvre en ronds.
fn foam(specks: &mut Specks, at: Vec3, n: usize, force: f32) {
    for _ in 0..n {
        let a = specks.dice.next() * TAU;
        let out = vec3(a.sin(), 0.0, a.cos()) * specks.dice.range(0.3, 1.0);
        let size = specks.dice.range(0.25, 0.75).powi(2) * 0.4;
        let mut s = Speck::new(Sort::Flake, at + out * force * 0.75, size, 1.1, 0xf4fbff);
        s.vel = out * force * 1.4 + Vec3::Y * force * specks.dice.range(0.6, 2.8);
        (s.fall, s.drag) = (13.0, 0.3);
        specks.add(s);
    }
    for k in 1..=3 {
        specks.ripple(at, force * 0.6 * k as f32);
    }
}

fn bubbles(specks: &mut Specks, at: Vec3, ahead: Vec3, much: f32) {
    if specks.dice.next() > much {
        return;
    }
    let mut any = || specks.dice.range(-1.0, 1.0);
    let off = vec3(any(), any(), any());
    let mut s = Speck::new(Sort::Bubble, at + off * 0.5, 0.2 + 0.14 * off.x, 1.7, 0xd8f4ff);
    s.vel = ahead * 3.4 + off * 1.3 + Vec3::Y;
    (s.drag, s.grow, s.fall) = (1.4, 0.1, -0.8);
    specks.add(s);
}

/// Son ombre sur l'eau. Seule la mer est refaite, et seulement pendant la scène.
fn shade(
    (party, hero, land, paints): (Res<Party>, Res<Hero>, Res<Land>, Res<Paints>),
    mut materials: ResMut<Assets<Paint>>,
    mut last: Local<Vec4>,
) {
    let beast = now(&party, &hero, &land).map_or(Vec4::ZERO, |n| {
        let dark = match n.step {
            RISE => 0.95 * smooth(4.6, 6.4, n.age) * (1.0 - 0.45 * smooth(SEEN, SEEN + 1.5, n.age)) * (1.0 - smooth(14.2, 15.0, n.age)),
            HUSH => -smooth(0.25, LASTS[HUSH as usize], n.age) * 0.75,
            GULP => -0.75 - 0.25 * smooth(0.0, 0.5, n.age) + smooth(1.0, 2.1, n.age),
            AWAY => 0.5 * (1.0 - smooth(1.2, 2.8, n.age)),
            _ => 0.0,
        };
        let at = pose(n.step, n.age, n.near, n.sea).map_or(n.near, |p| p.at);
        let yaw = if n.step == RISE { course(n.age, n.sea) } else { heading(n.sea) };
        vec4(at.x, at.z, yaw, if dark.abs() < 0.01 { 0.0 } else { dark })
    });
    if (beast.w != 0.0 || last.w != 0.0)
        && let Some(mut m) = materials.get_mut(&paints.water)
    {
        m.sky.beast = beast;
    }
    *last = beast;
}

/// Chacun à sa place.
fn act(
    (party, hero, land, time): (Res<Party>, Res<Hero>, Res<Land>, Res<Time>),
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    mut was: Local<Option<(u8, Pose, Pose)>>,
) {
    let t = time.elapsed_secs();
    let scene = now(&party, &hero, &land);
    let beast = scene.as_ref().and_then(|n| {
        let mut p = pose(n.step, n.age, n.near, n.sea)?;
        // D'un temps à l'autre, il glisse au lieu de sauter. Sous l'eau, personne ne regarde.
        let from = match *was {
            Some((step, from, _)) if step == n.step => from,
            Some((_, _, last)) => last,
            None => p,
        };
        if matches!(n.step, AWAY | BURP | BALLOON) {
            let f = smooth(0.0, if n.step == AWAY { 1.2 } else { 0.45 }, n.age);
            (p.at, p.turn) = (from.at.lerp(p.at, f), from.turn.slerp(p.turn, f));
        }
        *was = Some((n.step, from, p));
        Some(p)
    });
    if beast.is_none() {
        *was = None;
    }
    let fed = party.state.as_ref().map_or(0, |s| s.players.iter().filter(|p| p.secrets & (1 << secret::FIN) != 0).count());
    for (part, mut at, mut seen) in &mut parts {
        let place = match *part {
            Part::Beast => beast.map(|p| Transform { translation: p.at, rotation: p.turn, scale: p.size }),
            Part::Jaw => beast.map(|p| at.with_rotation(Quat::from_rotation_x(p.jaw))),
            Part::Tail => beast.map(|_| at.with_rotation(Quat::from_rotation_y((t * 6.5).sin() * 0.34))),
            // Elles pendent vraiment, où qu'il ait le nez.
            Part::Sock(k) => beast
                .filter(|_| usize::from(k) < fed)
                .map(|p| at.with_rotation(p.turn.inverse() * Quat::from_rotation_z((t * 3.1 + f32::from(k)).sin() * 0.22))),
            Part::Barrel => scene.as_ref().and_then(|n| barrel(n.step, n.age, n.near, n.sea)).map(|(p, yaw)| {
                let rock = Quat::from_rotation_z((t * 2.3).sin() * 0.12) * Quat::from_rotation_x((t * 1.7).sin() * 0.3);
                Transform::from_translation(p + Vec3::Y * (t * 2.1).sin() * 0.06).with_rotation(Quat::from_rotation_y(yaw) * rock)
            }),
            Part::Cardboard => scene.as_ref().and_then(|n| {
                let bob = (t * 2.6).sin() * 0.05;
                let (off, tip, deep) = match n.step {
                    FAKE => (hoax(n.sea, n.age), 0.07 * (t * 5.3).sin(), 0.0),
                    JOKE => (Vec3::ZERO, 1.25 * smooth(0.1, 0.55, n.age), smooth(3.7, 4.3, n.age)),
                    _ => return None,
                };
                let turn = Quat::from_rotation_y(heading(-n.sea)) * Quat::from_rotation_z(tip);
                Some(Transform::from_translation(n.near + off + Vec3::Y * (bob - 1.6 * deep)).with_rotation(turn))
            }),
            Part::Kid(k) => scene.as_ref().filter(|n| n.step == JOKE).map(|n| {
                let side = if k == 0 { 0.85 } else { -0.85 };
                let laugh = (n.age * 13.0 + f32::from(k) * 2.0).sin().abs() * 0.07;
                let late = 0.12 * f32::from(k);
                let up = laugh - 1.2 * (1.0 - smooth(0.25 + late, 0.5 + late, n.age)) - 1.2 * smooth(3.6 + late, 4.0 + late, n.age);
                let turn = Quat::from_rotation_y(heading(-n.sea) - side * 0.25) * Quat::from_rotation_z(laugh * side * 1.5);
                Transform::from_translation(n.near + flat(n.sea.perp() * side - n.sea * 0.3).with_y(up)).with_rotation(turn)
            }),
        };
        seen.set_if_neq(if place.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(place) = place {
            *at = place;
        }
    }
}

#[cfg(test)]
mod tests {
    use world::models::models;

    use super::*;

    const SEA: Vec2 = Vec2::Y;

    #[test]
    fn every_part_has_its_model() {
        let kids = [Part::Kid(0), Part::Kid(1)];
        for part in [Part::Beast, Part::Jaw, Part::Tail, Part::Sock(0), Part::Barrel, Part::Cardboard].into_iter().chain(kids) {
            assert!(models().names().any(|n| n == part.model()), "{}", part.model());
        }
    }

    #[test]
    fn he_only_gives_back_his_own_camera() {
        let (ours, gala) = (Some((Vec3::X, Vec3::Y)), Some((Vec3::Z, Vec3::Y)));
        assert!(gives_back(ours, ours));
        assert!(!gives_back(ours, gala) && !gives_back(ours, None) && !gives_back(None, None) && !gives_back(None, gala));
    }

    #[test]
    fn he_is_always_somewhere_sensible() {
        for step in RISE..=AWAY {
            for k in 0..(LASTS[step as usize] * 40.0) as u32 {
                let age = k as f32 / 40.0;
                let p = pose(step, age, Vec3::ZERO, SEA).unwrap();
                assert!(p.at.is_finite() && p.turn.is_normalized() && p.size.min_element() > 0.8, "{step} à {age} : {p:?}");
                assert!((0.0..=0.95).contains(&p.jaw), "{step} à {age} : bouche {}", p.jaw);
                assert!(barrel(step, age, Vec3::ZERO, SEA).is_none_or(|b| b.0.is_finite()));
            }
        }
        assert!(pose(FAKE, 1.0, Vec3::ZERO, SEA).is_none() && pose(200, 1.0, Vec3::ZERO, SEA).is_none());
    }

    #[test]
    fn he_passes_right_under_then_circles_closer() {
        let near = |age| route(age, SEA).length();
        let under = (0..60).map(|k| near(UNDER + k as f32 * 0.05)).fold(f32::MAX, f32::min);
        assert!(under < 1.8, "il passe à {under} m");
        assert!(near(11.0) > 9.0 && near(15.0) < 6.0);
        // Jamais plus vite qu'un vrai, et jamais un saut.
        assert!((1..600).all(|k| route(k as f32 * 0.025, SEA).distance(route((k - 1) as f32 * 0.025, SEA)) < 0.5));
        // L'aileron, à trois mètres neuf du ventre, ne dépasse qu'une fois passé dessous.
        let tip = |age| pose(RISE, age, Vec3::ZERO, SEA).unwrap().at.y + 3.88;
        assert!(tip(UNDER + 1.0) < 0.0 && tip(12.0) > 1.2);
    }

    #[test]
    fn the_mouth_closes_on_them() {
        let p = pose(GULP, SNAP, Vec3::ZERO, SEA).unwrap();
        let maw = p.at + p.turn * MAW;
        // Lancé à onze mètres par seconde depuis la surface, on retombe vers là.
        assert!(maw.xz().length() < 0.4 && (0.5..3.0).contains(&maw.y), "la bouche est en {maw}");
        assert!(p.jaw < 0.1 && pose(GULP, SNAP - 0.15, Vec3::ZERO, SEA).unwrap().jaw > 0.7);
        assert!(!hides(GULP, SNAP - 0.1) && hides(GULP, SNAP) && hides(BURP, 0.0) && !hides(SPIT, 0.0));
    }
}
