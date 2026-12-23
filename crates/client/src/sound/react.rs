//! Ce qui se passe dans la partie et sur l'interface, traduit en bruits.

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game::{BodyId, Call, Emote, Event, FOLK, Find, GATES, Item, Rank, Ring, Shot, secret};
use world::island::RINGS;

use super::{NEAR, Noise, Play, Voice, gain, noises, scale, speak};
use crate::cast::Shown;
use crate::eggs::ring::nearest;
use crate::eye::Eye;
use crate::hud::Hud;
use crate::karts::FLAIRS;
use crate::look::Land;
use crate::menu::{Menu, Page, playing};
use crate::party::{Heard, Party, folk};
use crate::rod::Rod;
use crate::settings::Settings;
use crate::ui::{Order, Pick};
use crate::voice::Talk;

pub fn plug(app: &mut App) {
    app.add_observer(click).add_systems(Update, (speech, listen, changes, buttons, modem, reel.run_if(playing)));
}

/// Le cri d'une bête ou d'un objet.
fn cry(item: Item) -> Option<Noise> {
    Some(match item {
        Item::Sheep => Noise::Bleat,
        Item::Goose => Noise::Honk,
        Item::Hen | Item::GoldHen => Noise::Cluck,
        Item::Cow => Noise::Moo,
        Item::Cat | Item::BlackCat | Item::GreyCat => Noise::Meow,
        Item::Duck => Noise::Quack,
        Item::Cowbell => Noise::Cowbell,
        Item::Horn => Noise::Horn,

        i if i.bike() => Noise::Dring,
        _ => return None,
    })
}

/// Réglisse a la voix grave, Biscotte la voix d'un chaton.
fn timbre(item: Item) -> f32 {
    match item {
        Item::BlackCat => 0.82,
        Item::GreyCat => 1.18,
        _ => 1.0,
    }
}

/// Chacun a sa voix, toujours la même.
fn voice(id: BodyId) -> (u32, bool) {
    // Tous les joueurs sont des enfants.
    (id as u32 + 1, id < FOLK || folk(id).is_some_and(|w| w.child()))
}

/// Les gens baragouinent leur texte.
fn speech(
    mut commands: Commands,
    (set, party, shown, eye, talk): (Res<Settings>, Res<Party>, Res<Shown>, Res<Eye>, Res<Talk>),
    mut sources: ResMut<Assets<AudioSource>>,
    mut heard: MessageReader<Heard>,
    voices: Query<(), With<Voice>>,
) {
    let master = gain(set.sounds);
    for Heard(e) in heard.read() {
        let at = |id: BodyId| shown.0.get(&id).copied();
        let (id, text, at) = match e {
            Event::Say { who, text } => (*who, text.as_str(), at(*who)),
            Event::Chat { player, text } if !talk.mutes(&party, *player) => (*player as BodyId, text.as_str(), at(*player as BodyId)),
            // Le gardien chante pour de bon : voir `eggs/monolith/room.rs`.
            Event::Shout { text, .. } if game::eggs::monolith::SONG.contains(&text.as_str()) => continue,
            Event::Shout { at, text } => (FOLK + 40, text.as_str(), Some(Vec3::from(*at))),
            Event::Emote { player, emote: Emote::Laugh } => (*player as BodyId, "ha ha ha ha !", at(*player as BodyId)),
            Event::Emote { player, emote: Emote::Cheer } => (*player as BodyId, "Hourra !", at(*player as BodyId)),
            _ => continue,
        };
        let Some(at) = at else { continue };
        if master == 0.0 || voices.iter().count() > super::VOICES || at.distance(eye.target) > 34.0 {
            continue;
        }
        let (seed, child) = voice(id);
        let bytes = noises::babble(seed, child, text);
        let own = if id == party.me as BodyId { 0.7 } else { 1.0 };
        debug!("voix {id} : {text}");
        speak(&mut commands, sources.add(AudioSource { bytes: bytes.into() }), Some(at + Vec3::Y), master * own, 1.0, NEAR);
    }
}

