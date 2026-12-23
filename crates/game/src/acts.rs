//! Ce qu'un joueur demande, et ce que la partie en fait. Tout est revérifié ici : distance, mains libres, tour de rôle.

use world::glam::{Vec2, Vec3, vec3};
use world::lift;
use world::signs::HOME;

use crate::eggs::monolith;
use crate::folk::Who;
use crate::offers::{ARM, BOARD, seats};
use crate::play::{Game, Later, Player, flat};
use crate::quiz::Topic;
use crate::secrets::SECRETS;
use crate::*;

/// Marge laissée au réseau quand on vérifie une distance.
const SLACK: f32 = 1.6;
/// Temps au bout duquel quelqu'un passe derrière et remet la statue et l'épouvantail en ordre.
const TIDY: f32 = 150.0;
/// Descendre d'une cabine de plus haut que ça, c'est une bêtise.
const PLUNGE: f32 = 9.0;

fn aim(dir: [f32; 3]) -> Option<Vec3> {
    let d = Vec3::from(dir);
    (d.is_finite() && d.length_squared() > 0.01).then(|| d.normalize())
}

impl Game {
    pub(crate) fn close(&self, id: PlayerId, at: Vec3, reach: f32) -> bool {
        self.player(id).is_some_and(|p| flat(p.at).distance(flat(at)) < reach + SLACK && (p.at.y - at.y).abs() < reach.max(2.2) + SLACK)
    }

    pub fn act(&mut self, id: PlayerId, act: Act) {
        let now = self.now;
        // Ce que l'on peut faire même porté, sonné ou changé en bonhomme de neige.
        match act {
            Act::Looks(name, looks) => {
                let name = self.naming(id, &name);
                if let Some(p) = self.player_mut(id) {
                    p.info.name = name;
                    p.dress(looks);
                }
                self.resign(id);
                return;
            }
            Act::Trunk(won) => {
                if let Some(p) = self.player_mut(id) {
                    p.info.trunk |= won & prizes::ALL;
                }
                return;
            }
            Act::Answer(k) => return self.answer(id, k),
            Act::Start(minutes) => {
                if id == 0 && self.stage == Stage::Lobby {
                    self.start(minutes.min(60));
                }
                return;
            }
            Act::Skip(day) => {
                if id == 0 && day == self.day {
                    self.skip();
                }
                return;
            }
            Act::Lobby => {
                if id == 0 && self.stage != Stage::Lobby {
                    self.back_to_lobby();
                }
                return;
            }
            Act::Score { game, points, tag } => return self.score(id, game, points, &tag),
            Act::Mail(text) => return self.mail(id, &text),
            Act::Chat(text) => return self.chat(id, &text),
            Act::Whisper(k) => return self.hear(id, k),
            Act::Wiggle => return self.wiggle(id),
            Act::Found(k) => {
                let known = match k as usize {
                    secret::KONAMI | secret::MOON => true,
                    secret::HOME => self.driven(id).is_some_and(|d| d.1.bike()),
                    secret::SLIDE => self.driven(id).is_some_and(|d| d.1 == Item::Kart),
                    _ => false,
                };
                if known {
                    self.wink(id, k as usize);
                }
                return;
            }
            _ => {}
        }
        if matches!(self.stage, Stage::Ceremony(_)) {
            if let Act::Emote(e) = act {
                self.tell(To::All, Event::Emote { player: id, emote: e });
            }
            return;
        }
        let Some(p) = self.player(id).filter(|p| p.free(now)) else { return };
        let (at, yaw) = (p.at, p.yaw);
        let ahead = vec3(yaw.sin(), 0.0, yaw.cos());
        match act {
            Act::Grab(body) if body < FOLK => self.lift(id, body as PlayerId),
            Act::Grab(body) => self.grab(id, body),
            Act::Drop => {
                if let Some(c) = self.player(id).and_then(|p| p.info.carry) {
                    self.release(c);
                } else {
                    self.drop_held(id, Vec3::ZERO);
                }
            }
            Act::Throw { dir, power } => {
                let Some(dir) = aim(dir) else { return };
                let power = if power.is_finite() { power.clamp(0.0, 1.0) } else { 0.0 };
                self.throw(id, dir, power);
            }
            Act::Eat => self.eat(id),
            Act::Wear => self.wear(id),
            Act::Dress(body) => self.dress(id, body),
            Act::Use(place) => self.use_place(id, place),
            Act::Talk(body) => {
                let k = body.wrapping_sub(FOLK) as usize;
                if self.folk.get(k).is_some_and(|f| self.close(id, f.walker.at, ARM)) {
                    self.talk(id, k);
                }
            }
            Act::Punch { dir } => self.punch(id, aim(dir).unwrap_or(ahead)),
            Act::Snowball { dir } => {
                let Some(dir) = aim(dir) else { return };
                let Some(p) = self.player_mut(id).filter(|p| p.info.snow > 0 && p.info.carry.is_none()) else { return };
                p.info.snow -= 1;
                let vel = dir * Shot::Snow.speed() + Vec3::Y * 2.0;
                self.shoot(id as BodyId, Shot::Snow, at + Vec3::Y * 1.05 + ahead * 0.35, vel);
            }
            Act::Energy { dir } => {
                let Some(dir) = aim(dir) else { return };
                let Some(p) = self.player_mut(id).filter(|p| now > p.charged + 4.0 && p.info.carry.is_none()) else { return };
                p.charged = now;
                self.shoot(id as BodyId, Shot::Energy, at + Vec3::Y * 0.8 + ahead * 0.5, dir * Shot::Energy.speed());
                self.wink(id, secret::ENERGY);
            }
            Act::Sit(seat) => self.sit(id, seat),
            Act::Dial { desk, signs } => self.dial(id, desk, signs),
            Act::Cross(k) => self.cross(id, k),
            Act::Bump(k) => self.bump(id, k),
            Act::Snatch(body) if body < FOLK => {
                let there = |q: &&Player| q.info.id != id && q.info.online && !self.hidden(q.info.id);
                let Some(q) = self.player(body as PlayerId).filter(there) else { return };
                if self.close(id, q.at, ARM) && self.swap_hat(id, body as PlayerId) {
                    self.tell(To::One(body as PlayerId), Event::Notice("Votre chapeau ! Rattrapez-le !".into()));
                }
            }
            Act::Snatch(body) => {
                let k = body.wrapping_sub(FOLK) as usize;
                let free = self.player(id).is_some_and(|p| p.info.hold.is_none() && p.info.carry.is_none());
                if free && self.folk.get(k).is_some_and(|f| self.close(id, f.walker.at, ARM)) {
                    self.snatch(id, k);
                }
            }
            Act::Pet(body) => self.pet(id, body),
            Act::Ride(body) => self.mount(id, body),
            Act::Ring => self.honk(id),
            Act::Emote(emote) => self.emote(id, emote),
            Act::Stop => {
                if let Some(p) = self.player_mut(id) {
                    p.info.ride = None;
                }
            }
            Act::Rod(on) => self.rod(id, on),
            Act::Cast { to } => self.cast(id, to),
            Act::Strike => self.strike(id),
            Act::Land(won) => self.land(id, won),
            Act::Slap(body) => self.slap(id, body),
            Act::Dig => self.dig(id),
            Act::Sculpt => self.sculpt(id),
            Act::Trample => self.trample(id),
            Act::Tune(body, k) => self.tune(id, body, k),
            Act::Stow => self.pocket(id),
            Act::Unpack(k, make) => self.unpack(id, k, make),
            Act::Bet { on, wager } => self.bet(id, on, wager),
            Act::Unbet => self.unbet(id),
            Act::Roll => self.hurry(id),
            Act::Pull { k, wager } => self.play_slot(id, k, wager),
            Act::Shop { k, prize } => self.shop(id, k, prize),
            Act::PutOn(k) => self.put_on(id, k),
            _ => {}
        }
    }

