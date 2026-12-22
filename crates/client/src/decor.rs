//! Le décor que la partie dérange : l'anneau et son iris, la cabine, la barque, les disques, le dragon.
//! Chaque pièce est posée une fois pour toutes ; l'état de la partie dit seulement si on la voit, et où.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{DIGS, Event, Fixtures, GATES, Hat, Ring, Seat, Stage, secrets};
use world::Island;
use world::island::DEEP;
use world::noise::{hash, smooth};
use world::rapier::prelude::{ColliderBuilder, ColliderHandle};

use crate::labels::Racing;
use crate::look::library::{Library, WHITE, piece, tag};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints};
use crate::party::{Heard, Party};
use crate::rig::hat_fit;
use crate::scenery;
use crate::stroll::{Hero, Solid, Toys, hook, host_time, swing_angle};

/// Les sept chevrons, dans l'ordre où ils s'enclenchent ; le septième est tout en haut.
const CHEVRONS: [usize; 7] = [1, 2, 3, 6, 7, 8, 0];
/// Secondes par chevron.
const BEAT: f32 = Ring::DIAL / 7.0;
const BLADES: usize = 20;
/// Le milieu de l'anneau, au-dessus de son socle.
pub const HEART: f32 = 2.15;
/// Anneaux du corps du dragon.
const COILS: usize = 20;

#[derive(Component, Clone, Copy)]
enum Piece {
    Swing(u8),
    Roundabout,
    Track(usize),
    /// Le combientième à s'allumer.
    Chevron(usize),
    Pool,
    Blade(usize, usize),
    Button(usize),
    Arch(usize),
    Pad(usize),
    Star(usize),
    /// Bloc à point d'interrogation : le plein, puis le vide.
    Block(usize, bool),
    Phone,
    Boat,
    Sword,
    Mound(usize),
    Hole(usize),
    Rabbit,
    Soot(usize),
    Lid,
    Podium,
    Fin,
    Ufo,
    DragonHead,
    Coil(usize),
}

/// Ce qui dépend du tirage de la partie : les signes gravés, les chapeaux posés sur les statues.
#[derive(Component)]
struct Drawn;

/// Ce qui se passe en ce moment, et depuis quand.
#[derive(Resource, Default)]
struct Show {
    swings: [f32; 2],
    iris: [f32; 2],
    /// Dernier coup de tête sous chaque bloc.
    bumps: [f32; 4],
    phone: Option<(u8, f32)>,
    adrift: f32,
    /// La soucoupe : où, et depuis quand.
    ufo: Option<(Vec3, f32)>,
    /// L'aileron : autour de qui, et depuis quand.
    fin: Option<(u8, f32)>,
    /// Le dragon : autour d'où, et à quel point il est sorti des nuages.
    dragon: (Vec3, f32),
    lit: usize,
    gate: Option<ColliderHandle>,
    box_: Option<(u8, ColliderHandle)>,
    drawn: Option<([u8; 6], Option<Hat>, Option<Hat>)>,
}

/// Un chevron vient de s'enclencher. Pour les sons.
#[derive(Message)]
pub struct Clunk;

pub struct DecorPlugin;

impl Plugin for DecorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Show>()
            .add_message::<Clunk>()
            .add_systems(Startup, build)
            .add_systems(Update, (listen, engrave, stir, portal, wonders, block_ways).chain());
    }
}

fn middle(island: &Island, ring: usize) -> (Vec3, Quat, Vec3) {
    let s = island.spot(["anneauA", "anneauB"][ring]);
    (s.at + Vec3::Y * HEART, Quat::from_rotation_y(s.yaw), s.ahead())
}

