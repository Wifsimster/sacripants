//! La canne à pêche : viser, ferrer, et tenir tête à ce qui se débat. Et tout ce qu'on en voit, chez soi et chez les autres.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use game::{Act, BodyId, Event, FOLK, Fight, Fish, Outcome, PlayerId, Pull, Rank, Shot, Stage, Water, fish};
use world::Island;
use world::island::DEEP as BELOW;

use crate::cast::{Body, Shown};
use crate::eye::Eye;
use crate::hud::{Hud, Regions, Slot, panel, shown};
use crate::look::library::{Library, WHITE, piece, tag};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::menu::{Menu, playing};
use crate::party::{Heard, Party};
use crate::rig::{Figure, Stance};
use crate::sound::{Noise, Play};
use crate::stroll::{Focus, Hero};
use crate::ui::{Fonts, GOLD, Motion, PAPER, PLUM, RED, SHADE, column, hex, row};

/// Une prise que l'on montre un moment.
pub struct Prize {
    fish: Fish,
    points: u32,
    new: bool,
    record: bool,
    until: f32,
}

/// Là où tomberait le bouchon si on lâchait maintenant.
#[derive(Clone, Copy, PartialEq)]
struct Mark {
    at: Vec3,
    /// Sur quelqu'un ou quelque chose ; sinon, dans un banc de poissons.
    body: bool,
    shoal: bool,
    wet: bool,
}

/// Le bouchon de quelqu'un.
struct Bob {
    at: Vec3,
    /// En vol : le numéro du tir et sa vitesse.
    air: Option<(u16, Vec3)>,
    pull: Pull,
    /// Où il a touché l'eau.
    home: Vec3,
    /// Il plonge un instant, pour une petite touche.
    dip: f32,
    /// Prochaine éclaboussure.
    next: f32,
    since: f32,
    entity: Entity,
}

#[derive(Resource, Default)]
pub struct Rod {
    /// Élan du lancer, de 0 à 1 et retour, tant que le bouton est tenu.
    pub charge: Option<f32>,
    mark: Option<Mark>,
    /// Ce qui se passe au bout de la ligne.
    pub fight: Option<Fight>,
    /// L'hôte a confirmé le combat : on se fie désormais à ce qu'il en dit.
    known: bool,
    pub pulling: bool,
    helpers: usize,
    pub prize: Option<Prize>,
    bobs: HashMap<BodyId, Bob>,
    /// Le poisson saute hors de l'eau : depuis quand, et son double dans la scène.
    leap: Option<(f32, Entity)>,
}

impl Rod {
    /// Une ligne attend, mord ou se bat : l'instant n'est pas à la promenade.
    pub fn bites(&self, me: PlayerId) -> bool {
        self.bobs.get(&(me as BodyId)).is_some_and(|b| b.pull == Pull::Bite)
    }
}

/// La couleur de chaque rang.
pub fn tint(rank: Rank) -> u32 {
    match rank {
        Rank::Junk => 0xb8a88a,
        Rank::Common => 0x6cc84a,
        Rank::Fair => 0x3fb8e8,
        Rank::Rare => 0xa56cf0,
        Rank::Legend => 0xffa52a,
    }
}

pub struct RodPlugin;

impl Plugin for RodPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rod>()
            .add_systems(Startup, spool)
            .add_systems(Update, rest.run_if(not(playing)))
            .add_systems(Update, (listen, float, shoals, screen, needles).chain().after(crate::hud::decide))
            .add_systems(PostUpdate, spin.after(TransformSystems::Propagate));
    }
}

/// En pause, les mains lâchent tout ; la partie finie, le poisson aussi.
fn rest(party: Res<Party>, mut rod: ResMut<Rod>, mut hero: ResMut<Hero>) {
    if hero.power.is_some() || hero.glow > 0.0 {
        (hero.power, hero.glow) = (None, 0.0);
    }
    if rod.charge.is_some() || rod.pulling || (rod.fight.is_some() && !party.on()) {
        (rod.charge, rod.mark, rod.pulling) = (None, None, false);
        if !party.on() {
            rod.fight = None;
        }
    }
}

// ------------------------------------------------------------ les mains

/// Le temps d'aller au bout de l'élan.
const SWING: f32 = 1.05;
/// Au plus près, et au plus loin.
const NEAR: f32 = 2.5;
const FAR: f32 = 21.0;

