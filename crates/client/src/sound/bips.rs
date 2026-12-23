//! Les bruits et les airs des écrans : une puce de console, un modem, et neuf rengaines originales.
//! Rien n'est calculé tant que personne n'a allumé d'écran.

use std::collections::HashMap;
use std::sync::{Mutex, mpsc};

use arcade::{Bip, Song, Sound};
use bevy::audio::Volume;
use bevy::prelude::*;

use super::gain;
use super::music::{chord, chords, near, read};
use super::synth::{Clip, Wave, hold, hz, ping, swell};
use crate::hud::Hud;
use crate::pages::Sheet;
use crate::settings::Settings;

/// Un bruit d'écran à faire entendre.
#[derive(Message)]
pub struct Beep(pub Bip);

/// L'air que l'écran ouvert demande, s'il en demande un.
#[derive(Resource, Default)]
pub struct Jingle(pub Option<Song>);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Bip(Sound),
    Song(Song),
}

/// L'atelier : il ne s'ouvre qu'au premier écran allumé.
#[derive(Resource, Default)]
struct Shop {
    waits: Option<Mutex<mpsc::Receiver<(Key, Vec<u8>)>>>,
    ready: HashMap<Key, Handle<AudioSource>>,
}

#[derive(Component)]
struct Record(Song);

#[derive(Component)]
struct Blip;

pub fn plug(app: &mut App) {
    app.init_resource::<Shop>().init_resource::<Jingle>().add_message::<Beep>().add_systems(PostUpdate, (work, bips, songs).chain());
}

/// Un écran est ouvert : la musique de l'île se fait toute petite.
pub fn screened(hud: &Hud) -> bool {
    matches!(hud.sheet, Some(Sheet::Screen(_)))
}

fn work(hud: Res<Hud>, mut shop: ResMut<Shop>, mut sources: ResMut<Assets<AudioSource>>) {
    if shop.waits.is_none() {
        if !screened(&hud) {
            return;
        }
        let (send, waits) = mpsc::channel();
        shop.waits = Some(Mutex::new(waits));
        std::thread::spawn(move || {
            let bips = Sound::ALL.iter().map(|s| Key::Bip(*s));
            // Les bruits d'abord : on appuie sur un bouton bien avant d'écouter la musique.
            for key in bips.chain(Song::ALL.iter().map(|s| Key::Song(*s))) {
                let bytes = match key {
                    Key::Bip(s) => bip(s),
                    Key::Song(s) => song(s).wav(0.5),
                };
                if send.send((key, bytes)).is_err() {
                    return;
                }
            }
        });
    }
    let done: Vec<_> = shop.waits.iter().filter_map(|w| Some(w.lock().ok()?.try_iter().collect::<Vec<_>>())).flatten().collect();
    for (key, bytes) in done {
        shop.ready.insert(key, sources.add(AudioSource { bytes: bytes.into() }));
    }
}

fn bips(
    mut commands: Commands,
    time: Res<Time>,
    (shop, set, hud): (Res<Shop>, Res<Settings>, Res<Hud>),
    mut asked: MessageReader<Beep>,
    mut last: Local<HashMap<Sound, f32>>,
    all: Query<Entity, With<Blip>>,
) {
    if !screened(&hud) {
        // L'écran s'éteint, et le modem se tait avec lui.
        all.iter().for_each(|e| commands.entity(e).despawn());
        asked.clear();
        return;
    }
    let now = time.elapsed_secs();
    let mut room = 16usize.saturating_sub(all.iter().count());
    for Beep(b) in asked.read() {
        let again = last.get(&b.sound).is_some_and(|l| now - l < 0.03);
        let Some(source) = shop.ready.get(&Key::Bip(b.sound)).filter(|_| !again && room > 0 && set.sounds > 0) else { continue };
        last.insert(b.sound, now);
        room -= 1;
        let how = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain(set.sounds))).with_speed(b.speed.clamp(0.3, 3.0));
        commands.spawn((Blip, AudioPlayer(source.clone()), how));
    }
}

