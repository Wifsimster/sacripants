//! Tout ce que l'île fait d'elle-même : l'anneau, la soucoupe, le dragon, le géant qui éternue, les boules de neige en vol.

use world::glam::{Quat, Vec2, Vec3, vec2, vec3};
use world::rapier::prelude::*;
use world::signs::ADDRESS;

use crate::folk::Who;
use crate::play::{Game, Later, flat};
use crate::secrets::PHONE_SPOTS;
use crate::*;

/// Le jeu des quatre disques : on montre une suite, on la refait en marchant dessus.
pub(crate) struct Simon {
    seq: Vec<u8>,
    /// Pendant la démonstration : depuis quand.
    showing: Option<f32>,
    step: usize,
    until: f32,
}

/// L'intérieur de l'enclos.
fn penned(at: Vec3) -> bool {
    (71.6..89.6).contains(&at.x) && (16.6..33.6).contains(&at.z)
}

/// Le portail fermé, tel qu'il arrête les moutons et les enfants.
pub fn gate(island: &world::Island) -> ColliderBuilder {
    ColliderBuilder::cuboid(0.1, 0.75, 1.62).translation(vec3(72.0, island.ground(72.0, 24.4) + 0.7, 24.4))
}

impl Game {
    pub(crate) fn set_gate(&mut self, open: bool) {
        if let Some(c) = self.gate.take() {
            self.scene.world.remove_collider(c);
        }
        if !open {
            let c = gate(&self.island);
            self.gate = Some(self.scene.world.insert_collider(c, None));
        }
    }

    /// Six signes différents, au hasard, jamais le point d'origine.
    pub(crate) fn draw_address(&mut self) {
        let mut signs: Vec<u8> = (1..=38).collect();
        for k in 0..ADDRESS {
            let j = k + self.dice.index(signs.len() - k);
            signs.swap(k, j);
            self.fix.address[k] = signs[k];
        }
    }

    // ---------------------------------------------------------- ce qui vole

    pub(crate) fn fly(&mut self) {
        let now = self.now;
        let mut k = 0;
        while k < self.shots.len() {
            let s = &mut self.shots[k];
            let from = s.at;
            s.vel.y -= s.shot.fall() * STEP;
            s.at += s.vel * STEP;
            let (id, shot, by, to, vel, old) = (s.id, s.shot, s.by, s.at, s.vel, now > s.until);
            let gap = to - from;
            let wall = self.scene.ray_with(from, gap.normalize_or(Vec3::Y), gap.length(), QueryFilter::only_fixed());
            let end = wall.as_ref().map_or(to, |h| from + gap.normalize_or(Vec3::Y) * h.far);
            // Au plus près du trajet, pas seulement à l'arrivée.
            let touches = |feet: Vec3, tall: f32, wide: f32| {
                let mid = feet + Vec3::Y * tall * 0.5;
                let along = (end - from).length_squared().max(1e-6);
                let near = from + (end - from) * ((mid - from).dot(end - from) / along).clamp(0.0, 1.0);
                flat(near).distance(flat(mid)) < wide && (near.y - mid.y).abs() < tall * 0.5 + 0.2
            };
            let wide = if shot == Shot::Energy { 0.95 } else { 0.5 };
            let player = self
                .players
                .iter()
                .find(|p| p.info.id as BodyId != by && p.info.online && p.info.by.is_none() && touches(p.at, 1.2, wide))
                .map(|p| p.info.id);
            let folk = (0..self.folk.len()).find(|f| {
                FOLK + *f as BodyId != by && touches(self.folk[*f].walker.at, if self.folk[*f].who.child() { 1.2 } else { 1.65 }, wide)
            });
            let prop = self
                .props
                .iter()
                .find(|p| {
                    p.there()
                        && p.holder.is_none()
                        && !p.pinned
                        && touches(p.at - Vec3::Y * p.item.foot(), p.item.foot() * 2.0, wide * 0.6 + p.item.reach())
                })
                .map(|p| (p.id, p.body));
            let wet = self.island.water(end.x, end.z).is_some_and(|w| end.y < w && end.y > world::island::DEEP);
            if wall.is_none() && player.is_none() && folk.is_none() && prop.is_none() && !old && !wet {
                k += 1;
                continue;
            }
            self.shots.swap_remove(k);
            self.tell(To::All, Event::Burst { id, shot, at: end.to_array() });
            let thrower = (by < FOLK).then_some(by as PlayerId);
            let push = flat(vel).normalize_or(Vec2::Y);
            if let Some(p) = player {
                match shot {
                    Shot::Snow => self.chill(p, thrower, push),
                    Shot::Energy => {
                        self.fling(p, vec3(push.x * 15.0, 8.0, push.y * 15.0), 1.1, thrower.map(|t| (t, false)));
                    }
                }
            } else if let Some(f) = folk {
                self.snow_on_folk(f, thrower, shot, push);
            } else if let Some((prop, body)) = prop {
                let v = if shot == Shot::Energy { 12.0 } else { 2.5 };
                if let Some(p) = self.prop_mut(prop) {
                    p.last = thrower.map(|t| (t, now));
                }
                self.scene.world.bodies[body].set_linvel(vec3(push.x * v, v * 0.6, push.y * v), true);
            }
        }
    }

