//! Des voix de synthèse : le chœur de la pierre noire, ses musiques, et le gardien qui chante de plus en plus lentement.
//! Tout est composé ici, sauf la mélodie d'« Au clair de la lune », qui est à tout le monde depuis le XVIIIᵉ siècle.

use std::f32::consts::TAU;

use world::noise::{Dice, mix, smooth};

use super::noises::Noise;
use super::synth::{Clip, RATE, Wave, hz, ping, swell};

/// Une voyelle : trois bosses dans le spectre, chacune une fréquence, une force et une largeur.
type Vowel = [(f32, f32, f32); 3];
const A: Vowel = [(720.0, 1.0, 130.0), (1240.0, 0.55, 140.0), (2600.0, 0.22, 220.0)];
const O: Vowel = [(430.0, 1.0, 95.0), (860.0, 0.45, 120.0), (2500.0, 0.08, 220.0)];
const OU: Vowel = [(310.0, 1.0, 80.0), (720.0, 0.16, 110.0), (2300.0, 0.03, 220.0)];
const E: Vowel = [(400.0, 1.0, 90.0), (1420.0, 0.36, 140.0), (2300.0, 0.2, 200.0)];
const AI: Vowel = [(560.0, 1.0, 105.0), (1780.0, 0.42, 150.0), (2520.0, 0.26, 200.0)];
const U: Vowel = [(290.0, 1.0, 75.0), (1850.0, 0.24, 140.0), (2250.0, 0.2, 180.0)];
const AN: Vowel = [(600.0, 1.0, 120.0), (930.0, 0.6, 130.0), (2600.0, 0.12, 220.0)];

const SIZE: usize = 1024;

/// Une période de cette voyelle, à cette hauteur.
fn period(note: f32, vowel: &Vowel, dice: &mut Dice) -> Vec<f32> {
    let f0 = hz(note);
    let most = (5200.0 / f0).clamp(2.0, 90.0) as usize;
    let parts: Vec<(f32, f32)> = (1..=most)
        .map(|h| {
            let f = f0 * h as f32;
            let bump: f32 = vowel.iter().map(|(at, force, wide)| force / (1.0 + ((f - at) / wide).powi(2))).sum();
            ((0.05 + bump) / (h as f32).sqrt(), dice.next() * TAU)
        })
        .collect();
    let force = parts.iter().map(|p| p.0 * p.0).sum::<f32>().sqrt();
    (0..=SIZE)
        .map(|k| {
            let x = (k % SIZE) as f32 / SIZE as f32 * TAU;
            parts.iter().enumerate().map(|(h, (a, p))| a * (x * (h + 1) as f32 + p).sin()).sum::<f32>() / force
        })
        .collect()
}

/// Une voix qui tient une note, d'une voyelle vers une autre. `pitch` et `shape` suivent `u`, de 0 à 1.
struct Sung<'a> {
    at: f32,
    long: f32,
    amp: f32,
    vowels: [&'a Vowel; 2],
    /// Le vibrato, en demi-tons.
    shake: f32,
}

fn sing(clip: &mut Clip, dice: &mut Dice, s: Sung, pitch: impl Fn(f32) -> f32, shape: impl Fn(f32) -> f32) {
    let from = (s.at * RATE) as usize;
    let n = ((s.long * RATE) as usize).min(clip.data.len().saturating_sub(from));
    let [a, b] = s.vowels.map(|v| period(pitch(0.5), v, dice));
    let (rate, late) = (dice.range(4.6, 5.8), dice.next() * TAU);
    let (mut p, mut step) = (dice.next(), 0.0);
    for k in 0..n {
        let u = k as f32 / n as f32;
        // Une hauteur se recalcule bien assez souvent tous les seize échantillons.
        if k % 16 == 0 {
            let t = k as f32 / RATE;
            step = hz(pitch(u) + s.shake * (t * rate * TAU + late).sin() * smooth(0.1, 0.5, t)) / RATE;
        }
        p = (p + step).fract();
        let x = p * SIZE as f32;
        let (i, f) = (x as usize, x.fract());
        let read = |t: &[f32]| mix(t[i], t[i + 1], f);
        let soft = (k as f32 / (RATE * 0.012)).min(1.0) * ((n - k) as f32 / (RATE * 0.03)).min(1.0);
        clip.data[from + k] += mix(read(&a), read(&b), smooth(0.15, 0.85, u)) * shape(u) * s.amp * soft;
    }
}