    // ------------------------------------------------------- entre sacripants

    /// Prend le chapeau de quelqu'un. Contre un chapeau acheté, on laisse le sien.
    pub(crate) fn swap_hat(&mut self, id: PlayerId, other: PlayerId) -> bool {
        let Some(hat) = self.player_mut(other).and_then(|q| q.bare()) else { return false };
        // Un lot, pris à qui a encore le sien dessous : on garde le sien aussi, et le butin se porte par-dessus.
        let spare = hat.as_item().is_none() && self.player(other).is_some_and(|q| q.own.is_some());
        if spare && self.player(id).is_some_and(|p| p.own.or(p.lot).is_some()) {
            self.doff(id);
            if let Some(p) = self.player_mut(id) {
                p.tally.hats += 1;
                p.cover(Some(hat));
            }
            return true;
        }
        let left = self.don(id, hat);
        if let Some(q) = self.player_mut(other).filter(|q| left.is_some() && q.own.is_none()) {
            q.possess(left);
        }
        true
    }

    /// Soulève un copain.
    fn lift(&mut self, id: PlayerId, other: PlayerId) {
        let now = self.now;
        let Some(q) = self.player(other).filter(|q| other != id && self.in_reach(q)) else { return };
        let busy = self.player(id).is_none_or(|p| p.info.hold.is_some() || p.info.carry.is_some() || p.info.ride.is_some());
        if busy || !self.close(id, q.at, ARM) {
            return;
        }
        // Celui qu'on soulève lâche tout, y compris celui qu'il portait.
        self.let_go(other);
        if let Some(q) = self.player_mut(other) {
            (q.info.by, q.wiggle, q.carried_since) = (Some(id), 0, now);
        }
        if let Some(p) = self.player_mut(id) {
            (p.info.carry, p.info.seat) = (Some(other), None);
        }
    }

    /// Repose celui qu'on porte, devant celui qui porte.
    pub(crate) fn release(&mut self, carried: PlayerId) {
        let Some(by) = self.player_mut(carried).and_then(|p| p.info.by.take()) else { return };
        let Some(q) = self.player_mut(by) else { return };
        q.info.carry = None;
        let (at, yaw) = (q.at, q.yaw);
        let dir = vec3(yaw.sin(), 0.0, yaw.cos());
        let room = self.scene.sweep(at + Vec3::Y * 0.8, dir, 0.3, 1.1);
        let down = at + dir * room;
        let y = self.scene.floor(down).unwrap_or(at.y);
        self.teleport(carried, vec3(down.x, y.max(at.y - 2.0), down.z), yaw);
    }

