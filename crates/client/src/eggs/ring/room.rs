//! La pièce qui n'existe pas : les noms de ceux qui n'y sont jamais venus, en gros points de lumière, sur le mur du fond.

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use game::MAX_NAME;
use world::island::ROOM;
use world::noise::smooth;

use super::nearest;
use crate::eye::Eye;
use crate::look::Paints;
use crate::look::library::{WHITE, tag};
use crate::party::Party;
use crate::rig::CLOTH;
use crate::sound::{MOTIF, Noise, Play};

/// Le panneau, en mètres : voir `secretRoom` dans `tools/models/ring.ts`.
const WIDE: f32 = 9.3;
const TALL: f32 = 3.45;
const MIDDLE: Vec3 = vec3(0.0, 3.125, 6.93);
const TITLE: &str = "JAMAIS VENUS ICI";
/// Quand la première ligne s'allume, puis le temps entre deux.
const FIRST: f32 = 2.2;
const NEXT: f32 = 0.5;

/// Une ligne du mur, de haut en bas, et sa couleur.
#[derive(Component)]
struct Line(usize, u32);

pub fn plug(app: &mut App) {
    app.add_systems(Update, (sign, glow).chain());
}

/// Les points d'un texte, vers la droite et vers le bas, et sa largeur.
fn dots(text: &str) -> (Vec<Vec2>, f32) {
    let (mut all, mut x) = (vec![], 0);
    for c in text.chars() {
        // Les accents dépassent de deux points au-dessus des capitales.
        x += 1 + arcade::font::each(c, true, |i, j| all.push(vec2((x + i) as f32, (j + 2) as f32)));
    }
    (all, x as f32)
}

/// Des carrés de lumière au mur, serrés mais pas collés, comme sur un vieil écran.
fn mosaic(dots: &[Vec2], wide: f32, size: f32) -> Mesh {
    let (mut pos, mut idx) = (vec![], vec![]);
    for d in dots {
        let k = pos.len() as u32;
        // Le mur nous fait face : sa droite est la gauche du monde.
        for (x, y) in [(0.06, 0.06), (0.94, 0.06), (0.06, 0.94), (0.94, 0.94)] {
            pos.push([(wide / 2.0 - d.x - x) * size, -(d.y + y) * size, 0.0]);
        }
        idx.extend([k, k + 2, k + 1, k + 1, k + 2, k + 3]);
    }
    let n = pos.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, -1.0]; n])
        // Lumineux, et de la première teinte.
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.4]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.5, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0; 4]; n])
        .with_inserted_indices(Indices::U32(idx))
}

/// Refait le mur quand quelqu'un arrive, part ou change de nom.
fn sign(
    mut commands: Commands,
    (party, paints): (Res<Party>, Res<Paints>),
    mut meshes: ResMut<Assets<Mesh>>,
    old: Query<Entity, With<Line>>,
    mut last: Local<(u32, Vec<(String, u32)>)>,
) {
    if last.0 == party.turn {
        return;
    }
    last.0 = party.turn;
    let Some(state) = party.state.as_ref() else { return };
    let here = state.players.iter().filter(|p| p.online);
    // Un hôte trafiqué peut envoyer des noms interminables : on n'en grave que le début.
    let name = |full: &str| full.chars().take(MAX_NAME).collect::<String>().to_uppercase();
    let names: Vec<_> = here.map(|p| (name(&p.name), CLOTH[usize::from(p.looks.cloth) % CLOTH.len()])).collect();
    if last.1 == names {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    // Un titre discret, puis des noms aussi gros que le mur le permet.
    let (title, wide) = dots(TITLE);
    let small = 0.055;
    let all: Vec<_> = names.iter().map(|(name, color)| (dots(name), *color)).collect();
    let widest = all.iter().map(|((_, w), _)| *w).fold(1.0, f32::max);
    let line = arcade::font::LINE as f32;
    let tall = TALL - small * line - 0.25;
    let size = (WIDE / widest).min(tall / (all.len().max(1) as f32 * line)).min(0.21);
    let mut put = |k: usize, dots: &[Vec2], wide: f32, size: f32, y: f32, color: u32| {
        let at = Transform::from_translation(ROOM + MIDDLE + Vec3::Y * y);
        let mesh = Mesh3d(meshes.add(mosaic(dots, wide, size)));
        commands.spawn((
            Line(k, color),
            mesh,
            MeshMaterial3d(paints.thing.clone()),
            tag(color, WHITE),
            at,
            Visibility::Hidden,
            NotShadowCaster,
        ));
    };
    put(0, &title, wide, small, TALL / 2.0, 0xc9bfe8);
    // Peu de noms : ils se tiennent au milieu de ce qui reste.
    let top = TALL / 2.0 - small * line - 0.25 - (tall - size * line * all.len() as f32) / 2.0;
    for (k, ((dots, wide), color)) in all.iter().enumerate() {
        put(k + 1, dots, *wide, size, top - k as f32 * size * line, *color);
    }
    last.1 = names;
}

/// Les lignes s'allument une à une quand on entre, sans clignoter ; puis les couleurs passent de l'une à l'autre.
fn glow(
    time: Res<Time>,
    eye: Res<Eye>,
    mut play: MessageWriter<Play>,
    mut all: Query<(&Line, &mut Visibility, &mut MeshTag)>,
    mut entered: Local<Option<f32>>,
) {
    let now = time.elapsed_secs();
    if nearest(eye.target) != 2 {
        if entered.take().is_some() {
            all.iter_mut().for_each(|(_, mut seen, _)| *seen = Visibility::Hidden);
        }
        return;
    }
    let first = entered.is_none();
    let age = now - *entered.get_or_insert(now);
    let was = age - time.delta_secs();
    let due = |k: usize| FIRST + k as f32 * NEXT;
    let mut last = 0;
    for (Line(k, color), mut seen, mut paint) in &mut all {
        last = last.max(*k);
        let lit = age - due(*k);
        if lit >= 0.0 && was < due(*k) && !first {
            play.write(Play::at(Noise::Blip, ROOM + MIDDLE).speed(1.0 + 0.12 * *k as f32));
        }
        seen.set_if_neq(if lit >= 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        // Un reflet descend le mur, sans se presser.
        let shine = (0.5 + 0.5 * (now * 1.1 - *k as f32 * 0.8).sin()).powi(3) * 0.45;
        let color = arcade::canvas::mix(*color, WHITE, (shine * 12.0).round() / 12.0);
        paint.set_if_neq(tag(arcade::canvas::mix(0, color, (smooth(0.0, 0.7, lit) * 12.0).round() / 12.0), WHITE));
    }
    // Et les quatre notes de l'anneau, comme sur une console d'autrefois.
    for (n, up) in MOTIF.into_iter().enumerate() {
        let t = due(last + 1) + 0.2 + n as f32 * 0.2;
        if was < t && t <= age {
            play.write(Play::at(Noise::Blip, ROOM + MIDDLE).speed((up / 12.0).exp2()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_long_names_fit_on_the_wall() {
        for name in ["WWWWWWWWWWWWWW", "É", "", "日本語", "LILA"] {
            let (all, wide) = dots(name);
            assert!(all.iter().all(|d| (0.0..wide).contains(&d.x) && (0.0..arcade::font::LINE as f32).contains(&d.y)), "{name}");
        }
        assert!(dots(TITLE).1 * 0.055 < WIDE);
    }
}
