//! Les objets et les bêtes : ils tombent, roulent, flottent, s'écrasent, et certains ont leur caractère.

use world::glam::{Quat, Vec2, Vec3, vec2, vec3};
use world::island::{DEEP, LAKE};
use world::rapier::prelude::*;
use world::turn;

use crate::cat::Cat;
use crate::play::{Game, body_groups, flat};
use crate::*;

pub struct Prop {
    pub id: BodyId,
    pub item: Item,
    pub fish: Option<Fish>,
    pub(crate) body: RigidBodyHandle,
    pub home: Vec3,
    pub at: Vec3,
    pub(crate) was: Vec3,
    pub turn: Quat,
    pub pace: f32,
    pub awake: bool,
    pub hat: Option<Hat>,
    pub holder: Option<PlayerId>,
    /// Accroché quelque part : ne tombe que si on y touche.
    pub(crate) pinned: bool,
    /// Quelqu'un est au guidon.
    pub(crate) ridden: bool,
    /// Le dernier à y avoir touché, et quand.
    pub(crate) last: Option<(PlayerId, f32)>,
    /// Lancé par quelqu'un, et pas encore retombé.
    pub(crate) flying: Option<(PlayerId, f32)>,
    pub(crate) from: Vec3,
    pub(crate) top: f32,
    vel: Vec3,
    /// Disparu : revient chez lui à cet instant.
    gone: Option<f32>,
    /// N'appartient à aucun endroit : ne revient pas.
    pub(crate) fleeting: bool,
    /// De passage, mais jusqu'au soir : un lot gagné ne s'éclipse pas parce que l'on a tourné le dos.
    pub(crate) kept: bool,
    pub(crate) stolen: bool,
    pub(crate) stall: bool,
    pub(crate) idle: f32,
    pub(crate) brain: Brain,
}

/// Où va une bête, et pourquoi.
#[derive(Default)]
pub struct Brain {
    pub goal: Vec2,
    pub wait: f32,
    pub yaw: f32,
    stuck: f32,
    /// Suit ou poursuit quelqu'un jusqu'à cet instant.
    pub after: Option<(PlayerId, f32)>,
    pub scared: f32,
    pub rest: f32,
    pub(crate) cat: Cat,
}

impl Prop {
    pub(crate) fn make(&self) -> Make {
        Make { item: self.item, fish: self.fish }
    }
    pub(crate) fn heavy(&self) -> bool {
        self.make().heavy()
    }
    pub(crate) fn edible(&self) -> bool {
        self.make().edible()
    }
    pub(crate) fn foot(&self) -> f32 {
        self.make().foot()
    }
    pub(crate) fn reach(&self) -> f32 {
        self.make().reach()
    }
    pub fn there(&self) -> bool {
        self.gone.is_none()
    }
    pub(crate) fn touched_by(&self, now: f32) -> Option<PlayerId> {
        self.last.filter(|l| now - l.1 < 60.0).map(|l| l.0)
    }
}

/// Objets passagers à la fois sur l'île.
const MOST_FLEETING: usize = 120;
/// Et en plus d'eux, ceux que l'on garde jusqu'au soir.
const MOST_KEPT: usize = 24;

/// Allure et rayon de promenade de chaque bête.
pub(crate) fn habits(item: Item) -> (f32, f32) {
    match item {
        Item::Sheep => (1.5, 9.0),
        Item::Hen | Item::GoldHen => (1.6, 7.0),
        Item::Goose => (2.0, 9.0),
        Item::Duck => (1.0, 7.0),
        Item::GreyCat => (1.8, 8.0),
        i if i.cat() => (1.8, 14.0),
        Item::Cow => (0.7, 8.0),
        _ => (0.0, 0.0),
    }
}

impl Game {
    pub(crate) fn prop(&self, id: BodyId) -> Option<&Prop> {
        self.props.iter().find(|p| p.id == id && p.gone.is_none())
    }
    pub(crate) fn prop_mut(&mut self, id: BodyId) -> Option<&mut Prop> {
        self.props.iter_mut().find(|p| p.id == id && p.gone.is_none())
    }

    /// Un numéro libre. Au bout de très longues journées sans fin, on repart du premier.
    fn fresh_id(&mut self) -> BodyId {
        loop {
            let id = self.next_prop;
            self.next_prop = id.checked_add(1).unwrap_or(PROPS);
            if !self.props.iter().any(|p| p.id == id) {
                return id;
            }
        }
    }

    /// Le prochain numéro sera celui de ce bolide-là : voir `wheels::kart`.
    pub(crate) fn reserve(&mut self, kart: usize) {
        while wheels::kart(self.next_prop) != kart || self.props.iter().any(|p| p.id == self.next_prop) {
            self.next_prop = self.next_prop.checked_add(1).unwrap_or(PROPS);
        }
    }

