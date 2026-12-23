//! La besace : six cases pour emporter ce que l'on ramasse, et de quoi miser au casino.

use world::glam::Vec3;

use crate::play::Game;
use crate::prizes::What;
use crate::*;

/// Le nombre de cases.
pub const BAG: usize = 6;
/// Temps au bout duquel ce que l'on a rangé réapparaît là où on l'avait pris.
const REFILL: f32 = 120.0;
/// Entre deux fouilles : un double appui ne vide pas deux cases.
const RUMMAGE: f32 = 0.2;

impl Make {
    /// Tient dans une case : ni ce qui pèse, ni ce qui bêle ou griffe, ni ce qui n'existe qu'une fois.
    pub fn stows(self) -> bool {
        self.item.portable()
            && !self.heavy()
            && !self.item.cat()
            && !matches!(
                self.item,
                Item::GoldHen | Item::HeartCube | Item::Idol | Item::Boombox | Item::Gnome | Item::Teddy | Item::BigButton | Item::Dot
            )
    }
    /// Gagné ou acheté au casino : cela ne disparaît pas parce qu'on l'a posé un instant.
    fn prize(self) -> bool {
        prizes::rank(What::Item(self.item)).is_some()
    }
    /// Ce que le casino en donnerait, en boutons.
    pub fn worth(self) -> u16 {
        if let Some(f) = self.fish {
            return match f.kind().rank {
                Rank::Junk => 1,
                Rank::Common => 2,
                Rank::Fair => 4,
                Rank::Rare => 9,
                Rank::Legend => 25,
            };
        }
        match self.item {
            Item::Pie | Item::Hen | Item::Horn => 3,
            Item::Shovel | Item::Bucket | Item::Cowbell | Item::Rocket | Item::Underpants | Item::Fish => 2,
            Item::TopHat | Item::Kepi => 6,
            Item::Popper | Item::MooBox => 3,
            Item::Umbrella | Item::Flute => 6,
            Item::Disco | Item::Teddy => 12,
            Item::Wand => 25,
            Item::BigButton => 40,
            _ => 1,
        }
    }
}

impl Game {
    /// Range ce que l'on tient.
    pub(crate) fn pocket(&mut self, id: PlayerId) {
        let Some(prop) = self.player(id).filter(|p| p.info.bag.len() < BAG).and_then(|p| p.info.hold) else { return };
        let Some(make) = self.prop(prop).map(|p| p.make()).filter(|m| m.stows()) else { return };
        if self.lent(prop) {
            return self.keep_off(id);
        }
        self.vanish(prop, REFILL);
        if let Some(p) = self.player_mut(id) {
            p.info.bag.push(make);
        }
        self.tell(To::All, Event::Bag { player: id, out: false });
    }

    /// Ce que Basile a prêté pour son défi, il le reprendra.
    pub(crate) fn keep_off(&mut self, id: PlayerId) {
        self.tell(To::One(id), Event::Notice("Cette pelle est prêtée : Basile les a comptées.".into()));
    }

    /// Ressort `make` de la case `k`. Les mains prises, on échange, si ce que l'on tient veut bien prendre sa place.
    pub(crate) fn unpack(&mut self, id: PlayerId, k: u8, make: Make) {
        let now = self.now;
        let Some(p) = self.player_mut(id).filter(|p| p.info.carry.is_none() && p.info.ride.is_none() && !p.info.rod) else { return };
        if now < p.rummage || p.info.bag.get(k as usize) != Some(&make) {
            return;
        }
        // Derrière celui qui pédale, on a besoin de ses deux mains.
        if matches!(p.info.seat, Some(Seat::Rack(_))) {
            return self.tell(To::One(id), Event::Notice("Sur un porte-bagages, on se tient !".into()));
        }
        p.rummage = now + RUMMAGE;
        let (hold, at) = (p.info.hold, p.at);
        if hold.is_some_and(|h| self.lent(h)) {
            return self.keep_off(id);
        }
        let held = hold.and_then(|h| self.prop(h)).map(|p| p.make());
        if held.is_some_and(|m| !m.stows()) {
            self.tell(To::One(id), Event::Notice("Les mains sont prises, et ça n'entrera jamais dans la besace.".into()));
            return;
        }
        if let Some(prop) = hold {
            self.vanish(prop, REFILL);
        }
        if let Some(p) = self.player_mut(id) {
            match held {
                Some(m) => p.info.bag[k as usize] = m,
                None => drop(p.info.bag.remove(k as usize)),
            }
        }
        let at = at + Vec3::Y;
        let prop = if make.prize() { self.spawn_kept(make, at, 0.0) } else { self.spawn_passing(make, at, 0.0) };
        self.take(id, prop);
        self.tell(To::All, Event::Bag { player: id, out: true });
    }

    /// Donne quelque chose : dans la besace s'il y a de la place, sinon à ses pieds, où cela attendra jusqu'au soir.
    pub(crate) fn give(&mut self, id: PlayerId, make: Make) {
        let Some(p) = self.player_mut(id) else { return };
        if make.stows() && p.info.bag.len() < BAG {
            p.info.bag.push(make);
            return;
        }
        let (at, yaw) = (p.at, p.yaw);
        let at = self.before(at + Vec3::Y * 0.8, yaw, make.reach());
        self.spawn_kept(make, at, yaw);
    }
}