/// Un nuage : des dizaines de voix serrées au quart de ton près autour de quelques notes, qui dérivent sans jamais se poser.
fn cloud(clip: &mut Clip, dice: &mut Dice, (at, long): (f32, f32), around: &[f32], voices: usize, amp: f32, shape: impl Fn(f32) -> f32) {
    for k in 0..voices {
        let home = around[k % around.len()] + dice.range(-1.1, 1.1);
        let (wide, turns, late) = (dice.range(0.2, 0.9), dice.range(0.6, 2.4), dice.next() * TAU);
        let vowels = [*dice.pick(&[&OU, &O, &A]), *dice.pick(&[&OU, &O, &A, &AN])];
        // Les aigus restent derrière.
        let amp = amp * dice.range(0.5, 1.0) * (1.0 - smooth(66.0, 86.0, home) * 0.65);
        // Chacun respire quand il veut : le chœur, lui, ne s'arrête jamais.
        let (breath, rest) = (dice.next(), dice.range(2.0, 3.6));
        let gasp = move |u: f32| 0.35 + 0.65 * (0.5 - 0.5 * ((u * long / rest + breath) * TAU).cos()).sqrt();
        let s = Sung { at, long, amp, vowels, shake: 0.12 };
        sing(clip, dice, s, |u| home + wide * (u * turns * TAU + late).sin(), |u| shape(u) * gasp(u));
    }
}

const GLOCK: &[(f32, f32, f32)] = &[(1.0, 1.0, 1.0), (2.76, 0.3, 0.3), (5.4, 0.12, 0.12)];

/// La petite valse du sabot : une note et sa durée, en temps ; puis la basse de chaque mesure.
const WALTZ: [(f32, f32); 13] = [
    (71.0, 2.0),
    (74.0, 1.0),
    (79.0, 1.5),
    (78.0, 0.5),
    (76.0, 1.0),
    (72.0, 1.0),
    (76.0, 1.0),
    (69.0, 1.0),
    (74.0, 3.0),
    (69.0, 1.0),
    (72.0, 1.0),
    (78.0, 1.0),
    (79.0, 3.0),
];
const BASS: [(f32, [f32; 2]); 6] =
    [(43.0, [59.0, 62.0]), (40.0, [59.0, 64.0]), (48.0, [60.0, 64.0]), (50.0, [57.0, 62.0]), (38.0, [57.0, 60.0]), (43.0, [59.0, 62.0])];

/// La valse, à partir de `at`, à tant de secondes le temps, transposée. `glass` : au verre plutôt qu'à l'accordéon.
fn waltz(mut c: Clip, at: f32, beat: f32, up: f32, amp: f32, glass: bool) -> Clip {
    let mut t = at;
    for (note, long) in WALTZ {
        let (f, s) = (hz(note + up), long * beat);
        c = c.bell(t, s + 1.2, amp * if glass { 0.8 } else { 0.42 }, f * 2.0, GLOCK);
        if !glass {
            // Deux lames à peine désaccordées : le musette est là.
            for off in [0.996, 1.005] {
                c = c.tone(t, s * 0.94, amp * 0.3, Wave::Reed, |_| f * off, |u| (u * 14.0).min(1.0) * (1.0 - 0.45 * u));
            }
        }
        t += s;
    }
    for (bar, (low, chord)) in BASS.into_iter().enumerate() {
        let t = at + bar as f32 * 3.0 * beat;
        c = c.pluck(t, beat * 2.4, amp * 0.9, low + up, 0.35);
        for k in [1.0, 2.0] {
            for note in chord {
                c = c.pluck(t + k * beat, beat * 0.9, amp * 0.3, note + up, 0.45);
            }
        }
    }
    c
}

/// Additionne deux morceaux de même longueur.
fn over(mut a: Clip, b: &Clip) -> Clip {
    a.data.iter_mut().zip(&b.data).for_each(|(a, b)| *a += b);
    a
}
/// Coupe net après cet instant, le temps de ne pas claquer.
fn cut(mut c: Clip, at: f32) -> Clip {
    for (k, v) in c.data.iter_mut().enumerate() {
        *v *= 1.0 - smooth(at - 0.03, at + 0.03, k as f32 / RATE);
    }
    c
}

