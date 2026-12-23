//! Le personnage que l'on dirige : le clavier et la souris le mènent, la caméra le suit, et l'hôte est tenu au courant.

use std::f32::consts::{PI, TAU};

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};
use game::{Act, BodyId, Event, FOLK, Fx, Item, Motion, Ring, STEP, Seat, Shot, Stage, secret, secrets};
use world::island::DEEP;
use world::phys::RUN;
use world::rapier::prelude::QueryFilter;
use world::{Did, Intent, Island, Repose, Scene, Walker};

use crate::controls::{Controls, Deed};
use crate::eye::Eye;
use crate::hud::decide;
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, sky};
use crate::menu::{inside, playing};
use crate::party::{Heard, Party};
use crate::rig::{Figure, Looks, Stance, Wears};
use crate::rod::{Rod, angle};
use crate::settings::Settings;

/// Le monde solide.
#[derive(Resource)]
pub struct Solid(pub Scene);

/// Une page est ouverte : le clavier n'est plus au personnage. `pointer` : la souris non plus.
#[derive(Resource, Default, PartialEq)]
pub struct Focus {
    pub busy: bool,
    pub pointer: bool,
    /// Une question attend sa réponse : les chiffres lui reviennent.
    pub asked: bool,
}

/// Où l'on en est sur une balançoire, un toboggan, une luge ou un tourniquet.
#[derive(Clone, Copy, Default)]
struct Rail {
    /// Mètres parcourus, ou angle.
    s: f32,
    v: f32,
    /// Écart à la piste de luge, puis hauteur et élan d'un petit saut.
    side: f32,
    hop: f32,
    hop_v: f32,
    /// Ce qu'il reste à grimper avant la glissade.
    climb: f32,
    /// Plus aucune touche appuyée depuis qu'on est assis : la prochaine nous relèvera.
    idle: bool,
}

/// Celui ou celle qu'on dirige.
#[derive(Resource)]
pub struct Hero {
    pub walker: Walker,
    pub body: Entity,
    /// Cloué au sol pour encore tant de secondes.
    pub stun: f32,
    /// Un geste, jusqu'à cet instant ou jusqu'au prochain pas.
    does: Option<(Stance, f32)>,
    pub seat: Option<Seat>,
    rail: Rail,
    /// On s'est levé, l'hôte ne le sait pas encore.
    leaving: bool,
    /// Élan du lancer, de 0 à 1, tant que le bouton est tenu.
    pub power: Option<f32>,
    /// Charge de la boule d'énergie, de 0 à 1.
    pub glow: f32,
    /// Prochain coup de poing ou prochaine boule possible.
    ready: f32,
    /// La pelle est en l'air : elle touchera terre à cet instant.
    spade: Option<f32>,
    /// Pas de nouvelle glissade avant cet instant.
    slid: f32,
    ninja: bool,
    /// Dernier appui sur la touche avant.
    tap: f32,
    /// Vient de passer l'anneau : il faut s'en écarter avant d'y retourner.
    crossed: bool,
    sent: f32,
    /// On était déjà là avant l'ouverture de la partie : la première place donnée par l'hôte ne compte pas.
    pub settled: bool,
    /// Les touches d'un vieux code secret déjà tapées.
    konami: usize,
    /// Temps passé à fixer la lune.
    moon: f32,
}

impl Hero {
    pub fn does(&mut self, stance: Stance, until: f32) {
        self.does = Some((stance, until));
    }
    /// Comme neuf, pour une nouvelle partie.
    pub fn reset(&mut self) {
        (self.stun, self.does, self.seat, self.leaving) = (0.0, None, None, false);
        (self.power, self.glow, self.ninja, self.crossed, self.spade) = (None, 0.0, false, false, None);
    }
}

/// Le tourniquet, et les têtes que grossit un vieux code secret.
#[derive(Resource, Default)]
pub struct Toys {
    pub spin: f32,
    pub angle: f32,
    pub big_heads: bool,
}

pub struct StrollPlugin;

impl Plugin for StrollPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focus>()
            .init_resource::<Toys>()
            .add_systems(Startup, arrive)
            // L'hôte peut nous déplacer pendant qu'on est en pause. Et l'on répond aux questions après s'être demandé
            // si ces mêmes touches étaient un geste.
            .add_systems(Update, listen.run_if(inside).before(look_around))
            .add_systems(Update, (look_around, steer, hands, angle).chain().run_if(playing).before(decide));
    }
}

fn arrive(mut commands: Commands, land: Res<Land>) {
    let island = &land.0;
    let at = vec3(3.0, island.ground(3.0, 9.0), 9.0);
    let mut figure = Figure::new(true, 0.3);
    figure.pack = true;
    let body = commands.spawn((Wears(Looks::default()), figure, Transform::from_translation(at), Visibility::default())).id();
    commands.insert_resource(Solid(Scene::new(island)));
    commands.insert_resource(Hero {
        walker: Walker::new(at, 0.0),
        body,
        stun: 0.0,
        does: None,
        seat: None,
        rail: Rail::default(),
        leaving: false,
        power: None,
        glow: 0.0,
        ready: 0.0,
        spade: None,
        slid: 0.0,
        ninja: false,
        tap: -1.0,
        crossed: false,
        sent: 0.0,
        settled: false,
        konami: 0,
        moon: 0.0,
    });
}