    fn wiggle(&mut self, id: PlayerId) {
        let Some(p) = self.player_mut(id).filter(|p| p.info.by.is_some()) else { return };
        p.wiggle += 1;
        if p.wiggle < 8 {
            return;
        }
        let by = p.info.by;
        self.release(id);
        // Libéré d'un coup de reins : celui qui portait en perd l'équilibre.
        if let Some(by) = by {
            self.stun(by, 0.8);
        }
    }

    fn throw(&mut self, id: PlayerId, dir: Vec3, power: f32) {
        let Some(p) = self.player(id) else { return };
        let (at, vel) = (p.at, p.vel);
        if let Some(other) = p.info.carry {
            let push = dir * (9.0 + 10.0 * power) + Vec3::Y * (4.0 + 2.5 * power) + vel * 0.4;
            if let Some(q) = self.player_mut(other) {
                q.info.by = None;
            }
            if let Some(p) = self.player_mut(id) {
                p.info.carry = None;
                p.tally.throws += 1;
            }
            self.tell(To::All, Event::Throw { player: id });
            self.fling(other, push, 0.9, Some((id, true)));
            self.crime(id, Prank::ThrowFriend, at);
            return;
        }
        let Some((item, heavy)) = p.info.hold.and_then(|h| self.prop(h)).map(|p| (p.item, p.heavy())) else { return };
        let strength = if heavy { 0.62 } else { 1.0 };
        let push = dir * (6.0 + 13.0 * power) * strength + Vec3::Y * (2.2 + 1.6 * power) + vec3(vel.x, 0.0, vel.z) * 0.6;
        self.drop_held(id, push);
        self.tell(To::All, Event::Throw { player: id });
        if item == Item::Sheep {
            self.alarm(id, Some(Who::Odile), false);
        }
    }

    fn punch(&mut self, id: PlayerId, dir: Vec3) {
        let now = self.now;
        let Some(p) =
            self.player_mut(id).filter(|p| now > p.jab + 0.32 && p.info.hold.is_none() && p.info.carry.is_none() && p.info.ride.is_none())
        else {
            return;
        };
        p.jab = now;
        let chest = p.chest();
        let out = flat(dir).normalize_or(Vec2::Y);
        let hits = |at: Vec3, wide: f32| {
            let gap = flat(at) - flat(chest);
            let d = gap.length();
            d < 1.9 + wide && (at.y - chest.y).abs() < 1.5 && (d < 0.7 || gap.dot(out) / d > 0.45)
        };
        let fist = (chest + vec3(out.x, 0.0, out.y) * 0.9).to_array();
        let others: Vec<_> =
            self.players.iter().filter(|q| q.info.id != id && self.in_reach(q) && hits(q.chest(), 0.0)).map(|q| q.info.id).collect();
        let folk: Vec<_> = (0..self.folk.len()).filter(|k| hits(self.folk[*k].walker.at + Vec3::Y * 0.7, 0.1)).collect();
        let props: Vec<_> =
            self.props.iter().filter(|q| q.there() && q.holder.is_none() && hits(q.at, q.reach() * 0.7)).map(|q| q.id).collect();
        let hit = !(others.is_empty() && folk.is_empty() && props.is_empty());
        self.tell(To::All, Event::Punch { by: id, at: fist, hit });
        self.shake(id, fist.into());
        for o in others {
            self.bash(o, id, out);
        }
        for k in folk {
            if let Some(p) = self.player_mut(id) {
                p.tally.punches += 1;
            }
            self.bash_folk(k, id, out);
        }
        for prop in props {
            let Some(q) = self.prop_mut(prop) else { continue };
            q.last = Some((id, now));
            let (item, body, hat, at) = (q.item, q.body, q.hat, q.at);
            if item == Item::Goose
                && let Some(hat) = hat
            {
                // Elle lâche le chapeau qu'elle avait pris, si quelqu'un a la tête à le porter.
                if hat.as_item().is_some() || self.player(id).is_some_and(|p| p.own.is_none()) {
                    if let Some(q) = self.prop_mut(prop) {
                        q.hat = None;
                    }
                    self.don(id, hat);
                }
                self.tell(To::All, Event::Honk { at: at.to_array(), item });
            }
            let push = if item.heavy() {
                3.0
            } else if item == Item::Cow || item == Item::Boulder {
                0.0
            } else {
                7.0
            };
            self.unpin(prop);
            self.scene.world.bodies[body].set_linvel(vec3(out.x * push, push * 0.5, out.y * push), true);
            if item == Item::Hen {
                self.anger_hens(id);
            }
            if item.cat() {
                self.spook(vec3(at.x - out.x, at.y, at.z - out.y), 3.0);
                self.tell(To::All, Event::Honk { at: at.to_array(), item });
            }
        }
    }