    /// Une boule de neige en pleine figure.
    fn chill(&mut self, id: PlayerId, by: Option<PlayerId>, push: Vec2) {
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        if p.info.fx == Some(Fx::Snowman) {
            return;
        }
        p.chilled.retain(|t| now - t < 10.0);
        p.chilled.push(now);
        let (at, full) = (p.at, p.chilled.len() >= 5);
        if let Some(by) = by {
            if let Some(q) = self.player_mut(by) {
                q.tally.snow += 1;
            }
            self.flash_hit(by, FlashKind::Snow);
        }
        if !full {
            self.fling(id, vec3(push.x * 3.0, 1.6, push.y * 3.0), 0.05, None);
            return;
        }
        self.let_go(id);
        if let Some(p) = self.player_mut(id) {
            p.chilled.clear();
            (p.info.fx, p.fx_until) = (Some(Fx::Snowman), now + 3.2);
        }
        if let Some(by) = by {
            self.crime(by, Prank::Snowman, at);
        }
    }

    fn snow_on_folk(&mut self, k: usize, by: Option<PlayerId>, shot: Shot, push: Vec2) {
        let who = self.folk[k].who;
        let Some(by) = by else { return };
        let strong = if shot == Shot::Energy { 13.0 } else { 2.5 };
        self.shove(k, by, vec3(push.x * strong, 1.5 + strong * 0.4, push.y * strong), if shot == Shot::Energy { 0.9 } else { 0.05 });
        let at = self.folk[k].walker.at;
        if shot == Shot::Snow {
            if let Some(q) = self.player_mut(by) {
                q.tally.snow += 1;
            }
            self.flash_hit(by, FlashKind::Snow);
            if who.child() {
                if self.dice.next() < 0.4 {
                    let hurt = ["Raté ! … Ah non.", "Touché ! Attends un peu !", "Même pas froid !"];
                    let line = *self.dice.pick(&hurt);
                    self.say(who.body(), line);
                }
                return;
            }
            self.say(who.body(), "De la NEIGE ? ICI ? En plein ÉTÉ ?!");
            if flat(at).length() < 46.0 {
                self.crime(by, Prank::SnowInVillage, at);
            }
        }
        self.alarm(by, Some(who), true);
    }

    // -------------------------------------------------- ce qui arrive tout seul

    pub(crate) fn wonder(&mut self) {
        self.mind_questions();
        self.mind_ring();
        self.mind_fishing();
        self.mind_simon();
        self.mind_boulder();
        self.mind_ufo();
        // Le reste peut attendre un cinquième de seconde.
        if self.tick % 8 == 0 {
            self.mind_children();
            self.mind_things();
            self.mind_goals();
        }
        if self.tick % 40 == 0 {
            self.mind_unseen();
        }
    }

