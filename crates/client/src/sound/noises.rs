//! Les bruitages, un par un.

use std::f32::consts::{PI, TAU};

use super::choir;
use super::synth::{Clip, Wave, hold, hz, ping, swell};
use crate::eggs::ring::blades;
use Wave::*;

macro_rules! noises {
    ($($name:ident),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Noise { $($name),+ }
        impl Noise {
            pub const ALL: &'static [Noise] = &[$(Noise::$name),+];
        }
    };
}

noises! {
    // Les pieds.
    Grass, Stone, Wood, Snow, Sand, Wet, Jump, Land, Boing,
    // Les mains.
    Punch, Miss, Ko, Grab, Throw, Splat, Thud, Splash, Crunch, Puff, Whoosh, Knock, Dig, Clang, Pat,
    // La canne à pêche.
    Cast, Plop, Nibble, Bite, Zip, Reel, Snap, Slap, Catch,
    // Les bêtes et les gens.
    Bleat, Honk, Cluck, Moo, Meow, Quack, Snore, Sneeze, Whistle, Caught, Cheer,
    // Les objets.
    Bell, Horn, Cowbell, Cannon, Rocket, Boom, Swing, Latch, Tuner, Dring, Crash, Ratchet, Boost,
    // Les klaxons, puis les moteurs, dans l'ordre des bolides.
    Toot, Spores, Roar, Buzz, Squeak, Fathom, Cackle, Siren,
    Putter, Puffer, Rumble, Drone, Bubbles, Outboard, Rattle, Thruster,
    // Le casino et la besace.
    Chip, Ball, Coins, Stop, Lever, Bag,
    // L'interface.
    Tick, Click, Open, Close, Coin, Points, Prank, Secret, Ask, Right, Wrong, Notice, Flash, FlashOver, Joined, Gate, Countdown,
    // Les clins d'œil.
    Star, Block, Sign, Vworp, Pipe, Ufo, Dragon, Jaws, Wish, Beam, Burst, PadGood, PadBad, Heart, Modem,
    // L'anneau, du premier chevron à ce qui sort des faux numéros.
    Clunk, Rise, Splutter, Vortex, Motif, Cross, Tunnel, Iris, Unfold, Bong, Rap, Phone, Busy, Storm, Stomp, Blip,
    // La cérémonie.
    Drumroll, Third, Second, First,
    // Ce qui tourne en boucle.
    Sea, Wind, Crickets, Fire, Ring, Track, Sled, Glow, Skid,
    // Des oiseaux, de temps en temps.
    BirdA, BirdB, BirdC, Gull, Owl,
    // Les chats.
    Chirp, Hiss, Yawn, Kibble, Purr,
    // Le large : ce que le requin avale, rend et traîne, et la bouée qui en parle.
    Belch, Clock, Barrel, Swell, Fizzle, Nails, Ding, Dong,
    // La pierre noire et ce qu'il y a derrière. Les deux premiers tournent en boucle.
    Choir, Later, Dawn, Trip, Swallow, Flap, Unplug, Verse1, Verse2, Verse3, Verse4, Hinge, Tok, Pop,
}

/// Les quatre notes de l'anneau, en demi-tons au-dessus de la première.
pub const MOTIF: [f32; 4] = [0.0, 3.0, 10.0, 8.0];

impl Noise {
    /// Boucles : elles jouent sans fin, on ne règle que leur force.
    pub const LOOPS: [Noise; 12] = [
        Noise::Sea,
        Noise::Wind,
        Noise::Crickets,
        Noise::Fire,
        Noise::Ring,
        Noise::Track,
        Noise::Sled,
        Noise::Glow,
        Noise::Skid,
        Noise::Purr,
        Noise::Choir,
        Noise::Later,
    ];

    /// Ce bruit, en une ou plusieurs prises.
    pub fn takes(self) -> Vec<Vec<u8>> {
        match super::takes::recorded(self) {
            [] => vec![self.make()],
            real => real.iter().map(|b| b.to_vec()).collect(),
        }
    }

