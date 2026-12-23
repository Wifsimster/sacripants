//! Des enfants de fer-blanc : ils se promènent, font ce qui se présente, et servent à éprouver le jeu.

use std::collections::HashMap;

use world::glam::{Vec2, Vec3, vec2, vec3};
use world::island::{DEEP, RINGS, ROOM};
use world::noise::Dice;
use world::phys::RUN;
use world::rapier::prelude::QueryFilter;
use world::{Did, Intent, Island, Scene, Walker};

use crate::roads::Roads;
use crate::*;

/// Ce que tous les robots d'une machine partagent : le décor, sans rien qui bouge.
pub struct Ground {
    pub island: std::sync::Arc<Island>,
    pub scene: Scene,
    pub roads: Roads,
    pub places: Places,
}

impl Ground {
    pub fn new(island: std::sync::Arc<Island>) -> Self {
        let scene = Scene::new(&island);
        let (roads, places) = (Roads::new(&scene, &island), Places::new(&island));
        Self { island, scene, roads, places }
    }
}

pub struct Robot {
    pub me: PlayerId,
    pub walker: Walker,
    dice: Dice,
    path: Vec<Vec2>,
    goal: Vec2,
    patience: f32,
    wait: f32,
    stun: f32,
    held: bool,
    fight: Option<Fight>,
    ask: Option<u8>,
    seat: f32,
    /// Où étaient les autres au dernier instantané.
    bodies: HashMap<BodyId, Vec3>,
    /// Et l'heure qu'il était, en secondes.
    now: f32,
    acts: Vec<Act>,
}

impl Robot {
    pub fn new(me: PlayerId, seed: u32) -> Self {
        Self {
            me,
            walker: Walker::new(vec3(3.0, 5.0, 9.0), 0.0),
            dice: Dice::new(seed),
            path: vec![],
            goal: Vec2::ZERO,
            patience: 0.0,
            wait: 0.0,
            stun: 0.0,
            held: false,
            fight: None,
            ask: None,
            seat: 0.0,
            bodies: HashMap::new(),
            now: 0.0,
            acts: vec![],
        }
    }

    pub fn see(&mut self, snap: &Snap) {
        self.now = snap.tick as f32 * STEP;
        for p in &snap.poses {
            self.bodies.insert(p.id, p.at());
        }
    }

    /// Ce que l'hôte annonce, et qui nous concerne.
    pub fn hear(&mut self, e: &Event) {
        match e {
            Event::Teleport { player, at, yaw } if *player == self.me => {
                self.walker = Walker::new(Vec3::from(*at), *yaw);
                self.path.clear();
                self.held = false;
            }
            Event::Launch { player, vel, loose } if *player == self.me => {
                self.walker.launch(Vec3::from(*vel), *loose);
                self.path.clear();
                self.held = false;
            }
            Event::Stun { player, seconds } if *player == self.me => self.stun = *seconds,
            Event::Hooked { fish, seed } => self.fight = Some(Fight::new(*fish, *seed)),
            Event::Ask(a) => self.ask = Some(a.options.len() as u8),
            Event::Unask | Event::Told { .. } => self.ask = None,
            _ => {}
        }
    }

    fn look_for(&mut self, g: &Ground, state: &State) -> Vec3 {
        // Le défi en cours d'abord, sinon ce qui attire l'œil.
        if let Some(t) = state.flash.as_ref().and_then(|f| f.target)
            && self.dice.next() < 0.6
        {
            return Vec3::from(t);
        }
        let deep = self.walker.at.y < DEEP;
        if self.walker.at.distance(ROOM) < 14.0 && self.dice.next() < 0.5 {
            // De la pièce, on ne sort que par l'anneau.
            return g.island.spot(RINGS[2]).local(0.0, 0.0, -0.6);
        }
        for _ in 0..12 {
            let at = match self.dice.index(9) {
                // Les lumières du casino, ça attire.
                8 => {
                    let place =
                        *self.dice.pick(&[Place::Table, Place::Table, Place::Slot(0), Place::Slot(1), Place::Slot(2), Place::Window]);
                    g.places.at(place, &g.island, state.fixtures.phone).map(|p| p.0)
                }
                0 | 4 => {
                    let p = self.dice.pick(&state.props);
                    self.bodies.get(&p.id).copied()
                }
                1 | 5 => self.bodies.get(&(FOLK + self.dice.index(Who::ALL.len()) as BodyId)).copied(),
                2 | 6 => self.bodies.get(&(self.dice.index(8) as BodyId)).copied().filter(|a| a.distance(self.walker.at) > 1.0),
                _ => {
                    let all: Vec<_> = Place::sample().into_iter().filter_map(|p| g.places.at(p, &g.island, state.fixtures.phone)).collect();
                    Some(self.dice.pick(&all).0)
                }
            };
            if let Some(at) = at.filter(|a| (a.y < DEEP) == deep) {
                return at;
            }
        }
        vec3(0.0, 0.0, 9.0)
    }

