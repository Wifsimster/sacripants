//! L'air du large, joué en direct : plus la bête est proche, plus il presse.
//!
//! Le motif est à nous, et il boite : sept temps, une note grave, un triton, des trous. De très loin, on n'en entend que deux
//! notes. Quand l'aileron est en carton, c'est un tuba qui s'applique, et il finit par se dégonfler.

use std::f32::consts::TAU;
use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

use bevy::audio::{AddAudioSource, ChannelCount, Decodable, PlaybackMode, SampleRate, Source};
use bevy::prelude::*;

use super::gain;
use super::synth::{RATE, Room, Sieve, Wave, hz};
use crate::menu::Menu;
use crate::settings::Settings;

/// À chaque temps : combien de demi-tons au-dessus de la note grave, et à partir de quelle proximité elle se joue.
const MOTIF: [Option<(f32, f32)>; 7] =
    [Some((0.0, 0.0)), None, Some((6.0, 0.0)), Some((0.0, 0.34)), None, Some((-2.0, 0.5)), Some((3.0, 0.2))];
/// Le ré le plus grave d'une contrebasse.
const LOW: f32 = 38.0;

/// Ce que la scène demande, de 0 à 1 : à quel point la bête est proche, la force, et combien l'air se dégonfle.
#[derive(Clone, Copy)]
pub struct Score {
    pub near: f32,
    pub loud: f32,
    pub sour: f32,
    pub tuba: bool,
}

/// À redire à chaque image. Sans demande, l'orchestre s'arrête net.
#[derive(Resource, Default)]
pub struct Menace(Option<Score>);

impl Menace {
    pub fn play(&mut self, score: Score) {
        self.0 = Some(score);
    }
}

pub fn plug(app: &mut App) {
    app.init_resource::<Menace>().add_audio_source::<Air>().add_systems(PostUpdate, conduct);
}

/// La partition, telle que la carte son la relit sans cesse : proximité, force, dégonflement.
#[derive(Default)]
struct Wire([AtomicU32; 3]);

impl Wire {
    fn set(&self, s: Score) {
        for (to, v) in self.0.iter().zip([s.near, s.loud, s.sour]) {
            to.store(v.to_bits(), Relaxed);
        }
    }
    fn get(&self) -> [f32; 3] {
        self.0.each_ref().map(|v| f32::from_bits(v.load(Relaxed)))
    }
}

#[derive(Clone)]
struct Voice {
    hz: f32,
    phases: [f32; 3],
    age: f32,
    lasts: f32,
    force: f32,
}

#[derive(Asset, TypePath, Clone)]
struct Air {
    wire: Arc<Wire>,
    tuba: bool,
    voices: Vec<Voice>,
    /// Temps joués, et ce qu'il reste du temps en cours, en échantillons.
    beats: usize,
    left: f32,
    /// Ce que l'on entend rejoint en douceur ce qui est demandé, sinon cela claque.
    now: [f32; 3],
    dark: Sieve,
    room: Room,
}

impl Air {
    fn new(wire: Arc<Wire>, tuba: bool) -> Self {
        let now = [wire.get()[0], 0.0, 0.0];
        Self { wire, tuba, voices: vec![], beats: 0, left: 0.0, now, dark: Sieve::default(), room: Room::new(1.1) }
    }

    /// Ce que dure un temps, en secondes.
    fn beat(near: f32) -> f32 {
        0.46 * (0.105_f32 / 0.46).powf(near.clamp(0.0, 1.0))
    }

    /// Les notes de ce temps-ci : hauteur et force.
    fn strike(&self) -> Vec<(f32, f32)> {
        let near = self.now[0];
        let (bar, k) = (self.beats / MOTIF.len(), self.beats % MOTIF.len());
        let mut out = vec![];
        if let Some((up, from)) = MOTIF[k]
            && near >= from
        {
            let accent = if k == 0 { 1.0 } else { 0.8 };
            // Le tuba rate son triton une mesure sur deux.
            let slip = if self.tuba && up == 6.0 && bar % 2 == 1 { 1.0 } else { 0.0 };
            out.push((LOW + up + slip, accent));
            if near > 0.55 && !self.tuba {
                out.push((LOW + up + 12.0, accent * 0.7 * ((near - 0.55) / 0.2).min(1.0)));
            }
        }
        // Tout près, les aigus poignardent à contretemps.
        if near > 0.8 && !self.tuba && matches!(k, 1 | 4) {
            out.extend([24.0, 30.0, 35.0].map(|up| (LOW + up, 0.34)));
        }
        out
    }
}

