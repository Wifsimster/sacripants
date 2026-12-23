//! L'autoradio : une vraie station captée en direct, une cassette, ou le morceau de quelqu'un, entendus de là où il se trouve.
//!
//! La partie ne connaît que le numéro du programme. Chaque joueur se branche lui-même, et seulement s'il est assez près.

use std::num::NonZero;
use std::time::Duration;

use bevy::audio::{AddAudioSource, ChannelCount, Decodable, PlaybackMode, SampleRate, Source, SpatialScale, Volume};
use bevy::prelude::*;
use game::radio::{FAR, OWN};
use game::{BodyId, CASSETTES, Event, Item, PlayerId, STATIONS};
use net::{Radio, Tap};
use world::noise::smooth;

use super::bips::Jingle;
use super::groove::Groove;
use super::{Bank, Key, Noise, Play, Tune, gain};
use crate::cast::Shown;
use crate::eye::Eye;
use crate::look::specks::{Sort, Speck, Specks};
use crate::menu::Menu;
use crate::party::{Heard, Party};
use crate::script::Script;
use crate::settings::Settings;
use crate::voice::Talk;

/// Ce que l'orchestre enregistre sur chaque cassette de `game::CASSETTES`.
const TAPES: [Tune; CASSETTES.len()] = [Tune::Neon, Tune::Bits, Tune::Slow, Tune::Day, Tune::Evening, Tune::Party];

/// On se branche en approchant, on raccroche en s'éloignant ; entre les deux, rien ne change.
const COMING: f32 = 48.0;
const LEAVING: f32 = FAR;
/// Il porte plus loin qu'un bruit ordinaire.
const REACH: f32 = 0.075;
/// Secondes avant de rappeler une station qui ne répond plus.
const RETRY: f32 = 45.0;

pub fn plug(app: &mut App) {
    app.init_resource::<Boombox>().add_audio_source::<Air>().add_audio_source::<Groove>().add_systems(Update, (tune, notes).chain());
}

/// Le direct, tel que la carte son le boit.
#[derive(Asset, TypePath, Clone)]
struct Air {
    tap: Tap,
    rate: SampleRate,
}

impl Iterator for Air {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        self.tap.next()
    }
}