    pub(crate) fn spawn(&mut self, item: Item, at: Vec3, yaw: f32) -> BodyId {
        self.spawn_make(Make { item, fish: None }, at, yaw)
    }

    /// Ce qui sort de l'eau. Une botte reste une botte.
    pub(crate) fn spawn_fish(&mut self, fish: Fish, at: Vec3, yaw: f32) -> BodyId {
        let item = if fish.is(crate::fish::id::BOOT) { Item::Boot } else { Item::Fish };
        self.spawn_passing(Make { item, fish: Some(fish) }, at, yaw)
    }

    fn spawn_make(&mut self, make: Make, at: Vec3, yaw: f32) -> BodyId {
        let item = make.item;
        let id = self.fresh_id();
        let at = at + Vec3::Y * (make.foot() + 0.04);
        let mut body = RigidBodyBuilder::dynamic()
            .translation(at)
            .rotation(vec3(0.0, yaw, 0.0))
            .linear_damping(0.15)
            .angular_damping(1.2)
            .ccd_enabled(!item.alive());
        if item.alive() {
            body = body.lock_rotations().can_sleep(false);
        }
        if item.wheels().is_some() {
            // Sur sa béquille : on peut le pousser, pas le coucher.
            body = body.enabled_rotations(false, true, false).linear_damping(2.5);
        }
        let (body, _) = self.scene.world.insert(body, make.collider().collision_groups(body_groups(Group::GROUP_3, Group::ALL)));
        self.props.push(Prop {
            id,
            item,
            fish: make.fish,
            body,
            home: at,
            at,
            was: at,
            turn: Quat::from_rotation_y(yaw),
            pace: 0.0,
            awake: true,
            hat: None,
            holder: None,
            pinned: false,
            ridden: false,
            last: None,
            flying: None,
            from: at,
            top: at.y,
            vel: Vec3::ZERO,
            gone: None,
            fleeting: false,
            kept: false,
            stolen: false,
            stall: false,
            idle: 0.0,
            brain: Brain { goal: flat(at), yaw, wait: self.now + 1.0 + (id % 7) as f32, ..Default::default() },
        });
        id
    }

    /// Un objet passager : il disparaîtra au lieu de rentrer chez lui.
    pub(crate) fn spawn_fleeting(&mut self, item: Item, at: Vec3, yaw: f32) -> BodyId {
        self.spawn_passing(Make { item, fish: None }, at, yaw)
    }

    pub(crate) fn spawn_passing(&mut self, make: Make, at: Vec3, yaw: f32) -> BodyId {
        // Trop de poules tuent la poule : au-delà, la plus ancienne que personne ne tient ni ne conduit s'éclipse.
        let passing = || self.props.iter().filter(|p| p.fleeting && !p.kept && p.gone.is_none());
        if passing().count() >= MOST_FLEETING
            && let Some(old) = passing().find(|p| p.holder.is_none() && !p.ridden).map(|p| p.id)
        {
            self.vanish(old, 0.0);
        }
        let id = self.spawn_make(make, at, yaw);
        self.props.last_mut().expect("on vient de l'ajouter").fleeting = true;
        id
    }

    /// Ce que l'on a gagné et qui n'entre pas dans la besace. Au-delà du raisonnable, le plus ancien redevient ordinaire.
    pub(crate) fn spawn_kept(&mut self, make: Make, at: Vec3, yaw: f32) -> BodyId {
        if self.props.iter().filter(|p| p.kept).count() >= MOST_KEPT
            && let Some(old) = self.props.iter_mut().find(|p| p.kept && p.holder.is_none())
        {
            old.kept = false;
        }
        let id = self.spawn_passing(make, at, yaw);
        self.props.last_mut().expect("on vient de l'ajouter").kept = true;
        id
    }

    /// Accroché ou posé sans tomber, jusqu'à ce qu'on y touche.
    fn pin(&mut self) {
        let p = self.props.last_mut().expect("on vient de l'ajouter");
        p.pinned = true;
        let body = p.body;
        self.scene.world.bodies[body].set_enabled(false);
    }

