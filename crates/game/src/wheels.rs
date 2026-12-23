//! Ce qui roule, vu de l'hôte : qui conduit, qui est monté derrière, et qui se trouvait malheureusement sur le chemin.

use world::drive::{BIKE, KART, Wheels};
use world::glam::{Quat, Vec3, vec3};

use crate::offers::ARM;
use crate::play::{Game, flat};
use crate::*;

/// Les huit bolides, dans l'ordre du paddock. Ils roulent tous pareil : on choisit pour la frime, et pour le klaxon.
pub const KARTS: [&str; 8] =
    ["le Classique", "le Champignon", "le Dragonnet", "le Frelon", "la Baignoire", "le Requin", "la Citrouille", "la Fusée"];

/// Lequel des huit c'est : son numéro le dit, chez l'hôte comme chez les autres.
pub fn kart(id: BodyId) -> usize {
    usize::from(id) % KARTS.len()
}

/// En dessous de cette vitesse, on ne renverse personne.
const RAM: f32 = 4.5;
/// Secondes à deux sur un vélo avant que cela se remarque.
const TANDEM: f32 = 5.0;

impl Item {
    /// Cela se conduit, et voilà comment.
    pub fn wheels(self) -> Option<&'static Wheels> {
        match self {
            Item::Kart => Some(&KART),
            _ => self.bike().then_some(&BIKE),
        }
    }
}

impl Game {
    /// Enfourche un mouton ou un vélo.
    pub(crate) fn mount(&mut self, id: PlayerId, body: BodyId) {
        let now = self.now;
        let Some(p) = self.prop(body).filter(|p| p.holder.is_none()) else { return };
        let (at, item) = (p.at, p.item);
        let taken = self.driver(body).is_some() || self.chauffeur(body).is_some();
        if taken || !(item == Item::Sheep || item.wheels().is_some()) || !self.close(id, at, ARM) {
            return;
        }
        let Some(q) = self.player_mut(id).filter(|q| q.info.hold.is_none() && q.info.carry.is_none()) else { return };
        (q.info.ride, q.ride_since, q.info.seat) = (Some(body), now, None);
        if item == Item::Kart {
            q.kart = Some(kart(body));
        }
        if let Some(k) = Item::GANG.iter().position(|b| *b == item) {
            q.gang |= 1 << k;
            if q.gang == 0b1111 {
                self.wink(id, secret::GANG);
            }
        }
        if item == Item::Sheep {
            self.tell(To::All, Event::Bleat { id: body });
            self.alarm(id, Some(Who::Odile), false);
        }
    }

    /// Ce qu'il conduit, s'il est au guidon de quelque chose.
    pub(crate) fn driven(&self, id: PlayerId) -> Option<(BodyId, Item)> {
        let body = self.player(id)?.info.ride?;
        let item = self.prop(body)?.item;
        item.wheels().map(|_| (body, item))
    }

    /// Celui qui conduit cet engin.
    pub(crate) fn driver(&self, body: BodyId) -> Option<PlayerId> {
        self.players.iter().find(|q| q.info.ride == Some(body)).map(|q| q.info.id)
    }

    /// Peut-on monter derrière ? Il faut quelqu'un devant, tout près.
    pub(crate) fn rack_near(&self, id: PlayerId, body: BodyId) -> bool {
        let bike = self.prop(body).is_some_and(|p| p.item.bike());
        let driver = self.driver(body).filter(|d| *d != id).and_then(|d| self.player(d));
        bike && driver.is_some_and(|d| self.close(id, d.at, ARM))
    }

    /// Dring dring, ou pouët.
    pub(crate) fn honk(&mut self, id: PlayerId) {
        let now = self.now;
        let Some((body, item)) = self.driven(id) else { return };
        let Some(p) = self.player_mut(id).filter(|p| now > p.jab + 0.3) else { return };
        p.jab = now;
        let at = p.at;
        let at_all = at.to_array();
        self.tell(
            To::All,
            if item == Item::Kart { Event::Toot { at: at_all, kart: kart(body) as u8 } } else { Event::Honk { at: at_all, item } },
        );
        self.racket(id, at);
    }