// ------------------------------------------------------------ l'aire de jeux

/// Longueur des chaînes de la balançoire.
const ROPE: f32 = 2.52;

/// D'où pend la balançoire numéro tant, et vers où elle va.
pub fn hook(island: &Island, k: u8) -> (Vec3, f32) {
    let s = island.spot("balancoire");
    (s.local(if k == 0 { -1.1 } else { 1.1 }, 3.2, 0.0), s.yaw)
}

/// L'angle que fait la balançoire quand son passager est là.
pub fn swing_angle(island: &Island, k: u8, at: Vec3) -> f32 {
    let (hook, yaw) = hook(island, k);
    let l = Quat::from_rotation_y(-yaw) * (at - hook);
    l.z.atan2(-l.y)
}

/// De quoi l'on s'allonge : un transat ou une serviette, et de combien le dos y est relevé.
pub fn lounging(island: &Island, seat: Option<Seat>) -> Option<f32> {
    let Some(Seat::Rest(k)) = seat else { return None };
    match island.rests.get(k as usize)?.kind {
        Repose::Deck => Some(0.72),
        Repose::Towel => Some(0.0),
        Repose::Bench | Repose::Ground => None,
    }
}

/// À `s` mètres du départ : où, et vers où. `None` au bout.
fn along(rail: &[Vec3], mut s: f32) -> Option<(Vec3, Vec3)> {
    for w in rail.windows(2) {
        let d = w[0].distance(w[1]);
        if s < d {
            return Some((w[0].lerp(w[1], s / d), (w[1] - w[0]) / d));
        }
        s -= d;
    }
    None
}

impl Hero {
    /// Un pas d'installation. Rend l'élan quand on la quitte.
    fn sit(&mut self, seat: Seat, island: &Island, toys: &Toys, keys: Vec2, jump: bool, dt: f32) -> Option<Vec3> {
        let r = &mut self.rail;
        let flat = |yaw: f32| vec3(yaw.sin(), 0.0, yaw.cos());
        let (at, yaw, vel, out) = match seat {
            Seat::Swing(k) => {
                // Un pendule, que l'on pousse en rythme.
                r.v += (-12.0 / ROPE * r.s.sin() + keys.y * 0.72 - r.v * 0.05) * dt;
                r.s += r.v * dt;
                if r.s.abs() > 1.45 {
                    (r.s, r.v) = (r.s.clamp(-1.45, 1.45), 0.0);
                }
                let (hook, yaw) = hook(island, k);
                let at = hook + Quat::from_rotation_y(yaw) * vec3(0.0, -r.s.cos() * ROPE, r.s.sin() * ROPE);
                let speed = r.v * ROPE;
                // On saute avec tout son élan, même en haut de la course, là où la planche s'arrête un instant.
                let full = ROPE * (r.v * r.v + 24.0 / ROPE * (1.0 - r.s.cos())).sqrt();
                let way = if r.v.abs() > 0.5 { r.v } else { r.s }.signum();
                let out = flat(yaw) * way * full * 1.6 + Vec3::Y * (5.0 + full * 0.6);
                (at, yaw, flat(yaw) * speed, jump.then_some(out))
            }
            Seat::Slide if r.climb > 0.0 => {
                let [foot, top] = island.stairs;
                r.climb -= 3.1 * dt;
                let up = (top - foot).normalize();
                (top - up * r.climb.max(0.0), up.x.atan2(up.z), up * 3.1, None)
            }
            Seat::Slide => {
                r.s += r.v * dt;
                match along(&island.chute, r.s) {
                    Some((at, dir)) => {
                        r.v = (r.v + (-dir.y * 13.0 - r.v * 0.12) * dt).max(2.4);
                        (at, dir.x.atan2(dir.z), dir * r.v, None)
                    }
                    None => {
                        let dir = flat(self.walker.yaw);
                        (self.walker.at, self.walker.yaw, self.walker.vel, Some(dir * r.v + Vec3::Y * 4.0))
                    }
                }
            }
            Seat::Sled => {
                r.s += r.v * dt;
                match along(&island.run, r.s) {
                    Some((at, dir)) => {
                        r.v = (r.v + (-dir.y * 24.0 - r.v * 0.1) * dt).clamp(6.0, 22.0);
                        r.side = (r.side + keys.x * 5.0 * dt).clamp(-1.7, 1.7);
                        r.hop_v -= 20.0 * dt;
                        r.hop = (r.hop + r.hop_v * dt).max(0.0);
                        if r.hop <= 0.0 {
                            r.hop_v = if jump { 5.5 } else { 0.0 };
                        }
                        let at = at + vec3(-dir.z, 0.0, dir.x).normalize() * r.side;
                        let at = at.with_y(island.ground(at.x, at.z).max(-0.3) + 0.3 + r.hop);
                        (at, dir.x.atan2(dir.z) - keys.x * 0.35, dir * r.v, None)
                    }
                    None => {
                        let dir = flat(self.walker.yaw);
                        (self.walker.at, self.walker.yaw, self.walker.vel, Some(dir * r.v + Vec3::Y * 5.0))
                    }
                }
            }
            Seat::Rest(k) => {
                let Some(rest) = island.rests.get(k as usize) else { return Some(Vec3::Y * 2.0) };
                r.idle |= keys == Vec2::ZERO;
                let up = jump || (r.idle && keys != Vec2::ZERO);
                (rest.at, rest.yaw, Vec3::ZERO, up.then_some(flat(rest.yaw) * 2.6 + Vec3::Y * 4.2))
            }
            Seat::Roundabout => {
                let a = toys.angle + r.s;
                let speed = toys.spin * 1.35;
                let run = vec3(a.cos(), 0.0, -a.sin());
                let at = island.spot("tourniquet").at + vec3(a.sin() * 1.3, 0.4, a.cos() * 1.3);
                (at, a + PI, run * speed, jump.then_some(run * speed * 1.7 + flat(a) * 2.0 + Vec3::Y * 7.0))
            }
        };
        let w = &mut self.walker;
        (w.at, w.yaw, w.vel, w.grounded, w.swimming, w.air) = (at, yaw, vel, true, false, 0.0);
        out
    }
}