    /// Un coup bien senti ; au troisième, des étoiles.
    pub(crate) fn bash(&mut self, o: PlayerId, id: PlayerId, out: Vec2) {
        let now = self.now;
        if let Some(p) = self.player_mut(id) {
            p.tally.punches += 1;
        }
        let Some(q) = self.player_mut(o) else { return };
        q.tally.punched += 1;
        q.bashes.retain(|t| now - t < 4.0);
        q.bashes.push(now);
        let (at, ko) = (q.at, q.bashes.len() >= 3);
        self.fling(o, vec3(out.x * 7.0, 3.8, out.y * 7.0), 0.3, Some((id, false)));
        if ko {
            if let Some(q) = self.player_mut(o) {
                q.bashes.clear();
            }
            self.let_go(o);
            self.stun(o, 2.0);
            self.tell(To::All, Event::Ko { id: o as BodyId });
            self.crime(id, Prank::KnockOut, at);
        }
    }

    /// Une poule, passe encore. Cinq, et toutes les autres s'en mêlent.
    fn anger_hens(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        p.hens += 1;
        if p.hens < 5 {
            return;
        }
        p.hens = 0;
        let at = p.at;
        for k in 0..6 {
            let a = k as f32 * 1.047;
            let from = self.on_ground(at.x + a.sin() * 7.0, at.z + a.cos() * 7.0);
            self.spawn_fleeting(Item::Hen, from, a);
        }
        for p in self.props.iter_mut().filter(|p| p.item == Item::Hen && p.at.distance(at) < 40.0) {
            p.brain.after = Some((id, now + 14.0));
        }
        self.soon(15.0, Later::HensCalm);
        self.tell(To::One(id), Event::Notice("Les poules se souviennent. Les poules se vengent. COUREZ.".into()));
        self.wink(id, secret::HEN_REVENGE);
    }

    // ----------------------------------------------------------- les objets

    fn grab(&mut self, id: PlayerId, body: BodyId) {
        let Some(p) = self.prop(body) else { return };
        let (item, at) = (p.item, p.at);
        let busy = self.player(id).is_none_or(|q| q.info.carry.is_some() || q.info.ride.is_some());
        let ridden = self.players.iter().any(|q| q.info.ride == Some(body));
        if busy || ridden || p.holder.is_some() || !item.portable() || !self.close(id, at, ARM + p.reach() * 0.5) {
            return;
        }
        self.take(id, body);
        self.pinch(id, body, at);
        if item == Item::Shovel {
            self.whisper(id);
        }
    }

    /// Ce qu'il en coûte de prendre ceci là où c'était, à la main ou à l'hameçon.
    pub(crate) fn pinch(&mut self, id: PlayerId, body: BodyId, at: Vec3) {
        let Some(p) = self.prop_mut(body) else { return };
        let stolen = std::mem::replace(&mut p.stolen, true);
        // Ce qui sort d'une besace n'a jamais été sur un étal.
        let (item, stall, fresh) = (p.item, p.stall, !p.fleeting && at.distance(p.home) < 3.0);
        match item {
            Item::Pie if fresh => self.crime(id, Prank::StealPie, at),
            Item::Underpants if fresh => self.crime(id, Prank::StealUnderpants, at),
            Item::Idol if fresh => {
                self.wink(id, secret::IDOL);
                // Une seule boule à la fois, même si l'on repose l'idole pour la reprendre.
                if self.boulder.is_none() && !self.later.iter().any(|l| matches!(l.1, Later::Boulder { .. })) {
                    self.soon(1.4, Later::Boulder { by: id });
                }
            }
            Item::HeartCube => self.wink(id, secret::HEART_CUBE),
            Item::Sheep => {
                self.tell(To::All, Event::Bleat { id: body });
                self.alarm(id, Some(Who::Odile), false);
            }
            _ if stall && !stolen => {
                let five = self.player_mut(id).is_some_and(|q| {
                    q.stalls += 1;
                    q.stalls >= 5
                });
                if five {
                    self.crime(id, Prank::StallThief, at);
                } else {
                    self.alarm(id, Some(Who::Rosalie), false);
                }
            }
            _ => {}
        }
    }

    fn eat(&mut self, id: PlayerId) {
        let Some(p) = self.player(id) else { return };
        let (at, Some(prop)) = (p.at, p.info.hold) else { return };
        let Some((item, edible)) = self.prop(prop).map(|p| (p.item, p.edible())) else { return };
        if edible {
            self.vanish(prop, 45.0);
            self.tell(To::All, Event::Eat { player: id, item });
            if let Some(p) = self.player_mut(id) {
                p.tally.eaten += 1;
            }
            if item == Item::Pie {
                self.crime(id, Prank::EatPie, at);
            }
        } else if item.noisy() {
            self.tell(To::All, Event::Honk { at: at.to_array(), item });
            self.racket(id, at);
        } else if item == Item::Rocket {
            self.vanish(prop, 60.0);
            let ahead = self.player(id).map_or(Vec3::Z, |p| vec3(p.yaw.sin(), 0.0, p.yaw.cos()));
            let color = self.dice.index(6) as u8;
            self.tell(To::All, Event::Rocket { at: (at + ahead * 0.9).to_array(), color });
            self.crime(id, Prank::EarlyFireworks, at);
            self.racket(id, at);
        } else {
            self.play_with(id, prop, item);
        }
    }

