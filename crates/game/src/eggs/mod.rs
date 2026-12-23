//! Les clins d'œil qui se jouent : chacun son module, sa scène, ses temps.
//!
//! L'hôte mène la scène, tout le monde la voit : `Scene` dit où elle en est, et le jeu de chacun fait le décor, le bruit et la
//! lumière (voir `eggs` côté client). Un clin d'œil de plus, c'est une ligne dans `Egg`, une dans `script`, et son module.

pub mod monolith;
pub mod ring;
pub mod shark;

use std::sync::Mutex;

use world::glam::Vec3;
use world::whispers::WHISPERS;

use crate::play::{Game, Player};
use crate::records::REACH;
use crate::*;

numbered! {
    /// Ceux qui ont une scène.
    pub enum Egg {
        Shark,
        Monolith,
        Ring,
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
    pub monolith: monolith::Monolith,
    pub ring: ring::Gate,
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
            Egg::Monolith => Script { start: monolith::start, mind: monolith::mind },
            Egg::Ring => Script { start: ring::start, mind: ring::mind },
        }
    }

    /// Combien de temps dans la scène : `Scene::step` reste en dessous, même venu d'un hôte trafiqué.
    pub fn steps(self) -> u8 {
        match self {
            Egg::Shark => shark::LASTS.len() as u8,
            Egg::Monolith => monolith::CONVINCED + 1,
            Egg::Ring => 4,
        }
    }

    /// À ce moment-là, celui pour qui elle se joue est-il hors d'atteinte ?
    fn hides(self, step: u8, age: f32) -> bool {
        match self {
            Egg::Shark => shark::swallowed(step, age),
            // Ceux du voyage sont loin sous la terre, et se chamaillent entre eux tant qu'ils veulent.
            Egg::Monolith | Egg::Ring => false,
        }
    }

    /// À ce moment-là, elle se joue-t-elle loin de l'île ? Un défi éclair commence alors sans ceux qui y sont. Partout
    /// ailleurs, il attend qu'elle finisse, et s'il était déjà annoncé il la coupe.
    fn afar(self, step: u8) -> bool {
        match self {
            Egg::Shark | Egg::Ring => false,
            Egg::Monolith => step >= monolith::TRIP,
        }
    }

    /// Son nom dans les vérifications.
    pub fn name(self) -> &'static str {
        match self {
            Egg::Shark => "requin",
            Egg::Monolith => "monolithe",
            Egg::Ring => "anneau",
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

    /// Un défi emmène tout le monde ailleurs : on coupe, et personne ne reste sonné pour une scène qui n'est plus.
    pub(crate) fn cut_eggs(&mut self) {
        for s in std::mem::take(&mut self.fix.scenes) {
            if s.egg.afar(s.step) {
                self.fix.scenes.push(s);
            } else {
                self.wake(s.who);
            }
        }
    }

    /// Une scène se joue sur l'île : pas de nouveau défi avant qu'elle ne finisse.
    pub(crate) fn on_stage(&self) -> bool {
        self.fix.scenes.iter().any(|s| !s.egg.afar(s.step))
    }

    /// Ceux qui sont sur l'île, et non partis au loin avec une scène.
    pub(crate) fn around(&self) -> Vec<PlayerId> {
        self.players.iter().filter(|p| p.info.online && !world::beyond::away(p.at)).map(|p| p.info.id).collect()
    }

    /// Une scène garde cette personne pour elle, ou elle est entre deux anneaux.
    pub(crate) fn hidden(&self, id: PlayerId) -> bool {
        let gone = self.player(id).is_some_and(|p| p.info.fx == Some(Fx::Afar));
        gone || Egg::ALL.iter().filter_map(|e| self.scene(*e)).any(|(s, age)| s.who == id && s.egg.hides(s.step, age))
    }

    /// Peut-on la soulever, la pêcher ou la viser ?
    pub(crate) fn in_reach(&self, p: &Player) -> bool {
        p.there() && !self.hidden(p.info.id)
    }

    /// Le soir, le matin ou au salon : plus rien ne se joue, et ce que `Nest` retenait de la journée s'oublie.
    pub(crate) fn clear_eggs(&mut self) {
        self.fix.scenes.clear();
        self.eggs = Nest::default();
        self.fix.ring = Ring::Shut;
        for p in self.players.iter_mut().filter(|p| p.info.fx == Some(Fx::Afar)) {
            p.info.fx = None;
        }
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

    /// Il recrache sur les planches, pas à côté : ce que l'hôte annonce, joué par un vrai marcheur, à toutes les cadences.
    #[test]
    fn he_spits_onto_the_planks() {
        let mut g = day(1);
        let at = offshore(&g);
        g.stage_egg(Egg::Shark, shark::BURP, 0, at);
        g.drain();
        while g.scene(Egg::Shark).is_none_or(|s| s.0.step != shark::SPIT) {
            swim(&mut g, &[(0, at)], STEP);
        }
        let told = g.drain();
        for fps in [20.0, 30.0, 60.0, 144.0] {
            let mut robot = crate::robot::Robot::new(0, 1);
            told.iter().for_each(|(_, e)| robot.hear(e));
            let w = &mut robot.walker;
            for _ in 0..(4.0 * fps) as u32 {
                w.step(&g.scene, &g.island, Default::default(), Default::default(), 1.0 / fps, &mut vec![]);
            }
            // Le ponton va d'environ 72 à 104 : au milieu, avec de la marge de tous les côtés.
            let on = w.at.y > 0.8 && (w.at.x - 6.0).abs() < 1.2 && (79.0..98.0).contains(&w.at.z);
            assert!(on && !w.swimming, "à {fps} images par seconde, il finit en {}", w.at);
        }
    }

    /// Un défi emmène tout le monde : la scène s'arrête là, quel qu'en soit le temps, et ne rattrape personne ensuite.
    #[test]
    fn a_challenge_cuts_the_scene() {
        let mut g = day(1);
        let at = offshore(&g);
        for step in 0..Egg::Shark.steps() {
            g.stage_egg(Egg::Shark, step, 0, at);
            swim(&mut g, &[(0, at)], STEP);
            g.stun(0, 5.0);
            g.drain();
            g.begin_flash(FlashKind::Lights);
            let line = g.player(0).unwrap().at;
            assert!(g.scene(Egg::Shark).is_none() && g.player(0).unwrap().free(g.now), "temps {step}");
            assert!(g.drain().iter().any(|(_, e)| matches!(e, Event::Stun { player: 0, seconds } if *seconds == 0.0)));
            for _ in 0..(8.0 / STEP) as u32 {
                g.step();
            }
            assert!(g.player(0).unwrap().at.distance(line) < 1.0, "temps {step} : ramené en {}", g.player(0).unwrap().at);
        }
        // Et il laisse souffler, comme après un repas.
        assert!(swim(&mut g, &[(0, at)], 10.0).is_empty());
    }

    #[test]
    fn nobody_can_touch_who_is_in_his_belly() {
        let mut g = day(2);
        let at = offshore(&g);
        for (step, inside) in [(shark::GULP, true), (shark::BURP, true), (shark::BALLOON, true), (shark::SPIT, false)] {
            for shot in [Shot::Snow, Shot::Lure] {
                g.let_go(0);
                for (id, by) in [(0, 0.0), (1, 1.4)] {
                    g.player_mut(id).unwrap().at = at + Vec3::X * by;
                }
                let p = g.player_mut(1).unwrap();
                (p.info.rod, p.info.line) = (true, Some(Line { at: at.to_array(), pull: Pull::Fly }));
                g.stage_egg(Egg::Shark, step, 0, at);
                g.drain();
                g.shoot(1, shot, at + vec3(1.2, 0.95, 0.0), Vec3::X * -20.0);
                for _ in 0..4 {
                    g.step();
                }
                let hit = g.drain().iter().any(|(_, e)| matches!(e, Event::Launch { player: 0, .. }));
                assert_eq!(hit, !inside, "temps {step}, {shot:?}");
            }
            g.let_go(1);
            for (id, by) in [(0, 0.0), (1, 1.4)] {
                g.player_mut(id).unwrap().at = at + Vec3::X * by;
            }
            g.act(1, Act::Grab(0));
            assert_eq!(g.player(0).unwrap().info.by.is_some(), !inside, "temps {step}, à bout de bras");
        }
    }

    /// Entre les pieux, il ne passe pas ; et s'il avale qui l'on portait, on ne le porte plus.
    #[test]
    fn he_stays_clear_of_the_pier_and_of_arms() {
        let mut g = day(2);
        let (at, pier) = (offshore(&g), g.island.spot("ponton").at);
        let under = vec3(pier.x, -0.86, pier.z + 8.0);
        assert!(g.island.inland(under.x, under.z) < -22.0 && under.distance(at) < 28.0);
        for step in [shark::RISE, shark::HUSH] {
            g.stage_egg(Egg::Shark, step, 0, under);
            assert_eq!(swim(&mut g, &[(0, under)], 10.0), [shark::AWAY], "temps {step}");
        }
        for _ in 0..12 {
            g.stage_egg(Egg::Shark, shark::HUSH, 0, at);
            while g.scene(Egg::Shark).is_some_and(|s| s.0.step == shark::HUSH) {
                swim(&mut g, &[(0, at), (1, under)], STEP);
            }
            assert_eq!(g.scene(Egg::Shark).unwrap().0.who, 0);
        }
        for _ in 0..6 {
            let low = at - Vec3::Y * 0.7;
            g.stage_egg(Egg::Shark, shark::HUSH, 0, at);
            (g.player_mut(1).unwrap().info.by, g.player_mut(0).unwrap().info.carry) = (Some(0), Some(1));
            (g.player_mut(1).unwrap().carried_since, g.player_mut(0).unwrap().stun) = (g.now, 0.0);
            while g.scene(Egg::Shark).is_some_and(|s| s.0.step == shark::HUSH) {
                swim(&mut g, &[(0, low)], STEP);
            }
            assert!(g.player(1).unwrap().info.by.is_none() && g.player(0).unwrap().info.carry.is_none());
        }
    }

    #[test]
    fn the_beach_shouts_only_while_he_is_there() {
        let mut g = day(1);
        let (at, pier) = (offshore(&g), g.island.spot("ponton").at);
        let shouts = |g: &mut Game| g.drain().iter().filter(|(_, e)| matches!(e, Event::Shout { .. })).count();
        g.stage_egg(Egg::Shark, shark::RISE, 0, at);
        g.drain();
        swim(&mut g, &[(0, at)], shark::SEEN + 4.0);
        assert_eq!(shouts(&mut g), 2, "l'alarme, puis le maire");
        g.stage_egg(Egg::Shark, shark::RISE, 0, at);
        swim(&mut g, &[(0, at)], shark::SEEN - 1.0);
        swim(&mut g, &[(0, pier - Vec3::Z * 20.0)], 8.0);
        assert_eq!(shouts(&mut g), 0, "il est déjà sorti de l'eau");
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
        g.step();
        g.leave(2);
        let sea = offshore(&g);
        assert!(swim(&mut g, &[(0, sea)], 10.0).is_empty(), "il recommence aussitôt avec quelqu'un d'autre");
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