fn listen(
    (land, party, shown, eye): (Res<Land>, Res<Party>, Res<Shown>, Res<Eye>),
    mut heard: MessageReader<Heard>,
    mut play: MessageWriter<Play>,
) {
    let island = &*land.0;
    let me = party.me;
    let body = |id: BodyId| shown.0.get(&id).copied().unwrap_or(eye.target);
    let player = |id: u8| body(id as BodyId);
    let ring = |k: u8| island.spot(RINGS[usize::from(k) % RINGS.len()]).at + Vec3::Y * 2.0;
    for Heard(e) in heard.read() {
        // Un bruit au loin pour les autres, un air de fête pour soi.
        let own = |id: u8, noise: Noise| if id == me { Play::new(noise) } else { Play::at(noise, player(id)).loud(0.55) };
        let p = match e {
            Event::Prank { player, .. } => own(*player, Noise::Prank),
            Event::Points { player, .. } if *player == me => Play::new(Noise::Points),
            Event::Notice(_) => Play::new(Noise::Notice).loud(0.7),
            Event::Splat { at, .. } => Play::at(Noise::Splat, Vec3::from(*at)),
            Event::Thud { at, force } => {
                Play::at(Noise::Thud, Vec3::from(*at)).loud((0.2 + force * 0.9).min(1.2)).speed(1.25 - force * 0.35)
            }
            Event::Splash { at, force } => {
                Play::at(Noise::Splash, Vec3::from(*at)).loud((0.3 + force * 0.7).min(1.2)).speed(1.2 - force * 0.25)
            }
            Event::Grab { player: id, item } => {
                if let Some(cry) = cry(*item) {
                    play.write(Play::at(cry, player(*id)).speed(1.1 * timbre(*item)));
                }
                Play::at(Noise::Grab, player(*id))
            }
            Event::Throw { player: id } => Play::at(Noise::Throw, player(*id)),
            Event::Eat { player: id, .. } => Play::at(Noise::Crunch, player(*id)),
            Event::Bell { .. } => Play::at(Noise::Bell, island.spot("cloche").at),
            Event::Bleat { id } => Play::at(Noise::Bleat, body(*id)).speed(0.92 + (*id % 7) as f32 * 0.03),
            Event::Honk { at, item } => {
                let at = Vec3::from(*at);
                match item {
                    Item::Popper => Play::at(Noise::Puff, at).speed(0.8),
                    // Trois notes.
                    Item::Flute => {
                        play.write(Play::at(Noise::PadGood, at).speed(1.5).after(0.22));
                        play.write(Play::at(Noise::PadGood, at).speed(1.26).after(0.44));
                        Play::at(Noise::PadGood, at).speed(1.122)
                    }
                    Item::MooBox => Play::at(Noise::Moo, at).speed(1.35),
                    Item::Wand => Play::at(Noise::Star, at),
                    Item::Disco => Play::at(Noise::Bell, at).loud(0.4).speed(1.9),
                    Item::BigButton => {
                        play.write(Play::at(Noise::Wish, at));
                        Play::at(Noise::Coins, at)
                    }
                    _ => match cry(*item) {
                        Some(cry) => Play::at(cry, at).speed(timbre(*item)),
                        None => continue,
                    },
                }
            }
            Event::Bag { player: id, .. } => Play::at(Noise::Bag, player(*id)),
            Event::Won { player: id, .. } => own(*id, Noise::Secret),
            Event::Toot { at, kart } => Play::at(FLAIRS[usize::from(*kart) % FLAIRS.len()].horn, Vec3::from(*at)),
            Event::Snore { at } => Play::at(Noise::Snore, Vec3::from(*at)),
            Event::Vworp { at } => Play::at(Noise::Vworp, Vec3::from(*at)),
            Event::Goal { at } => {
                play.write(Play::at(Noise::Whistle, Vec3::from(*at)));
                Play::at(Noise::Cheer, Vec3::from(*at)).after(0.25)
            }
            Event::Punch { at, hit, .. } => Play::at(if *hit { Noise::Punch } else { Noise::Miss }, Vec3::from(*at)),
            Event::Ko { id } => Play::at(Noise::Ko, body(*id)),
            Event::Shot { shot, from, .. } => match shot {
                Shot::Snow => Play::at(Noise::Throw, Vec3::from(*from)).loud(0.7).speed(1.25),
                Shot::Energy => Play::at(Noise::Beam, Vec3::from(*from)),
                Shot::Lure => Play::at(Noise::Cast, Vec3::from(*from)),
            },
            Event::Burst { shot: Shot::Lure, .. } => continue,
            Event::Burst { shot, at, .. } => Play::at(if *shot == Shot::Snow { Noise::Puff } else { Noise::Burst }, Vec3::from(*at)),
            Event::Secret { player, .. } => own(*player, Noise::Secret),
            Event::Read { .. } => Play::new(Noise::Open),
            Event::Star { .. } => Play::new(Noise::Star),
            Event::Block { k } => Play::at(Noise::Block, island.nth("bloc", *k).at),
            Event::Sign { .. } => Play::new(Noise::Sign),
            // Un mouton sonne plus clair que quelqu'un.
            Event::Bong { ring: k, flesh } => Play::at(Noise::Bong, ring(*k)).speed(if *flesh { 1.0 } else { 1.45 }),
            Event::Vortex { ring: k } if usize::from(*k) == nearest(eye.target) => {
                // Quatre notes, quand la gerbe se ravale. Un faux numéro n'y a pas droit.
                let ring_now = party.state.as_ref().map(|s| s.fixtures.ring);
                if !matches!(ring_now, Some(Ring::Dialing { to: Call::Wrong(_), .. } | Ring::Open { to: Call::Wrong(_), .. })) {
                    play.write(Play::at(Noise::Motif, ring(*k)).after(1.05));
                }
                Play::at(Noise::Vortex, ring(*k))
            }
            Event::Cross { at } => Play::at(Noise::Cross, Vec3::from(*at)),
            Event::Ufo { at } => Play::at(Noise::Ufo, Vec3::from(*at) + Vec3::Y * 8.0),
            Event::Dragon { on } => Play::new(Noise::Dragon).speed(if *on { 1.0 } else { 1.25 }).loud(if *on { 1.0 } else { 0.5 }),

            Event::Wish { .. } => Play::new(Noise::Wish),
            Event::Launch { player: id, .. } => Play::at(Noise::Whoosh, player(*id)),
            Event::Teleport { at, .. } => {
                let at = Vec3::from(*at);
                let pipe = [island.nth("secret", secret::PIPE as u8), island.spot("tuyauB")].iter().any(|s| s.at.distance(at) < 4.0);
                Play::at(if pipe { Noise::Pipe } else { Noise::Whoosh }, at)
            }
            Event::Chased { player, by, on: true } if *player == me => Play::at(Noise::Whistle, body(by.body())),
            Event::Caught { player: id, .. } => own(*id, Noise::Caught),
            Event::Cannon => Play::at(Noise::Cannon, island.spot("canon").at),
            Event::Sneeze { at } => Play::at(Noise::Sneeze, Vec3::from(*at)),
            Event::Knock { door, open } => {
                let at = island.nth("porte", *door).at + Vec3::Y;
                Play::at(if *open { Noise::Latch } else { Noise::Knock }, at)
            }
            Event::Rocket { at, .. } => {
                let at = Vec3::from(*at);
                play.write(Play::at(Noise::Boom, at + Vec3::Y * 26.0).after(1.35));
                Play::at(Noise::Rocket, at)
            }
            Event::Plop { at } => Play::at(Noise::Plop, Vec3::from(*at)),
            Event::Nibble { player } if *player == me => Play::new(Noise::Nibble),
            Event::Bite { player } => own(*player, Noise::Bite),
            Event::Hooked { .. } => Play::new(Noise::Zip),
            Event::Slap { at, .. } => Play::at(Noise::Slap, Vec3::from(*at)),
            Event::Catch { player, fish, .. } => {
                let rank = fish.kind().rank;
                if rank >= Rank::Rare {
                    play.write(own(*player, Noise::Secret).after(0.45));
                }
                own(*player, Noise::Catch).speed(if rank == Rank::Junk { 0.8 } else { 1.0 })
            }
            Event::Button { player, .. } => own(*player, Noise::Coin),
            Event::Checkpoint { player, k } if *player == me && *k as usize <= GATES.len() => {
                Play::new(if *k as usize == GATES.len() { Noise::FlashOver } else { Noise::Gate }).speed(1.0 + *k as f32 * 0.03)
            }
            Event::Pad { k, good } => {
                let at = game::pads(island)[*k as usize % 4];
                Play::at(if *good { Noise::PadGood } else { Noise::PadBad }, at).speed([1.0, 1.122, 1.26, 1.498][*k as usize % 4])
            }
            Event::Ask(_) => Play::new(Noise::Ask),
            Event::Told { right, .. } => Play::new(if *right { Noise::Right } else { Noise::Wrong }),
            Event::FlashOver { .. } if !world::beyond::away(eye.target) => Play::new(Noise::FlashOver),
            Event::Pet { at } => Play::at(Noise::Heart, Vec3::from(*at)),
            Event::Dig { at, find: Find::Stone, .. } => Play::at(Noise::Clang, Vec3::from(*at)),
            Event::Dig { player: id, at, find, .. } => {
                let at = Vec3::from(*at);
                match find {
                    Find::Chest | Find::Hoard => {
                        play.write(Play::at(Noise::Latch, at).after(0.45));
                        play.write(own(*id, Noise::Wish).after(0.6));
                    }
                    Find::Worm => {
                        play.write(Play::at(Noise::Plop, at).speed(1.5).after(0.12));
                    }
                    Find::Button => {
                        play.write(Play::at(Noise::Coin, at).after(0.12));
                    }
                    _ => {}
                }
                Play::at(Noise::Dig, at)
            }
            Event::Forage { player: id, .. } => Play::at(Noise::Crunch, player(*id)).loud(0.7).speed(1.15),
            Event::Sand { at, crushed, .. } => {
                let at = Vec3::from(*at);
                if *crushed {
                    play.write(Play::at(Noise::Land, at));
                }
                Play::at(Noise::Pat, at)
            }
            Event::Lap { player, best, .. } => own(*player, if *best { Noise::Star } else { Noise::Gate }),
            Event::Joined(_) => Play::new(Noise::Joined),
            Event::Left(_) => Play::new(Noise::Joined).speed(0.7),
            _ => continue,
        };
        // Deux fois le même bruit n'est jamais tout à fait le même bruit.
        let wobble = if p.at.is_some() && scale(p.noise) == NEAR { 0.94 + (party.now * 7.3).fract() as f32 * 0.12 } else { 1.0 };
        play.write(p.speed(p.speed * wobble));
    }
}

