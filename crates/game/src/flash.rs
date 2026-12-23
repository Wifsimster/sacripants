//! Les défis éclairs que lance le crieur, toutes les minutes et demie : tout le monde lâche tout et court.

use std::sync::Mutex;

use world::glam::{Vec3, vec2, vec3};
use world::phys::TALL;

use crate::folk::Who;
use crate::play::{EVENING, Game, MORNING, flat};
use crate::quiz::Topic;
use crate::*;

numbered! {
    pub enum FlashKind {
        /// La même question pour tous, au plus rapide.
        Quiz,
        /// Rapporter quelque chose au crieur.
        Bring,
        /// Attraper la poule dorée.
        GoldHen,
        /// Être le premier quelque part.
        Dash,
        /// Un, deux, trois, soleil.
        Lights,
        /// Grimper le plus haut possible.
        High,
        /// Rester sur l'estrade.
        Stage,
        Tomato,
        Snow,
        /// Le plus gros poisson.
        Fishing,
    }
}

impl FlashKind {
    pub fn title(self) -> &'static str {
        match self {
            FlashKind::Quiz => "Question pour un sacripant",
            FlashKind::Bring => "Le crieur a besoin de vous",
            FlashKind::GoldHen => "La poule dorée",
            FlashKind::Dash => "Premier arrivé",
            FlashKind::Lights => "Un, deux, trois, soleil !",
            FlashKind::High => "Le plus haut perché",
            FlashKind::Stage => "Roi de l'estrade",
            FlashKind::Tomato => "Bataille de tomates",
            FlashKind::Snow => "Bataille de neige",
            FlashKind::Fishing => "Concours de pêche",
        }
    }
    fn seconds(self) -> f32 {
        match self {
            FlashKind::Quiz => 16.0,
            FlashKind::Bring | FlashKind::Dash | FlashKind::GoldHen => 50.0,
            FlashKind::High | FlashKind::Stage => 40.0,
            FlashKind::Fishing => 80.0,
            _ => 45.0,
        }
    }
    /// Les points de cette épreuve se comptent-ils en touches ?
    fn hits(self) -> bool {
        matches!(self, FlashKind::Tomato | FlashKind::Snow)
    }
}

/// Pour les vérifications dans le vrai jeu : l'épreuve à lancer sans attendre.
pub static REHEARSAL: Mutex<Option<FlashKind>> = Mutex::new(None);

pub struct Flash {
    pub kind: FlashKind,
    pub(crate) since: f32,
    pub(crate) until: f32,
    start: u32,
    text: String,
    pub(crate) target: Option<Vec3>,
    pub(crate) item: Option<Item>,
    red: bool,
    /// Prochain changement de couleur, et le dernier.
    turn: f32,
    turned: f32,
    done: Vec<PlayerId>,
}

/// Ce que tout le monde voit du défi en cours.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct FlashInfo {
    pub kind: FlashKind,
    pub title: String,
    pub text: String,
    /// En `tick` de l'hôte.
    pub start: u32,
    pub until: u32,
    pub target: Option<[f32; 3]>,
    /// Soleil : plus personne ne bouge.
    pub red: bool,
    pub scores: Vec<(PlayerId, u32)>,
}

/// Le couloir de « un, deux, trois, soleil » : du port vers la place.
const LANE: (f32, f32, f32, f32) = (1.4, 33.0, 0.0, 9.5);

impl Game {
    /// Un défi a-t-il le temps de finir avant la remise des prix ? Une journée sans fin a toujours le temps.
    pub(crate) fn time_for_flash(&self) -> bool {
        let Stage::Day { minutes } = self.stage else { return false };
        let left = (EVENING - self.phase) / (EVENING - MORNING) * f32::from(minutes) * 60.0;
        let longest = FlashKind::ALL.iter().map(|k| k.seconds()).fold(0.0, f32::max);
        minutes == 0 || left > longest + 3.0
    }

    pub(crate) fn flash_info(&self, f: &Flash) -> FlashInfo {
        let mut scores: Vec<_> = self.players.iter().filter(|p| p.info.online).map(|p| (p.info.id, self.shown(f.kind, p.flash))).collect();
        scores.sort_by_key(|s| std::cmp::Reverse(s.1));
        FlashInfo {
            kind: f.kind,
            title: f.kind.title().into(),
            text: f.text.clone(),
            start: f.start,
            until: f.start + ((f.until - f.since) / STEP) as u32,
            target: f.target.map(|t| t.to_array()),
            red: f.red,
            scores,
        }
    }