/// L'aube, à la seconde près : voir `eggs::monolith::dawn`, qui la met en images.
fn dawn(seed: u32) -> Clip {
    let dice = &mut Dice::new(seed);
    // Le nuage monte dans le noir, puis s'efface devant un accord clair : le soleil est sur la pierre.
    let mut dark = Clip::new(26.0, seed);
    cloud(&mut dark, dice, (0.0, 8.2), &[52.0, 57.0, 58.0, 63.0, 64.0, 69.0], 30, 0.05, |u| {
        smooth(0.0, 0.8, u) * (1.0 - smooth(0.83, 1.0, u))
    });
    dark = dark.tone(0.0, 12.0, 0.2, Wave::Sine, |_| hz(28.0), |u| smooth(0.0, 0.5, u) * (1.0 - smooth(0.6, 1.0, u)));
    for (k, note) in [40.0, 47.0, 56.0, 59.0, 63.0, 66.0, 68.0, 71.0, 75.0].into_iter().enumerate() {
        for _ in 0..2 {
            let s = Sung { at: 5.6 + k as f32 * 0.13, long: 6.0, amp: 0.085, vowels: [&O, &A], shake: 0.16 };
            let off = dice.range(-0.07, 0.07);
            sing(&mut dark, dice, s, |_| note + off, |u| smooth(0.0, 0.24, u) * (1.0 - smooth(0.42, 1.0, u)));
        }
    }
    dark = dark.bell(7.0, 6.0, 0.3, hz(64.0), &[(1.0, 1.0, 1.0), (2.0, 0.5, 0.7), (3.01, 0.35, 0.5), (4.2, 0.2, 0.3)]);
    // Les poules réfléchissent : quelques cordes pincées qui cherchent, puis qui trouvent.
    for (t, note) in [(8.3, 64.0), (8.62, 66.0), (9.2, 63.0), (9.85, 64.0), (10.15, 70.0), (10.75, 71.0), (11.1, 75.0)] {
        dark = dark.pluck(t, 0.8, 0.3, note, 0.5);
    }
    for k in 0..12 {
        dark = dark.pluck(
            12.0 + k as f32 * 0.125,
            0.5,
            0.2 + 0.012 * k as f32,
            64.0 + [0.0, 2.0, 4.0, 7.0][k % 4] + 12.0 * (k / 4) as f32,
            0.6,
        );
    }
    // L'os monte, tourne, et tout monte avec lui… jusqu'au raccord.
    cloud(&mut dark, dice, (13.4, 4.0), &[52.0, 59.0, 64.0, 66.0, 71.0, 76.0], 22, 0.06, |u| u * u + 0.05);
    dark = dark.hiss(13.4, 3.6, 0.5, |u| (380.0 + 2400.0 * u * u, 2.2), |u| (0.1 + u) * (0.5 + 0.5 * (u * 3.6 * 1.5 * TAU).sin()));
    let dark = cut(dark.room(0.5, 2.8), 17.0);

    // Là-haut, rien ne fait de bruit. Alors un orchestre s'en charge.
    let mut light = waltz(Clip::new(26.0, seed + 1), 17.45, 0.345, 0.0, 0.3, false);
    cloud(&mut light, dice, (23.0, 3.0), &[64.0, 71.0, 75.0, 78.0], 14, 0.035, swell);
    for (k, note) in [88.0, 95.0, 90.0, 99.0, 92.0].into_iter().enumerate() {
        light = light.bell(23.6 + k as f32 * 0.31, 1.0, 0.1, hz(note), GLOCK);
    }
    cut(over(light.room(0.35, 1.8), &dark), 25.9)
}