/// Sortir la canne, lancer, ferrer, mouliner.
pub fn angle(
    time: Res<Time>,
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    (party, focus, land, eye): (Res<Party>, Res<Focus>, Res<Land>, Res<Eye>),
    (mut hero, mut rod): (ResMut<Hero>, ResMut<Rod>),
    (mut heard, mut play): (MessageWriter<Heard>, MessageWriter<Play>),
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().min(0.1));
    let rod = &mut *rod;
    let Some(me) = party.me() else { return };
    let free = !focus.busy && hero.stun <= 0.0 && !matches!(party.stage(), Some(Stage::Ceremony(_)));
    if keys.just_pressed(KeyCode::KeyR) && free && me.by.is_none() && rod.fight.is_none() {
        party.act(Act::Rod(!me.rod));
    }
    if !me.rod {
        (rod.charge, rod.mark, rod.fight, rod.pulling) = (None, None, None, false);
        return;
    }
    let press = mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyCode::KeyE);
    let hold = mouse.pressed(MouseButton::Left) || keys.pressed(KeyCode::KeyE);

    if let Some(mut fight) = rod.fight.take() {
        let fighting = me.line.is_some_and(|l| l.pull == Pull::Fight);
        rod.known |= fighting;
        if rod.known && !fighting {
            return;
        }
        rod.pulling = !focus.busy && (hold || keys.pressed(KeyCode::Space));
        if let Some(l) = me.line {
            hero.walker.yaw = towards(hero.walker.at, Vec3::from(l.at)).unwrap_or(hero.walker.yaw);
        }
        let close = |p: &&game::PlayerInfo| {
            p.id != party.me && p.online && party.at(p.id as BodyId).is_some_and(|q| q.at.distance(hero.walker.at) < 2.6)
        };
        rod.helpers = party.state.iter().flat_map(|s| &s.players).filter(close).count();
        let word = match fight.step(rod.pulling, rod.helpers, dt) {
            None => {
                rod.fight = Some(fight);
                return;
            }
            Some(Outcome::Landed) => {
                party.act(Act::Land(true));
                return;
            }
            Some(Outcome::Snapped) => "CLAC ! La ligne a cassé. Il fallait le laisser se fatiguer.",
            Some(Outcome::Slipped) => "Trop de mou : il s'est décroché. Et il rit.",
        };
        party.act(Act::Land(false));
        play.write(Play::new(Noise::Snap));
        heard.write(Heard(Event::Notice(word.into())));
        rod.pulling = false;
        return;
    }
    rod.pulling = false;

    if let Some(line) = me.line {
        (rod.charge, rod.mark) = (None, None);
        // Pour E, l'interface s'en charge déjà.
        if free && mouse.just_pressed(MouseButton::Left) && matches!(line.pull, Pull::Wait | Pull::Bite) {
            party.act(Act::Strike);
        }
        return;
    }
    if !free || !hero.walker.grounded || hero.walker.swimming {
        (rod.charge, rod.mark) = (None, None);
        return;
    }
    if press {
        rod.charge = Some(0.0);
    }
    let Some(c) = rod.charge else { return };
    if hold {
        // L'élan monte, redescend, et recommence : à soi de lâcher au bon moment.
        let c = (c + dt / SWING) % 2.0;
        let ahead = eye.ahead();
        hero.walker.yaw = ahead.x.atan2(ahead.y);
        rod.mark = Some(mark(&party, &land.0, hero.walker.at, ahead, 1.0 - (1.0 - c).abs()));
        rod.charge = Some(c);
    } else {
        rod.charge = None;
        // Un appui bref n'a rien visé : un lancer moyen, droit devant, là où il y a de l'eau.
        let quick = (c < 0.13).then(|| {
            let all = [0.42, 0.3, 0.55, 0.15, 0.7, 0.0, 0.85, 1.0].map(|force| mark(&party, &land.0, hero.walker.at, eye.ahead(), force));
            all.into_iter().find(|m| m.wet).unwrap_or(all[0])
        });
        if let Some(m) = quick.or(rod.mark.take()) {
            party.act(Act::Cast { to: m.at.to_array() });
            hero.does(Stance::Fish, now + 0.5);
        }
    }
}

fn towards(from: Vec3, to: Vec3) -> Option<f32> {
    let gap = (to - from).xz();
    (gap.length() > 0.3).then(|| gap.x.atan2(gap.y))
}