    /// Enlève un chapeau chipé, qui redevient un objet. Ceux que l'on a gagnés ou achetés restent sur la tête.
    pub(crate) fn doff(&mut self, id: PlayerId) {
        let Some(p) = self.player_mut(id) else { return };
        let (at, yaw) = (p.at, p.yaw);
        let Some(item) = p.cover(None).and_then(|h| h.as_item()) else { return };
        let to = at + vec3(yaw.sin(), 0.0, yaw.cos()) * -0.7 + Vec3::Y * 0.6;
        self.spawn_fleeting(item, to, yaw);
    }

    /// Met un chapeau. Ce qui se ramasse se pose par-dessus celui que l'on possède ; le reste le remplace, et l'ancien
    /// est rendu.
    pub(crate) fn don(&mut self, id: PlayerId, hat: Hat) -> Option<Hat> {
        if hat.as_item().is_none() {
            return self.own(id, hat);
        }
        self.doff(id);
        let p = self.player_mut(id)?;
        p.tally.hats += 1;
        p.cover(Some(hat))
    }

    /// Gagne ou achète un chapeau : celui-là, on ne l'enlève plus.
    pub(crate) fn own(&mut self, id: PlayerId, hat: Hat) -> Option<Hat> {
        self.doff(id);
        let p = self.player_mut(id)?;
        p.tally.hats += 1;
        p.possess(Some(hat))
    }

    fn wear(&mut self, id: PlayerId) {
        let Some(p) = self.player(id) else { return };
        let at = p.at;
        let held = p.info.hold.and_then(|h| Some((h, self.prop(h)?.item.as_hat()?)));
        let Some((prop, hat)) = held else {
            if p.info.hold.is_none() {
                self.doff(id);
            }
            return;
        };
        self.vanish(prop, 90.0);
        self.don(id, hat);
        if hat == Hat::Underpants {
            self.crime(id, Prank::WearUnderpants, at);
        }
    }

    /// Le chapeau que l'on tient, prêt à être posé sur quelqu'un d'autre.
    fn spare_hat(&mut self, id: PlayerId) -> Option<Hat> {
        let prop = self.player(id)?.info.hold?;
        let hat = self.prop(prop)?.item.as_hat()?;
        self.vanish(prop, 90.0);
        Some(hat)
    }

    fn dress(&mut self, id: PlayerId, body: BodyId) {
        let Some(p) = self.prop(body).filter(|p| p.hat.is_none() && matches!(p.item, Item::Sheep | Item::Gnome)) else { return };
        let (at, item) = (p.at, p.item);
        if !self.close(id, at, ARM) {
            return;
        }
        let Some(hat) = self.spare_hat(id) else { return };
        if let Some(p) = self.prop_mut(body) {
            p.hat = Some(hat);
        }
        if item == Item::Sheep {
            self.tell(To::All, Event::Bleat { id: body });
            self.crime(id, Prank::HatOnSheep, at);
        }
    }

    fn pet(&mut self, id: PlayerId, body: BodyId) {
        let Some(p) = self.prop(body).filter(|p| p.item.cat() || matches!(p.item, Item::Cow | Item::Duck)) else { return };
        let (at, item) = (p.at, p.item);
        if !self.close(id, at, ARM + 1.0) {
            return;
        }
        self.tell(To::All, Event::Pet { at: at.to_array() });
        if let Some(q) = self.player_mut(id) {
            q.tally.petted += 1;
        }
        if item.cat() {
            self.stroke(id, body);
        }
        if item == Item::Cow {
            self.read(id, secret::COW);
        }
    }

    fn emote(&mut self, id: PlayerId, emote: Emote) {
        self.tell(To::All, Event::Emote { player: id, emote });
        let Some(at) = self.player(id).map(|p| p.at) else { return };
        let near = |g: &Self, name: &str, r: f32| g.island.spot(name).at.distance(at) < r;
        if emote == Emote::Cheer {
            if near(self, "bibliotheque", 5.0) || near(self, "belvedere", 5.0) {
                self.wink(id, secret::STEPS);
            }
            if near(self, "ponton", 3.5) {
                self.wink(id, secret::BOW);
            }
        }
        if emote == Emote::Sit && near(self, "campement", 4.5) && self.fix.fire {
            self.wink(id, secret::BONFIRE);
        }
        // En cas de panne, il est conseillé de rester gai.
        let aboard = |i: &PlayerInfo| matches!(i.seat, Some(Seat::Cabin(..))) && i.secrets & (1 << secret::CHORUS) == 0;
        if matches!(emote, Emote::Cheer | Emote::Dance) && self.player(id).is_some_and(|p| aboard(&p.info)) {
            self.read(id, secret::CHORUS);
        }
    }