fn build(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let island = &*land.0;
    let far = |d: f32| VisibilityRange::abrupt(0.0, d);
    let put = |commands: &mut Commands, model: &str, at: Transform, what: Piece, see: f32| {
        commands.spawn((piece(&library, &paints, model, WHITE, WHITE), at, what, far(see), Visibility::Hidden)).id()
    };
    let spot = |n: &str| {
        let s = island.spot(n);
        Transform::from_translation(s.at).with_rotation(Quat::from_rotation_y(s.yaw))
    };
    let ground = |x: f32, z: f32| vec3(x, island.ground(x, z), z);

    for k in 0..2 {
        let (at, yaw) = hook(island, k);
        put(&mut commands, "swingSeat", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)), Piece::Swing(k), 160.0);
    }
    put(&mut commands, "roundabout", spot("tourniquet"), Piece::Roundabout, 160.0);
    for r in 0..2 {
        let (at, turn, ahead) = middle(island, r);
        let on = Transform::from_translation(at).with_rotation(turn);
        put(&mut commands, "ringTrack", on, Piece::Track(r), 200.0);
        for (n, k) in CHEVRONS.iter().enumerate() {
            let spin = Quat::from_rotation_z(*k as f32 * TAU / 9.0);
            put(&mut commands, "ringLight", on.with_rotation(turn * spin), Piece::Chevron(n), 260.0);
        }
        let pool = put(&mut commands, "ringPool", on, Piece::Pool, 300.0);
        commands.entity(pool).insert(NotShadowCaster);
        for k in 0..BLADES {
            let a = k as f32 * TAU / BLADES as f32;
            let rim = turn * vec3(a.sin() * 2.0, a.cos() * 2.0, 0.0) + ahead * (0.16 + (k % 4) as f32 * 0.006);
            let blade = on.with_translation(at + rim).with_rotation(turn * Quat::from_rotation_z(-a));
            put(&mut commands, "irisBlade", blade, Piece::Blade(r, k), 160.0);
        }
    }
    for (k, at) in game::buttons(island).into_iter().enumerate() {
        put(&mut commands, "button", Transform::from_translation(at), Piece::Button(k), 110.0);
    }
    for (k, (x, z)) in GATES.iter().enumerate() {
        let from = if k == 0 { game::START } else { GATES[k - 1] };
        let yaw = (x - from.0).atan2(z - from.1);
        let at = Transform::from_translation(ground(*x, *z)).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(1.25));
        put(&mut commands, "arch", at, Piece::Arch(k), 400.0);
    }
    for (k, at) in game::pads(island).into_iter().enumerate() {
        let tilt = Quat::from_rotation_arc(Vec3::Y, island.normal(at.x, at.z));
        let at = Transform::from_translation(at + Vec3::Y * 0.09).with_rotation(tilt).with_scale(vec3(1.0, 1.6, 1.0));
        put(&mut commands, "disc", at, Piece::Pad(k), 120.0);
    }
    for k in 0..secrets::STARS.len() {
        put(&mut commands, &format!("starBall{}", k + 1), spot(&format!("etoile{k}")), Piece::Star(k), 90.0);
    }
    for k in 0..secrets::BLOCKS.len() {
        let at = spot(&format!("bloc{k}")).with_scale(Vec3::splat(0.9));
        put(&mut commands, "questionBlock", at, Piece::Block(k, true), 170.0);
        put(&mut commands, "emptyBlock", at, Piece::Block(k, false), 170.0);
    }
    put(&mut commands, "phoneBox", spot("cabine0"), Piece::Phone, 260.0);
    put(&mut commands, "boat", spot("barque").with_scale(Vec3::splat(4.4)), Piece::Boat, 260.0);
    put(&mut commands, "sword", spot("epee"), Piece::Sword, 160.0);
    for (k, (x, z)) in DIGS.iter().enumerate() {
        let at = Transform::from_translation(ground(*x, *z)).with_rotation(Quat::from_rotation_arc(Vec3::Y, island.normal(*x, *z)));
        put(&mut commands, "mound", at, Piece::Mound(k), 140.0);
        put(&mut commands, "hole", at.with_translation(at.translation + Vec3::Y * 0.04), Piece::Hole(k), 140.0);
    }
    let den = spot(&format!("secret{}", game::secret::RABBIT));
    put(&mut commands, "rabbit", den.with_scale(Vec3::splat(4.6)), Piece::Rabbit, 90.0);
    for k in 0..7 {
        put(&mut commands, "soot", Transform::default(), Piece::Soot(k), 60.0);
    }
    let chest = island.spot("coffre");
    let lid = Transform::from_translation(chest.local(0.0, 0.62, -0.4)).with_rotation(Quat::from_rotation_y(chest.yaw));
    put(&mut commands, "chestLid", lid, Piece::Lid, 90.0);
    let stage = island.spot("estrade");
    let podium = Transform::from_translation(stage.local(0.0, 0.0, -0.2)).with_rotation(Quat::from_rotation_y(stage.yaw));
    put(&mut commands, "podium", podium.with_scale(Vec3::splat(0.9)), Piece::Podium, 200.0);
    put(&mut commands, "fin", Transform::default(), Piece::Fin, 260.0);
    put(&mut commands, "ufo", Transform::default(), Piece::Ufo, 900.0);
    put(&mut commands, "dragonHead", Transform::default(), Piece::DragonHead, 900.0);
    for k in 0..COILS {
        put(&mut commands, "dragonPart", Transform::default(), Piece::Coil(k), 900.0);
    }
}

