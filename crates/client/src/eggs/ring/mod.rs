//! L'anneau à l'écran : la piste qui cherche ses signes, les mâchoires qui claquent, l'eau debout, l'iris et ses vingt lames.
//! L'hôte dit seulement quand cela a commencé, d'où et vers où ; chacun rejoue la même mécanique de son côté.

mod calls;
mod passage;
mod room;

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{CODE, Call, Event, Fixtures, Ring};
use world::Island;
use world::island::{DEEP, RINGS};
use world::noise::smooth;
use world::signs::{ADDRESS, signs};

use super::Hush;
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Grade, Hour, Land, Paints};
use crate::menu::Menu;
use crate::party::{Heard, Party};
use crate::sound::{Noise, Play};

pub use passage::{Voyage, short_of_a_veil};

/// Le milieu de l'anneau, au-dessus de son socle.
const HEART: f32 = 2.15;
/// Les neuf mâchoires, dans l'ordre où elles se verrouillent : en tournant à partir de la droite, et la septième tout en haut.
/// Les deux du bas n'ont jamais servi. Personne ne sait à quoi.
const JAWS: [usize; 9] = [8, 7, 6, 3, 2, 1, 0, 4, 5];
const BLADES: usize = 20;
/// Le temps que met l'iris à se fermer, et la part de ce temps que prend une lame.
const CLOSING: f32 = 1.4;
const BLADE: f32 = 0.34;
/// La gerbe : sa portée en mètres, l'instant où elle se ravale, celui où elle a fini.
const REACH: f32 = 4.4;
const GULP: f32 = 0.62;
const CALM: f32 = 1.35;
/// D'aussi loin que l'on voie son voile, en mètres.
const SEEN: f32 = 300.0;
/// Combien de temps une mâchoire bâille avant de claquer, et combien hésite la septième.
const GAPE: f32 = 0.34;
const WAIT: f32 = 1.5;
/// Ce que tourne au moins la piste entre deux signes.
const LEAST: f32 = 0.8;
const LAST: f32 = Ring::LOCKS[ADDRESS];

#[derive(Component, Clone, Copy)]
enum Piece {
    Track(usize),
    /// Une mâchoire et son verre allumé, par leur rang dans `JAWS`.
    Jaw(usize, usize),
    Light(usize, usize),
    Pool(usize),
    Surge(usize),
    Blade(usize, usize),
    /// L'empreinte de qui s'est écrasé derrière l'iris.
    Dent(usize),
    /// Le code qui rouvre cet iris, signe par signe, au-dessus de son pupitre.
    Code(usize, usize),
}

impl Piece {
    fn ring(self) -> usize {
        match self {
            Piece::Track(r) | Piece::Pool(r) | Piece::Surge(r) | Piece::Dent(r) => r,
            Piece::Jaw(r, _) | Piece::Light(r, _) | Piece::Blade(r, _) | Piece::Code(r, _) => r,
        }
    }
}

/// Ce que la mécanique retient d'une image à l'autre.
#[derive(Resource)]
pub struct Works {
    /// L'allure de la piste que l'on a sous les yeux, de 0 à 1 : la pierre en gronde d'autant.
    pub pace: f32,
    /// De combien chaque iris est fermé.
    pub iris: [f32; 2],
    spin: [f32; 3],
    /// Secondes de composition à l'image d'avant.
    dialed: [f32; 3],
    /// Le dernier coup reçu par chaque iris, sa force, et la dernière empreinte.
    hit: [(f32, f32); 2],
    dent: [f32; 2],
    /// Ce que l'anneau prend de lumière autour de lui.
    dim: f32,
}

impl Default for Works {
    fn default() -> Self {
        Self { pace: 0.0, iris: [0.0; 2], spin: [0.0; 3], dialed: [-1.0; 3], hit: [(-99.0, 0.0); 2], dent: [-99.0; 2], dim: 0.0 }
    }
}

pub fn plug(app: &mut App) {
    app.init_resource::<Works>().add_systems(Startup, build).add_systems(Update, (listen, work, spell).chain());
    passage::plug(app);
    calls::plug(app);
    room::plug(app);
}