    /// Un engin suit son conducteur, puis reste là où on l'a laissé. Rend vrai tant que quelqu'un le mène.
    pub(crate) fn roll(&mut self, k: usize) -> bool {
        let id = self.props[k].id;
        for q in self.players.iter_mut().filter(|q| q.info.ride == Some(id) && q.stance == Stance::Swim) {
            q.info.ride = None;
        }
        let driver = self.players.iter().find(|q| q.info.ride == Some(id)).map(|q| (Some(q.info.id), q.at, q.yaw));
        let driver = driver.or_else(|| self.chauffeur(id).map(|(at, yaw)| (None, at, yaw)));
        let foot = self.props[k].foot();
        let p = &mut self.props[k];
        let body = p.body;
        if let Some((who, at, yaw)) = driver {
            (p.at, p.turn, p.brain.yaw, p.idle) = (at + Vec3::Y * foot, Quat::from_rotation_y(yaw), yaw, 0.0);
            p.last = who.map(|w| (w, self.now));
            if !std::mem::replace(&mut p.ridden, true) {
                self.scene.world.bodies[body].set_enabled(false);
            }
            return true;
        }
        let (at, yaw) = (p.at, p.brain.yaw);
        if std::mem::take(&mut p.ridden) {
            self.release_at(id, at, Vec3::ZERO, yaw, None);
        }
        // Rien de tout cela ne sait nager. On le retrouvera chez lui, à peine rouillé.
        if let Some(w) = self.island.water(at.x, at.z).filter(|w| at.y < w - 0.1) {
            self.tell(To::All, Event::Splash { at: [at.x, w, at.z], force: 0.7 });
            self.vanish(id, 4.0);
        }
        false
    }

    /// Ceux qui roulent, et ceux qui auraient dû regarder.
    pub(crate) fn mow(&mut self) {
        let now = self.now;
        let racers: Vec<_> = self
            .players
            .iter()
            .filter(|p| p.info.online && flat(p.vel).length() > RAM && self.driven(p.info.id).is_some())
            .map(|p| (p.info.id, p.at, p.vel, p.info.ride))
            .collect();
        for (id, at, vel, ride) in racers {
            let speed = flat(vel).length();
            let dir = flat(vel) / speed;
            let nose = at + vec3(dir.x, 0.0, dir.y) * 0.45;
            let push = vec3(vel.x * 0.75, 3.4 + speed * 0.16, vel.z * 0.75);
            let hit = |q: Vec3, wide: f32| flat(q).distance(flat(nose)) < 0.6 + wide && (q.y - at.y).abs() < 1.1;
            for k in 0..self.folk.len() {
                let f = &self.folk[k];
                let (who, there) = (f.who, f.walker.at);
                if !hit(there, 0.35) || f.fixed() || f.pushed.is_some_and(|p| now - p.1 < 1.6) {
                    continue;
                }
                self.shove(k, id, push, 0.5);
                self.ouch(k);
                self.tell(To::All, Event::Thud { at: there.to_array(), force: 0.8 });
                self.crime(id, Prank::HitAndRun, there);
                self.alarm(id, Some(who), true);
            }
            let others: Vec<_> = self
                .players
                .iter()
                .filter(|q| {
                    let behind = ride.is_some_and(|b| q.info.seat == Some(Seat::Rack(b)));
                    let up = q.info.id == id || behind || !q.info.online || q.info.by.is_some() || q.info.ride.is_some();
                    !up && hit(q.at, 0.3) && q.flung.is_none_or(|f| now - f.1 > 1.2)
                })
                .map(|q| (q.info.id, q.at))
                .collect();
            for (o, there) in others {
                self.fling(o, push, 0.5, Some((id, false)));
                self.tell(To::All, Event::Thud { at: there.to_array(), force: 0.8 });
            }
            for k in 0..self.props.len() {
                let p = &self.props[k];
                if !p.there() || p.holder.is_some() || !p.item.alive() || p.item == Item::Cow {
                    continue;
                }
                if p.item.cat() {
                    // De plus loin : lui, il a vu venir.
                    if hit(p.at, 0.9) {
                        self.dodge(k, flat(nose), dir);
                    }
                } else if hit(p.at, p.reach() * 0.6) {
                    let body = p.body;
                    self.scene.world.bodies[body].set_linvel(push * 0.8, true);
                }
            }
        }
    }

    /// Assis derrière quelqu'un : on y reste tant qu'il roule.
    pub(crate) fn pillion(&mut self, id: PlayerId) {
        let now = self.now;
        let Some(p) = self.player(id) else { return };
        let (Some(Seat::Rack(body)), since, at) = (p.info.seat, p.ride_since, p.at) else { return };
        let Some(driver) = self.driver(body) else {
            if let Some(p) = self.player_mut(id) {
                p.info.seat = None;
            }
            return;
        };
        if now - since > TANDEM && self.player(driver).is_some_and(|d| flat(d.vel).length() > 2.0) {
            for who in [id, driver] {
                self.crime(who, Prank::Tandem, at);
            }
        }
    }
}