    fn make(self) -> Vec<u8> {
        let seed = self as u32 * 7 + 1;
        let c = |seconds: f32| Clip::new(seconds, seed);
        let flat = |f: f32| move |_: f32| f;
        // Glisse d'une fréquence à l'autre.
        let slide = |a: f32, b: f32| move |u: f32| a * (b / a).powf(u);
        let glock: &[(f32, f32, f32)] = &[(1.0, 1.0, 1.0), (2.76, 0.4, 0.35), (5.4, 0.2, 0.15)];
        match self {
            // Ceux-là sont enregistrés : voir `takes.rs`.
            Noise::Grass | Noise::Stone | Noise::Wood | Noise::Snow | Noise::Sand | Noise::Wet | Noise::Jump | Noise::Land => vec![],
            Noise::Dig | Noise::Clang | Noise::Pat | Noise::Sea | Noise::Dring | Noise::Crash | Noise::Ratchet => vec![],
            Noise::Chip | Noise::Ball | Noise::Coins | Noise::Stop | Noise::Lever | Noise::Bag => vec![],
            Noise::Meow | Noise::Chirp | Noise::Hiss | Noise::Yawn | Noise::Purr => vec![],
            // Et ceux-là chantent : voir `choir.rs`.
            Noise::Choir | Noise::Later | Noise::Dawn | Noise::Trip | Noise::Swallow | Noise::Flap | Noise::Unplug => {
                choir::make(self, seed)
            }
            Noise::Verse1 | Noise::Verse2 | Noise::Verse3 | Noise::Verse4 | Noise::Hinge | Noise::Tok | Noise::Pop => {
                choir::make(self, seed)
            }
            Noise::Boing => c(0.5)
                .tone(0.0, 0.48, 1.0, Tri, |u| 190.0 * (1.0 + 0.9 * u) * (1.0 + 0.16 * (u * 60.0).sin() * (1.0 - u)), |u| (1.0 - u).powi(2))
                .wav(0.45),

            // Entre deux stations : du souffle, et un sifflement qui cherche.
            Noise::Tuner => c(1.6)
                .hiss(0.0, 1.55, 0.5, |u| (1700.0 + 900.0 * (u * 9.0).sin(), 0.9), |u| (0.6 + 0.4 * (u * 41.0).sin().abs()) * hold(u))
                .tone(0.1, 0.7, 0.16, Sine, |u| 2300.0 - 1700.0 * (u * PI).sin(), swell)
                .tone(0.85, 0.6, 0.12, Sine, |u| 500.0 + 1500.0 * u * u, swell)
                .wav(0.2),
            Noise::Punch => c(0.26)
                .hiss(0.0, 0.05, 1.0, |_| (1500.0, 0.8), ping)
                .tone(0.0, 0.2, 1.3, Sine, slide(230.0, 52.0), ping)
                .hiss(0.01, 0.13, 0.7, |_| (420.0, 0.9), ping)
                .crush(1.7)
                .wav(0.7),
            Noise::Miss => c(0.18).hiss(0.0, 0.17, 1.0, |u| (700.0 + 1600.0 * u, 1.8), swell).wav(0.22),
            Noise::Ko => c(1.7)
                .hiss(0.0, 0.07, 1.0, |_| (1200.0, 0.8), ping)
                .tone(0.0, 0.25, 1.2, Sine, slide(240.0, 45.0), ping)
                .tone(0.18, 0.75, 0.5, Sine, |u| 1500.0 * (0.22_f32).powf(u) * (1.0 + 0.02 * (u * 70.0).sin()), |u| 1.0 - u)
                .bell(1.0, 0.7, 0.5, 1180.0, glock)
                .bell(1.13, 0.5, 0.35, 1570.0, glock)
                .wav(0.6),
            Noise::Grab => c(0.12).tone(0.0, 0.1, 1.0, Sine, slide(330.0, 880.0), |u| (1.0 - u).powi(2)).wav(0.35),
            Noise::Throw => c(0.32)
                .hiss(0.0, 0.3, 1.0, |u| (500.0 + 2100.0 * u, 1.5), swell)
                .tone(0.0, 0.26, 0.4, Sine, slide(280.0, 760.0), swell)
                .wav(0.42),
            Noise::Splat => c(0.4)
                .hiss(0.0, 0.1, 1.0, |u| (900.0 - 500.0 * u, 1.0), ping)
                .hiss(0.05, 0.3, 0.6, |u| (1700.0 - 1200.0 * u, 2.5), |u| (1.0 - u).powi(2) * (0.6 + 0.4 * (u * 90.0).sin()))
                .tone(0.0, 0.14, 0.9, Sine, slide(180.0, 70.0), ping)
                .wav(0.6),
            Noise::Thud => {
                c(0.3).tone(0.0, 0.26, 1.2, Sine, slide(120.0, 42.0), ping).hiss(0.0, 0.09, 0.8, |_| (520.0, 0.9), ping).crush(1.4).wav(0.6)
            }
            Noise::Splash => c(0.9)
                .hiss(0.0, 0.7, 1.0, |u| (1400.0 - 900.0 * u, 0.7), |u| (1.0 - u).powi(2))
                .grains(0.12, 0.6, 0.6, 26, 0.03, (900.0, 3600.0))
                .tone(0.0, 0.16, 0.8, Sine, slide(200.0, 70.0), ping)
                .wav(0.55),
            Noise::Crunch => c(0.62)
                .grains(0.0, 0.09, 1.0, 14, 0.02, (900.0, 4200.0))
                .grains(0.22, 0.09, 0.9, 13, 0.02, (800.0, 3800.0))
                .grains(0.43, 0.1, 0.8, 12, 0.02, (700.0, 3400.0))
                .wav(0.5),
            Noise::Puff => c(0.3)
                .hiss(0.0, 0.12, 1.0, |_| (1100.0, 0.7), ping)
                .grains(0.01, 0.2, 0.7, 22, 0.018, (1200.0, 4500.0))
                .tone(0.0, 0.1, 0.8, Sine, slide(170.0, 80.0), ping)
                .wav(0.5),
            Noise::Whoosh => c(0.24).hiss(0.0, 0.22, 1.0, |u| (800.0 + 1300.0 * swell(u), 1.3), swell).wav(0.3),
            Noise::Knock => {
                let mut k = c(0.62);
                for at in [0.0, 0.17, 0.34] {
                    k = k.tone(at, 0.12, 1.0, Tri, slide(260.0, 170.0), ping).hiss(at, 0.03, 0.8, |_| (1300.0, 1.5), ping);
                }
                k.room(0.15, 0.4).wav(0.55)
            }

            Noise::Cast => c(0.95)
                .hiss(0.0, 0.26, 1.0, |u| (700.0 + 2600.0 * u, 1.6), swell)
                .grains(0.16, 0.7, 0.55, 46, 0.012, (1800.0, 4200.0))
                .wav(0.42),
            Noise::Plop => c(0.42)
                .tone(0.0, 0.1, 1.0, Sine, slide(330.0, 1250.0), swell)
                .tone(0.09, 0.13, 0.5, Sine, slide(520.0, 1700.0), swell)
                .hiss(0.0, 0.2, 0.3, |_| (1800.0, 0.9), ping)
                .wav(0.42),
            Noise::Nibble => c(0.2)
                .tone(0.0, 0.07, 1.0, Sine, slide(480.0, 900.0), swell)
                .tone(0.09, 0.07, 0.7, Sine, slide(560.0, 1050.0), swell)
                .wav(0.26),
            Noise::Bite => c(0.7)
                .bell(0.0, 0.25, 0.8, hz(86.0), glock)
                .bell(0.1, 0.25, 0.8, hz(86.0), glock)
                .bell(0.2, 0.45, 1.0, hz(93.0), glock)
                .hiss(0.0, 0.3, 0.6, |u| (1300.0 - 700.0 * u, 0.8), ping)
                .wav(0.55),
            Noise::Zip => c(0.8)
                .grains(0.0, 0.7, 1.0, 95, 0.008, (2200.0, 5200.0))
                .tone(0.0, 0.7, 0.3, Saw, slide(620.0, 330.0), |u| 1.0 - u)
                .wav(0.36),
            Noise::Reel => {
                c(0.045).hiss(0.0, 0.012, 1.0, |_| (3200.0, 2.4), ping).tone(0.0, 0.035, 0.6, Tri, slide(980.0, 640.0), ping).wav(0.2)
            }
            Noise::Snap => c(0.7)
                .hiss(0.0, 0.03, 1.4, |_| (3000.0, 0.7), ping)
                .tone(0.0, 0.5, 0.9, Tri, |u| 420.0 * (1.0 + 0.5 * (-u * 14.0).exp()) * (1.0 + 0.05 * (u * 120.0).sin()), ping)
                .wav(0.5),
            // Mouillé, plat, et sans appel.
            Noise::Slap => c(0.5)
                .hiss(0.0, 0.035, 1.6, |_| (2100.0, 0.6), ping)
                .hiss(0.0, 0.12, 0.9, |u| (1000.0 - 500.0 * u, 0.8), ping)
                .tone(0.0, 0.09, 0.9, Sine, slide(290.0, 120.0), ping)
                .grains(0.05, 0.3, 0.4, 16, 0.02, (900.0, 3200.0))
                .crush(1.5)
                .wav(0.75),
            Noise::Catch => {
                // Quatre notes qui montent, et l'eau qui dégouline.
                let mut k = c(1.5).grains(0.0, 0.5, 0.3, 24, 0.025, (900.0, 3400.0));
                for (at, note) in [(0.0, 72.0), (0.1, 76.0), (0.2, 79.0), (0.32, 84.0)] {
                    k = k.pluck(at, 0.7, 0.8, note, 0.6).bell(at, 0.7, 0.4, hz(note + 12.0), glock);
                }
                k.room(0.25, 1.0).wav(0.5)
            }

            Noise::Bleat => {
                let shake = |u: f32| 390.0 * (1.0 + 0.055 * (u * 0.9 * TAU * 9.0).sin()) * (1.05 - 0.13 * u);
                c(0.92)
                    .tone(0.0, 0.85, 1.0, Reed, shake, |u| hold(u) * (0.62 + 0.38 * (u * 0.9 * TAU * 9.0).sin()))
                    .tone(0.0, 0.85, 0.4, Saw, move |u| shake(u) * 2.01, |u| hold(u) * 0.5)
                    .dark(2300.0)
                    .wav(0.5)
            }
            Noise::Honk => c(0.4)
                .tone(0.0, 0.32, 1.0, Saw, |u| 330.0 * (1.0 + 0.45 * (u * 9.0).min(1.0)) * (1.0 - 0.18 * u), hold)
                .dark(1900.0)
                .crush(1.6)
                .wav(0.55),
            Noise::Cluck => {
                let mut k = c(0.75);
                for (at, f) in [(0.0, 620.0), (0.16, 600.0), (0.31, 640.0)] {
                    k = k.tone(at, 0.07, 0.8, Reed, slide(f * 1.25, f * 0.8), ping);
                }
                k.tone(0.45, 0.26, 1.0, Reed, |u| 640.0 + 420.0 * (u * PI).sin(), swell).dark(3200.0).wav(0.4)
            }
            Noise::Moo => c(1.5)
                .tone(0.0, 1.4, 1.0, Saw, |u| 118.0 + 42.0 * (u * PI).sin(), |u| swell(u).powf(0.5))
                .tone(0.0, 1.4, 0.5, Reed, |u| 236.0 + 84.0 * (u * PI).sin(), swell)
                .dark(720.0)
                .wav(0.55),
            Noise::Quack => {
                let mut k = c(0.62);
                for at in [0.0, 0.2, 0.4] {
                    k = k.tone(at, 0.13, 1.0, Saw, slide(430.0, 290.0), |u| hold(u) * (1.0 - 0.5 * u));
                }
                k.dark(1700.0).crush(1.8).wav(0.4)
            }
            Noise::Snore => c(2.1)
                .hiss(0.0, 0.95, 1.0, |u| (260.0 + 160.0 * u, 3.0), |u| swell(u) * (0.5 + 0.5 * (u * 160.0).sin()))
                .hiss(1.15, 0.85, 0.5, |u| (1300.0 - 500.0 * u, 2.0), swell)
                .wav(0.4),
            Noise::Sneeze => c(1.9)
                .hiss(0.0, 0.75, 0.35, |u| (500.0 + 700.0 * u, 2.0), |u| u * u)
                .hiss(0.85, 0.9, 1.4, |u| (1500.0 - 1000.0 * u, 0.6), |u| (1.0 - u).powi(2))
                .tone(0.85, 0.5, 1.0, Saw, slide(190.0, 70.0), ping)
                .crush(1.5)
                .room(0.35, 1.6)
                .wav(0.9),
            Noise::Whistle => c(0.55)
                .tone(0.0, 0.5, 1.0, Square, |u| 2350.0 + 130.0 * (u * 0.5 * TAU * 34.0).sin(), hold)
                .hiss(0.0, 0.5, 0.25, |_| (2500.0, 3.0), hold)
                .wav(0.26),
            Noise::Caught => {
                // Un trombone déçu.
                let mut k = c(1.75);
                for (at, note, long) in [(0.0, 58.0, 0.28), (0.3, 57.0, 0.28), (0.6, 56.0, 0.28), (0.9, 55.0, 0.8)] {
                    k = k.tone(
                        at,
                        long,
                        0.9,
                        Saw,
                        move |u| hz(note) * (1.0 + 0.022 * (u * long * TAU * 6.0).sin() * (u * 2.0).min(1.0)),
                        |u| hold(u) * (u * 20.0).min(1.0),
                    );
                }
                k.dark(1000.0).room(0.2, 0.8).wav(0.5)
            }
            Noise::Cheer => {
                let mut k = c(2.4).hiss(0.0, 2.3, 1.0, |u| (1000.0 + 350.0 * swell(u), 0.8), |u| swell(u).powf(0.6));
                for n in 0..9 {
                    let (at, f) = (0.05 + n as f32 * 0.17, 330.0 + (n * 53 % 170) as f32);
                    k = k.tone(at, 0.55, 0.14, Reed, move |u| f * (1.0 + 0.5 * swell(u)), swell);
                }
                k.grains(0.2, 2.0, 0.5, 90, 0.018, (1100.0, 2700.0)).room(0.25, 1.0).wav(0.5)
            }

            Noise::Bell => c(4.6)
                .bell(
                    0.0,
                    4.5,
                    0.6,
                    294.0,
                    &[
                        (0.5, 0.8, 1.6),
                        (1.0, 1.0, 1.0),
                        (1.19, 0.7, 0.8),
                        (1.5, 0.45, 0.6),
                        (2.0, 0.7, 0.5),
                        (2.6, 0.3, 0.3),
                        (3.9, 0.22, 0.16),
                    ],
                )
                .hiss(0.0, 0.04, 0.5, |_| (2600.0, 1.0), ping)
                .room(0.35, 2.4)
                .wav(0.75),
            Noise::Horn => c(1.3)
                .tone(0.0, 1.2, 1.0, Saw, |u| hz(53.0) * (1.0 + 0.03 * (-u * 26.0).exp()), |u| hold(u) * (u * 14.0).min(1.0))
                .tone(0.0, 1.2, 0.6, Saw, |_| hz(60.0), |u| hold(u) * (u * 9.0).min(1.0))
                .dark(1150.0)
                .room(0.3, 1.8)
                .wav(0.6),
            // Pouet, pouet.
            Noise::Toot => {
                let mut k = c(0.62);
                for (at, long, f) in [(0.0, 0.16, 415.0), (0.23, 0.34, 415.0)] {
                    k = k.tone(at, long, 0.8, Reed, move |u| f * (1.0 - 0.05 * u), hold).tone(
                        at,
                        long,
                        0.4,
                        Reed,
                        move |u| f * 1.26 * (1.0 - 0.05 * u),
                        hold,
                    );
                }
                k.dark(2400.0).room(0.12, 0.5).wav(0.4)
            }
            // Une bulle de caoutchouc, et deux petites derrière.
            Noise::Spores => c(0.72)
                .tone(0.0, 0.27, 1.0, Sine, |u| 210.0 * (1.0 + 1.25 * swell(u)), hold)
                .tone(0.0, 0.27, 0.35, Tri, |u| 420.0 * (1.0 + 1.25 * swell(u)), hold)
                .tone(0.31, 0.11, 0.8, Sine, slide(500.0, 980.0), ping)
                .tone(0.46, 0.13, 0.8, Sine, slide(640.0, 1340.0), ping)
                .room(0.12, 0.5)
                .wav(0.42),
            // Un tout petit rugissement, qui finit en hoquet.
            Noise::Roar => c(1.15)
                .tone(
                    0.0,
                    0.85,
                    1.0,
                    Saw,
                    |u| (92.0 + 80.0 * swell(u.powf(0.7))) * (1.0 + 0.06 * (u * 170.0).sin()),
                    |u| hold(u) * (u * 9.0).min(1.0),
                )
                .hiss(0.0, 0.9, 0.8, |u| (500.0 + 900.0 * swell(u), 1.4), swell)
                .crush(2.0)
                .dark(1900.0)
                .tone(0.93, 0.13, 0.5, Sine, slide(430.0, 820.0), ping)
                .room(0.2, 0.8)
                .wav(0.5),
            // Deux coups d'aile, très près de l'oreille.
            Noise::Buzz => {
                let mut k = c(0.76);
                for (at, long) in [(0.0, 0.18), (0.24, 0.48)] {
                    let wing = move |f: f32| move |u: f32| f * (1.0 + 0.3 * swell(u));
                    let beat = move |u: f32| hold(u) * (0.7 + 0.3 * (u * long * TAU * 34.0).sin());
                    k = k.tone(at, long, 0.8, Saw, wing(196.0), beat).tone(at, long, 0.7, Saw, wing(201.0), beat);
                }
                k.dark(2600.0).wav(0.34)
            }
            // Un canard en plastique, et ce qui remonte du fond.
            Noise::Squeak => {
                let mut k = c(0.85);
                for (at, a, b) in [(0.0, 820.0, 1500.0), (0.2, 900.0, 1720.0)] {
                    k = k.tone(at, 0.15, 0.8, Reed, move |u| a + (b - a) * swell(u), swell).hiss(at, 0.15, 0.25, |_| (2600.0, 1.6), swell);
                }
                for (at, f) in [(0.43, 420.0), (0.52, 560.0), (0.59, 500.0), (0.68, 720.0)] {
                    k = k.tone(at, 0.08, 0.5, Sine, slide(f, f * 2.1), ping);
                }
                k.room(0.14, 0.5).wav(0.34)
            }
            // Une corne de brume, et une mâchoire qui se referme.
            Noise::Fathom => c(1.6)
                .tone(0.0, 1.0, 1.0, Saw, |u| hz(34.0) * (1.0 - 0.04 * u), |u| hold(u) * (u * 7.0).min(1.0))
                .tone(0.0, 1.0, 0.6, Saw, |u| hz(41.0) * (1.0 - 0.04 * u), |u| hold(u) * (u * 5.0).min(1.0))
                .crush(1.6)
                .dark(640.0)
                .hiss(1.06, 0.05, 0.9, |_| (2300.0, 1.2), ping)
                .tone(1.06, 0.12, 0.9, Tri, slide(330.0, 110.0), ping)
                .room(0.3, 1.8)
                .wav(0.55),
            // Un ricanement de courge.
            Noise::Cackle => {
                let mut k = c(1.35);
                for (n, f) in [560.0, 610.0, 540.0, 480.0, 430.0].into_iter().enumerate() {
                    let at = n as f32 * 0.125;
                    k = k.tone(at, 0.1, 0.8, Reed, move |u| f * (1.0 + 0.18 * swell(u)), swell).hiss(
                        at,
                        0.06,
                        0.35,
                        |_| (1500.0, 1.2),
                        ping,
                    );
                }
                k.tone(0.66, 0.6, 0.6, Sine, |u| (430.0 - 190.0 * u) * (1.0 + 0.03 * (u * 34.0).sin()), swell).room(0.34, 1.4).wav(0.38)
            }
            // Écartez-vous de la tuyère.
            Noise::Siren => {
                let mut k = c(1.1);
                for at in [0.0, 0.34] {
                    k = k.tone(at, 0.32, 0.8, Tri, slide(390.0, 1250.0), hold).tone(at, 0.32, 0.3, Saw, slide(392.0, 1256.0), hold);
                }
                k.hiss(0.6, 0.45, 0.5, |u| (700.0 + 1500.0 * u, 1.0), |u| (1.0 - u).powi(2)).dark(3200.0).room(0.16, 0.7).wav(0.34)
            }
            Noise::Boost => c(0.95)
                .hiss(0.0, 0.9, 1.0, |u| (420.0 + 1500.0 * swell(u.powf(0.6)), 0.8), |u| (u * 14.0).min(1.0) * (1.0 - u).powi(2))
                .tone(0.0, 0.55, 0.5, Saw, |u| 90.0 + 190.0 * u.sqrt(), |u| (1.0 - u).powi(2))
                .dark(2300.0)
                .wav(0.45),
            Noise::Cowbell => {
                let bars: &[(f32, f32, f32)] = &[(1.0, 1.0, 0.35), (1.48, 0.8, 0.3), (2.3, 0.3, 0.12)];
                c(0.8).bell(0.0, 0.5, 0.7, 560.0, bars).bell(0.24, 0.5, 0.6, 548.0, bars).dark(4200.0).wav(0.4)
            }
            Noise::Cannon => c(2.4)
                .tone(0.0, 0.9, 1.6, Sine, slide(130.0, 28.0), ping)
                .hiss(0.0, 0.5, 1.4, |u| (900.0 * (1.0 - 0.8 * u), 0.6), |u| (1.0 - u).powi(3))
                .hiss(0.1, 1.9, 0.5, |u| (260.0 - 130.0 * u, 0.7), |u| (1.0 - u).powi(2))
                .crush(2.0)
                .room(0.4, 2.2)
                .wav(0.95),
            Noise::Rocket => c(1.5)
                .tone(0.0, 1.4, 0.55, Sine, |u| 700.0 + 1900.0 * u.powf(0.6), |u| (1.0 - u) * (0.6 + 0.4 * (u * 190.0).sin()))
                .hiss(0.0, 1.3, 1.0, |u| (1500.0 + 1700.0 * u, 0.9), |u| (1.0 - u).powi(2))
                .wav(0.42),
            Noise::Boom => c(2.6)
                .tone(0.0, 0.7, 1.5, Sine, slide(105.0, 30.0), ping)
                .hiss(0.0, 0.4, 1.0, |u| (1300.0 * (1.0 - 0.75 * u), 0.6), |u| (1.0 - u).powi(3))
                .grains(0.35, 1.7, 0.5, 90, 0.015, (1800.0, 6200.0))
                .crush(1.5)
                .room(0.35, 2.0)
                .wav(0.75),
            Noise::Swing => c(0.55)
                .tone(
                    0.0,
                    0.5,
                    1.0,
                    Reed,
                    |u| 640.0 + 150.0 * (u * PI).sin() + 24.0 * (u * 90.0).sin(),
                    |u| swell(u) * (0.5 + 0.5 * (u * 130.0).sin()),
                )
                .dark(2600.0)
                .wav(0.09),
            Noise::Latch => c(0.35)
                .tone(0.0, 0.3, 0.6, Reed, |u| 330.0 + 90.0 * u, |u| swell(u) * (0.5 + 0.5 * (u * 110.0).sin()))
                .tone(0.2, 0.1, 1.0, Tri, slide(300.0, 160.0), ping)
                .wav(0.32),

            Noise::Tick => c(0.05).tone(0.0, 0.045, 1.0, Sine, slide(1500.0, 1000.0), ping).wav(0.14),
            Noise::Click => {
                c(0.12).tone(0.0, 0.1, 1.0, Tri, slide(900.0, 520.0), ping).hiss(0.0, 0.02, 0.4, |_| (2600.0, 1.0), ping).wav(0.36)
            }
            Noise::Open => c(0.3)
                .hiss(0.0, 0.16, 0.6, |u| (1500.0 + 1600.0 * u, 1.0), swell)
                .bell(0.02, 0.27, 0.5, hz(79.0), glock)
                .bell(0.09, 0.2, 0.5, hz(86.0), glock)
                .wav(0.26),
            Noise::Close => {
                c(0.24).hiss(0.0, 0.14, 0.6, |u| (2800.0 - 1500.0 * u, 1.0), swell).bell(0.02, 0.2, 0.5, hz(74.0), glock).wav(0.22)
            }
            Noise::Coin => c(0.5).bell(0.0, 0.12, 0.6, hz(83.0), glock).bell(0.07, 0.42, 0.8, hz(90.0), glock).wav(0.34),
            Noise::Points => c(0.35).bell(0.0, 0.3, 0.8, hz(84.0), glock).bell(0.06, 0.28, 0.6, hz(88.0), glock).wav(0.28),
            Noise::Prank => {
                // Ta-ta-daaa, au kazoo et au glockenspiel.
                let mut k = c(1.3);
                for (at, long, note) in [(0.0, 0.1, 67.0), (0.11, 0.1, 71.0), (0.22, 0.7, 74.0), (0.22, 0.7, 79.0)] {
                    k = k.tone(
                        at,
                        long,
                        0.42,
                        Reed,
                        move |u| hz(note) * (1.0 + 0.012 * (u * long * TAU * 6.5).sin()),
                        |u| hold(u) * (1.0 - 0.6 * u),
                    );
                    k = k.bell(at, 0.8, 0.45, hz(note + 12.0), glock);
                }
                k.room(0.2, 0.9).wav(0.5)
            }
            Noise::Secret => {
                let mut k = c(2.0);
                for (n, note) in [71.0, 75.0, 78.0, 82.0, 85.0, 90.0].into_iter().enumerate() {
                    k = k.bell(n as f32 * 0.075, 1.4, 0.4, hz(note), glock);
                }
                k.tone(0.4, 1.3, 0.12, Sine, |u| hz(90.0) * (1.0 + 0.006 * (u * 50.0).sin()), swell).room(0.45, 1.8).wav(0.45)
            }
            Noise::Ask => c(0.6).bell(0.0, 0.3, 0.7, hz(74.0), glock).bell(0.12, 0.45, 0.8, hz(81.0), glock).room(0.2, 0.7).wav(0.4),
            Noise::Right => c(0.9)
                .bell(0.0, 0.4, 0.6, hz(79.0), glock)
                .bell(0.09, 0.4, 0.6, hz(83.0), glock)
                .bell(0.18, 0.7, 0.8, hz(86.0), glock)
                .room(0.25, 0.9)
                .wav(0.5),
            Noise::Wrong => c(0.75)
                .tone(0.0, 0.22, 1.0, Saw, |_| hz(51.0), hold)
                .tone(0.25, 0.45, 1.0, Saw, |u| hz(47.0) * (1.0 - 0.04 * u), hold)
                .dark(900.0)
                .wav(0.45),
            Noise::Notice => c(0.7).pluck(0.0, 0.6, 1.0, 74.0, 0.6).pluck(0.09, 0.6, 1.0, 78.0, 0.6).room(0.2, 0.7).wav(0.34),
            Noise::Flash => {
                // La cloche à main du crieur, puis son tambour.
                let hand: &[(f32, f32, f32)] = &[(1.0, 1.0, 0.5), (2.0, 0.6, 0.3), (2.92, 0.5, 0.2), (4.1, 0.25, 0.1)];
                let mut k = c(1.5);
                for (n, at) in [0.0, 0.13, 0.26, 0.39, 0.52].into_iter().enumerate() {
                    k = k.bell(at, 0.6, 0.6, if n % 2 == 0 { 940.0 } else { 1010.0 }, hand);
                }
                k.tone(0.75, 0.2, 1.0, Sine, slide(180.0, 90.0), ping)
                    .tone(0.95, 0.4, 1.3, Sine, slide(180.0, 80.0), ping)
                    .hiss(0.75, 0.1, 0.4, |_| (1800.0, 0.8), ping)
                    .hiss(0.95, 0.2, 0.5, |_| (1800.0, 0.8), ping)
                    .room(0.2, 0.9)
                    .wav(0.6)
            }
            Noise::FlashOver => {
                let mut k = c(1.4);
                for (at, note, long) in [(0.0, 67.0, 0.13), (0.14, 67.0, 0.13), (0.28, 67.0, 0.13), (0.42, 72.0, 0.7), (0.42, 76.0, 0.7)] {
                    k = k.tone(at, long, 0.6, Saw, move |_| hz(note), |u| hold(u) * (u * 30.0).min(1.0) * (1.0 - 0.4 * u));
                }
                k.dark(2100.0).room(0.25, 1.0).wav(0.5)
            }
            Noise::Joined => {
                c(0.8).pluck(0.0, 0.5, 1.0, 67.0, 0.7).pluck(0.1, 0.5, 1.0, 71.0, 0.7).pluck(0.2, 0.6, 1.0, 74.0, 0.7).wav(0.42)
            }
            Noise::Gate => c(0.6).bell(0.0, 0.5, 0.6, hz(76.0), glock).bell(0.08, 0.5, 0.6, hz(83.0), glock).wav(0.42),
            Noise::Countdown => c(0.14).tone(0.0, 0.12, 1.0, Tri, slide(880.0, 700.0), ping).wav(0.4),

            Noise::Star => {
                let mut k = c(1.7);
                for (n, note) in [76.0, 80.0, 83.0, 88.0, 92.0].into_iter().enumerate() {
                    k = k.tone(n as f32 * 0.06, 0.9, 0.35, Tri, move |u| hz(note) * (1.0 + 0.008 * (u * 60.0).sin()), ping);
                }
                k.room(0.5, 1.8).wav(0.45)
            }
            Noise::Block => c(0.62)
                .tone(0.0, 0.07, 0.8, Square, |_| hz(81.0), hold)
                .tone(0.07, 0.5, 0.8, Square, |_| hz(88.0), |u| (1.0 - u).powi(2))
                .tone(0.0, 0.08, 1.0, Sine, slide(200.0, 110.0), ping)
                .wav(0.34),
            Noise::Sign => c(2.4)
                .tone(0.0, 2.2, 0.5, Sine, |_| hz(50.0), swell)
                .tone(0.1, 2.0, 0.4, Tri, |u| hz(57.0) * (1.0 + 0.004 * (u * 40.0).sin()), swell)
                .bell(0.15, 1.8, 0.5, hz(81.0), glock)
                .bell(0.45, 1.6, 0.4, hz(88.0), glock)
                .room(0.6, 2.4)
                .wav(0.5),
            // Une masse qui tombe en place, le loquet qui suit, et la vapeur qui s'échappe.
            Noise::Clunk => c(1.7)
                .tone(0.0, 0.42, 1.7, Sine, slide(98.0, 34.0), ping)
                .hiss(0.0, 0.05, 1.3, |_| (900.0, 0.8), ping)
                .bell(0.0, 1.3, 0.42, 117.0, &[(1.0, 1.0, 0.7), (2.32, 0.7, 0.45), (3.87, 0.5, 0.3), (6.2, 0.35, 0.14)])
                .tone(0.085, 0.1, 0.8, Tri, slide(330.0, 150.0), ping)
                .hiss(0.085, 0.03, 1.0, |_| (2600.0, 1.4), ping)
                .hiss(0.16, 0.8, 0.4, |u| (5200.0 - 2600.0 * u, 0.9), |u| (u * 9.0).min(1.0) * (1.0 - u).powi(2))
                .crush(1.7)
                .room(0.4, 1.8)
                .wav(0.85),
            // Le septième chevron : tout monte, tremble, et s'arrête net.
            Noise::Rise => c(2.95)
                .tone(0.0, 2.8, 0.8, Saw, slide(41.0, 165.0), |u| u.powf(1.3) * ((1.0 - u) * 40.0).min(1.0))
                .tone(0.0, 2.8, 0.5, Saw, slide(61.7, 248.0), |u| {
                    u.powf(1.6) * ((1.0 - u) * 40.0).min(1.0) * (0.7 + 0.3 * (u * u * 190.0).sin())
                })
                .hiss(0.0, 2.8, 0.7, |u| (240.0 * 12.0_f32.powf(u), 1.6), |u| u.powi(2) * ((1.0 - u) * 40.0).min(1.0))
                .dark(2400.0)
                .wav(0.6),
            // Rien au bout : le courant retombe, et la mâchoire se referme sans conviction.
            Noise::Splutter => c(2.0)
                .tone(0.0, 1.1, 0.9, Saw, |u| 165.0 * 0.2_f32.powf(u) * (1.0 + 0.04 * (u * 60.0).sin()), |u| (1.0 - u).powf(1.3))
                .hiss(0.05, 1.3, 0.5, |u| (3400.0 - 2700.0 * u, 1.0), |u| (1.0 - u).powi(2) * (0.7 + 0.3 * (u * 47.0).sin()))
                .tone(0.42, 0.12, 0.9, Tri, slide(210.0, 90.0), ping)
                .tone(1.15, 0.16, 0.4, Sine, slide(300.0, 420.0), swell)
                .dark(2600.0)
                .room(0.3, 1.2)
                .wav(0.5),
            // Un coup de canon fait d'eau, qui se ravale, et la dernière goutte.
            Noise::Vortex => {
                let mut k = c(4.0)
                    .tone(0.0, 0.8, 1.6, Sine, slide(82.0, 27.0), |u| (1.0 - u).powi(2))
                    .hiss(
                        0.0,
                        1.0,
                        1.7,
                        |u| (420.0 + 2300.0 * swell((u * 1.5).min(1.0)), 0.6),
                        |u| (u * 30.0).min(1.0) * (1.0 - u).powf(1.4),
                    )
                    .hiss(0.0, 1.1, 1.2, |_| (150.0, 0.9), |u| (u * 24.0).min(1.0) * (1.0 - u))
                    .grains(0.1, 0.8, 0.5, 60, 0.03, (900.0, 4200.0))
                    // Elle se ravale : tout repart en arrière.
                    .hiss(0.62, 0.78, 1.2, |u| (2100.0 - 1700.0 * u, 1.1), |u| u * u * ((1.0 - u) * 12.0).min(1.0))
                    .tone(0.62, 0.74, 0.8, Sine, slide(74.0, 190.0), |u| u * ((1.0 - u) * 12.0).min(1.0))
                    .tone(1.38, 0.55, 1.1, Sine, slide(170.0, 46.0), ping)
                    .hiss(1.38, 1.5, 0.5, |u| (900.0 - 520.0 * u, 1.3), |u| (1.0 - u).powi(2) * (0.7 + 0.3 * (u * 44.0).sin()));
                for (at, f) in [(1.62, 420.0), (1.8, 610.0), (2.05, 350.0), (2.5, 540.0)] {
                    k = k.tone(at, 0.1, 0.3, Sine, slide(f, f * 2.2), swell);
                }
                k.crush(1.4).room(0.4, 2.2).wav(0.95)
            }
            // Quatre notes à nous, tout en bas, avec de la rouille dessus.
            Noise::Motif => {
                let mut k = c(4.6);
                for (at, long, up) in [(0.0, 0.62, MOTIF[0]), (0.56, 0.36, MOTIF[1]), (0.9, 0.5, MOTIF[2]), (1.36, 2.4, MOTIF[3])] {
                    let blow = |u: f32| hold(u) * (u * 14.0).min(1.0) * (1.0 - 0.45 * u);
                    for (oct, amp, wave) in [(0.0, 0.7, Saw), (12.0, 0.5, Saw), (12.08, 0.3, Saw), (24.0, 0.18, Tri)] {
                        k = k.tone(at, long, amp, wave, move |_| hz(40.0 + up + oct), blow);
                    }
                    k = k.bell(at, long + 0.5, 0.16, hz(64.0 + up), glock);
                }
                k.dark(1500.0).room(0.5, 2.6).wav(0.55)
            }
            // On plonge debout.
            Noise::Cross => {
                let mut k = c(1.6)
                    .hiss(0.0, 0.5, 1.2, |u| (2400.0 - 1900.0 * u, 1.0), |u| (u * 20.0).min(1.0) * (1.0 - u).powi(2))
                    .tone(0.0, 0.4, 0.9, Sine, slide(300.0, 90.0), ping)
                    .hiss(0.1, 0.9, 0.5, |u| (700.0 + 1500.0 * u, 3.0), swell);
                for (at, f) in [(0.12, 380.0), (0.2, 520.0), (0.3, 450.0), (0.42, 700.0), (0.6, 620.0)] {
                    k = k.tone(at, 0.09, 0.35, Sine, slide(f, f * 2.0), swell);
                }
                k.bell(0.05, 1.2, 0.16, hz(88.0), glock).room(0.45, 1.5).wav(0.55)
            }
            // Le tunnel, de l'intérieur : tout file vers l'avant, et nos quatre notes passent en trombe.
            Noise::Tunnel => {
                let mut k = c(3.0)
                    .hiss(
                        0.0,
                        2.5,
                        1.0,
                        |u| (300.0 + 2600.0 * swell(u.powf(0.7)), 1.4),
                        |u| swell(u).powf(0.7) * (0.75 + 0.25 * (u * 2.5 * TAU * 7.0).sin()),
                    )
                    .hiss(0.0, 2.5, 0.8, |_| (110.0, 1.0), swell)
                    .tone(0.0, 2.4, 0.5, Tri, |u| 74.0 * (1.0 + 0.9 * swell(u)), swell);
                for n in 0..10 {
                    let f = hz(64.0 + MOTIF[n % 4] + 12.0 * (n / 4) as f32);
                    k = k.tone(0.2 + n as f32 * 0.16, 0.42, 0.2, Sine, move |u| f * (1.06 - 0.12 * u), swell);
                }
                k.room(0.5, 1.8).wav(0.55)
            }
            Noise::Bong => c(3.4)
                .bell(
                    0.0,
                    3.3,
                    0.6,
                    92.0,
                    &[(1.0, 1.0, 1.0), (1.52, 0.8, 0.8), (2.35, 0.7, 0.6), (3.18, 0.5, 0.4), (4.72, 0.35, 0.25), (6.6, 0.25, 0.12)],
                )
                .hiss(0.0, 0.06, 1.0, |_| (1100.0, 0.8), ping)
                .room(0.4, 2.4)
                .wav(0.9),
            // Vingt lames, vingt coups secs, et la dernière qui ferme.
            Noise::Iris => {
                let mut k = c(2.3).hiss(0.0, 1.4, 0.35, |u| (1500.0 + 1900.0 * u, 3.0), |u| hold(u) * (u * 6.0).min(1.0));
                for (n, at) in blades().enumerate() {
                    let f = 760.0 * 1.022_f32.powi(n as i32);
                    k = k.bell(at, 0.12, 0.4, f, &[(1.0, 1.0, 0.3), (2.7, 0.7, 0.2), (5.2, 0.4, 0.1)]).hiss(
                        at,
                        0.02,
                        0.7,
                        |_| (3600.0, 1.6),
                        ping,
                    );
                }
                k.tone(1.39, 0.3, 1.2, Sine, slide(150.0, 52.0), ping)
                    .bell(1.39, 0.8, 0.7, 236.0, &[(1.0, 1.0, 0.6), (2.41, 0.8, 0.4), (4.1, 0.5, 0.25), (6.8, 0.3, 0.1)])
                    .room(0.3, 1.2)
                    .wav(0.55)
            }
            // Les mêmes, à l'envers.
            Noise::Unfold => {
                let mut k = c(1.7).tone(0.0, 0.14, 0.9, Tri, slide(240.0, 120.0), ping).hiss(
                    0.0,
                    1.4,
                    0.4,
                    |u| (3400.0 - 2000.0 * u, 3.0),
                    |u| (1.0 - u) * (u * 9.0).min(1.0),
                );
                for (n, at) in blades().enumerate() {
                    let f = 760.0 * 1.022_f32.powi(n as i32);
                    k = k.bell(1.42 - at, 0.1, 0.35, f, &[(1.0, 1.0, 0.25), (2.7, 0.6, 0.15)]).hiss(
                        1.42 - at,
                        0.015,
                        0.5,
                        |_| (3000.0, 1.6),
                        ping,
                    );
                }
                k.room(0.25, 0.9).wav(0.45)
            }
            // Un doigt replié contre une grosse porte de métal : court, pour qu'on puisse compter.
            Noise::Rap => c(0.45)
                .tone(0.0, 0.1, 1.2, Sine, slide(230.0, 130.0), ping)
                .hiss(0.0, 0.02, 0.9, |_| (1800.0, 1.0), ping)
                .bell(0.0, 0.22, 0.6, 312.0, &[(1.0, 1.0, 0.3), (2.6, 0.6, 0.2), (4.4, 0.4, 0.12)])
                .room(0.22, 0.4)
                .wav(0.7),
            // Cela sonne, là-bas. On décroche.
            Noise::Phone => {
                let mut k = c(1.42);
                for at in [0.0, 0.6] {
                    k = k.tone(at, 0.4, 0.8, Sine, |_| 440.0, hold).tone(at, 0.4, 0.12, Sine, |_| 880.0, hold);
                }
                k.hiss(1.2, 0.03, 1.0, |_| (1900.0, 1.4), ping)
                    .tone(1.26, 0.05, 0.5, Tri, slide(500.0, 260.0), ping)
                    .room(0.3, 0.8)
                    .wav(0.42)
            }
            Noise::Busy => {
                let mut k = c(1.7).hiss(0.0, 0.03, 1.0, |_| (1500.0, 1.4), ping);
                for at in [0.2, 0.7, 1.2] {
                    k = k.tone(at, 0.25, 0.8, Sine, |_| 440.0, hold);
                }
                k.room(0.3, 0.6).wav(0.36)
            }
            // Il y a du vent, chez eux.
            Noise::Storm => c(6.6)
                .hiss(0.0, 6.4, 1.0, |u| (420.0 + 260.0 * (u * 21.0).sin() + 130.0 * (u * 53.0).sin(), 2.0), |u| swell(u).powf(0.5))
                .hiss(0.0, 6.4, 0.4, |u| (1150.0 + 420.0 * (u * 17.0).sin(), 6.0), |u| swell(u) * (0.6 + 0.4 * (u * 39.0).sin()))
                .grains(0.3, 5.6, 0.35, 260, 0.012, (2800.0, 7000.0))
                .hiss(0.0, 6.4, 0.7, |_| (120.0, 0.9), swell)
                .room(0.2, 1.0)
                .wav(0.6),
            // Un pas. Celui de quelque chose d'énorme.
            Noise::Stomp => c(1.5)
                .tone(0.0, 0.7, 1.6, Sine, slide(66.0, 24.0), ping)
                .hiss(0.0, 0.3, 1.0, |_| (190.0, 0.8), ping)
                .grains(0.04, 0.4, 0.3, 14, 0.03, (300.0, 1100.0))
                .crush(1.8)
                .room(0.45, 1.9)
                .wav(0.85),
            // Une console d'autrefois.
            Noise::Blip => {
                c(0.24).tone(0.0, 0.05, 0.7, Square, |_| hz(76.0), hold).tone(0.05, 0.17, 1.0, Square, |_| hz(64.0), |u| 1.0 - u).wav(0.24)
            }
            Noise::Vworp => {
                // Un vieux moteur qui renâcle : trois râles, chacun montant puis retombant.
                let mut k = c(3.3);
                for n in 0..3 {
                    let at = n as f32 * 1.0;
                    k = k.hiss(at, 0.95, 1.0, |u| (500.0 + 1300.0 * swell(u), 6.0), |u| swell(u) * (0.65 + 0.35 * (u * 70.0).sin())).tone(
                        at,
                        0.95,
                        0.35,
                        Saw,
                        |u| 88.0 + 74.0 * swell(u),
                        swell,
                    );
                }
                k.dark(2600.0).room(0.35, 1.6).wav(0.55)
            }
            Noise::Pipe => {
                let mut k = c(0.95);
                for n in 0..5 {
                    let f = 520.0 * 0.8_f32.powi(n);
                    k = k.tone(n as f32 * 0.14, 0.12, 0.9, Square, slide(f, f * 0.62), hold);
                }
                k.dark(2300.0).room(0.2, 0.7).wav(0.4)
            }
            Noise::Ufo => c(3.0)
                .tone(0.0, 2.9, 1.0, Sine, |u| 640.0 + 170.0 * (u * 2.9 * TAU * 4.6).sin() + 260.0 * u, swell)
                .room(0.4, 1.6)
                .wav(0.32),
            Noise::Dragon => c(3.6)
                .tone(0.0, 3.0, 1.0, Saw, |u| 62.0 + 34.0 * swell(u) + 7.0 * (u * 130.0).sin(), |u| swell(u).powf(0.6))
                .hiss(0.0, 3.2, 1.0, |u| (260.0 + 420.0 * swell(u), 1.3), |u| swell(u) * (0.6 + 0.4 * (u * 95.0).sin()))
                .dark(1200.0)
                .crush(1.8)
                .room(0.45, 2.6)
                .wav(0.85),
            // L'eau qui se soulève, les mâchoires à 0,9 s, puis tout ce qui retombe.
            Noise::Jaws => c(2.8)
                .hiss(0.0, 0.92, 1.0, |u| (160.0 + 1300.0 * u * u, 0.7), |u| u.powf(1.4))
                .tone(0.0, 0.92, 0.8, Sine, slide(34.0, 96.0), |u| u)
                .hiss(0.89, 0.05, 2.4, |_| (2300.0, 0.8), ping)
                .tone(0.89, 0.12, 2.2, Tri, slide(520.0, 130.0), ping)
                .tone(0.9, 0.45, 2.0, Sine, slide(130.0, 34.0), ping)
                .hiss(1.0, 1.4, 1.1, |u| (1500.0 - 1000.0 * u, 0.6), |u| (1.0 - u).powi(2))
                .grains(1.15, 1.3, 0.8, 60, 0.03, (700.0, 3600.0))
                .crush(1.5)
                .room(0.25, 1.4)
                .wav(0.8),
            Noise::Wish => {
                let mut k = c(3.0);
                for n in 0..14 {
                    let note = 67.0 + [0.0, 4.0, 7.0, 11.0, 12.0, 16.0, 19.0][n % 7] + if n > 6 { 12.0 } else { 0.0 };
                    k = k.bell(n as f32 * 0.07, 1.5, 0.35, hz(note), glock);
                }
                k.hiss(0.0, 2.2, 0.2, |u| (2500.0 + 3500.0 * u, 2.0), swell).room(0.6, 2.4).wav(0.5)
            }
            Noise::Beam => c(0.8)
                .tone(0.0, 0.6, 1.0, Saw, slide(1500.0, 150.0), |u| (1.0 - u).powi(2))
                .tone(0.0, 0.35, 1.2, Sine, slide(190.0, 45.0), ping)
                .hiss(0.0, 0.5, 0.6, |u| (3200.0 - 2200.0 * u, 0.9), ping)
                .crush(1.5)
                .wav(0.7),
            Noise::Burst => c(1.5)
                .tone(0.0, 0.6, 1.4, Sine, slide(150.0, 34.0), ping)
                .hiss(0.0, 0.7, 1.0, |u| (2600.0 * (1.0 - 0.85 * u), 0.7), |u| (1.0 - u).powi(2))
                .tone(0.0, 0.5, 0.35, Tri, slide(1900.0, 240.0), ping)
                .crush(1.5)
                .room(0.3, 1.3)
                .wav(0.8),
            // Un rot de la profondeur, et les bulles qui remontent après.
            Noise::Belch => c(2.0)
                .tone(
                    0.05,
                    0.95,
                    1.3,
                    Reed,
                    |u| (92.0 - 34.0 * u) * (1.0 + 0.09 * (u * 74.0).sin()),
                    |u| swell(u).powf(0.4) * (0.55 + 0.45 * (u * 118.0).sin().abs()),
                )
                .hiss(0.05, 0.9, 0.5, |u| (420.0 - 160.0 * u, 1.1), |u| swell(u) * (0.4 + 0.6 * (u * 118.0).sin().abs()))
                .tone(1.02, 0.09, 0.7, Sine, slide(260.0, 620.0), swell)
                .tone(1.17, 0.08, 0.6, Sine, slide(340.0, 760.0), swell)
                .tone(1.29, 0.07, 0.5, Sine, slide(300.0, 820.0), swell)
                .tone(1.5, 0.06, 0.45, Sine, slide(420.0, 960.0), swell)
                .crush(1.4)
                .room(0.35, 1.0)
                .wav(0.7),
            // Un réveil, à travers beaucoup d'estomac.
            Noise::Clock => {
                let mut k = c(1.9);
                for n in 0..7 {
                    let (at, f) = (n as f32 * 0.25, if n % 2 == 0 { 1900.0 } else { 1450.0 });
                    k = k.hiss(at, 0.03, 1.0, move |_| (f, 3.0), ping).tone(at, 0.05, 0.7, Sine, move |_| f * 0.5, ping);
                }
                k.dark(1500.0).room(0.4, 0.5).wav(0.4)
            }
            // Un baril vide que l'on cogne.
            Noise::Barrel => c(1.0)
                .bell(0.0, 0.9, 0.9, 118.0, &[(1.0, 1.0, 0.5), (1.58, 0.6, 0.35), (2.4, 0.45, 0.22), (3.7, 0.2, 0.12)])
                .hiss(0.0, 0.05, 0.9, |_| (900.0, 0.8), ping)
                .hiss(0.08, 0.6, 0.35, |u| (1100.0 - 600.0 * u, 0.7), |u| (1.0 - u).powi(2))
                .room(0.3, 0.9)
                .wav(0.55),
            // Du caoutchouc qui se tend, et qui n'aime pas ça.
            Noise::Swell => c(1.7)
                .tone(0.0, 1.6, 0.8, Saw, |u| (180.0 + 460.0 * u * u) * (1.0 + 0.05 * (u * 130.0).sin()), |u| hold(u) * (0.3 + 0.7 * u))
                .hiss(0.0, 1.6, 0.5, |u| (500.0 + 2400.0 * u, 1.2), |u| u * hold(u))
                .dark(2600.0)
                .wav(0.42),
            // Et un ballon que l'on lâche.
            Noise::Fizzle => c(4.4)
                .tone(
                    0.0,
                    4.2,
                    1.0,
                    Saw,
                    |u| 190.0 * (1.0 + 0.5 * (u * 21.0).sin()) * (1.0 + 0.22 * (u * 57.0).sin()) * (1.4 - 0.9 * u),
                    |u| (0.35 + 0.65 * (u * 420.0 * (1.0 - 0.45 * u)).sin().abs()) * (1.0 - u).powf(0.6),
                )
                .hiss(0.0, 4.2, 0.6, |u| (1700.0 + 700.0 * (u * 21.0).sin(), 0.9), |u| (1.0 - u).powf(0.8))
                .crush(1.3)
                .dark(3400.0)
                .wav(0.55),
            // Trois ongles, une ardoise : ils accrochent et lâchent cent fois par seconde.
            Noise::Nails => {
                let mut k = c(1.9);
                for (n, f) in [1.0, 1.07, 1.19].into_iter().enumerate() {
                    let pitch = move |u: f32| f * (2150.0 + 900.0 * u + 260.0 * (u * 9.0 + n as f32).sin());
                    k = k.tone(0.04 * n as f32, 1.5, 0.5, Tri, pitch, move |u| {
                        swell(u).powf(0.5) * (0.35 + 0.65 * (u * (310.0 + 40.0 * n as f32)).sin().powi(2))
                    });
                }
                k.hiss(0.0, 1.55, 0.5, |u| (3000.0 + 1100.0 * u, 2.0), swell).room(0.3, 0.8).wav(0.3)
            }
            // La cloche du large : courte et claire, ou longue et grave. Personne ne doit hésiter.
            Noise::Ding => c(0.7).bell(0.0, 0.65, 0.8, hz(86.0), glock).wav(0.34),
            Noise::Dong => c(2.0)
                .bell(0.0, 1.9, 0.8, hz(62.0), &[(1.0, 1.0, 1.0), (2.0, 0.6, 0.7), (2.4, 0.5, 0.5), (3.0, 0.3, 0.4), (5.2, 0.15, 0.15)])
                .wav(0.5),
            Noise::PadGood => {
                c(1.0).bell(0.0, 0.9, 0.8, hz(69.0), glock).tone(0.0, 0.8, 0.4, Sine, |_| hz(57.0), ping).room(0.4, 1.4).wav(0.45)
            }
            Noise::PadBad => c(0.8).tone(0.0, 0.7, 1.0, Tri, slide(hz(50.0), hz(43.0)), |u| 1.0 - u).room(0.3, 1.2).wav(0.45),
            Noise::Heart => c(0.75).pluck(0.0, 0.5, 0.8, 79.0, 0.5).pluck(0.13, 0.6, 0.8, 84.0, 0.5).room(0.2, 0.7).wav(0.32),
            Noise::Modem => {
                // Tonalité, numéro, puis deux machines qui se présentent en criant.
                let mut k = c(6.4).tone(0.0, 0.7, 0.5, Sine, |_| 440.0, hold);
                let rows = [697.0, 770.0, 852.0, 941.0];
                let cols = [1209.0, 1336.0, 1477.0];
                for (n, key) in [2_usize, 5, 0, 4, 9, 7].into_iter().enumerate() {
                    let (a, b, at) = (rows[key / 3], cols[key % 3], 0.8 + n as f32 * 0.15);
                    k = k.tone(at, 0.1, 0.4, Sine, flat(a), hold).tone(at, 0.1, 0.4, Sine, flat(b), hold);
                }
                k.tone(1.9, 0.7, 0.5, Sine, |_| 2100.0, hold)
                    .tone(2.7, 0.5, 0.4, Sine, |u| if (u * 12.0) as i32 % 2 == 0 { 1300.0 } else { 2100.0 }, hold)
                    .tone(3.2, 0.5, 0.4, Square, |u| if (u * 26.0) as i32 % 2 == 0 { 980.0 } else { 1180.0 }, hold)
                    .hiss(3.7, 0.9, 1.2, |u| (1400.0 + 700.0 * (u * 21.0).sin().signum(), 1.6), hold)
                    .tone(3.7, 0.9, 0.35, Saw, |u| 600.0 + 900.0 * ((u * 9.0) as i32 % 3) as f32, hold)
                    .hiss(4.6, 1.7, 1.5, |u| (1800.0 + 500.0 * (u * 5.0).sin(), 0.7), |u| 1.0 - u * 0.8)
                    .dark(3400.0)
                    .wav(0.24)
            }

            Noise::Drumroll => {
                let mut k = c(4.9);
                for n in 0..112 {
                    let at = n as f32 * 0.04;
                    let u = at / 4.5;
                    k = k.hiss(at, 0.07, 0.35 + 0.65 * u * u, |_| (2100.0, 0.7), ping).tone(
                        at,
                        0.07,
                        0.3 + 0.4 * u * u,
                        Tri,
                        slide(210.0, 170.0),
                        ping,
                    );
                }
                k.room(0.15, 0.7).wav(0.5)
            }
            Noise::Third => fanfare(c(1.9), &[(0.0, 0.14, 60.0), (0.15, 1.0, 64.0)]).wav(0.55),
            Noise::Second => fanfare(c(2.1), &[(0.0, 0.14, 62.0), (0.15, 0.14, 65.0), (0.3, 1.1, 69.0)]).wav(0.6),
            Noise::First => fanfare(
                c(3.6),
                &[(0.0, 0.14, 60.0), (0.15, 0.14, 64.0), (0.3, 0.14, 67.0), (0.45, 0.4, 72.0), (0.87, 0.16, 67.0), (1.05, 1.7, 72.0)],
            )
            .hiss(1.05, 1.9, 0.5, |_| (5200.0, 0.6), |u| (1.0 - u).powi(2))
            .wav(0.72),

            Noise::Wind => c(15.0)
                .hiss(
                    0.0,
                    15.0,
                    1.0,
                    |u| (330.0 + 170.0 * (u * 19.0).sin() + 90.0 * (u * 43.0).sin(), 2.2),
                    |u| 0.6 + 0.35 * (u * 27.0).sin(),
                )
                .hiss(0.0, 15.0, 0.3, |u| (900.0 + 330.0 * (u * 31.0).sin(), 5.0), |u| 0.4 + 0.35 * (u * 21.0).sin())
                .looped(1.5)
                .wav(0.45),
            Noise::Crickets => {
                let mut k = c(8.5);
                for n in 0..17 {
                    let (at, f) = (n as f32 * 0.48 + (n * 37 % 11) as f32 * 0.012, 3900.0 + (n % 3) as f32 * 260.0);
                    k = k.tone(
                        at,
                        0.32,
                        0.3 + (n % 4) as f32 * 0.12,
                        Sine,
                        move |_| f,
                        |u| swell(u) * (u * 0.32 * TAU * 27.0).sin().max(0.0),
                    );
                }
                k.looped(0.4).wav(0.2)
            }
            Noise::Fire => c(7.0)
                .hiss(0.0, 7.0, 0.5, |_| (320.0, 0.6), |u| 0.6 + 0.3 * (u * 50.0).sin())
                .grains(0.0, 6.8, 1.0, 85, 0.012, (1300.0, 5200.0))
                .looped(0.5)
                .wav(0.42),
            // Une eau debout, immobile : elle bourdonne très bas, et clapote contre rien.
            Noise::Ring => {
                let wave = |f: f32, beat: f32| move |u: f32| f * (1.0 + 0.004 * (u * 12.0 * TAU * beat).sin());
                let mut k = c(12.0)
                    .tone(0.0, 12.0, 0.6, Sine, wave(55.0, 0.4), |_| 1.0)
                    .tone(0.0, 12.0, 0.4, Sine, wave(82.4, 0.6), |u| 0.6 + 0.4 * (u * 17.0).sin())
                    .tone(0.0, 12.0, 0.12, Tri, wave(165.0, 0.9), |u| 0.5 + 0.5 * (u * 29.0).sin())
                    .hiss(
                        0.0,
                        12.0,
                        0.6,
                        |u| (520.0 + 240.0 * (u * 41.0).sin() + 110.0 * (u * 97.0).sin(), 2.8),
                        |u| 0.55 + 0.35 * (u * 27.0).sin(),
                    );
                for n in 0..15 {
                    let (at, f) = (0.3 + n as f32 * 0.71 + (n * 7 % 5) as f32 * 0.05, 300.0 + (n * 83 % 260) as f32);
                    k = k.tone(at, 0.12, 0.14, Sine, slide(f, f * 1.9), swell);
                }
                k.looped(1.2).wav(0.42)
            }
            // De la pierre sur de la pierre, et les dents d'un engrenage dessous.
            Noise::Track => {
                let mut k = c(4.0)
                    .hiss(0.0, 4.0, 1.5, |u| (105.0 + 25.0 * (u * 37.0).sin(), 1.0), |u| 0.8 + 0.2 * (u * 4.0 * TAU * 7.0).sin())
                    .hiss(0.0, 4.0, 0.5, |u| (620.0 + 160.0 * (u * 23.0).sin(), 1.2), |u| 0.55 + 0.45 * (u * 4.0 * TAU * 3.5).sin().abs());
                for n in 0..56 {
                    let at = n as f32 / 14.0;
                    let loud = 0.6 + (n * 5 % 4) as f32 * 0.1;
                    k = k.tone(at, 0.05, loud, Tri, slide(190.0, 110.0), ping).hiss(at, 0.018, loud * 0.7, |_| (1700.0, 1.3), ping);
                }
                k.crush(1.3).looped(0.5).wav(0.5)
            }
            Noise::Sled => c(3.0)
                .hiss(0.0, 3.0, 1.0, |u| (1900.0 + 500.0 * (u * 31.0).sin(), 0.6), |u| 0.8 + 0.2 * (u * 47.0).sin())
                .looped(0.4)
                .wav(0.34),
            // Un petit deux-temps, feutré : trois harmoniques, et un raté de temps en temps.
            Noise::Putter => {
                let beat = |u: f32| 0.82 + 0.18 * (u * 2.4 * TAU * 11.0).sin() - 0.22 * (u * 2.4 * TAU * 2.5).sin().max(0.0).powi(12);
                c(2.4)
                    .tone(0.0, 2.4, 0.8, Tri, |_| 82.0, beat)
                    .tone(0.0, 2.4, 0.42, Saw, |u| 41.0 * (1.0 + 0.004 * (u * 90.0).sin()), beat)
                    .tone(0.0, 2.4, 0.24, Tri, |_| 164.6, beat)
                    .hiss(0.0, 2.4, 0.22, |_| (430.0, 1.1), beat)
                    .dark(720.0)
                    .looped(0.3)
                    .wav(0.42)
            }
            // Pof, pof, pof : cela tient du ballon plus que du moteur.
            Noise::Puffer => {
                let puff = |u: f32| (0.5 + 0.5 * (u * 2.4 * TAU * 7.5).sin()).powi(3);
                c(2.4)
                    .hiss(0.0, 2.4, 1.0, |_| (330.0, 1.0), puff)
                    .tone(0.0, 2.4, 0.7, Sine, |_| 105.0, puff)
                    .tone(0.0, 2.4, 0.25, Tri, |_| 210.0, move |u| 0.4 + 0.6 * puff(u))
                    .dark(900.0)
                    .looped(0.3)
                    .wav(0.44)
            }
            // Il gronde, et il souffle.
            Noise::Rumble => {
                let rough = |u: f32| 0.72 + 0.28 * (u * 2.4 * TAU * 12.5).sin() * (u * 2.4 * TAU * 2.5).sin();
                c(2.4)
                    .tone(0.0, 2.4, 0.9, Saw, |u| 47.0 * (1.0 + 0.02 * (u * 2.4 * TAU * 5.0).sin()), rough)
                    .tone(0.0, 2.4, 0.4, Saw, |_| 71.0, rough)
                    .hiss(0.0, 2.4, 0.6, |u| (260.0 + 120.0 * (u * 2.4 * TAU * 1.25).sin(), 0.9), rough)
                    .crush(1.6)
                    .dark(620.0)
                    .looped(0.3)
                    .wav(0.44)
            }
            // Deux ailes qui ne sont pas tout à fait d'accord.
            Noise::Drone => {
                let wing = |u: f32| 0.78 + 0.22 * (u * 2.4 * TAU * 27.5).sin();
                c(2.4)
                    .tone(0.0, 2.4, 0.7, Saw, |u| 118.0 * (1.0 + 0.012 * (u * 2.4 * TAU * 2.5).sin()), wing)
                    .tone(0.0, 2.4, 0.6, Saw, |_| 120.4, wing)
                    .tone(0.0, 2.4, 0.2, Tri, |_| 238.0, |_| 1.0)
                    .dark(1300.0)
                    .looped(0.3)
                    .wav(0.34)
            }
            // La baignoire se vide, et ne se vide jamais.
            Noise::Bubbles => {
                let mut k = c(2.4).tone(0.0, 2.4, 0.5, Tri, |_| 88.0, |u| 0.8 + 0.2 * (u * 2.4 * TAU * 10.0).sin());
                for n in 0..34_u32 {
                    let f = 230.0 + (n * 137 % 11) as f32 * 42.0;
                    k = k.tone(n as f32 * 0.07, 0.075, 0.55, Sine, slide(f, f * 1.9), ping);
                }
                k.hiss(0.0, 2.4, 0.16, |_| (500.0, 1.0), |_| 1.0).dark(1500.0).looped(0.3).wav(0.42)
            }
            // Un hors-bord, et l'eau qu'il brasse.
            Noise::Outboard => {
                let beat = |u: f32| 0.7 + 0.3 * (u * 2.4 * TAU * 15.0).sin();
                c(2.4)
                    .tone(0.0, 2.4, 0.8, Saw, |_| 58.0, beat)
                    .tone(0.0, 2.4, 0.5, Tri, |_| 116.6, beat)
                    .hiss(
                        0.0,
                        2.4,
                        0.5,
                        |u| (850.0 + 260.0 * (u * 2.4 * TAU * 2.5).sin(), 1.1),
                        |u| 0.5 + 0.3 * (u * 2.4 * TAU * 1.25).sin(),
                    )
                    .dark(1000.0)
                    .looped(0.3)
                    .wav(0.42)
            }
            // Une vieille charrette, et l'orgue de quelqu'un, très loin.
            Noise::Rattle => {
                let trem = |u: f32| 0.7 + 0.3 * (u * 2.4 * TAU * 5.0).sin();
                let mut k = c(2.4).tone(0.0, 2.4, 0.5, Tri, |_| 98.0, trem).tone(0.0, 2.4, 0.35, Tri, |_| 116.5, trem).tone(
                    0.0,
                    2.4,
                    0.4,
                    Saw,
                    |_| 49.0,
                    |_| 1.0,
                );
                for n in 0..28_u32 {
                    let f = [310.0, 260.0, 350.0, 240.0][n as usize % 4];
                    k = k.tone(n as f32 * 0.085, 0.045, 0.6, Tri, slide(f, f * 0.7), ping);
                }
                k.dark(1100.0).looped(0.3).wav(0.42)
            }
            // Le souffle, le grondement, et un sifflement de cocotte.
            Noise::Thruster => c(2.4)
                .hiss(0.0, 2.4, 1.0, |u| (330.0 + 40.0 * (u * 2.4 * TAU * 2.5).sin(), 0.7), |_| 1.0)
                .hiss(0.0, 2.4, 0.3, |_| (1700.0, 0.9), |u| 0.8 + 0.2 * (u * 2.4 * TAU * 7.5).sin())
                .tone(0.0, 2.4, 0.4, Saw, |_| 52.0, |_| 1.0)
                .tone(0.0, 2.4, 0.06, Sine, |_| 880.0, |_| 1.0)
                .crush(1.5)
                .dark(2000.0)
                .looped(0.3)
                .wav(0.42),
            Noise::Skid => c(1.8)
                .hiss(0.0, 1.8, 1.0, |u| (1150.0 + 130.0 * (u * 57.0).sin(), 7.0), |u| 0.7 + 0.3 * (u * 83.0).sin())
                .hiss(0.0, 1.8, 0.45, |u| (1720.0 + 160.0 * (u * 41.0).sin(), 6.0), |u| 0.6 + 0.4 * (u * 61.0).sin())
                .hiss(0.0, 1.8, 0.5, |_| (420.0, 0.8), |_| 1.0)
                .looped(0.3)
                .wav(0.26),
            Noise::Glow => {
                c(2.0).tone(0.0, 2.0, 0.6, Saw, |_| 220.0, |u| 0.7 + 0.3 * (u * 2.0 * TAU * 11.0).sin()).dark(1500.0).looped(0.25).wav(0.2)
            }

            Noise::Kibble => c(0.42)
                .grains(0.0, 0.06, 1.0, 9, 0.014, (1500.0, 5200.0))
                .grains(0.17, 0.05, 0.8, 7, 0.014, (1300.0, 4600.0))
                .grains(0.3, 0.05, 0.6, 6, 0.012, (1200.0, 4200.0))
                .wav(0.32),
            Noise::BirdA => {
                let mut k = c(0.95);
                for (at, a, b) in [(0.0, 3100.0, 3900.0), (0.17, 3900.0, 3200.0), (0.33, 3300.0, 4300.0), (0.5, 4300.0, 3500.0)] {
                    k = k.tone(at, 0.12, 0.8, Sine, slide(a, b), swell);
                }
                k.room(0.3, 1.0).wav(0.14)
            }
            Noise::BirdB => c(1.1)
                .tone(0.0, 0.28, 0.8, Sine, slide(2500.0, 2380.0), swell)
                .tone(0.4, 0.5, 0.8, Sine, |u| 2050.0 + 60.0 * (u * 40.0).sin(), swell)
                .room(0.3, 1.2)
                .wav(0.13),
            Noise::BirdC => {
                let mut k = c(1.1);
                for n in 0..7 {
                    k = k.tone(n as f32 * 0.09, 0.06, 0.7, Sine, slide(4600.0 - n as f32 * 130.0, 3700.0), swell);
                }
                k.room(0.25, 0.9).wav(0.12)
            }
            Noise::Gull => {
                let mut k = c(1.7);
                for (at, f) in [(0.0, 1250.0), (0.45, 1320.0), (0.85, 1180.0)] {
                    k = k.tone(at, 0.36, 0.8, Reed, move |u| f * (1.0 + 0.35 * swell(u) - 0.2 * u), swell);
                }
                k.dark(3000.0).room(0.4, 1.5).wav(0.16)
            }
            Noise::Owl => c(1.9)
                .tone(0.0, 0.32, 0.8, Sine, slide(420.0, 390.0), swell)
                .tone(0.55, 0.2, 0.7, Sine, |_| 400.0, swell)
                .tone(0.8, 0.8, 0.9, Sine, |u| 405.0 + 7.0 * (u * 30.0).sin(), swell)
                .room(0.5, 1.8)
                .wav(0.22),
        }
    }
}

