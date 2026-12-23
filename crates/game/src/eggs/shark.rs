//! Au large, quelque chose rôde. Personne n'écoute jamais le chef de la police.

use world::glam::{Vec3, vec3};
use world::island::DEEP;

use super::Egg;
use crate::play::{Game, Player};
use crate::*;

/// Au-delà de cette distance de la plage, on est chez lui ; en deçà de l'autre, on lui a échappé.
const HIS: f32 = 24.0;
const OURS: f32 = 20.0;
/// Secondes à tourner autour de quelqu'un, puis de répit pour tout le monde.
pub const CIRCLE: f32 = 8.0;
const REST: f32 = 26.0;

#[derive(Default)]
pub(crate) struct Shark {
    next: f32,
}

pub(super) fn start(g: &mut Game, id: PlayerId) {
    let Some(at) = g.player(id).map(|p| p.at) else { return };
    g.eggs.shark.next = g.now + REST;
    g.stage_egg(Egg::Shark, 0, id, at);
    g.wink(id, secret::FIN);
}

pub(super) fn mind(g: &mut Game) {
    if let Some((s, age)) = g.scene(Egg::Shark) {
        if age >= CIRCLE {
            g.fold_egg(Egg::Shark);
            bite(g, s.who);
        }
    } else if g.tick.is_multiple_of(8) && g.now > g.eggs.shark.next {
        let bather = |p: &&Player| p.info.online && p.stance == Stance::Swim && out(g, p.at, HIS);
        if let Some(id) = g.players.iter().find(bather).map(|p| p.info.id) {
            start(g, id);
        }
    }
}

/// À tant de mètres de la plage au moins, et pas sous la montagne.
fn out(g: &Game, at: Vec3, far: f32) -> bool {
    at.y > DEEP && at.y < 1.0 && g.island.inland(at.x, at.z) < -far
}

fn bite(g: &mut Game, id: PlayerId) {
    let Some(at) = g.player(id).filter(|p| p.info.online && out(g, p.at, OURS)).map(|p| p.at) else { return };
    g.tell(To::All, Event::Splash { at: at.to_array(), force: 1.0 });
    let pier = g.island.spot("ponton").at;
    g.teleport(id, pier + vec3(0.0, 2.0, -3.0), std::f32::consts::PI);
    g.fling(id, vec3(0.0, 7.0, -6.0), 0.8, None);
    g.tell(To::One(id), Event::Notice("Recraché sur le ponton. Il n'a pas aimé les chaussettes.".into()));
}
