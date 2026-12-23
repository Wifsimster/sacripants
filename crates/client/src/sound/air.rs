//! Ce que l'on entend sans y penser : la mer, le vent, les pas, les oiseaux, et l'orchestre qui suit l'histoire.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::audio::Volume;
use bevy::prelude::*;
use game::eggs::{Egg, monolith::OPEN};
use game::{BodyId, Seat, Stage, Stance, kart};
use world::Island;
use world::island::{DEEP, RINGS};
use world::noise::{Dice, smooth};

use super::bips::screened;
use super::radio::Boombox;
use super::{Bank, Key, Noise, Play, Tune, gain};
use crate::cast::Shown;
use crate::cat::Purring;
use crate::eggs::Hush;
use crate::eggs::ring::{Works, nearest};
use crate::eye::Eye;
use crate::gala::Gala;
use crate::hud::Hud;
use crate::karts::FLAIRS;
use crate::look::sky::darkness;
use crate::look::{Hour, Land};
use crate::menu::{Menu, Page};
use crate::party::Party;
use crate::rig::Figure;
use crate::settings::Settings;
use crate::stroll::{Hero, swing_angle};
use crate::wheels::Motors;

pub fn plug(app: &mut App) {
    app.add_systems(Update, (around, engines, birds, feet, creak, conduct));
}

// ------------------------------------------------------------ les alentours

#[derive(Component)]
struct Loop {
    noise: Noise,
    now: f32,
}

/// La part de mer autour d'ici, de 0 à 1.
fn sea(island: &Island, at: Vec3) -> f32 {
    let wet = (0..8).filter(|k| {
        let a = *k as f32 * TAU / 8.0;
        let far = if k % 2 == 0 { 9.0 } else { 22.0 };
        island.inland(at.x + a.sin() * far, at.z + a.cos() * far) < 0.0
    });
    wet.count() as f32 / 8.0
}

/// La force de chaque boucle, ici et maintenant.
fn level(noise: Noise, (island, at): (&Island, Vec3), hour: &Hour, party: &Party, (hero, motors, works): (&Hero, &Motors, &Works)) -> f32 {
    let deep = at.y < DEEP;
    let fix = party.state.as_ref().map(|s| &s.fixtures);
    let by = |spot: &str, full: f32, none: f32| 1.0 - smooth(full, none, island.spot(spot).at.distance(at));
    let ring = nearest(at);
    let gate = by(RINGS[ring], 5.0, 26.0);
    match noise {
        Noise::Sea if !deep => 0.03 + 0.75 * sea(island, at),
        Noise::Wind if !deep => 0.02 + 0.5 * smooth(9.0, 34.0, at.y) + 0.35 * island.snow_at(at.x, at.z),
        Noise::Wind => 0.07,
        Noise::Crickets if !deep => 0.55 * darkness(hour.phase) * (1.0 - island.snow_at(at.x, at.z)) * (1.0 - 0.7 * sea(island, at)),
        Noise::Fire if fix.is_none_or(|f| f.fire) => 0.8 * by("campement", 2.0, 17.0),
        // Derrière un iris, l'eau ne fait plus que murmurer.
        Noise::Ring if ring == 2 || fix.is_some_and(|f| f.ring.open(ring as u8).is_some()) => {
            0.8 * gate * (1.0 - 0.7 * works.iris.get(ring).copied().unwrap_or(0.0))
        }
        Noise::Track => 0.95 * gate * works.pace.sqrt(),
        Noise::Sled => {
            let slides = matches!(hero.seat, Some(Seat::Sled | Seat::Slide));
            if slides { (hero.walker.vel.length() / 15.0).min(1.0) } else { 0.0 }
        }
        Noise::Glow => hero.glow * 0.8,
        Noise::Skid => motors.skid * 0.45,
        // La pierre murmure à qui l'approche, et chante quand elle s'ouvre. Pendant l'aube, la musique dit déjà tout.
        Noise::Choir if !deep => {
            let step = fix.and_then(|f| f.scenes.iter().find(|s| s.egg == Egg::Monolith)).map(|s| s.step);
            let near = by("secret0", 3.0, 26.0);
            match step {
                Some(..OPEN) => 0.0,
                Some(OPEN) => 0.35 + 0.65 * near,
                _ => 0.85 * near * near,
            }
        }
        Noise::Later if world::beyond::in_room(at) => 0.8,
        _ => 0.0,
    }
}