    fn mind_ring(&mut self) {
        let since = |t: u32| (self.tick - t) as f32 * STEP;
        match self.fix.ring {
            Ring::Dialing { since: t, good } if since(t) >= Ring::DIAL => {
                if !good {
                    self.fix.ring = Ring::Shut;
                    if let Some(id) = self.dialer {
                        self.tell(
                            To::One(id),
                            Event::Notice("Le septième chevron ne s'enclenche pas. Mauvaise adresse, ou mauvais ordre.".into()),
                        );
                    }
                    return;
                }
                self.fix.ring = Ring::Open { since: self.tick };
                let first = !std::mem::replace(&mut self.fix.known, true);
                self.tell(To::All, Event::Vortex);
                if first && let Some(id) = self.dialer {
                    self.reward(id, 400, "L'anneau est ouvert");
                    for p in self.online().into_iter().filter(|p| *p != id) {
                        self.reward(p, 120, "L'anneau est ouvert");
                    }
                    self.tell(To::All, Event::Notice("Chevron sept, enclenché ! L'anneau est ouvert.".into()));
                }
                // Personne ne reste planté devant un vortex.
                for (k, name) in ["anneauA", "anneauB"].into_iter().enumerate() {
                    let ring = self.island.spot(name);
                    if self.fix.iris[k] {
                        continue;
                    }
                    let blown: Vec<_> = self
                        .players
                        .iter()
                        .filter(|p| p.info.online && p.info.by.is_none())
                        .filter(|p| {
                            let gap = p.at - ring.at;
                            let along = gap.dot(ring.ahead());
                            (0.0..5.5).contains(&along) && (gap - ring.ahead() * along).with_y(0.0).length() < 2.2 && gap.y.abs() < 4.0
                        })
                        .map(|p| p.info.id)
                        .collect();
                    for id in blown {
                        let out = ring.ahead();
                        self.fling(id, vec3(out.x * 16.0, 8.0, out.z * 16.0), 1.4, None);
                    }
                }
            }
            Ring::Open { since: t } => {
                if since(t) >= Ring::OPEN {
                    self.fix.ring = Ring::Shut;
                    return;
                }
                self.props_through();
            }
            _ => {}
        }
    }

    /// Les moutons, citrouilles et autres voyageurs sans bagages.
    fn props_through(&mut self) {
        let names = ["anneauA", "anneauB"];
        for k in 0..2 {
            let (here, there) = (self.island.spot(names[k]), self.island.spot(names[1 - k]));
            let ahead = here.ahead();
            let through: Vec<_> = self
                .props
                .iter()
                .filter(|p| p.there() && p.holder.is_none() && !p.pinned)
                .filter(|p| {
                    let (a, b) = ((p.was - here.at).dot(ahead), (p.at - here.at).dot(ahead));
                    let side = (p.at - here.at - ahead * b).with_y(0.0).length();
                    a * b <= 0.0 && a != b && side < 1.9 && (p.at.y - here.at.y - 2.15).abs() < 2.3 && p.was.distance(p.at) < 3.0
                })
                .map(|p| (p.id, p.body))
                .collect();
            for (id, body) in through {
                let speed = flat(self.scene.world.bodies[body].linvel()).length().max(3.0);
                self.tell(To::All, Event::Cross { at: (here.at + Vec3::Y * 1.4).to_array() });
                if self.fix.iris[1 - k] {
                    self.tell(To::All, Event::Bong { ring: 1 - k as u8 });
                    self.vanish(id, 20.0);
                    continue;
                }
                let out = there.ahead();
                let at = there.local(0.0, 1.0, 0.9);
                let by = self.prop(id).and_then(|p| p.last).map(|l| l.0);
                self.release_at(id, at, vec3(out.x * speed, 1.5, out.z * speed), there.yaw, by);
                self.tell(To::All, Event::Cross { at: at.to_array() });
            }
        }
    }

    fn mind_fishing(&mut self) {
        let now = self.now;
        let mut tell = vec![];
        for p in &mut self.players {
            let Some((bite, gone)) = p.fishing else { continue };
            if p.pace > 0.3 || p.airborne() {
                p.fishing = None;
                tell.push((p.info.id, Event::Fishing(false)));
            } else if now > gone + 0.25 {
                p.fishing = None;
                tell.push((p.info.id, Event::Fishing(false)));
                tell.push((p.info.id, Event::Notice("Il est parti avec l'appât. Et votre dignité.".into())));
            } else if now >= bite && now < bite + STEP * 1.5 {
                tell.push((p.info.id, Event::Bite));
            }
        }
        for (id, e) in tell {
            self.tell(To::One(id), e);
        }
    }

    // --------------------------------------------------- les disques du temple

    pub(crate) fn wake_pads(&mut self) {
        if self.simon.is_none() {
            let seq = (0..3).map(|_| self.dice.index(4) as u8).collect();
            self.simon = Some(Simon { seq, showing: Some(self.now + 0.6), step: 0, until: 0.0 });
            self.tell(To::All, Event::Notice("Les disques de pierre s'éveillent. Retenez l'ordre, puis marchez dessus.".into()));
        }
    }