impl Source for Air {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::MIN
    }
    fn sample_rate(&self) -> SampleRate {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for Air {
    type Decoder = Air;
    fn decoder(&self) -> Air {
        self.clone()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Heads {
    Live(SampleRate),
    Tape(Tune),
    /// Le morceau que passe cette personne.
    Own(PlayerId),
}

#[derive(Resource, Default)]
pub struct Boombox {
    /// Le programme que l'on suit ; 0 : éteint, ou trop loin.
    on: u8,
    at: Vec3,
    radio: Option<Radio>,
    /// La station ne répond pas : une cassette la remplace, et l'on rappellera à cet instant.
    again: Option<f32>,
    heard: Option<Heads>,
    /// Ce qu'il couvre de l'orchestre, de 0 à 1.
    pub over: f32,
}

#[derive(Component)]
struct Speaker;

/// Le programme, et l'endroit d'où il sort : là où il est posé, ou dans les bras de quelqu'un. Entre les deux, le temps
/// d'une image, il n'est affiché nulle part.
fn boombox(party: &Party, shown: &Shown) -> Option<(u8, Option<Vec3>)> {
    let state = party.state.as_ref()?;
    let radio = state.props.iter().find(|p| p.item == Item::Boombox)?;
    let at = match state.holder(radio.id) {
        Some(who) => shown.0.get(&(who as BodyId)).map(|at| *at + Vec3::Y),
        None => shown.0.get(&radio.id).copied(),
    };
    Some((state.fixtures.radio, at))
}

fn tune(
    mut commands: Commands,
    time: Res<Time>,
    (party, shown, eye): (Res<Party>, Res<Shown>, Res<Eye>),
    (set, menu, bank, jingle, talk, script): (Res<Settings>, Res<Menu>, Res<Bank>, Res<Jingle>, Res<Talk>, Option<Res<Script>>),
    (mut me, mut airs, mut grooves): (ResMut<Boombox>, ResMut<Assets<Air>>, ResMut<Assets<Groove>>),
    mut speakers: Query<(Entity, &mut Transform, Option<&mut SpatialAudioSink>), With<Speaker>>,
    (mut play, mut say): (MessageWriter<Play>, MessageWriter<Heard>),
) {
    let me = &mut *me;
    let now = time.elapsed_secs();
    let (program, at) = boombox(&party, &shown).unwrap_or((0, None));
    me.at = at.unwrap_or(me.at);
    let at = me.at;
    let far = at.distance(eye.target);
    let near = far < if me.on == 0 { COMING } else { LEAVING };
    let who = party.state.as_ref().and_then(|s| s.fixtures.deck.as_ref()).map(|d| d.who);
    // La sourdine vaut pour ce que l'on dit comme pour ce que l'on passe. Coupé, rien n'est décodé.
    let hushed = who.is_some_and(|who| talk.mutes(&party, who));
    let on = if near && set.music > 0 && !menu.photo && !hushed { program } else { 0 };
    let station = (on as usize).checked_sub(1).and_then(|k| STATIONS.get(k));
    if on != me.on {
        // Lâcher l'ancienne station suffit à la couper.
        *me = Boombox { on, at, over: me.over, radio: station.map(|s| Radio::listen(s.url)), ..default() };
        if let Some(s) = station {
            info!("radio : {}", s.name);
        }
        if on > 0 {
            play.write(Play::at(if station.is_some() { Noise::Tuner } else { Noise::Latch }, at));
        }
    }
    if me.radio.as_ref().is_some_and(Radio::lost) {
        if me.again.is_none() {
            say.write(Heard(Event::Notice("La radio ne capte plus rien. Quelqu'un glisse une cassette.".into())));
        }
        (me.radio, me.again) = (None, Some(now + RETRY));
    }
    if let Some(s) = station.filter(|_| me.radio.is_none() && me.again.is_some_and(|t| now > t)) {
        me.radio = Some(Radio::listen(s.url));
    }
    let heard = match (station, &me.radio) {
        _ if on == 0 => None,
        _ if on == OWN => who.map(Heads::Own),
        (None, _) => TAPES.get(on as usize - 1 - STATIONS.len()).map(|t| Heads::Tape(*t)),
        (_, None) => Some(Heads::Tape(TAPES[(on as usize - 1) % TAPES.len()])),
        // Une cassette de secours joue jusqu'à ce que la station soit prête.
        (_, Some(r)) if !matches!(me.heard, Some(Heads::Live(_))) => r.ready().and_then(NonZero::new).map(Heads::Live).or(me.heard),
        _ => me.heard,
    };
    // La borne a son propre air : à côté, l'autoradio se fait discret.
    let loud = Volume::Linear(gain(set.music) * if jingle.0.is_some() { 0.15 } else { 1.0 });
    // Rien à jouer, et pourtant ça joue : c'était une cassette, qui tournerait en rond toute seule.
    if heard != me.heard || heard.is_none() && !speakers.is_empty() {
        let how = PlaybackSettings::LOOP.with_volume(loud).with_spatial(true).with_spatial_scale(SpatialScale::new(REACH));
        let place = Transform::from_translation(at);
        let ready = match (heard, &me.radio) {
            (Some(Heads::Tape(t)), _) => {
                let tape = bank.one(Key::Tune(t)).cloned();
                tape.map(|tape| commands.spawn((Speaker, AudioPlayer(tape), how, place))).is_some()
            }
            // Un direct ne revient jamais au début.
            (Some(Heads::Live(rate)), Some(r)) => {
                let how = PlaybackSettings { mode: PlaybackMode::Once, ..how };
                commands.spawn((Speaker, AudioPlayer(airs.add(Air { tap: r.tap(), rate })), how, place));
                true
            }
            (Some(Heads::Own(who)), _) => {
                let how = PlaybackSettings { mode: PlaybackMode::Once, ..how };
                let groove = party.tunes().map(|tunes| Groove { tunes, who, probe: script.is_some() });
                groove.map(|g| commands.spawn((Speaker, AudioPlayer(grooves.add(g)), how, place))).is_some()
            }
            _ => true,
        };
        // Les cassettes sortent de l'atelier peu après le lancement : on repassera.
        if ready {
            debug!("autoradio : {heard:?}");
            for (e, ..) in &speakers {
                commands.entity(e).despawn();
            }
            me.heard = heard;
        }
    } else {
        for (_, mut place, sink) in &mut speakers {
            place.translation = at;
            if let Some(mut sink) = sink {
                sink.set_volume(loud);
            }
        }
    }
    let over = if on > 0 { 1.0 - smooth(18.0, 44.0, far) } else { 0.0 };
    me.over += (over - me.over) * (1.0 - (-2.5 * time.delta_secs()).exp());
}

/// Des notes s'en échappent tant qu'il joue.
fn notes(time: Res<Time>, (party, shown, eye): (Res<Party>, Res<Shown>, Res<Eye>), specks: Option<ResMut<Specks>>, mut next: Local<f32>) {
    let now = time.elapsed_secs();
    let Some((1.., Some(at))) = boombox(&party, &shown) else { return };
    if now < *next || at.distance(eye.target) > 60.0 {
        return;
    }
    let Some(mut specks) = specks else { return };
    *next = now + 0.34;
    let side = specks.dice.range(-1.0, 1.0);
    let color = *specks.dice.pick(&[0xf0483e, 0xffc83a, 0x3fb8e8, 0x6cc84a, 0xff7ab8, 0xa56cf0]);
    let mut s = Speck::new(Sort::Note, at + vec3(side * 0.3, 0.45, 0.0), 0.17, 1.7, color);
    s.vel = vec3(side * 0.55, 1.0, specks.dice.range(-0.5, 0.5));
    (s.drag, s.grow, s.angle, s.spin) = (0.4, 0.05, side * 0.35, -side * 0.5);
    specks.add(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_programme_has_something_to_play() {
        for k in 1..=(STATIONS.len() + CASSETTES.len()) {
            assert!(k <= STATIONS.len() || TAPES.get(k - 1 - STATIONS.len()).is_some(), "{k}");
            assert!(game::program(k as u8).is_some(), "{k}");
        }
        assert!(TAPES.iter().enumerate().all(|(k, t)| !TAPES[..k].contains(t)));
    }
}
