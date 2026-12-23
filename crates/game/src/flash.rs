//! Les défis éclairs que lance le crieur, à peine le temps de souffler entre deux : tout le monde lâche tout et court.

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
        /// Une pelle chacun, et un seul coffre.
        Treasure,
        /// Quatre tours de circuit, contre les villageois.
        GrandPrix,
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
            FlashKind::Treasure => "Chasse au trésor",
            FlashKind::GrandPrix => "Grand Prix de la ferme",
        }
    }
    /// De quoi se préparer pendant le compte à rebours.
    pub fn advice(self) -> &'static str {
        match self {
            FlashKind::Quiz => "Une question, une seule. Le plus rapide gagne.",
            FlashKind::Bring => "Il va falloir lui rapporter quelque chose.",
            FlashKind::GoldHen => "Elle court vite. Échauffez-vous.",
            FlashKind::Dash => "Une course. Reste à savoir jusqu'où.",
            FlashKind::Lights => "Tout le monde sera emmené sur la ligne de départ.",
            FlashKind::High => "Repérez un toit, un arbre, une poule.",
            FlashKind::Stage => "Rapprochez-vous de l'estrade…",
            FlashKind::Tomato => "Rendez-vous autour de la fontaine.",
            FlashKind::Snow => "Tout le monde sera emmené au col. Couvrez-vous.",
            FlashKind::Fishing => "Tout le monde sera emmené au ponton, canne en main.",
            FlashKind::Treasure => "Tout le monde sera emmené sur place, pelle en main.",
            FlashKind::GrandPrix => "Tout le monde sera emmené sur la grille de départ. Échauffez le pouce.",
        }
    }
    fn seconds(self) -> f32 {
        match self {
            FlashKind::Quiz => 16.0,
            FlashKind::Bring | FlashKind::Dash | FlashKind::GoldHen => 50.0,
            FlashKind::High | FlashKind::Stage => 40.0,
            FlashKind::Fishing => 80.0,
            FlashKind::Treasure => 60.0,
            FlashKind::GrandPrix => 130.0,
            _ => 45.0,
        }
    }
    /// Les points de cette épreuve se comptent-ils en touches ?
    fn hits(self) -> bool {
        matches!(self, FlashKind::Tomato | FlashKind::Snow)
    }
}

/// Pour les vérifications dans le vrai jeu : l'épreuve à annoncer sans attendre.
pub static REHEARSAL: Mutex<Option<FlashKind>> = Mutex::new(None);

/// Secondes de préavis avant chaque défi.
pub const NOTICE: f32 = 10.0;

/// Un défi annoncé : lequel, et à quel `tick` de l'hôte il commence.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Herald {
    pub kind: FlashKind,
    pub at: u32,
}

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
    /// Ce que l'on a prêté pour l'occasion, et qu'il faudra rendre.
    lent: Vec<BodyId>,
    /// Le Grand Prix : le classement du moment, villageois compris, et ceux qui sont arrivés.
    pub(crate) order: Vec<BodyId>,
    pub(crate) finish: Vec<BodyId>,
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
    /// Le Grand Prix, du premier au dernier : les villageois courent aussi.
    pub order: Vec<BodyId>,
}

/// Le couloir de « un, deux, trois, soleil » : du port vers la place.
const LANE: (f32, f32, f32, f32) = (1.4, 33.0, 0.0, 9.5);

impl Game {
    /// Reste-t-il un défi qui aurait le temps de finir avant la remise des prix ?
    pub(crate) fn time_for_flash(&self) -> bool {
        FlashKind::ALL.iter().any(|k| self.time_for(*k))
    }

    /// Une journée sans fin a toujours le temps.
    fn time_for(&self, kind: FlashKind) -> bool {
        let Stage::Day { minutes } = self.stage else { return false };
        let left = (EVENING - self.phase) / (EVENING - MORNING) * f32::from(minutes) * 60.0;
        minutes == 0 || left > NOTICE + kind.seconds() + 3.0
    }

