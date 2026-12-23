//! Les clins d'œil qui se jouent : chacun son module, sa scène, ses temps.
//!
//! L'hôte mène la scène, tout le monde la voit : `Scene` dit où elle en est, et le jeu de chacun fait le décor, le bruit et la
//! lumière (voir `eggs` côté client). Un clin d'œil de plus, c'est une ligne dans `Egg`, une dans `script`, et son module.

pub mod shark;

use std::sync::Mutex;

use world::glam::Vec3;
use world::whispers::WHISPERS;

use crate::play::Game;
use crate::records::REACH;
use crate::*;

numbered! {
    /// Ceux qui ont une scène.
    pub enum Egg {
        Shark,
    }
}

/// Une scène en cours.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub egg: Egg,
    /// Le temps de la scène, propre à chacune, et le `tick` de l'hôte où il a commencé.
    pub step: u8,
    pub since: u32,
    /// Pour qui elle se joue, et où.
    pub who: PlayerId,
    pub at: [f32; 3],
}

/// Ce que l'hôte garde pour lui, d'une scène à la suivante.
#[derive(Default)]
pub(crate) struct Nest {
    pub shark: shark::Shark,
}

/// Pour les vérifications dans le vrai jeu : la scène à lancer sans attendre.
pub static CUE: Mutex<Option<Egg>> = Mutex::new(None);

/// Comment on la lance pour quelqu'un, sans condition ; et ce qui se passe à chaque pas, qu'elle se joue ou non.
struct Script {
    start: fn(&mut Game, PlayerId),
    mind: fn(&mut Game),
}

impl Egg {
    fn script(self) -> Script {
        match self {
            Egg::Shark => Script { start: shark::start, mind: shark::mind },
        }
    }

    /// Combien de temps dans la scène : `Scene::step` reste en dessous, même venu d'un hôte trafiqué.
    pub fn steps(self) -> u8 {
        match self {
            Egg::Shark => 1,
        }
    }

    /// Son nom dans les vérifications.
    pub fn name(self) -> &'static str {
        match self {
            Egg::Shark => "requin",
        }
    }
}

impl Game {
    pub(crate) fn mind_eggs(&mut self) {
        // On ne trouble pas la remise des prix.
        if matches!(self.stage, Stage::Ceremony(_)) {
            return;
        }
        if let Some(egg) = CUE.lock().ok().and_then(|mut c| c.take())
            && let Some(id) = self.online().first().copied()
        {
            (egg.script().start)(self, id);
        }
        for egg in Egg::ALL {
            (egg.script().mind)(self);
        }
    }

    /// Où en est cette scène : le temps, et depuis combien de secondes.
    pub(crate) fn scene(&self, egg: Egg) -> Option<(Scene, f32)> {
        let s = *self.fix.scenes.iter().find(|s| s.egg == egg)?;
        Some((s, self.tick.saturating_sub(s.since) as f32 * STEP))
    }

    /// Lever de rideau, ou temps suivant.
    pub(crate) fn stage_egg(&mut self, egg: Egg, step: u8, who: PlayerId, at: Vec3) {
        self.fold_egg(egg);
        self.fix.scenes.push(Scene { egg, step, since: self.tick, who, at: at.to_array() });
    }

    /// Rideau.
    pub(crate) fn fold_egg(&mut self, egg: Egg) {
        self.fix.scenes.retain(|s| s.egg != egg);
    }

    /// Le soir, le matin ou au salon : plus rien ne se joue, et ce que `Nest` retenait de la journée s'oublie.
    pub(crate) fn clear_eggs(&mut self) {
        self.fix.scenes.clear();
        self.eggs = Nest::default();
    }