    fn sit(&mut self, id: PlayerId, seat: Option<Seat>) {
        let now = self.now;
        let Some(p) = self.player(id) else { return };
        let (at, was) = (p.at, p.info.seat);
        if let Some(want) = seat {
            // Le toboggan se prend par le haut, ou par l'échelle.
            let here = match want {
                Seat::Rack(body) => self.rack_near(id, body),
                Seat::Cabin(k, place) => {
                    let cabin = self.island.lift.cabin(k, now);
                    // Qui demande la voyait encore à quai, un peu plus tôt.
                    let docked = cabin.docked() || self.island.lift.cabin(k, now - 0.4).docked();
                    k < lift::CABINS && place < lift::PLACES && docked && self.close(id, cabin.at, BOARD)
                }
                _ => seats(&self.island).into_iter().any(|(s, to, reach)| s == want && self.close(id, to, reach)),
            };
            let taken = want.single() && self.players.iter().any(|p| p.info.id != id && p.info.seat == Some(want));
            // On monte en cabine avec ses bagages.
            let full = p.info.hold.is_some() && !matches!(want, Seat::Cabin(..));
            if taken || full || p.info.carry.is_some() || p.info.ride.is_some() || !here {
                return;
            }
        }
        let Some(p) = self.player_mut(id) else { return };
        p.info.seat = seat;
        if matches!(seat, Some(Seat::Rack(_))) {
            p.ride_since = now;
        }
        match was {
            Some(Seat::Swing(_)) if seat.is_none() => p.jumped_from = Some((at, now)),
            Some(Seat::Sled) if seat.is_none() => p.sledded = now,
            Some(Seat::Rest(_)) if seat.is_none() => self.get_up(id),
            Some(Seat::Cabin(..)) if seat.is_none() && at.y - self.island.ground(at.x, at.z) > PLUNGE => {
                self.crime(id, Prank::Plunge, at);
            }
            _ => {}
        }
        // Ce banc-là a quelque chose à raconter.
        if let Some(Seat::Rest(k)) = seat
            && let Some(rest) = self.island.rests.get(k as usize)
            && flat(rest.at).distance(flat(self.island.spot("banc").at)) < 1.2
        {
            self.read(id, secret::BENCH);
        }
    }

    // --------------------------------------------------------- les endroits

    /// Lit un clin d'œil : une de ses phrases, et une page de plus dans le carnet.
    pub(crate) fn read(&mut self, id: PlayerId, k: usize) {
        let s = &SECRETS[k];
        let text = *self.dice.pick(s.lines);
        self.tell(To::One(id), Event::Read { title: s.title.into(), text: text.into() });
        self.wink(id, k);
    }