fn around(
    mut commands: Commands,
    time: Res<Time>,
    (land, eye, hour, purring): (Res<Land>, Res<Eye>, Res<Hour>, Res<Purring>),
    (party, hero, motors, menu, set): (Res<Party>, Res<Hero>, Res<Motors>, Res<Menu>, Res<Settings>),
    (bank, hush, works): (Res<Bank>, Res<Hush>, Res<Works>),
    mut all: Query<(&mut Loop, &mut AudioSink)>,
    mut placed: Local<Vec<Noise>>,
) {
    if menu.photo {
        return;
    }
    for noise in Noise::LOOPS.iter().filter(|n| !placed.contains(n)).copied().collect::<Vec<_>>() {
        if let Some(source) = bank.one(Key::Noise(noise)) {
            placed.push(noise);
            let how = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).paused();
            commands.spawn((Loop { noise, now: 0.0 }, AudioPlayer(source.clone()), how));
        }
    }
    let dt = time.delta_secs();
    let master = gain(set.sounds);
    for (mut l, mut sink) in &mut all {
        // En pause, plus rien ne met à jour la vitesse de la luge ni l'énergie qui monte.
        let mine = matches!(l.noise, Noise::Sled | Noise::Glow | Noise::Skid);
        let still = mine && menu.page != Page::Play;
        let want = match l.noise {
            _ if still => 0.0,
            Noise::Purr => purring.0,
            _ => level(l.noise, (&land.0, eye.target), &hour, &party, (&hero, &motors, &works)),
        };
        let brisk = matches!(l.noise, Noise::Skid | Noise::Track);
        l.now += (want - l.now) * (1.0 - (if brisk { -14.0 } else { -4.0 } * dt).exp());
        // Une scène fait taire l'île, mais pas l'anneau, qui en est une à lui seul, ni ce qui vient de la pierre.
        let stays = matches!(l.noise, Noise::Ring | Noise::Track | Noise::Choir | Noise::Later);
        let loud = l.now * master * if stays { 1.0 } else { hush.left() };
        // Une boucle muette ne coûte rien.
        if loud < 0.002 {
            sink.pause();
        } else {
            sink.play();
            sink.set_volume(Volume::Linear(loud));
        }
        match l.noise {
            Noise::Glow => sink.set_speed(0.7 + l.now),
            // La pierre gronde plus haut quand elle prend de l'élan.
            Noise::Track => sink.set_speed(0.6 + 0.65 * works.pace),
            _ => {}
        }
    }
}

/// Un moteur qui tourne : le sien, ou celui du plus proche des autres.
#[derive(Component)]
struct Engine {
    mine: bool,
    kart: usize,
    now: f32,
}