fn mark(party: &Party, island: &Island, from: Vec3, ahead: Vec2, force: f32) -> Mark {
    let to = from.xz() + ahead * (NEAR + (FAR - NEAR) * force);
    // Quelqu'un tout près du point visé : c'est sûrement après lui qu'on en a.
    let state = party.state.as_ref();
    let props = state.iter().flat_map(|s| &s.props).filter(|p| state.is_some_and(|s| s.holder(p.id).is_none())).map(|p| p.id);
    let all = (0..8).chain(FOLK..FOLK + 32).filter(|id| *id != party.me as BodyId).chain(props);
    let near = |id: BodyId| {
        let at = party.at(id)?.at;
        let d = at.xz().distance(to);
        (d < 1.7 && (at.y - from.y).abs() < 5.0).then_some((d, at, id))
    };
    if let Some((_, at, id)) = all.filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0)) {
        return Mark { at: at + Vec3::Y * if id < game::PROPS { 0.7 } else { 0.0 }, body: true, shoal: false, wet: false };
    }
    let probe = vec3(to.x, from.y, to.y);
    let water = Water::at(island, probe);
    let y = match water {
        Some((_, level)) => level,
        None if from.y < BELOW => from.y,
        None => island.ground(to.x, to.y),
    };
    let shoals = state.iter().flat_map(|s| s.fixtures.shoals);
    let shoal = shoals.into_iter().any(|s| vec2(s[0] as f32, s[1] as f32).distance(to) < 3.4) && from.y > BELOW;
    Mark { at: vec3(to.x, y, to.y), body: false, shoal, wet: water.is_some() }
}

// ------------------------------------------------------------ ce qu'on apprend

fn listen(
    mut commands: Commands,
    time: Res<Time>,
    (party, library, paints): (Res<Party>, Res<Library>, Res<Paints>),
    (mut rod, mut specks): (ResMut<Rod>, ResMut<Specks>),
    mut heard: MessageReader<Heard>,
) {
    let now = time.elapsed_secs();
    let rod = &mut *rod;
    for Heard(e) in heard.read() {
        match e {
            Event::Shot { id, by, shot: Shot::Lure, from, vel } if *by < FOLK => {
                let at = Vec3::from(*from);
                let bob = |entity| Bob {
                    at,
                    air: Some((*id, Vec3::from(*vel))),
                    pull: Pull::Fly,
                    home: at,
                    dip: 0.0,
                    next: 0.0,
                    since: now,
                    entity,
                };
                let entity = match rod.bobs.remove(by) {
                    Some(b) => b.entity,
                    None => bobber(&mut commands, &library, &paints),
                };
                rod.bobs.insert(*by, bob(entity));
            }
            Event::Burst { id, shot: Shot::Lure, at } => {
                if let Some(b) = rod.bobs.values_mut().find(|b| b.air.is_some_and(|a| a.0 == *id)) {
                    (b.air, b.at, b.home, b.since) = (None, Vec3::from(*at), Vec3::from(*at), now);
                }
            }
            Event::Nibble { player } => {
                if let Some(b) = rod.bobs.get_mut(&(*player as BodyId)) {
                    b.dip = 1.0;
                    specks.ripple(b.home, 0.5);
                }
            }
            Event::Bite { player } => {
                if let Some(b) = rod.bobs.get_mut(&(*player as BodyId)) {
                    b.pull = Pull::Bite;
                    specks.splash(b.home, 0.35);
                }
            }
            Event::Hooked { fish, seed } => {
                (rod.fight, rod.known) = (Some(Fight::new(*fish, *seed)), false);
            }
            Event::Catch { player, fish, points, new, record } if *player == party.me => {
                (rod.fight, rod.pulling) = (None, false);
                rod.prize = Some(Prize { fish: *fish, points: *points, new: *new, record: *record, until: now + 6.5 });
            }
            _ => {}
        }
    }
    rod.prize.take_if(|p| now > p.until || !party.ready());
}

// ------------------------------------------------------------ ce qui flotte

/// Un bouchon de dessin animé : on doit le voir plonger à vingt mètres.
const BOBBER: f32 = 1.9;

fn bobber(commands: &mut Commands, library: &Library, paints: &Paints) -> Entity {
    let away = Transform::from_xyz(0.0, -500.0, 0.0).with_scale(Vec3::splat(BOBBER));
    commands.spawn((piece(library, paints, "bobber", WHITE, WHITE), away, NotShadowCaster)).id()
}