    fn mind_simon(&mut self) {
        let now = self.now;
        let Some(s) = &mut self.simon else { return };
        if let Some(since) = s.showing {
            let t = (now - since) / 0.8;
            let k = t.max(0.0) as usize;
            self.fix.pad = (t >= 0.0 && t.fract() < 0.7).then(|| s.seq.get(k).copied()).flatten();
            if k >= s.seq.len() {
                (s.showing, s.step, s.until) = (None, 0, now + 6.0 + 4.0 * s.seq.len() as f32);
                self.fix.pad = None;
            }
            return;
        }
        let mut stepped = None;
        for p in self.players.iter_mut().filter(|p| p.info.online) {
            let on = self.pads.iter().position(|d| flat(*d).distance(flat(p.at)) < 1.05 && (p.at.y - d.y).abs() < 1.0).map(|k| k as u8);
            if on != p.on_pad {
                p.on_pad = on;
                stepped = stepped.or(on);
            }
        }
        self.fix.pad = None;
        let Some(s) = &mut self.simon else { return };
        if now > s.until {
            self.simon = None;
            self.tell(To::All, Event::Notice("Les disques se rendorment.".into()));
            return;
        }
        let Some(k) = stepped else { return };
        let good = s.seq[s.step] == k;
        s.step += 1;
        let (done, len) = (s.step == s.seq.len(), s.seq.len());
        self.tell(To::All, Event::Pad { k, good });
        if !good {
            self.simon = None;
            self.tell(To::All, Event::Notice("Raté ! Le temple soupire. Touchez la stèle pour recommencer.".into()));
        } else if done && len == 6 {
            self.simon = None;
            let top = self.island.spot("ruines").at;
            for id in self.online() {
                if self.player(id).is_some_and(|p| p.at.distance(top) < 16.0) {
                    self.gild(id, 2);
                    self.reward(id, 140, "La mélodie du temple");
                }
            }
        } else if done {
            let more = self.dice.index(4) as u8;
            if let Some(s) = &mut self.simon {
                s.seq.push(more);
                (s.showing, s.step) = (Some(now + 1.1), 0);
            }
        }
    }

    // ------------------------------------------------- ce que font les enfants

    fn mind_children(&mut self) {
        let now = self.now;
        let hut = vec2(46.4, -80.0);
        let giant = self.island.spot("geant");
        for id in self.online() {
            let Some(p) = self.player(id) else { continue };
            let (at, taken, race, sneaky, swims) = (p.at, p.info.buttons, p.race, p.stance == Stance::Sneak, p.stance == Stance::Swim);
            // Les boutons dorés.
            for k in 0..self.buttons.len() {
                if taken & (1 << k) == 0 && self.buttons[k].distance(at + Vec3::Y * 0.6) < 1.35 {
                    if let Some(p) = self.player_mut(id) {
                        p.info.buttons |= 1 << k;
                    }
                    self.gild(id, 1);
                    self.tell(To::All, Event::Button { player: id, k: k as u8 });
                    self.reward(id, 10, "Un bouton doré");
                }
            }
            // La course.
            if let Some((since, k)) = race {
                let gate = GATES[k as usize];
                if flat(at).distance(vec2(gate.0, gate.1)) < 4.6 {
                    let next = k + 1;
                    self.tell(To::All, Event::Checkpoint { player: id, k: next });
                    let over = next as usize == GATES.len();
                    if let Some(p) = self.player_mut(id) {
                        p.race = (!over).then_some((since, next));
                    }
                    if over {
                        let time = now - since;
                        let best = self.race_best.is_none_or(|b| time < b.1);
                        if best {
                            self.race_best = Some((id, time));
                        }
                        self.reward(id, if best { 150 } else { 60 }, if best { "Record du tour de l'île" } else { "Le tour de l'île" });
                    }
                } else if now - since > 240.0
                    && let Some(p) = self.player_mut(id)
                {
                    p.race = None;
                    // Au-delà de la dernière porte : la course est finie.
                    self.tell(To::One(id), Event::Checkpoint { player: id, k: u8::MAX });
                    self.tell(To::One(id), Event::Notice("Quatre minutes de course ! Les juges sont rentrés goûter.".into()));
                }
            }
            if flat(at).distance(hut) < 2.4 && at.y > world::island::DEEP {
                self.wink(id, secret::SOOT);
            }
            // Marcher sur le nez de quelqu'un, ça le réveille.
            if !self.fix.giant_awake && !sneaky && flat(at).distance(flat(giant.at)) < 5.0 && at.y > giant.at.y + 2.6 {
                self.fix.giant_awake = true;
                self.tell(To::All, Event::Shout { at: (giant.at + Vec3::Y * 6.0).to_array(), text: "Aaaah… aaaAAH…".into() });
                self.soon(1.6, Later::Sneeze { by: id });
            }
            // Au large, quelque chose rôde.
            if swims && at.y > world::island::DEEP && self.island.inland(at.x, at.z) < -24.0 && now > self.fin_next {
                self.fin_next = now + 26.0;
                self.tell(To::All, Event::Fin { player: id });
                self.wink(id, secret::FIN);
                self.soon(8.0, Later::Chomp { player: id });
            }
        }
    }