/// Le milieu d'un anneau, son orientation, et vers où il regarde.
fn middle(island: &Island, ring: usize) -> (Vec3, Quat, Vec3) {
    let s = island.spot(RINGS[ring]);
    (s.at + Vec3::Y * HEART, Quat::from_rotation_y(s.yaw), s.ahead())
}

/// L'anneau que l'on a sous les yeux : la plage, la grotte, ou la pièce qui n'existe pas. De l'autre côté de la pierre noire,
/// aucun des deux du dessous : autant dire celui de la plage, si loin qu'il ne fait rien.
pub fn nearest(at: Vec3) -> usize {
    match () {
        _ if at.y > DEEP || world::beyond::away(at) => 0,
        _ if at.x < 0.0 => 1,
        _ => 2,
    }
}

/// À quel point cet anneau nous concerne : 1 devant lui, 0 au loin.
fn close(island: &Island, ring: usize, at: Vec3) -> f32 {
    1.0 - smooth(10.0, 34.0, middle(island, ring).0.distance(at))
}

/// L'instant `t` vient-il de passer ? Pas pour qui arrive au milieu.
fn passed(was: f32, now: f32, t: f32) -> bool {
    was >= 0.0 && was < t && t <= now
}

/// Une onde part de ce point du voile, donné depuis son milieu.
fn ripple(hour: &mut Hour, time: &Time, at: Vec2) {
    hour.gate = vec4(time.elapsed_secs_wrapped(), at.x, at.y, hour.gate.w);
}

fn build(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let island = &*land.0;
    let mut put = |model: &str, at: Transform, what: Piece, see: f32| {
        let mut e = commands.spawn((
            piece(&library, &paints, model, WHITE, WHITE),
            at,
            what,
            VisibilityRange::abrupt(0.0, see),
            Visibility::Hidden,
        ));
        if matches!(what, Piece::Light(..) | Piece::Pool(_) | Piece::Surge(_) | Piece::Code(..)) {
            e.insert(NotShadowCaster);
        }
    };
    for r in 0..RINGS.len() {
        let (at, turn, ahead) = middle(island, r);
        let on = Transform::from_translation(at).with_rotation(turn);
        put("ringTrack", on, Piece::Track(r), 200.0);
        for n in 0..JAWS.len() {
            put("ringJaw", on, Piece::Jaw(r, n), 200.0);
        }
        for n in 0..=ADDRESS {
            put("ringLight", on, Piece::Light(r, n), 260.0);
        }
        put("ringPool", on, Piece::Pool(r), SEEN);
        if r == 2 {
            continue;
        }
        put("ringSurge", on, Piece::Surge(r), SEEN);
        for k in 0..BLADES {
            let a = k as f32 * TAU / BLADES as f32;
            let rim = turn * vec3(a.sin() * 2.0, a.cos() * 2.0, 0.0) + ahead * (0.16 + (k % 4) as f32 * 0.006);
            put("irisBlade", on.with_translation(at + rim), Piece::Blade(r, k), 160.0);
        }
        put("ringDent", on.with_translation(at + ahead * 0.2 - Vec3::Y * 0.4), Piece::Dent(r), 90.0);
        for n in 0..CODE {
            put("sign0", Transform::default(), Piece::Code(r, n), 60.0);
        }
    }
}

// ------------------------------------------------------------ la mécanique

/// Les angles où la piste s'arrête pour amener chaque signe tout en haut. Elle repart chaque fois dans l'autre sens, sauf quand le
/// détour serait trop long.
fn stops(address: &[u8; ADDRESS + 1]) -> [f32; ADDRESS + 2] {
    let mut at = [0.0; ADDRESS + 2];
    for (n, sign) in address.iter().enumerate() {
        let gap = -f32::from(*sign) / signs().len() as f32 * TAU - at[n];
        let go = |way: f32| way * ((gap * way - LEAST).rem_euclid(TAU) + LEAST);
        let way = if n % 2 == 0 { 1.0 } else { -1.0 };
        // Deux signes voisins : un petit pas vaut mieux qu'un tour entier.
        let near = (gap + PI).rem_euclid(TAU) - PI;
        at[n + 1] = at[n] + [go(way), go(-way)].into_iter().find(|a| a.abs() < 4.4).unwrap_or(near);
    }
    at
}