/// Les bouchons volent, flottent, plongent, et reviennent en zigzag.
fn float(
    mut commands: Commands,
    time: Res<Time>,
    (party, land, hero, shown): (Res<Party>, Res<Land>, Res<Hero>, Res<Shown>),
    (library, paints): (Res<Library>, Res<Paints>),
    (mut rod, mut specks): (ResMut<Rod>, ResMut<Specks>),
    folk: Query<(&Body, &Transform, &Figure)>,
    mut places: Query<&mut Transform, Without<Body>>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().min(0.05));
    let rod = &mut *rod;
    if let Some(m) = rod.mark.filter(|_| rod.charge.is_some()) {
        aimed(&mut specks, &hero, m, t);
    }
    // Firmin pêche aussi, quand il ne dort pas. Il n'attrape jamais rien.
    for (b, at, f) in folk.iter().filter(|(b, ..)| b.id >= FOLK) {
        let out = f.stance == Stance::Fish;
        if out && !rod.bobs.contains_key(&b.id) {
            let to = at.translation + at.rotation * vec3(0.4, 0.0, 6.5);
            let Some((_, level)) = Water::at(&land.0, to) else { continue };
            let entity = bobber(&mut commands, &library, &paints);
            let home = to.with_y(level);
            rod.bobs.insert(b.id, Bob { at: home, air: None, pull: Pull::Wait, home, dip: 0.0, next: 0.0, since: t, entity });
        } else if !out && let Some(b) = rod.bobs.remove(&b.id) {
            commands.entity(b.entity).despawn();
        }
    }
    let state = party.state.as_ref();
    let (fight, me) = (rod.fight.as_ref(), party.me as BodyId);
    rod.bobs.retain(|id, b| {
        let line = state.and_then(|s| s.player(*id as PlayerId)).filter(|p| *id < FOLK && p.online).and_then(|p| p.line);
        // L'état arrive un peu après l'annonce du lancer : on laisse au bouchon le temps d'exister.
        let gone =
            state.is_none() || (*id < FOLK && line.is_none() && b.air.is_none() && t - b.since > 0.35) || t - b.since > 200.0 && *id < FOLK;
        if gone {
            commands.entity(b.entity).despawn();
            return false;
        }
        if let Some(l) = line.filter(|l| l.pull != Pull::Fly && b.air.is_none()) {
            if b.pull == Pull::Bite && l.pull == Pull::Fight {
                b.since = t;
            }
            // L'annonce d'une touche devance l'état.
            if !(b.pull == Pull::Bite && l.pull == Pull::Wait) {
                b.pull = l.pull;
            }
            b.home = Vec3::from(l.at);
        }
        if let Some((_, vel)) = &mut b.air {
            vel.y -= Shot::Lure.fall() * dt;
            b.at += *vel * dt;
            if t - b.since > Shot::Lure.life() {
                b.air = None;
            }
        } else {
            b.dip = (b.dip - dt * 2.6).max(0.0);
            let wave = (t * 2.3 + *id as f32).sin() * 0.025;
            let owner = shown.0.get(id).copied().unwrap_or(b.home);
            b.at = match b.pull {
                Pull::Fight => {
                    let own = fight.filter(|_| *id == me);
                    let far = own.map_or((1.0 - (t - b.since) * 0.09).max(0.35), |f| f.far);
                    let wild = own.map_or((t * 0.7 + *id as f32).sin() > 0.2, |f| f.wild);
                    let gap = (b.home - owner).with_y(0.0);
                    let ahead = gap.normalize_or(Vec3::Z);
                    // Il tire à droite, puis à gauche, et revient malgré lui.
                    let side = vec3(ahead.z, 0.0, -ahead.x) * (t * 1.9).sin() * far * if wild { 2.0 } else { 0.9 };
                    let to = (owner + ahead * (2.2 + (gap.length() - 2.2).max(0.0) * far) + side).with_y(b.home.y - 0.06);
                    if t > b.next {
                        b.next = t + if wild { 0.16 } else { 0.5 };
                        if wild {
                            specks.splash(to, 0.22);
                        } else {
                            specks.ripple(to, 0.6);
                        }
                    }
                    b.at.lerp(to, 1.0 - (-7.0 * dt).exp())
                }
                Pull::Bite => b.home - Vec3::Y * (0.42 + 0.12 * (t * 23.0).sin()),
                _ => b.home + Vec3::Y * (wave - 0.2 * (b.dip * PI).sin()),
            };
            if b.pull == Pull::Bite && t > b.next {
                b.next = t + 0.22;
                specks.ripple(b.home, 0.8);
            } else if b.pull == Pull::Wait && t > b.next {
                b.next = t + 1.9;
                specks.ripple(b.home, 0.22);
            }
        }
        if let Ok(mut at) = places.get_mut(b.entity) {
            at.translation = b.at;
            let lean = if b.air.is_some() { t * 14.0 } else { (t * 1.7).sin() * 0.16 };
            at.rotation = Quat::from_rotation_z(lean);
        }
        true
    });
    leap(&mut commands, &library, &paints, rod, &mut specks, &mut places, me, t);
}