fn songs(
    mut commands: Commands,
    (shop, set, hud, jingle): (Res<Shop>, Res<Settings>, Res<Hud>, Res<Jingle>),
    mut all: Query<(Entity, &Record, Option<&mut AudioSink>)>,
) {
    let want = jingle.0.filter(|_| screened(&hud));
    let loud = Volume::Linear(gain(set.music) * 0.75);
    let mut playing = false;
    for (e, r, sink) in &mut all {
        if Some(r.0) != want {
            commands.entity(e).despawn();
            continue;
        }
        playing = true;
        if let Some(mut sink) = sink {
            sink.set_volume(loud);
        }
    }
    if let Some(s) = want
        && !playing
        && let Some(source) = shop.ready.get(&Key::Song(s))
    {
        commands.spawn((Record(s), AudioPlayer(source.clone()), PlaybackSettings::LOOP.with_volume(loud)));
    }
}

// ------------------------------------------------------------ les bruits

/// Des notes à la suite, sur une même onde.
fn notes(wave: Wave, each: f32, list: &[f32]) -> Clip {
    let mut c = Clip::new(each * list.len() as f32 + 0.12, 1);
    for (k, n) in list.iter().enumerate() {
        let n = *n;
        let last = k + 1 == list.len();
        c = c.tone(k as f32 * each, each * if last { 2.0 } else { 1.05 }, 0.5, wave, move |_| hz(n), if last { ping } else { hold });
    }
    c
}

/// Une hauteur qui glisse d'une note à l'autre.
fn slide(wave: Wave, seconds: f32, from: f32, to: f32) -> Clip {
    Clip::new(seconds, 1).tone(0.0, seconds, 0.5, wave, move |u| hz(from + (to - from) * u), ping)
}

/// Un souffle, d'une fréquence à l'autre.
fn puff(seconds: f32, from: f32, to: f32) -> Clip {
    Clip::new(seconds, 7).hiss(0.0, seconds, 0.8, move |u| (from + (to - from) * u, 0.9), ping)
}

