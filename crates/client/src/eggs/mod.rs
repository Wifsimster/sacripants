//! Les clins d'œil qui se jouent, à l'écran et à l'oreille : un module chacun. L'hôte mène la scène (voir `game::eggs`), et
//! chaque module lit où elle en est pour faire le décor, le bruit et la lumière.

mod buoy;
mod monolith;
pub mod ring;
mod shark;

use bevy::prelude::*;
use game::eggs::{Egg, Scene};

use crate::party::Party;

/// Combien l'orchestre et l'île se taisent pour laisser la place à une scène, de 0 à 1. À redire à chaque image.
#[derive(Resource, Default)]
pub struct Hush {
    asked: f32,
    now: f32,
}

impl Hush {
    pub fn ask(&mut self, much: f32) {
        self.asked = self.asked.max(much.clamp(0.0, 1.0));
    }
    /// Ce qu'il reste de musique, d'oiseaux et de vagues : 1, tout ; 0, rien.
    pub fn left(&self) -> f32 {
        1.0 - self.now
    }
}

/// Le silence tombe et se relève en douceur.
fn settle(time: Res<Time>, mut hush: ResMut<Hush>) {
    let asked = std::mem::take(&mut hush.asked);
    hush.now += (asked - hush.now) * (1.0 - (-3.0 * time.delta_secs()).exp());
}

/// Où en est cette scène, et depuis combien de secondes dure ce temps-là.
pub fn scene(party: &Party, egg: Egg) -> Option<(Scene, f32)> {
    let s = *party.state.as_ref()?.fixtures.scenes.iter().find(|s| s.egg == egg)?;
    Some((s, party.since(s.since).max(0.0)))
}

pub struct EggsPlugin;

impl Plugin for EggsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hush>().add_systems(PreUpdate, settle);
        buoy::plug(app);
        shark::plug(app);
        monolith::plug(app);
        ring::plug(app);
    }
}
