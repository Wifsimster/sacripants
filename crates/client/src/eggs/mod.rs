//! Les clins d'œil qui se jouent, à l'écran et à l'oreille : un module chacun. L'hôte mène la scène (voir `game::eggs`), et
//! chaque module lit où elle en est pour faire le décor, le bruit et la lumière.

mod shark;

use bevy::prelude::*;
use game::eggs::{Egg, Scene};

use crate::party::Party;

/// Combien l'orchestre et l'île se taisent pour laisser la place à une scène, de 0 à 1. À redire à chaque image.
#[derive(Resource, Default)]
pub struct Hush(f32);

impl Hush {
    pub fn ask(&mut self, much: f32) {
        self.0 = self.0.max(much.clamp(0.0, 1.0));
    }
    /// Ce qui a été demandé depuis la dernière fois.
    pub fn take(&mut self) -> f32 {
        std::mem::take(&mut self.0)
    }
}

/// Où en est cette scène, et depuis combien de secondes dure ce temps-là.
pub fn scene(party: &Party, egg: Egg) -> Option<(Scene, f32)> {
    let s = *party.state.as_ref()?.fixtures.scenes.iter().find(|s| s.egg == egg)?;
    Some((s, party.since(s.since).max(0.0)))
}

pub struct EggsPlugin;

impl Plugin for EggsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hush>();
        shark::plug(app);
    }
}