fn bip(s: Sound) -> Vec<u8> {
    use Sound::*;
    use Wave::*;
    let (clip, peak) = match s {
        Coin => (notes(Square, 0.07, &[83.0, 88.0, 88.0]), 0.42),
        Tick => (notes(Square, 0.03, &[76.0]), 0.2),
        Pick => (notes(Square, 0.05, &[72.0, 79.0]), 0.35),
        Back => (notes(Square, 0.05, &[67.0, 60.0]), 0.3),
        Ready => (notes(Square, 0.09, &[60.0, 64.0, 67.0, 72.0]), 0.4),
        Over => (notes(Tri, 0.2, &[67.0, 64.0, 60.0, 55.0, 48.0]), 0.55),
        Record => (notes(Square, 0.09, &[67.0, 72.0, 76.0, 79.0, 76.0, 79.0, 84.0]), 0.42),
        Clear => (notes(Square, 0.08, &[72.0, 76.0, 79.0, 84.0, 79.0, 84.0]), 0.4),
        Life => (notes(Square, 0.07, &[76.0, 79.0, 88.0, 84.0, 86.0, 91.0]), 0.38),
        Letter => (notes(Tri, 0.04, &[84.0]), 0.3),

        Crumb => (slide(Tri, 0.06, 62.0, 74.0), 0.3),
        Feast => (notes(Square, 0.06, &[60.0, 67.0, 63.0, 70.0, 66.0, 73.0]), 0.36),
        Catch => (slide(Square, 0.28, 60.0, 90.0), 0.4),
        Lost => (
            slide(Square, 0.7, 76.0, 40.0).tone(0.0, 0.7, 0.25, Tri, |u| hz(76.0 - 36.0 * u) * (1.0 + 0.05 * (u * 90.0).sin()), ping),
            0.45,
        ),
        Fruit => (notes(Tri, 0.05, &[72.0, 76.0, 81.0, 88.0]), 0.45),

        Shot => (slide(Square, 0.13, 92.0, 62.0), 0.22),
        Boom => (puff(0.32, 1_800.0, 120.0).tone(0.0, 0.2, 0.6, Sine, |u| 130.0 - 90.0 * u, ping), 0.5),
        Cluck => (
            Clip::new(0.26, 3).tone(0.0, 0.07, 0.6, Reed, |u| 620.0 + 260.0 * u, ping).tone(
                0.09,
                0.15,
                0.8,
                Reed,
                |u| 760.0 + 420.0 * swell(u),
                swell,
            ),
            0.35,
        ),
        Splat => (puff(0.16, 900.0, 260.0).grains(0.0, 0.12, 0.5, 8, 0.03, (500.0, 1_400.0)), 0.4),
        Saucer => (Clip::new(0.5, 1).tone(0.0, 0.5, 0.5, Sine, |u| 780.0 + 220.0 * (u * 38.0).sin(), swell), 0.32),
        March => (Clip::new(0.12, 1).tone(0.0, 0.12, 0.8, Square, |u| 92.0 - 20.0 * u, ping), 0.4),
        Zap => (slide(Saw, 0.4, 88.0, 34.0).hiss(0.0, 0.4, 0.4, |u| (3_000.0 - 2_600.0 * u, 1.2), ping), 0.4),

        Bounce => (notes(Square, 0.035, &[69.0]), 0.28),
        Brick => (notes(Square, 0.03, &[79.0, 86.0]), 0.3),
        Stone => (Clip::new(0.12, 1).bell(0.0, 0.12, 0.6, 1_250.0, &[(1.0, 1.0, 0.5), (2.76, 0.5, 0.3)]), 0.3),
        Bonus => (notes(Square, 0.045, &[72.0, 79.0, 84.0, 88.0]), 0.36),
        Stick => (slide(Tri, 0.09, 50.0, 57.0), 0.4),

        Bleat => (
            Clip::new(0.42, 2).tone(0.0, 0.42, 0.8, Reed, |u| 420.0 * (1.0 + 0.035 * (u * 75.0).sin()) - 60.0 * u, |u| swell(u).powf(0.5)),
            0.32,
        ),
        Bell => (Clip::new(0.8, 1).bell(0.0, 0.8, 0.6, 880.0, &[(1.0, 1.0, 0.8), (2.4, 0.5, 0.5), (3.9, 0.3, 0.3)]), 0.4),
        Howl => (Clip::new(1.0, 1).tone(0.0, 1.0, 0.7, Reed, |u| 260.0 + 190.0 * swell(u.powf(0.6)), swell), 0.32),

        Engine => (Clip::new(0.13, 1).tone(0.0, 0.13, 0.6, Saw, |_| 62.0, hold).tone(0.0, 0.13, 0.4, Square, |_| 93.0, hold), 0.2),
        Skid => (Clip::new(0.3, 4).hiss(0.0, 0.3, 0.7, |u| (2_300.0 - 500.0 * u, 7.0), hold), 0.3),
        Crash => (puff(0.6, 2_600.0, 150.0).grains(0.0, 0.4, 0.8, 16, 0.05, (600.0, 3_200.0)).crush(2.0), 0.55),
        Gate => {
            (Clip::new(0.3, 2).hiss(0.0, 0.05, 0.9, |_| (900.0, 2.0), ping).tone(0.05, 0.22, 0.5, Tri, |u| 320.0 - 90.0 * u, ping), 0.4)
        }
        Beep => (notes(Square, 0.12, &[69.0]), 0.4),
        Go => (notes(Square, 0.28, &[81.0]), 0.42),

        Step => (puff(0.04, 700.0, 300.0), 0.2),
        Jump => (slide(Square, 0.2, 60.0, 79.0), 0.3),
        Smash => (puff(0.22, 1_500.0, 300.0).grains(0.0, 0.18, 0.7, 10, 0.03, (900.0, 2_600.0)), 0.45),
        Roll => (Clip::new(0.2, 4).hiss(0.0, 0.2, 0.7, |_| (180.0, 1.0), swell), 0.3),
        Climb => (notes(Tri, 0.035, &[64.0, 67.0]), 0.25),

        Hop => (slide(Square, 0.09, 64.0, 74.0), 0.28),
        Splash => (puff(0.5, 700.0, 2_600.0).grains(0.1, 0.4, 0.4, 14, 0.04, (900.0, 2_400.0)), 0.4),
        Honk => (Clip::new(0.34, 1).tone(0.0, 0.34, 0.6, Reed, |_| 311.0, hold).tone(0.0, 0.34, 0.6, Reed, |_| 392.0, hold), 0.36),

        // Une touche de Minitel : un clac de plastique mou, et son bip.
        Key => (Clip::new(0.07, 5).hiss(0.0, 0.02, 0.9, |_| (2_400.0, 1.4), ping).tone(0.006, 0.05, 0.4, Sine, |_| 1_300.0, ping), 0.3),
        Carrier => (carrier(), 0.4),
        Hangup => (notes(Sine, 0.16, &[69.0, 69.0]), 0.35),
        Modem => (modem(), 0.42),
        Disk => (Clip::new(0.05, 6).grains(0.0, 0.03, 0.8, 4, 0.01, (1_200.0, 3_800.0)), 0.1),
        Good => (notes(Square, 0.08, &[76.0, 83.0]), 0.36),
        Bad => (notes(Square, 0.13, &[50.0, 44.0]), 0.36),
        Mail => (notes(Sine, 0.12, &[84.0, 88.0, 91.0]), 0.45),

        // Le plastique qui frotte, puis qui claque.
        Turn => (Clip::new(0.16, 8).hiss(0.0, 0.16, 0.7, |u| (1_100.0 + 900.0 * u, 1.6), swell), 0.2),
        Snap => {
            (Clip::new(0.07, 9).hiss(0.0, 0.03, 0.9, |_| (2_900.0, 2.2), ping).tone(0.0, 0.05, 0.7, Tri, |u| 420.0 - 160.0 * u, ping), 0.42)
        }
        Fanfare => (fanfare(), 0.6),
        Mix => (Clip::new(0.5, 3).grains(0.0, 0.45, 0.9, 12, 0.03, (1_600.0, 3_200.0)), 0.35),
    };
    clip.wav(peak)
}