    fn mind_goals(&mut self) {
        let field = self.island.spot("terrain").at;
        let Some(ball) = self.props.iter().find(|p| p.item == Item::Ball && p.there() && p.holder.is_none()) else { return };
        let (id, at, from, last) = (ball.id, ball.at, ball.from, ball.last);
        let off = at - field;
        if off.x.abs() < 13.1 || off.x.abs() > 14.6 || off.z.abs() > 2.4 || off.y > 2.9 {
            return;
        }
        self.tell(To::All, Event::Goal { at: at.to_array() });
        if let Some((by, _)) = last {
            self.reward(by, 25, "BUT !");
            if flat(from).distance(flat(at)) > 15.0 {
                self.wink(by, secret::EAGLE);
            }
        }
        self.release_at(id, field + Vec3::Y * 1.2, Vec3::ZERO, 0.0, None);
    }

    /// Les bêtises qui se jugent à ce qu'elles laissent derrière elles.
    fn mind_things(&mut self) {
        if !self.scoring() {
            return;
        }
        let now = self.now;
        let stage = self.island.spot("estrade");
        let on_stage = |at: Vec3| {
            let gap = at - stage.at;
            let (s, c) = stage.yaw.sin_cos();
            (gap.x * c - gap.z * s).abs() < 5.0 && (gap.x * s + gap.z * c).abs() < 2.6 && (0.0..2.6).contains(&gap.y)
        };
        let fountain = self.island.spot("fontaine").at;
        let mut done: Vec<(PlayerId, Prank, Vec3)> = vec![];
        let (mut loose, mut loose_by, mut shown, mut shown_by) = (0, None, 0, None);
        for p in self.props.iter().filter(|p| p.there() && p.holder.is_none()) {
            let by = p.touched_by(now);
            if matches!(p.item, Item::Sheep | Item::Fish | Item::GoldFish) && flat(p.at).length() < 2.75 && p.at.y < fountain.y + 2.0 {
                let prank = if p.item == Item::Sheep { Prank::SheepInFountain } else { Prank::FishInFountain };
                done.extend(by.map(|b| (b, prank, p.at)));
            }
            if p.item == Item::Sheep && !penned(p.at) {
                loose += 1;
                loose_by = by.or(loose_by);
            }
            if on_stage(p.at) {
                if p.item == Item::Sheep {
                    done.extend(by.map(|b| (b, Prank::SheepOnStage, p.at)));
                }
                if p.item.alive() || p.stolen {
                    shown += 1;
                    shown_by = by.or(shown_by);
                }
            }
            if p.item == Item::Gnome && p.at.distance(p.home) > 110.0 {
                done.extend(by.map(|b| (b, Prank::GnomeTravels, p.at)));
            }
        }
        if loose >= 3 {
            done.extend(loose_by.or(self.gate_by).map(|b| (b, Prank::FreeSheep, vec3(72.0, 5.0, 24.4))));
        }
        if shown >= 4 {
            done.extend(shown_by.map(|b| (b, Prank::MarketDay, stage.at)));
        }
        // Trois caisses l'une sur l'autre.
        let crates: Vec<_> = self
            .props
            .iter()
            .filter(|p| p.item == Item::Crate && p.there() && p.holder.is_none() && !p.awake)
            .map(|p| (p.at, p.touched_by(now)))
            .collect();
        let above = |a: Vec3| crates.iter().find(|c| flat(c.0).distance(flat(a)) < 0.62 && (c.0.y - a.y - 0.94).abs() < 0.12);
        for c in &crates {
            if let Some(third) = above(c.0).and_then(|b| above(b.0)) {
                done.extend(third.1.map(|b| (b, Prank::CrateTower, third.0)));
            }
        }
        for (by, prank, at) in done {
            if !self.has(by, prank) {
                self.crime(by, prank, at);
            }
        }
    }

