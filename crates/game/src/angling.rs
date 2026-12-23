//! La pêche, côté hôte : où tombe le bouchon, ce qui mord, et ce que l'on en fait.
//!
//! Lancer, ferrer et ramener se décident chez celui qui pêche ; l'hôte tire l'espèce au sort et vérifie les délais.

use std::sync::Mutex;

use world::Island;
use world::glam::{Vec2, Vec3, vec2, vec3};
use world::island::LAKE;
use world::phys::GRAVITY;

use crate::fish::{FISH, Fight, Fish, Luck, REACH, Rank, Water, flight, id as species, lob, tip};
use crate::folk::Who;
use crate::offers::ARM;
use crate::play::{Game, flat};
use crate::*;

/// Pour les essais : la prochaine touche sera de cette espèce.
pub static LURED: Mutex<Option<u8>> = Mutex::new(None);

/// Un banc de poissons reste en place le quart de ce temps, multiplié par quatre bancs.
const SHOAL: f32 = 9.0;
/// On pêche dans un banc si le bouchon tombe à cette distance de son milieu.
const IN_SHOAL: f32 = 3.4;

/// Un bouchon à l'eau, et ce qui l'attend.
pub(crate) struct Cast {
    pub(crate) at: Vec3,
    /// D'où l'on pêche : on ne se promène pas avec une ligne à l'eau.
    stood: Vec3,
    fish: Fish,
    /// Les petites touches qui ne sont rien, la vraie, et l'instant où il s'en va.
    nibbles: Vec<f32>,
    bite: f32,
    gone: f32,
    /// Ferré, et depuis quand.
    hooked: Option<f32>,
}

/// Là où un banc peut frétiller : de l'eau que l'on atteint depuis le bord.
pub(crate) fn shoal_spots(island: &Island) -> Vec<Vec2> {
    let mut all = vec![];
    for (i, j) in (-32..=32).flat_map(|i| (-32..=32).map(move |j| (i, j))) {
        let p = vec2(i as f32, j as f32) * 5.0;
        let deep = |q: Vec2| Water::at(island, vec3(q.x, 0.0, q.y)).is_some_and(|(_, y)| island.ground(q.x, q.y) < y - 1.0);
        let shore = |q: Vec2| {
            let y = island.ground(q.x, q.y);
            island.water(q.x, q.y).is_none() && y < 5.0
        };
        let ring = |r: f32| (0..12).map(move |k| p + Vec2::from_angle(k as f32 * 0.524) * r);
        if deep(p) && ring(2.0).all(deep) && (ring(13.0).any(shore) || p.distance(vec2(6.0, 98.0)) < 16.0) {
            all.push(p);
        }
    }
    all
}

impl Game {
    // ------------------------------------------------------------- la canne

    /// Sort la canne, ou la range. Ce que l'on avait en main sert d'appât, si ça se mange.
    pub(crate) fn rod(&mut self, id: PlayerId, on: bool) {
        if !on {
            return self.stow(id);
        }
        let Some(p) = self.player(id) else { return };
        if p.info.rod || p.stance == Stance::Swim || p.info.carry.is_some() || p.info.ride.is_some() {
            return;
        }
        if let Some(prop) = p.info.hold {
            let bait = self.prop(prop).filter(|q| q.edible() && !q.heavy()).map(|q| q.item);
            if let Some(item) = bait {
                self.vanish(prop, 45.0);
                self.tell(To::One(id), Event::Notice(format!("Au bout de l'hameçon : {}.", item.name())));
                if let Some(p) = self.player_mut(id) {
                    p.info.bait = Some(item);
                }
            } else {
                self.drop_held(id, Vec3::ZERO);
            }
        }
        if let Some(p) = self.player_mut(id) {
            (p.info.rod, p.info.seat) = (true, None);
            // Faute de mieux, un ver de terre.
            if p.info.bait.is_none() && p.info.worms > 0 {
                p.info.worms -= 1;
                p.info.bait = Some(Item::Worm);
            }
        }
    }

    pub(crate) fn stow(&mut self, id: PlayerId) {
        if let Some(p) = self.player_mut(id) {
            (p.info.rod, p.info.line, p.cast) = (false, None, None);
        }
    }

