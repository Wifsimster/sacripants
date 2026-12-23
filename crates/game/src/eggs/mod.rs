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
            Egg::Shark => shark::LASTS.len() as u8,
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

    /// Au large du ponton, bien au-delà de ce qui est à nous.
    fn offshore(g: &Game) -> Vec3 {
        let pier = g.island.spot("ponton").at;
        (0..200)
            .map(|k| vec3(pier.x, -0.86, pier.z + k as f32))
            .find(|p| g.island.inland(p.x, p.z) < -26.0 && p.distance(pier) > 22.0)
            .unwrap()
    }

    /// Tout le monde nage sur place, et l'on note les temps qui passent, jusqu'au rideau.
    fn swim(g: &mut Game, who: &[(PlayerId, Vec3)], seconds: f32) -> Vec<u8> {
        let mut steps = vec![];
        for _ in 0..(seconds / STEP) as u32 {
            let step = g.scene(Egg::Shark).map(|s| s.0.step);
            if step.is_none_or(|s| s < shark::SPIT) {
                for (id, at) in who {
                    let p = g.player_mut(*id).unwrap();
                    (p.at, p.stance) = (*at, Stance::Swim);
                }
            }
            g.step();
            match g.scene(Egg::Shark).map(|s| s.0.step) {
                Some(s) if steps.last() != Some(&s) => steps.push(s),
                None if !steps.is_empty() => break,
                _ => {}
            }
        }
        steps
    }

    fn found(g: &Game, id: PlayerId) -> bool {
        g.player(id).unwrap().info.secrets & (1 << secret::FIN) != 0
    }

    #[test]
    fn whoever_swims_too_far_meets_him() {
        let mut g = day(1);
        let (at, pier) = (offshore(&g), g.island.spot("ponton").at);
        assert_eq!(swim(&mut g, &[(0, at)], 30.0), [shark::FAKE, shark::JOKE], "la première fois, c'est du carton");
        assert!(!found(&g, 0), "un carton ne compte pas");
        let real = [shark::RISE, shark::HUSH, shark::GULP, shark::BURP, shark::SPIT];
        assert_eq!(swim(&mut g, &[(0, at)], 60.0), real, "jamais deux cartons de suite");
        assert!(found(&g, 0));
        let p = g.player(0).unwrap();
        assert!(p.at.distance(pier) < 14.0, "recraché vers le ponton, pas en {}", p.at);
        // Il digère : on peut nager tranquille un moment.
        assert!(swim(&mut g, &[(0, at)], 20.0).is_empty());
    }

    #[test]
    fn he_gives_up_near_the_beach_and_picks_among_bathers() {
        let mut g = day(2);
        let at = offshore(&g);
        shark::start(&mut g, 0);
        shark::start(&mut g, 0);
        assert_eq!(g.scene(Egg::Shark).unwrap().0.step, shark::RISE);
        swim(&mut g, &[(0, at)], shark::SEEN + 1.0);
        let shore = g.island.spot("ponton").at - Vec3::Z * 20.0;
        assert_eq!(swim(&mut g, &[(0, shore)], 10.0), [shark::AWAY]);
        assert!(found(&g, 0) && g.scene(Egg::Shark).is_none());
        // À deux dans l'eau, ce n'est pas toujours celui que l'on suivait.
        let mut eaten = [0; 2];
        for _ in 0..12 {
            g.stage_egg(Egg::Shark, shark::HUSH, 0, at);
            while g.scene(Egg::Shark).is_some_and(|s| s.0.step == shark::HUSH) {
                swim(&mut g, &[(0, at), (1, at + Vec3::X * 4.0)], STEP);
            }
            eaten[usize::from(g.scene(Egg::Shark).unwrap().0.who)] += 1;
        }
        assert!(eaten[0] > 0 && eaten[1] > 0, "{eaten:?}");
        // Et jamais qui regarde du ponton.
        let pier = g.island.spot("ponton").at;
        for _ in 0..12 {
            g.stage_egg(Egg::Shark, shark::HUSH, 0, at);
            while g.scene(Egg::Shark).is_some_and(|s| s.0.step == shark::HUSH) {
                swim(&mut g, &[(0, at), (1, pier)], STEP);
            }
            assert_eq!(g.scene(Egg::Shark).unwrap().0.who, 0);
        }
    }

    #[test]
    fn a_rocket_in_his_belly_sends_him_away() {
        let mut g = day(1);
        let at = offshore(&g);
        let rocket = g.spawn_fleeting(Item::Rocket, at + Vec3::Y, 0.0);
        g.take(0, rocket);
        g.stage_egg(Egg::Shark, shark::HUSH, 0, at);
        assert_eq!(swim(&mut g, &[(0, at)], 40.0), [shark::HUSH, shark::GULP, shark::BALLOON]);
        let p = g.player(0).unwrap();
        assert!(found(&g, 0) && p.info.hold.is_none() && p.info.score >= 120);
    }

    #[test]
    fn no_scene_outlives_its_day_nor_its_player() {
        let mut g = day(3);
        let at = Vec3::ZERO;
        for step in 0..Egg::Shark.steps() {
            g.stage_egg(Egg::Shark, step, 1, at);
            for _ in 0..(20.0 / STEP) as u32 {
                g.step();
            }
            assert!(g.scene(Egg::Shark).is_none(), "le temps {step} ne finit pas");
        }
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