/// On décroche, on compose, et la porteuse siffle.
fn carrier() -> Clip {
    let mut c = Clip::new(2.6, 11).tone(0.0, 0.35, 0.4, Wave::Sine, |_| 440.0, hold);
    let pairs = [(697.0, 1_477.0), (852.0, 1_209.0), (770.0, 1_336.0), (697.0, 1_336.0)];
    for (k, (a, b)) in pairs.into_iter().enumerate() {
        let at = 0.42 + k as f32 * 0.13;
        c = c.tone(at, 0.08, 0.35, Wave::Sine, move |_| a, hold).tone(at, 0.08, 0.35, Wave::Sine, move |_| b, hold);
    }
    c.tone(1.2, 1.3, 0.3, Wave::Sine, |_| 1_300.0, hold)
        .tone(1.7, 0.8, 0.3, Wave::Sine, |u| 390.0 + 60.0 * (u * 60.0).sin().signum(), hold)
        .hiss(1.7, 0.8, 0.25, |_| (1_900.0, 1.0), swell)
}

/// Cinq secondes d'un modem à 56 000 bauds : les négociations, puis l'entente.
fn modem() -> Clip {
    let mut c = Clip::new(5.0, 12).tone(0.0, 0.5, 0.35, Wave::Sine, |_| 440.0, hold);
    for k in 0..10 {
        let f = [697.0, 770.0, 852.0, 941.0][k * 7 % 4];
        let g = [1_209.0, 1_336.0, 1_477.0][k * 5 % 3];
        let at = 0.55 + k as f32 * 0.085;
        c = c.tone(at, 0.055, 0.3, Wave::Sine, move |_| f, hold).tone(at, 0.055, 0.3, Wave::Sine, move |_| g, hold);
    }
    c.tone(1.6, 0.7, 0.4, Wave::Sine, |_| 2_100.0, hold)
        .tone(2.3, 0.45, 0.35, Wave::Square, |u| if (u * 26.0) as i32 % 2 == 0 { 980.0 } else { 1_180.0 }, hold)
        .tone(2.75, 0.4, 0.35, Wave::Square, |u| if (u * 34.0) as i32 % 3 == 0 { 1_650.0 } else { 1_850.0 }, hold)
        .tone(3.15, 0.25, 0.4, Wave::Sine, |u| 500.0 + 1_900.0 * u, hold)
        .hiss(3.35, 1.6, 0.9, |u| (1_300.0 + 700.0 * (u * 21.0).sin().signum(), 0.7), hold)
        .tone(3.35, 1.6, 0.16, Wave::Saw, |u| 600.0 + 240.0 * (u * 47.0).sin(), hold)
}