/// L'angle de la piste : elle s'ébranle, freine, dépasse un peu, et revient.
fn track(address: &[u8; ADDRESS + 1], since: f32) -> f32 {
    let at = stops(address);
    let legs = Ring::LOCKS.iter().enumerate().map(|(n, lock)| {
        let from = if n == 0 { 0.15 } else { Ring::LOCKS[n - 1] + 0.14 };
        // Le septième signe arrive vite en place. C'est après qu'il se fait attendre.
        let to = lock - if n == ADDRESS { WAIT } else { GAPE };
        let (u, whole) = (((since - from) / (to - from)).clamp(0.0, 1.0), at[n + 1] - at[n]);
        let late = ((u - 0.84) / 0.16).max(0.0);
        whole * smooth(0.0, 0.88, u) + whole.signum() * 0.04 * (late * TAU).sin() * (1.0 - late)
    });
    legs.sum()
}

/// De combien bâille une mâchoire qui claquera à cet instant, de 0 à 1.
fn gape(since: f32, lock: f32, long: f32) -> f32 {
    smooth(lock - long, lock - long + 0.18, since) * (1.0 - smooth(lock - 0.06, lock, since))
}

/// Où en est un anneau.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Now {
    /// Secondes de composition ; négatif si l'on ne compose pas.
    dialing: f32,
    /// C'est lui qui tourne : celui d'en face se contente de s'allumer.
    calls: bool,
    /// Personne au bout : le septième chevron retombera.
    dead: bool,
    /// Combien de chevrons brillent.
    lit: usize,
    /// Secondes depuis l'ouverture ; négatif s'il est fermé.
    open: f32,
    /// L'ouverture du voile, de 0 à 1.
    wide: f32,
}

fn look(fix: &Fixtures, r: usize, since: impl Fn(u32) -> f32) -> Now {
    let k = r as u8;
    let shut = Now { dialing: -1.0, open: -1.0, ..default() };
    if let Ring::Dialing { since: from_tick, from, to, .. } = fix.ring
        && (k == from || to == Call::Ring(k) && r < 2)
    {
        let (dialing, dead) = (since(from_tick).max(0.0), to == Call::Nobody);
        let locked = Ring::LOCKS.iter().filter(|l| **l <= dialing).count();
        // Refusé : tout s'éteint, chevron après chevron.
        let lit = if dead && locked > ADDRESS { ADDRESS - (((dialing - LAST) * 12.0) as usize).min(ADDRESS) } else { locked };
        return Now { dialing, calls: k == from, dead, lit, ..shut };
    }
    if r == 2 {
        // De la pièce qui n'existe pas, on sort toujours.
        return Now { lit: ADDRESS + 1, open: 99.0, wide: 1.0, ..shut };
    }
    let Some((tick, holds)) = fix.ring.open(k) else { return shut };
    let open = since(tick).max(0.0);
    // Il se referme en tremblant.
    let flutter = 1.0 - 0.12 * smooth(holds - 1.8, holds - 0.4, open) * (open * 8.0).sin().abs();
    Now { lit: ADDRESS + 1, open, wide: smooth(0.0, 0.14, open) * (1.0 - smooth(holds - 0.4, holds, open)) * flutter, ..shut }
}

/// Jusqu'où va la gerbe, en mètres.
fn surge(open: f32) -> f32 {
    if open < 0.0 { 0.0 } else { REACH * smooth(0.0, 0.26, open).sqrt() * (1.0 - smooth(GULP, CALM, open)) }
}

/// De combien s'écarte la mâchoire de ce rang.
fn jaw(is: &Now, n: usize, t: f32) -> f32 {
    match n {
        _ if is.dialing < 0.0 || n > ADDRESS => 0.0,
        // Celle du haut lit aussi chaque signe qui passe dessous.
        ADDRESS => {
            let reads = Ring::LOCKS[..ADDRESS].iter().map(|l| gape(is.dialing, *l, GAPE) * 0.45).fold(0.0, f32::max);
            let shiver = 1.0 + 0.14 * (t * 47.0).sin() * smooth(LAST - 1.0, LAST, is.dialing);
            let last = if is.dead {
                smooth(LAST - WAIT, LAST - WAIT + 0.18, is.dialing) * (1.0 - smooth(LAST, LAST + 0.4, is.dialing))
            } else {
                gape(is.dialing, LAST, WAIT)
            };
            (last * shiver).max(if is.calls { reads } else { 0.0 })
        }
        _ => gape(is.dialing, Ring::LOCKS[n], GAPE),
    }
}

