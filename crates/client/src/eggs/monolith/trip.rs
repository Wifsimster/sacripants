//! Le voyage : une dalle noire, un couloir de lumières, et des choses de l'île qui passent en sens inverse.

use std::f32::consts::PI;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use game::eggs::monolith::{RIDE, TRIP};
use world::beyond::{RUSH, in_rush};
use world::noise::smooth;

use super::{show, tale, void};
use crate::eye::Eye;
use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece};
use crate::party::Party;
use crate::sound::{Cut, Noise, Play};

#[derive(Component)]
struct Tube;

/// Ce que l'on croise : où dans le tour du couloir, à quelle distance de l'axe, et quand.
#[derive(Component)]
struct Drifter {
    turn: f32,
    r: f32,
    at: f32,
    scale: f32,
    spin: Vec3,
}

/// Une chose toutes les secondes et des poussières. On a le droit de se demander ce que fait là une vache.
const LOST: [(&str, f32); 16] = [
    ("umbrella", 1.6),
    ("chicken0", 3.4),
    ("sheep", 3.4),
    ("bone", 2.4),
    ("whiteClock", 0.9),
    ("cow", 0.9),
    ("teddy", 2.0),
    ("pumpkin", 1.1),
    ("chicken2", 3.4),
    ("bucket", 2.2),
    ("cheese", 1.8),
    ("goose", 1.4),
    ("underpants", 2.6),
    ("clog", 0.8),
    ("rowboat", 0.6),
    ("bone", 3.0),
];
const PACE: f32 = 13.0;

impl Drifter {
    fn new(k: f32, scale: f32) -> Self {
        Self {
            // L'angle d'or : jamais deux au même endroit, et personne sur la dalle.
            turn: k * 2.4 + 0.6,
            r: 4.4 + 1.5 * (k * 1.7).sin(),
            at: k * 1.05 - 3.0,
            scale,
            spin: vec3((k * 3.1).sin(), 1.0, (k * 5.3).cos()),
        }
    }
}

pub fn plug(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (rush, hear));
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let mesh = Mesh3d(library.get("rushTube").mesh.clone());
    let at = Transform::from_translation(RUSH);
    commands.spawn((
        Tube,
        mesh,
        MeshMaterial3d(paints.void.clone()),
        void(1, 0.0),
        at,
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
    for (k, (model, scale)) in LOST.into_iter().enumerate() {
        commands.spawn((
            Drifter::new(k as f32, scale),
            piece(&library, &paints, model, WHITE, WHITE),
            Transform::default(),
            NotShadowCaster,
            Visibility::Hidden,
        ));
    }
}

fn rush(
    (party, eye): (Res<Party>, Res<Eye>),
    mut tube: Single<(&mut MeshTag, &mut Visibility), With<Tube>>,
    mut drifters: Query<(&Drifter, &mut Transform, &mut Visibility), Without<Tube>>,
) {
    let age = tale(&party).filter(|(s, _)| s.step == TRIP && in_rush(eye.target)).map(|t| t.1);
    show(&mut tube.1, age.is_some());
    let Some(age) = age else {
        drifters.iter_mut().for_each(|(_, _, mut seen)| show(&mut seen, false));
        return;
    };
    tube.0.set_if_neq(void(1, age / RIDE));
    for (d, mut at, mut seen) in &mut drifters {
        let z = 105.0 - (age - d.at) * PACE;
        let there = (-13.0..105.0).contains(&z) && age < RIDE * 0.93;
        show(&mut seen, there);
        if there {
            let a = d.turn + age * 0.16;
            let side = vec3(a.sin(), a.cos(), 0.0) * d.r;
            // Elles grandissent en sortant du lointain, plutôt que d'apparaître.
            let size = d.scale * smooth(105.0, 88.0, z);
            let turn = Quat::from_axis_angle(d.spin.normalize(), age * 0.7 + d.turn) * Quat::from_rotation_y(PI);
            *at = Transform::from_translation(RUSH + Vec3::Y + side + Vec3::Z * z)
                .with_rotation(turn)
                .with_scale(Vec3::splat(size.max(0.001)));
        }
    }
}

/// La musique part avec la dalle, et s'arrête si l'on passe le voyage. Qui monte en marche la prend au vol : sans elle.
fn hear((party, eye): (Res<Party>, Res<Eye>), mut play: MessageWriter<Play>, mut cut: MessageWriter<Cut>, mut on: Local<bool>) {
    let age = tale(&party).filter(|(s, _)| s.step == TRIP && in_rush(eye.target)).map(|t| t.1);
    if !*on && age.is_some_and(|a| a < 1.2) {
        play.write(Play::new(Noise::Trip));
        *on = true;
    } else if *on && age.is_none() {
        cut.write(Cut(Noise::Trip));
        *on = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rien ne traverse les voyageurs, et presque tout a le temps de passer.
    #[test]
    fn things_drift_past_and_never_through() {
        let all: Vec<_> = LOST.iter().enumerate().map(|(k, l)| (Drifter::new(k as f32, l.1), l.0)).collect();
        assert!(all.iter().all(|(d, _)| d.r > 2.7));
        let past = all.iter().filter(|(d, _)| d.at + 105.0 / PACE < RIDE * 0.9).count();
        assert!(past > 10, "{past} seulement arrivent jusqu'à nous");
        let models = world::models::models();
        assert!(all.iter().all(|(_, m)| models.names().any(|n| n == *m)));
    }

    /// Certains yeux ne supportent pas ce qui bat : jamais plus de trois fois par seconde.
    #[test]
    fn nothing_flickers() {
        use crate::look::{RUSH_BEAT, RUSH_FLOW};
        const { assert!(RUSH_BEAT < 2.5) };
        // Les rubans lisent la carte de bruit, huit taches par tour, et la seconde lecture va plus vite.
        const { assert!(8.0 * RUSH_FLOW * 1.6 < 3.0) };
    }
}