    /// Lance le bouchon vers un endroit. Il vole pour de bon, et accroche ce qu'il touche.
    pub(crate) fn cast(&mut self, id: PlayerId, to: [f32; 3]) {
        let to = Vec3::from(to);
        // Ranger puis ressortir la canne ne fait pas revenir le bouchon plus vite.
        let flying = self.shots.iter().any(|s| s.shot == Shot::Lure && s.by == id as BodyId);
        let Some(p) = self.player_mut(id) else { return };
        let idle = p.info.line.is_none_or(|l| l.pull == Pull::Wait);
        if !p.info.rod || !idle || p.airborne() || p.stance == Stance::Swim || !to.is_finite() || flying {
            return;
        }
        let from = tip(p.at, p.yaw);
        let gap = flat(to) - flat(from);
        let far = gap.length().clamp(1.5, REACH);
        let aim = flat(from) + gap.normalize_or(Vec2::Y) * far;
        let to = vec3(aim.x, to.y.clamp(p.at.y - 25.0, p.at.y + 8.0), aim.y);
        p.cast = None;
        p.info.line = Some(Line { at: from.to_array(), pull: Pull::Fly });
        self.shoot(id as BodyId, Shot::Lure, from, lob(from, to, Shot::Lure.fall(), flight(far)));
    }

    /// Le bouchon est arrivé quelque part.
    pub(crate) fn lure_lands(&mut self, id: PlayerId, end: Vec3, (player, folk, prop): (Option<PlayerId>, Option<usize>, Option<BodyId>)) {
        let Some(p) = self.player_mut(id).filter(|p| p.info.rod && p.info.line.is_some_and(|l| l.pull == Pull::Fly)) else { return };
        p.info.line = None;
        let stood = p.at;
        // Déplacé ailleurs pendant que le bouchon volait.
        if flat(stood).distance(flat(end)) > REACH + 4.0 {
            return;
        }
        if let Some(o) = player {
            return self.hook_friend(id, o);
        }
        if let Some(k) = folk {
            return self.hook_folk(id, k);
        }
        if let Some(prop) = prop {
            return self.hook_prop(id, prop);
        }
        let Some((water, at)) = Water::under(&self.island, end) else {
            let line = *self.dice.pick(&["Rien ne mord au sec.", "Un caillou. Belle bête.", "Il paraît que ça marche mieux dans l'eau."]);
            return self.tell(To::One(id), Event::Notice(line.into()));
        };
        self.tell(To::All, Event::Plop { at: at.to_array() });
        let contest = self.flash.as_ref().is_some_and(|f| f.kind == FlashKind::Fishing);
        let shoal = self.fix.shoals.iter().any(|s| vec2(s[0] as f32, s[1] as f32).distance(flat(at)) < IN_SHOAL);
        let dusk = !(0.13..0.5).contains(&self.phase);
        let Some((bait, carps)) = self.player(id).map(|p| (p.info.bait, p.carps)) else { return };
        let mut fish = Fish::draw(&Luck { water, dusk, shoal, bait, carps }, &mut self.dice);
        if let Some(k) = LURED.lock().ok().and_then(|mut l| l.take()) {
            fish = Fish::sized(k, self.dice.next());
        }
        let mut wait = 2.2 + self.dice.next() * 6.0;
        for (fast, by) in [(shoal, 0.45), (bait.is_some(), 0.75), (contest, 0.55)] {
            wait *= if fast { by } else { 1.0 };
        }
        // De fausses alertes : qui ferre trop tôt ne ramène qu'un hameçon.
        let nibbles = (0..self.dice.index(3)).map(|_| self.now + wait * (0.25 + self.dice.next() * 0.55)).collect();
        let bite = self.now + wait.max(1.1);
        let gone = bite + if fish.kind().rank >= Rank::Rare { 0.95 } else { 1.25 };
        if let Some(p) = self.player_mut(id) {
            p.info.line = Some(Line { at: at.to_array(), pull: Pull::Wait });
            p.cast = Some(Cast { at, stood, fish, nibbles, bite, gone, hooked: None });
        }
    }