fn listen(time: Res<Time>, party: Res<Party>, hero: Res<Hero>, mut heard: MessageReader<Heard>, mut show: ResMut<Show>) {
    let now = time.elapsed_secs();
    for Heard(e) in heard.read() {
        match e {
            Event::Block { k } => show.bumps[*k as usize % 4] = now,
            Event::Ufo { at } => show.ufo = Some((Vec3::from(*at), now)),
            Event::Fin { player } => show.fin = Some((*player, now)),
            Event::Dragon { on: true } => show.dragon.0 = hero.walker.at,
            _ => {}
        }
    }
    if !party.on() {
        (show.ufo, show.fin, show.phone) = (None, None, None);
    }
}

/// Les signes des stèles et les chapeaux des statues : refaits seulement quand ils changent.
fn engrave(
    mut commands: Commands,
    (land, library, paints, party): (Res<Land>, Res<Library>, Res<Paints>, Res<Party>),
    mut show: ResMut<Show>,
    old: Query<Entity, With<Drawn>>,
) {
    let Some(fix) = party.state.as_ref().map(|s| &s.fixtures) else { return };
    let want = Some((fix.address, fix.statue_hat, fix.scarecrow_hat));
    if show.drawn == want {
        return;
    }
    show.drawn = want;
    for e in &old {
        commands.entity(e).despawn();
    }
    let island = &*land.0;
    let mut put = |model: &str, at: Transform, see: f32| {
        commands.spawn((piece(&library, &paints, model, 0xd8452e, WHITE), at, Drawn, VisibilityRange::abrupt(0.0, see)));
    };
    for (k, sign) in fix.address.iter().enumerate() {
        let stone = island.spot(&format!("signe{k}"));
        let turn = Quat::from_rotation_y(stone.yaw);
        put(&format!("sign{sign}"), Transform::from_translation(stone.local(0.0, 0.92, 0.19)).with_rotation(turn), 90.0);
        // Autant de petits points que son rang dans l'adresse.
        for n in 0..=k {
            let x = (n as f32 - k as f32 / 2.0) * 0.13;
            let at = Transform::from_translation(stone.local(x, 0.44, 0.24)).with_rotation(turn).with_scale(vec3(0.15, 0.15, 0.4));
            put("button", at, 60.0);
        }
    }
    // Les têtes de pierre et de paille sont plus grosses que les nôtres.
    for (hat, spot, down, size) in [(fix.statue_hat, "statue", 0.62, 2.1), (fix.scarecrow_hat, "epouvantail", 0.42, 1.7)] {
        let Some(hat) = hat else { continue };
        let s = island.spot(spot);
        let head =
            Transform::from_translation(s.at - Vec3::Y * down).with_rotation(Quat::from_rotation_y(s.yaw)).with_scale(Vec3::splat(size));
        put(hat.model(), head * hat_fit(hat.model()), 140.0);
    }
}

