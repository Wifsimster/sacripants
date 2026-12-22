#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod eye;
mod look;
mod rig;
mod scenery;
mod shots;
mod stroll;

use std::sync::Arc;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use world::Island;

fn main() {
    let shots = shots::asked();
    let mut app = App::new();
    app.add_plugins((
        EmbeddedAssetPlugin { mode: PluginMode::ReplaceDefault },
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Sacripants !".into(),
                resolution: WindowResolution::new(1600, 900),
                present_mode: if shots.is_some() { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
                ..default()
            }),
            ..default()
        }),
    ));
    app.insert_resource(ClearColor(Color::BLACK));
    app.insert_resource(look::Land(Arc::new(Island::new())));
    app.add_plugins((look::LookPlugin, rig::RigPlugin, eye::EyePlugin, scenery::SceneryPlugin, stroll::StrollPlugin));
    if let Some(list) = shots {
        app.add_plugins(shots::ShotsPlugin(list));
    }
    app.run();
}