    /// Ce qui ne bouge que quand personne ne regarde.
    fn mind_unseen(&mut self) {
        let now = self.now;
        let far = |g: &Self, at: Vec3, r: f32| g.players.iter().all(|p| !p.info.online || p.at.distance(at) > r);
        if now > self.phone_next && far(self, self.island.spot(&format!("cabine{}", self.fix.phone)).at, 45.0) {
            self.vworp(None);
        }
        let Some(k) = self.props.iter().position(|p| p.item == Item::Gnome && p.there() && p.holder.is_none()) else { return };
        let at = self.props[k].at;
        if self.gnome_steps >= 2 {
            let seen: Vec<_> = self.players.iter().filter(|p| p.info.online && p.at.distance(at) < 6.0).map(|p| p.info.id).collect();
            for id in seen {
                self.wink(id, secret::GNOME);
            }
        }
        if self.gnome_steps < 9 && self.scoring() && far(self, at, 26.0) && self.dice.next() < 0.04 {
            // Un pas de plus vers le village.
            let to = flat(at) - flat(at).normalize_or_zero() * 4.0;
            if self.roads.open(to) {
                self.gnome_steps += 1;
                let y = self.on_ground(to.x, to.y).y;
                let (id, last, home) = (self.props[k].id, self.props[k].last, self.props[k].home);
                self.release_at(id, vec3(to.x, y + 0.55, to.y), Vec3::ZERO, -to.x.atan2(-to.y), None);
                if let Some(p) = self.prop_mut(id) {
                    (p.last, p.home) = (last, home);
                }
            }
        }
    }

    /// La cabine s'en va ailleurs, avec ou sans passager.
    pub(crate) fn vworp(&mut self, rider: Option<PlayerId>) {
        let was = self.fix.phone;
        let from = self.island.spot(&format!("cabine{was}")).at;
        let mut to = self.dice.index(PHONE_SPOTS.len()) as u8;
        if to == was {
            to = (to + 1) % PHONE_SPOTS.len() as u8;
        }
        let spot = self.island.spot(&format!("cabine{to}"));
        if rider.is_none() && self.players.iter().any(|p| p.info.online && p.at.distance(spot.at) < 45.0) {
            return;
        }
        self.fix.phone = to;
        self.phone_next = self.now + 55.0;
        self.tell(To::All, Event::Vworp { at: from.to_array() });
        self.tell(To::All, Event::Vworp { at: spot.at.to_array() });
        if let Some(id) = rider {
            let at = spot.local(0.0, 0.0, 1.7);
            let at = self.on_ground(at.x, at.z);
            self.teleport(id, at, spot.yaw);
        }
    }

    fn mind_boulder(&mut self) {
        let now = self.now;
        let Some((id, by, until)) = self.boulder else { return };
        let Some((at, body)) = self.prop(id).map(|p| (p.at, p.body)).filter(|_| now < until) else {
            self.boulder = None;
            self.vanish(id, 0.0);
            return;
        };
        // Il suit la pente, et un peu aussi la personne qui a l'idole.
        if let Some(prey) = self.player(by).map(|p| p.at) {
            let pull = (flat(prey) - flat(at)).normalize_or_zero() * 16.0 * STEP;
            let b = &mut self.scene.world.bodies[body];
            let v = b.linvel();
            if flat(v).length() < 9.5 {
                b.set_linvel(v + vec3(pull.x, 0.0, pull.y), true);
            }
        }
        let v = self.scene.world.bodies[body].linvel();
        if v.length() < 2.0 {
            return;
        }
        let hit: Vec<_> = self
            .players
            .iter()
            .filter(|p| p.info.online && p.info.by.is_none() && now > p.stun && p.chest().distance(at) < 1.95)
            .map(|p| p.info.id)
            .collect();
        for id in hit {
            let out = flat(v).normalize_or(Vec2::Y);
            self.fling(id, vec3(out.x * 12.0, 8.0, out.y * 12.0), 1.0, None);
            self.stun(id, 1.4);
        }
    }

    /// Une fois par jour, à la tombée du soir, un mouton s'en va par le haut.
    fn mind_ufo(&mut self) {
        let now = self.now;
        if let Some((id, from, since)) = self.ufo {
            let t = (now - since) / 6.0;
            let Some(body) = self.prop(id).filter(|p| p.holder.is_none()).map(|p| p.body) else {
                self.ufo = None;
                return;
            };
            if t >= 1.0 {
                self.ufo = None;
                self.vanish(id, 35.0);
                return;
            }
            let b = &mut self.scene.world.bodies[body];
            b.set_translation(from + Vec3::Y * (t * t * 13.0), true);
            b.set_linvel(Vec3::ZERO, true);
            return;
        }
        if self.ufo_done || !self.scoring() || self.phase < 0.52 {
            return;
        }
        self.ufo_done = true;
        let Some(sheep) = self.props.iter().filter(|p| p.item == Item::Sheep && p.there() && p.holder.is_none()).min_by_key(|p| p.id)
        else {
            return;
        };
        let (id, at) = (sheep.id, sheep.at);
        self.ufo = Some((id, at, now + 2.5));
        self.tell(To::All, Event::Ufo { at: at.to_array() });
        self.tell(To::All, Event::Bleat { id });
        let seen: Vec<_> = self.players.iter().filter(|p| p.info.online && p.at.distance(at) < 75.0).map(|p| p.info.id).collect();
        for id in seen {
            self.wink(id, secret::UFO);
        }
    }