    /// Un pas de `dt` secondes : le mouvement à envoyer, et ce que le robot demande.
    pub fn step(&mut self, g: &Ground, state: &State, dt: f32) -> (Motion, Vec<Act>) {
        let mut acts = std::mem::take(&mut self.acts);
        let Some(info) = state.player(self.me) else { return (Motion::default(), acts) };
        (self.stun, self.wait, self.patience, self.seat) = (self.stun - dt, self.wait - dt, self.patience - dt, self.seat - dt);
        let here = vec2(self.walker.at.x, self.walker.at.z);
        let mut stance = Stance::Walk;
        let mut intent = Intent { speed: 1.0, run: true, ..Default::default() };
        if let Some(n) = self.ask
            && self.dice.next() < dt * 0.6
        {
            self.ask = None;
            acts.push(Act::Answer(self.dice.index(n as usize) as u8));
        }
        if info.by.is_some() {
            // Porté : on gigote.
            if let Some(at) = self.bodies.get(&(self.me as BodyId)) {
                self.walker.at = *at;
            }
            if self.dice.next() < dt * 3.0 {
                acts.push(Act::Wiggle);
            }
            return (self.motion(Stance::Held), acts);
        }
        if info.rod {
            return (self.angle(info, state, dt, &mut acts), acts);
        }
        self.fight = None;
        if let Some(seat) = info.seat {
            stance = Stance::Seat;
            if let (Seat::Cabin(..), Some(at)) = (seat, self.bodies.get(&(self.me as BodyId))) {
                self.walker.at = *at;
            }
            let rail = match seat {
                // L'échelle d'abord, et la descente ensuite.
                Seat::Slide => g.island.stairs.iter().chain(&g.island.chute).copied().collect(),
                Seat::Sled => g.island.run.clone(),
                _ => {
                    if self.seat < -3.0 {
                        acts.push(Act::Sit(None));
                        self.walker.launch(vec3(4.0, 7.0, 3.0), 0.2);
                        self.seat = 0.0;
                    }
                    return (self.motion(stance), acts);
                }
            };
            // Suit la gouttière ou la piste, puis se lève.
            let speed = if seat == Seat::Sled { 14.0 } else { 6.0 };
            let mut left = (-self.seat).max(0.0) * speed;
            let mut end = true;
            for w in rail.windows(2) {
                let d = w[0].distance(w[1]);
                if left < d {
                    self.walker.at = w[0].lerp(w[1], left / d);
                    end = false;
                    break;
                }
                left -= d;
            }
            if end {
                let n = rail.len();
                let dir = (rail[n - 1] - rail[n - 2]).normalize();
                self.walker.at = rail[n - 1];
                self.walker.launch(dir * speed + Vec3::Y * 4.0, 0.6);
                acts.push(Act::Sit(None));
            }
            return (self.motion(stance), acts);
        }
        self.seat = 0.0;
        if self.stun > 0.0 || matches!(info.fx, Some(Fx::Snowman | Fx::Afar)) {
            stance = Stance::Dizzy;
        } else if self.wait > 0.0 {
            // On souffle un peu, parfois avec un geste.
            stance = Stance::Stand;
        } else {
            // Ce qui se présente ici.
            if self.dice.next() < dt * 1.6 {
                let bodies = &self.bodies;
                let at = |id: BodyId| bodies.get(&id).copied();
                let view = View {
                    island: &g.island,
                    now: self.now,
                    places: &g.places,
                    state,
                    me: self.me,
                    at: self.walker.at,
                    yaw: self.walker.yaw,
                    bodies: &at,
                };
                let mut all = offers(&view);
                // Poser ce qu'on tient n'est amusant que si l'on n'a rien de mieux à faire.
                if all.len() > 1 {
                    all.retain(|o| !matches!(o.act, Act::Drop));
                }
                if !all.is_empty() {
                    let o = self.dice.pick(&all).clone();
                    self.wait = 0.3;
                    match o.act {
                        // Le cadran, c'est le client qui l'ouvre.
                        Act::Use(Place::Desk(k)) => {
                            let f = &state.fixtures;
                            let chance = std::array::from_fn(|_| 1 + self.dice.index(38) as u8);
                            let a = *self.dice.pick(&[f.address, f.address, f.far, chance]);
                            acts.push(match f.barred(k) {
                                Some(iris) => Act::Code { desk: k, signs: f.codes[iris as usize] },
                                None => Act::Dial { desk: k, signs: [a[0], a[1], a[2], a[3], a[4], a[5], 0] },
                            });
                        }
                        // La roulette, les machines et la vitrine aussi.
                        Act::Use(Place::Table) => {
                            for _ in 0..1 + self.dice.index(3) {
                                let on = match self.dice.index(4) {
                                    0 => On::Number(self.dice.index(37) as u8),
                                    1 => On::Dozen(self.dice.index(3) as u8),
                                    _ => *self.dice.pick(&[On::Red, On::Black, On::Even, On::Odd, On::Low, On::High]),
                                };
                                let chips = 1 + self.dice.index(4) as u8;
                                acts.push(Act::Bet { on, wager: self.wager(info, chips) });
                            }
                            acts.push(if self.dice.next() < 0.1 { Act::Unbet } else { Act::Roll });
                            self.wait = 1.5;
                        }
                        Act::Use(Place::Slot(k)) => {
                            acts.push(Act::Pull { k, wager: self.wager(info, MACHINES[k as usize].cost) });
                            self.wait = 1.5;
                        }
                        Act::Use(Place::Window) => {
                            let k = self.dice.index(5) as u8;
                            acts.push(Act::Shop { k, prize: state.fixtures.window[k as usize] });
                        }
                        act => acts.push(act),
                    }
                }
                if !info.bag.is_empty() && self.dice.next() < 0.03 {
                    let k = self.dice.index(info.bag.len());
                    acts.push(Act::Unpack(k as u8, info.bag[k]));
                }
            }
            let dir = vec3(self.walker.yaw.sin(), 0.25, self.walker.yaw.cos()).to_array();
            if (info.hold.is_some() || info.carry.is_some()) && self.dice.next() < dt * 0.12 {
                acts.push(Act::Throw { dir, power: self.dice.next() });
            }
            if self.dice.next() < dt * 0.25 {
                acts.push(if info.snow > 0 { Act::Snowball { dir } } else { Act::Punch { dir } });
            }
            if self.dice.next() < dt * 0.04 {
                acts.push(Act::Emote(*self.dice.pick(Emote::ALL)));
            }
            if self.dice.next() < dt * 0.02 {
                acts.push(Act::Energy { dir });
            }
            if self.patience < 0.0 || self.goal.distance(here) < 1.6 {
                let to = self.look_for(g, state);
                self.goal = vec2(to.x, to.z);
                self.patience = 28.0;
                self.wait = self.dice.next() * 1.2;
                self.path = g.roads.path(here, self.goal).unwrap_or_default();
                self.path.reverse();
            }
            while self.path.last().is_some_and(|p| p.distance(here) < 0.8) {
                self.path.pop();
            }
            let next = self.path.last().copied().unwrap_or(self.goal);
            intent.dir = (next - here).normalize_or_zero();
            let slow = vec2(self.walker.vel.x, self.walker.vel.z).length() < 1.0;
            intent.jump = self.dice.next() < dt * if slow { 2.5 } else { 0.15 };
            intent.held = true;
        }
        let held = info.hold.and_then(|h| state.prop(h)).map(|p| p.make());
        let holds = held.map(|m| m.item);
        intent.glide = holds.is_some_and(Item::lifts);
        if held.is_some_and(|m| m.heavy()) || info.carry.is_some() {
            intent.speed = 0.72;
        }
        if stance == Stance::Dizzy {
            intent.dir = Vec2::ZERO;
        }
        let mut did = vec![];
        self.walker.step(&g.scene, &g.island, intent, QueryFilter::default(), dt, &mut did);
        if did.contains(&Did::Bump) {
            let k = secrets::BLOCKS.iter().position(|b| vec2(b.0, b.1).distance(here) < 1.2);
            acts.extend(k.map(|k| Act::Bump(k as u8)));
        }
        // Le passage de l'anneau, constaté par celui qui marche.
        for (k, name) in RINGS.into_iter().enumerate().filter(|(k, _)| state.fixtures.leads(*k as u8).is_some()) {
            let ring = g.island.spot(name);
            let gap = self.walker.at - ring.at;
            if gap.length() < 1.6 && gap.dot(ring.ahead()).abs() < 0.4 && !self.held {
                self.held = true;
                acts.push(Act::Cross(k as u8));
            }
        }
        let w = &self.walker;
        if w.swimming {
            stance = Stance::Swim;
        } else if !w.grounded && w.air > 0.1 {
            stance = if intent.glide { Stance::Glide } else { Stance::Air };
        } else if stance == Stance::Walk && w.vel.length() < 0.3 {
            stance = Stance::Stand;
        }
        (self.motion(stance), acts)
    }