    /// Tire d'un coup sec : à temps, trop tôt, ou juste pour relancer ailleurs.
    pub(crate) fn strike(&mut self, id: PlayerId) {
        let now = self.now;
        let seed = (self.dice.next() * 16_000_000.0) as u32;
        let Some(p) = self.player_mut(id) else { return };
        let Some(c) = p.cast.as_mut().filter(|c| c.hooked.is_none()) else { return };
        if now >= c.bite {
            c.hooked = Some(now);
            let (fish, at) = (c.fish, c.at);
            (p.info.line, p.info.bait) = (Some(Line { at: at.to_array(), pull: Pull::Fight }), None);
            return self.tell(To::One(id), Event::Hooked { fish, seed });
        }
        // Il goûtait seulement.
        let fooled = c.nibbles.iter().any(|t| *t <= now && now - t < 1.0);
        (p.cast, p.info.line) = (None, None);
        if fooled {
            self.tell(To::One(id), Event::Notice("Trop tôt ! Il goûtait seulement.".into()));
        }
    }

    /// Fin du combat, constatée par celui qui tenait la canne.
    pub(crate) fn land(&mut self, id: PlayerId, won: bool) {
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        let Some((c, since)) = p.cast.take_if(|c| c.hooked.is_some()).and_then(|c| Some((c.fish, c.hooked?))) else { return };
        p.info.line = None;
        if won && now - since > Fight::quickest(c) * 0.9 {
            self.catch(id, c);
        }
    }

    fn catch(&mut self, id: PlayerId, fish: Fish) {
        let kind = fish.kind();
        let scoring = self.scoring();
        let before = self.best_fish;
        let best = !fish.junk() && before.is_none_or(|b| fish.cm > b.1.cm);
        let record = best && before.is_some();
        if best {
            self.best_fish = Some((id, fish));
        }
        let contest = self.flash.as_ref().is_some_and(|f| f.kind == FlashKind::Fishing) && !fish.junk();
        let Some(p) = self.player_mut(id) else { return };
        let at = p.at;
        let new = p.info.fish & (1 << fish.k) == 0;
        let points = if scoring { kind.rank.points() * if new { 2 } else { 1 } + if record { 30 } else { 0 } } else { 0 };
        p.info.fish |= 1 << fish.k;
        p.info.score += points;
        if !fish.junk() {
            p.tally.fish += 1;
            p.tally.biggest = p.tally.biggest.max(f32::from(fish.cm));
        }
        if fish.is(species::CARP) {
            p.carps += 1;
        }
        if contest {
            p.flash = p.flash.max(u32::from(fish.cm));
        }
        self.stow(id);
        let prop = self.spawn_fish(fish, at + Vec3::Y, 0.0);
        self.take(id, prop);
        self.tell(To::All, Event::Catch { player: id, fish, points, new, record });
        match fish.k as usize {
            species::GOLD => self.gild(id, 2),
            species::COIN => self.gild(id, 1),
            species::BULLE => self.crime(id, Prank::MayorFish, at),
            species::GLUTTON => self.crime(id, Prank::Glutton, at),
            species::DRAGON => {
                if let Some(p) = self.player_mut(id) {
                    p.carps = 0;
                }
            }
            species::BOTTLE => {
                let todo: Vec<_> = PRANKS.iter().filter(|e| !self.has(id, e.prank)).map(|e| e.hint).collect();
                let hint = if todo.is_empty() { "Bravo. Tu as tout fait. Va te coucher." } else { *self.dice.pick(&todo) };
                self.tell(To::One(id), Event::Read { title: "Un message dans la bouteille".into(), text: format!("« {hint} »") });
            }
            _ => {}
        }
    }

    // -------------------------------------------- ce qui n'est pas un poisson

    /// Un copain au bout de la ligne : son chapeau vient tout seul ; sans chapeau, c'est lui qui vient.
    fn hook_friend(&mut self, id: PlayerId, other: PlayerId) {
        let Some((me, him)) = self.player(id).zip(self.player(other)).map(|(p, q)| (p.at, q.at)) else { return };
        if self.swap_hat(id, other) {
            self.tell(To::One(other), Event::Notice("Votre chapeau s'envole ! Au bout d'un hameçon !".into()));
            return self.crime(id, Prank::HookHat, him);
        }
        self.let_go(other);
        self.fling(other, self.pull(him, me), 0.9, Some((id, false)));
        self.tell(To::One(other), Event::Notice("Vous avez mordu à l'hameçon.".into()));
        self.crime(id, Prank::HookFriend, him);
    }