/// Ce que l'état de la partie change sans l'annoncer.
#[derive(Default, PartialEq, Clone, Copy)]
struct Was {
    flash: bool,
    red: bool,
    iris: [bool; 2],
    gate: bool,
    /// Secondes affichées à la fin d'un défi.
    left: i32,
    /// Secondes avant le prochain défi ; 0 quand rien ne s'annonce.
    soon: i32,
}

fn changes((party, land, eye): (Res<Party>, Res<Land>, Res<Eye>), mut was: Local<Option<Was>>, mut play: MessageWriter<Play>) {
    let Some(state) = party.state.as_ref() else {
        *was = None;
        return;
    };
    // De l'autre côté de la pierre noire, le défi se joue sans nous : pas de gong.
    let here = !world::beyond::away(eye.target);
    let flash = state.flash.as_ref().filter(|_| here);
    let left = flash.map_or(99, |f| (-party.since(f.until)).ceil() as i32);
    let is = Was {
        flash: flash.is_some(),
        red: flash.is_some_and(|f| f.red),
        iris: state.fixtures.iris,
        gate: state.fixtures.gate,
        left,
        soon: state.herald.filter(|_| here).map_or(0, |h| (-party.since(h.at)).ceil().max(0.0) as i32),
    };
    let Some(old) = was.replace(is).filter(|old| *old != is) else { return };
    if is.flash && !old.flash {
        play.write(Play::new(Noise::Flash));
    }
    // Un coup de gong à l'annonce, un tic par seconde, et trois bips pour finir.
    if is.soon > 0 && is.soon != old.soon {
        play.write(match is.soon {
            _ if old.soon == 0 => Play::new(Noise::Ask),
            1..=3 => Play::new(Noise::Countdown).speed(if is.soon == 1 { 1.5 } else { 1.0 }),
            _ => Play::new(Noise::Tick).speed(0.8),
        });
    }
    if is.flash && old.flash && is.red != old.red {
        play.write(if is.red { Play::new(Noise::Whistle) } else { Play::new(Noise::Gate) });
    }
    if is.flash && is.left < old.left && (1..=5).contains(&is.left) {
        play.write(Play::new(Noise::Countdown).speed(if is.left == 1 { 1.5 } else { 1.0 }));
    }
    for (k, name) in RINGS[..2].iter().enumerate() {
        if is.iris[k] != old.iris[k] {
            play.write(Play::at(if is.iris[k] { Noise::Iris } else { Noise::Unfold }, land.0.spot(name).at + Vec3::Y * 2.0));
        }
    }
    if is.gate != old.gate {
        let at = land.0.spot("portail").at;
        if at.distance(eye.target) < 60.0 {
            play.write(Play::at(Noise::Latch, at));
        }
    }
}