    /// Ce qu'il met en jeu : des boutons s'il en a, sinon ce qui traîne dans sa besace.
    fn wager(&mut self, info: &PlayerInfo, n: u8) -> Wager {
        if info.bag.is_empty() || info.purse >= n.into() && self.dice.next() < 0.6 {
            return Wager::Buttons(n);
        }
        let k = self.dice.index(info.bag.len());
        Wager::Bag(k as u8, info.bag[k])
    }

    /// La canne en main : on lance, on attend, on ferre, et on se bat avec plus ou moins d'adresse.
    fn angle(&mut self, info: &PlayerInfo, state: &State, dt: f32, acts: &mut Vec<Act>) -> Motion {
        if let Some(f) = &mut self.fight {
            let pull = !f.wild && f.strain < 0.75 || f.strain < 0.1;
            if let Some(end) = f.step(pull, 0, dt) {
                self.fight = None;
                acts.push(Act::Land(end == Outcome::Landed));
            }
            return self.motion(Stance::Reel);
        }
        let luck = self.dice.next();
        match info.line.map(|l| l.pull) {
            Some(Pull::Bite) if luck < dt * 6.0 => acts.push(Act::Strike),
            Some(Pull::Wait) if luck < dt * 0.05 => acts.push(Act::Strike),
            None if luck < dt * 0.12 => acts.push(Act::Rod(false)),
            None if luck < dt * 1.5 => {
                let here = self.walker.at;
                let mut shoal = state.fixtures.shoals.iter().map(|s| vec3(s[0] as f32, 0.0, s[1] as f32));
                let near = shoal.find(|s| s.with_y(here.y).distance(here) < 22.0);
                let a = self.walker.yaw + (self.dice.next() - 0.5) * 1.5;
                let to = near.unwrap_or(here + vec3(a.sin(), 0.0, a.cos()) * (5.0 + self.dice.next() * 12.0));
                acts.push(Act::Cast { to: to.to_array() });
            }
            _ => {}
        }
        self.motion(Stance::Fish)
    }

