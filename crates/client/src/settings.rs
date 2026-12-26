//! Ce que le jeu retient d'une fois sur l'autre, dans `%APPDATA%/sacripants/reglages.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use game::prizes::PLAIN;
use game::{Hat, Looks, MAX_NAME, PRIZES, Prize, What};
use world::noise::Dice;

use crate::rig::anyone;

#[derive(Resource, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub looks: Looks,
    /// L'affichage : 0 dans une fenêtre, 1 sans bordure sur tout l'écran, 2 en plein écran exclusif.
    pub screen: u8,
    /// L'ancien réglage, vrai pour ce qui s'appelle maintenant « sans bordure » : il ne sert plus qu'à retrouver le nouveau.
    #[serde(skip_serializing)]
    fullscreen: bool,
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
    pub voices: u8,
    /// On se parle au micro. Non : rien ne s'entend, et le micro ne s'ouvre jamais.
    pub talks: bool,
    /// L'identifiant du micro, et son nom pour quand il n'est pas branché ; vides pour celui de Windows.
    pub mic: String,
    pub mic_name: String,
    /// Les clins d'œil déjà trouvés, toutes parties confondues.
    pub found: BTreeSet<u8>,
    /// La plus belle prise de chaque espèce, en centimètres, toutes parties confondues.
    pub catches: BTreeMap<u8, u16>,
    /// Les lots gagnés au casino, par leur nom : ce qui se porte reste dans la malle d'une partie à l'autre. Un nom inconnu
    /// vient d'une version plus récente : on le garde pour elle.
    pub won: BTreeSet<String>,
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
            screen: 0,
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
            voices: 8,
            talks: true,
            mic: String::new(),
            mic_name: String::new(),
            found: BTreeSet::new(),
            catches: BTreeMap::new(),
            won: BTreeSet::new(),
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

/// Là où l'on range sa musique, à côté des réglages.
pub fn songs() -> PathBuf {
    file().with_file_name("musique")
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
        if std::mem::take(&mut self.fullscreen) {
            self.screen = 1;
        }
        self.screen = self.screen.min(2);
        (self.music, self.sounds, self.voices) = (self.music.min(10), self.sounds.min(10), self.voices.min(10));
        self.name = self.name.chars().take(MAX_NAME).collect();
        self.looks = self.looks.honest();
        if !LENGTHS.contains(&self.minutes) {
            self.minutes = LENGTHS[1];
        }
    }

    /// Les lots gagnés que cette version connaît, dans l'ordre de la liste.
    fn lots(&self) -> impl Iterator<Item = (usize, &'static Prize)> {
        PRIZES.iter().enumerate().filter(|(_, p)| self.won.contains(p.id))
    }
    /// Ce que contient la malle, un bit par lot : c'est ainsi qu'on la montre à l'hôte.
    pub fn trunk(&self) -> u32 {
        self.lots().fold(0, |all, (k, _)| all | 1 << k)
    }
    pub fn has(&self, k: u8) -> bool {
        PRIZES.get(k as usize).is_some_and(|p| self.won.contains(p.id))
    }
    /// Range dans la malle ce que l'hôte dit gagné, et rend ce qui n'y était pas encore.
    pub fn keep(&mut self, trunk: u32) -> Vec<&'static Prize> {
        let new: Vec<_> =
            PRIZES.iter().enumerate().filter(|(k, p)| trunk & (1 << k) != 0 && !self.won.contains(p.id)).map(|(_, p)| p).collect();
        self.won.extend(new.iter().map(|p| p.id.to_string()));
        new
    }
    /// Les tenues que l'on peut mettre : les ordinaires, puis celles que l'on a gagnées.
    pub fn outfits(&self) -> Vec<u8> {
        (0..PLAIN).chain(self.lots().filter_map(|(_, p)| if let What::Outfit(n) = p.what { Some(n) } else { None })).collect()
    }
    /// Pareil pour les chapeaux ; d'abord, la tête nue.
    pub fn hats(&self) -> Vec<Option<Hat>> {
        [None].into_iter().chain(self.lots().filter_map(|(_, p)| if let What::Hat(h) = p.what { Some(Some(h)) } else { None })).collect()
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
    fn full_screen_from_before_stays_borderless() {
        let mut s = read(r#"{ "fullscreen": true }"#).unwrap();
        s.tidy();
        assert_eq!(s.screen, 1);
        // Revenu à la fenêtre, l'ancien réglage ne s'en mêle plus.
        s.screen = 0;
        let mut again = read(&serde_json::to_string(&s).unwrap()).unwrap();
        again.tidy();
        assert_eq!(again.screen, 0);
    }

    #[test]
    fn one_bad_value_costs_only_itself() {
        for bad in [r#""sense": 70000"#, r#""sense": 87.5"#, r#""keys": { "Jump": null }"#, r#""minutes": "longtemps""#] {
            let s = read(&format!(r#"{{ "name": "Lila", {bad}, "scores": {{ "1": 500 }} }}"#)).unwrap();
            assert_eq!((s.name.as_str(), s.scores[&1], s.sense, s.minutes), ("Lila", 500, 100, 25), "{bad}");
        }
        assert!(read("{ \"name\": \"Li").is_none() && read("").is_none());
    }

    #[test]
    fn what_was_won_fits_in_the_trunk() {
        let mut s = read(
            r#"{ "name": "Lila", "won": ["visiere", "tenue-mariniere", "flute", "lot-de-demain"], "looks":
            { "skin": 2, "hair": 3, "hair_color": 1, "cloth": 4, "torso": 2, "beard": false, "child": true, "suit": 4, "hat": "Visor" } }"#,
        )
        .unwrap();
        s.tidy();
        assert_eq!((s.name.as_str(), s.looks.outfit(), s.looks.torso, s.looks.hat), ("Lila", 4, 2, Some(Hat::Visor)));
        assert_eq!(s.trunk(), 1 | 1 << 17 | 1 << 25);
        assert!(s.has(17) && !s.has(1) && !s.has(200));
        assert_eq!((s.hats().len(), s.outfits()), (2, vec![0, 1, 2, 4]));
        // L'hôte en dit plus long que nous : une fois suffit, et rien ne se perd, pas même ce que l'on ne connaît pas.
        assert_eq!(s.keep(1 | 1 << 13).iter().map(|p| p.id).collect::<Vec<_>>(), ["tele"]);
        assert!(s.keep(1 | 1 << 13).is_empty());
        let again = read(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!((again.won.len(), again.won.contains("lot-de-demain"), again.looks), (5, true, s.looks));
    }

    #[test]
    fn a_face_from_before_the_casino_is_still_mine() {
        let s = read(r#"{ "looks": { "skin": 4, "hair": 5, "hair_color": 6, "cloth": 7, "torso": 1, "beard": false, "child": true } }"#);
        assert_eq!(s.unwrap().looks, Looks { skin: 4, hair: 5, hair_color: 6, cloth: 7, torso: 1, ..default() });
    }
}
