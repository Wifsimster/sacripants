//! Ce que le jeu retient d'une fois sur l'autre, dans `%APPDATA%/sacripants/reglages.json`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::rig::Looks;

pub const MAX_NAME: usize = 14;

#[derive(Resource, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub looks: Looks,
    pub fullscreen: bool,
    /// Vitesse de la souris, de 1 à 10.
    pub mouse: u8,
    pub invert: bool,
    /// Les clins d'œil déjà trouvés, toutes parties confondues.
    pub found: BTreeSet<u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { name: String::new(), looks: Looks::default(), fullscreen: false, mouse: 5, invert: false, found: BTreeSet::new() }
    }
}

fn file() -> PathBuf {
    std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("sacripants").join("reglages.json")
}

impl Settings {
    /// Un fichier absent, abîmé ou d'une ancienne version : on repart des valeurs de base.
    pub fn load() -> Self {
        let mut s: Self = fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        s.mouse = s.mouse.clamp(1, 10);
        s.name = s.name.chars().take(MAX_NAME).collect();
        s
    }

    pub fn save(&self) {
        let path = file();
        let text = serde_json::to_string_pretty(self).expect("réglages sérialisables");
        let done = path.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&path, text));
        if let Err(e) = done {
            warn!("réglages non enregistrés : {e}");
        }
    }
}