fn fanfare() -> Clip {
    let mut c = Clip::new(2.2, 13);
    let tune = [(0.0, 67.0, 0.16), (0.16, 72.0, 0.16), (0.32, 76.0, 0.16), (0.48, 79.0, 0.34), (0.82, 76.0, 0.16), (0.98, 84.0, 1.1)];
    for (at, n, long) in tune {
        for (off, amp) in [(0.0, 0.5), (-5.0, 0.3), (-12.0, 0.3)] {
            c = c.tone(at, long, amp, Wave::Reed, move |_| hz(n + off), hold);
        }
    }
    c.grains(0.98, 1.0, 0.25, 30, 0.05, (3_000.0, 7_000.0))
}

// ------------------------------------------------------------ les airs

/// Huit mesures, jouées deux fois. Une mesure compte huit croches.
struct Air {
    bpm: f32,
    lead: &'static str,
    /// Un accord par mesure ; une virgule la coupe en deux.
    chords: &'static str,
    /// Croche par croche : `r` la basse, `o` son octave, `5` sa quinte.
    bass: &'static str,
    /// Grosse caisse, caisse claire, charleston.
    drums: &'static str,
}

const BARS: usize = 8;

fn air(s: Song) -> Air {
    let (bpm, lead, chords, bass, drums) = match s {
        Song::Attract => (
            138.0,
            "E5 G5 C6:2 B5 G5 E5:2 | A5 C6 E6:2 D6 C6 A5:2 | F5 A5 C6:2 A5 F5 C6:2 | B5 D6 G5:2 A5 B5 D6:2 |
             E6:2 D6 C6 G5:2 E5:2 | A5 B5 C6 E6 A5:2 r A5 | F5 A5 C6 F6 D6 B5 G5 D6 | C6:3 G5 C6:2 r:2",
            "C Am F G C Am F,G C",
            "r.o.r.o5",
            "k.h.s.hh",
        ),
        Song::Maze => (
            126.0,
            "A4 r C5 r E5 D#5 E5 r | G#4 r B4 r E5 D#5 E5 r | A4 C5 E5 A5 G#5 E5 C5 A4 | B4 D5 G#5 B5 A5 G#5 E5:2 |
             F5 r D5 r A5 G#5 A5 r | E5 r C5 r A5 G#5 A5 r | G#5 B5 D6 B5 G#5 E5 D5 B4 | A4:2 E5 C5 A4:2 r:2",
            "Am E Am E Dm Am E Am",
            "r...5...",
            "k..hs..h",
        ),
        Song::Hens => (
            150.0,
            "D5 D5 F5 A5 D6:2 A5:2 | D5 D5 F5 A5 C6 A5 F5:2 | Bb4 D5 F5 Bb5 A5 F5 D5:2 | C5 E5 G5 C6 Bb5 G5 E5:2 |
             F5 F5 A5 D6 F6:2 D6:2 | G5 Bb5 D6 G6 F6 D6 Bb5:2 | A5 C#6 E6 A6 G6 E6 C#6:2 | D6:2 A5 F5 D5:2 r:2",
            "Dm Dm Bb C Dm Gm A Dm",
            "rrorrror",
            "k.sskkss",
        ),
        Song::Bricks => (
            132.0,
            "G5 B5 D6 B5 G5 D5 G5:2 | E5 G5 B5 G5 E5 B4 E5:2 | C5 E5 G5 C6 B5 G5 E5 G5 | A5 F#5 D5 F#5 A5 C6 B5 A5 |
             B5:2 D6 G6 F#6 D6 B5:2 | E6:2 B5 G5 E5 G5 B5:2 | C6 A5 E5 A5 F#5 A5 D6 C6 | B5 G5 D5 B4 G4:2 r:2",
            "G Em C D G Em Am,D G",
            "r.5.o.5.",
            "k.hhs.hh",
        ),
        Song::Herd => (
            112.0,
            "C5 F5:2 G5 A5:2 F5:2 | G5 E5:2 C5 E5:2 G5:2 | A5 F5:2 D5 F5:2 A5:2 | Bb5 A5:2 G5 F5:2 D5:2 |
             C5 F5:2 A5 C6:2 A5:2 | Bb5 G5:2 E5 G5:2 C6:2 | D6 Bb5 F5 Bb5 C6 G5 E5 G5 | F5:3 A5 F5:2 r:2",
            "F C Dm Bb F C Bb,C F",
            "r..5o..5",
            "k..hs..h",
        ),
        Song::Rally => (
            164.0,
            "E5 E5 G5 E5 B5 E5 A5 G5 | E5 E5 G5 E5 D6 B5 A5 G5 | C5 E5 G5 C6 B5 G5 E5 G5 | D5 F#5 A5 D6 C6 A5 F#5 A5 |
             B5:3 E6 D6:2 B5:2 | G5:3 B5 D6:2 G6:2 | E6 C6 G5 C6 D6 A5 F#5 D6 | E6:2 B5 G5 E5:2 r:2",
            "Em Em C D Em G C,D Em",
            "rrrrrror",
            "khshkksh",
        ),
        Song::Mill => (
            128.0,
            "D5 r F#5 r A5 F#5 D5:2 | G5 r B5 r D6 B5 G5:2 | E5 r G5 r C6 G5 E5:2 | F#5 A5 D6 A5 F#5 A5 D5:2 |
             B4 D5 F#5 B5 A5 F#5 D5 F#5 | G5 B5 D6 G6 F#6 D6 B5:2 | E5 A5 C#6 E6 D6 C#6 A5 C#6 | D6:2 A5 F#5 D5:2 r:2",
            "D G C D Bm G A D",
            "r.o.5.o.",
            "k.h.s.h.",
        ),
        Song::Hedgehog => (
            120.0,
            "E5:3 A5 r:2 C6 B5 | A5:3 F5 r:2 D5 F5 | D5:3 G5 r:2 B5 A5 | G5:3 E5 r:2 C5 E5 |
             F5 A5 C6:2 A5 F5 C5:2 | D5 F5 A5:2 F5 D5 A4:2 | E5 G#5 B5:2 D6 B5 G#5:2 | A5:3 E5 A4:2 r:2",
            "Am Dm G C F Dm E Am",
            "r..r5..5",
            "k.hks.hk",
        ),
        Song::Midi => (
            112.0,
            "A5:2 G5 F5 C6:3 r | A5:2 G5 F5 D5:3 r | Bb5:2 A5 G5 D6:3 r | C6:2 Bb5 G5 E5:3 r |
             F5 A5 C6 F6 E6:2 C6:2 | D6 C6 A5 F5 D5:2 F5:2 | G5 Bb5 D6 Bb5 C6 G5 E5 C5 | F5:4 r:4",
            "F Dm Gm C F Dm Gm,C F",
            "r...5...",
            "k.h.s.h.",
        ),
    };
    Air { bpm, lead, chords, bass, drums }
}