impl Iterator for Air {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        for (k, (now, to)) in self.now.iter_mut().zip(self.wire.get()).enumerate() {
            let reach = [0.3, 0.012, 0.05][k];
            *now += (to - *now) / (RATE * reach);
        }
        let [near, loud, sour] = self.now;
        if self.left <= 0.0 {
            let beat = Self::beat(near) * (1.0 + sour);
            self.voices.retain(|v| v.age < v.lasts);
            for (note, force) in self.strike() {
                // Loin, la note traîne ; près, l'archet mord.
                let lasts = (beat * 1.9).clamp(0.16, 0.8);
                self.voices.push(Voice { hz: hz(note), phases: [0.0, 0.37, 0.71], age: 0.0, lasts, force });
            }
            self.left += beat * RATE;
            self.beats += 1;
        }
        self.left -= 1.0;
        let bend = (-1.6 * sour).exp2() * (1.0 + 0.05 * sour * (self.left * 0.0011).sin());
        let mut sum = 0.0;
        for v in self.voices.iter_mut().filter(|v| v.age < v.lasts) {
            let u = v.age / v.lasts;
            let bow = (v.age / if self.tuba { 0.05 } else { 0.022 }).min(1.0) * (1.0 - u).powf(0.8);
            // Trois pupitres pas tout à fait d'accord.
            for (p, off) in v.phases.iter_mut().zip([1.0, 1.0045, 0.9948]) {
                let step = v.hz * bend * off / RATE;
                *p = (*p + step).fract();
                sum += if self.tuba { Wave::Reed } else { Wave::Saw }.at(*p, step) * bow * v.force * 0.24;
            }
            // Le bois de l'attaque : sans lui, les petites enceintes ne rendent rien de ces notes-là.
            sum += (v.age * v.hz * 4.0 * TAU).sin() * (-v.age * 38.0).exp() * v.force * 0.25;
            v.age += 1.0 / RATE;
        }
        let cut = if self.tuba { 620.0 } else { 380.0 + 2700.0 * near.powf(1.6) };
        let low = self.dark.pass(sum, cut, 0.8).0;
        let (a, b) = self.room.pass(low);
        Some(((low + (a + b) * 0.16) * 1.25).tanh() * loud)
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
        NonZero::new(RATE as u32).unwrap_or(NonZero::<u32>::MIN)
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

#[derive(Component)]
struct Orchestra;

fn conduct(
    mut commands: Commands,
    time: Res<Time>,
    (set, menu): (Res<Settings>, Res<Menu>),
    (mut menace, mut airs): (ResMut<Menace>, ResMut<Assets<Air>>),
    playing: Query<Entity, With<Orchestra>>,
    mut wire: Local<Option<Arc<Wire>>>,
    mut idle: Local<f32>,
) {
    if let Some(s) = menace.0.take().filter(|_| !menu.photo && set.sounds > 0) {
        *idle = 0.0;
        let wire = wire.get_or_insert_with(|| {
            let wire = Arc::new(Wire::default());
            wire.set(s);
            let how = PlaybackSettings { mode: PlaybackMode::Once, ..default() };
            commands.spawn((Orchestra, AudioPlayer(airs.add(Air::new(wire.clone(), s.tuba))), how));
            wire
        });
        wire.set(Score { loud: s.loud * gain(set.sounds) * 0.6, ..s });
    } else if let Some(w) = &*wire {
        w.0[1].store(0, Relaxed);
        *idle += time.delta_secs();
        // Le prochain air partira du début.
        if *idle > 0.3 {
            *wire = None;
            for e in &playing {
                commands.entity(e).despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Score = Score { near: 1.0, loud: 1.0, sour: 0.0, tuba: false };

    fn air(s: Score) -> Air {
        let wire = Arc::new(Wire::default());
        wire.set(s);
        Air::new(wire, s.tuba)
    }

    /// Les notes graves des premières mesures, et l'instant de chacune.
    fn line(near: f32) -> Vec<(f32, f32)> {
        let mut a = air(Score { near, ..FULL });
        let mut out = vec![];
        for k in 0..MOTIF.len() * 4 {
            a.beats = k;
            if let Some((note, _)) = a.strike().first().filter(|n| n.0 < LOW + 7.0) {
                out.push((*note, k as f32 * Air::beat(near)));
            }
        }
        out
    }

    /// La force d'une fréquence dans un son.
    fn at(data: &[f32], f: f32) -> f32 {
        let (mut a, mut b) = (0.0, 0.0);
        for (k, v) in data.iter().enumerate() {
            let p = k as f32 * f / RATE * TAU;
            a += v * p.cos();
            b += v * p.sin();
        }
        (a * a + b * b).sqrt() / data.len() as f32
    }

    #[test]
    fn the_tune_is_ours() {
        for near in [0.0, 0.3, 0.6, 1.0] {
            let notes = line(near);
            // Jamais deux notes voisines d'un demi-ton : cet air-là est à quelqu'un d'autre.
            assert!(notes.windows(2).all(|w| (w[0].0 - w[1].0).abs() != 1.0), "{notes:?}");
        }
        // De loin, deux notes espacées ; de près, une foule de notes serrées.
        let (far, close) = (line(0.0), line(1.0));
        assert_eq!(far.iter().map(|n| n.0).collect::<Vec<_>>()[..4], [38.0, 44.0, 38.0, 44.0]);
        assert!(far[1].1 - far[0].1 > 0.8 && far[2].1 - far[1].1 > 1.5);
        assert!(close.len() == 20 && close[19].1 < 3.2);
    }

    #[test]
    fn it_swells_then_stops_dead() {
        let loud = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let second = RATE as usize;
        let mut levels = vec![];
        for near in [0.0, 0.5, 1.0] {
            let s: Vec<f32> = air(Score { near, ..FULL }).take(second * 4).collect();
            assert!(s.iter().all(|v| v.is_finite() && v.abs() < 1.0));
            levels.push(loud(&s));
        }
        assert!(levels[0] > 0.03 && levels[0] < levels[1] && levels[1] < levels[2], "{levels:?}");
        let mut a = air(FULL);
        a.by_ref().take(second * 2).for_each(drop);
        a.wire.set(Score { loud: 0.0, ..FULL });
        let after: Vec<f32> = a.take(second / 2).collect();
        assert!(loud(&after[second / 10..]) < 0.001, "le silence doit être complet");
    }

    #[test]
    fn it_plays_the_note_it_says() {
        // Une fois la première note installée : un ré, sur ses harmoniques, et pas celles du mi.
        let s: Vec<f32> = air(Score { near: 0.0, ..FULL }).take((RATE * 0.6) as usize).skip((RATE * 0.1) as usize).collect();
        for n in [1.0, 2.0, 3.0] {
            let (own, other) = (at(&s, hz(LOW) * n), at(&s, hz(LOW + 2.0) * n));
            assert!(own > other * 3.0, "harmonique {n} : {own} contre {other}");
        }
    }
}