    fn hook_folk(&mut self, id: PlayerId, k: usize) {
        let Some(me) = self.player(id).map(|p| p.at) else { return };
        let (who, at) = (self.folk[k].who, self.folk[k].walker.at);
        if self.folk[k].hat.is_some_and(|h| h.as_item().is_some()) {
            self.stow(id);
            self.snatch(id, k);
            return self.crime(id, Prank::HookHat, at);
        }
        let line = *self.dice.pick(&["Aïe ! Ma manche !", "Mais… je ne suis pas un poisson !", "On me tire ! ON ME TIRE !"]);
        self.say(who.body(), line);
        self.shove(k, id, self.pull(at, me), 0.9);
        self.alarm(id, Some(who), true);
    }

    fn hook_prop(&mut self, id: PlayerId, prop: BodyId) {
        let Some((q, me)) = self.prop(prop).zip(self.player(id)).map(|(q, p)| ((q.item, q.at, q.brain.yaw), p.at)) else { return };
        let (item, at, yaw) = q;
        if matches!(item, Item::Cow | Item::Boulder) {
            let text = if item == Item::Cow { "Elle ne bouge pas. Elle vous juge." } else { "C'est un rocher. Ça tient bien, un rocher." };
            return self.tell(To::One(id), Event::Notice(text.into()));
        }
        if self.players.iter().any(|p| p.info.ride == Some(prop)) {
            return;
        }
        self.release_at(prop, at + Vec3::Y * 0.12, self.pull(at, me), yaw, Some(id));
        if let Some(q) = self.prop_mut(prop) {
            // Ça ne s'écrase pas à l'arrivée : c'est attrapé, pas lancé.
            q.flying = None;
        }
        self.pinch(id, prop, at);
    }

    /// De quoi voler jusqu'aux pieds de celui qui tire.
    fn pull(&self, from: Vec3, me: Vec3) -> Vec3 {
        let gap = flat(from) - flat(me);
        let near = flat(me) + gap.normalize_or(Vec2::Y) * gap.length().min(1.5);
        lob(from, vec3(near.x, me.y + 0.4, near.y), GRAVITY, 0.6 + gap.length() * 0.022)
    }

    /// Une joue, un poisson, de l'élan.
    pub(crate) fn slap(&mut self, id: PlayerId, body: BodyId) {
        let now = self.now;
        let Some(to) = self.whereabouts(body).filter(|_| body < PROPS && body != id as BodyId) else { return };
        if body < FOLK && !self.player(body as PlayerId).is_some_and(|p| p.info.online && p.info.by.is_none()) {
            return;
        }
        let armed = self.player(id).and_then(|p| p.info.hold).and_then(|h| self.prop(h)).is_some_and(|p| p.make().slaps());
        if !armed || !self.close(id, to, ARM) {
            return;
        }
        let Some(p) = self.player_mut(id).filter(|p| now > p.jab + 0.45) else { return };
        p.jab = now;
        let at = p.at;
        let out = (flat(to) - flat(at)).normalize_or(Vec2::Y);
        let cheek = ((at + to) * 0.5 + Vec3::Y * 1.05).to_array();
        self.tell(To::All, Event::Punch { by: id, at: cheek, hit: true });
        self.tell(To::All, Event::Slap { by: id, at: cheek });
        if body < FOLK {
            self.bash(body as PlayerId, id, out);
        } else {
            self.bash_folk((body - FOLK) as usize, id, out);
        }
        self.crime(id, Prank::FishSlap, at);
    }

    // ---------------------------------------------------------- l'ardoise

    /// Firmin y écrit une devinette. Qui rapporte la réponse repart avec des boutons.
    pub(crate) fn slate(&mut self, id: PlayerId) {
        let order = self.fix.order;
        let held = self.player(id).and_then(|p| p.info.hold).and_then(|h| Some((h, self.prop(h)?.fish?)));
        if let Some((prop, fish)) = held.filter(|(_, f)| f.k == order) {
            self.vanish(prop, 0.0);
            self.fix.order = Fish::order(&mut self.dice, order);
            self.gild(id, 3);
            self.reward(id, 150, "La commande de Firmin");
            let thanks = format!("{} ! Exactement ce qu'il me fallait. Tiens, trois boutons.", fish.kind().title());
            return self.say(Who::Firmin.body(), thanks);
        }
        let clue = FISH[order as usize % FISH.len()].clue;
        let best = self.best_fish.and_then(|(who, f)| Some((self.player(who)?.info.name.clone(), f)));
        let best = best.map_or("Record du jour : à prendre !".into(), |(name, f)| {
            format!("Record du jour : {}, {}, par {name}.", f.kind().plain(), f.size())
        });
        let text = format!("RECHERCHÉ : « {clue} »\nTrois boutons dorés à qui le rapporte ici.\n{best}");
        self.tell(To::One(id), Event::Read { title: "L'ardoise de Firmin".into(), text });
    }