    pub(crate) fn use_place(&mut self, id: PlayerId, place: Place) {
        let now = self.now;
        let Some((spot, reach)) = self.places.at(place, &self.island, self.fix.phone) else { return };
        if !self.close(id, spot, reach) {
            return;
        }
        if let Place::Wild(k) = place {
            return self.forage(id, k);
        }
        let held = self.player(id).and_then(|p| p.info.hold).and_then(|h| Some((h, self.prop(h)?.item)));
        let free = held.is_none() && self.player(id).is_some_and(|p| p.info.carry.is_none());
        match place {
            Place::Bell => {
                self.tell(To::All, Event::Bell { by: id });
                self.racket(id, spot);
                self.crime(id, Prank::RingBell, spot);
            }
            Place::Gate => {
                self.fix.gate = !self.fix.gate;
                self.gate_by = Some(id);
                self.set_gate(self.fix.gate);
                self.alarm(id, Some(Who::Odile), false);
            }
            Place::Statue => {
                if self.fix.statue_hat.is_none()
                    && let Some(hat) = self.spare_hat(id)
                {
                    self.fix.statue_hat = Some(hat);
                    self.soon(TIDY, Later::StatueBare);
                    self.crime(id, Prank::HatOnStatue, spot);
                } else if free && !self.fix.moustache {
                    self.fix.moustache = true;
                    self.soon(TIDY, Later::StatueShaved);
                    self.crime(id, Prank::Moustache, spot);
                }
            }
            Place::Scarecrow => {
                if self.fix.scarecrow_hat.is_none()
                    && let Some(hat) = self.spare_hat(id)
                {
                    self.fix.scarecrow_hat = Some(hat);
                    self.soon(TIDY, Later::ScarecrowBare);
                    self.crime(id, Prank::HatOnScarecrow, spot);
                }
            }
            Place::Boat if self.fix.moored => {
                self.fix.moored = false;
                self.soon(140.0, Later::BoatBack);
                self.crime(id, Prank::UntieBoat, spot);
                if self.player(id).is_some_and(|p| p.info.secrets & (1 << secret::FIN) != 0) {
                    let text = "Vous allez le voir LÀ-DEDANS ? Il en mange une tous les matins, de barque. Avec les rames.".into();
                    self.soon(3.2, Later::Say { who: Who::Firmin.body(), text });
                }
            }
            Place::Cannon => match held {
                Some((prop, Item::Sheep)) => {
                    self.drop_held(id, Vec3::ZERO);
                    self.soon(0.9, Later::Fire { by: id, sheep: Some(prop) });
                }
                None => {
                    self.let_go(id);
                    let canon = self.island.spot("canon");
                    self.teleport(id, canon.at - Vec3::Y * 0.4, canon.yaw);
                    self.stun(id, 1.0);
                    self.soon(1.0, Later::Fire { by: id, sheep: None });
                }
                _ => {}
            },
            Place::Well => {
                let Some((prop, item)) = held.filter(|h| !h.1.cat()) else { return };
                self.vanish(prop, 30.0);
                self.tell(To::All, Event::Splash { at: spot.to_array(), force: 0.4 });
                // Le puits rend toujours autre chose.
                let gifts = [Item::Boot, Item::Fish, Item::Bucket, Item::Pumpkin, Item::Hen, Item::Cowbell, Item::Crate, Item::Horn];
                let gift = gifts.into_iter().cycle().skip(self.dice.index(8)).find(|g| *g != item).unwrap_or(Item::Boot);
                self.soon(1.7, Later::WellSpits { item: gift, by: id });
            }
            Place::Door(k) => {
                self.tell(To::All, Event::Knock { door: k, open: false });
                self.soon(2.4, Later::DoorOpens { door: k, by: id });
            }
            Place::Fire => match held {
                Some((prop, Item::Bucket)) if self.fix.fire => {
                    self.vanish(prop, 40.0);
                    self.fix.fire = false;
                    self.tell(To::All, Event::Splash { at: spot.to_array(), force: 0.6 });
                    self.soon(50.0, Later::FireAgain);
                    self.crime(id, Prank::ColdShower, spot);
                }
                Some((prop, Item::Fish)) if self.fix.fire && self.prop(prop).is_some_and(|p| p.edible()) => {
                    self.vanish(prop, 45.0);
                    self.tell(To::All, Event::Eat { player: id, item: Item::Fish });
                    if let Some(p) = self.player_mut(id) {
                        (p.info.fx, p.fx_until) = (Some(Fx::Fast), now + 12.0);
                        p.tally.eaten += 1;
                    }
                    self.reward(id, 20, "Poisson grillé, plein d'énergie");
                }
                None if self.fix.fire => {
                    self.tell(To::All, Event::Emote { player: id, emote: Emote::Sit });
                    self.read(id, secret::BONFIRE);
                }
                _ => {}
            },
            Place::Sword if self.fix.sword && free => {
                let done = self.player(id).map_or(0, |p| p.info.pranks.count_ones());
                if done < 5 && self.scoring() {
                    let text = format!(
                        "L'épée ne bouge pas d'un poil. Elle ne se donne qu'aux vrais sacripants : cinq bêtises. Vous en êtes à {done}."
                    );
                    self.tell(To::One(id), Event::Read { title: "Une épée dans un rocher".into(), text });
                    return;
                }
                self.fix.sword = false;
                self.soon(70.0, Later::SwordBack);
                self.tell(To::All, Event::Emote { player: id, emote: Emote::Cheer });
                // Une légende ne s'écrit qu'une fois.
                let new = self.player(id).is_some_and(|p| p.info.secrets & (1 << secret::SWORD) == 0);
                self.read(id, secret::SWORD);
                if new {
                    self.reward(id, 100, "L'épée de légende");
                }
            }
            Place::Sphinx => {
                if let Some(p) = self.player_mut(id) {
                    p.sphinx = 0;
                }
                self.riddle_for(id, Topic::Sphinx);
            }
            Place::Race => {
                if let Some(p) = self.player_mut(id) {
                    p.race = Some((now, 0));
                }
                self.tell(To::One(id), Event::Checkpoint { player: id, k: 0 });
                self.tell(To::One(id), Event::Notice("Partez ! Suivez les portes, de l'une à l'autre.".into()));
            }
            Place::Slate => self.slate(id),
            Place::Dig(k) if held.is_some_and(|h| h.1 == Item::Shovel) && self.fix.dug & (1 << k) == 0 => {
                self.fix.dug |= 1 << k;
                self.tell(To::All, Event::Dig { player: id, at: spot.to_array(), find: Find::Hoard, heat: Heat::Burning });
                self.soon(160.0, Later::DigAgain(k));
                self.gild(id, 3);
                self.reward(id, 60, "Un trésor enfoui");
            }
            Place::Secret(k) if usize::from(k) == secret::MONOLITH => monolith::touch(self, id),
            Place::Beyond(k) => monolith::handle(self, id, k),
            Place::Secret(k) if (k as usize) < SECRETS.len() => {
                let k = k as usize;
                // Une borne allumée se passe de commentaire : le joueur a déjà l'écran sous les yeux.
                if records::is_screen(k) {
                    self.wink(id, k)
                } else {
                    self.read(id, k)
                }
                match k {
                    secret::PHONE_BOX => self.vworp(Some(id)),
                    secret::RABBIT => {
                        self.tell(To::All, Event::Honk { at: spot.to_array(), item: Item::Cat });
                        let away = self.player(id).map_or(Vec2::Y, |p| (flat(p.at) - flat(spot)).normalize_or(Vec2::Y));
                        self.fling(id, vec3(away.x * 12.0, 9.0, away.y * 12.0), 0.8, None);
                    }
                    _ => {}
                }
            }
            Place::Iris(k) if k < 2 => {
                self.fix.iris[k as usize] = !self.fix.iris[k as usize];
            }
            Place::Sign(k) if (k as usize) < 6 && self.fix.signs & (1 << k) == 0 => {
                self.fix.signs |= 1 << k;
                self.tell(To::All, Event::Sign { player: id, k });
                self.reward(id, 40, "Un signe relevé");
                if self.fix.signs == 0b11_1111 {
                    self.tell(
                        To::All,
                        Event::Notice(
                            "Les six signes sont réunis ! Il ne manque que le point d'origine, puis le gros bouton rouge.".into(),
                        ),
                    );
                }
            }
            Place::Star(k) if (k as usize) < 7 && self.fix.stars & (1 << k) == 0 && !self.fix.dragon => {
                self.fix.stars |= 1 << k;
                self.tell(To::All, Event::Star { player: id, k });
                self.reward(id, 30, "Une boule à étoiles");
                if self.fix.stars == 0b111_1111 {
                    self.fix.dragon = true;
                    self.tell(To::All, Event::Dragon { on: true });
                    for p in self.online() {
                        self.wink(p, secret::DRAGON);
                    }
                    self.soon(4.5, Later::DragonAsks { player: id });
                }
            }
            Place::Pipe(k) => {
                let to = if k == 0 { self.island.spot("tuyauB") } else { self.island.spot(&format!("secret{}", secret::PIPE)) };
                self.teleport(id, to.at + Vec3::Y * 1.7, to.yaw);
                self.fling(id, vec3(to.yaw.sin() * 3.0, 9.0, to.yaw.cos() * 3.0), 0.1, None);
                self.wink(id, secret::PIPE);
            }
            Place::Rope => {
                let well = self.island.spot("puits").at;
                self.teleport(id, well + Vec3::Y * 3.0, 0.4);
                self.fling(id, vec3(3.0, 9.5, 4.0), 0.3, None);
                self.tell(To::All, Event::Splash { at: (well + Vec3::Y).to_array(), force: 0.6 });
            }
            Place::Hoard => {
                let new = self.player_mut(id).is_some_and(|p| !std::mem::replace(&mut p.hoard, true));
                if new {
                    self.gild(id, 5);
                    self.reward(id, 150, "Le coffre de la grotte oubliée");
                } else {
                    self.tell(To::One(id), Event::Notice("Vide. Quelqu'un est déjà passé. Vous, en fait.".into()));
                }
            }
            Place::Ruins => {
                if self.player(id).is_some_and(|p| p.info.secrets & (1 << secret::ZODIAC) == 0) {
                    self.read(id, secret::ZODIAC);
                } else {
                    self.wake_pads();
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------- l'anneau

    fn dial(&mut self, id: PlayerId, desk: u8, signs: [u8; 7]) {
        let Some((at, reach)) = self.places.at(Place::Desk(desk), &self.island, 0) else { return };
        if self.fix.ring != Ring::Shut || !self.close(id, at, reach + 1.0) || signs.iter().any(|s| *s > 38) {
            return;
        }
        let good = signs[..6] == self.fix.address && signs[6] == HOME;
        self.fix.ring = Ring::Dialing { since: self.tick, good };
        self.dialer = Some(id);
    }

    fn cross(&mut self, id: PlayerId, k: u8) {
        if k > 1 || !matches!(self.fix.ring, Ring::Open { .. }) {
            return;
        }
        let names = ["anneauA", "anneauB"];
        let (here, there) = (self.island.spot(names[k as usize]), self.island.spot(names[1 - k as usize]));
        if !self.close(id, here.at, 3.6) {
            return;
        }
        self.tell(To::All, Event::Cross { at: (here.at + Vec3::Y * 1.4).to_array() });
        if self.fix.iris[1 - k as usize] {
            // De l'autre côté, l'iris est fermé. Aïe.
            self.tell(To::All, Event::Bong { ring: 1 - k });
            self.teleport(id, here.local(0.0, 0.4, 1.6), here.yaw);
            let out = here.ahead();
            self.fling(id, vec3(out.x * 9.0, 5.0, out.z * 9.0), 1.0, None);
            self.stun(id, 1.6);
            return;
        }
        let carried = self.player(id).and_then(|p| p.info.carry);
        let ride = self.player(id).and_then(|p| p.info.ride);
        self.teleport(id, there.local(0.0, 0.35, 1.5), there.yaw);
        let out = there.ahead();
        self.fling(id, vec3(out.x * 5.0, 2.0, out.z * 5.0), 0.1, None);
        // La monture suit. Chez les joueurs, la téléportation l'a fait descendre : il faut leur redire, même si rien n'a changé ici.
        if let Some(p) = self.player_mut(id) {
            p.info.ride = ride;
        }
        self.sent = None;
        self.tell(To::All, Event::Cross { at: (there.at + Vec3::Y * 1.4).to_array() });
        self.wink(id, secret::RING_A);
        if let Some(c) = carried {
            self.wink(c, secret::RING_A);
        }
    }

    fn bump(&mut self, id: PlayerId, k: u8) {
        if k as usize >= secrets::BLOCKS.len() || self.fix.blocks & (1 << k) != 0 {
            return;
        }
        let at = self.island.spot(&format!("bloc{k}")).at;
        if !self.close(id, at - Vec3::Y * 1.2, 1.5) {
            return;
        }
        self.fix.blocks |= 1 << k;
        self.tell(To::All, Event::Block { k });
        self.soon(45.0, Later::BlockAgain(k));
        self.wink(id, secret::BLOCK);
        if self.dice.next() < 0.7 {
            self.gild(id, 1);
        } else {
            let gift = *self.dice.pick(&[Item::Apple, Item::Hen, Item::Tomato]);
            let prop = self.spawn_fleeting(gift, at + Vec3::Y * 1.0, 0.0);
            self.release_at(prop, at + Vec3::Y * 1.0, vec3(1.5, 6.0, 1.0), 0.0, None);
        }
        self.reward(id, 10, "Bing !");
    }
}
