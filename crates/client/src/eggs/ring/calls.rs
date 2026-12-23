//! Ce qui arrive quand on se trompe de numéro, et le facteur, qui frappe toujours chez les gens quand l'iris est fermé.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game::eggs::Egg;
use game::eggs::ring::{ENTRANCE, HEN, KNOCK, PHONE, STORM, word};
use world::noise::smooth;
use world::whispers::raps;

use super::{HEART, Works, close, middle, passed, ripple};
use crate::eggs::{Hush, scene};
use crate::eye::Eye;
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land};
use crate::party::Party;
use crate::sound::{Noise, Play};

/// Le temps qu'il remette son sac sur l'épaule avant de frapper.
const LEAD: f32 = 0.6;
/// Ses pas à elle, de plus en plus proches.
const STEPS: [f32; 5] = [0.5, 1.3, 2.0, 2.55, 3.0];

pub fn plug(app: &mut App) {
    app.add_systems(Update, answer.after(super::listen));
}

fn answer(
    time: Res<Time>,
    (land, party): (Res<Land>, Res<Party>),
    (mut works, mut eye, mut hour, mut specks, mut hush): (ResMut<Works>, ResMut<Eye>, ResMut<Hour>, ResMut<Specks>, ResMut<Hush>),
    mut play: MessageWriter<Play>,
    mut last: Local<(u32, f32)>,
) {
    let Some((s, age)) = scene(&party, Egg::Ring) else {
        *last = default();
        return;
    };
    let island = &*land.0;
    let ring = s.ring();
    let (at, turn, ahead) = middle(island, ring);
    let heed = close(island, ring, eye.target);
    // Qui arrive au milieu prend la suite, sans rejouer le début.
    let was = if last.0 == s.since { last.1 } else { age - 1.0 };
    *last = (s.since, age);
    let now = |t: f32| passed(was.max(0.0), age, t);
    if heed <= 0.0 {
        return;
    }
    match s.step {
        KNOCK => {
            hush.ask(heed);
            for (n, t) in raps(word()).into_iter().enumerate() {
                if now(t + LEAD) {
                    play.write(Play::at(Noise::Rap, at + ahead * 0.3).speed(if n % 2 == 0 { 1.0 } else { 0.97 }));
                    works.hit[ring] = (time.elapsed_secs(), 0.35);
                    specks.dust(at + ahead * 0.35 - Vec3::Y * 0.5, 2, 0.7);
                }
            }
        }
        PHONE => {
            hush.ask(heed * 0.8);
            if now(0.05) {
                play.write(Play::at(Noise::Phone, at));
            }
            if now(7.6) {
                play.write(Play::at(Noise::Busy, at));
            }
        }
        STORM => {
            hush.ask(heed * 0.9);
            if now(0.7) {
                play.write(Play::at(Noise::Storm, at));
            }
            let blow = smooth(0.8, 1.6, age) * (1.0 - smooth(5.8, 6.8, age));
            eye.shake = eye.shake.max(0.35 * blow * heed);
            for _ in 0..(time.delta_secs() * 520.0 * blow + specks.dice.next()) as usize {
                let (a, r) = (specks.dice.range(0.0, TAU), specks.dice.next().sqrt() * 1.8);
                let from = at + turn * vec3(a.sin() * r, a.cos() * r, 0.1);
                let dust = specks.dice.next() < 0.22;
                let (sort, size) = if dust { (Sort::Smoke, 0.5) } else { (Sort::Flake, 0.035) };
                let mut s =
                    Speck::new(sort, from, size * specks.dice.range(0.6, 1.4), 1.5, *specks.dice.pick(&[0xe2bd76, 0xcf9f58, 0xf0d59a]));
                let gust = specks.dice.range(9.0, 17.0);
                s.vel = ahead * gust + turn * vec3(a.sin(), a.cos() * 0.6, 0.0) * 2.4;
                (s.fall, s.drag, s.alpha) = (if dust { 0.4 } else { 5.0 }, 0.8, if dust { 0.5 } else { 1.0 });
                s.grow = if dust { 1.1 } else { 0.0 };
                specks.add(s);
            }
        }
        HEN => {
            hush.ask(heed * (1.0 - smooth(ENTRANCE + 1.0, ENTRANCE + 2.5, age)));
            for (n, t) in STEPS.into_iter().enumerate() {
                if now(t) {
                    let near = (n + 1) as f32 / STEPS.len() as f32;
                    play.write(Play::at(Noise::Stomp, at).loud(0.35 + 0.75 * near).speed(1.1 - 0.2 * near));
                    eye.shake = eye.shake.max(0.7 * near * heed);
                    ripple(&mut hour, &time, vec2(if n % 2 == 0 { 0.4 } else { -0.4 }, -0.8));
                    specks.dust(at - Vec3::Y * HEART + ahead * 0.8, 4 + n * 3, 1.0 + near);
                }
            }
            if now(ENTRANCE + 0.15) {
                play.write(Play::at(Noise::Cluck, at).loud(0.6).speed(1.25));
            }
        }
        _ => {}
    }
}
