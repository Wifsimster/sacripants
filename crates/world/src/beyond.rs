//! La pierre noire, et ce qu'il y a de l'autre côté : le couloir de lumières, puis la chambre blanche. Les deux sont enterrés
//! sous l'île, loin de la grotte et loin l'un de l'autre.

use std::f32::consts::PI;

use glam::{Vec3, vec2, vec3};

use crate::island::{Island, Repose, Rest, Solid, Spot, Thing, Zone};

/// La hauteur de la pierre au-dessus du sol. Sa grande face regarde l'est.
pub const TALL: f32 = 4.77;
/// Vers le soleil au plus rouge du soir, et vers la lune. Un essai du client les compare à son ciel.
pub const DUSK: Vec3 = vec3(-0.9257, 0.3773, -0.0296);
pub const MOON: Vec3 = vec3(0.3984, 0.5180, -0.7570);

/// Du pied de la pierre à l'œil qui voit cet astre posé pile sur elle, cet œil étant à telle hauteur.
pub fn under(star: Vec3, eye: f32) -> Vec3 {
    Vec3::Y * TALL - star * ((TALL - eye) / star.y)
}

/// La dalle noire sur laquelle on file, le dessus à zéro. Le couloir part vers +z.
pub const RUSH: Vec3 = vec3(-20.0, -60.0, -20.0);
/// Le milieu du sol de la chambre. La porte et son gardien sont du côté +z.
pub const ROOM: Vec3 = vec3(30.0, -60.0, -20.0);
/// La moitié de sa largeur et de sa profondeur, et sa hauteur : comme `ROOM` dans `tools/models/beyond.ts`.
pub const SIZE: Vec3 = vec3(5.5, 5.2, 5.25);

/// Là où l'on arrive, tourné vers la porte.
pub const ARRIVAL: Vec3 = vec3(0.0, 0.0, -1.6);
pub const DOOR: Vec3 = vec3(0.0, 0.0, 5.25);
/// Le gardien : son œil, le tableau qui dit son nom, et ses mémoires.
pub const KEEPER: Vec3 = vec3(0.0, 3.95, 5.24);
pub const BOARD: Vec3 = vec3(0.0, 3.04, 5.24);
pub const MEMORY: Vec3 = vec3(-2.45, 0.0, 5.25);
pub const CLOCK: Vec3 = vec3(2.6, 0.0, 5.05);
const TABLE: Vec3 = vec3(2.7, 0.0, 0.8);

/// Ce que l'on lit en y entrant. Elle n'est pas dans la liste de l'île : aucune carte ne la montre.
pub const LATER: Zone = Zone { name: "Quelque part, plus tard", at: vec2(ROOM.x, ROOM.z), radius: 8.0 };

/// Dans la chambre : n'importe où entre ses murs.
pub fn in_room(at: Vec3) -> bool {
    let d = (at - ROOM).abs();
    d.x < SIZE.x + 0.5 && d.z < SIZE.z + 0.5 && d.y < SIZE.y + 1.0
}
/// Dans le couloir, ou en train d'en tomber, aussi bas que ce soit.
pub fn in_rush(at: Vec3) -> bool {
    let d = at - RUSH;
    d.x.abs() < 14.0 && d.z.abs() < 16.0 && d.y < 40.0
}

/// De l'autre côté de la pierre : ce qui se passe sur l'île ne nous concerne plus.
pub fn away(at: Vec3) -> bool {
    in_rush(at) || in_room(at)
}

/// La chaise de celui qui déjeune, et celle qui attend en face : l'assise, et vers où elle regarde.
pub fn chair(k: usize) -> Spot {
    let side = if k == 0 { 1.0 } else { -1.0 };
    Spot { at: ROOM + TABLE + vec3(side * 1.12, 0.46, 0.0), yaw: -side * PI / 2.0 }
}

/// Ce que contient la chambre, et la dalle du couloir.
pub(crate) fn furnish(island: &mut Island) {
    let mut put = |model: &str, at: Vec3, yaw: f32, solid: Solid| {
        island.things.push(Thing { model: model.into(), at, yaw, scale: 1.0, a: 0xffffff, b: 0xffffff, solid, far: 60.0 });
    };
    let bed = ROOM + vec3(-4.3, 0.0, 1.0);
    put("rushSlab", RUSH, 0.0, Solid::Hull);
    put("whiteRoom", ROOM, 0.0, Solid::Mesh);
    put("whiteBed", bed, 0.0, Solid::Hull);
    put("whiteTable", ROOM + TABLE, PI, Solid::Hull);
    for k in 0..2 {
        let s = chair(k);
        put("whiteChair", s.at.with_y(ROOM.y), s.yaw, Solid::Hull);
    }
    put("whiteClock", ROOM + CLOCK, PI, Solid::Hull);
    put("keeperPanel", ROOM + MEMORY, PI, Solid::None);
    island.rests.push(Rest { at: bed + vec3(0.0, 0.66, 0.1), yaw: 0.0, kind: Repose::Bed });
    let s = chair(1);
    island.rests.push(Rest { at: s.at, yaw: s.yaw, kind: Repose::Bench });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::{CAVE, DEEP};
    use crate::phys::Scene;
    use rapier3d::prelude::QueryFilter;

    #[test]
    fn one_can_stand_on_the_slab_and_walk_in_the_room() {
        let island = Island::new();
        let scene = Scene::new(&island);
        for at in [RUSH, ROOM + ARRIVAL, ROOM + DOOR - Vec3::Z * 0.7, ROOM + MEMORY - Vec3::Z * 0.7] {
            let floor = scene.floor(at).expect("un sol");
            assert!((floor - at.y).abs() < 0.06, "le sol est à {floor}, pas à {}", at.y);
            assert!(scene.free(at, QueryFilter::default()), "on est coincé en {at}");
            assert!(at.y < DEEP);
        }
        assert!(in_room(ROOM + ARRIVAL) && !in_rush(ROOM) && in_rush(RUSH) && !in_room(RUSH));
        // Quatre murs et un plafond : on n'en sort que par la porte, et la porte n'est qu'une image.
        for dir in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z, Vec3::Y] {
            assert!(scene.ray(ROOM + vec3(0.0, 1.9, -2.0), dir, 9.0).is_some(), "un trou vers {dir}");
        }
        assert_eq!(island.zone(ROOM).map(|z| z.name), Some("Quelque part, plus tard"));
        assert_eq!(island.zone(RUSH).map(|z| z.name), None);
        assert_eq!(island.zone(CAVE).map(|z| z.name), Some("La Grotte oubliée"));
    }

    #[test]
    fn the_stone_stands_on_bare_ground_with_room_to_gather() {
        let island = Island::new();
        let stone = island.spot("secret0").at;
        for (star, name) in [(DUSK, "dawnMark"), (MOON, "moonMark")] {
            let mark = island.things.iter().find(|t| t.model == name).expect("une dalle");
            // Un enfant debout sur la dalle, l'astre et le sommet de la pierre sont sur une même ligne.
            let eye = mark.at.with_y(stone.y + 1.6);
            let line = (stone + Vec3::Y * TALL - eye).normalize();
            assert!(line.dot(star.normalize()) > 0.999, "{name} n'est pas au bon endroit");
            assert!((mark.at.y - stone.y).abs() < 0.7, "{name} n'est pas de plain-pied");
        }
        assert!(island.snow_at(stone.x, stone.z) < 0.05, "la neige ne tient pas contre elle");
        assert!(island.snow_at(stone.x + 12.0, stone.z) > 0.8, "mais le sommet reste blanc");
    }
}
