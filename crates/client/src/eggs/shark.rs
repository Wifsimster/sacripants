//! L'aileron, et les deux notes qui vont avec.

use std::f32::consts::PI;

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::BodyId;
use game::eggs::Egg;
use game::eggs::shark::CIRCLE;
use world::noise::smooth;

use super::{Hush, scene};
use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece};
use crate::party::Party;
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

#[derive(Component)]
struct Fin;

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, lurk);
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let far = VisibilityRange::abrupt(0.0, 260.0);
    commands.spawn((piece(&library, &paints, "fin", WHITE, WHITE), Transform::default(), Fin, far, Visibility::Hidden));
}

/// Il surgit, tourne, puis se rapproche.
fn lurk(
    (party, hero): (Res<Party>, Res<Hero>),
    mut hush: ResMut<Hush>,
    mut play: MessageWriter<Play>,
    mut fin: Single<(&mut Transform, &mut Visibility), With<Fin>>,
    mut heard: Local<u32>,
) {
    let prey = scene(&party, Egg::Shark).and_then(|(s, age)| {
        let at = if s.who == party.me { hero.walker.at } else { party.at(BodyId::from(s.who))?.at };
        Some((s, age, at))
    });
    let (at, seen) = &mut *fin;
    seen.set_if_neq(if prey.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some((s, age, near)) = prey else { return };
    // Pas pour qui arrive au milieu : la musique partirait du début.
    if std::mem::replace(&mut *heard, s.since) != s.since && age < 1.0 {
        play.write(Play::at(Noise::Fin, near));
    }
    if s.who == party.me {
        hush.ask(1.0);
    }
    let (a, r) = (age * 1.5, 11.0 - age * 1.15);
    let p = near + vec3(a.sin(), 0.0, a.cos()) * r;
    let sunk = (1.0 - smooth(0.0, 1.0, age)) + smooth(CIRCLE - 0.7, CIRCLE, age);
    **at = Transform::from_translation(p.with_y(-0.05 - sunk * 1.4)).with_rotation(Quat::from_rotation_y(a + PI / 2.0));
}