/// Le voyage : ses trois paysages, puis la lumière.
fn trip(seed: u32) -> Clip {
    let dice = &mut Dice::new(seed);
    let mut c = Clip::new(22.4, seed);
    // Des rubans : une course d'arpèges.
    let beat = 0.113;
    for k in 0..62 {
        let at = 0.4 + k as f32 * beat;
        let root = [52.0, 52.0, 55.0, 50.0][k / 16];
        let note = root + [0.0, 7.0, 12.0, 14.0, 19.0, 14.0, 12.0, 7.0][k % 8] + if k % 16 > 7 { 12.0 } else { 0.0 };
        let force = smooth(0.0, 12.0, k as f32) * (1.0 - smooth(54.0, 62.0, k as f32));
        c = c.tone(at, 0.2, 0.17 * force, Wave::Tri, move |_| hz(note), ping).pluck(at, 0.5, 0.24 * force, note, 0.7);
        if k % 8 == 0 {
            c = c.tone(at, 0.5, 0.4 * force, Wave::Sine, move |u| hz(root - 24.0) * (1.0 + 0.6 * (-u * 30.0).exp()), ping);
        }
    }
    cloud(&mut c, dice, (0.0, 8.4), &[52.0, 59.0, 62.0, 64.0, 67.0], 20, 0.035, swell);
    c = c.hiss(0.0, 8.0, 0.22, |u| (500.0 + 900.0 * (u * 5.0).sin().abs(), 1.4), swell);
    // La nappe à carreaux : la valse du sabot, au galop.
    c = waltz(c, 7.7, 0.2, 5.0, 0.2, false);
    c = waltz(c, 11.3, 0.17, 7.0, 0.2, false);
    // La nuit : la même, au verre, et si lente qu'on hésite à la reconnaître.
    cloud(&mut c, dice, (13.6, 7.6), &[43.0, 50.0, 55.0, 59.0, 62.0], 18, 0.045, swell);
    for (k, (note, _)) in WALTZ.into_iter().take(8).enumerate() {
        c = c.bell(14.6 + k as f32 * 0.52, 2.4, 0.15, hz(note + 12.0), GLOCK);
    }
    // Puis la lumière, et plus rien.
    for note in [47.0, 54.0, 59.0, 63.0, 66.0, 71.0, 78.0] {
        for _ in 0..2 {
            let off = dice.range(-0.08, 0.08);
            let s = Sung { at: 18.2, long: 4.1, amp: 0.075, vowels: [&OU, &A], shake: 0.14 };
            sing(&mut c, dice, s, |_| note + off, |u| u * u);
        }
    }
    c = c.hiss(18.4, 3.8, 0.45, |u| (900.0 + 5200.0 * u * u, 0.8), |u| u * u * u);
    cut(c.room(0.4, 2.2), 22.0)
}

/// Un vers d'« Au clair de la lune », de plus en plus lent, de plus en plus grave. Le dernier n'en finit pas de finir.
fn verse(k: usize, seed: u32) -> Clip {
    let dice = &mut Dice::new(seed);
    let (down, beat) = [(0.0, 0.37), (-2.4, 0.47), (-6.0, 0.64), (-11.0, 0.86)][k];
    let first = [0.0, 0.0, 0.0, 2.0, 4.0, 2.0];
    let (tune, words): ([f32; 6], [&Vowel; 6]) = [
        (first, [&O, &AI, &E, &A, &U, &E]),
        (first, [&AI, &E, &A, &A, &U, &E]),
        ([2.0, 2.0, 2.0, 2.0, -3.0, -3.0], [&A, &AN, &AI, &AI, &O, &E]),
        (first, [&OU, &E, &A, &A, &O, &O]),
    ][k];
    let end = if k == 3 { 2.6 } else { 0.6 };
    let mut c = Clip::new(beat * 8.0 + end + 0.6, seed);
    let mut at = 0.05;
    for n in 0..6 {
        let last = n == 5;
        let long = beat * if n < 4 { 1.0 } else { 2.0 } + if last { end } else { 0.0 };
        let note = 50.0 + down + tune[n];
        // La voix s'use : elle chevrote, puis coule comme un disque que l'on arrête.
        let sag = move |u: f32| if last && k == 3 { -26.0 * u * u } else { -0.5 * k as f32 * u * u };
        let shake = 0.1 + 0.16 * k as f32;
        let words = [words[n]; 2];
        sing(
            &mut c,
            dice,
            Sung { at, long: long * 0.96, amp: 0.5, vowels: words, shake },
            |u| note + sag(u),
            |u| (u * 9.0).min(1.0) * if last { 1.0 - u * u } else { 1.0 - 0.3 * u },
        );
        // Un moteur la double une octave plus bas : c'est une machine, après tout.
        c = c.tone(at, long * 0.96, 0.1, Wave::Reed, |u| hz(note - 12.0 + sag(u)), |u| (u * 9.0).min(1.0) * (1.0 - u));
        at += long;
    }
    c.dark(2600.0 - 420.0 * k as f32).room(0.25, 1.3)
}