    /// Dispose tout au matin de la journée.
    pub(crate) fn scatter(&mut self) {
        let island = self.island.clone();
        let s = |n: &str| island.spot(n);
        self.spawn(Item::Pie, s("tarte").at, 0.0);
        // Sur les étals, au hasard du comptoir.
        for (k, items) in
            [(0, [Item::Tomato, Item::Tomato, Item::Tomato, Item::Apple]), (2, [Item::Apple, Item::Fish, Item::Apple, Item::Carrot])]
        {
            let stall = s(&format!("etal{k}"));
            for (j, item) in items.into_iter().enumerate() {
                let p = stall.local(-0.75 + j as f32 * 0.5, 0.0, 0.25);
                let y = self.scene.floor(p + Vec3::Y * 0.7).unwrap_or(p.y);
                self.spawn(item, vec3(p.x, y, p.z), j as f32);
                self.props.last_mut().unwrap().stall = true;
            }
        }
        let on = |g: &Self, x: f32, z: f32| g.on_ground(x, z);
        let etal = s("etal2").local(2.0, 0.0, 1.0);
        let at = on(self, etal.x, etal.z);
        self.spawn(Item::Cheese, at, 0.4);
        self.props.last_mut().unwrap().stall = true;
        let bed = s("potager").at;
        for (item, x, z) in [
            (Item::Pumpkin, -2.0, 1.0),
            (Item::Pumpkin, 1.5, 6.0),
            (Item::Pumpkin, 15.0, -7.5),
            (Item::Pumpkin, 8.0, 2.0),
            (Item::Carrot, 1.0, -2.0),
            (Item::Carrot, 2.4, -1.2),
            (Item::Tomato, -4.0, -3.0),
            (Item::Tomato, -4.6, -1.5),
            (Item::Tomato, -5.4, -2.8),
            (Item::Tomato, -5.8, -0.6),
            (Item::Shovel, 5.0, 4.5),
        ] {
            let at = on(self, bed.x + x, bed.z + z);
            self.spawn(item, at, x * 3.0);
        }
        for (item, x, z) in [
            (Item::Fish, -2.2, 64.6),
            (Item::Fish, 9.6, 70.5),
            (Item::Crate, 9.5, 61.0),
            (Item::Crate, 10.6, 62.2),
            (Item::Crate, 8.9, 63.0),
            (Item::Crate, 23.0, 10.5),
            (Item::Crate, 22.2, 9.2),
            (Item::Shovel, -5.0, 69.2),
            (Item::Bucket, 29.2, -32.0),
            (Item::Bucket, 41.8, -76.0),
            (Item::Bucket, 70.6, 28.5),
            (Item::Keg, -95.4, 36.6),
            (Item::Keg, 27.0, 11.5),
            (Item::Cowbell, 70.8, 21.4),
            (Item::Horn, 97.4, 79.0),
            (Item::Ball, -40.0, 33.0),
            (Item::Gnome, s("nain").at.x, s("nain").at.z),
            (Item::HeartCube, 12.8, -90.6),
            (Item::Boombox, 9.0, 57.5),
            (Item::Pumpkin, -32.0, -96.0),
        ] {
            let at = on(self, x, z);
            self.spawn(item, at, x + z);
        }
        let stage = s("estrade");
        for k in 0..4 {
            let p = stage.local(-0.9 + k as f32 * 0.6, 0.0, -3.6);
            let at = on(self, p.x, p.z);
            self.spawn(Item::Rocket, at, 0.0);
        }
        for k in 0..3 {
            let line = s(&format!("linge{k}"));
            self.spawn(Item::Underpants, line.at - Vec3::Y * 0.1, line.yaw);
            self.pin();
        }
        self.spawn(Item::Idol, s("idole").at, 0.8);
        self.spawn(Item::Dot, s("point").at + Vec3::Y * 0.95, 0.0);
        // Les bêtes.
        let pen = s("enclos").at;
        for k in 0..6 {
            let a = k as f32 * 1.05;
            let at = on(self, pen.x + a.sin() * 4.0, pen.z + a.cos() * 4.5);
            self.spawn(Item::Sheep, at, a * 2.0);
        }
        for (x, z) in [(56.0, 17.0), (58.5, 14.5), (52.5, 18.0), (60.0, 27.0), (-28.0, 30.0), (-30.5, 27.5), (12.0, 30.0), (24.0, 14.0)] {
            let at = on(self, x, z);
            self.spawn(Item::Hen, at, x);
        }
        self.spawn(Item::Goose, vec3(LAKE.x, world::island::LAKE_Y, LAKE.y), 1.0);
        for k in 0..3 {
            self.spawn(Item::Duck, vec3(LAKE.x + 3.0 * k as f32 - 3.0, world::island::LAKE_Y, LAKE.y - 4.0), k as f32);
        }
        // Le roux sur la place, le noir au port, le gris dans la cour de la ferme, là où l'herbe est rase.
        for (item, x, z) in [(Item::Cat, -4.0, 11.0), (Item::BlackCat, 6.0, 60.5), (Item::GreyCat, 62.0, 7.6)] {
            let at = on(self, x, z);
            self.spawn(item, at, 0.0);
        }
        let pre = s("pre").at;
        self.spawn(Item::Cow, pre, 2.0);
        for k in 0..world::island::BIKES.len() {
            let park = s(&format!("velo{k}"));
            let at = on(self, park.at.x, park.at.z);
            self.spawn(Item::GANG.get(k).copied().unwrap_or(Item::Bike), at, park.yaw);
        }
        for k in 0..world::track::GRID {
            let stall = s(&format!("kart{k}"));
            let at = on(self, stall.at.x, stall.at.z);
            self.reserve(k.into());
            self.spawn(Item::Kart, at, stall.yaw);
        }
    }