    // --------------------------------------------------------- les suites

    pub(crate) fn happen(&mut self, what: Later) {
        let now = self.now;
        match what {
            Later::Say { who, text } => self.say(who, text),
            Later::Rocket { at, color } => self.tell(To::All, Event::Rocket { at: at.to_array(), color }),
            Later::FireAgain => self.fix.fire = true,
            Later::BoatBack => self.fix.moored = true,
            Later::SwordBack => self.fix.sword = true,
            Later::GiantSleeps => self.fix.giant_awake = false,
            Later::BlockAgain(k) => self.fix.blocks &= !(1 << k),
            Later::DigAgain(k) => self.fix.dug &= !(1 << k),
            Later::StatueBare => self.fix.statue_hat = None,
            Later::StatueShaved => self.fix.moustache = false,
            Later::ScarecrowBare => self.fix.scarecrow_hat = None,
            Later::DragonAsks { player } => {
                if self.player(player).is_some_and(|p| p.info.online) {
                    self.ask_wish(player);
                } else {
                    self.happen(Later::DragonLeaves);
                }
            }
            Later::DragonLeaves => {
                (self.fix.dragon, self.fix.stars) = (false, 0);
                self.tell(To::All, Event::Dragon { on: false });
            }
            Later::HensCalm => {
                for p in self.props.iter_mut().filter(|p| p.item == Item::Hen) {
                    p.brain.after = None;
                }
                let extra: Vec<_> =
                    self.props.iter().filter(|p| p.item == Item::Hen && p.fleeting && p.holder.is_none()).map(|p| p.id).collect();
                for id in extra {
                    self.vanish(id, 0.0);
                }
            }
            Later::DoorOpens { door, by } => {
                let spot = self.island.spot(&format!("porte{door}"));
                self.tell(To::All, Event::Knock { door, open: true });
                let there = self.player(by).is_some_and(|p| !p.hidden && p.at.distance(spot.at) < 6.0);
                let at = (spot.at + Vec3::Y * 1.9).to_array();
                if there {
                    self.tell(To::All, Event::Shout { at, text: "Oui ? … Encore toi ?!".into() });
                    return;
                }
                let line = *self.dice.pick(&[
                    "Oui ? … Allô ? … Il y a quelqu'un ?",
                    "Encore ces garnements !",
                    "C'est pour le calendrier ? … Non ?",
                    "Qui est là ? … Personne. Comme d'habitude.",
                ]);
                self.tell(To::All, Event::Shout { at, text: line.into() });
                let three = self.player_mut(by).is_some_and(|p| {
                    if !p.knocks.contains(&door) {
                        p.knocks.push(door);
                    }
                    p.knocks.len() >= 3
                });
                if three {
                    self.crime(by, Prank::KnockKnock, spot.at);
                }
            }
            Later::WellSpits { item, by } => {
                let at = self.island.spot("puits").at + Vec3::Y * 2.2;
                let a = self.dice.next() * std::f32::consts::TAU;
                let prop = self.spawn_fleeting(item, at, a);
                self.release_at(prop, at, vec3(a.sin() * 3.4, 9.0, a.cos() * 3.4), a, None);
                self.tell(To::All, Event::Splash { at: at.to_array(), force: 0.7 });
                self.crime(by, Prank::Well, at);
            }
            // Quelqu'un l'a repris juste avant le coup de canon.
            Later::Fire { sheep: Some(prop), .. } if self.prop(prop).is_none_or(|p| p.holder.is_some()) => {}
            Later::Fire { by, sheep } => {
                let canon = self.island.spot("canon");
                let (yaw, pitch) = cannon(&self.island, now);
                let dir = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
                let from = canon.at + dir * 2.4;
                self.tell(To::All, Event::Cannon);
                self.racket(by, canon.at);
                match sheep {
                    Some(prop) => {
                        self.release_at(prop, from, dir * 34.0, yaw, Some(by));
                        self.tell(To::All, Event::Bleat { id: prop });
                        self.crime(by, Prank::SheepCannon, canon.at);
                    }
                    None => {
                        self.teleport(by, from, yaw);
                        if let Some(p) = self.player_mut(by) {
                            p.stun = 0.0;
                        }
                        self.fling(by, dir * 34.0, 1.6, None);
                        self.crime(by, Prank::HumanCannon, canon.at);
                    }
                }
            }
            Later::Boulder { by } => {
                let Some(prey) = self.player(by).map(|p| p.at) else { return };
                let top = self.island.spot("ruines").at;
                let away = (flat(top) - flat(prey)).normalize_or(Vec2::X);
                let at = top + vec3(away.x * 5.0, 3.0, away.y * 5.0);
                let id = self.spawn_fleeting(Item::Boulder, at, 0.0);
                self.boulder = Some((id, by, now + 13.0));
                self.tell(To::All, Event::Thud { at: at.to_array(), force: 1.0 });
                self.tell(To::One(by), Event::Notice("… Ce grondement, derrière vous. COUREZ !".into()));
            }
            Later::Sneeze { by } => {
                let giant = self.island.spot("geant");
                let mouth = giant.at + Vec3::Y * 4.0 + giant.ahead() * 3.0;
                self.tell(To::All, Event::Sneeze { at: mouth.to_array() });
                let blown: Vec<_> =
                    self.players.iter().filter(|p| p.info.online && p.at.distance(giant.at) < 15.0).map(|p| p.info.id).collect();
                let out = giant.ahead();
                for id in blown {
                    self.fling(id, vec3(out.x * 21.0, 17.0, out.z * 21.0), 1.8, None);
                }
                self.crime(by, Prank::GiantSneeze, giant.at);
                self.soon(24.0, Later::GiantSleeps);
            }
            Later::Chomp { player } => {
                let Some(p) = self.player(player).filter(|p| {
                    p.info.online && self.island.inland(p.at.x, p.at.z) < -20.0 && p.at.y < 1.0 && p.at.y > world::island::DEEP
                }) else {
                    return;
                };
                let at = p.at;
                self.tell(To::All, Event::Splash { at: at.to_array(), force: 1.0 });
                let pier = self.island.spot("ponton").at;
                self.teleport(player, pier + vec3(0.0, 2.0, -3.0), std::f32::consts::PI);
                self.fling(player, vec3(0.0, 7.0, -6.0), 0.8, None);
                self.tell(To::One(player), Event::Notice("Recraché sur le ponton. Il n'a pas aimé les chaussettes.".into()));
            }
            Later::TomatoRain { until } => {
                if now > until {
                    return;
                }
                let ids = self.online();
                if ids.is_empty() {
                    return;
                }
                let id = *self.dice.pick(&ids);
                let Some(at) = self.player(id).map(|p| p.at) else { return };
                let (a, r) = (self.dice.next() * std::f32::consts::TAU, self.dice.next() * 9.0);
                let from = at + vec3(a.sin() * r, 13.0, a.cos() * r);
                let prop = self.spawn_fleeting(Item::Tomato, from, 0.0);
                self.release_at(prop, from, vec3(0.0, -3.0, 0.0), 0.0, Some(id));
                self.soon(0.16, Later::TomatoRain { until });
            }
        }
    }