    /// Quelqu'un a tapé le bon mot sur le Minitel : ses signes sont à tout le monde. Cela ne rapporte que si le clin d'œil a
    /// été trouvé aujourd'hui : un mot retenu de la veille ouvre encore, mais ne paie plus.
    pub(crate) fn hear(&mut self, id: PlayerId, k: u8) {
        let desk = self.places.at(Place::Secret(secret::MINITEL as u8), &self.island, 0).map(|p| p.0);
        let there = self.player(id).zip(desk).is_some_and(|(p, d)| p.at.distance(d) < REACH);
        if !there || usize::from(k) >= WHISPERS.len() || self.fix.whispers & (1 << k) != 0 {
            return;
        }
        self.fix.whispers |= 1 << k;
        if self.first_secrets & (1 << WHISPERS[usize::from(k)].egg) != 0 {
            self.reward(id, 150, "Un murmure déchiffré");
        }
        let (n, of) = (self.fix.whispers.count_ones() as usize, WHISPERS.len());
        let text = if n == of {
            "Tous les murmures sont déchiffrés. Six signes, une adresse… et l'anneau n'attend qu'elle.".into()
        } else {
            format!("Un murmure déchiffré : {n} sur {of}. Ses signes sont dans le carnet.")
        };
        self.tell(To::All, Event::Notice(text));
    }
}

#[cfg(test)]
mod tests {
    use world::glam::vec3;

    use super::*;

    fn day(players: u8) -> Game {
        let mut g = Game::new(std::sync::Arc::new(world::Island::new()), 5);
        for k in 0..players {
            g.join(&format!("Test {k}"), Looks::default(), [k; 16]).unwrap();
        }
        g.act(0, Act::Start(15));
        g
    }

    #[test]
    fn whoever_swims_too_far_meets_him() {
        let mut g = day(1);
        let pier = g.island.spot("ponton").at;
        let at = (0..200).map(|k| vec3(pier.x, -0.3, pier.z + k as f32)).find(|p| g.island.inland(p.x, p.z) < -26.0).unwrap();
        let mut seen = 0;
        for _ in 0..(20.0 / STEP) as u32 {
            let p = g.player_mut(0).unwrap();
            (p.at, p.stance) = (at, Stance::Swim);
            g.step();
            seen = seen.max(g.scene(Egg::Shark).map_or(0, |s| (s.1 / STEP) as u32));
            if seen > 0 && g.scene(Egg::Shark).is_none() {
                break;
            }
        }
        assert!(seen as f32 * STEP > shark::CIRCLE - 1.0, "il tourne d'abord : {seen}");
        let p = g.player(0).unwrap();
        assert!(p.info.secrets & (1 << secret::FIN) != 0);
        assert!(p.at.distance(pier) < 8.0, "recraché sur le ponton, pas en {}", p.at);
    }

    #[test]
    fn no_scene_outlives_its_day_nor_its_player() {
        let mut g = day(3);
        let at = Vec3::ZERO;
        g.stage_egg(Egg::Shark, 0, 2, at);
        g.leave(2);
        assert!(g.scene(Egg::Shark).is_none());
        g.stage_egg(Egg::Shark, 0, 1, at);
        g.skip();
        assert!(matches!(g.stage, Stage::Ceremony(_)) && g.fix.scenes.is_empty());
        g.skip();
        g.stage_egg(Egg::Shark, 0, 1, at);
        g.back_to_lobby();
        assert!(g.fix.scenes.is_empty());
    }

    #[test]
    fn a_whisper_pays_once_and_belongs_to_everyone() {
        let mut g = day(2);
        let score = |g: &Game| g.player(1).unwrap().info.score;
        g.act(1, Act::Whisper(0));
        assert_eq!(g.fix.whispers, 0, "pas depuis la plage");
        let desk = g.places.at(Place::Secret(secret::MINITEL as u8), &g.island, 0).unwrap().0;
        g.player_mut(1).unwrap().at = desk;
        g.act(1, Act::Whisper(200));
        assert_eq!((g.fix.whispers, score(&g)), (0, 0));
        g.first_secrets = 1 << secret::FIN;
        g.act(1, Act::Whisper(0));
        g.act(1, Act::Whisper(0));
        assert_eq!((g.fix.whispers, score(&g)), (1, 150));
        // Deux adresses, et pas un signe en commun.
        let mut all: Vec<u8> = g.fix.address.iter().chain(&g.fix.far).copied().collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 12);
        assert!(g.state().sane());
    }
}