/// Où ça tombera : quelques points dans l'air, et un rond qui respire.
fn aimed(specks: &mut Specks, hero: &Hero, m: Mark, t: f32) {
    let color = if m.body {
        0xff5a4a
    } else if m.shoal {
        GOLD
    } else if m.wet {
        0xffffff
    } else {
        // Sur la terre ferme, rien à attendre.
        0x8d8794
    };
    let from = fish::tip(hero.walker.at, hero.walker.yaw);
    let whole = fish::flight((m.at - from).xz().length().max(1.5));
    let vel = fish::lob(from, m.at, Shot::Lure.fall(), whole);
    for k in 1..12 {
        let s = ((k as f32 + (t * 2.5).fract()) / 12.0) * whole;
        let at = from + vel * s - Vec3::Y * Shot::Lure.fall() * s * s / 2.0;
        let mut dot = Speck::new(Sort::Flake, at, 0.05, 1.0, color);
        dot.alpha = 0.85;
        specks.hold(dot, 0.0);
    }
    for (size, alpha) in [(0.55 + (t * 7.0).sin() * 0.06, 1.0), (0.2, 0.7)] {
        let mut ring = Speck::new(Sort::Ripple, m.at + Vec3::Y * 0.08, size, 1.0, color);
        ring.alpha = alpha;
        specks.hold(ring, 0.0);
    }
}

/// Quand ça se débat, ça saute. On voit enfin de quoi il s'agit.
#[allow(clippy::too_many_arguments)]
fn leap(
    commands: &mut Commands,
    library: &Library,
    paints: &Paints,
    rod: &mut Rod,
    specks: &mut Specks,
    places: &mut Query<&mut Transform, Without<Body>>,
    me: BodyId,
    t: f32,
) {
    const AIR: f32 = 0.85;
    let bob = rod.bobs.get(&me).map(|b| b.at);
    let wild = rod.fight.as_ref().filter(|f| f.wild && f.far < 0.93).map(|f| f.fish);
    if rod.leap.is_none()
        && let (Some(f), Some(at)) = (wild, bob)
        && !f.is(fish::id::BOOT)
    {
        let size = f.long().clamp(0.35, 3.2);
        let e = commands
            .spawn((piece(library, paints, f.kind().model, WHITE, WHITE), Transform::from_translation(at).with_scale(Vec3::splat(size))));
        rod.leap = Some((t, e.id()));
        specks.splash(at, 0.4 + size * 0.2);
    }
    let Some((since, e)) = rod.leap else { return };
    let k = (t - since) / AIR;
    if k > 1.0 {
        // Un saut par colère : il attend que ça passe avant de recommencer.
        if let Ok(mut at) = places.get_mut(e)
            && at.translation.y > -400.0
        {
            specks.splash(at.translation, 0.5);
            at.translation.y = -500.0;
        }
        if wild.is_none() {
            commands.entity(e).despawn();
            rod.leap = None;
        }
        return;
    }
    if let (Ok(mut at), Some(to)) = (places.get_mut(e), bob) {
        let up = 4.0 * k * (1.0 - k);
        let high = 0.7 + at.scale.x * 0.35;
        at.translation = to + vec3((k - 0.5) * 0.9, up * high - 0.1, 0.0);
        at.rotation =
            Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_x((k - 0.5) * 2.4) * Quat::from_rotation_z((t * 19.0).sin() * 0.35);
        if specks.dice.next() < 0.5 {
            let mut s = Speck::new(Sort::Flake, at.translation, 0.05, 0.6, 0xeafaff);
            s.fall = 9.0;
            specks.add(s);
        }
    }
}

// ------------------------------------------------------------ les bancs

/// Un poisson d'un banc : lequel, et combien.
#[derive(Component)]
struct Swimmer(usize, usize);

const SWIMMERS: usize = 6;