    fn motion(&self, stance: Stance) -> Motion {
        let w = &self.walker;
        Motion { at: w.at.to_array(), yaw: w.yaw, vel: w.vel.to_array(), stance: stance as u8, pace: vec2(w.vel.x, w.vel.z).length() / RUN }
    }
}

impl Place {
    /// Un échantillon de tous les lieux, pour qui veut tout essayer.
    pub fn sample() -> Vec<Place> {
        let mut all = vec![
            Place::Bell,
            Place::Gate,
            Place::Statue,
            Place::Scarecrow,
            Place::Boat,
            Place::Cannon,
            Place::Well,
            Place::Fire,
            Place::Sword,
            Place::Race,
            Place::Rope,
            Place::Hoard,
            Place::Ruins,
            Place::Slate,
            Place::Desk(0),
            Place::Desk(1),
            Place::Pipe(0),
            Place::Pipe(1),
            Place::Table,
            Place::Window,
            Place::Ledger,
        ];
        all.extend((0..3).map(Place::Slot));
        all.extend((0..3).map(Place::Dig));
        all.extend((0..6).map(Place::Sign));
        all.extend((0..7).map(Place::Star));
        all.extend((0..12).map(Place::Door));
        all.extend((0..secrets::SECRETS.len() as u8).map(Place::Secret));
        all
    }
}
