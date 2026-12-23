//! La bouée du large : une fois le requin rencontré, elle sonne et clignote en morse. Le code est au dos d'une pancarte.

use std::sync::LazyLock;

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::eggs::Egg;
use game::eggs::shark::BUOY;
use world::noise::smooth;
use world::secrets::id as secret;
use world::whispers::{Beat, WHISPERS, blink, morse};

use super::scene;
use crate::eye::Eye;
use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::party::Party;
use crate::sound::{Noise, Play};

/// Secondes par point : on doit pouvoir noter en écoutant.
const POINT: f32 = 0.34;
/// Plus loin, on n'entend plus rien.
const EARSHOT: f32 = 85.0;

/// Son mot en morse, écrit une fois pour toutes.
static BEATS: LazyLock<Vec<Beat>> =
    LazyLock::new(|| WHISPERS.iter().find(|w| w.egg == secret::FIN).map(|w| morse(w.word)).unwrap_or_default());

#[derive(Component)]
struct Float;

/// Ce qui pend dans la cage : la cloche, et la lampe au-dessus.
#[derive(Component, PartialEq)]
enum Part {
    Bell,
    Lamp,
}

const CAGE: &str = "bouee:cloche";
const BELL: &str = "bouee:battant";
const LAMP: &str = "bouee:feu";

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, ring);
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let far = VisibilityRange::abrupt(0.0, 320.0);
    let model = |name: &str| piece(&library, &paints, name, WHITE, WHITE);
    commands.spawn((model(CAGE), Float, Transform::from_translation(BUOY), far.clone())).with_children(|p| {
        p.spawn((model(BELL), Part::Bell, Transform::from_xyz(0.0, 2.24, 0.0), far.clone()));
        p.spawn((model(LAMP), Part::Lamp, Transform::from_xyz(0.0, 2.45, 0.0), Visibility::Hidden, NotShadowCaster, far));
    });
}

/// À cet instant de la partie : allumé ou non, et le combientième signe du mot c'est.
fn sign(clock: f64) -> (bool, usize) {
    blink(&BEATS, (clock / f64::from(POINT) % 100_000.0) as f32)
}

/// Un long, ou un court ?
fn long(k: usize) -> bool {
    BEATS[k].1 > 1
}

fn ring(
    (time, party, eye): (Res<Time>, Res<Party>, Res<Eye>),
    mut body: Single<&mut Transform, (With<Float>, Without<Part>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    (mut play, mut specks): (MessageWriter<Play>, ResMut<Specks>),
    mut last: Local<Option<usize>>,
    mut swing: Local<f32>,
) {
    let t = time.elapsed_secs();
    **body = Transform::from_translation(BUOY + Vec3::Y * (t * 1.1).sin() * 0.14)
        .with_rotation(Quat::from_rotation_z((t * 0.9).sin() * 0.09) * Quat::from_rotation_x((t * 0.7).sin() * 0.07));
    // Muette tant que personne ne l'a vu, et pendant qu'il chasse.
    let met = party.state.as_ref().is_some_and(|s| s.players.iter().any(|p| p.secrets & (1 << secret::FIN) != 0));
    let beat = (met && scene(&party, Egg::Shark).is_none()).then(|| sign(party.clock()));
    let lit = beat.is_some_and(|b| b.0);
    if let Some((on, k)) = beat
        && *last != Some(k)
    {
        // Le premier signe entendu serait coupé : on attend le suivant.
        let whole = last.is_some();
        *last = Some(k);
        let gap = BUOY.distance(eye.target);
        if on && whole && gap < EARSHOT {
            let long = long(k);
            *swing = if long { 0.42 } else { 0.24 };
            play.write(Play::at(if long { Noise::Dong } else { Noise::Ding }, BUOY).loud(0.75 * (1.0 - smooth(35.0, EARSHOT, gap))));
        }
    } else if beat.is_none() {
        *last = None;
    }
    *swing *= (-1.4 * time.delta_secs()).exp();
    for (part, mut at, mut seen) in &mut parts {
        if *part == Part::Bell {
            at.rotation = Quat::from_rotation_x((t * 7.0).sin() * *swing);
        } else {
            seen.set_if_neq(if lit { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    if lit {
        // En plein midi, un halo se perd dans le ciel : au milieu, une flamme bien pleine.
        for (sort, size, color) in [(Sort::Halo, 3.0, 0xff9a2a), (Sort::Flake, 0.62, 0xffb01c), (Sort::Flake, 0.34, 0xfff2b0)] {
            specks.hold(Speck::new(sort, body.transform_point(Vec3::Y * 2.68), size, 1.0, color), 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use game::eggs::shark::mouth;
    use world::Island;
    use world::models::models;

    use super::*;

    /// Quelqu'un arrive n'importe quand, note les longs et les courts, et les cherche sur la pancarte.
    #[test]
    fn a_patient_ear_reads_boat() {
        let frame = 1.0 / 30.0;
        let (mut heard, mut line, mut quiet, mut was) = (vec![], vec![], 0.0, None);
        for n in 0..2700 {
            let (on, k) = sign(977.0 + f64::from(n) * frame);
            quiet = if on { 0.0 } else { quiet + frame as f32 };
            if on && was != Some(k) {
                line.push((true, if long(k) { 3 } else { 1 }));
            }
            was = Some(k);
            // Trois points de silence finissent une lettre, quatorze finissent le mot.
            if quiet > POINT * 2.5 && !line.is_empty() {
                let code: Vec<_> = std::mem::take(&mut line);
                let letter = ('A'..='Z').find(|c| morse(&c.to_string()).into_iter().filter(|b| b.0).eq(code.iter().copied()));
                heard.push(letter.unwrap_or('?'));
            }
            if quiet > POINT * 9.0 && heard.last() != Some(&' ') {
                heard.push(' ');
            }
        }
        let heard: String = heard.into_iter().collect();
        assert!(heard.matches(" BATEAU ").count() >= 2, "on a noté : {heard}");
    }

    #[test]
    fn the_buoy_is_his_and_heard_from_the_pier() {
        let island = Island::new();
        let pier = island.spot("ponton").at;
        assert!(island.inland(BUOY.x, BUOY.z) < -26.0 && BUOY.distance(pier) < 40.0 && BUOY.distance(mouth(&island)) > 15.0);
        assert!([CAGE, BELL, LAMP].iter().all(|n| models().names().any(|m| m == *n)));
    }
}
