//! Le Bouton d'Or : la roulette, les machines à sous, et la maison qui les tient.
//!
//! Tout se décide ici, chez l'hôte : qui a misé quoi, où s'arrête la bille, ce que donnent les rouleaux. On n'y joue que
//! des boutons dorés et des objets, jamais des points : une bêtise vaudra toujours mieux qu'un coup de chance.

use std::sync::Mutex;

use world::glam::{Vec3, vec3};

use crate::folk::Who;
use crate::play::Game;
use crate::prizes::Tier;
use crate::*;

/// Ce que contient une bourse, au plus.
pub const PURSE: u16 = 999;
/// Boutons sur une même case, et mises par personne et par tour.
pub const CHIPS: u8 = 10;
pub const BETS: usize = 6;
/// La cagnotte des machines : ce qu'elle vaut au départ, et ce qu'elle ne dépasse pas.
pub const POT: u16 = 40;
const FULL: u16 = 500;

/// Des dés pipés, pour les essais seulement et jusqu'au lendemain : des boutons pour chacun, le numéro qui sort, et la ligne
/// des machines.
pub static RIGGED: Mutex<Option<(u16, u8, u8)>> = Mutex::new(None);

/// Ce que l'on met en jeu.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stake {
    Buttons(u8),
    Thing(Make),
}

impl Stake {
    /// Sa valeur, en boutons.
    pub fn worth(self) -> u16 {
        match self {
            Stake::Buttons(n) => n.into(),
            Stake::Thing(m) => m.worth(),
        }
    }
    /// Ce que l'on touche si elle rapporte `times` fois : des boutons ; ou l'objet que l'on retrouve, et un lot qui vaut au
    /// plus ce que l'on a gagné. Trop peu pour un lot : la différence en boutons.
    pub fn wins(self, times: u16) -> (u16, Option<Tier>) {
        match self {
            Stake::Buttons(n) => (times.saturating_mul(n.into()), None),
            Stake::Thing(m) => {
                let more = m.worth().saturating_mul(times.saturating_sub(1));
                Tier::of(more).map_or((more, None), |t| (0, Some(t)))
            }
        }
    }
}

/// D'où sort la mise.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Wager {
    Buttons(u8),
    /// Une case de la besace, et ce que l'on y a vu.
    Bag(u8, Make),
    /// Ce que l'on tient.
    Hand,
}

// ---------------------------------------------------------------- la roulette

/// Les numéros dans l'ordre du cylindre.
pub const WHEEL: [u8; 37] = [
    0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20, 14, 31, 9, 22, 18, 29, 7, 28, 12, 35, 3,
    26,
];

pub fn red(n: u8) -> bool {
    matches!(n, 1 | 3 | 5 | 7 | 9 | 12 | 14 | 16 | 18 | 19 | 21 | 23 | 25 | 27 | 30 | 32 | 34 | 36)
}

/// Une case du tapis.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum On {
    Red,
    Black,
    Even,
    Odd,
    Low,
    High,
    /// De 0 à 2.
    Dozen(u8),
    Number(u8),
}

impl On {
    pub fn real(self) -> bool {
        match self {
            On::Dozen(k) => k < 3,
            On::Number(n) => n < 37,
            _ => true,
        }
    }
    /// Le zéro ne fait gagner que lui-même.
    pub fn wins(self, n: u8) -> bool {
        match self {
            On::Number(k) => k == n,
            _ if n == 0 => false,
            On::Red => red(n),
            On::Black => !red(n),
            On::Even => n.is_multiple_of(2),
            On::Odd => !n.is_multiple_of(2),
            On::Low => n < 19,
            On::High => n > 18,
            On::Dozen(k) => (n - 1) / 12 == k,
        }
    }
    /// Combien de fois la mise on récupère, la mise comprise.
    pub fn pays(self) -> u16 {
        match self {
            On::Number(_) => 36,
            On::Dozen(_) => 3,
            _ => 2,
        }
    }
    pub fn name(self) -> String {
        match self {
            On::Red => "Rouge".into(),
            On::Black => "Noir".into(),
            On::Even => "Pair".into(),
            On::Odd => "Impair".into(),
            On::Low => "Manque, de 1 à 18".into(),
            On::High => "Passe, de 19 à 36".into(),
            On::Dozen(k) => format!("{} douzaine", ["Première", "Deuxième", "Troisième"][k as usize % 3]),
            On::Number(n) => format!("Le {n}"),
        }
    }
}