    /// Le compte tel qu'on l'affiche : des secondes ou des décimètres entiers, pour ne pas inonder le réseau.
    fn shown(&self, kind: FlashKind, raw: u32) -> u32 {
        match kind {
            FlashKind::Stage => raw / 40,
            FlashKind::High => raw / 10,
            _ => raw,
        }
    }

    pub fn begin_flash(&mut self, kind: FlashKind) {
        let now = self.now;
        for p in &mut self.players {
            p.flash = 0;
        }
        let place = |g: &Self, x: f32, z: f32| g.on_ground(x, z);
        let mut f = Flash {
            kind,
            since: now,
            until: now + kind.seconds(),
            start: self.tick,
            text: String::new(),
            target: None,
            item: None,
            red: false,
            turn: now + 4.0,
            turned: now,
            done: vec![],
        };
        let ids = self.online();
        f.text = match kind {
            FlashKind::Quiz => {
                let r = self.draw_riddle(1);
                for id in ids {
                    self.pose(id, Topic::Flash, kind.title(), &r, kind.seconds());
                }
                "La même question pour tout le monde. Le plus rapide gagne !".into()
            }
            FlashKind::Bring => {
                let item = *self.dice.pick(&[Item::Hen, Item::Fish, Item::Pumpkin, Item::Bucket, Item::Carrot, Item::Crate]);
                f.item = Some(item);
                let at = self.folk[Who::Basile as usize].walker.at;
                f.target = Some(at);
                let what = match item {
                    Item::Hen => "une poule",
                    Item::Fish => "un poisson",
                    Item::Pumpkin => "une citrouille",
                    Item::Bucket => "un seau",
                    Item::Carrot => "une carotte",
                    _ => "une caisse",
                };
                format!("« Il me faut {what}. Tout de suite. Ne posez pas de questions. »")
            }
            FlashKind::GoldHen => {
                let (x, z) = *self.dice.pick(&[(8.0, 20.0), (-24.0, 12.0), (28.0, -10.0), (-6.0, -26.0)]);
                let at = place(self, x, z);
                self.spawn_fleeting(Item::GoldHen, at, 0.0);
                "Une poule dorée court autour de la place. Attrapez-la !".into()
            }
            FlashKind::Dash => {
                let (name, text) = *self.dice.pick(&[
                    ("ponton", "au bout du ponton"),
                    ("enclos", "à l'enclos des moutons"),
                    ("cloche", "au pied du beffroi"),
                    ("parc", "au parc de jeux"),
                    ("terrain", "au centre du terrain de ballon"),
                    ("puits", "au puits"),
                    ("clairiere", "dans la clairière aux champignons"),
                    ("potager", "au potager de Rosalie"),
                ]);
                let s = self.island.spot(name).at;
                let at = if name == "ponton" { s } else { place(self, s.x, s.z) };
                f.target = Some(at);
                format!("Rendez-vous {text}. Les derniers feront la vaisselle.")
            }
            FlashKind::Lights => {
                f.target = Some(place(self, LANE.2, LANE.3));
                for (k, id) in ids.into_iter().enumerate() {
                    let at = place(self, LANE.0 + (k as f32 - 3.5) * 0.9, LANE.1);
                    self.teleport(id, at, std::f32::consts::PI);
                }
                "Avancez jusqu'à la fontaine. Au soleil, plus un cil ne bouge !".into()
            }
            FlashKind::High => "Un toit, un arbre, une poule… Finissez le plus haut possible au-dessus du sol !".into(),
            FlashKind::Stage => {
                f.target = Some(self.island.spot("estrade").at);
                "Montez sur l'estrade, et restez-y. Tous les coups d'épaule sont permis.".into()
            }
            FlashKind::Tomato => {
                for k in 0..10 {
                    let a = k as f32 * 0.628;
                    let at = place(self, a.sin() * 8.5, a.cos() * 8.5);
                    self.spawn_fleeting(Item::Tomato, at + Vec3::Y * 0.4, a);
                }
                f.target = Some(place(self, 0.0, 8.5));
                "Des tomates bien mûres autour de la fontaine. Visez juste !".into()
            }
            FlashKind::Snow => {
                let col = self.island.spot("col").at;
                let forts = [self.island.spot("fortA"), self.island.spot("fortB")];
                for (k, id) in ids.into_iter().enumerate() {
                    let fort = forts[k % 2];
                    let p = fort.local(((k / 2) as f32 - 1.5) * 1.1, 0.0, -0.6);
                    let at = place(self, p.x, p.z);
                    self.let_go(id);
                    self.teleport(id, at, fort.yaw);
                    if let Some(p) = self.player_mut(id) {
                        p.info.snow = 5;
                    }
                }
                for (k, who) in [Who::Lulu, Who::Pims].into_iter().enumerate() {
                    let p = forts[1 - k].local(2.2, 0.0, 5.5);
                    let at = place(self, p.x, p.z);
                    self.bring(who, at, forts[1 - k].yaw + std::f32::consts::PI);
                }
                f.target = Some(col);
                "Tout le monde au col ! Une touche, un point. Clic droit pour lancer.".into()
            }
            FlashKind::Fishing => {
                let pier = self.island.spot("ponton").at;
                for (k, id) in ids.into_iter().enumerate() {
                    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                    self.let_go(id);
                    // Entre les caisses et les poteaux.
                    let back = [0.0, 2.5, 5.0, 10.0][k / 2 % 4];
                    self.teleport(id, pier + vec3(side * 0.8, 0.1, -back), side * std::f32::consts::FRAC_PI_2);
                    self.rod(id, true);
                }
                f.target = Some(pier);
                "Toutes les lignes à l'eau ! Le plus gros poisson l'emporte.".into()
            }
        };
        self.say(Who::Basile.body(), format!("OYEZ, OYEZ ! {}", kind.title()));
        self.last_flash = Some(kind);
        self.flash = Some(f);
    }