/// Trois cuivres à l'accord, et un tambour dessous.
fn fanfare(mut k: Clip, notes: &[(f32, f32, f32)]) -> Clip {
    for (at, long, note) in notes {
        for (up, amp) in [(0.0, 0.6), (4.0, 0.4), (7.0, 0.42), (12.0, 0.3)] {
            let f = hz(note + up);
            k = k.tone(
                *at,
                *long,
                amp,
                Saw,
                move |u| f * (1.0 - 0.02 * (-u * 30.0).exp()),
                |u| hold(u) * (u * 24.0).min(1.0) * (1.0 - 0.35 * u),
            );
        }
        k = k.tone(*at, 0.35, 0.9, Sine, |u| 130.0 * 0.45_f32.powf(u), ping);
    }
    k.dark(2600.0).room(0.35, 1.5)
}

/// Une phrase baragouinée : le texte donne la mélodie, le personnage donne la voix.
pub fn babble(voice: u32, child: bool, text: &str) -> Vec<u8> {
    const STEPS: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
    let letters: Vec<char> = text.chars().collect();
    let count = letters.len().div_ceil(4).clamp(2, 11);
    // Répartit les voix sans que deux voisins se ressemblent.
    let seat = (voice as f32 * 0.618_034).fract();
    let base = if child { 430.0 * (seat * 0.45).exp2() } else { 165.0 * (seat * 0.9).exp2() };
    let blip = if child { 0.07 } else { 0.085 };
    let asks = text.trim_end().ends_with('?');
    let loud = if text.contains('!') { 1.25 } else { 1.0 };
    let mut clip = Clip::new(count as f32 * blip * 1.9 + 0.2, voice);
    let mut at = 0.01;
    for k in 0..count {
        let c = letters.get((k * 4) % letters.len().max(1)).map_or(0, |c| *c as u32);
        let last = k == count - 1;
        let degree = if last && asks { 4 } else { ((c as usize) + k * 3) % if last { 2 } else { 5 } };
        let f = base * (STEPS[degree] / 12.0).exp2();
        let up = if last && asks { 0.25 } else { 0.05 };
        // La voyelle : un peu plus ouverte ou plus fermée selon la lettre.
        let open = 0.25 + (c % 5) as f32 * 0.12;
        clip = clip.tone(at, blip * 1.15, 0.8 * loud, Reed, move |u| f * (0.95 + up * u), swell);
        clip = clip.tone(at, blip * 1.15, open * loud, Tri, move |u| f * 2.0 * (0.95 + up * u), swell);
        // Une espace est une respiration entre deux mots.
        at += blip * if letters.get(k * 4 + 3) == Some(&' ') { 1.8 } else { 1.2 };
    }
    clip.dark(if child { 2600.0 } else { 1500.0 }).wav(0.3 * loud)
}