/// Chaque bolide a le sien, qui chante plus haut quand il s'emballe.
fn engines(
    mut commands: Commands,
    time: Res<Time>,
    (motors, menu, set, bank): (Res<Motors>, Res<Menu>, Res<Settings>, Res<Bank>),
    mut all: Query<(Entity, &mut Engine, Option<&mut AudioSink>)>,
) {
    if menu.photo {
        return;
    }
    let master = gain(set.sounds);
    for mine in [true, false] {
        // Son bolide, son régime, sa force. Celui des autres tourne un ton plus bas : on sait lequel est le sien.
        let hum = if mine {
            let on = motors.mine.filter(|_| menu.page == Page::Play);
            on.map(|(id, pace)| (kart(id), 0.62 + 1.05 * pace, 0.3 + 0.32 * pace.min(1.0)))
        } else {
            motors.near.map(|(id, pace, far)| (kart(id), 0.54 + 0.92 * pace, 0.4 * (1.0 - smooth(3.0, 34.0, far))))
        };
        let Some((e, mut now, sink)) = all.iter_mut().find(|m| m.1.mine == mine) else {
            if let Some((kart, ..)) = hum
                && let Some(source) = bank.one(Key::Noise(FLAIRS[kart].motor))
            {
                let how = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0));
                commands.spawn((Engine { mine, kart, now: 0.0 }, AudioPlayer(source.clone()), how));
            }
            continue;
        };
        let hum = hum.filter(|h| h.0 == now.kart);
        let want = hum.map_or(0.0, |h| h.2);
        now.now += (want - now.now) * (1.0 - (if hum.is_some() { -4.0 } else { -14.0 } * time.delta_secs()).exp());
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(now.now * master));
            if let Some((_, speed, _)) = hum {
                sink.set_speed(speed);
            }
        }
        // Coupé, ou un autre a pris sa place.
        if hum.is_none() && now.now < 0.004 {
            commands.entity(e).despawn();
        }
    }
}

/// Quelqu'un chante toujours quelque part : des oiseaux le jour, des mouettes au bord de l'eau, une chouette la nuit.
fn birds(
    time: Res<Time>,
    (land, eye, hour, hush): (Res<Land>, Res<Eye>, Res<Hour>, Res<Hush>),
    mut play: MessageWriter<Play>,
    mut next: Local<f32>,
    mut dice: Local<Option<Dice>>,
) {
    let now = time.elapsed_secs();
    if now < *next {
        return;
    }
    let dice = dice.get_or_insert_with(|| Dice::new(77));
    let (at, first) = (eye.target, *next == 0.0);
    *next = now + dice.range(1.8, 6.5);
    let quiet = at.y < DEEP || land.0.snow_at(at.x, at.z) > 0.3;
    if first || quiet || hush.left() < 0.5 {
        return;
    }
    let night = darkness(hour.phase) > 0.5;
    let noise = if dice.next() < sea(&land.0, at) {
        if night {
            return;
        }
        Noise::Gull
    } else if night {
        *next += 9.0;
        Noise::Owl
    } else {
        *dice.pick(&[Noise::BirdA, Noise::BirdB, Noise::BirdC])
    };
    let a = dice.range(0.0, TAU);
    let from = at + vec3(a.sin(), 0.35, a.cos()) * dice.range(8.0, 20.0);
    play.write(Play::at(noise, from).speed(dice.range(0.88, 1.15)));
}

// ------------------------------------------------------------ les pas

#[derive(Clone, Copy)]
struct Feet {
    half: i32,
    stance: Stance,
    /// Depuis quand ces pieds ont quitté le sol.
    up: f32,
    boing: bool,
}

/// Sur quoi l'on marche.
pub fn ground(island: &Island, at: Vec3) -> Noise {
    let y = island.ground(at.x, at.z);
    if at.y < DEEP {
        return Noise::Stone;
    }
    if island.water(at.x, at.z).is_some_and(|w| at.y < w + 0.1) {
        return Noise::Wet;
    }
    // Plus haut que la terre : un toit, un ponton, une estrade.
    if at.y > y + 0.22 {
        return Noise::Wood;
    }
    if island.icy(at.x, at.z) {
        return Noise::Stone;
    }
    if island.snow_at(at.x, at.z) > 0.35 {
        return Noise::Snow;
    }
    if y < 1.1 && island.inland(at.x, at.z) < 9.0 {
        return Noise::Sand;
    }
    if island.path_distance(vec2(at.x, at.z)) < 0.2 || at.y > 24.0 { Noise::Stone } else { Noise::Grass }
}