/// Le numéro sorti, comme on l'annonce.
pub fn call(n: u8) -> String {
    if n == 0 {
        return "Zéro ! La maison remercie ces messieurs-dames.".into();
    }
    let word = |yes: On, a: &'static str, b: &'static str| if yes.wins(n) { a } else { b };
    format!("Le {n} ! {}, {} et {}.", word(On::Red, "Rouge", "Noir"), word(On::Even, "pair", "impair"), word(On::Low, "manque", "passe"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bet {
    pub by: PlayerId,
    pub on: On,
    pub stake: Stake,
}

/// Où en est la roulette. Les instants sont des `tick` de l'hôte : la bille roule pareil chez tout le monde.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Idle,
    Open {
        until: u32,
    },
    Rolling {
        since: u32,
        n: u8,
    },
    Done {
        since: u32,
        n: u8,
    },
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Wheel {
    pub phase: Phase,
    pub bets: Vec<Bet>,
    /// Ceux qui n'attendent plus personne, un bit chacun.
    pub ready: u8,
    /// Les derniers numéros sortis, le plus frais devant.
    pub past: Vec<u8>,
}

impl Wheel {
    /// Le temps de miser, celui que met la bille à se décider, puis celui de compter les gains.
    pub const OPEN: f32 = 22.0;
    pub const ROLL: f32 = 8.0;
    pub const REST: f32 = 6.0;
    /// Combien de temps on regarde la bille arrêtée avant de pouvoir remiser.
    pub const GLOAT: f32 = 4.0;
    /// Combien de numéros on affiche.
    pub const PAST: usize = 10;

    pub(crate) fn sane(&self) -> bool {
        let n = match self.phase {
            Phase::Rolling { n, .. } | Phase::Done { n, .. } => n,
            _ => 0,
        };
        n < 37
            && self.past.len() <= Self::PAST
            && self.past.iter().all(|n| *n < 37)
            && self.bets.len() <= BETS * MAX_PLAYERS
            && self.bets.iter().all(|b| (b.by as usize) < MAX_PLAYERS && b.on.real() && b.stake.sane())
    }
}

impl Stake {
    pub(crate) fn sane(self) -> bool {
        match self {
            Stake::Buttons(n) => n <= CHIPS,
            Stake::Thing(m) => m.fish.is_none_or(Fish::sane),
        }
    }
}

// -------------------------------------------------------- les machines à sous

numbered! {
    pub enum Symbol {
        Tomato,
        Hen,
        Sheep,
        Hat,
        Button,
        Boot,
        Sardine,
        Crab,
        Chest,
        Tape,
        Cube,
        Rocket,
        Robot,
    }
}

impl Symbol {
    pub fn name(self) -> &'static str {
        match self {
            Symbol::Tomato => "tomates",
            Symbol::Hen => "poules",
            Symbol::Sheep => "moutons",
            Symbol::Hat => "chapeaux",
            Symbol::Button => "boutons d'or",
            Symbol::Boot => "bottes",
            Symbol::Sardine => "sardines",
            Symbol::Crab => "crabes",
            Symbol::Chest => "coffres",
            Symbol::Tape => "cassettes",
            Symbol::Cube => "cubes",
            Symbol::Rocket => "fusées",
            Symbol::Robot => "robots",
        }
    }
}

/// Un gain : ce symbole, tant de fois sur les trois rouleaux, rend tant de fois la mise. Zéro : la cagnotte.
pub struct Line {
    pub symbol: Symbol,
    pub count: u8,
    pub pays: u16,
}

const fn l(symbol: Symbol, count: u8, pays: u16) -> Line {
    Line { symbol, count, pays }
}

pub struct Machine {
    pub name: &'static str,
    pub motto: &'static str,
    /// Ce que demande le levier. Un objet s'y mise s'il vaut au moins cela.
    pub cost: u8,
    /// Le lot qui accompagne la cagnotte.
    pub prize: Tier,
    /// Les symboles d'un rouleau, et sur combien de ses seize crans. Les trois sont les mêmes.
    pub reel: [(Symbol, u8); 5],
    /// Du plus beau au plus modeste : seul le premier qui convient est payé.
    pub pays: &'static [Line],
}

/// Crans par rouleau.
pub const STOPS: u32 = 16;
/// Le temps que tournent les rouleaux, en secondes.
pub const SPIN: f32 = 2.8;

pub const MACHINES: [Machine; 3] = [
    Machine {
        name: "La Basse-Cour",
        motto: "Elle picore, mais elle rend souvent.",
        cost: 1,
        prize: Tier::Rare,
        reel: [(Symbol::Tomato, 5), (Symbol::Hen, 4), (Symbol::Sheep, 3), (Symbol::Hat, 2), (Symbol::Button, 2)],
        pays: &[
            l(Symbol::Button, 3, 0),
            l(Symbol::Hat, 3, 30),
            l(Symbol::Sheep, 3, 16),
            l(Symbol::Hen, 3, 8),
            l(Symbol::Tomato, 3, 4),
            l(Symbol::Button, 2, 3),
            l(Symbol::Tomato, 2, 1),
        ],
    },
    Machine {
        name: "Turbo 3000",
        motto: "La technologie de demain, telle qu'on l'imaginait hier.",
        cost: 2,
        prize: Tier::Fabulous,
        reel: [(Symbol::Tape, 4), (Symbol::Cube, 4), (Symbol::Rocket, 3), (Symbol::Robot, 3), (Symbol::Button, 2)],
        pays: &[
            l(Symbol::Button, 3, 0),
            l(Symbol::Robot, 3, 30),
            l(Symbol::Rocket, 3, 18),
            l(Symbol::Cube, 3, 9),
            l(Symbol::Tape, 3, 6),
            l(Symbol::Button, 2, 4),
            l(Symbol::Robot, 2, 1),
        ],
    },
    Machine {
        name: "Le Grand Large",
        motto: "Longtemps rien. Puis, d'un coup, le trésor.",
        cost: 3,
        prize: Tier::Legend,
        reel: [(Symbol::Boot, 5), (Symbol::Sardine, 4), (Symbol::Crab, 3), (Symbol::Chest, 2), (Symbol::Button, 2)],
        pays: &[
            l(Symbol::Button, 3, 0),
            l(Symbol::Chest, 3, 90),
            l(Symbol::Crab, 3, 20),
            l(Symbol::Sardine, 3, 10),
            l(Symbol::Chest, 2, 4),
            l(Symbol::Button, 2, 4),
        ],
    },
];

impl Machine {
    /// La ligne gagnante de ces trois symboles.
    pub fn line(&self, stops: [Symbol; 3]) -> Option<usize> {
        self.pays.iter().position(|l| stops.iter().filter(|s| **s == l.symbol).count() == l.count as usize)
    }
    /// Sur combien de tirages, en moyenne, cette ligne sort une fois.
    pub fn odds(&self, line: usize) -> f32 {
        let mut hits = 0;
        for a in self.reel {
            for b in self.reel {
                for c in self.reel {
                    if self.line([a.0, b.0, c.0]) == Some(line) {
                        hits += a.1 as u32 * b.1 as u32 * c.1 as u32;
                    }
                }
            }
        }
        STOPS.pow(3) as f32 / hits.max(1) as f32
    }
    /// La part des mises que la machine rend, avec la cagnotte à son plus bas et ce qu'elle y met à chaque tour.
    pub fn returns(&self) -> f32 {
        let lines = self.pays.iter().enumerate().map(|(k, l)| {
            let times = if l.pays == 0 { POT as f32 / self.cost as f32 } else { l.pays as f32 };
            times / self.odds(k)
        });
        lines.sum::<f32>() + 0.1
    }
}

// ------------------------------------------------------------------ la maison

/// Ce que des rouleaux qui tournent encore vont donner.
pub(crate) struct Due {
    when: f32,
    player: PlayerId,
    k: usize,
    stake: Stake,
    line: usize,
}

/// Ce que la maison garde pour elle.
#[derive(Default)]
pub(crate) struct House {
    /// Jusqu'à quand chaque machine est occupée.
    busy: [f32; 3],
    /// Les coups qu'elles viennent de prendre.
    shaken: [Vec<f32>; 3],
    due: Vec<Due>,
    /// Ce qui manque pour un bouton de plus dans la cagnotte, en dixièmes.
    feed: u16,
    hushed: bool,
    /// Ce que veulent les essais : voir `RIGGED`.
    rig: Option<(u8, u8)>,
    /// La boule à facettes allumée, par qui, et jusqu'à quand.
    pub(crate) disco: Option<(BodyId, PlayerId, f32)>,
}

impl Game {
    /// Des boutons dorés plein les poches, mais pas plus qu'elles n'en contiennent.
    pub(crate) fn gild(&mut self, id: PlayerId, n: u16) {
        let Some(p) = self.player_mut(id) else { return };
        let all = p.info.purse.saturating_add(n);
        p.info.purse = all.min(PURSE);
        if all > PURSE {
            self.tell(To::One(id), Event::Notice(format!("Vos poches débordent : {PURSE} boutons, pas un de plus.")));
        }
    }

    /// Ce que l'on propose de miser, si on l'a vraiment, et si c'est toujours là où on l'a vu : un double appui ne mise pas
    /// aussi l'objet qui vient de prendre la place du premier.
    fn offered(&self, id: PlayerId, wager: Wager) -> Option<Stake> {
        let info = &self.player(id)?.info;
        match wager {
            Wager::Buttons(n) => ((1..=CHIPS).contains(&n) && info.purse >= n.into()).then_some(Stake::Buttons(n)),
            Wager::Bag(k, make) => (info.bag.get(k as usize) == Some(&make)).then_some(Stake::Thing(make)),
            Wager::Hand => self.prop(info.hold?).map(|p| p.make()).filter(|m| m.stows()).map(Stake::Thing),
        }
    }

    /// Prend la mise à celui qui la pose.
    fn collect(&mut self, id: PlayerId, wager: Wager) -> Option<Stake> {
        let stake = self.offered(id, wager)?;
        let p = self.player_mut(id)?;
        match wager {
            Wager::Buttons(n) => p.info.purse -= u16::from(n),
            Wager::Bag(k, _) => drop(p.info.bag.remove(k as usize)),
            Wager::Hand => {
                let prop = p.info.hold?;
                if self.lent(prop) {
                    self.keep_off(id);
                    return None;
                }
                self.vanish(prop, 120.0);
            }
        }
        Some(stake)
    }

    fn give_back(&mut self, id: PlayerId, stake: Stake) {
        match stake {
            Stake::Buttons(n) => self.gild(id, n.into()),
            Stake::Thing(make) => self.give(id, make),
        }
    }

    /// Paie `times` fois la mise. Un objet revient avec un lot, d'autant plus beau qu'il valait cher et que c'était osé.
    fn pay(&mut self, id: PlayerId, stake: Stake, times: u16) {
        if let Stake::Thing(make) = stake {
            self.give(id, make);
        }
        let (coins, tier) = stake.wins(times);
        self.gild(id, coins);
        if let Some(tier) = tier {
            self.loot(id, tier);
        }
    }

    /// Miser ce que l'on a chipé sur la tête d'un notable.
    fn dodgy(&mut self, id: PlayerId, stake: Stake, at: Vec3) {
        if let Stake::Thing(Make { item: Item::TopHat | Item::Kepi, .. }) = stake {
            self.crime(id, Prank::StolenBet, at);
        }
    }

    pub(crate) fn bet(&mut self, id: PlayerId, on: On, wager: Wager) {
        let Some((at, reach)) = self.places.at(Place::Table, &self.island, 0) else { return };
        // La bille roule, ou chacun regarde encore où elle est tombée.
        let shut = match self.fix.wheel.phase {
            Phase::Rolling { .. } => true,
            Phase::Done { since, .. } => ((self.tick - since) as f32) * STEP < Wheel::GLOAT,
            _ => false,
        };
        if shut || !on.real() || !self.close(id, at, reach) {
            return;
        }
        // Les mises du tour d'avant, encore sur le tapis, ne comptent plus.
        let done = matches!(self.fix.wheel.phase, Phase::Done { .. });
        let bets: &[Bet] = if done { &[] } else { &self.fix.wheel.bets };
        // Des boutons sur une case où l'on en a déjà s'y ajoutent.
        let pile = bets.iter().position(|b| b.by == id && b.on == on && matches!(b.stake, Stake::Buttons(_)));
        let wager = match (wager, pile.map(|k| bets[k].stake)) {
            (Wager::Buttons(n), Some(Stake::Buttons(had))) => Wager::Buttons(n.min(CHIPS.saturating_sub(had))),
            _ => wager,
        };
        let pile = pile.filter(|_| matches!(wager, Wager::Buttons(_)));
        if pile.is_none() && bets.iter().filter(|b| b.by == id).count() >= BETS {
            self.tell(To::One(id), Event::Notice(format!("Pas plus de {BETS} mises à la fois : le tapis n'est pas à vous.")));
            return;
        }
        let Some(stake) = self.collect(id, wager) else { return };
        // Une vraie mise est posée : seulement alors, le résultat d'avant s'efface.
        if done {
            self.fix.wheel.bets.clear();
            self.fix.wheel.phase = Phase::Idle;
        }
        match pile {
            Some(k) => {
                if let (Stake::Buttons(had), Stake::Buttons(n)) = (self.fix.wheel.bets[k].stake, stake) {
                    self.fix.wheel.bets[k].stake = Stake::Buttons(had + n);
                }
            }
            None => self.fix.wheel.bets.push(Bet { by: id, on, stake }),
        }
        if self.fix.wheel.phase == Phase::Idle {
            (self.fix.wheel.ready, self.house.hushed) = (0, false);
            self.fix.wheel.phase = Phase::Open { until: self.tick + (Wheel::OPEN / STEP) as u32 };
            self.dealer("Faites vos jeux, sacripants ! Faites vos jeux !");
        }
        self.fix.wheel.ready &= !(1 << id);
    }

    /// La bille part, et l'on ne peut plus se raviser : c'est là que les audaces comptent.
    fn commit(&mut self) {
        let Some((at, _)) = self.places.at(Place::Table, &self.island, 0) else { return };
        let bets = self.fix.wheel.bets.clone();
        for b in &bets {
            self.dodgy(b.by, b.stake, at);
        }
        for id in 0..MAX_PLAYERS as PlayerId {
            let coins = bets.iter().filter(|b| b.by == id).map(|b| if let Stake::Buttons(n) = b.stake { u16::from(n) } else { 0 });
            if coins.sum::<u16>() >= 5 && self.player(id).is_some_and(|p| p.info.purse == 0) {
                self.crime(id, Prank::AllIn, at);
            }
        }
    }

    /// Reprend tout ce que l'on a posé, tant que les jeux ne sont pas faits.
    pub(crate) fn unbet(&mut self, id: PlayerId) {
        if !matches!(self.fix.wheel.phase, Phase::Open { .. }) {
            return;
        }
        let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.fix.wheel.bets).into_iter().partition(|b| b.by == id);
        self.fix.wheel.bets = others;
        for b in mine {
            self.give_back(id, b.stake);
        }
        if self.fix.wheel.bets.is_empty() {
            self.fix.wheel.phase = Phase::Idle;
        }
    }

    /// N'attend plus les autres. Quand personne n'attend plus personne, la bille part.
    pub(crate) fn hurry(&mut self, id: PlayerId) {
        if matches!(self.fix.wheel.phase, Phase::Open { .. }) && self.fix.wheel.bets.iter().any(|b| b.by == id) {
            self.fix.wheel.ready |= 1 << id;
        }
    }

    /// Ce que devient la mise de quelqu'un qui ne reviendra pas : elle reste à la maison.
    pub(crate) fn walk_out(&mut self, id: PlayerId) {
        self.fix.wheel.bets.retain(|b| b.by != id);
        self.fix.wheel.ready &= !(1 << id);
        self.house.due.retain(|d| d.player != id);
        if self.fix.wheel.bets.is_empty() && matches!(self.fix.wheel.phase, Phase::Open { .. }) {
            self.fix.wheel.phase = Phase::Idle;
        }
    }

    pub(crate) fn mind_casino(&mut self) {
        let (now, tick) = (self.now, self.tick);
        if let Some((gold, n, line)) = RIGGED.lock().ok().and_then(|mut r| r.take()) {
            self.house.rig = Some((n, line));
            (0..self.players.len()).for_each(|k| self.gild(self.players[k].info.id, gold));
        }
        let past = |since: u32, seconds: f32| tick.saturating_sub(since) as f32 * STEP >= seconds;
        match self.fix.wheel.phase {
            Phase::Idle => {}
            Phase::Open { until } => {
                let wheel = &self.fix.wheel;
                // Celui qui est parti n'a plus rien à dire.
                let waits = wheel.bets.iter().any(|b| wheel.ready & (1 << b.by) == 0 && self.player(b.by).is_some_and(|p| p.info.online));
                if tick >= until || !waits {
                    let n = self.dice.index(37) as u8;
                    let n = self.house.rig.map_or(n, |r| r.0 % 37);
                    self.fix.wheel.phase = Phase::Rolling { since: tick, n };
                    self.dealer("Rien ne va plus !");
                    self.commit();
                } else if !self.house.hushed && until - tick < (5.0 / STEP) as u32 {
                    self.house.hushed = true;
                    self.dealer("Les jeux sont faits ? … Dernière chance !");
                }
            }
            Phase::Rolling { since, n } => {
                if past(since, Wheel::ROLL) {
                    self.settle(n);
                }
            }
            Phase::Done { since, .. } => {
                if past(since, Wheel::REST) {
                    self.fix.wheel.phase = Phase::Idle;
                    self.fix.wheel.bets.clear();
                }
            }
        }
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.house.due).into_iter().partition(|d| d.when <= now);
        self.house.due = wait;
        for d in due {
            self.cash(d);
        }
        if self.house.disco.is_some_and(|d| now > d.2) {
            self.house.disco = None;
        }
    }

    /// La bille est tombée : on paie.
    fn settle(&mut self, n: u8) {
        self.fix.wheel.phase = Phase::Done { since: self.tick, n };
        self.fix.wheel.past.insert(0, n);
        self.fix.wheel.past.truncate(Wheel::PAST);
        self.dealer(&call(n));
        let at = self.places.at(Place::Table, &self.island, 0).map_or(Vec3::ZERO, |p| p.0);
        for b in self.fix.wheel.bets.clone().into_iter().filter(|b| b.on.wins(n)) {
            self.pay(b.by, b.stake, b.on.pays());
            if matches!(b.on, On::Number(_)) {
                self.crime(b.by, Prank::LuckyNumber, at);
                let name = self.player(b.by).map_or(String::new(), |p| p.info.name.clone());
                self.tell(To::All, Event::Notice(format!("Le {n}, en plein ! {name} fait trembler le Bouton d'Or.")));
            }
        }
    }

    /// Tire le levier d'une machine.
    pub(crate) fn play_slot(&mut self, id: PlayerId, k: u8, wager: Wager) {
        let now = self.now;
        let Some(machine) = MACHINES.get(k as usize) else { return };
        let Some((at, reach)) = self.places.at(Place::Slot(k), &self.island, 0) else { return };
        if !self.close(id, at, reach) || now < self.house.busy[k as usize] || self.house.due.iter().any(|d| d.player == id) {
            return;
        }
        // En boutons, c'est le prix marqué, ni plus ni moins.
        if matches!(wager, Wager::Buttons(n) if n != machine.cost) {
            return;
        }
        let cost = u16::from(machine.cost);
        if self.offered(id, wager).is_some_and(|s| s.worth() < cost) {
            self.tell(To::One(id), Event::Notice(format!("« {} » recrache ça : il lui faut de quoi valoir {cost} boutons.", machine.name)));
            return;
        }
        let Some(stake) = self.collect(id, wager) else { return };
        self.house.busy[k as usize] = now + SPIN + 0.3;
        let stops = [(); 3].map(|()| {
            let mut left = self.dice.index(STOPS as usize) as u8;
            let hit = machine.reel.iter().find(|(_, many)| {
                let here = left < *many;
                left = left.saturating_sub(*many);
                here
            });
            hit.map_or(machine.reel[0].0, |r| r.0)
        });
        let forced = self.house.rig.and_then(|r| machine.pays.get(r.1 as usize)).map(|l| {
            let rest = machine.reel.iter().map(|r| r.0).find(|s| *s != l.symbol).unwrap_or(l.symbol);
            [l.symbol, l.symbol, if l.count == 3 { l.symbol } else { rest }]
        });
        let stops = forced.unwrap_or(stops);
        let line = machine.line(stops);
        self.tell(To::All, Event::Reels { player: id, k, stops, line: line.map(|l| l as u8), stake });
        self.house.feed += stake.worth();
        self.fix.pot = (self.fix.pot + self.house.feed / 10).min(FULL);
        self.house.feed %= 10;
        if let Some(line) = line {
            self.house.due.push(Due { when: now + SPIN, player: id, k: k as usize, stake, line });
        }
        self.dodgy(id, stake, at);
    }

    /// Les rouleaux se sont arrêtés sur un gain.
    fn cash(&mut self, d: Due) {
        let machine = &MACHINES[d.k];
        let times = machine.pays[d.line].pays;
        if times > 0 {
            return self.pay(d.player, d.stake, times);
        }
        let pot = std::mem::replace(&mut self.fix.pot, POT);
        self.gild(d.player, pot);
        if matches!(d.stake, Stake::Thing(_)) {
            self.give_back(d.player, d.stake);
        }
        self.loot(d.player, machine.prize);
        let name = self.player(d.player).map_or(String::new(), |p| p.info.name.clone());
        self.tell(To::All, Event::Notice(format!("JACKPOT ! {name} vide la cagnotte de « {} » : {pot} boutons d'or !", machine.name)));
        let at = self.places.at(Place::Slot(d.k as u8), &self.island, 0).map_or(Vec3::ZERO, |p| p.0);
        self.crime(d.player, Prank::Jackpot, at);
    }

    /// Un coup de poing dans une machine. Au troisième, elle disjoncte.
    pub(crate) fn shake(&mut self, id: PlayerId, fist: Vec3) {
        let now = self.now;
        for k in 0..MACHINES.len() {
            let spot = self.island.nth("machine", k as u8);
            let gap = fist - spot.at;
            if vec3(gap.x, 0.0, gap.z).length() > 0.95 || !(0.0..2.6).contains(&gap.y) {
                continue;
            }
            self.tell(To::All, Event::Thud { at: fist.to_array(), force: 0.7 });
            let blows = &mut self.house.shaken[k];
            blows.retain(|t| now - t < 4.0);
            blows.push(now);
            if blows.len() < 3 || now < self.house.busy[k] {
                continue;
            }
            blows.clear();
            self.house.busy[k] = now + 8.0;
            self.tell(To::All, Event::Tilt { player: id, k: k as u8 });
            // Elle recrache deux boutons. Une fois, pas deux : au salon, où rien ne se retient, elle garde tout.
            if self.scoring() && !self.has(id, Prank::Tilt) {
                self.gild(id, 2);
            }
            self.crime(id, Prank::Tilt, spot.at);
        }
    }

    /// Ferme la caisse avant la nuit : ce qui tourne est payé, ce qui attend est rendu.
    pub(crate) fn close_house(&mut self) {
        for d in std::mem::take(&mut self.house.due) {
            self.cash(d);
        }
        match self.fix.wheel.phase {
            Phase::Rolling { n, .. } => self.settle(n),
            Phase::Open { .. } => {
                for b in std::mem::take(&mut self.fix.wheel.bets) {
                    self.give_back(b.by, b.stake);
                }
            }
            _ => {}
        }
        self.fix.wheel.bets.clear();
        self.fix.wheel.phase = Phase::Idle;
    }

    /// Le mot d'accueil de la croupière, avec le cadeau de la maison, une fois par jour.
    pub(crate) fn welcome(&mut self, id: PlayerId, line: usize) {
        let new = self.player_mut(id).is_some_and(|p| !std::mem::replace(&mut p.gift, true));
        if new {
            self.gild(id, 5);
            self.tell(To::One(id), Event::Notice("Cadeau de la maison : cinq boutons d'or.".into()));
            self.say(Who::Fortunee.body(), "Bienvenue au Bouton d'Or ! Cinq boutons, offerts par la maison. La maison les reprendra, va.");
            return;
        }
        let idle = Who::Fortunee.sheet().idle;
        self.say(Who::Fortunee.body(), idle[line % idle.len()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une journée où chacun est au casino, les poches pleines.
    fn open(players: u8) -> Game {
        let mut g = Game::new(std::sync::Arc::new(world::Island::new()), 11);
        for k in 0..players {
            g.join(&format!("Test {k}"), Looks::default(), [k; 16]).unwrap();
        }
        g.act(0, Act::Start(30));
        for k in 0..players {
            refill(&mut g, k, Place::Table);
        }
        g
    }
    fn refill(g: &mut Game, id: PlayerId, place: Place) {
        let at = g.places.at(place, &g.island, 0).unwrap().0;
        let p = g.player_mut(id).unwrap();
        (p.info.purse, p.at) = (500, at + Vec3::Y * 0.3);
        p.info.bag.clear();
    }
    /// Fait passer le temps, sans déranger le village.
    fn skip(g: &mut Game, seconds: f32) {
        g.tick += (seconds / STEP) as u32 + 1;
        g.now += seconds;
        g.mind_casino();
    }
    fn pass(g: &mut Game, seconds: f32) {
        skip(g, seconds);
        g.drain();
    }
    /// Les lots que l'on vient de gagner.
    fn prizes(g: &mut Game) -> Vec<u8> {
        g.drain().into_iter().filter_map(|(_, e)| if let Event::Won { prize, .. } = e { Some(prize) } else { None }).collect()
    }
    /// N'a plus que cela en poche.
    fn only(g: &mut Game, id: PlayerId, bag: &[Make], purse: u16) {
        let p = &mut g.player_mut(id).unwrap().info;
        (p.bag, p.purse, p.trunk) = (bag.to_vec(), purse, 0);
    }
    const fn thing(item: Item) -> Make {
        Make { item, fish: None }
    }
    const HAT: Make = thing(Item::TopHat);
    const PIE: Make = thing(Item::Pie);
    /// Ce qui est revenu d'un objet misé, en boutons : lui-même, la monnaie, et les lots au prix de la vitrine.
    fn returned(g: &mut Game, make: Make) -> u32 {
        let lots: u16 = prizes(g).iter().map(|k| PRIZES[*k as usize].tier.price()).sum();
        let p = &g.player(0).unwrap().info;
        u32::from(lots + p.purse + if p.bag.first() == Some(&make) { make.worth() } else { 0 })
    }

    #[test]
    fn thousands_of_spins_give_the_house_its_share_and_no_more() {
        let mut g = open(1);
        let (mut staked, mut back, mut seen) = (0_u32, 0_u32, [0_u32; 37]);
        for _ in 0..12_000 {
            refill(&mut g, 0, Place::Table);
            for (on, n) in [(On::Red, 10), (On::Even, 10), (On::Dozen(1), 10), (On::Number(17), 1)] {
                g.bet(0, on, Wager::Buttons(n));
            }
            assert_eq!(g.player(0).unwrap().info.purse, 500 - 31);
            g.hurry(0);
            pass(&mut g, 0.0);
            let Phase::Rolling { n, .. } = g.fix.wheel.phase else { panic!("{:?}", g.fix.wheel.phase) };
            // Trop tard pour miser comme pour se raviser.
            g.bet(0, On::Number(n), Wager::Buttons(10));
            g.unbet(0);
            pass(&mut g, Wheel::ROLL);
            assert_eq!((g.fix.wheel.phase, g.fix.wheel.past[0]), (Phase::Done { since: g.tick, n }, n));
            seen[n as usize] += 1;
            staked += 31;
            back += u32::from(g.player(0).unwrap().info.purse) - 469;
            pass(&mut g, Wheel::REST);
            assert!(g.fix.wheel.phase == Phase::Idle && g.fix.wheel.bets.is_empty());
        }
        let share = back as f32 / staked as f32;
        assert!((share - 36.0 / 37.0).abs() < 0.025, "la roulette rend {share}");
        // Aucun numéro n'est boudé ni chouchouté : khi-deux à 36 degrés de liberté, un risque sur mille.
        let mean = 12_000.0 / 37.0;
        let chi: f32 = seen.iter().map(|s| (*s as f32 - mean).powi(2) / mean).sum();
        assert!(chi < 68.0, "{chi} {seen:?}");
    }

    #[test]
    fn machines_pay_what_they_say() {
        let mut g = open(1);
        for (k, m) in MACHINES.iter().enumerate() {
            let (mut staked, mut back, mut jackpots) = (0_u32, 0_u32, 0);
            for _ in 0..60_000 {
                refill(&mut g, 0, Place::Slot(k as u8));
                g.play_slot(0, k as u8, Wager::Buttons(m.cost));
                assert_eq!(g.player(0).unwrap().info.purse, 500 - u16::from(m.cost));
                staked += u32::from(m.cost);
                let pot = g.fix.pot;
                // Occupée tant que ses rouleaux tournent.
                g.play_slot(0, k as u8, Wager::Buttons(m.cost));
                pass(&mut g, SPIN + 0.4);
                jackpots += u32::from(pot > g.fix.pot || g.player(0).unwrap().info.purse >= 499 + POT - 3);
                back += u32::from(g.player(0).unwrap().info.purse) + u32::from(m.cost) - 500;
            }
            let share = back as f32 / staked as f32;
            assert!((share - m.returns()).abs() < 0.045, "{} annonce {} et rend {share}", m.name, m.returns());
            assert!(jackpots > 60, "{} : {jackpots} cagnottes", m.name);
        }
    }

    /// Miser des objets n'est pas une planche à billets : ni à la roulette, numéro par numéro, ni aux machines, sur des
    /// centaines de milliers de coups.
    #[test]
    fn things_never_bring_back_more_than_they_are_worth() {
        let mut g = open(1);
        for make in [Item::Tomato, Item::Shovel, Item::Pie, Item::TopHat, Item::Wand].map(thing) {
            for on in [On::Red, On::Dozen(2), On::Number(17)] {
                let mut back = 0;
                for n in 0..37 {
                    refill(&mut g, 0, Place::Table);
                    only(&mut g, 0, &[make], 0);
                    g.house.rig = Some((n, 99));
                    g.bet(0, on, Wager::Bag(0, make));
                    g.hurry(0);
                    pass(&mut g, 0.0);
                    skip(&mut g, Wheel::ROLL);
                    back += returned(&mut g, make);
                    pass(&mut g, Wheel::REST);
                }
                let share = back as f32 / (37.0 * f32::from(make.worth()));
                assert!(share > 0.05 && share < 0.98, "{:?} sur {on:?} rapporte {share}", make.item);
            }
        }
        g.house.rig = None;
        for (k, m) in MACHINES.iter().enumerate() {
            for (make, times) in [([Item::Tomato, Item::Shovel, Item::Pie][k], 120_000), (Item::TopHat, 40_000)] {
                let (make, mut back) = (thing(make), 0);
                for n in 0..times {
                    refill(&mut g, 0, Place::Slot(k as u8));
                    only(&mut g, 0, &[make], 0);
                    g.play_slot(0, k as u8, Wager::Bag(0, make));
                    assert!(g.player(0).unwrap().info.bag.is_empty());
                    skip(&mut g, SPIN + 0.4);
                    back += returned(&mut g, make);
                    if n % 500 == 0 {
                        // Les peluches s'entassent : on fait le ménage.
                        g.mind_props();
                    }
                }
                let share = back as f32 / (times as f32 * f32::from(make.worth()));
                assert!(share > 0.6 && share < 1.0, "{:?} dans {} rapporte {share}", make.item, m.name);
            }
        }
    }

    #[test]
    fn a_machine_spits_out_what_is_worth_less_than_a_pull() {
        let mut g = open(1);
        let tomato = thing(Item::Tomato);
        for (k, bag) in [(1, tomato), (2, tomato), (2, thing(Item::Shovel))] {
            refill(&mut g, 0, Place::Slot(k));
            only(&mut g, 0, &[bag], 50);
            g.play_slot(0, k, Wager::Bag(0, bag));
            assert_eq!(g.player(0).unwrap().info.bag, [bag], "machine {k}");
        }
        g.play_slot(0, 2, Wager::Buttons(3));
        assert_eq!(g.player(0).unwrap().info.purse, 47);
    }

    /// Un double appui, ou deux jeux ouverts sur la même place : la seconde demande parle d'une case qui a changé.
    #[test]
    fn a_double_click_costs_only_one_thing() {
        let mut g = open(1);
        only(&mut g, 0, &[PIE, HAT, PIE], 0);
        for _ in 0..2 {
            g.bet(0, On::Red, Wager::Bag(0, PIE));
        }
        assert_eq!((g.fix.wheel.bets.len(), g.player(0).unwrap().info.bag.as_slice()), (1, &[HAT, PIE][..]));
        for _ in 0..2 {
            g.unpack(0, 0, HAT);
        }
        assert_eq!(g.player(0).unwrap().info.bag, [PIE]);
        // La même chose dans la case d'à côté : là, c'est le délai qui retient la main.
        g.act(0, Act::Drop);
        g.now += 1.0;
        only(&mut g, 0, &[PIE, PIE], 0);
        for _ in 0..2 {
            g.unpack(0, 0, PIE);
        }
        assert_eq!(g.player(0).unwrap().info.bag, [PIE]);
        g.now += 0.3;
        // À la vitrine, on n'achète que ce que l'on a vu.
        refill(&mut g, 0, Place::Window);
        let (prize, purse) = (g.fix.window[0], g.player(0).unwrap().info.purse);
        for _ in 0..2 {
            g.shop(0, 0, prize);
        }
        assert_eq!(g.player(0).unwrap().info.purse, purse - Tier::Common.price());
        assert_eq!(prizes(&mut g), [prize]);
    }

    #[test]
    fn only_a_real_bet_wipes_the_last_result() {
        let mut g = open(2);
        g.bet(1, On::Red, Wager::Buttons(3));
        g.hurry(1);
        pass(&mut g, 0.0);
        pass(&mut g, Wheel::ROLL);
        let shown = g.fix.wheel.clone();
        assert!(matches!(shown.phase, Phase::Done { .. }) && shown.bets.len() == 1);
        for wager in [Wager::Buttons(0), Wager::Bag(0, PIE), Wager::Hand] {
            g.bet(0, On::Red, wager);
            assert_eq!(g.fix.wheel, shown, "{wager:?}");
        }
        g.bet(0, On::Red, Wager::Buttons(1));
        assert_eq!(g.fix.wheel, shown, "chacun regarde encore la bille");
        skip(&mut g, Wheel::GLOAT);
        g.bet(0, On::Red, Wager::Buttons(1));
        assert!(matches!(g.fix.wheel.phase, Phase::Open { .. }) && g.fix.wheel.bets.len() == 1);
    }

    #[test]
    fn nerve_counts_once_the_ball_is_off() {
        let mut g = open(1);
        only(&mut g, 0, &[HAT], 6);
        g.bet(0, On::Red, Wager::Bag(0, HAT));
        g.bet(0, On::Black, Wager::Buttons(6));
        // Se raviser ne rapporte rien.
        g.unbet(0);
        pass(&mut g, 0.0);
        assert!(!g.has(0, Prank::AllIn) && !g.has(0, Prank::StolenBet));
        assert_eq!((g.player(0).unwrap().info.purse, g.player(0).unwrap().info.bag.len()), (6, 1));
        g.bet(0, On::Red, Wager::Bag(0, HAT));
        g.bet(0, On::Black, Wager::Buttons(6));
        g.hurry(0);
        pass(&mut g, 0.0);
        assert!(g.has(0, Prank::AllIn) && g.has(0, Prank::StolenBet));
    }

    #[test]
    fn a_prize_won_while_cut_off_is_there_on_return() {
        let mut g = open(2);
        only(&mut g, 1, &[HAT], 0);
        g.house.rig = Some((17, 99));
        g.bet(1, On::Number(17), Wager::Bag(0, HAT));
        g.hurry(1);
        pass(&mut g, 0.0);
        g.leave(1);
        skip(&mut g, Wheel::ROLL);
        let won = prizes(&mut g);
        assert_eq!(won.len(), 1);
        assert_eq!(g.join("Test 1", Looks::default(), [1; 16]), Ok(1));
        // L'annonce s'est perdue avec la liaison ; l'état, lui, le dit et le redira.
        let state: State = decode(&encode(&g.state())).unwrap();
        let me = state.player(1).unwrap();
        assert_eq!((me.trunk, me.bag.first()), (1 << won[0], Some(&HAT)));
        assert!(state.sane());
    }

    #[test]
    fn a_prize_goes_over_ones_own_things_and_gives_them_back() {
        let mut g = open(2);
        let (tv, stripes) = (13, 17);
        g.player_mut(0).unwrap().dress(Looks { torso: 2, ..Looks::default() });
        g.own(0, Hat::Crown);
        let seen = |g: &Game, id: PlayerId| g.player(id).map(|p| (p.info.hat, p.info.looks.outfit())).unwrap();
        // Gagné deux fois de suite, il reste sur la tête.
        for _ in 0..2 {
            g.award(0, tv);
            g.award(0, stripes);
            assert_eq!(seen(&g, 0), (Some(Hat::Tv), 4));
        }
        g.put_on(0, tv);
        g.put_on(0, stripes);
        assert_eq!(seen(&g, 0), (Some(Hat::Crown), 2), "la couronne achetée et la tenue d'avant");
        // On me le chipe : la couronne est encore dessous, et le lot dans la malle.
        g.put_on(0, tv);
        assert!(g.swap_hat(1, 0));
        assert_eq!((seen(&g, 0).0, seen(&g, 1).0), (Some(Hat::Crown), Some(Hat::Tv)));
        g.put_on(0, tv);
        assert_eq!(seen(&g, 0).0, Some(Hat::Tv));
        // Changer de coiffure ne touche à rien.
        let looks = Looks { hair: 1, ..g.player(0).unwrap().info.looks };
        g.act(0, Act::Looks("Test 0".into(), looks));
        assert_eq!(seen(&g, 0), (Some(Hat::Tv), 2));
        // Le lendemain matin, chacun retrouve le sien.
        g.skip();
        g.skip();
        assert_eq!((seen(&g, 0).0, seen(&g, 1).0), (Some(Hat::Tv), Some(Hat::Tv)));
        // Racheter la couronne, c'est la choisir : le lot ne la cache pas au matin suivant.
        g.own(0, Hat::Crown);
        g.skip();
        g.skip();
        assert_eq!((seen(&g, 0).0, g.player(0).unwrap().info.looks.hat), (Some(Hat::Crown), Some(Hat::Tv)));
    }

    /// Deux couronnes achetées, un lot chipé : personne ne perd ce qui est à lui.
    #[test]
    fn stealing_a_prize_costs_nobody_a_crown() {
        let mut g = open(2);
        for k in 0..2 {
            g.own(k, Hat::Crown);
        }
        g.award(0, 13);
        assert!(g.swap_hat(1, 0));
        let hats = |g: &Game| [0, 1].map(|k| g.player(k).unwrap().info.hat);
        assert_eq!(hats(&g), [Some(Hat::Crown), Some(Hat::Tv)]);
        g.doff(1);
        assert_eq!(hats(&g), [Some(Hat::Crown); 2]);
    }

    #[test]
    fn a_prize_from_the_bag_stays_until_night_and_the_cabin_keeps_its_guest() {
        let mut g = open(1);
        let wand = thing(Item::Wand);
        only(&mut g, 0, &[wand, PIE], 0);
        g.player_mut(0).unwrap().info.seat = Some(Seat::Rack(3));
        g.unpack(0, 0, wand);
        assert_eq!(g.player(0).unwrap().info.hold, None, "sur un porte-bagages, on se tient");
        g.player_mut(0).unwrap().info.seat = Some(Seat::Cabin(1, 0));
        g.unpack(0, 0, wand);
        let p = g.player(0).unwrap();
        assert_eq!(p.info.seat, Some(Seat::Cabin(1, 0)));
        assert!(g.prop(p.info.hold.unwrap()).unwrap().kept);
    }

    #[test]
    fn what_was_lent_is_neither_packed_nor_staked() {
        let mut g = open(1);
        only(&mut g, 0, &[PIE], 0);
        g.begin_flash(FlashKind::Treasure);
        let spade = g.player(0).unwrap().info.hold;
        assert!(spade.is_some());
        g.pocket(0);
        g.unpack(0, 0, PIE);
        let at = g.places.at(Place::Table, &g.island, 0).unwrap().0;
        g.player_mut(0).unwrap().at = at;
        g.bet(0, On::Red, Wager::Hand);
        let p = &g.player(0).unwrap().info;
        assert_eq!((p.hold, p.bag.as_slice(), g.fix.wheel.bets.len()), (spade, &[PIE][..], 0));
        // La sienne, en revanche, se range.
        g.drop_flash();
        let mine = g.spawn(Item::Shovel, at, 0.0);
        g.take(0, mine);
        g.pocket(0);
        assert_eq!(g.player(0).unwrap().info.bag.len(), 2);
    }

    /// La peluche et le Gros Bouton n'entrent pas dans la besace : ils attendent leur gagnant jusqu'au soir.
    #[test]
    fn big_prizes_wait_until_evening() {
        let mut g = open(1);
        g.calm = true;
        for item in [Item::Teddy, Item::BigButton] {
            g.give(0, thing(item));
        }
        let left = |g: &Game| g.props.iter().filter(|p| p.there() && matches!(p.item, Item::Teddy | Item::BigButton)).count();
        g.player_mut(0).unwrap().at = vec3(0.0, 0.4, 20.0);
        for _ in 0..150 {
            g.spawn_fleeting(Item::Apple, vec3(0.0, 1.0, 9.0), 0.0);
        }
        for _ in 0..(110.0 / STEP) as usize {
            g.step();
        }
        assert_eq!(left(&g), 2);
        // Une fois éclaté, il l'est pour de bon.
        let button = g.props.iter().find(|p| p.item == Item::BigButton).unwrap().id;
        g.play_with(0, button, Item::BigButton);
        g.step();
        assert_eq!(left(&g), 1);
    }

    #[test]
    fn a_thing_that_wins_comes_back_with_a_prize() {
        let mut g = open(1);
        let make = HAT;
        for n in 0..200 {
            refill(&mut g, 0, Place::Table);
            only(&mut g, 0, &[make], 500);
            g.bet(0, if n % 2 == 0 { On::Black } else { On::Low }, Wager::Bag(0, make));
            assert!(g.player(0).unwrap().info.bag.is_empty(), "l'objet est sur le tapis");
            g.hurry(0);
            pass(&mut g, 0.0);
            g.tick += (Wheel::ROLL / STEP) as u32;
            g.mind_casino();
            let Phase::Done { n: out, .. } = g.fix.wheel.phase else { panic!() };
            let won = g.drain().into_iter().find_map(|(_, e)| if let Event::Won { prize, .. } = e { Some(prize) } else { None });
            let wins = if n % 2 == 0 { On::Black } else { On::Low }.wins(out);
            assert_eq!(won.is_some(), wins);
            assert_eq!(g.player(0).unwrap().info.bag.first() == Some(&make), wins);
            // Six boutons doublés : un lot « Courant », qui en vaut quatre.
            assert!(won.is_none_or(|k| PRIZES[k as usize].tier == Tier::Common));
            pass(&mut g, Wheel::REST);
        }
    }

    #[test]
    fn the_wheel_is_a_real_one() {
        let mut all = WHEEL.to_vec();
        all.sort();
        assert_eq!(all, (0..37).collect::<Vec<u8>>());
        assert_eq!((1..37).filter(|n| red(*n)).count(), 18);
        // Rouge et noir alternent tout autour du cylindre, zéro mis à part.
        assert!(WHEEL[1..].windows(2).all(|w| red(w[0]) != red(w[1])));
        assert_eq!(call(17), "Le 17 ! Noir, impair et manque.");
        assert_eq!(call(36), "Le 36 ! Rouge, pair et passe.");
    }

    #[test]
    fn every_bet_gives_the_house_the_same_small_edge() {
        let mut all = vec![On::Red, On::Black, On::Even, On::Odd, On::Low, On::High];
        all.extend((0..3).map(On::Dozen));
        all.extend((0..37).map(On::Number));
        for on in all {
            let back: u16 = (0..37).filter(|n| on.wins(*n)).map(|_| on.pays()).sum();
            assert_eq!(back, 36, "{on:?}");
        }
    }

    #[test]
    fn machines_keep_a_little_and_say_how_much() {
        for m in &MACHINES {
            assert_eq!(m.reel.iter().map(|r| r.1 as u32).sum::<u32>(), STOPS, "{}", m.name);
            assert!((0.88..0.97).contains(&m.returns()), "{} rend {}", m.name, m.returns());
            // Même en comptant au prix de la vitrine le lot qui vient avec la cagnotte.
            let whole = m.returns() + f32::from(m.prize.price()) / f32::from(m.cost) / m.odds(0);
            assert!(whole < 0.98, "{} rend {whole}, lot compris", m.name);
            assert_eq!(m.pays[0].pays, 0);
            for (k, l) in m.pays.iter().enumerate() {
                assert!(m.reel.iter().any(|r| r.0 == l.symbol) && m.odds(k) < 600.0, "{} ligne {k}", m.name);
            }
        }
    }
}