    // ------------------------------------------------------- à chaque pas

    pub(crate) fn mind_angling(&mut self) {
        let now = self.now;
        if now > self.shoal_next {
            self.shoal_next = now + SHOAL;
            let k = (now / SHOAL) as usize % self.fix.shoals.len();
            self.move_shoal(k);
        }
        let mut tell = vec![];
        for p in &mut self.players {
            if !p.info.rod {
                continue;
            }
            let i = &p.info;
            let id = i.id;
            let busy = i.hold.is_some() || i.carry.is_some() || i.by.is_some() || i.ride.is_some() || i.seat.is_some();
            if busy || i.fx == Some(Fx::Snowman) || p.stance == Stance::Swim {
                (p.info.rod, p.info.line, p.cast) = (false, None, None);
                continue;
            }
            let Some(c) = &mut p.cast else { continue };
            // On ne pêche ni en courant ni en volant.
            let left = p.at.distance(c.stood) > 2.6;
            if left || c.hooked.is_some_and(|t| now - t > 80.0) {
                (p.info.line, p.cast) = (None, None);
                continue;
            }
            if c.hooked.is_some() {
                continue;
            }
            if c.nibbles.iter().any(|t| *t <= now && now < t + STEP) {
                tell.push((To::All, Event::Nibble { player: id }));
            }
            if now > c.gone + 0.25 {
                (p.info.line, p.info.bait, p.cast) = (None, None, None);
                tell.push((To::One(id), Event::Notice("Il est parti avec l'appât. Et votre dignité.".into())));
            } else if now >= c.bite && p.info.line.is_some_and(|l| l.pull == Pull::Wait) {
                p.info.line = Some(Line { at: c.at.to_array(), pull: Pull::Bite });
                tell.push((To::All, Event::Bite { player: id }));
            }
        }
        for (to, e) in tell {
            self.tell(to, e);
        }
    }

    /// Les bancs changent d'endroit chacun leur tour : un près du ponton, un dans le lac, les autres n'importe où.
    fn move_shoal(&mut self, k: usize) {
        let near = |p: &&Vec2| match k {
            0 => p.distance(vec2(6.0, 98.0)) < 22.0,
            1 => p.distance(LAKE) < 11.0,
            _ => true,
        };
        let all: Vec<Vec2> = self.shoal_spots.iter().filter(near).copied().collect();
        if !all.is_empty() {
            let p = *self.dice.pick(&all) + vec2(self.dice.range(-1.5, 1.5), self.dice.range(-1.5, 1.5));
            self.fix.shoals[k] = [p.x.round() as i16, p.y.round() as i16];
        }
    }

    /// Une nouvelle journée : des bancs, une commande, et tous les records à battre.
    pub(crate) fn stock_waters(&mut self) {
        for k in 0..self.fix.shoals.len() {
            self.move_shoal(k);
        }
        self.fix.order = Fish::order(&mut self.dice, u8::MAX);
        self.best_fish = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoals_stay_within_a_cast_of_the_shore() {
        let island = Island::new();
        let all = shoal_spots(&island);
        assert!(all.len() > 60, "{}", all.len());
        assert!(all.iter().any(|p| p.distance(LAKE) < 11.0) && all.iter().any(|p| p.distance(vec2(6.0, 98.0)) < 22.0));
        // Chaque eau de l'île existe quelque part, et la mer froide se pêche.
        let has = |w: Water| all.iter().any(|p| Water::at(&island, vec3(p.x, 0.0, p.y)).is_some_and(|x| x.0 == w));
        assert!(has(Water::Cold) && has(Water::Lake) && has(Water::Shore), "{:?}", all.len());
    }
}