/// Un bouton appuyé, à la souris ou au clavier.
fn click(_: On<Activate>, mut play: MessageWriter<Play>) {
    play.write(Play::new(Noise::Click));
}

/// Un bouton visé, une page tournée.
fn buttons(
    (pick, menu, hud, party): (Res<Pick>, Res<Menu>, Res<Hud>, Res<Party>),
    all: Query<(), With<Order>>,
    mut was: Local<Option<(usize, Page, u8)>>,
    mut play: MessageWriter<Play>,
) {
    let sheet = hud.page();
    let is = (pick.0, menu.page, sheet);
    let Some(old) = was.replace(is).filter(|old| *old != is) else { return };
    if old.1 != is.1 || old.2 != is.2 {
        let close = if old.2 != is.2 { is.2 == 0 } else { is.1 == Page::Play && party.on() };
        play.write(Play::new(if close { Noise::Close } else { Noise::Open }));
    } else if !all.is_empty() {
        play.write(Play::new(Noise::Tick));
    }
}

/// Le cliquet du moulinet, d'autant plus aigu que le fil est tendu.
fn reel(time: Res<Time>, rod: Res<Rod>, mut next: Local<f32>, mut play: MessageWriter<Play>) {
    let now = time.elapsed_secs();
    let Some(fight) = rod.fight.as_ref().filter(|_| now > *next) else { return };
    if rod.pulling {
        *next = now + if fight.wild { 0.15 } else { 0.085 };
        play.write(Play::new(Noise::Reel).loud(0.7).speed(0.85 + fight.strain * 0.75));
    } else if fight.wild {
        // Il reprend du fil.
        *next = now + 0.05;
        play.write(Play::new(Noise::Reel).loud(0.4).speed(1.9));
    }
}

#[derive(Component)]
struct Modem;

/// Le temps de joindre un ami, un vieux modem chante.
fn modem(
    mut commands: Commands,
    (party, set, bank): (Res<Party>, Res<Settings>, Res<super::Bank>),
    all: Query<Entity, With<Modem>>,
    mut called: Local<bool>,
) {
    let calling = party.on() && !party.host && !party.ready();
    if calling
        && !*called
        && let Some(source) = bank.one(super::Key::Noise(Noise::Modem))
    {
        *called = true;
        commands.spawn((Modem, AudioPlayer(source.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain(set.sounds)))));
    }
    if !calling {
        *called = false;
        for e in &all {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Island;

    #[test]
    fn every_animal_has_a_cry() {
        for item in Item::ALL.iter().filter(|i| i.alive()) {
            assert!(cry(*item).is_some(), "{item:?}");
        }
    }

    #[test]
    fn places_that_make_noise_exist() {
        let island = Island::new();
        for name in ["cloche", "canon", "portail", "anneauA", "anneauB", "tuyauB", "bloc0", "porte0"] {
            assert!(island.spots.contains_key(name), "{name}");
        }
    }
}