#[cfg(test)]
mod tests {
    use super::super::synth::RATE;
    use super::*;

    fn samples(wav: &[u8]) -> Vec<f32> {
        wav[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32_767.0).collect()
    }

    #[test]
    fn every_noise_is_heard_and_clean() {
        for n in Noise::ALL.iter().filter(|n| super::super::takes::recorded(**n).is_empty()) {
            let s = samples(&n.make());
            let peak = s.iter().fold(0.0_f32, |a, v| a.max(v.abs()));
            assert!(s.iter().all(|v| v.is_finite()) && (0.05..1.0).contains(&peak), "{n:?} : crête {peak}");
            if !Noise::LOOPS.contains(n) && !crate::karts::FLAIRS.iter().any(|f| f.motor == *n) {
                // Aucun claquement à la fin.
                let end = s[s.len().saturating_sub(40)..].iter().fold(0.0_f32, |a, v| a.max(v.abs()));
                assert!(end < peak * 0.12, "{n:?} finit sec : {end} pour {peak}");
            }
        }
    }

    /// La hauteur d'un passage, par ressemblance avec lui-même un peu plus loin.
    fn pitch(s: &[f32], lo: f32, hi: f32) -> f32 {
        let like = |lag: usize| s.iter().zip(&s[lag..]).map(|(a, b)| a * b).sum::<f32>() / (s.len() - lag) as f32;
        let lags = (RATE / hi) as usize..(RATE / lo) as usize;
        RATE / lags.max_by(|a, b| like(*a).total_cmp(&like(*b))).unwrap_or(1) as f32
    }