    // ------------------------------------------------------------ dans les mains

    /// Prend un objet en main.
    pub(crate) fn take(&mut self, id: PlayerId, prop: BodyId) {
        self.drop_held(id, Vec3::ZERO);
        let now = self.now;
        let Some(p) = self.prop_mut(prop) else { return };
        p.holder = Some(id);
        p.pinned = false;
        p.last = Some((id, now));
        p.flying = None;
        p.idle = 0.0;
        let (body, item) = (p.body, p.item);
        self.scene.world.bodies[body].set_enabled(false);
        if let Some(q) = self.player_mut(id) {
            q.info.hold = Some(prop);
            // En cabine on a les mains libres ; ailleurs, on se lève.
            q.info.seat = q.info.seat.filter(|s| matches!(s, Seat::Cabin(..)));
        }
        self.tell(To::All, Event::Grab { player: id, item });
    }

    /// Lâche ou lance ce qu'il tient.
    pub(crate) fn drop_held(&mut self, id: PlayerId, vel: Vec3) -> Option<BodyId> {
        let q = self.player_mut(id)?;
        let prop = q.info.hold.take()?;
        let (feet, yaw) = (q.at, q.yaw);
        let reach = self.prop(prop)?.reach();
        let thrown = vel != Vec3::ZERO;
        let at = self.before(feet + Vec3::Y * if thrown { 1.15 } else { 0.8 }, yaw, reach);
        self.release_at(prop, at, vel, yaw, Some(id));
        Some(prop)
    }

    /// Juste devant soi, mais jamais de l'autre côté d'un mur, ni dans un meuble.
    pub(crate) fn before(&self, from: Vec3, yaw: f32, reach: f32) -> Vec3 {
        let ahead = vec3(yaw.sin(), 0.0, yaw.cos());
        from + ahead * self.scene.sweep(from, ahead, reach.min(0.3), 0.55 + reach).max(0.05)
    }

    pub(crate) fn release_at(&mut self, prop: BodyId, at: Vec3, vel: Vec3, yaw: f32, by: Option<PlayerId>) {
        let now = self.now;
        // Sur l'estrade, une bête prend le temps de saluer son public.
        let calm = if self.island.spot("estrade").at.distance(at) < 5.0 { 45.0 } else { 1.2 };
        let Some(p) = self.prop_mut(prop) else { return };
        p.holder = None;
        p.pinned = false;
        (p.at, p.was, p.from, p.top, p.vel, p.awake, p.idle) = (at, at, at, at.y, vel, true, 0.0);
        if let Some(by) = by {
            p.last = Some((by, now));
            p.flying = (vel != Vec3::ZERO).then_some((by, now));
        }
        (p.brain.yaw, p.brain.wait) = (yaw, now + calm);
        p.brain.cat.let_go(now, vel.length() > 3.0);
        let (body, alive) = (p.body, p.item.alive());
        let b = &mut self.scene.world.bodies[body];
        b.set_enabled(true);
        b.set_translation(at, true);
        b.set_rotation(Quat::from_rotation_y(yaw), true);
        b.set_linvel(vel, true);
        b.set_angvel(if alive || vel == Vec3::ZERO { Vec3::ZERO } else { vec3(vel.z, 0.0, -vel.x) * 0.35 }, true);
    }

    /// Fait disparaître un objet ; il reviendra chez lui plus tard, sauf s'il est passager.
    pub(crate) fn vanish(&mut self, id: BodyId, seconds: f32) {
        let now = self.now;
        for q in &mut self.players {
            if q.info.hold == Some(id) {
                q.info.hold = None;
            }
            if q.info.ride == Some(id) {
                q.info.ride = None;
            }
        }
        let Some(k) = self.props.iter().position(|p| p.id == id) else { return };
        let body = self.props[k].body;
        let p = &mut self.props[k];
        (p.gone, p.holder, p.flying, p.hat) = (Some(now + seconds), None, None, None);
        self.scene.world.bodies[body].set_enabled(false);
    }

