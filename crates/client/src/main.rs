#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod beasts;
mod caps;
mod casino;
mod cast;
mod cat;
mod chat;
mod circuit;
mod controls;
mod deck;
mod decor;
mod effects;
mod eggs;
mod eye;
mod face;
mod fauna;
mod gala;
mod holidays;
mod hud;
mod karts;
mod labels;
mod lift;
mod limbs;
mod look;
mod menu;
mod pages;
mod party;
mod poses;
mod rig;
mod rod;
mod scenery;
mod screens;
mod script;
mod settings;
mod shots;
mod sound;
mod stroll;
mod sway;
mod tableaux;
mod ui;
mod voice;
mod wheels;

use std::sync::Arc;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use world::Island;

fn main() {
    let shots = shots::asked();
    let pages = std::env::args().any(|a| a == "--pages");
    let teaser = tableaux::asked();
    // Une photo de présentation se prend en 4K, plus grand que l'écran s'il le faut.
    let big = teaser.as_ref().map(tableaux::size).or(pages.then_some((1920, 1080)));
    let photo = teaser.is_some() || shots.is_some();
    let mut app = App::new();
    app.add_plugins((
        EmbeddedAssetPlugin { mode: PluginMode::ReplaceDefault },
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Sacripants !".into(),
                resolution: big
                    .map_or(WindowResolution::new(1600, 900), |(w, h)| WindowResolution::new(w, h).with_scale_factor_override(1.0)),
                decorations: big.is_none(),
                resizable: big.is_none(),
                present_mode: if shots.is_some() || big.is_some() { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
                ..default()
            }),
            ..default()
        }),
    ));
    app.insert_resource(ClearColor(Color::BLACK));
    app.insert_resource(look::Land(Arc::new(Island::new())));
    app.add_plugins((
        look::LookPlugin,
        rig::RigPlugin,
        eye::EyePlugin,
        scenery::SceneryPlugin,
        party::PartyPlugin,
        stroll::StrollPlugin,
        cast::CastPlugin,
        decor::DecorPlugin,
        lift::LiftPlugin,
        effects::EffectsPlugin,
        rod::RodPlugin,
        labels::LabelsPlugin,
        tableaux::ScenePlugin,
        ui::UiPlugin,
        menu::MenuPlugin,
    ));
    app.add_plugins((
        circuit::CircuitPlugin,
        deck::DeckPlugin,
        hud::HudPlugin,
        pages::PagesPlugin,
        gala::GalaPlugin,
        holidays::HolidaysPlugin,
        sound::SoundPlugin,
        screens::ScreensPlugin,
        casino::CasinoPlugin,
        fauna::FaunaPlugin,
        eggs::EggsPlugin,
        controls::ControlsPlugin,
        caps::CapsPlugin,
        chat::ChatPlugin,
        voice::VoicePlugin,
    ));
    if photo {
        app.insert_resource(menu::Menu::photo());
    }
    if pages {
        app.add_plugins(shots::PagesPlugin);
    }
    if let Some(list) = shots {
        app.add_plugins(shots::ShotsPlugin(list));
    }
    if let Some(script) = script::asked() {
        app.add_plugins(script);
    }
    if let Some(only) = teaser {
        app.add_plugins(tableaux::TeaserPlugin(only));
    }
    app.run();
}