/// Les sons de la pierre noire et de ce qu'il y a derrière.
pub fn make(noise: Noise, seed: u32) -> Vec<u8> {
    let c = |seconds: f32| Clip::new(seconds, seed);
    let dice = &mut Dice::new(seed);
    match noise {
        Noise::Choir => {
            let mut k = c(13.5);
            cloud(&mut k, dice, (0.0, 13.5), &[45.0, 52.0, 57.0, 58.0, 63.0, 64.0, 69.0, 76.0], 40, 0.05, |_| 1.0);
            k.room(0.5, 2.6).looped(1.5).wav(0.5)
        }
        Noise::Dawn => dawn(seed).wav(0.8),
        Noise::Trip => trip(seed).wav(0.8),
        Noise::Swallow => {
            let mut k = c(2.6);
            for note in [52.0, 59.0, 63.0, 66.0, 70.0] {
                let s = Sung { at: 0.0, long: 1.5, amp: 0.2, vowels: [&A, &OU], shake: 0.1 };
                sing(&mut k, dice, s, |u| note + 7.0 - 19.0 * u * u, |u| (u * 5.0).min(1.0) * (1.0 - u * u));
            }
            k.tone(0.7, 0.8, 0.7, Wave::Sine, |u| hz(45.0 - 19.0 * u), ping).room(0.6, 2.2).wav(0.6)
        }
        // La chambre : une soufflerie, une horloge qui compte à l'envers, et une cuillère.
        Noise::Later => {
            let mut k = c(8.5)
                .tone(0.0, 8.5, 0.05, Wave::Sine, |_| 100.0, |_| 1.0)
                .tone(0.0, 8.5, 0.03, Wave::Sine, |_| 151.0, |_| 1.0)
                .hiss(0.0, 8.5, 0.05, |_| (340.0, 0.7), |_| 1.0);
            for n in 0..9 {
                let f = if n % 2 == 0 { 1650.0 } else { 2180.0 };
                k = k.bell(n as f32, 0.12, 0.16, f, &[(1.0, 1.0, 0.3), (1.7, 0.6, 0.2)]);
            }
            for t in [2.45, 5.3, 5.62] {
                k = k.bell(t, 0.5, 0.06, 3150.0, &[(1.0, 1.0, 0.6), (2.4, 0.4, 0.3)]);
            }
            k.room(0.3, 0.9).looped(0.5).wav(0.3)
        }
        // Le tableau à volets : une rafale de petites claques.
        Noise::Flap => {
            let mut k = c(0.6);
            for n in 0..5 {
                k = k.hiss(n as f32 * 0.055, 0.05, 0.7, |_| (1900.0, 1.1), ping).bell(
                    n as f32 * 0.055,
                    0.05,
                    0.2,
                    700.0,
                    &[(1.0, 1.0, 0.4)],
                );
            }
            k.room(0.2, 0.5).wav(0.3)
        }
        Noise::Unplug => c(1.1)
            .hiss(0.0, 0.07, 1.0, |_| (1300.0, 1.4), ping)
            .bell(0.0, 0.4, 0.6, 210.0, &[(1.0, 1.0, 0.5), (2.3, 0.5, 0.3), (4.1, 0.3, 0.2)])
            .tone(0.06, 0.9, 0.4, Wave::Tri, |u| 520.0 * (0.16_f32).powf(u), |u| 1.0 - u)
            .room(0.3, 1.0)
            .wav(0.5),
        Noise::Verse1 | Noise::Verse2 | Noise::Verse3 | Noise::Verse4 => verse(noise as usize - Noise::Verse1 as usize, seed).wav(0.6),
        Noise::Hinge => {
            let mut k = c(4.2).hiss(0.0, 1.8, 0.3, |u| (240.0 + 300.0 * u, 1.2), swell);
            for (n, note) in [59.0, 64.0, 68.0, 71.0, 75.0].into_iter().enumerate() {
                let s = Sung { at: 0.35 + n as f32 * 0.12, long: 3.0, amp: 0.16, vowels: [&OU, &A], shake: 0.12 };
                sing(&mut k, dice, s, |_| note, swell);
            }
            k.room(0.5, 2.2).wav(0.45)
        }
        Noise::Tok => c(0.35)
            .bell(0.0, 0.2, 1.0, 640.0, &[(1.0, 1.0, 0.35), (2.6, 0.5, 0.2)])
            .hiss(0.0, 0.03, 0.6, |_| (2400.0, 1.0), ping)
            .room(0.2, 0.5)
            .wav(0.5),
        Noise::Pop => c(0.4)
            .tone(0.0, 0.07, 1.0, Wave::Sine, |u| 420.0 + 1500.0 * u, |u| 1.0 - u)
            .hiss(0.03, 0.12, 0.4, |_| (5200.0, 1.0), ping)
            .bell(0.05, 0.3, 0.3, 2093.0, &[(1.0, 1.0, 0.7)])
            .wav(0.4),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(wav: &[u8]) -> Vec<f32> {
        wav[44..].chunks(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_767.0).collect()
    }
    fn force(s: &[f32], from: f32, to: f32) -> f32 {
        let part = &s[(from * RATE) as usize..(to * RATE) as usize];
        (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt()
    }
    /// La hauteur d'une voix : là où elle se ressemble le plus à elle-même.
    fn note(s: &[f32], at: f32, near: f32) -> f32 {
        let part = &s[(at * RATE) as usize..][..4096];
        let alike = |lag: usize| part.windows(lag + 1).map(|w| w[0] * w[lag]).sum::<f32>() / (part.len() - lag) as f32;
        let lags = (RATE / hz(near + 4.0)) as usize..(RATE / hz(near - 4.0)) as usize;
        let best = lags.max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
        69.0 + 12.0 * (RATE / best as f32 / 440.0).log2()
    }

    #[test]
    fn the_dawn_falls_silent_when_the_bone_becomes_something_else() {
        let s = samples(&make(Noise::Dawn, 3));
        assert!((s.len() as f32 / RATE - game::eggs::monolith::SHOW).abs() < 0.1);
        let (climb, void, waltz) = (force(&s, 16.0, 16.9), force(&s, 17.1, 17.4), force(&s, 18.0, 23.0));
        assert!(void < climb * 0.05, "le raccord se fait dans le silence : {void} après {climb}");
        assert!(waltz > 0.02 && force(&s, 6.8, 8.0) > force(&s, 1.0, 2.0) * 2.0, "le soleil arrive en force");
    }

    #[test]
    fn the_trip_ends_when_the_light_takes_over() {
        let s = samples(&make(Noise::Trip, 3));
        assert!((s.len() as f32 / RATE - game::eggs::monolith::RIDE).abs() < 0.6);
        for t in [1.0, 5.0, 9.0, 13.0, 16.0, 20.0] {
            assert!(force(&s, t, t + 1.0) > 0.015, "un trou à {t} s");
        }
        assert!(force(&s, 22.05, 22.35) < 0.004);
    }

    #[test]
    fn he_sings_the_right_tune_lower_every_time() {
        // Do do do ré mi : les cinq premières notes, prises au milieu de chacune.
        for (k, down) in [(0, 0.0), (1, -2.4)] {
            let s = samples(&verse(k, 5).wav(0.6));
            let beat = [0.37, 0.47][k];
            for (n, up) in [0.0, 0.0, 0.0, 2.0, 4.0].into_iter().enumerate() {
                let want = 50.0 + down + up;
                let got = note(&s, 0.05 + beat * (n as f32 + 0.45), want);
                assert!((got - want).abs() < 0.8, "vers {k}, note {n} : {got} au lieu de {want}");
            }
        }
        let long: Vec<usize> = (0..4).map(|k| verse(k, 5).data.len()).collect();
        assert!(long.windows(2).all(|w| w[1] > w[0]), "de plus en plus lent : {long:?}");
    }
}