    /// Prévient tout le monde : le temps de poser ce que l'on fait, et de venir.
    fn warn(&mut self, kind: FlashKind) {
        self.herald = Some((kind, self.now + NOTICE));
        self.say(Who::Basile.body(), format!("OYEZ, OYEZ ! Dans dix secondes… {}", kind.title()));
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
            order: f.order.clone(),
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
        self.cut_eggs();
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
            lent: vec![],
            order: vec![],
            finish: vec![],
        };
        let ids = self.around();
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
                let goals = [
                    ("ponton", "au bout du ponton"),
                    ("enclos", "à l'enclos des moutons"),
                    ("cloche", "au pied du beffroi"),
                    ("parc", "au parc de jeux"),
                    ("terrain", "au centre du terrain de ballon"),
                    ("puits", "au puits"),
                    ("clairiere", "dans la clairière aux champignons"),
                    ("potager", "au potager de Rosalie"),
                ];
                // Pas là où quelqu'un se tient déjà : la course serait finie avant d'avoir commencé.
                let clear = |name: &str| {
                    let s = self.island.spot(name).at;
                    self.players.iter().all(|p| !p.info.online || flat(p.at - s).length() > 20.0)
                };
                let far: Vec<_> = goals.iter().copied().filter(|g| clear(g.0)).collect();
                let (name, text) = *self.dice.pick(if far.is_empty() { &goals } else { &far });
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
                "Tout le monde au col ! Une touche, un point.".into()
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
            FlashKind::Treasure => {
                let middle = self.bury_prize();
                f.target = Some(middle);
                let many = ids.len().max(1) as f32;
                for (k, id) in ids.into_iter().enumerate() {
                    // En rond, chacun à la même distance du milieu, et tourné vers lui.
                    let a = k as f32 / many * std::f32::consts::TAU;
                    let at = place(self, middle.x + a.sin() * 7.0, middle.z + a.cos() * 7.0);
                    self.let_go(id);
                    self.teleport(id, at, a + std::f32::consts::PI);
                    let spade = self.spawn_fleeting(Item::Shovel, at, 0.0);
                    self.take(id, spade);
                    f.lent.push(spade);
                }
                "Creusez ! Froid, tiède, chaud, brûlant : fiez-vous à la pelle.".into()
            }
            FlashKind::GrandPrix => {
                f.lent = self.line_up(&ids);
                "Quatre tours. Au vert, on écrase tout : la pédale, et les politesses.".into()
            }
        };
        self.say(Who::Basile.body(), format!("C'est parti ! {}", kind.title()));
        self.last_flash = Some(kind);
        self.flash = Some(f);
    }

    /// Au hasard, mais chaque défi passe une fois avant qu'un autre ne revienne.
    pub(crate) fn pick_flash(&mut self) -> Option<FlashKind> {
        let alone = self.around().len() < 2;
        let fits = |k: &FlashKind| !(alone && *k == FlashKind::Stage) && self.time_for(*k);
        // Ni deux fois de suite le même, quand un tour finit et qu'un autre commence.
        let fresh = |k: &FlashKind| fits(k) && Some(*k) != self.last_flash;
        let mut good: Vec<_> = self.bag.iter().copied().filter(fresh).collect();
        if good.is_empty() {
            good = FlashKind::ALL.iter().copied().filter(fresh).collect();
            self.bag = FlashKind::ALL.to_vec();
        }
        let kind = (!good.is_empty()).then(|| *self.dice.pick(&good))?;
        self.bag.retain(|k| *k != kind);
        Some(kind)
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

    /// Franchi la ligne, rapporté l'objet, attrapé la poule, trouvé le coffre : l'ordre d'arrivée fait le score.
    pub(crate) fn arrive(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(f) = &mut self.flash else { return };
        if f.done.contains(&id) {
            return;
        }
        f.done.push(id);
        let place = f.done.len() as u32;
        // Le premier arrivé presse les autres. Un tour de circuit de retard, cela se rattrape encore.
        f.until = f.until.min(now + if f.kind == FlashKind::GrandPrix { 22.0 } else { 12.0 });
        if let Some(p) = self.player_mut(id) {
            p.flash = 101 - place;
        }
    }

    pub(crate) fn run_flash(&mut self) {
        let now = self.now;
        if !self.scoring() {
            self.drop_flash();
            return;
        }
        if let Some(kind) = REHEARSAL.lock().ok().and_then(|mut r| r.take()) {
            self.end_flash();
            self.warn(kind);
        }
        let Some(kind) = self.flash.as_ref().map(|f| f.kind) else {
            if let Some((kind, _)) = self.herald.filter(|h| now >= h.1) {
                self.herald = None;
                self.begin_flash(kind);
            } else if self.herald.is_none()
                && now > self.next_flash
                && !self.calm
                && !self.on_stage()
                && !self.around().is_empty()
                && let Some(kind) = self.pick_flash()
            {
                self.warn(kind);
            }
            return;
        };
        let ids = self.around();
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
            FlashKind::Treasure if !self.chests.iter().any(|c| c.prize) => {
                // Un seul coffre : trouvé, c'est fini.
                if let Some(f) = &mut self.flash {
                    f.until = now;
                }
            }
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
        // Celui qui débarque en pleine course ne la fait pas durer.
        let awaited = |i: &&PlayerId| kind != FlashKind::GrandPrix || self.player(**i).is_some_and(|p| p.course.entered);
        let over = self.flash.as_ref().is_some_and(|f| {
            now >= f.until
                || (!kind.hits()
                    && !matches!(kind, FlashKind::High | FlashKind::Stage)
                    && !ids.is_empty()
                    && ids.iter().filter(awaited).all(|i| f.done.contains(i)))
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

    /// Prêté pour le défi en cours : cela ne se range ni ne se mise.
    pub(crate) fn lent(&self, prop: BodyId) -> bool {
        self.flash.as_ref().is_some_and(|f| f.lent.contains(&prop))
    }

    /// Arrête le défi en cours, ou son annonce, et reprend ce qui avait été prêté pour l'occasion.
    pub(crate) fn drop_flash(&mut self) -> Option<Flash> {
        self.herald = None;
        let mut f = self.flash.take()?;
        let golden = self.props.iter().filter(|p| p.item == Item::GoldHen).map(|p| p.id);
        for id in golden.chain(f.lent.drain(..)).collect::<Vec<_>>() {
            self.vanish(id, 0.0);
        }
        self.chests.retain(|c| !c.prize);
        self.park();
        Some(f)
    }

    fn end_flash(&mut self) {
        let Some(f) = self.drop_flash() else { return };
        self.next_flash = self.now + 30.0 + self.dice.next() * 15.0;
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
        // Au Grand Prix, l'ordre d'arrivée fait foi, au mètre près.
        let place = |id: PlayerId| f.order.iter().position(|b| *b == id as BodyId).unwrap_or(usize::MAX);
        ranking.sort_by_key(|r| (place(r.0), std::cmp::Reverse(r.1)));
        let several = self.online().len() > 1;
        for (k, (id, _)) in ranking.iter().enumerate() {
            // Un villageois arrivé devant prend la place, et les points avec.
            let k = k + Game::outdone(&f, *id);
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
        let winner = f.order.first().filter(|b| **b >= FOLK).and_then(|b| Who::from_u8((b - FOLK) as u8));
        let text = match (winner, ranking.first().and_then(|r| self.player(r.0))) {
            (Some(who), _) => format!("{} l'emporte ! Les enfants, c'est la honte.", who.name()),
            (_, None) => "Personne ! Le crieur est très déçu.".to_string(),
            (_, Some(p)) => format!("{} l'emporte !", p.info.name),
        };
        self.say(Who::Basile.body(), text.clone());
        let ranking = ranking.into_iter().map(|(id, raw)| (id, self.shown(f.kind, raw))).collect();
        self.tell(To::All, Event::FlashOver { kind: f.kind, ranking, order: f.order, text });
    }
}