/// Là où ça frétille, il y a du monde : de petits sauts, à tour de rôle.
fn shoals(
    mut commands: Commands,
    time: Res<Time>,
    (party, land, eye): (Res<Party>, Res<Land>, Res<Eye>),
    (library, paints): (Res<Library>, Res<Paints>),
    mut specks: ResMut<Specks>,
    mut all: Query<(Entity, &Swimmer, &mut Transform, &mut Visibility)>,
) {
    let Some(state) = party.state.as_ref() else {
        for (e, ..) in &all {
            commands.entity(e).despawn();
        }
        return;
    };
    if all.is_empty() {
        for (k, n) in (0..state.fixtures.shoals.len()).flat_map(|k| (0..SWIMMERS).map(move |n| (k, n))) {
            let model = ["fish:sardine", "fish:maquereau", "fish:hareng", "fish:saumon"][k % 4];
            commands.spawn((Swimmer(k, n), piece(&library, &paints, model, WHITE, WHITE), Transform::default(), Visibility::Hidden));
        }
        return;
    }
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().min(0.05));
    let island = &*land.0;
    for (_, s, mut at, mut seen) in &mut all {
        let spot = state.fixtures.shoals[s.0];
        let mid = vec2(spot[0] as f32, spot[1] as f32);
        let level = island.water(mid.x, mid.y);
        let near = eye.target.y > BELOW && eye.target.xz().distance(mid) < 75.0;
        let Some(level) = level.filter(|_| near) else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        // Un saut sur un tiers du temps, chacun son tour et chacun son chemin.
        let turn = t * 0.36 + s.1 as f32 / SWIMMERS as f32 + s.0 as f32 * 0.31;
        let (k, lap) = (turn.fract() / 0.34, turn.floor());
        let a = (lap * 2.4 + s.1 as f32 * 1.7) % TAU;
        let start = mid + Vec2::from_angle(a) * 1.1;
        let way = Vec2::from_angle(a + 2.5);
        let up = k < 1.0;
        let p = start + way * 1.7 * k;
        let place = vec3(p.x, level + 0.75 * 4.0 * k * (1.0 - k) - 0.12, p.y);
        if up != (*seen == Visibility::Inherited) {
            let edge = if up { start } else { start + way * 1.7 };
            specks.splash(vec3(edge.x, level, edge.y), 0.08);
        }
        seen.set_if_neq(if up { Visibility::Inherited } else { Visibility::Hidden });
        if up {
            *at = Transform::from_translation(place)
                .with_rotation(Quat::from_rotation_y(way.x.atan2(way.y)) * Quat::from_rotation_x((k - 0.5) * 2.0))
                .with_scale(Vec3::splat(0.62));
        }
        if s.1 == 0 && specks.dice.next() < dt * 1.6 {
            let (x, z) = (specks.dice.range(-2.4, 2.4), specks.dice.range(-2.4, 2.4));
            specks.ripple(vec3(mid.x + x, level, mid.y + z), 0.35);
        }
    }
}

// ------------------------------------------------------------ le fil

/// Toutes les lignes tiennent dans un seul maillage, refait à chaque image.
#[derive(Resource)]
struct Thread(Handle<Mesh>);

const STEPS: usize = 16;

fn thread(points: &[[f32; 3]], normals: &[[f32; 3]], idx: Vec<u32>) -> Mesh {
    let n = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points.to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0; 2]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0; 2]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0; 4]; n])
        .with_inserted_indices(Indices::U32(idx))
}

/// Un point invisible : un maillage vide ne plaît pas à la carte graphique.
fn nothing() -> Mesh {
    thread(&[[0.0, -99.0, 0.0]; 3], &[[0.0, 1.0, 0.0]; 3], vec![0, 1, 2])
}

fn spool(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, paints: Res<Paints>) {
    let mesh = meshes.add(nothing());
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paints.thing.clone()), tag(WHITE, WHITE), NoFrustumCulling, NotShadowCaster));
    commands.insert_resource(Thread(mesh));
}

/// Du bout de chaque canne à son bouchon, un ruban toujours tourné vers l'œil.
fn spin(
    (rod, thread_, hero, party): (Res<Rod>, Res<Thread>, Res<Hero>, Res<Party>),
    mut meshes: ResMut<Assets<Mesh>>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    others: Query<(&Body, &Transform, &Figure)>,
    mine: Query<(&Transform, &Figure), Without<Body>>,
    mut was: Local<bool>,
) {
    let Some(eye) = eye.iter().next().map(|e| e.translation()) else { return };
    // Au loin, un fil ne se voit pas : autant ne pas le refaire à chaque image.
    let near = |b: &Bob| b.at.distance(eye) < 60.0;
    let any = rod.bobs.values().any(near);
    if !std::mem::replace(&mut *was, any) && !any {
        return;
    }
    let mut tips: HashMap<BodyId, Vec3> = others.iter().filter_map(|(b, at, f)| Some((b.id, f.tip(at)?))).collect();
    if let Some(tip) = mine.get(hero.body).ok().and_then(|(at, f)| f.tip(at)) {
        tips.insert(party.me as BodyId, tip);
    }
    let (mut pos, mut nrm, mut idx) = (vec![], vec![], vec![]);
    for (id, b) in rod.bobs.iter().filter(|(_, b)| near(b)) {
        let Some(a) = tips.get(id) else { continue };
        let end = b.at + Vec3::Y * 0.22 * BOBBER;
        let long = a.distance(end);
        let sag = match b.pull {
            Pull::Fly => 0.05,
            Pull::Wait => 0.08,
            Pull::Bite => 0.03,
            Pull::Fight => 0.0,
        } * long;
        let first = pos.len() as u32;
        for k in 0..=STEPS {
            let s = k as f32 / STEPS as f32;
            let mut p = a.lerp(end, s) - Vec3::Y * sag * 4.0 * s * (1.0 - s);
            if b.air.is_none() {
                // Le mou se pose sur l'eau.
                p.y = p.y.max(b.home.y + 0.03);
            }
            let look = eye - p;
            let side = (end - *a).cross(look).normalize_or(Vec3::X) * (0.004 + look.length() * 0.00095);
            for q in [p - side, p + side] {
                pos.push(q.to_array());
                nrm.push([0.0, 1.0, 0.0]);
            }
            if k < STEPS {
                let i = first + k as u32 * 2;
                // Les deux faces : le ruban n'a pas d'envers.
                idx.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2, i, i + 2, i + 1, i + 1, i + 2, i + 3]);
            }
        }
    }
    if let Some(mut mesh) = meshes.get_mut(&thread_.0) {
        *mesh = if idx.is_empty() { nothing() } else { thread(&pos, &nrm, idx) };
    }
}