/// Quand chaque lame bute, en secondes, si l'iris se ferme : de quoi en faire le bruit.
pub fn blades() -> impl Iterator<Item = f32> {
    (0..BLADES).map(|k| CLOSING * (BLADE + (1.0 - BLADE) * k as f32 / BLADES as f32))
}

/// La lame numéro `k`, de 0 (rentrée) à 1. Chacune part après sa voisine, dépasse d'un cheveu, et bute.
fn blade(iris: f32, k: usize) -> f32 {
    let u = ((iris - k as f32 / BLADES as f32 * (1.0 - BLADE)) / BLADE).clamp(0.0, 1.0);
    u + (u * PI).sin() * 0.08
}

fn work(
    time: Res<Time>,
    (land, party, menu): (Res<Land>, Res<Party>, Res<Menu>),
    (mut works, mut eye, mut hour, mut specks, mut hush): (ResMut<Works>, ResMut<Eye>, ResMut<Hour>, ResMut<Specks>, ResMut<Hush>),
    mut play: MessageWriter<Play>,
    mut lens: Query<&mut Grade>,
    mut all: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    // Une photo de présentation pose son propre anneau.
    if menu.photo {
        return;
    }
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let (island, works) = (&*land.0, &mut *works);
    let calm = Fixtures::default();
    let fix = party.state.as_ref().map_or(&calm, |s| &s.fixtures);
    let near = nearest(eye.target);
    let rings = [0, 1, 2].map(|r| look(fix, r, |tick| party.since(tick)));
    for (r, iris) in works.iris.iter_mut().enumerate() {
        let step = dt / CLOSING;
        *iris = (*iris + (f32::from(u8::from(fix.iris[r])) - *iris).clamp(-step, step)).clamp(0.0, 1.0);
    }

    for (r, is) in rings.iter().enumerate() {
        let was = works.spin[r];
        works.spin[r] = match fix.ring {
            Ring::Dialing { signs, .. } if is.calls && is.dialing >= 0.0 => track(&signs, is.dialing),
            // Le voile se tait : la piste revient tranquillement à son point de départ.
            _ => {
                let rest = (was / TAU).round() * TAU;
                rest + (was - rest) * (-1.4 * dt).exp()
            }
        };
        if r == near {
            let pace = ((works.spin[r] - was).abs() / dt.max(1e-3) / 3.6).min(1.0);
            works.pace += (pace - works.pace) * (1.0 - (-16.0 * dt).exp());
        }
        let since = std::mem::replace(&mut works.dialed[r], is.dialing);
        let heed = close(island, r, eye.target);
        if is.dialing < 0.0 || heed <= 0.0 {
            continue;
        }
        let (at, turn, ahead) = middle(island, r);
        if let Some(n) = Ring::LOCKS.iter().position(|l| passed(since, is.dialing, *l)) {
            let out = turn * Quat::from_rotation_z(JAWS[n] as f32 * TAU / 9.0) * Vec3::Y;
            let (at, foot) = (at + out * 2.5 + ahead * 0.35, at - Vec3::Y * HEART + ahead * 0.6);
            if n == ADDRESS && is.dead {
                play.write(Play::at(Noise::Splutter, at));
            } else {
                let last = n == ADDRESS;
                play.write(Play::at(Noise::Clunk, at).speed(if last { 0.8 } else { 1.0 }).loud(if last { 1.3 } else { 1.0 }));
                eye.shake = eye.shake.max(heed * if last { 1.0 } else { 0.45 });
                lock(&mut specks, at, out, foot);
            }
        }
        // Il y croit. Tout le monde y croit.
        if passed(since, is.dialing, Ring::LOCKS[ADDRESS - 1] + 0.2) {
            play.write(Play::at(Noise::Rise, at));
        }
        strain(&mut specks, is, (at, turn, ahead), works.pace, dt);
    }

    let (is, heed) = (&rings[near], close(island, near, eye.target));
    // Le sol gronde tant que la pierre roule, et l'orchestre s'efface pour le septième.
    if is.dialing >= 0.0 {
        let hold = smooth(LAST - WAIT, LAST, is.dialing) * (1.0 - smooth(LAST, LAST + 0.1, is.dialing));
        eye.shake = eye.shake.max((0.05 + 0.13 * works.pace + 0.22 * hold) * heed);
        hush.ask(heed * (0.6 + 0.4 * smooth(6.0, 8.5, is.dialing)));
    }
    let thirst = if is.dialing >= 0.0 { 0.15 + 0.85 * is.lit as f32 / 7.0 } else { 0.0 };
    works.dim += (thirst - works.dim) * (1.0 - (-dt * if thirst > 0.0 { 6.0 } else { 3.0 }).exp());
    for mut g in &mut lens {
        g.lens.z = works.dim * heed * 0.36;
    }
    // Les matières ne sont refaites que lorsque la lueur change pour de bon.
    let behind = works.iris.get(near).copied().unwrap_or(0.0);
    let force = is.wide * (1.0 + 0.9 * surge(is.open) / REACH) * (1.0 - 0.8 * behind);
    let force = (force * 10.0).round() / 10.0;
    let (ring, dim) = (if force > 0.0 { middle(island, near).0.extend(force) } else { Vec4::ZERO }, (works.dim * 12.0).round() / 12.0);
    if hour.ring != ring || hour.gate.w != dim {
        (hour.ring, hour.gate.w) = (ring, dim);
    }
    if is.wide > 0.0 && behind < 0.3 && heed > 0.0 {
        spray(&mut specks, is.open, middle(island, near), eye.target + eye.back() * eye.now, dt);
    }

    // Trop loin pour qu'on en voie une seule pièce : il attendra.
    let seen_from = eye.target + eye.back() * eye.now;
    let far = [0, 1, 2].map(|r| middle(island, r).0.distance(seen_from) > SEEN);
    for (what, mut at, mut seen) in &mut all {
        if far[what.ring()] {
            continue;
        }
        let on = match *what {
            Piece::Track(r) => {
                at.rotation = middle(island, r).1 * Quat::from_rotation_z(works.spin[r]);
                true
            }
            Piece::Jaw(r, n) | Piece::Light(r, n) => {
                let is = &rings[r];
                let (home, turn, _) = middle(island, r);
                at.rotation = turn * Quat::from_rotation_z(JAWS[n] as f32 * TAU / 9.0);
                at.translation = home + at.rotation * Vec3::Y * jaw(is, n, t) * 0.17;
                let reads = n == ADDRESS && is.calls && Ring::LOCKS[..ADDRESS].iter().any(|l| (-0.04..0.26).contains(&(is.dialing - l)));
                matches!(what, Piece::Jaw(..)) || n < is.lit || reads
            }
            Piece::Pool(r) => {
                let wide = rings[r].wide;
                at.scale = vec3(wide, wide, 1.0).max(Vec3::splat(0.01));
                wide > 0.02
            }
            Piece::Surge(r) => {
                let open = rings[r].open;
                let long = surge(open) * (1.0 + 0.05 * (open * 34.0).sin());
                let slim = 0.62 + 0.38 * smooth(0.0, 0.2, open) - 0.25 * smooth(GULP, CALM, open);
                let (home, _, ahead) = middle(island, r);
                at.scale = vec3(slim, slim, long.max(0.01));
                // Son pied reste sur le voile, si longue soit-elle.
                at.translation = home - ahead * (long * 0.1 - 0.03);
                long > 0.05 && works.iris[r] < 0.5
            }
            Piece::Blade(r, k) => {
                let shut = blade(works.iris[r], k);
                let (when, force) = works.hit[r];
                let kick = ((t - when) * 70.0 + k as f32 * 1.7).sin() * ((when - t) * 6.0).exp() * 0.06 * force;
                let a = k as f32 * TAU / BLADES as f32;
                at.rotation = middle(island, r).1 * Quat::from_rotation_z(-a + (1.0 - shut) * 1.15) * Quat::from_rotation_x(kick);
                at.scale = vec3(1.0, 0.18 + 0.82 * shut, 1.0);
                shut > 0.02
            }
            Piece::Dent(r) => {
                let age = t - works.dent[r];
                // Le métal garde la forme, puis il se redresse d'un coup.
                let pop = smooth(0.0, 0.06, age) * (1.0 + 0.3 * (age * 40.0).sin() * (-age * 7.0).exp()) * (1.0 - smooth(7.0, 7.2, age));
                at.scale = vec3(1.0, 1.0, pop.max(0.01));
                pop > 0.02 && works.iris[r] > 0.95
            }
            Piece::Code(r, n) => {
                let desk = island.nth("pupitre", r as u8).at;
                let to = (eye.target + eye.back() * eye.now - desk).with_y(0.0).normalize_or(Vec3::Z);
                let turn = Quat::from_rotation_y(to.x.atan2(to.z));
                let side = (n as f32 - (CODE as f32 - 1.0) / 2.0) * 0.56;
                *at = Transform::from_translation(desk + turn * vec3(side, 2.0 + (t * 1.6 + n as f32).sin() * 0.035, 0.0))
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(works.iris[r].max(0.01) * 0.82));
                fix.iris[r]
            }
        };
        seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Un chevron se verrouille : des étincelles, un jet de vapeur de chaque côté, et la poussière qui tombe à ses pieds.
fn lock(specks: &mut Specks, at: Vec3, out: Vec3, foot: Vec3) {
    specks.sparks(at, 16, 3.4, 0xffa04a);
    let mut flash = Speck::new(Sort::Halo, at, 1.7, 0.4, 0xff9a3a);
    flash.alpha = 0.9;
    specks.add(flash);
    for side in [-1.0, 1.0] {
        let along = out.cross(Vec3::Y).normalize_or(Vec3::X) * side;
        specks.cloud(at + along * 0.3, 5, 0.22, (out * 0.7 + along) * 3.6, 0.5, 0xeef2f4);
    }
    specks.dust(foot, 10, 1.5);
}

/// Ce que l'anneau endure pendant qu'il compose.
fn strain(specks: &mut Specks, is: &Now, (at, turn, ahead): (Vec3, Quat, Vec3), pace: f32, dt: f32) {
    let rim = |a: f32| at + turn * vec3(a.sin(), a.cos(), 0.0) * 2.55;
    if specks.dice.next() < dt * 26.0 * pace {
        let from = rim(specks.dice.range(-1.3, 1.3)) + ahead * specks.dice.range(-0.3, 0.36);
        let mut s = Speck::new(Sort::Smoke, from, 0.07, 1.1, 0xcfc6b4);
        (s.fall, s.drag, s.grow, s.alpha) = (3.0, 1.0, 0.16, 0.55);
        specks.add(s);
    }
    // Le septième tire tout le courant à lui.
    let hold = smooth(LAST - WAIT, LAST, is.dialing) * (1.0 - smooth(LAST - 0.05, LAST, is.dialing));
    if hold > 0.0 {
        let top = at + Vec3::Y * 2.62 + ahead * 0.35;
        let mut s = Speck::new(Sort::Halo, top, 0.5 + 1.3 * hold, 1.0, 0xffb060);
        s.alpha = 0.55 * hold * (0.85 + 0.15 * (is.dialing * 9.0).sin());
        specks.hold(s, 0.0);
        if specks.dice.next() < dt * 60.0 * hold {
            let from = rim(specks.dice.range(-1.9, 1.9)) + ahead * 0.35;
            let mut s = Speck::new(Sort::Spark, from, 0.1, 0.34, 0xbfe6ff);
            s.vel = (top - from) * 2.8;
            specks.add(s);
        }
    }
}

/// Des paquets d'eau et de brume autour de la gerbe, puis quelques étincelles qui s'échappent du voile.
fn spray(specks: &mut Specks, open: f32, (at, turn, ahead): (Vec3, Quat, Vec3), eye: Vec3, dt: f32) {
    let long = surge(open);
    if long > 0.3 {
        for _ in 0..(dt * 420.0) as usize {
            let (a, along) = (specks.dice.range(0.0, TAU), specks.dice.next().sqrt());
            let from = at + turn * vec3(a.sin(), a.cos(), 0.0) * (1.75 - along * 0.8) + ahead * long * along;
            let mist = specks.dice.next() < 0.3;
            let (sort, size, life) = if mist { (Sort::Smoke, 0.34, 0.5) } else { (Sort::Flake, 0.07, 0.8) };
            let mut s =
                Speck::new(sort, from, size * specks.dice.range(0.5, 1.5), life, *specks.dice.pick(&[0xffffff, 0xbfeeff, 0x8fdcff]));
            s.vel = turn * vec3(a.sin() * 1.8, a.cos() * 1.8, if open < GULP { 5.0 } else { -4.0 });
            (s.fall, s.drag, s.alpha) = (if mist { 0.0 } else { 7.0 }, 1.0, if mist { 0.35 } else { 0.95 });
            specks.add(s);
        }
        let mut s = Speck::new(Sort::Halo, at + ahead * long * 0.6, 4.6, 1.0, 0x6fc8ff);
        s.alpha = 0.4;
        specks.hold(s, 0.0);
    } else if specks.dice.next() < dt * 9.0 {
        let (a, r) = (specks.dice.range(0.0, TAU), specks.dice.range(0.3, 1.9));
        let from = at + turn * vec3(a.sin() * r, a.cos() * r, 0.1);
        let mut s = Speck::new(Sort::Spark, from, 0.07, 1.5, 0xbfeeff);
        s.vel = ahead * 0.6 + Vec3::Y * specks.dice.range(-0.1, 0.4);
        // Au nez de l'œil, une étincelle devient une lune.
        if (0..3).all(|k| (from + s.vel * (0.75 * k as f32)).distance(eye) > 1.8) {
            specks.add(s);
        }
    }
}

/// Ce que l'hôte annonce : quelqu'un passe, une voix sort du voile, quelque chose s'écrase sur l'iris.
fn listen(
    time: Res<Time>,
    land: Res<Land>,
    (mut works, mut eye, mut hour, mut specks): (ResMut<Works>, ResMut<Eye>, ResMut<Hour>, ResMut<Specks>),
    mut heard: MessageReader<Heard>,
) {
    let (now, island) = (time.elapsed_secs(), &*land.0);
    for Heard(e) in heard.read() {
        match e {
            Event::Cross { at } | Event::Shout { at, .. } => {
                let at = Vec3::from(*at);
                let (home, turn, ahead) = middle(island, nearest(at));
                let from = turn.inverse() * (at - home);
                if from.length() > 3.4 || nearest(at) != nearest(eye.target) {
                    continue;
                }
                ripple(&mut hour, &time, from.xy().clamp_length_max(1.7));
                if matches!(e, Event::Cross { .. }) {
                    let at = home + turn * from.with_z(0.1);
                    specks.bits(at, 16, 0.06, 3.0, 0xd8f6ff);
                    specks.cloud(at, 4, 0.4, ahead * 2.0, 0.8, 0xc8f0ff);
                }
            }
            Event::Vortex { ring } => {
                eye.shake = eye.shake.max(close(island, usize::from(*ring) % RINGS.len(), eye.target));
                // Quand la gerbe retombe, son onde part du milieu.
                ripple(&mut hour, &time, Vec2::ZERO);
                hour.gate.x += CALM - 0.15;
            }
            Event::Bong { ring, flesh } => {
                let r = usize::from(*ring) % 2;
                works.hit[r] = (now, if *flesh { 1.0 } else { 0.6 });
                let (at, _, ahead) = middle(island, r);
                let at = at + ahead * 0.35 - Vec3::Y * 0.4;
                if *flesh {
                    works.dent[r] = now;
                    specks.stars(at, 8, 0xffd84a);
                }
                specks.sparks(at, if *flesh { 30 } else { 18 }, 5.5, 0xffc04a);
                specks.ring(at, 0.5, 8.0, 0.35, 0xffe0a0);
                eye.shake = eye.shake.max(0.8 * close(island, r, eye.target));
            }
            _ => {}
        }
    }
}

/// Le code change à chaque fermeture : ses trois signes aussi.
fn spell(party: Res<Party>, library: Res<Library>, mut all: Query<(&Piece, &mut Mesh3d)>, mut last: Local<[[u8; CODE]; 2]>) {
    let Some(codes) = party.state.as_ref().map(|s| s.fixtures.codes).filter(|c| *c != *last) else { return };
    *last = codes;
    for (what, mut mesh) in &mut all {
        if let Piece::Code(r, n) = *what {
            mesh.0 = library.get(&format!("sign{}", usize::from(codes[r][n]) % signs().len())).mesh.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::STEP;

    const CODES: [[u8; 7]; 3] = [[1, 2, 3, 4, 5, 6, 0], [38, 1, 37, 2, 36, 3, 0], [20, 19, 21, 18, 22, 17, 0]];

    #[test]
    fn the_track_brings_every_sign_to_the_top_and_turns_both_ways() {
        for code in &CODES {
            let mut ways = vec![];
            for (n, lock) in Ring::LOCKS.iter().enumerate() {
                let got = track(code, *lock);
                let off = (got + f32::from(code[n]) / 39.0 * TAU + PI).rem_euclid(TAU) - PI;
                assert!(off.abs() < 1e-3, "signe {n} : à côté de {off}");
                // Elle est immobile quand la mâchoire claque.
                assert!((track(code, lock - 0.1) - got).abs() < 1e-3);
                ways.push(got > if n == 0 { 0.0 } else { track(code, Ring::LOCKS[n - 1]) });
            }
            assert!(ways.contains(&true) && ways.contains(&false), "{ways:?}");
        }
    }

    #[test]
    fn chevrons_lock_one_by_one_and_a_wrong_address_has_no_seventh() {
        let mut fix = Fixtures::default();
        for (to, most) in [(Call::Ring(1), 7), (Call::Nobody, 6)] {
            fix.ring = Ring::Dialing { since: 0, from: 0, to, signs: CODES[0] };
            let mut seen = vec![0];
            for k in 0..=(Ring::DIAL / STEP) as u32 {
                let is = look(&fix, 0, |_| k as f32 * STEP);
                if seen.last() != Some(&is.lit) {
                    seen.push(is.lit);
                }
            }
            assert_eq!(seen.iter().max(), Some(&most));
            assert!(seen[..=most].windows(2).all(|w| w[1] == w[0] + 1), "{seen:?}");
            // Celui d'en face s'allume avec nous, sans tourner ; celui que l'on n'a pas appelé dort.
            let there = look(&fix, 1, |_| 3.0);
            assert_eq!((there.lit, there.calls), if to == Call::Ring(1) { (2, false) } else { (0, false) });
        }
        assert_eq!(look(&fix, 2, |_| 3.0).lit, 7, "de la pièce, on sort toujours");
    }

    #[test]
    fn the_burst_comes_out_and_is_swallowed() {
        assert!(surge(-1.0) == 0.0 && surge(0.4) > REACH * 0.9 && surge(CALM) < 0.01);
        let fix = Fixtures { ring: Ring::Open { since: 0, from: 0, to: Call::Ring(1) }, ..Default::default() };
        assert!(look(&fix, 0, |_| 5.0).wide > 0.99 && look(&fix, 1, |_| 5.0).wide > 0.99);
        assert!(look(&fix, 0, |_| fix.ring.holds()).wide < 0.01);
    }

    #[test]
    fn the_iris_closes_blade_after_blade() {
        assert!((0..BLADES).all(|k| blade(0.0, k) == 0.0 && (blade(1.0, k) - 1.0).abs() < 1e-4));
        assert!(blade(0.5, 0) > 0.95 && blade(0.5, BLADES - 1) == 0.0);
        assert!(blades().enumerate().all(|(k, t)| (blade(t / CLOSING, k) - 1.0).abs() < 1e-3), "le bruit suit les lames");
    }

    #[test]
    fn a_moment_passes_once_and_never_for_latecomers() {
        assert!(passed(1.0, 1.1, 1.05) && !passed(1.1, 1.2, 1.05) && !passed(-1.0, 1.1, 1.05));
    }
}
