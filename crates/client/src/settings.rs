//! Ce que le jeu retient d'une fois sur l'autre, dans `%APPDATA%/sacripants/reglages.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use game::{Looks, MAX_NAME};
use world::noise::Dice;

use crate::rig::anyone;

#[derive(Resource, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub looks: Looks,
    pub fullscreen: bool,
    /// Vitesse de la souris, de 1 à 10.
    pub mouse: u8,
    pub invert: bool,
    /// Finesse de l'image : 0 légère, 1 belle, 2 grandiose.
    pub image: u8,
    /// Volumes, de 0 à 10.
    pub music: u8,
    pub sounds: u8,
    /// Les clins d'œil déjà trouvés, toutes parties confondues.
    pub found: BTreeSet<u8>,
    /// La plus belle prise de chaque espèce, en centimètres, toutes parties confondues.
    pub catches: BTreeMap<u8, u16>,
    /// Nos meilleurs scores à la borne et au cube, par jeu, et les initiales qui les signent.
    pub scores: BTreeMap<u8, u32>,
    pub tag: String,
    /// Combien de fois on a allumé le Minitel, et ce que l'on a laissé dans les livres d'or.
    pub visits: u32,
    pub guests: Vec<String>,
    /// Ce qui permet de retrouver sa place après une coupure.
    pub token: [u8; 16],
    /// Un relais à soi, si celui par défaut ne convient pas.
    pub relay: String,
    /// Le jeu va chercher ses nouvelles versions tout seul.
    pub updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            name: String::new(),
            looks: Looks::default(),
            fullscreen: false,
            mouse: 5,
            invert: false,
            image: 1,
            music: 6,
            sounds: 8,
            found: BTreeSet::new(),
            catches: BTreeMap::new(),
            scores: BTreeMap::new(),
            tag: String::new(),
            visits: 0,
            guests: vec![],
            token: [0; 16],
            relay: String::new(),
            updates: true,
        }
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
        s.image = s.image.min(2);
        (s.music, s.sounds) = (s.music.min(10), s.sounds.min(10));
        s.name = s.name.chars().take(MAX_NAME).collect();
        if s.token == [0; 16] {
            s.token = net::token();
            // Première fois : une tête au hasard, sinon tous les nouveaux venus seraient jumeaux.
            if s.looks == Looks::default() {
                let [a, b, c, d, ..] = s.token;
                s.looks = anyone(&mut Dice::new(u32::from_le_bytes([a, b, c, d])));
            }
            s.save();
        }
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