    /// Ce qu'il y a de force entre deux instants.
    fn force(s: &[f32], from: f32, to: f32) -> f32 {
        let part = &s[(from * RATE) as usize..(to * RATE) as usize];
        (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt()
    }

    #[test]
    fn the_ring_sings_its_four_notes() {
        let s = samples(&Noise::Motif.make());
        for (at, up) in [(0.2, 0.0), (0.7, 3.0), (1.1, 10.0), (2.0, 8.0)] {
            let got = pitch(&s[(at * RATE) as usize..((at + 0.16) * RATE) as usize], 70.0, 330.0);
            // À l'octave près : c'est la note qui compte.
            let off = (12.0 * (got / hz(40.0 + up)).log2()).rem_euclid(12.0);
            assert!(off.min(12.0 - off) < 0.6, "à {at} s : {got} Hz, à {off} demi-tons");
        }
    }

    #[test]
    fn the_ring_is_heard_when_it_moves() {
        let iris = samples(&Noise::Iris.make());
        assert!(force(&iris, 1.39, 1.5) > 1.5 * force(&iris, 0.6, 1.3), "la dernière lame ferme");
        let rise = samples(&Noise::Rise.make());
        assert!(force(&rise, 2.3, 2.7) > 4.0 * force(&rise, 0.2, 0.8), "le septième monte");
        assert!(force(&rise, 2.85, 2.95) < 0.05 * force(&rise, 2.3, 2.7), "et s'arrête net");
        let vortex = samples(&Noise::Vortex.make());
        assert!(force(&vortex, 0.05, 0.4) > 3.0 * force(&vortex, 2.2, 3.0), "il jaillit, puis se calme");
        // Entre deux coups du facteur, il y a un quart de seconde : le premier doit s'être tu.
        let rap = samples(&Noise::Rap.make());
        assert!(force(&rap, 0.2, 0.25) < 0.12 * force(&rap, 0.0, 0.05));
    }

    #[test]
    fn babble_follows_the_text() {
        let short = babble(3, false, "Hé !");
        let long = babble(3, false, "Mes moutons ne mordent pas. Ils jugent.");
        assert!(long.len() > short.len() * 2);
        assert_eq!(babble(3, false, "Oh !"), babble(3, false, "Oh !"));
        babble(0, true, "");
    }
}