    pub(crate) fn pick_flash(&mut self) -> FlashKind {
        let alone = self.online().len() < 2;
        let good: Vec<_> =
            FlashKind::ALL.iter().copied().filter(|k| Some(*k) != self.last_flash && !(alone && *k == FlashKind::Stage)).collect();
        *self.dice.pick(&good)
    }

    /// Une touche de tomate ou de boule de neige.
    pub(crate) fn flash_hit(&mut self, by: PlayerId, kind: FlashKind) {
        if self.flash.as_ref().is_some_and(|f| f.kind == kind)
            && let Some(p) = self.player_mut(by)
        {
            p.flash += 1;
        }
    }

    pub(crate) fn flash_answer(&mut self, id: PlayerId, right: bool, until: f32) {
        let left = (until - self.now).max(0.0);
        let Some(f) = &mut self.flash else { return };
        f.done.push(id);
        if right && let Some(p) = self.player_mut(id) {
            p.flash = 100 + (left * 10.0) as u32;
        }
    }

    /// Franchi la ligne, rapporté l'objet, attrapé la poule : l'ordre d'arrivée fait le score.
    fn arrive(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(f) = &mut self.flash else { return };
        if f.done.contains(&id) {
            return;
        }
        f.done.push(id);
        let place = f.done.len() as u32;
        // Le premier arrivé presse les autres.
        f.until = f.until.min(now + 12.0);
        if let Some(p) = self.player_mut(id) {
            p.flash = 101 - place;
        }
    }

    pub(crate) fn run_flash(&mut self) {
        let now = self.now;
        if !self.scoring() {
            self.flash = None;
            return;
        }
        if let Some(kind) = REHEARSAL.lock().ok().and_then(|mut r| r.take()) {
            self.end_flash();
            self.begin_flash(kind);
        }
        let Some(kind) = self.flash.as_ref().map(|f| f.kind) else {
            if now > self.next_flash && !self.players.is_empty() && self.time_for_flash() {
                let kind = self.pick_flash();
                self.begin_flash(kind);
            }
            return;
        };
        let ids = self.online();
        match kind {
            FlashKind::Dash => {
                let target = self.flash.as_ref().and_then(|f| f.target).unwrap_or_default();
                for id in ids.iter().copied() {
                    if self.player(id).is_some_and(|p| p.at.distance(target) < 4.0) {
                        self.arrive(id);
                    }
                }
            }
            FlashKind::Bring => {
                let at = self.folk[Who::Basile as usize].walker.at;
                let item = self.flash.as_ref().and_then(|f| f.item);
                if let Some(f) = &mut self.flash
                    && f.target.is_none_or(|t| t.distance(at) > 1.0)
                {
                    f.target = Some(at);
                }
                for id in ids.iter().copied() {
                    let Some(p) = self.player(id).filter(|p| p.at.distance(at) < 4.0) else { continue };
                    let asked = |p: &crate::props::Prop| Some(p.item) == item && !p.fish.is_some_and(Fish::junk);
                    let Some(prop) = p.info.hold.filter(|h| self.prop(*h).is_some_and(asked)) else { continue };
                    self.vanish(prop, 25.0);
                    self.say(Who::Basile.body(), "Parfait ! Ne me demande pas pourquoi.");
                    self.arrive(id);
                }
            }
            FlashKind::GoldHen => {
                let held = self.props.iter().find(|p| p.item == Item::GoldHen && p.there()).and_then(|p| p.holder);
                if let Some(id) = held {
                    self.arrive(id);
                    if let Some(f) = &mut self.flash {
                        f.until = now;
                    }
                }
            }
            FlashKind::Lights => self.lights(&ids),
            FlashKind::High => {
                for id in ids.iter().copied() {
                    let Some(p) = self.player(id) else { continue };
                    let up = p.at.y - self.island.ground(p.at.x, p.at.z).max(0.0);
                    let best = p.flash.max((up.clamp(0.0, 90.0) * 100.0) as u32);
                    if let Some(p) = self.player_mut(id).filter(|p| p.info.by.is_none()) {
                        p.flash = best;
                    }
                }
            }
            FlashKind::Stage => {
                let stage = self.island.spot("estrade");
                for p in self.players.iter_mut().filter(|p| p.info.online && p.info.by.is_none()) {
                    let gap = p.at - stage.at;
                    let (x, z) = (gap.x * stage.yaw.cos() - gap.z * stage.yaw.sin(), gap.x * stage.yaw.sin() + gap.z * stage.yaw.cos());
                    if x.abs() < 5.1 && z.abs() < 2.7 && gap.y > -0.15 && gap.y < TALL {
                        p.flash += 1;
                    }
                }
            }
            _ => {}
        }
        let over = self.flash.as_ref().is_some_and(|f| {
            now >= f.until
                || (!kind.hits()
                    && !matches!(kind, FlashKind::High | FlashKind::Stage)
                    && !ids.is_empty()
                    && ids.iter().all(|i| f.done.contains(i)))
        });
        if over {
            self.end_flash();
        }
    }