    pub(crate) fn send_home(&mut self, k: usize) {
        if self.props[k].item == Item::Boombox {
            (self.fix.radio, self.fix.deck) = (0, None);
        }
        let now = self.now;
        let p = &mut self.props[k];
        (p.gone, p.at, p.was, p.flying, p.last, p.idle, p.stolen, p.awake) = (None, p.home, p.home, None, None, 0.0, false, true);
        (p.brain.goal, p.brain.after) = (flat(p.home), None);
        p.brain.cat.let_go(now, false);
        p.pinned = p.item == Item::Underpants;
        let (body, home, pinned) = (p.body, p.home, p.pinned);
        let b = &mut self.scene.world.bodies[body];
        b.set_enabled(!pinned);
        b.set_translation(home, true);
        b.set_linvel(Vec3::ZERO, true);
        b.set_angvel(Vec3::ZERO, true);
    }

    // ------------------------------------------------------------ à chaque pas

    pub(crate) fn mind_props(&mut self) {
        let now = self.now;
        let crowd: Vec<(PlayerId, Vec3, Vec3)> = self.players.iter().filter(|p| p.info.online).map(|p| (p.info.id, p.at, p.vel)).collect();
        let near = |at: Vec3, r: f32| crowd.iter().any(|c| c.1.distance(at) < r);
        // Les objets de passage qui ont disparu sont rangés ici, et seulement ici : ailleurs, on parcourt la liste.
        let world = &mut self.scene.world;
        self.props.retain(|p| {
            let over = p.fleeting && p.gone.is_some();
            if over {
                world.remove_body(p.body);
            }
            !over
        });
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if let Some(when) = p.gone {
                if now > when && !near(p.home, 10.0) {
                    self.send_home(k);
                }
                continue;
            }
            if let Some(h) = p.holder {
                let at = self.player(h).map(|q| q.chest());
                match at {
                    Some(at) => self.props[k].at = at,
                    None => self.props[k].holder = None,
                }
                continue;
            }
            if p.pinned || p.item.wheels().is_some() && self.roll(k) {
                continue;
            }
            let p = &self.props[k];
            // Tombé hors du monde, ou oublié loin de chez lui.
            let lost = p.at.y < -9.0 && p.at.y > DEEP || p.at.y < DEEP - 60.0;
            let away = p.at.distance(p.home) > if p.item.alive() { 30.0 } else { 2.5 };
            if (away || p.fleeting) && !p.kept && !near(p.at, 14.0) {
                self.props[k].idle += STEP;
            }
            if lost || (self.props[k].idle > 85.0 && !near(self.props[k].home, 12.0)) {
                if self.props[k].fleeting && !self.props[k].kept {
                    let id = self.props[k].id;
                    self.vanish(id, 0.0);
                    continue;
                }
                self.send_home(k);
                continue;
            }
            self.float(k);
            if self.props[k].item.alive() {
                self.think(k, &crowd);
            }
        }
    }

    /// L'eau porte ce qui flotte.
    fn float(&mut self, k: usize) {
        let p = &self.props[k];
        if p.at.y < DEEP {
            return;
        }
        let Some(w) = self.island.water(p.at.x, p.at.z) else { return };
        let foot = p.foot();
        let under = w - (p.at.y - foot);
        if under <= 0.0 {
            return;
        }
        if p.item == Item::Boombox && self.fix.radio > 0 && under > foot {
            self.play(0);
            self.tell(To::All, Event::Notice("L'autoradio joue maintenant pour les poissons.".into()));
        }
        let p = &self.props[k];
        let floats = p.item.floats();
        let b = &mut self.scene.world.bodies[p.body];
        let mut v = b.linvel();
        let lift = if floats { (under / (foot * 1.1)).min(2.0) * 23.0 } else { 14.0 };
        v.y += (lift - v.y * 3.5) * STEP;
        v.x *= 1.0 - 1.6 * STEP;
        v.z *= 1.0 - 1.6 * STEP;
        b.set_linvel(v, true);
        let spin = b.angvel();
        b.set_angvel(spin * (1.0 - 2.5 * STEP), true);
    }

    /// Le petit caractère des bêtes.
    fn think(&mut self, k: usize, crowd: &[(PlayerId, Vec3, Vec3)]) {
        let now = self.now;
        if self.props[k].item.cat() {
            return self.prowl(k, crowd);
        }
        let p = &self.props[k];
        let (at, item, id) = (p.at, p.item, p.id);
        let (speed, range) = habits(item);
        let ridden = self.players.iter().find(|q| q.info.ride == Some(id)).map(|q| (q.at, q.yaw));
        if let Some((seat, yaw)) = ridden {
            // Monté : la bête suit son cavalier.
            let p = &mut self.props[k];
            (p.at, p.brain.yaw, p.turn) = (seat + Vec3::Y * p.item.foot(), yaw, Quat::from_rotation_y(yaw));
            let (body, at) = (p.body, p.at);
            let b = &mut self.scene.world.bodies[body];
            b.set_translation(at, true);
            b.set_linvel(Vec3::ZERO, true);
            return;
        }
        let v = self.scene.world.bodies[p.body].linvel();
        let wet = at.y > DEEP && self.island.water(at.x, at.z).is_some_and(|w| at.y - item.foot() < w);
        let filter = QueryFilter::default().exclude_rigid_body(p.body);
        let grounded = wet || self.scene.ray_with(at, Vec3::NEG_Y, item.foot() + 0.16, filter).is_some();
        if !grounded || flat(v).length() > 6.5 {
            return;
        }
        let closest = crowd.iter().min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at))).copied();
        let mut rush = 1.0;
        let wary = matches!(item, Item::Sheep | Item::Hen | Item::GoldHen | Item::Duck);
        // Une poule dorée ne se laisse pas approcher.
        let fear = if item == Item::GoldHen { 6.0 } else { 2.6 };
        if wary
            && self.props[k].brain.after.is_none()
            && let Some((_, q, vel)) = closest
            && q.distance(at) < fear
            && (vel.length() > 4.0 || item == Item::GoldHen)
        {
            let off = (flat(at) - flat(q)).normalize_or(Vec2::X);
            let side = off.perp() * (self.dice.next() - 0.5) * 0.7;
            let b = &mut self.props[k].brain;
            (b.goal, b.scared, b.wait) = (flat(at) + (off + side) * 5.0, now + 1.3, now);
            if self.dice.next() < 0.04 {
                self.tell(To::All, Event::Bleat { id });
            }
        }
        if item == Item::Goose {
            self.goose(k, crowd);
        }
        let brain = &mut self.props[k].brain;
        if now < brain.scared {
            rush = if item == Item::GoldHen { 4.3 } else { 2.9 };
        }
        if let Some((who, until)) = brain.after {
            match crowd.iter().find(|c| c.0 == who) {
                Some(c) if now < until => {
                    let gap = flat(c.1) - flat(at);
                    let close = if matches!(item, Item::Goose | Item::Hen) { 0.2 } else { 2.0 };
                    brain.goal = if gap.length() > close { flat(c.1) } else { flat(at) };
                    brain.wait = now;
                    rush = if item == Item::Hen {
                        3.6
                    } else if item == Item::Goose {
                        2.7
                    } else {
                        2.4
                    };
                }
                _ => brain.after = None,
            }
        }
        let gap = self.props[k].brain.goal - flat(at);
        let mut want = Vec2::ZERO;
        if now >= self.props[k].brain.wait {
            if gap.length() > 0.5 {
                want = gap.normalize() * speed * rush;
            } else {
                // Arrivé : une pause, puis ailleurs, pas trop loin de chez soi.
                let home = flat(self.props[k].home);
                let (a, r) = (self.dice.next() * std::f32::consts::TAU, self.dice.next().sqrt() * range);
                let mut goal = home + vec2(a.sin(), a.cos()) * r;
                if item == Item::Sheep && flat(at).distance(home) > 12.0 {
                    // Un mouton libre broute là où il est.
                    goal = flat(at) + vec2(a.sin(), a.cos()) * 5.0;
                }
                let lake = matches!(item, Item::Goose | Item::Duck);
                let ok = self.island.water(goal.x, goal.y).is_some() == lake;
                let pause = 1.5 + self.dice.next() * 5.0;
                let b = &mut self.props[k].brain;
                b.wait = now + pause;
                if ok {
                    b.goal = goal;
                }
            }
        }
        let p = &mut self.props[k];
        if want.length() > 0.3 && flat(v).length() < want.length() * 0.25 {
            p.brain.stuck += STEP;
            if p.brain.stuck > 1.1 {
                (p.brain.stuck, p.brain.goal, p.brain.wait) = (0.0, flat(at), now);
            }
        } else {
            p.brain.stuck = 0.0;
        }
        if want.length() > 0.1 {
            p.brain.yaw = turn(p.brain.yaw, want.x.atan2(want.y), 1.0 - (-7.0 * STEP).exp());
        }
        p.turn = Quat::from_rotation_y(p.brain.yaw);
        p.pace = want.length() / 5.0;
        let hop = matches!(item, Item::Hen | Item::GoldHen) && rush > 2.0 && self.dice.next() < 0.05;
        let b = &mut self.scene.world.bodies[self.props[k].body];
        let ease = 1.0 - (-8.0 * STEP).exp();
        let nv = flat(v).lerp(want, ease);
        b.set_linvel(vec3(nv.x, if hop { 4.0 } else { v.y }, nv.y), true);
    }

    /// L'oie du lac : elle fonce, pince, et repart avec le chapeau.
    fn goose(&mut self, k: usize, crowd: &[(PlayerId, Vec3, Vec3)]) {
        let now = self.now;
        let (at, rest, after) = (self.props[k].at, self.props[k].brain.rest, self.props[k].brain.after);
        if now < rest {
            return;
        }
        let Some((who, until)) = after else {
            let prey = crowd.iter().find(|c| {
                c.1.distance(at) < 8.5 && flat(c.1).distance(LAKE) < 21.0 && self.player(c.0).is_some_and(|p| !p.hidden && p.free(now))
            });
            if let Some(c) = prey {
                self.props[k].brain.after = Some((c.0, now + 9.0));
                self.tell(To::All, Event::Honk { at: at.to_array(), item: Item::Goose });
            }
            return;
        };
        let Some(prey) = self.player(who) else { return };
        if now >= until || flat(prey.at).distance(LAKE) > 40.0 {
            (self.props[k].brain.after, self.props[k].brain.rest) = (None, now + 6.0);
            return;
        }
        if prey.at.distance(at) > 1.2 {
            return;
        }
        let away = (flat(prey.at) - flat(at)).normalize_or(Vec2::Y);
        self.tell(To::All, Event::Honk { at: at.to_array(), item: Item::Goose });
        self.fling(who, vec3(away.x * 5.0, 4.5, away.y * 5.0), 0.4, None);
        self.wink(who, secret::GOOSE);
        let hat = self.player_mut(who).and_then(|p| p.bare());
        if hat.is_some() {
            self.props[k].hat = hat;
            self.tell(To::One(who), Event::Notice("L'oie vous a pris votre chapeau ! Un bon coup de poing la ferait lâcher.".into()));
            self.crime(who, Prank::GooseHat, at);
        }
        let b = &mut self.props[k].brain;
        (b.after, b.rest, b.goal, b.scared) = (None, now + 14.0, LAKE, now + 4.0);
    }

    /// Relit les positions, puis regarde ce qui a touché quoi.
    pub(crate) fn after_physics(&mut self) {
        let now = self.now;
        for k in 0..self.props.len() {
            let p = &mut self.props[k];
            if !p.there() || p.holder.is_some() || p.pinned || p.ridden {
                // Ce qui roule suit son conducteur : on le dit, pour qu'il ne saute pas en arrière une fois lâché.
                p.awake = p.ridden;
                continue;
            }
            let b = &self.scene.world.bodies[p.body];
            p.was = p.at;
            p.at = b.translation();
            if !p.item.alive() {
                p.turn = *b.rotation();
            }
            let v = b.linvel();
            let jolt = (v - p.vel + Vec3::Y * 23.0 * STEP).length();
            let before = p.vel;
            p.vel = v;
            p.awake = !b.is_sleeping() && (v.length() > 0.04 || b.angvel().length() > 0.06) || p.item.cat() && p.brain.cat.news(now);
            p.top = p.top.max(p.at.y);
            let (id, item, at, last) = (p.id, p.item, p.at, p.last);
            let flying = p.flying;
            if jolt > 3.0 {
                let (top, from) = (p.top, p.from);
                p.top = p.at.y;
                // Une bête que l'on monte suit son cavalier : elle ne tombe pas à chaque pas.
                let ridden = self.players.iter().any(|q| q.info.ride == Some(id));
                if flying.is_some() {
                    self.knock_on_iris(at);
                }
                if jolt > 5.0 && !item.squashy() && !item.cat() && !ridden {
                    self.tell(To::All, Event::Thud { at: at.to_array(), force: (jolt / 14.0).min(1.0) });
                }
                // Lancé, pas seulement posé.
                if item == Item::Boombox && jolt > 5.0 && flying.is_some() {
                    self.jolt_radio();
                }
                if let Some((by, when)) = last.filter(|l| now - l.1 < 14.0) {
                    if item == Item::Pumpkin && top - at.y > 11.0 {
                        self.crime(by, Prank::FlyingPumpkin, from);
                        self.tell(To::All, Event::Splat { at: at.to_array(), item });
                        self.vanish(id, 40.0);
                        continue;
                    }
                    let _ = when;
                }
            }
            if item == Item::Cheese
                && let Some((by, when)) = last
                && now - when < 30.0
                && flat(self.props[k].from).distance(flat(at)) > 20.0
                && v.length() > 2.5
            {
                self.crime(by, Prank::RollCheese, at);
            }
            if item == Item::Ball {
                self.kick(k);
            }
            let Some((by, when)) = flying else { continue };
            if now - when > 4.0 || (v.length() < 1.6 && now - when > 0.3) {
                self.props[k].flying = None;
                continue;
            }
            if self.thrown_hits(id, by, before) {
                continue;
            }
            if item.squashy() && jolt > 3.0 && now - when > 0.05 {
                self.tell(To::All, Event::Splat { at: at.to_array(), item });
                self.vanish(id, 22.0);
            }
        }
        // `vanish` peut retirer un objet passager : les numéros au-delà glissent, on les revoit au pas suivant.
    }

    /// Le ballon part quand on court dedans.
    fn kick(&mut self, k: usize) {
        let now = self.now;
        let at = self.props[k].at;
        if self.props[k].last.is_some_and(|l| now - l.1 < 0.3) {
            return;
        }
        let Some(p) = self.players.iter().find(|p| p.info.online && p.vel.length() > 1.0 && (p.at + Vec3::Y * 0.42 - at).length() < 0.95)
        else {
            return;
        };
        let away = (flat(at) - flat(p.at)).normalize_or(Vec2::Y);
        let dir = (away + flat(p.vel).normalize_or_zero()).normalize_or(away);
        let speed = flat(p.vel).length();
        let id = p.info.id;
        let vel = vec3(dir.x, 0.0, dir.y) * (speed * 1.5 + 1.5) + Vec3::Y * (1.5 + speed * 0.35);
        let prop = &mut self.props[k];
        (prop.last, prop.from) = (Some((id, now)), at);
        let body = prop.body;
        self.scene.world.bodies[body].set_linvel(vel, true);
    }

    /// Un objet lancé touche-t-il quelqu'un ?
    fn thrown_hits(&mut self, id: BodyId, by: PlayerId, vel: Vec3) -> bool {
        let Some(p) = self.prop(id) else { return true };
        let (at, item, reach) = (p.at, p.item, p.reach().min(0.6));
        let touches = |feet: Vec3, tall: f32| {
            let y = at.y.clamp(feet.y + 0.2, feet.y + tall);
            at.distance(vec3(feet.x, y, feet.z)) < reach + 0.42
        };
        let folk = self.folk.iter().position(|f| touches(f.walker.at, 1.7));
        let other = self.players.iter().find(|q| q.info.id != by && self.in_reach(q) && touches(q.at, 1.2)).map(|q| q.info.id);
        if folk.is_none() && other.is_none() {
            return false;
        }
        if let Some(p) = self.prop_mut(id) {
            p.flying = None;
        }
        let soft = vec3(vel.x, 0.0, vel.z) * 0.35 + Vec3::Y * 2.5;
        if let Some(f) = folk {
            self.folk_hit(f, by, item, soft);
        }
        if let Some(o) = other {
            if item == Item::Tomato {
                self.tomato_on(by, at);
            }
            self.fling(o, soft * if item.squashy() { 0.4 } else { 1.0 }, 0.3, Some((by, false)));
        }
        if item.squashy() {
            self.tell(To::All, Event::Splat { at: at.to_array(), item });
            self.vanish(id, 22.0);
        } else {
            if !item.cat() {
                self.tell(To::All, Event::Thud { at: at.to_array(), force: 0.6 });
            }
            let body = self.prop(id).map(|p| p.body);
            if let Some(b) = body {
                self.scene.world.bodies[b].set_linvel(vec3(-vel.x * 0.2, 2.0, -vel.z * 0.2), true);
            }
        }
        true
    }

    pub(crate) fn tomato_on(&mut self, by: PlayerId, at: Vec3) {
        let Some(p) = self.player_mut(by) else { return };
        p.tomatoes += 1;
        let five = p.tomatoes >= 5;
        self.flash_hit(by, FlashKind::Tomato);
        if five {
            self.crime(by, Prank::TomatoRain, at);
        }
    }

    /// Envoie un joueur valser. `who` : qui en est la cause, et s'il l'a lancé à bout de bras.
    pub(crate) fn fling(&mut self, id: PlayerId, vel: Vec3, loose: f32, who: Option<(PlayerId, bool)>) {
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        p.info.ride = None;
        p.info.seat = None;
        if let Some((w, thrown)) = who {
            p.flung = Some((w, now, thrown));
        }
        self.tell(To::All, Event::Launch { player: id, vel: vel.to_array(), loose });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mob_of_hens_stays_within_reason() {
        let mut g = Game::new(std::sync::Arc::new(world::Island::new()), 3);
        g.start(15);
        let usual = g.props.len();
        for _ in 0..500 {
            g.spawn_fleeting(Item::Hen, vec3(0.0, 1.0, 9.0), 0.0);
        }
        g.step();
        assert!(g.props.len() <= usual + MOST_FLEETING);
        // Au bout des numéros, on repart du début sans jamais donner deux fois le même.
        g.next_prop = BodyId::MAX;
        for _ in 0..3 {
            g.spawn(Item::Apple, vec3(0.0, 1.0, 9.0), 0.0);
        }
        let mut ids: Vec<_> = g.props.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert!(ids.len() == g.props.len() && ids[0] >= PROPS);
    }
}
