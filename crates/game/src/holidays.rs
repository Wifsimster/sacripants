//! Les vacances : la pelle et ses surprises, les baies, les châteaux de sable, et l'art de ne rien faire au soleil.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use world::glam::{Quat, Vec2, Vec3, vec2, vec3};
use world::rapier::prelude::QueryFilter;
use world::{Growth, Island, Repose, Soil};

use crate::play::{Game, Later, flat};
use crate::*;

/// Pour les essais : le premier coffre du matin sera enterré là.
pub static STASH: Mutex<Option<Vec2>> = Mutex::new(None);

/// Ce qu'un coup de pelle sort de terre.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Find {
    /// Trop dur : la pelle rebondit.
    Stone,
    Nothing,
    Worm,
    Button,
    Junk(Item),
    /// Un coffre que personne n'avait marqué.
    Chest,
    /// Le trésor sous la croix de cailloux.
    Hoard,
}

/// À quelle distance dort le coffre le plus proche.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Heat {
    Cold,
    Warm,
    Hot,
    Burning,
}

impl Heat {
    fn of(gap: f32) -> Self {
        match gap {
            ..5.0 => Heat::Burning,
            ..11.0 => Heat::Hot,
            ..24.0 => Heat::Warm,
            _ => Heat::Cold,
        }
    }
    pub fn word(self) -> &'static str {
        match self {
            Heat::Cold => "Froid…",
            Heat::Warm => "Tiède.",
            Heat::Hot => "Chaud !",
            Heat::Burning => "BRÛLANT !",
        }
    }
}

/// Un coffre enfoui. `prize` : celui de la chasse au trésor.
pub(crate) struct Chest {
    pub at: Vec3,
    pub near: &'static str,
    pub prize: bool,
}

/// Un château de sable, du premier pâté au dernier drapeau.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Castle {
    pub at: [f32; 3],
    pub yaw: f32,
    pub stage: u8,
    /// Qui l'a commencé : ses drapeaux portent sa couleur.
    pub by: PlayerId,
}

impl Castle {
    /// La dernière étape : il n'y a plus rien à ajouter.
    pub const DONE: u8 = 5;
}

pub(crate) const MOST_CASTLES: usize = 16;
/// Entre deux châteaux, d'un milieu à l'autre.
const APART: f32 = 1.35;
/// Coffres enfouis en même temps.
const CHESTS: usize = 4;
/// À cette distance, le coup de pelle tombe sur le couvercle.
const LID: f32 = 1.9;

/// Près de quoi l'on enterre des coffres, et comment on le dit. Les trois premiers sont à deux pas du village.
const HAUNTS: [(&str, &str); 16] = [
    ("parc", "du parc de jeux"),
    ("ardoise", "du port"),
    ("puits", "du puits"),
    ("moulin", "du moulin"),
    ("potager", "du potager de Rosalie"),
    ("enclos", "de l'enclos des moutons"),
    ("campement", "du campement"),
    ("clairiere", "de la clairière aux champignons"),
    ("terrain", "du terrain de ballon"),
    ("rive", "du lac"),
    ("phare", "du phare"),
    ("canon", "du vieux fort"),
    ("goûter", "de la nappe à carreaux"),
    ("pre", "du pré de la vache"),
    ("geant", "de la colline qui ronfle"),
    ("epee", "de l'épée dans le rocher"),
];

/// Le bac à sable, vu de son milieu : est-on dedans ?
fn in_box(island: &Island, p: Vec3, half: f32) -> Option<Vec3> {
    let bac = island.spot("bac");
    let gap = Quat::from_rotation_y(-bac.yaw) * (p - bac.at);
    (gap.x.abs().max(gap.z.abs()) < half && gap.y.abs() < 1.2).then_some(gap)
}

/// La terre sous ce point, bac à sable compris.
fn soil(island: &Island, p: Vec3) -> Option<Soil> {
    if in_box(island, p, 1.5).is_some() {
        return Some(Soil::Sand);
    }
    island.soil(p.x, p.z).filter(|_| (p.y - island.ground(p.x, p.z)).abs() < 0.8)
}