    pub(crate) fn unpin(&mut self, prop: BodyId) {
        let Some(p) = self.prop_mut(prop).filter(|p| p.pinned) else { return };
        p.pinned = false;
        let body = p.body;
        self.scene.world.bodies[body].set_enabled(true);
        self.scene.world.bodies[body].set_rotation(Quat::IDENTITY, true);
    }
}

/// Qui se fâche quand cette bêtise se voit.
impl Prank {
    pub(crate) fn owner(self) -> Option<Who> {
        Some(match self {
            Prank::StealPie | Prank::EatPie | Prank::StealUnderpants | Prank::WearUnderpants => Who::Groseille,
            Prank::MayorHat
            | Prank::Moustache
            | Prank::HatOnStatue
            | Prank::TomatoMayor
            | Prank::MayorSpeech
            | Prank::EarlyFireworks
            | Prank::FishInFountain
            | Prank::MarketDay => Who::Mayor,
            Prank::FreeSheep | Prank::SheepInFountain | Prank::SheepOnStage | Prank::SheepCannon | Prank::RideSheep | Prank::HatOnSheep => {
                Who::Odile
            }
            Prank::RingBell => Who::Anselme,
            Prank::UntieBoat | Prank::WakeFirmin => Who::Firmin,
            Prank::StallThief | Prank::HatOnScarecrow | Prank::FlyingPumpkin | Prank::RollCheese => Who::Rosalie,
            Prank::StealKepi | Prank::KnockKnock => Who::Gaston,
            _ => return None,
        })
    }
}