fn song(s: Song) -> Clip {
    let a = air(s);
    let eighth = 30.0 / a.bpm;
    let bars = BARS as f32 * 8.0;
    let mut c = Clip::new(eighth * bars * 2.0, 21);
    let (lead, steps) = (read(a.lead), chords(a.chords));
    let old = s == Song::Midi;
    for turn in 0..2 {
        let from = turn as f32 * bars;
        for (at, long, note) in &lead {
            // Au second tour, l'air descend d'une octave et change de voix.
            let n = note - 12.0 * turn as f32;
            let wave = if old || turn == 1 { Wave::Tri } else { Wave::Square };
            let amp = if wave == Wave::Tri { 0.62 } else { 0.34 };
            let t = (from + at) * eighth;
            c = c.tone(
                t,
                long * eighth * 0.92,
                amp,
                wave,
                move |u| hz(n) * (1.0 + 0.004 * (u * 34.0).sin()),
                |u| hold(u) * (1.0 - 0.45 * u),
            );
            // Un écho, comme dans une salle de jeux trop vide.
            c = c.tone(t + eighth * 1.5, long * eighth * 0.7, amp * 0.22, wave, move |_| hz(n), ping);
        }
        for bar in 0..BARS {
            for k in 0..8 {
                let (root, kind) = chord(steps[bar][k / 4]);
                let t = (from + (bar * 8 + k) as f32) * eighth;
                let low = near(root, 36.0);
                let bass = match a.bass.as_bytes()[k] {
                    b'r' => Some(low),
                    b'o' => Some(low + 12.0),
                    b'5' => Some(low + 7.0),
                    _ => None,
                };
                if let Some(n) = bass {
                    c = c.tone(t, eighth * 0.95, 0.6, Wave::Tri, move |_| hz(n), |u| hold(u) * (1.0 - 0.3 * u));
                }
                // L'arpège des vieilles puces : trois notes trop vite pour ne pas faire un accord.
                if k % 2 == 1 || turn == 1 {
                    let up = near(root, 60.0);
                    let tones = [up + kind[0], up + kind[1], up + kind[kind.len().min(3) - 1]];
                    let speed = if turn == 1 { 6.0 } else { 3.0 };
                    c = c.tone(t, eighth * 0.8, 0.13, Wave::Square, move |u| hz(tones[(u * speed) as usize % 3]), ping);
                }
                c = match a.drums.as_bytes()[k] {
                    b'k' => c.tone(t, 0.11, 0.8, Wave::Sine, |u| 150.0 - 105.0 * u, ping),
                    b's' => c.hiss(t, 0.11, 0.42, |_| (1_700.0, 0.8), ping),
                    b'h' => c.hiss(t, 0.035, 0.2, |_| (7_500.0, 1.2), ping),
                    _ => c,
                };
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_song_is_eight_bars_long() {
        for s in Song::ALL {
            let a = air(*s);
            let bars: Vec<&str> = a.lead.split('|').collect();
            assert_eq!(bars.len(), BARS, "{s:?}");
            for (k, bar) in bars.iter().enumerate() {
                let long: f32 = bar.split_whitespace().map(|w| w.split_once(':').map_or(1.0, |(_, n)| n.parse().unwrap())).sum();
                assert_eq!(long, 8.0, "{s:?}, mesure {}", k + 1);
            }
            let all = chords(a.chords);
            assert_eq!(all.len(), BARS, "{s:?}");
            all.iter().flatten().for_each(|c| assert!(!chord(c).1.is_empty()));
            assert_eq!((a.bass.len(), a.drums.len()), (8, 8), "{s:?}");
        }
    }

    /// Aucun bruit n'est muet, ni n'éclate ; aucun ne traîne.
    #[test]
    fn every_beep_is_heard() {
        for s in Sound::ALL {
            let bytes = bip(*s);
            let loud = bytes[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap();
            assert!(loud > 2_000, "{s:?} est muet");
            assert!(bytes.len() < 44 + 5 * 88_300, "{s:?} traîne");
        }
        let c = song(Song::Rally);
        assert!(c.data.iter().all(|v| v.is_finite()));
    }
}