// ------------------------------------------------------------ ce que l'hôte nous fait

fn listen(time: Res<Time>, mut heard: MessageReader<Heard>, party: Res<Party>, mut hero: ResMut<Hero>, mut eye: ResMut<Eye>) {
    let now = time.elapsed_secs();
    let me = party.me;
    for Heard(e) in heard.read() {
        match e {
            Event::Teleport { player, at, yaw } if *player == me => {
                if std::mem::take(&mut hero.settled) {
                    continue;
                }
                hero.walker = Walker::new(Vec3::from(*at), *yaw);
                (hero.seat, hero.crossed, hero.does) = (None, true, None);
                if eye.target.distance(hero.walker.at) > 12.0 {
                    eye.yaw = yaw + PI;
                }
            }
            Event::Launch { player, vel, loose } if *player == me => {
                hero.walker.launch(Vec3::from(*vel), *loose);
                (hero.seat, hero.does) = (None, None);
                eye.shake = eye.shake.max((Vec3::from(*vel).length() / 24.0).min(1.0));
            }
            Event::Stun { player, seconds } if *player == me => hero.stun = *seconds,
            // Un poisson bien en main, on arme, et…
            Event::Slap { by, .. } if *by == me => hero.does(Stance::Punch, now + 0.3),
            Event::Catch { player, fish, .. } if *player == me => {
                hero.does(if fish.junk() { Stance::Laugh } else { Stance::Cheer }, now + 2.2);
            }
            // Se pencher pour cueillir ou pour tasser le sable ; sauter à pieds joints sur ce qui dépasse.
            Event::Forage { player, .. } | Event::Sand { player, crushed: false, .. } if *player == me => {
                hero.does(Stance::Sneak, now + 0.4);
            }
            Event::Sand { player, crushed: true, .. } if *player == me => {
                let dir = vec3(hero.walker.yaw.sin() * 1.5, 6.4, hero.walker.yaw.cos() * 1.5);
                hero.walker.launch(dir, 0.1);
            }
            Event::Emote { player, emote } if *player == me => {
                let long = matches!(emote.stance(), Stance::Sit | Stance::Dance);
                hero.does(emote.stance(), if long { f32::INFINITY } else { now + 2.1 });
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------ le regard

fn look_around(
    time: Res<Time>,
    (motion, scroll, controls): (Res<AccumulatedMouseMotion>, Res<AccumulatedMouseScroll>, Res<Controls>),
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    focus: Res<Focus>,
    set: Res<Settings>,
    mut eye: ResMut<Eye>,
) {
    if focus.pointer || cursor.single().is_ok_and(|c| c.visible) {
        return;
    }
    // La souris donne un angle, le stick une vitesse.
    let stick = controls.gaze * vec2(3.1, -2.1) * time.delta_secs().min(0.1) * (set.stick as f32 / 100.0);
    let turn = motion.delta * vec2(0.0032, 0.0028) * (set.sense as f32 / 100.0) + stick;
    eye.yaw -= turn.x;
    eye.pitch = (eye.pitch + turn.y * if set.invert { -1.0 } else { 1.0 }).clamp(-0.5, 1.35);
    eye.far = (eye.far - scroll.delta.y * 0.6).clamp(2.6, 12.0);
    if controls.hit(Deed::Zoom) {
        const STEPS: [f32; 3] = [3.4, 6.2, 10.0];
        eye.far = STEPS.into_iter().find(|s| *s > eye.far + 0.3).unwrap_or(STEPS[0]);
    }
}

/// Un vieux code secret, au clavier et à la manette.
const KONAMI: [(KeyCode, GamepadButton); 10] = {
    const UP: (KeyCode, GamepadButton) = (KeyCode::ArrowUp, GamepadButton::DPadUp);
    const DOWN: (KeyCode, GamepadButton) = (KeyCode::ArrowDown, GamepadButton::DPadDown);
    const LEFT: (KeyCode, GamepadButton) = (KeyCode::ArrowLeft, GamepadButton::DPadLeft);
    const RIGHT: (KeyCode, GamepadButton) = (KeyCode::ArrowRight, GamepadButton::DPadRight);
    // La touche A d'un clavier français est à la place du Q américain.
    let (b, a) = ((KeyCode::KeyB, GamepadButton::East), (KeyCode::KeyQ, GamepadButton::South));
    [UP, UP, DOWN, DOWN, LEFT, RIGHT, LEFT, RIGHT, b, a]
};

// ------------------------------------------------------------ les pieds

fn steer(
    (time, keys, controls): (Res<Time>, Res<ButtonInput<KeyCode>>, Res<Controls>),
    (land, solid, party, focus): (Res<Land>, Res<Solid>, Res<Party>, Res<Focus>),
    (mut hero, mut eye, mut specks, mut toys): (ResMut<Hero>, ResMut<Eye>, ResMut<Specks>, ResMut<Toys>),
    (mut hour, rod): (ResMut<Hour>, Res<Rod>),
    mut bodies: Query<(&mut Transform, &mut Figure)>,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().min(0.1));
    let hero = &mut *hero;
    let me = party.me().cloned();
    let ceremony = matches!(party.stage(), Some(Stage::Ceremony(_)));

    let mut held = controls.walk;
    let mut jump = controls.hit(Deed::Jump);
    if focus.busy || ceremony {
        (held, jump) = (Vec2::ZERO, false);
    }
    if keys.get_just_pressed().next().is_some() || controls.pad_any() {
        let good = |k: usize| keys.just_pressed(KONAMI[k].0) || controls.pad_hit(KONAMI[k].1);
        hero.konami = if good(hero.konami) { hero.konami + 1 } else { good(0) as usize };
        if hero.konami == KONAMI.len() {
            (hero.konami, toys.big_heads) = (0, !toys.big_heads);
            party.act(Act::Found(secret::KONAMI as u8));
        }
    }
    // Deux coups brefs vers l'avant : les bras en arrière, et on file.
    if controls.hit(Deed::Ahead) {
        hero.ninja = now - hero.tap < 0.28;
        hero.tap = now;
    }
    hero.ninja |= controls.down(Deed::Dash);
    hero.ninja &= held != Vec2::ZERO;
    hero.stun = (hero.stun - dt).max(0.0);

    let made = me.as_ref().and_then(|m| party.state.as_ref()?.prop(m.hold?)).map(|p| p.make());
    let item = made.map(|m| m.item);
    let carrying = me.as_ref().is_some_and(|m| m.carry.is_some());
    let riding = me.as_ref().is_some_and(|m| m.ride.is_some());
    let fx = me.as_ref().and_then(|m| m.fx);
    let by = me.as_ref().and_then(|m| m.by);
    let hen = matches!(item, Some(Item::Hen | Item::GoldHen));
    let frozen = fx == Some(Fx::Snowman);

    // S'installer et se relever : l'hôte décide du début, on décide de la fin.
    match (me.as_ref().and_then(|m| m.seat), hero.seat) {
        (Some(s), None) if !hero.leaving => {
            hero.seat = Some(s);
            hero.rail = Rail { v: if matches!(s, Seat::Swing(_)) { 0.7 } else { 3.0 }, ..default() };
            match s {
                Seat::Roundabout => {
                    let from = hero.walker.at - land.0.spot("tourniquet").at;
                    hero.rail.s = from.x.atan2(from.z) - toys.angle;
                }
                // Pris par le pied de l'échelle : d'abord, on monte.
                Seat::Slide if hero.walker.at.y < land.0.chute[0].y - 1.5 => {
                    hero.rail.climb = land.0.stairs[0].distance(land.0.stairs[1]);
                }
                _ => {}
            }
            hero.does = None;
        }
        (None, _) => {
            hero.leaving = false;
            if hero.seat.take().is_some() {
                hero.walker.launch(vec3(hero.walker.yaw.sin(), 3.0, hero.walker.yaw.cos()), 0.0);
            }
        }
        _ => {}
    }
    let turning = party.state.as_ref().is_some_and(|s| s.players.iter().any(|p| p.seat == Some(Seat::Roundabout)));
    toys.spin += (if turning { 3.4 } else { 0.0 } - toys.spin) * (1.0 - (-0.7 * dt).exp());
    toys.angle = (toys.angle + toys.spin * dt) % TAU;

    let mut did = vec![];
    let mut stance = Stance::Walk;
    if let Some(Stage::Ceremony(c)) = party.stage() {
        // Chacun à sa place, jusqu'au bout. Les trois premiers ne cachent pas leur joie.
        hero.walker.vel = Vec3::ZERO;
        stance = if c.ranking.iter().take(3).any(|r| r.0 == party.me) { Stance::Cheer } else { Stance::Stand };
    } else if let Some(by) = by {
        if let Some(q) = party.at(by as BodyId) {
            (hero.walker.at, hero.walker.yaw) = (q.at + Vec3::Y * 1.45, q.yaw() + PI / 2.0);
            (hero.walker.vel, hero.walker.grounded, hero.walker.air) = (Vec3::ZERO, true, 0.0);
        }
        if jump {
            party.act(Act::Wiggle);
        }
        stance = Stance::Held;
    } else if let Some(seat) = hero.seat.filter(|_| hero.stun <= 0.0 && !frozen) {
        stance = match seat {
            Seat::Rest(_) if lounging(&land.0, Some(seat)).is_some() => Stance::Bask,
            Seat::Rest(_) => Stance::Rest,
            Seat::Slide if hero.rail.climb > 0.0 => Stance::Climb,
            _ => Stance::Seat,
        };
        if let Some(out) = hero.sit(seat, &land.0, &toys, held, jump, dt) {
            hero.walker.launch(out, 0.25);
            (hero.seat, hero.leaving) = (None, true);
            party.act(Act::Sit(None));
            did.push(Did::Jump);
        }
        if seat == Seat::Sled && hero.rail.hop <= 0.0 {
            spray(&mut specks, hero.walker.at, hero.walker.vel, dt);
        }
    } else {
        let ahead = eye.ahead();
        let mut dir = (ahead * held.y + vec2(-ahead.y, ahead.x) * held.x).normalize_or_zero();
        if fx == Some(Fx::Woozy) {
            // Les jambes ont leur idée sur la question.
            dir = Vec2::from_angle((now * 1.9).sin() * 0.75).rotate(dir);
        }
        // Quand ça tire au bout de la ligne, on ne va nulle part.
        if hero.stun > 0.0 || frozen || rod.fight.is_some() {
            (dir, jump) = (Vec2::ZERO, false);
        }
        // Un stick à peine poussé, c'est la pointe des pieds.
        let calm = controls.down(Deed::Tiptoe) || held != Vec2::ZERO && held.length() < 0.55;
        let speed = match () {
            _ if hero.glow > 0.0 => 0.35,
            _ if carrying || made.is_some_and(|m| m.heavy()) => 0.72,
            _ if fx == Some(Fx::Fast) => 1.75,
            _ if matches!(fx, Some(Fx::Giant | Fx::Pep)) => 1.45,
            _ if fx == Some(Fx::Woozy) => 0.8,
            _ if hero.ninja && !calm => 1.2,
            _ if riding => 1.15,
            _ => 1.0,
        };
        let (spring, light) = match fx {
            Some(Fx::Pep) => (0.28, 0.0),
            Some(Fx::Moon) => (0.1, 0.62),
            Some(Fx::Tiny) => (-0.12, 0.0),
            _ => (0.0, 0.0),
        };
        let held = controls.down(Deed::Jump) && !focus.busy;
        let intent = Intent { dir, run: !calm, jump, held, glide: hen, speed, spring, light };
        hero.walker.step(&solid.0, &land.0, intent, QueryFilter::default(), dt, &mut did);
        let w = &hero.walker;
        // Les pieds sur la glissière et les mains libres : la pente fait le reste.
        let idle = item.is_none() && !carrying && !riding && me.as_ref().is_some_and(|m| !m.rod);
        if idle && w.grounded && now > hero.slid && w.at.distance(land.0.chute[0]) < 0.75 {
            hero.slid = now + 1.2;
            party.act(Act::Sit(Some(Seat::Slide)));
        }
        let moving = vec2(w.vel.x, w.vel.z).length() > 0.4;
        if dir != Vec2::ZERO && hero.does.is_some_and(|d| d.1 > now + 0.35) {
            hero.does = None;
        }
        stance = match () {
            _ if hero.stun > 0.0 || (w.loose > 0.4 && w.air > 0.1 && w.vel.length() > 14.0) => Stance::Dizzy,
            _ if rod.fight.is_some() => Stance::Reel,
            _ if rod.charge.is_some() => Stance::Throw,
            _ if !moving && me.as_ref().is_some_and(|m| m.line.is_some()) => Stance::Fish,
            _ if w.climbing() => Stance::Climb,
            _ if w.swimming => Stance::Swim,
            _ if riding => Stance::Ride,
            _ if !w.grounded && w.air > 0.12 && hen && w.vel.y < 1.0 => Stance::Glide,
            _ if !w.grounded && w.air > 0.08 && w.vel.y < -9.0 => Stance::Fall,
            _ if !w.grounded && w.air > 0.08 => Stance::Air,
            _ if hero.glow > 0.0 => Stance::Charge,
            _ if hero.ninja && !calm && moving => Stance::Ninja,
            _ if calm && moving => Stance::Sneak,
            _ if moving => stance,
            _ => Stance::Stand,
        };
    }
    // Un geste passe devant la marche, pas devant un vol plané.
    if let Some((s, until)) = hero.does {
        if now > until {
            hero.does = None;
        } else if ceremony || matches!(stance, Stance::Stand | Stance::Walk | Stance::Ninja | Stance::Sneak | Stance::Air) {
            stance = s;
        }
    }
    let w = &hero.walker;
    if did.contains(&Did::Bump)
        && let Some(k) = secrets::BLOCKS.iter().position(|b| vec2(b.0, b.1).distance(vec2(w.at.x, w.at.z)) < 1.2)
    {
        party.act(Act::Bump(k as u8));
    }
    if let Some(k) = through(&land.0, &party, w.at) {
        if !std::mem::replace(&mut hero.crossed, true) {
            party.act(Act::Cross(k));
        }
    } else if ["anneauA", "anneauB"].iter().all(|n| land.0.spot(n).at.distance(w.at) > 1.9) {
        hero.crossed = false;
    }
    stare(&eye, &mut hour, &party, &mut hero.moon, now, dt);

    let Ok((mut at, mut f)) = bodies.get_mut(hero.body) else { return };
    let w = &hero.walker;
    at.translation = w.at;
    at.rotation = Quat::from_rotation_y(w.yaw);
    match hero.seat {
        Some(Seat::Swing(k)) => at.rotation *= Quat::from_rotation_x(-swing_angle(&land.0, k, w.at)),
        Some(Seat::Sled | Seat::Slide) if w.vel.length() > 1.0 => {
            at.rotation *= Quat::from_rotation_x(-(w.vel.y / w.vel.length()).clamp(-0.8, 0.8).asin());
        }
        _ => {}
    }
    if riding {
        at.translation.y += 0.62;
    }
    let speed = vec2(w.vel.x, w.vel.z).length();
    f.walk(if w.grounded || w.swimming { speed } else { 0.0 }, dt);
    f.stance = stance;
    for d in did {
        match d {
            Did::Jump => {
                f.squash = -0.45;
                specks.dust(w.at, 4, 1.0);
            }
            Did::Bounce => {
                f.squash = -0.8;
                specks.stars(w.at, 6, 0xffd84a);
            }
            Did::Land(v) => {
                f.squash = (v / 16.0).min(0.9);
                specks.dust(w.at, (v * 0.8) as usize, 1.6);
                if v > 14.0 {
                    eye.shake = 1.0;
                }
            }
            Did::Splash(v) => specks.splash(vec3(w.at.x, land.0.water(w.at.x, w.at.z).unwrap_or(0.0), w.at.z), (v / 14.0).min(1.4)),
            Did::Climb => f.squash = -0.2,
            Did::Bump => specks.stars(w.at + Vec3::Y * 1.6, 3, 0xffffff),
        }
    }

    if now - hero.sent > 0.05 {
        hero.sent = now;
        party.motion(Motion {
            at: w.at.to_array(),
            yaw: w.yaw,
            vel: w.vel.to_array(),
            stance: stance as u8,
            pace: if w.grounded || w.swimming { speed / RUN } else { 0.0 },
        });
    }
    // En pleine glissade, l'œil se range derrière.
    let sliding = matches!(hero.seat, Some(Seat::Sled | Seat::Slide)) && speed > 2.0;
    if sliding {
        let gap = (w.yaw + PI - eye.yaw + PI).rem_euclid(TAU) - PI;
        eye.yaw += gap * (1.0 - (-2.6 * dt).exp());
    }
    // Un géant se regarde de plus loin, un lutin de plus près.
    let (up, wide) = match fx {
        Some(Fx::Giant) => (3.4, 2.0),
        Some(Fx::Tiny) => (0.75, 0.62),
        _ if matches!(stance, Stance::Bask | Stance::Rest) => (0.75, 1.0),
        _ => (1.35, 1.0),
    };
    let far = eye.far * wide;
    eye.wide = wide.max(1.0);
    let sway = if fx == Some(Fx::Woozy) { (now * 1.4).sin() * 0.2 } else { 0.0 };
    eye.roll += (sway - eye.roll) * (1.0 - (-3.0 * dt).exp());
    // Canne en main, on regarde par-dessus l'épaule : sa propre tête cacherait le bouchon.
    let aside = if me.as_ref().is_some_and(|m| m.rod) { vec3(-eye.ahead().y, 0.35, eye.ahead().x) * 1.15 } else { Vec3::ZERO };
    follow(&mut eye, &land.0, &solid.0, w.at + Vec3::Y * up + aside, far, sliding, dt);
}

/// L'œil suit avec souplesse, sans jamais passer à travers un mur.
fn follow(eye: &mut Eye, island: &Island, scene: &Scene, goal: Vec3, far: f32, fast: bool, dt: f32) {
    if eye.target.distance(goal) > 8.0 {
        eye.target = goal;
    }
    let (f, fy) = (1.0 - (-18.0 * dt).exp(), 1.0 - (if fast { -18.0 } else { -9.0 } * dt).exp());
    let gap = goal - eye.target;
    eye.target += gap * vec3(f, fy, f);
    let from = eye.target + eye.back() * far;
    let low = island.ground(from.x, from.z).max(island.water(from.x, from.z).unwrap_or(-99.0)) + 0.25;
    if from.y < low && eye.target.y > DEEP {
        eye.pitch = ((low - eye.target.y) / far).clamp(-0.9, 0.95).asin().max(eye.pitch);
    }
    // Un mur juste derrière : on passe par-dessus la tête plutôt que de s'y coller.
    let rooms = |lift: f32| scene.sweep(eye.target, eye.tilted((eye.pitch + lift).min(1.4)), 0.22, far);
    let want = [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().find(|l| rooms(*l) > 2.6).unwrap_or(0.0).min(1.4 - eye.pitch);
    eye.lift += (want - eye.lift) * (1.0 - (-5.0 * dt).exp());
    let room = scene.sweep(eye.target, eye.back(), 0.22, far).max(0.6);
    // Se rapproche d'un coup devant un mur, s'éloigne doucement.
    let k = if room < eye.now.min(far) { 1.0 } else { 1.0 - (-4.0 * dt).exp() };
    eye.now += (room - eye.now) * k;
}

/// Dans le voile de quel anneau ouvert se trouve-t-on ?
fn through(island: &Island, party: &Party, at: Vec3) -> Option<u8> {
    let fix = &party.state.as_ref()?.fixtures;
    if !matches!(fix.ring, Ring::Open { .. }) {
        return None;
    }
    let k = ["anneauA", "anneauB"].iter().position(|name| {
        let ring = island.spot(name);
        let gap = at - ring.at;
        gap.length() < 1.7 && gap.dot(ring.ahead()).abs() < 0.4
    })?;
    (!fix.iris[k]).then_some(k as u8)
}

/// À force de fixer la lune, elle cligne de l'œil.
fn stare(eye: &Eye, hour: &mut Hour, party: &Party, since: &mut f32, now: f32, dt: f32) {
    let sky = sky::light(hour.phase, false).0;
    let night = sky::darkness(hour.phase) > 0.5 && eye.target.y > DEEP;
    *since = if night && (-eye.back()).dot(sky.moon.xyz()) > 0.985 { *since + dt } else { 0.0 };
    if *since > 1.8 {
        *since = -4.0;
        hour.wink = now + 0.9;
        party.act(Act::Found(secret::MOON as u8));
    }
}

/// La neige que soulève la luge.
fn spray(specks: &mut Specks, at: Vec3, vel: Vec3, dt: f32) {
    for _ in 0..(dt * 110.0 + specks.dice.next()) as usize {
        let side = specks.dice.range(-0.35, 0.35);
        let up = specks.dice.range(0.6, 2.2);
        let mut s = Speck::new(Sort::Smoke, at + vec3(side, -0.15, side), 0.17, 0.6, 0xffffff);
        s.vel = -vel * 0.12 + vec3(side * 4.0, up, side * 4.0);
        (s.fall, s.drag, s.grow, s.alpha, s.angle) = (4.0, 1.4, 0.6, 0.75, side * 20.0);
        specks.add(s);
    }
}

// ------------------------------------------------------------ les mains

/// Quelqu'un à peu près dans cette direction : le lancer se corrige tout seul vers lui.
fn aim(party: &Party, from: Vec3, look: Vec3, shot: Shot) -> Vec3 {
    let flat = vec2(look.x, look.z).normalize_or(Vec2::Y);
    let bodies = (0..8).chain(FOLK..FOLK + 16).filter(|id| *id != party.me as BodyId);
    let best = bodies
        .filter_map(|id| {
            let to = party.at(id)?.at + Vec3::Y * 0.9 - from;
            let d = vec2(to.x, to.z).length();
            let line = vec2(to.x, to.z).dot(flat) / d.max(0.01);
            (d < 24.0 && line > 0.965 && to.y.abs() < 9.0).then_some((line, to, d))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0));
    match best {
        Some((_, to, d)) => {
            let t = d / shot.speed();
            (to + Vec3::Y * shot.fall() * t * t * 0.5).normalize()
        }
        None => (look + Vec3::Y * 0.12).normalize(),
    }
}

fn hands(
    time: Res<Time>,
    controls: Res<Controls>,
    (party, focus): (Res<Party>, Res<Focus>),
    eye: Res<Eye>,
    mut hero: ResMut<Hero>,
    mut specks: ResMut<Specks>,
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().min(0.1));
    let Some(me) = party.me() else { return };
    if !focus.asked
        && !focus.busy
        && hero.stun <= 0.0
        && let Some(e) = controls.number.and_then(game::Emote::from_u8).or(controls.mood)
    {
        party.act(Act::Emote(e));
    }
    let free = !focus.busy
        && !matches!(party.stage(), Some(Stage::Ceremony(_)))
        && hero.stun <= 0.0
        && me.by.is_none()
        && me.ride.is_none()
        && hero.seat.is_none()
        && !me.rod
        && me.fx != Some(Fx::Snowman);
    if !free {
        (hero.power, hero.glow, hero.spade) = (None, 0.0, None);
        return;
    }
    let look = eye.look();
    let held = me.hold.and_then(|h| party.state.as_ref()?.prop(h)).map(|p| p.item);
    let tool = held.filter(|i| i.tool().is_some());
    let full = me.hold.is_some() || me.carry.is_some();
    let ahead = eye.ahead();
    let face = ahead.x.atan2(ahead.y);
    // Le fer touche terre à la fin du geste, quand l'hôte sait déjà vers où l'on s'est tourné.
    if hero.spade.take_if(|at| now >= *at).is_some() && tool == Some(Item::Shovel) {
        party.act(Act::Dig);
    }
    if let Some(tool) = tool.filter(|_| hero.power.is_none() && now > hero.ready) {
        // La pelle continue tant que l'on tient le bouton.
        if tool == Item::Shovel && controls.down(Deed::Hit) && hero.walker.grounded {
            (hero.ready, hero.spade) = (now + 0.66, Some(now + 0.24));
            hero.walker.yaw = face;
            hero.does(Stance::Dig, now + 0.52);
        } else if tool != Item::Shovel && controls.hit(Deed::Hit) {
            hero.ready = now + 0.4;
            party.act(Act::Eat);
        }
    }
    if full {
        // Le reste se lance, avec l'un ou l'autre bouton. Plus on tient, plus ça part loin.
        let throws = |d: Deed| d == Deed::Aim || tool.is_none();
        let both = [Deed::Hit, Deed::Aim];
        if both.into_iter().any(|d| throws(d) && controls.hit(d)) {
            hero.power = Some(0.0);
        }
        if let Some(p) = hero.power {
            hero.walker.yaw = face;
            let p = (p + dt / 0.8).min(1.0);
            hero.power = Some(p);
            if !both.into_iter().any(|d| throws(d) && controls.down(d)) {
                hero.power = None;
                let dir = (look + Vec3::Y * 0.3).normalize();
                party.act(Act::Throw { dir: dir.to_array(), power: p });
                hero.does(Stance::Punch, now + 0.22);
            }
        }
    } else {
        hero.power = None;
        if controls.hit(Deed::Hit) && now > hero.ready {
            hero.ready = now + 0.34;
            hero.walker.yaw = face;
            hero.does(Stance::Punch, now + 0.24);
            party.act(Act::Punch { dir: vec3(ahead.x, 0.0, ahead.y).to_array() });
        }
    }

    let from = hero.walker.at + Vec3::Y * 1.1;
    if me.snow > 0 && !full {
        hero.glow = 0.0;
        if controls.down(Deed::Aim) && now > hero.ready {
            hero.ready = now + 0.36;
            hero.walker.yaw = face;
            hero.does(Stance::Throw, now + 0.16);
            party.act(Act::Snowball { dir: aim(&party, from, look, Shot::Snow).to_array() });
        }
    } else if full || !controls.down(Deed::Aim) || (hero.glow == 0.0 && !controls.hit(Deed::Aim)) {
        // Sans neige en poche, garder le bouton enfoncé rassemble une drôle de lumière.
        if hero.glow >= 1.0 && !full {
            hero.walker.yaw = face;
            hero.does(Stance::Punch, now + 0.45);
            party.act(Act::Energy { dir: aim(&party, from, look, Shot::Energy).to_array() });
        }
        hero.glow = 0.0;
    } else {
        hero.walker.yaw = face;
        hero.glow = (hero.glow + dt / 1.5).min(1.0);
        let k = hero.glow;
        let turn = Quat::from_rotation_y(hero.walker.yaw);
        let palms = hero.walker.at + turn * vec3(-0.35, 0.75, 0.2);
        let mut halo = Speck::new(Sort::Halo, palms, 0.25 + k * 0.55 + (now * 40.0).sin() * 0.03, 1.0, 0x6fd0ff);
        halo.alpha = 0.35 + k * 0.5;
        specks.hold(halo, 0.0);
        if specks.dice.next() < dt * 40.0 {
            let d = vec3(specks.dice.range(-1.0, 1.0), specks.dice.range(-1.0, 1.0), specks.dice.range(-1.0, 1.0));
            let mut s = Speck::new(Sort::Spark, palms + d, 0.08 + k * 0.05, 0.3, 0xaee8ff);
            s.vel = -d * 3.2;
            specks.add(s);
        }
    }
}

/// Le temps de l'hôte, en secondes : ce qui tourne tout seul est au même point chez tout le monde.
pub fn host_time(party: &Party) -> f32 {
    party.now * STEP
}