    fn lights(&mut self, ids: &[PlayerId]) {
        let now = self.now;
        let red_for = 1.8 + self.dice.next() * 1.4;
        let green_for = 1.6 + self.dice.next() * 2.6;
        let Some(f) = &mut self.flash else { return };
        if now > f.turn {
            f.red = !f.red;
            f.turned = now;
            f.turn = now + if f.red { red_for } else { green_for };
        }
        // Un petit délai de grâce, pour freiner et pour le réseau.
        let watch = f.red && now - f.turned > 0.45;
        let (target, done) = (f.target.unwrap_or_default(), f.done.clone());
        for (k, id) in ids.iter().copied().enumerate() {
            if done.contains(&id) {
                continue;
            }
            let Some(p) = self.player(id) else { continue };
            if flat(p.at).distance(flat(target)) < 3.2 {
                self.arrive(id);
            } else if watch && flat(p.vel).length() > 0.9 && now > p.mute && flat(p.at).distance(vec2(LANE.0, LANE.1)) > 2.5 {
                let at = self.on_ground(LANE.0 + (k as f32 - 3.5) * 0.9, LANE.1);
                self.teleport(id, at, std::f32::consts::PI);
                self.tell(To::One(id), Event::Notice("Vu ! On recommence du début.".into()));
            }
        }
    }

    fn end_flash(&mut self) {
        let Some(f) = self.flash.take() else { return };
        self.next_flash = self.now + 72.0 + self.dice.next() * 18.0;
        let golden: Vec<_> = self.props.iter().filter(|p| p.item == Item::GoldHen).map(|p| p.id).collect();
        for id in golden {
            self.vanish(id, 0.0);
        }
        if f.kind == FlashKind::Quiz {
            // Les retardataires apprennent la réponse.
            for p in &mut self.players {
                if p.question.as_ref().is_some_and(|q| q.topic == Topic::Flash) {
                    p.question.as_mut().expect("vérifié").until = 0.0;
                }
            }
        }
        // Être simplement debout par terre n'est pas être haut perché.
        let least = if f.kind == FlashKind::High { 250 } else { 1 };
        let mut ranking: Vec<(PlayerId, u32)> =
            self.players.iter().filter(|p| p.info.online && p.flash >= least).map(|p| (p.info.id, p.flash)).collect();
        ranking.sort_by_key(|r| std::cmp::Reverse(r.1));
        let several = self.online().len() > 1;
        for (k, (id, _)) in ranking.iter().enumerate() {
            let points = match k {
                0 => 150,
                1 => 100,
                2 => 60,
                _ => 20,
            };
            if k == 0
                && several
                && let Some(p) = self.player_mut(*id)
            {
                p.tally.flashes += 1;
            }
            self.reward(*id, points, f.kind.title());
        }
        let text = match ranking.first().and_then(|r| self.player(r.0)) {
            None => "Personne ! Le crieur est très déçu.".to_string(),
            Some(p) => format!("{} l'emporte !", p.info.name),
        };
        self.say(Who::Basile.body(), text.clone());
        let ranking = ranking.into_iter().map(|(id, raw)| (id, self.shown(f.kind, raw))).collect();
        self.tell(To::All, Event::FlashOver { ranking, text });
    }
}