/// Un pied se pose à chaque demi-foulée du pantin : le son tombe juste, pour tout le monde.
fn feet(
    time: Res<Time>,
    (land, eye, hero): (Res<Land>, Res<Eye>, Res<Hero>),
    all: Query<(Entity, &Figure, &GlobalTransform)>,
    mut play: MessageWriter<Play>,
    mut feet: Local<HashMap<Entity, Feet>>,
) {
    let now = time.elapsed_secs();
    feet.retain(|e, _| all.contains(*e));
    for (e, f, at) in &all {
        let at = at.translation();
        let is = Feet { half: (f.stride / PI) as i32, stance: f.stance, up: now, boing: f.squash < -0.7 };
        let Some(old) = feet.get(&e).copied() else {
            feet.insert(e, is);
            continue;
        };
        let up = |s: Stance| matches!(s, Stance::Air | Stance::Fall);
        // Tant que l'on est en l'air, on retient depuis quand.
        feet.insert(e, Feet { up: if up(is.stance) && up(old.stance) { old.up } else { now }, ..is });
        if at.distance(eye.target) > 22.0 {
            continue;
        }
        let mine = e == hero.body;
        let part = if mine { 1.0 } else { 0.55 };
        if is.boing && !old.boing {
            play.write(Play::at(Noise::Boing, at));
        } else if up(is.stance) && !up(old.stance) && mine && hero.walker.vel.y > 2.0 && hero.seat.is_none() {
            play.write(Play::at(Noise::Jump, at));
        }
        if is.stance == Stance::Swim && up(old.stance) {
            play.write(Play::at(Noise::Splash, at).loud(0.8 * part));
        } else if up(old.stance)
            && !up(is.stance)
            && now - old.up > 0.22
            && matches!(is.stance, Stance::Walk | Stance::Stand | Stance::Sneak)
        {
            play.write(Play::at(Noise::Land, at).loud((0.35 + (now - old.up) * 0.5).min(1.1) * part));
            play.write(Play::at(ground(&land.0, at), at).loud(1.3 * part));
        }
        if is.half == old.half || f.pace < 0.08 {
            continue;
        }
        let beat = if is.half % 2 == 0 { 1.0 } else { 0.93 };
        match is.stance {
            Stance::Walk | Stance::Ninja => {
                play.write(Play::at(ground(&land.0, at), at).loud((0.35 + f.pace * 0.6).min(1.0) * part).speed(beat));
            }
            Stance::Sneak => {
                play.write(Play::at(ground(&land.0, at), at).loud(0.16 * part).speed(beat));
            }
            Stance::Swim => {
                play.write(Play::at(Noise::Wet, at).loud(0.7 * part).speed(beat * 0.85));
            }
            Stance::Climb => {
                play.write(Play::at(Noise::Wood, at).loud(0.4 * part).speed(beat * 1.2));
            }
            _ => {}
        }
    }
}

/// Une balançoire grince à chaque passage en bas.
fn creak((party, land, shown): (Res<Party>, Res<Land>, Res<Shown>), mut play: MessageWriter<Play>, mut was: Local<[f32; 8]>) {
    let Some(state) = party.state.as_ref() else { return };
    for p in &state.players {
        let (Some(Seat::Swing(k)), Some(at)) = (p.seat, shown.0.get(&(p.id as BodyId))) else { continue };
        let angle = swing_angle(&land.0, k, *at);
        let old = std::mem::replace(&mut was[p.id as usize % 8], angle);
        if old * angle < 0.0 {
            play.write(Play::at(Noise::Swing, *at + Vec3::Y * 2.0).speed(if angle > 0.0 { 1.0 } else { 0.86 }));
        }
    }
}

// ------------------------------------------------------------ l'orchestre

#[derive(Component)]
struct Song {
    tune: Tune,
    now: f32,
}

/// Ce que l'orchestre retient d'une image à l'autre.
#[derive(Default)]
struct Stand {
    tune: Option<Tune>,
    /// Pas de musique avant cet instant : le silence fait aussi partie de la promenade.
    rest: f32,
    playing: bool,
    /// Une pause plus ou moins longue entre deux airs.
    turns: u32,
    /// De 0 à 1 : un écran allumé la couvre.
    under: f32,
}