/// Du sable, sur la plage ou dans le bac.
pub fn sandy(island: &Island, p: Vec3) -> bool {
    soil(island, p) == Some(Soil::Sand)
}

/// Là où portent les mains.
pub(crate) fn reach(at: Vec3, yaw: f32) -> Vec3 {
    at + vec3(yaw.sin(), 0.0, yaw.cos())
}

pub(crate) fn castle_near(castles: &[Castle], p: Vec3) -> Option<&Castle> {
    let gap = |c: &Castle| Vec3::from(c.at).distance(p);
    castles.iter().filter(|c| gap(c) < APART).min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// Où s'élèverait un nouveau château : dans le bac, à l'un des quatre coins ; ailleurs, juste devant soi.
fn plot(island: &Island, at: Vec3, yaw: f32) -> Option<Vec3> {
    let p = reach(at, yaw);
    if let Some(gap) = in_box(island, p, 1.75) {
        return Some(island.spot("bac").local(0.76_f32.copysign(gap.x), 0.18, 0.76_f32.copysign(gap.z)));
    }
    sandy(island, vec3(p.x, at.y, p.z)).then(|| vec3(p.x, island.ground(p.x, p.z), p.z))
}

pub(crate) fn room_for_castle(island: &Island, castles: &[Castle], at: Vec3, yaw: f32) -> bool {
    plot(island, at, yaw).is_some_and(|p| castle_near(castles, p).is_none())
}

impl Game {
    // ------------------------------------------------------------- la pelle

    pub(crate) fn dig(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(p) = self.player(id).filter(|p| now > p.spade + 0.55 && p.info.ride.is_none()) else { return };
        let (at, yaw, busy) = (p.at, p.yaw, p.airborne() || p.stance == Stance::Swim);
        if busy || !p.info.hold.and_then(|h| self.prop(h)).is_some_and(|q| q.item == Item::Shovel) {
            return;
        }
        if let Some(p) = self.player_mut(id) {
            p.spade = now;
        }
        // Sur une croix de cailloux, on sait ce que l'on cherche.
        let cross = |k: &usize| self.fix.dug & (1 << k) == 0 && flat(at).distance(vec2(DIGS[*k].0, DIGS[*k].1)) < 2.2;
        if let Some(k) = (0..DIGS.len()).find(cross) {
            return self.use_place(id, Place::Dig(k as u8));
        }
        let spot = reach(at, yaw);
        let tell = |g: &mut Self, at: Vec3, find, heat| g.tell(To::All, Event::Dig { player: id, at: at.to_array(), find, heat });
        let Some(soil) = soil(&self.island, spot) else { return tell(self, spot, Find::Stone, Heat::Cold) };
        let spot = self.on_ground(spot.x, spot.z);
        if let Some(p) = self.player_mut(id) {
            p.tally.holes += 1;
        }
        // Pendant la chasse au trésor, un seul coffre compte.
        let prize = self.chests.iter().any(|c| c.prize);
        let gaps = self.chests.iter().enumerate().filter(|c| c.1.prize == prize);
        let nearest = gaps.map(|(k, c)| (flat(c.at).distance(flat(spot)), k)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, k)) = nearest.filter(|n| n.0 < LID) {
            return self.unearth(id, k);
        }
        let heat = nearest.map_or(Heat::Cold, |n| Heat::of(n.0));
        self.holes.retain(|h| now - h.1 < 90.0);
        let fresh = !self.holes.iter().any(|h| flat(h.0).distance(flat(spot)) < 0.8);
        self.holes.push((spot, now));
        let pocket = self.player(id).map_or(0, |p| p.info.worms);
        let find = match self.dice.next() {
            _ if !fresh => Find::Nothing,
            ..0.24 if soil != Soil::Snow && pocket < 9 => Find::Worm,
            0.24..0.33 => Find::Button,
            0.33..0.45 => Find::Junk(*self.dice.pick(&[
                Item::Boot,
                Item::Cowbell,
                Item::Horn,
                Item::Bucket,
                Item::Underpants,
                Item::TopHat,
                Item::Apple,
            ])),
            _ => Find::Nothing,
        };
        tell(self, spot, find, heat);
        match find {
            Find::Worm => {
                if let Some(p) = self.player_mut(id) {
                    p.info.worms += 1;
                }
            }
            Find::Button => {
                self.gild(id, 1);
                self.reward(id, 10, "Un bouton dans la terre");
            }
            Find::Junk(item) => {
                let up = spot + Vec3::Y * 0.7;
                let prop = self.spawn_fleeting(item, up, yaw);
                self.release_at(prop, up, vec3(yaw.sin() * 1.6, 5.5, yaw.cos() * 1.6), yaw, None);
            }
            _ => {}
        }
    }

    /// La pelle a cogné sur du bois.
    fn unearth(&mut self, id: PlayerId, k: usize) {
        let chest = self.chests.swap_remove(k);
        self.tell(To::All, Event::Dig { player: id, at: chest.at.to_array(), find: Find::Chest, heat: Heat::Burning });
        if chest.prize {
            return self.arrive(id);
        }
        self.gild(id, 5);
        self.reward(id, 150, "Un coffre déterré");
        let name = self.player(id).map_or(String::new(), |p| p.info.name.clone());
        let left = match self.chests.len() {
            0 => "C'était le dernier, pour l'instant.".into(),
            1 => "Il en reste un.".into(),
            n => format!("Il en reste {n}."),
        };
        self.tell(To::All, Event::Notice(format!("{name} a déterré un coffre près {} ! {left}", chest.near)));
        self.soon(100.0, Later::BuryChest);
    }

    /// Au matin, chaque coffre trouve sa cachette.
    pub(crate) fn bury_chests(&mut self) {
        self.chests.clear();
        self.holes.clear();
        if let Some(p) = STASH.lock().ok().and_then(|mut s| s.take()) {
            self.chests.push(Chest { at: self.on_ground(p.x, p.y), near: "d'ici", prize: false });
        }
        while self.chests.len() < CHESTS {
            let was = self.chests.len();
            self.bury_one();
            if self.chests.len() == was {
                break;
            }
        }
    }

    pub(crate) fn bury_one(&mut self) {
        // Il y en a toujours un près du village, pour qui vient de ramasser sa première pelle.
        let close = |n: &str| HAUNTS[..3].iter().any(|h| h.1 == n);
        let home = !self.chests.iter().any(|c| close(c.near));
        let haunts: Vec<_> =
            HAUNTS[..if home { 3 } else { HAUNTS.len() }].iter().filter(|h| self.chests.iter().all(|c| c.near != h.1)).copied().collect();
        for _ in 0..8 {
            let (spot, near) = *self.dice.pick(&haunts);
            let middle = self.island.spot(spot).at;
            if let Some(at) = self.soft_spot(middle, 5.0, 17.0, 25.0) {
                return self.chests.push(Chest { at, near, prize: false });
            }
        }
    }

    /// Le coffre de la chasse au trésor. Rend le milieu du cercle où il se cache.
    pub(crate) fn bury_prize(&mut self) -> Vec3 {
        let (x, z) = *self.dice.pick(&[(-26.0, 26.0), (-41.0, 57.0), (24.0, 66.0), (34.0, 40.0), (10.0, -46.0), (86.0, 6.0)]);
        let middle = self.on_ground(x, z);
        // Les autres coffres n'y changent rien : pendant la chasse, la pelle ne sent que celui-là.
        let at = self.soft_spot(middle, 0.0, 10.0, 0.0).unwrap_or(middle);
        self.chests.push(Chest { at, near: "d'ici", prize: true });
        middle
    }

    /// Un coin de terre meuble autour d'un endroit, à découvert, et à cette distance au moins des autres coffres.
    fn soft_spot(&mut self, middle: Vec3, from: f32, to: f32, apart: f32) -> Option<Vec3> {
        for _ in 0..80 {
            let (a, r) = (self.dice.range(0.0, std::f32::consts::TAU), self.dice.range(from, to));
            let p = self.on_ground(middle.x + a.sin() * r, middle.z + a.cos() * r);
            let open = (p.y - self.island.ground(p.x, p.z)).abs() < 0.1 && self.scene.free(p, QueryFilter::only_fixed());
            if open && self.island.soil(p.x, p.z).is_some() && self.chests.iter().all(|c| c.at.distance(p) >= apart || c.prize) {
                return Some(p);
            }
        }
        None
    }

    /// Ce qui est gravé sur le manche de la pelle : où dort le coffre le plus proche.
    pub(crate) fn whisper(&mut self, id: PlayerId) {
        let Some(at) = self.player(id).map(|p| p.at) else { return };
        let near = self.chests.iter().filter(|c| !c.prize).min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
        if let Some(c) = near {
            let text = format!("Gravé sur le manche : « Un coffre dort près {}. Chut. »", c.near);
            self.tell(To::One(id), Event::Notice(text));
        }
    }

    // --------------------------------------------------- ce qui se grignote

    /// Un effet qui dure un peu. Il chasse le précédent.
    pub(crate) fn charm(&mut self, id: PlayerId, fx: Fx, seconds: f32) {
        let until = self.now + seconds;
        if let Some(p) = self.player_mut(id) {
            (p.info.fx, p.fx_until) = (Some(fx), until);
        }
    }

    pub(crate) fn forage(&mut self, id: PlayerId, k: u16) {
        let Some(kind) = self.island.wild.get(k as usize).map(|w| w.kind) else { return };
        if self.fix.eaten.contains(&k) {
            return;
        }
        self.fix.eaten.push(k);
        let back = 70.0 + self.dice.next() * 40.0;
        self.soon(back, Later::Regrow(k));
        self.tell(To::All, Event::Forage { player: id, k });
        if let Some(p) = self.player_mut(id) {
            p.tally.eaten += 1;
        }
        let (fx, seconds, text) = match kind {
            Growth::Berries => (Fx::Pep, 15.0, "Des baies bien mûres. Vous voilà monté sur ressorts !"),
            Growth::Shroom(0) => (Fx::Giant, 14.0, "Rouge à pois blancs. Vous connaissez la suite."),
            Growth::Shroom(1) => (Fx::Tiny, 18.0, "Bleu. Le monde est soudain très, très grand."),
            Growth::Shroom(2) => (Fx::Moon, 16.0, "Doré, et léger comme tout. Vous aussi, maintenant."),
            Growth::Shroom(_) if kind == Growth::Shroom(3) => (Fx::Woozy, 12.0, "Violet. Vous n'auriez peut-être pas dû."),
            Growth::Shroom(_) => (Fx::Fast, 10.0, "Un cèpe, un vrai ! Ne dites à personne où il poussait."),
        };
        self.charm(id, fx, seconds);
        self.tell(To::One(id), Event::Notice(text.into()));
        if fx == Fx::Fast {
            self.reward(id, 20, "Un cèpe");
        }
    }

    // ------------------------------------------------- les châteaux de sable

    pub(crate) fn sculpt(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(p) = self.player(id).filter(|p| now > p.spade + 0.45 && !p.airborne() && p.info.ride.is_none()) else { return };
        let (at, yaw) = (p.at, p.yaw);
        let held = p.info.hold.and_then(|h| self.prop(h)).map(|q| q.item);
        if held.is_some_and(|i| i != Item::Bucket) || p.info.carry.is_some() || p.info.seat.is_some() {
            return;
        }
        let near = castle_near(&self.fix.castles, reach(at, yaw)).map(|c| c.at);
        let k = if let Some(at) = near {
            let k = self.fix.castles.iter().position(|c| c.at == at).expect("trouvé à l'instant");
            // Au seau, on va deux fois plus vite.
            let c = &mut self.fix.castles[k];
            if c.stage == Castle::DONE {
                return;
            }
            c.stage = (c.stage + if held.is_some() { 2 } else { 1 }).min(Castle::DONE);
            k
        } else {
            let Some(spot) = plot(&self.island, at, yaw).filter(|p| castle_near(&self.fix.castles, *p).is_none()) else { return };
            if self.fix.castles.len() == MOST_CASTLES {
                // La marée emporte le plus vieux.
                self.fix.castles.remove(0);
            }
            self.fix.castles.push(Castle { at: spot.to_array(), yaw: yaw + std::f32::consts::PI, stage: 1, by: id });
            self.fix.castles.len() - 1
        };
        let Castle { at, stage, by, .. } = self.fix.castles[k];
        self.tell(To::All, Event::Sand { player: id, at, crushed: false });
        let Some(p) = self.player_mut(id) else { return };
        p.spade = now;
        if stage < Castle::DONE {
            return;
        }
        p.tally.castles += 1;
        // Au-delà du troisième, on bâtit pour la gloire.
        if p.tally.castles <= 3 {
            self.reward(id, 60, "Un château de sable");
        }
        if by != id
            && let Some(p) = self.player_mut(by)
        {
            p.tally.begun += 1;
            if p.tally.begun <= 3 {
                self.reward(by, 30, "Votre château est fini");
            }
        }
    }

    pub(crate) fn trample(&mut self, id: PlayerId) {
        let Some(p) = self.player(id) else { return };
        let Some(c) = castle_near(&self.fix.castles, reach(p.at, p.yaw)).copied() else { return };
        let name = p.info.name.clone();
        self.fix.castles.retain(|o| o.at != c.at);
        self.tell(To::All, Event::Sand { player: id, at: c.at, crushed: true });
        if c.by != id {
            self.tell(To::One(c.by), Event::Notice(format!("{name} a piétiné votre château. Ça ne peut pas rester impuni.")));
        }
    }

    // ------------------------------------------------------------ la sieste

    /// Ce que fait le soleil à qui s'allonge, et l'ombre à qui s'en va.
    pub(crate) fn laze(&mut self, id: PlayerId) {
        let sunny = self.phase < 0.6;
        let kind = self.player(id).and_then(|p| match p.info.seat {
            Some(Seat::Rest(k)) => self.island.rests.get(k as usize).map(|r| r.kind),
            _ => None,
        });
        let Some(p) = self.player_mut(id) else { return };
        match kind {
            None => (p.resting, p.sun) = (0.0, (p.sun - STEP * 0.12).max(0.0)),
            Some(kind) => {
                p.resting += STEP;
                p.tally.rested += STEP;
                if sunny && matches!(kind, Repose::Deck | Repose::Towel) {
                    p.sun = (p.sun + STEP).min(70.0);
                }
            }
        }
        let tan = match p.sun {
            ..9.0 => 0,
            ..20.0 => 1,
            ..32.0 => 2,
            ..52.0 => 3,
            _ => 4,
        };
        let was = std::mem::replace(&mut p.info.tan, tan);
        if tan <= was {
            return;
        }
        if tan == 3 && !std::mem::replace(&mut p.tally.golden, true) {
            self.reward(id, 60, "Un bronzage parfait");
            self.tell(To::One(id), Event::Notice("Doré à point. Il serait sage de se lever.".into()));
        } else if tan == 4 {
            self.tell(To::One(id), Event::Notice("Trop tard : vous voilà rouge comme une écrevisse.".into()));
        }
    }

    /// On se relève. Bien reposé, on repart d'un meilleur pied.
    pub(crate) fn get_up(&mut self, id: PlayerId) {
        let Some(p) = self.player(id).filter(|p| p.resting > 8.0 && p.info.fx.is_none()) else { return };
        let burnt = p.info.tan == 4;
        if !burnt {
            self.charm(id, Fx::Pep, 12.0);
            self.tell(To::One(id), Event::Notice("Rien de tel qu'une petite pause : vous voilà en pleine forme !".into()));
        }
    }
}
