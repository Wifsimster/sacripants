//! Ce que le jeu retient d'une fois sur l'autre, dans `%APPDATA%/sacripants/reglages.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use game::{Looks, MAX_NAME};
use world::noise::Dice;

use crate::rig::anyone;

#[derive(Resource, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub looks: Looks,
    pub fullscreen: bool,
    /// Sensibilité de la souris, puis du stick de la manette, en centièmes.
    pub sense: u16,
    pub stick: u16,
    /// L'ancienne vitesse de la souris, de 1 à 10 : elle ne sert plus qu'à retrouver la nouvelle.
    #[serde(skip_serializing)]
    mouse: u8,
    pub invert: bool,
    /// La manette vibre.
    pub rumble: bool,
    /// Les touches que l'on a changées, au clavier puis à la manette, et ce qui est imprimé sur ce clavier-ci.
    pub keys: BTreeMap<String, String>,
    pub pads: BTreeMap<String, String>,
    pub layout: BTreeMap<String, String>,
    /// Durée choisie pour la journée, en minutes ; 0 pour jouer sans fin.
    pub minutes: u8,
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
            sense: 100,
            stick: 100,
            mouse: 0,
            invert: false,
            rumble: true,
            keys: BTreeMap::new(),
            pads: BTreeMap::new(),
            layout: BTreeMap::new(),
            minutes: LENGTHS[1],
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

/// Durées proposées pour une journée ; 0 pour jouer sans fin.
const LENGTHS: [u8; 4] = [15, 25, 40, 0];

fn file() -> PathBuf {
    std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("sacripants").join("reglages.json")
}

/// Une seule valeur de travers ne doit pas coûter le nom, les scores et tout le reste : elle seule revient au départ.
fn read(text: &str) -> Option<Settings> {
    let Ok(Value::Object(all)) = serde_json::from_str(text) else { return None };
    let alone = |k: &String, v: &Value| Value::Object([(k.clone(), v.clone())].into_iter().collect());
    let good = all.into_iter().filter(|(k, v)| serde_json::from_value::<Settings>(alone(k, v)).is_ok()).collect();
    serde_json::from_value(Value::Object(good)).ok()
}

impl Settings {
    /// Un fichier absent, abîmé ou d'une ancienne version : on repart des valeurs de base.
    pub fn load() -> Self {
        let mut s = Self::default();
        if let Ok(text) = fs::read_to_string(file()) {
            match read(&text) {
                Some(old) => s = old,
                None => {
                    // Illisible : on en garde une copie avant d'écrire par-dessus.
                    let kept = file().with_extension("abime.json");
                    warn!("réglages illisibles, copiés dans {} : {:?}", kept.display(), fs::copy(file(), &kept).err());
                }
            }
        }
        s.tidy();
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

    /// Ramène chaque valeur là où elle a un sens.
    fn tidy(&mut self) {
        if self.mouse > 0 {
            self.sense = self.mouse.min(10) as u16 * 20;
            self.mouse = 0;
        }
        (self.sense, self.stick) = (self.sense.clamp(5, 500), self.stick.clamp(5, 500));
        self.image = self.image.min(2);
        (self.music, self.sounds) = (self.music.min(10), self.sounds.min(10));
        self.name = self.name.chars().take(MAX_NAME).collect();
        if !LENGTHS.contains(&self.minutes) {
            self.minutes = LENGTHS[1];
        }
    }

    /// La durée de journée suivante.
    pub fn longer(&mut self) {
        let k = LENGTHS.iter().position(|m| *m == self.minutes).unwrap_or(0);
        self.minutes = LENGTHS[(k + 1) % LENGTHS.len()];
    }
    /// « Journée de 25 minutes »
    pub fn day(&self) -> String {
        if self.minutes == 0 { "Journée sans fin".into() } else { format!("Journée de {} minutes", self.minutes) }
    }

    pub fn save(&self) {
        let path = file();
        let text = serde_json::to_string_pretty(self).expect("réglages sérialisables");
        // À côté d'abord : une coupure en pleine écriture ne laisse jamais un fichier à moitié écrit.
        let new = path.with_extension("nouveau.json");
        let done =
            path.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&new, text)).and_then(|()| fs::rename(&new, &path));
        if let Err(e) = done {
            warn!("réglages non enregistrés : {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_file_keeps_its_feel() {
        let mut s: Settings = serde_json::from_str(r#"{ "name": "Lila", "mouse": 8, "music": 3 }"#).unwrap();
        s.tidy();
        assert_eq!((s.sense, s.stick, s.music, s.minutes, s.rumble), (160, 100, 3, 25, true));
        // Une fois rangé, l'ancien réglage ne revient plus écraser le nouveau.
        s.sense = 45;
        let mut again: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        again.tidy();
        assert_eq!(again.sense, 45);
        again.longer();
        again.longer();
        assert_eq!((again.minutes, again.day().as_str()), (0, "Journée sans fin"));
    }

    #[test]
    fn one_bad_value_costs_only_itself() {
        for bad in [r#""sense": 70000"#, r#""sense": 87.5"#, r#""keys": { "Jump": null }"#, r#""minutes": "longtemps""#] {
            let s = read(&format!(r#"{{ "name": "Lila", {bad}, "scores": {{ "1": 500 }} }}"#)).unwrap();
            assert_eq!((s.name.as_str(), s.scores[&1], s.sense, s.minutes), ("Lila", 500, 100, 25), "{bad}");
        }
        assert!(read("{ \"name\": \"Li").is_none() && read("").is_none());
    }
}