// ------------------------------------------------------------ à l'écran

/// Ce qui bouge sans cesse pendant le bras de fer.
#[derive(Component, Clone, Copy)]
enum Needle {
    Word,
    Far,
    Strain,
    Board,
}

/// Ce qu'on devine de la bête avant de la voir.
fn hunch(rank: Rank) -> &'static str {
    match rank {
        Rank::Junk => "Ça vient tout seul. C'est louche.",
        Rank::Common => "Un petit nerveux.",
        Rank::Fair => "Il a du caractère.",
        Rank::Rare => "C'est du sérieux !",
        Rank::Legend => "MAIS C'EST ÉNORME !",
    }
}

fn screen(
    mut commands: Commands,
    (party, menu, fonts, rod): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Rod>),
    hud: Res<Hud>,
    mut regions: ResMut<Regions>,
) {
    let on = shown(&menu, &party) && hud.sheet.is_none();
    let f = &*fonts;
    let fight = rod.fight.as_ref().filter(|_| on);
    let want = fight.map(|x| format!("{:?}{}", x.fish, rod.helpers));
    regions.keep(&mut commands, Slot::Fight, want, |commands, fresh| {
        let Some(x) = fight else { return commands.spawn_empty().id() };
        let strip = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width: percent(100),
            bottom: px(120),
            justify_content: JustifyContent::Center,
            ..default()
        };
        commands
            .spawn((strip, Pickable::IGNORE))
            .with_children(|p| {
                let node = Node { width: px(700), padding: UiRect::axes(px(28), px(18)), ..column(13.0) };
                let slide = if fresh { Motion::new(0, vec2(0.0, 400.0), 0.0) } else { Motion::settled(0.0) };
                p.spawn((panel(node, PAPER, 30.0), slide, UiTransform::IDENTITY, Needle::Board)).with_children(|p| {
                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(20.0) }).with_children(|p| {
                        p.spawn((f.label("", 38.0, RED), Needle::Word));
                        let side = match rod.helpers {
                            0 => hunch(x.fish.kind().rank).to_string(),
                            1 => "Un copain tire avec toi !".into(),
                            n => format!("{n} copains tirent avec toi !"),
                        };
                        p.spawn(f.text(&side, 23.0, if rod.helpers > 0 { 0x3f9f4a } else { 0x7a5c80 }));
                    });
                    // La distance : il part de la droite, l'épuisette est à gauche.
                    let track = Node {
                        width: percent(100),
                        height: px(30),
                        border: px(4).all(),
                        border_radius: BorderRadius::all(px(15)),
                        ..default()
                    };
                    p.spawn((track, BackgroundColor(hex(0x7fd0f0)), BorderColor::all(hex(PLUM)))).with_children(|p| {
                        let net = Node { width: px(56), height: percent(100), border_radius: BorderRadius::all(px(11)), ..default() };
                        p.spawn((net, BackgroundColor(hex(0x6cc84a))));
                        let node = Node {
                            position_type: PositionType::Absolute,
                            top: px(-17),
                            left: percent(90),
                            width: px(72),
                            height: px(54),
                            ..default()
                        };
                        p.spawn((node, Needle::Far)).with_children(|p| {
                            p.spawn(f.portrait(if x.fish.junk() { fish::id::BOOT } else { 0 }, 72.0, Some(0.85)));
                        });
                    });
                    p.spawn(row(14.0)).with_children(|p| {
                        p.spawn(f.label("Fil", 25.0, PLUM));
                        let track = Node {
                            flex_grow: 1.0,
                            height: px(26),
                            border: px(4).all(),
                            border_radius: BorderRadius::all(px(13)),
                            ..default()
                        };
                        p.spawn((track, BackgroundColor(hex(SHADE)), BorderColor::all(hex(PLUM)))).with_children(|p| {
                            let bar =
                                Node { height: percent(100), width: percent(0), border_radius: BorderRadius::all(px(9)), ..default() };
                            p.spawn((bar, BackgroundColor(hex(0x6cc84a)), Needle::Strain));
                        });
                    });
                });
            })
            .id()
    });

    let prize = rod.prize.as_ref().filter(|_| on);
    regions.keep(&mut commands, Slot::Prize, prize.map(|p| format!("{:?}{}", p.fish, p.until)), |commands, _| {
        let Some(x) = prize else { return commands.spawn_empty().id() };
        let kind = x.fish.kind();
        let color = tint(kind.rank);
        let node = Node {
            position_type: PositionType::Absolute,
            right: px(70),
            top: px(250),
            width: px(480),
            padding: px(26).all(),
            align_items: AlignItems::Center,
            ..column(9.0)
        };
        commands
            .spawn((panel(node, PAPER, 34.0), Motion::new(0, vec2(800.0, 0.0), 1.6), UiTransform::IDENTITY))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(20), px(5)), ..default() };
                p.spawn(panel(node, color, 16.0)).with_children(|p| {
                    p.spawn(f.big(kind.rank.name(), 25.0, if kind.rank == Rank::Junk { PLUM } else { 0xffffff }));
                });
                let frame = Node { padding: UiRect::axes(px(20), px(6)), ..default() };
                p.spawn((
                    Node { border_radius: BorderRadius::all(px(26)), ..frame },
                    BackgroundColor(hex(color).mix(&hex(0xffffff), 0.72)),
                ))
                .with_children(|p| {
                    p.spawn(f.portrait(x.fish.k as usize, 330.0, None));
                });
                p.spawn(f.big(&kind.title(), 38.0, PLUM));
                p.spawn(row(16.0)).with_children(|p| {
                    p.spawn(f.big(&x.fish.size(), 46.0, RED));
                    if x.points > 0 {
                        p.spawn(f.big(&format!("+{}", x.points), 34.0, 0xb07a1a));
                    }
                });
                p.spawn(f.middle(kind.text, 23.0, 0x6a4a72));
                let marks = [(x.new, "Nouvelle espèce !", GOLD), (x.record, "Record du jour !", 0xff8a3a)];
                if marks.iter().any(|m| m.0) {
                    p.spawn(Node { margin: UiRect::top(px(6)), ..row(12.0) }).with_children(|p| {
                        for (_, what, face) in marks.into_iter().filter(|m| m.0) {
                            p.spawn(panel(Node { padding: UiRect::axes(px(14), px(4)), ..default() }, face, 14.0)).with_children(|p| {
                                p.spawn(f.big(what, 23.0, PLUM));
                            });
                        }
                    });
                }
            })
            .id()
    });
}