/// Quel air convient au moment.
fn fitting(party: &Party, hud: &Hud, gala: &Gala, hour: &Hour, at: Vec3) -> Option<Tune> {
    let Some(state) = party.state.as_ref().filter(|_| party.ready()) else { return Some(Tune::Day) };
    Some(match state.stage {
        Stage::Ceremony(_) => return gala.feast().then_some(Tune::Party),
        _ if state.flash.is_some() && !world::beyond::away(at) => Tune::Flash,
        _ if hud.hunted() => Tune::Chase,
        _ if at.y < DEEP => Tune::Cave,
        _ if hour.phase > 0.68 => Tune::Evening,
        _ => Tune::Day,
    })
}

fn conduct(
    mut commands: Commands,
    time: Res<Time>,
    (party, hud, gala, hour, eye): (Res<Party>, Res<Hud>, Res<Gala>, Res<Hour>, Res<Eye>),
    (bank, set, menu, boombox): (Res<Bank>, Res<Settings>, Res<Menu>, Res<Boombox>),
    hush: Res<Hush>,
    mut all: Query<(Entity, &mut Song, Option<&mut AudioSink>)>,
    mut stand: Local<Stand>,
) {
    if menu.photo {
        return;
    }
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    let want = fitting(&party, &hud, &gala, &hour, eye.target);
    let urgent = matches!(want, Some(Tune::Flash | Tune::Chase | Tune::Party));
    // Les airs de promenade se reposent entre deux passages ; les autres tournent en boucle.
    let strolling = matches!(want, Some(Tune::Day | Tune::Evening));
    if want != stand.tune {
        let calm = stand.tune.is_some() && strolling;
        (stand.tune, stand.playing, stand.rest) = (want, false, now + if calm { 2.5 } else { 0.0 });
    }
    // Près de l'autoradio, l'orchestre se tait ; devant un écran, il passe à l'arrière-plan.
    stand.under += (screened(&hud) as u8 as f32 - stand.under) * (1.0 - (-3.0 * dt).exp());

    let master = gain(set.music) * 0.8 * (1.0 - 0.88 * stand.under) * (1.0 - boombox.over) * hush.left();
    let mut playing = false;
    for (e, mut song, sink) in &mut all {
        let on = Some(song.tune) == want;
        playing |= on;
        let step = dt / if urgent { 0.35 } else { 1.8 };
        song.now = (song.now + if on { step } else { -step }).clamp(0.0, 1.0);
        if song.now == 0.0 && !on {
            commands.entity(e).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(song.now * master));
        }
    }
    if stand.playing && !playing {
        // L'air est allé au bout.
        stand.turns += 1;
        stand.rest = now + if party.on() { 18.0 + (stand.turns * 7 % 16) as f32 } else { 5.0 };
    }
    stand.playing = playing;
    if let Some(tune) = want
        && !playing
        && now >= stand.rest
        && let Some(source) = bank.one(Key::Tune(tune))
    {
        let how = if strolling { PlaybackSettings::DESPAWN } else { PlaybackSettings::LOOP };
        debug!("musique : {tune:?}");
        commands.spawn((Song { tune, now: 0.0 }, AudioPlayer(source.clone()), how.with_volume(Volume::Linear(0.0))));
        stand.playing = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_place_has_its_ground() {
        let island = Island::new();
        let on = |x: f32, z: f32| ground(&island, vec3(x, island.ground(x, z), z));
        assert_eq!(on(-114.0, -92.0), Noise::Snow);
        assert_eq!(ground(&island, world::island::CAVE), Noise::Stone);
        let square = island.spot("statue").at;
        assert!(matches!(on(square.x, square.z), Noise::Stone | Noise::Grass));
        let stage = island.spot("estrade").at;
        assert_eq!(ground(&island, vec3(stage.x, island.ground(stage.x, stage.z) + 0.6, stage.z)), Noise::Wood);
    }

    #[test]
    fn the_sea_is_heard_on_the_beach_only() {
        let island = Island::new();
        let ring = island.spot("anneauA").at;
        let statue = island.spot("statue").at;
        assert!(sea(&island, ring) > sea(&island, statue), "{} {}", sea(&island, ring), sea(&island, statue));
    }
}