/// Ce qui balance, tourne, luit ou se cache.
fn stir(
    time: Res<Time>,
    (land, party, hero, toys, racing): (Res<Land>, Res<Party>, Res<Hero>, Res<Toys>, Res<Racing>),
    (mut show, mut fixed, mut specks): (ResMut<Show>, ResMut<scenery::Fixtures>, ResMut<Specks>),
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut all: Query<(&Piece, &mut Transform, &mut Visibility, &mut bevy::mesh::MeshTag)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let island = &*land.0;
    let show = &mut *show;
    let calm = Fixtures::default();
    let state = party.state.as_ref();
    let fix = state.map_or(&calm, |s| &s.fixtures);
    fixed.gate_goal = fix.gate as u8 as f32;
    fixed.lids_goal = !fix.giant_awake as u8 as f32;
    (fixed.fire, fixed.moustache) = (fix.fire, fix.moustache);
    fixed.cannon = game::cannon(island, if party.on() { host_time(&party) } else { t });

    // Une balançoire suit son passager ; vide, elle finit par s'arrêter.
    for k in 0..2_usize {
        let rider = state.and_then(|s| s.players.iter().find(|p| p.seat == Some(Seat::Swing(k as u8))));
        let at = rider.and_then(|p| if p.id == party.me { Some(hero.walker.at) } else { party.at(p.id as u16).map(|q| q.at) });
        let want = match at {
            Some(at) => swing_angle(island, k as u8, at),
            None => (t * 0.9 + k as f32).sin() * 0.05,
        };
        let ease = if at.is_some() { 1.0 } else { 1.0 - (-1.6 * dt).exp() };
        show.swings[k] += (want - show.swings[k]) * ease;
    }
    if show.phone.map(|p| p.0) != Some(fix.phone) {
        show.phone = Some((fix.phone, if show.phone.is_some() { t } else { -9.0 }));
    }
    show.adrift = if fix.moored { 0.0 } else { show.adrift + dt };
    let mine = party.me();
    let eye = eye.iter().next().map_or(Vec3::ZERO, |e| e.translation());

    for (what, mut at, mut seen, mut paint) in &mut all {
        let mut on = true;
        match *what {
            Piece::Swing(k) => {
                let yaw = hook(island, k).1;
                at.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-show.swings[k as usize]);
            }
            Piece::Roundabout => at.rotation = Quat::from_rotation_y(toys.angle),
            Piece::Button(k) => {
                on = mine.is_some_and(|m| m.buttons & (1 << k) == 0);
                if on && at.translation.distance_squared(eye) < 110.0 * 110.0 {
                    at.rotation = Quat::from_rotation_y(t * 2.4 + k as f32);
                    if specks.dice.next() < dt * 1.3 {
                        let (x, y) = (specks.dice.range(-0.3, 0.3), specks.dice.range(-0.3, 0.3));
                        let mut s = Speck::new(Sort::Star, at.translation + vec3(x, y, x), 0.1, 0.5, 0xfff0b0);
                        s.spin = 3.0;
                        specks.add(s);
                    }
                }
            }
            Piece::Arch(k) => on = racing.0.is_some_and(|next| k >= next as usize),
            Piece::Pad(k) => {
                let lit = fix.pad == Some(k as u8);
                let (dim, bright) = [(0x9a5650, 0xff5a4a), (0x55708a, 0x5ab8ff), (0x5f8456, 0x7dea5a), (0x9a8748, 0xffdc4a)][k % 4];
                paint.set_if_neq(tag(if lit { bright } else { dim }, WHITE));
                if lit {
                    let mut s = Speck::new(Sort::Halo, at.translation + Vec3::Y * 0.35, 2.3, 1.0, bright);
                    s.alpha = 0.6;
                    specks.hold(s, 0.0);
                }
            }
            Piece::Star(k) => {
                on = state.is_some() && fix.stars & (1 << k) == 0 && !fix.dragon;
                let home = island.spot(&format!("etoile{k}")).at;
                at.translation = home + Vec3::Y * (0.42 + (t * 2.0 + k as f32).sin() * 0.06);
                at.rotation = Quat::from_rotation_y(t * 0.8);
                if on && home.distance_squared(eye) < 900.0 {
                    let mut s = Speck::new(Sort::Halo, at.translation, 0.85, 1.0, 0xffa53a);
                    s.alpha = 0.3 + 0.08 * (t * 3.0).sin();
                    specks.hold(s, 0.0);
                }
            }
            Piece::Block(k, full) => {
                on = (fix.blocks & (1 << k) == 0) == full;
                let hop = ((t - show.bumps[k]) / 0.28).clamp(0.0, 1.0);
                let home = island.spot(&format!("bloc{k}")).at;
                at.translation = home + Vec3::Y * ((hop * PI).sin() * 0.45 + if full { (t * 2.2 + k as f32).sin() * 0.05 } else { 0.0 });
            }
            Piece::Phone => {
                let (k, since) = show.phone.unwrap_or((0, -9.0));
                let s = island.spot(&format!("cabine{k}"));
                (at.translation, at.rotation) = (s.at, Quat::from_rotation_y(s.yaw));
                // Elle arrive comme elle part : par à-coups.
                let age = t - since;
                on = age > 2.6 || (age * 9.0).sin() > 0.9 - age * 0.7;
                if on {
                    let mut lamp = Speck::new(Sort::Halo, s.at + Vec3::Y * 3.5, 0.8, 1.0, 0xbfe0ff);
                    lamp.alpha = if age < 2.6 { 0.9 } else { 0.3 };
                    specks.hold(lamp, 0.0);
                }
            }
            Piece::Boat => {
                let home = island.spot("barque");
                // Le courant l'emporte vers le large, sans se presser.
                let gone = show.adrift;
                let away = vec3(0.45, 0.0, 0.9) * (gone * 1.1).min(120.0);
                let p = home.at + away;
                let bob = (t * 1.2).sin() * 0.07;
                at.translation = p.with_y(island.water(p.x, p.z).unwrap_or(0.0) + 0.05 + bob);
                let roll = Quat::from_rotation_z((t * 0.9).sin() * 0.06) * Quat::from_rotation_x((t * 0.7).sin() * 0.04);
                at.rotation = Quat::from_rotation_y(home.yaw + gone * 0.05) * roll;
                on = gone < 110.0;
            }
            Piece::Sword => {
                on = fix.sword;
                if on && specks.dice.next() < dt * 1.5 && at.translation.distance_squared(eye) < 2500.0 {
                    let up = specks.dice.range(0.2, 1.4);
                    specks.add(Speck::new(Sort::Star, at.translation + Vec3::Y * up, 0.11, 0.5, 0xdff4ff));
                }
            }
            Piece::Mound(k) => on = fix.dug & (1 << k) == 0,
            Piece::Hole(k) => on = fix.dug & (1 << k) != 0,
            Piece::Rabbit => {
                // Il sautille sur place, l'air parfaitement inoffensif.
                let hop = ((t * 0.55).fract() * 4.0).min(1.0);
                at.translation.y = island.spot(&format!("secret{}", game::secret::RABBIT)).at.y + (hop * PI).sin() * 0.16;
            }
            Piece::Soot(k) => {
                let h = |s: u32| hash(k as i32, 7, s);
                let hut = vec2(46.4, -80.0);
                let home = hut + vec2(h(1) - 0.5, h(2) - 0.5) * 2.6;
                // Les noiraudes filent dès qu'on approche.
                let near = 1.0 - smooth(2.0, 4.5, hero.walker.at.xz().distance(home));
                let away = (home - hero.walker.at.xz()).normalize_or(Vec2::Y);
                let p = home + away * near * 1.8;
                let jump = (t * (3.0 + h(3) * 4.0) + h(4) * 9.0).sin().abs() * (0.08 + near * 0.25);
                at.translation = vec3(p.x, island.ground(p.x, p.y) + 0.12 + jump, p.y);
                at.rotation = Quat::from_rotation_y((hero.walker.at.x - p.x).atan2(hero.walker.at.z - p.y));
                on = near < 0.98;
            }
            Piece::Lid => {
                let chest = island.spot("coffre");
                let near = state.is_some_and(|s| {
                    s.players.iter().filter(|p| p.online).any(|p| {
                        let q = if p.id == party.me { Some(hero.walker.at) } else { party.at(p.id as u16).map(|q| q.at) };
                        q.is_some_and(|q| q.distance(chest.at) < 2.7)
                    })
                });
                let want = Quat::from_rotation_y(chest.yaw) * Quat::from_rotation_x(if near { -1.25 } else { -0.22 });
                at.rotation = at.rotation.slerp(want, 1.0 - (-6.0 * dt).exp());
            }
            Piece::Podium => on = matches!(party.stage(), Some(Stage::Ceremony(_))),
            // Ceux-là ont leur propre fonction.
            _ => continue,
        }
        seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// L'angle de l'anneau intérieur après tant de secondes : sept quarts de tour contrariés, qui reviennent au départ.
fn track_angle(since: f32) -> f32 {
    const TURNS: [f32; 7] = [1.9, -2.6, 1.3, -1.7, 2.4, -2.1, 0.8];
    TURNS.iter().enumerate().map(|(k, turn)| turn * smooth(0.0, 0.72, since / BEAT - k as f32)).sum()
}

/// Combien de chevrons sont enclenchés.
fn locked(ring: Ring, since: f32) -> usize {
    match ring {
        Ring::Shut => 0,
        Ring::Open { .. } => 7,
        // Le septième ne prend que si l'adresse est bonne.
        Ring::Dialing { good, .. } => ((since / BEAT + 0.24) as usize).min(if good { 7 } else { 6 }),
    }
}

fn portal(
    time: Res<Time>,
    (land, party): (Res<Land>, Res<Party>),
    (mut show, mut hour, mut specks): (ResMut<Show>, ResMut<Hour>, ResMut<Specks>),
    mut clunk: MessageWriter<Clunk>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    menu: Res<crate::menu::Menu>,
    mut all: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    if menu.photo {
        return;
    }
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let island = &*land.0;
    let calm = Fixtures::default();
    let fix = party.state.as_ref().map_or(&calm, |s| &s.fixtures);
    let since = match fix.ring {
        Ring::Shut => 0.0,
        Ring::Dialing { since, .. } | Ring::Open { since } => party.since(since).max(0.0),
    };
    let open = matches!(fix.ring, Ring::Open { .. });
    for r in 0..2 {
        let step = dt / 1.1;
        let want = fix.iris[r] as u8 as f32;
        show.iris[r] = (show.iris[r] + (want - show.iris[r]).clamp(-step, step)).clamp(0.0, 1.0);
    }
    let eye = eye.iter().next().map_or(Vec3::ZERO, |e| e.translation());
    let near = (eye.y < DEEP) as usize;
    let lit = locked(fix.ring, since);
    if lit != show.lit {
        if lit > show.lit {
            clunk.write(Clunk);
            for r in 0..2 {
                let (at, turn, _) = middle(island, r);
                let k = CHEVRONS[lit - 1] as f32 * TAU / 9.0;
                specks.sparks(at + turn * vec3(-k.sin(), k.cos(), 0.12) * 2.5, 12, 3.0, 0xffa04a);
            }
        }
        show.lit = lit;
    }
    // Le passage s'ouvre d'un coup et se referme en tremblant.
    let wide = if open { smooth(0.0, 0.25, since) * (1.0 - smooth(Ring::OPEN - 0.5, Ring::OPEN, since)) } else { 0.0 };

    for (what, mut at, mut seen) in &mut all {
        let on = match *what {
            Piece::Track(r) => {
                let spin = if matches!(fix.ring, Ring::Dialing { .. }) { track_angle(since) } else { 0.0 };
                at.rotation = middle(island, r).1 * Quat::from_rotation_z(spin);
                true
            }
            Piece::Chevron(n) => n < lit,
            Piece::Pool => {
                at.scale = vec3(wide, wide, 1.0).max(Vec3::splat(0.01));
                wide > 0.02
            }
            Piece::Blade(r, k) => {
                // Lame après lame, tout autour.
                let shut = (show.iris[r] * 1.7 - k as f32 / BLADES as f32 * 0.7).clamp(0.0, 1.0);
                let a = k as f32 * TAU / BLADES as f32;
                at.rotation = middle(island, r).1 * Quat::from_rotation_z(-a + (1.0 - shut) * 1.15);
                at.scale = vec3(1.0, 0.18 + 0.82 * shut, 1.0);
                shut > 0.02
            }
            _ => continue,
        };
        seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }

    let (at, turn, ahead) = middle(island, near);
    let shining = wide * if fix.iris[near] { 0.35 } else { 1.0 };
    let glow = (shining * 10.0).round() / 10.0;
    let ring = if glow > 0.0 { at.extend(glow) } else { Vec4::ZERO };
    if hour.ring != ring {
        hour.ring = ring;
    }
    if !open {
        return;
    }
    // Le vortex : une gerbe qui jaillit, puis se ravale.
    if since < 1.3 && !fix.iris[near] {
        let reach = smooth(0.05, 0.4, since) * (1.0 - smooth(0.7, 1.3, since)) * 5.4;
        for _ in 0..(dt * 700.0) as usize {
            let (a, r, along) = (specks.dice.range(0.0, TAU), specks.dice.next().sqrt(), specks.dice.next());
            let wide = r * (1.75 - along * 0.9);
            let p = at + turn * vec3(a.sin() * wide, a.cos() * wide, 0.0) + ahead * reach * along;
            let (size, color) = (specks.dice.range(0.14, 0.42), *specks.dice.pick(&[0xffffff, 0xbfeeff, 0x7fd4ff]));
            let mut s = Speck::new(if along > 0.5 { Sort::Smoke } else { Sort::Flake }, p, size, 0.22, color);
            (s.vel, s.alpha) = (ahead * 3.0, 0.85);
            specks.add(s);
        }
        let mut s = Speck::new(Sort::Halo, at + ahead * reach * 0.5, 5.0, 1.0, 0x7fd4ff);
        s.alpha = 0.5;
        specks.hold(s, 0.0);
    } else if specks.dice.next() < dt * 14.0 && !fix.iris[near] {
        let (a, r) = (specks.dice.range(0.0, TAU), specks.dice.range(0.2, 1.8));
        let mut s = Speck::new(Sort::Spark, at + turn * vec3(a.sin() * r, a.cos() * r, 0.1), 0.09, 1.2, 0xbfeeff);
        s.vel = ahead * 0.7 + Vec3::Y * (t * 3.0).sin() * 0.2;
        specks.add(s);
    }
}

/// Aileron, soucoupe et dragon.
fn wonders(
    time: Res<Time>,
    (party, hero): (Res<Party>, Res<Hero>),
    (mut show, mut specks): (ResMut<Show>, ResMut<Specks>),
    mut all: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let show = &mut *show;
    let up = party.state.as_ref().is_some_and(|s| s.fixtures.dragon);
    show.dragon.1 = (show.dragon.1 + if up { dt / 3.0 } else { -dt / 1.6 }).clamp(0.0, 1.0);

    let fin = show.fin.filter(|f| t - f.1 < 8.0).and_then(|(id, since)| {
        let at = if id == party.me { hero.walker.at } else { party.at(id as u16)?.at };
        let age = t - since;
        let (a, r) = (age * 1.5, 11.0 - age * 1.15);
        let p = at + vec3(a.sin(), 0.0, a.cos()) * r;
        // Il surgit, tourne, puis se rapproche.
        let sunk = (1.0 - smooth(0.0, 1.0, age)) + smooth(7.3, 8.0, age);
        Some(Transform::from_translation(p.with_y(-0.05 - sunk * 1.4)).with_rotation(Quat::from_rotation_y(a + PI / 2.0)))
    });
    let ufo = show.ufo.filter(|u| t - u.1 < 10.5).map(|(at, since)| {
        let age = t - since;
        let come = 1.0 - smooth(0.0, 2.3, age);
        let leave = smooth(8.8, 10.5, age);
        let p =
            at + Vec3::Y * (16.5 + come * 40.0 + leave * 90.0) + vec3(-90.0, 0.0, -40.0) * come + vec3(120.0, 0.0, -160.0) * leave * leave;
        if (2.3..8.7).contains(&age) {
            for k in 0..7 {
                let f = ((k as f32 / 7.0) + age * 0.5).fract();
                let mut s = Speck::new(Sort::Halo, at + Vec3::Y * (f * 15.0), 1.9 + f * 0.6, 1.0, 0x9affb0);
                s.alpha = 0.34;
                specks.hold(s, 0.0);
            }
        }
        Transform::from_translation(p).with_rotation(Quat::from_rotation_y(t * 1.6) * Quat::from_rotation_x((t * 2.0).sin() * 0.07))
    });
    let (heart, out) = show.dragon;
    let coil = |s: f32| heart + vec3(s.sin() * 15.0, 15.0 + (s * 2.3).sin() * 3.6 - (1.0 - smooth(0.0, 1.0, out)) * 48.0, s.cos() * 15.0);
    let along = |s: f32| {
        let (a, b) = (coil(s), coil(s + 0.02));
        Transform::from_translation(a).looking_at(a * 2.0 - b, Vec3::Y).with_scale(Vec3::splat(1.35))
    };
    if out > 0.0 {
        let mut s = Speck::new(Sort::Halo, coil(t * 0.42), 9.0, 1.0, 0xffd84a);
        s.alpha = 0.18;
        specks.hold(s, 0.0);
    }
    for (what, mut at, mut seen) in &mut all {
        let to = match *what {
            Piece::Fin => fin,
            Piece::Ufo => ufo,
            Piece::DragonHead => (out > 0.0).then(|| along(t * 0.42)),
            Piece::Coil(k) => (out > 0.0).then(|| {
                let c = along(t * 0.42 - 0.2 - k as f32 * 0.165);
                // Le corps s'affine jusqu'au bout de la queue.
                let slim = 1.0 - (k as f32 / COILS as f32).powi(2) * 0.75;
                c.with_scale(vec3(1.35 * slim, 1.35 * slim, 1.35))
            }),
            _ => continue,
        };
        if let Some(to) = to {
            *at = to;
        }
        seen.set_if_neq(if to.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Le portail et la cabine arrêtent aussi celui qu'on dirige.
fn block_ways(party: Res<Party>, land: Res<Land>, mut show: ResMut<Show>, mut solid: ResMut<Solid>) {
    let island = &*land.0;
    let fix = party.state.as_ref().map(|s| &s.fixtures);
    let world = &mut solid.0.world;
    let mut moved = false;
    let shut = !fix.is_some_and(|f| f.gate);
    if shut != show.gate.is_some() {
        moved = true;
        if let Some(h) = show.gate.take() {
            world.remove_collider(h);
        } else {
            show.gate = Some(world.insert_collider(game::gate(island), None));
        }
    }
    let phone = fix.map_or(0, |f| f.phone);
    if show.box_.map(|b| b.0) != Some(phone) {
        moved = true;
        if let Some((_, h)) = show.box_.take() {
            world.remove_collider(h);
        }
        let s = island.spot(&format!("cabine{phone}"));
        let c = ColliderBuilder::cuboid(0.82, 1.7, 0.82).translation(s.at + Vec3::Y * 1.7).rotation(Vec3::Y * s.yaw);
        show.box_ = Some((phone, world.insert_collider(c, None)));
    }
    if moved {
        world.step();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::STEP;

    #[test]
    fn the_track_ends_where_it_started() {
        assert!(track_angle(Ring::DIAL).abs() < 1e-3);
        assert!((0..80).any(|k| track_angle(k as f32 * 0.1).abs() > 1.0));
    }

    #[test]
    fn chevrons_lock_one_by_one() {
        let good = Ring::Dialing { since: 0, good: true };
        let mut last = 0;
        for k in 0..=(Ring::DIAL / STEP) as u32 {
            let n = locked(good, k as f32 * STEP);
            assert!(n == last || n == last + 1);
            last = n;
        }
        assert_eq!(last, 7);
        assert_eq!(locked(Ring::Dialing { since: 0, good: false }, Ring::DIAL), 6, "une mauvaise adresse n'a pas de septième chevron");
        assert_eq!(locked(Ring::Shut, 3.0), 0);
    }
}