/// Les jauges suivent le combat sans que l'on refasse le panneau.
fn needles(
    time: Res<Time>,
    rod: Res<Rod>,
    mut all: Query<(
        &Needle,
        Option<&mut Node>,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut BackgroundColor>,
        Option<&mut UiTransform>,
    )>,
) {
    let Some(f) = &rod.fight else { return };
    let t = time.elapsed_secs();
    for (n, node, text, ink, paint, turn) in &mut all {
        match n {
            Needle::Word => {
                let (word, color) = match () {
                    _ if f.wild => ("LÂCHE, il s'énerve !", RED),
                    _ if f.strain > 0.8 => ("Doucement !", 0xe08a1a),
                    _ => ("MOULINE !", 0x3f9f4a),
                };
                if let (Some(mut text), Some(mut ink)) = (text, ink)
                    && text.0 != word
                {
                    (text.0, ink.0) = (word.into(), hex(color));
                }
            }
            Needle::Far => {
                if let Some(mut node) = node {
                    node.left = percent(f.far * 90.0);
                }
                if let Some(mut turn) = turn {
                    turn.rotation = Rot2::radians(if f.wild { (t * 24.0).sin() * 0.35 } else { 0.0 });
                }
            }
            Needle::Strain => {
                if let (Some(mut node), Some(mut paint)) = (node, paint) {
                    node.width = percent(f.strain * 100.0);
                    let (green, gold, red) = (hex(0x6cc84a), hex(GOLD), hex(RED));
                    paint.0 = if f.strain < 0.5 { green.mix(&gold, f.strain * 2.0) } else { gold.mix(&red, f.strain * 2.0 - 1.0) };
                }
            }
            Needle::Board => {
                if let Some(mut paint) = paint {
                    // Le panneau rougit quand le fil va casser.
                    paint.0 = hex(PAPER).mix(&hex(0xffb0a0), ((f.strain - 0.75) * 4.0).clamp(0.0, 1.0));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rank_stands_out() {
        let all = [Rank::Junk, Rank::Common, Rank::Fair, Rank::Rare, Rank::Legend];
        for (k, a) in all.iter().enumerate() {
            assert!(all[k + 1..].iter().all(|b| tint(*a) != tint(*b)) && !hunch(*a).is_empty());
        }
    }
}
