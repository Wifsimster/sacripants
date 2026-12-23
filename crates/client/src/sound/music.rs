//! La musique : un petit orchestre de village, et les airs qu'il joue. Tous sont originaux.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use world::noise::Dice;

use super::synth::{RATE, Room, Sieve, hz, level, string, wav};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tune {
    /// La journée, et l'écran titre.
    Day,
    /// Quelqu'un vous court après.
    Chase,
    /// La lumière baisse : une valse musette.
    Evening,
    /// Un défi éclair.
    Flash,
    /// Sous la montagne.
    Cave,
    /// L'air de la journée, à la fête.
    Party,
    /// Trois cassettes de l'autoradio, comme on n'en fait plus : un générique de nuit, une console, un slow.
    Neon,
    Bits,
    Slow,
}

impl Tune {
    pub const ALL: [Tune; 9] =
        [Tune::Day, Tune::Chase, Tune::Evening, Tune::Flash, Tune::Cave, Tune::Party, Tune::Neon, Tune::Bits, Tune::Slow];

    pub fn make(self) -> Vec<u8> {
        match self {
            Tune::Day => day(116.0, false),
            Tune::Party => day(136.0, true),
            Tune::Chase => chase(),
            Tune::Evening => evening(),
            Tune::Flash => flash(),
            Tune::Cave => cave(),
            Tune::Neon => neon(),
            Tune::Bits => bits(),
            Tune::Slow => slow(),
        }
    }
}

// ------------------------------------------------------------ la partition

/// Une note de la mélodie : quand, combien de temps (en croches), quelle hauteur.
pub(super) type Note = (f32, f32, f32);

/// « D5:2 r:1 G#4:3 » : des notes et leur durée en croches ; `r` est un silence. Les barres ne servent qu'à se relire.
pub(super) fn read(text: &str) -> Vec<Note> {
    let mut at = 0.0;
    let mut out = vec![];
    for word in text.split_whitespace().filter(|w| *w != "|") {
        let (name, long) = word.split_once(':').unwrap_or((word, "1"));
        let long: f32 = long.parse().expect("durée");
        if name != "r" {
            let (letter, octave) = name.split_at(name.len() - 1);
            let octave: f32 = octave.parse().expect("octave");
            out.push((at, long, class(letter) + 12.0 * (octave + 1.0)));
        }
        at += long;
    }
    out
}

/// La hauteur d'une lettre dans l'octave.
fn class(name: &str) -> f32 {
    let base = match name.as_bytes()[0] {
        b'C' => 0.0,
        b'D' => 2.0,
        b'E' => 4.0,
        b'F' => 5.0,
        b'G' => 7.0,
        b'A' => 9.0,
        _ => 11.0,
    };
    base + name.matches('#').count() as f32 - name.matches('b').count() as f32
}

/// Un accord : sa basse, et ses notes au-dessus d'elle.
pub(super) fn chord(name: &str) -> (f32, &'static [f32]) {
    let cut = 1 + name[1..].chars().take_while(|c| "#b".contains(*c)).count();
    let kind: &[f32] = match &name[cut..] {
        "" => &[0.0, 4.0, 7.0],
        "m" => &[0.0, 3.0, 7.0],
        "7" => &[0.0, 4.0, 10.0],
        "m9" => &[0.0, 3.0, 7.0, 14.0],
        "9" => &[0.0, 4.0, 7.0, 14.0],
        "sus" => &[0.0, 5.0, 7.0],
        other => panic!("accord inconnu : {other}"),
    };
    (class(&name[..cut]), kind)
}

/// Une mesure par mot ; une virgule la coupe en deux.
pub(super) fn chords(text: &str) -> Vec<[&str; 2]> {
    text.split_whitespace()
        .filter(|w| *w != "|")
        .map(|w| {
            let (a, b) = w.split_once(',').unwrap_or((w, w));
            [a, b]
        })
        .collect()
}

/// Ramène une hauteur dans l'octave qui commence ici.
pub(super) fn near(class: f32, low: f32) -> f32 {
    low + (class - low).rem_euclid(12.0)
}

// ------------------------------------------------------------ les instruments

/// La bande : deux voies sèches et une qui part dans la réverbération. La fin se replie sur le début.
struct Tape {
    left: Vec<f32>,
    right: Vec<f32>,
    wet: Vec<f32>,
    /// Durée d'un temps, en secondes.
    beat: f32,
    dice: Dice,
}

impl Tape {
    fn new(bpm: f32, beats: f32, seed: u32) -> Self {
        let beat = 60.0 / bpm;
        let n = (beat * beats * RATE) as usize;
        Self { left: vec![0.0; n], right: vec![0.0; n], wet: vec![0.0; n], beat, dice: Dice::new(seed) }
    }

    /// Pose un son : `at` en temps, `seconds` de long, placé entre -1 (gauche) et 1 (droite).
    fn lay(&mut self, at: f32, seconds: f32, amp: f32, pan: f32, wet: f32, mut f: impl FnMut(f32) -> f32) {
        let n = self.left.len();
        let from = (at * self.beat * RATE) as usize;
        let (l, r) = (((pan + 1.0) * FRAC_PI_4).cos(), ((pan + 1.0) * FRAC_PI_4).sin());
        for k in 0..(seconds * RATE) as usize {
            let v = f(k as f32 / RATE) * amp;
            let i = (from + k) % n;
            self.left[i] += v * l;
            self.right[i] += v * r;
            self.wet[i] += v * wet;
        }
    }

    /// Corde pincée du bout du doigt : le pizzicato qui marche sur la pointe des pieds.
    fn pluck(&mut self, at: f32, note: f32, amp: f32, pan: f32, bright: f32) {
        let seconds = 0.75;
        let mut buf = vec![0.0; (seconds * RATE) as usize];
        string(&mut self.dice, note, bright, buf.len(), |k, v| buf[k] = v);
        let amp = amp * self.dice.range(0.85, 1.0);
        self.lay(at, seconds, amp, pan, 0.25, |t| buf[((t * RATE + 0.5) as usize).min(buf.len() - 1)] * (-t * 4.5).exp() * 2.2);
    }

    fn glock(&mut self, at: f32, note: f32, amp: f32, pan: f32) {
        let f = hz(note) * TAU;
        self.lay(at, 1.1, amp, pan, 0.5, |t| {
            (f * t).sin() * (-t * 4.5).exp()
                + 0.35 * (f * 2.76 * t).sin() * (-t * 13.0).exp()
                + 0.12 * (f * 5.4 * t).sin() * (-t * 30.0).exp()
        });
    }

    /// Lames de bois : sec et moqueur.
    fn xylo(&mut self, at: f32, note: f32, amp: f32, pan: f32) {
        let f = hz(note) * TAU;
        self.lay(at, 0.35, amp, pan, 0.3, |t| {
            (f * t).sin() * (-t * 15.0).exp()
                + 0.4 * (f * 3.0 * t).sin() * (-t * 38.0).exp()
                + 0.2 * (f * 6.2 * t).sin() * (-t * 80.0).exp()
        });
    }

    /// Quelqu'un siffle, les mains dans les poches.
    fn whistle(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32) {
        let long = beats * self.beat;
        let mut p = 0.0;
        let mut dice = self.dice.clone();
        let mut air = Sieve::default();
        self.lay(at, long, amp, pan, 0.55, |t| {
            let slide = 1.0 - 0.035 * (-t * 38.0).exp();
            let shake = 1.0 + 0.011 * (t * TAU * 5.6).sin() * (t * 4.0).min(1.0);
            let f = hz(note) * slide * shake;
            p = (p + f / RATE).fract();
            let breath = air.pass(dice.next() * 2.0 - 1.0, f, 9.0).1;
            let shape = (t * 26.0).min(1.0) * ((long - t) * 16.0).clamp(0.0, 1.0);
            ((p * TAU).sin() + 0.07 * (p * TAU * 2.0).sin() + breath * 0.16) * shape
        });
        self.dice.next();
    }

    /// Accordéon : trois anches à peine désaccordées.
    fn reed(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32) {
        let long = beats * self.beat;
        let f = hz(note);
        let mut p = [0.0, 0.33, 0.7_f32];
        self.lay(at, long, amp, pan, 0.35, |t| {
            let mut v = 0.0;
            for (p, off) in p.iter_mut().zip([0.9955, 1.0, 1.0052]) {
                *p = (*p + f * off / RATE).fract();
                let a = *p * TAU;
                v += a.sin() + 0.5 * (2.0 * a).sin() + 0.34 * (3.0 * a).sin() + 0.16 * (4.0 * a).sin() + 0.1 * (6.0 * a).sin();
            }
            v * 0.3 * (t * 38.0).min(1.0) * ((long - t) * 26.0).clamp(0.0, 1.0)
        });
    }

    /// Cuivre : l'éclat s'ouvre à l'attaque et se referme.
    fn brass(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32) {
        let long = beats * self.beat;
        let f = hz(note);
        let (mut p, mut soft) = ([0.0, 0.5_f32], Sieve::default());
        self.lay(at, long, amp, pan, 0.4, |t| {
            let mut v = 0.0;
            for (p, off) in p.iter_mut().zip([0.997, 1.003]) {
                *p = (*p + f * off / RATE).fract();
                v += 2.0 * *p - 1.0;
            }
            let open = f * (1.5 + 4.5 * (t * 30.0).min(1.0) * (-t * 3.0).exp());
            soft.pass(v * 0.5, open.min(7000.0), 0.8).0 * (t * 45.0).min(1.0) * ((long - t) * 20.0).clamp(0.0, 1.0)
        });
    }

    fn bass(&mut self, at: f32, note: f32, amp: f32) {
        let f = hz(note);
        let mut p = 0.0_f32;
        self.lay(at, 0.5, amp, 0.0, 0.05, |t| {
            p = (p + f / RATE).fract();
            let tri = 1.0 - 4.0 * (p - 0.5).abs();
            ((p * TAU).sin() * 0.8 + tri * 0.5) * (t * 220.0).min(1.0) * (-t * 6.0).exp() * ((0.5 - t) * 40.0).min(1.0)
        });
    }

    fn kick(&mut self, at: f32, amp: f32) {
        let mut p = 0.0;
        self.lay(at, 0.28, amp, 0.0, 0.05, |t| {
            p += (48.0 + 110.0 * (-t * 42.0).exp()) / RATE;
            (p * TAU).sin() * (-t * 13.0).exp() * ((0.28 - t) * 50.0).min(1.0)
        });
    }

    /// Tout ce qui frappe ou frotte : une bande de bruit, courte.
    fn tick(&mut self, at: f32, amp: f32, pan: f32, tone: f32, q: f32, life: f32) {
        let mut dice = self.dice.clone();
        let mut sieve = Sieve::default();
        self.lay(at, life, amp, pan, 0.15, |t| {
            sieve.pass(dice.next() * 2.0 - 1.0, tone, q).1 * (t * 900.0).min(1.0) * (-t * 5.0 / life).exp() * ((life - t) * 200.0).min(1.0)
        });
        self.dice.next();
    }
    fn shaker(&mut self, at: f32, amp: f32) {
        self.tick(at, amp, 0.4, 7200.0, 1.2, 0.055);
    }
    fn snare(&mut self, at: f32, amp: f32) {
        self.tick(at, amp, -0.1, 2100.0, 0.7, 0.13);
        self.kick(at, amp * 0.3);
    }
    /// Claquement de langue, horloge, bloc de bois.
    fn clack(&mut self, at: f32, amp: f32, pan: f32, tone: f32) {
        self.lay(at, 0.06, amp, pan, 0.3, |t| (tone * TAU * t).sin() * (-t * 75.0).exp());
    }
    /// Une nappe qui respire.
    fn pad(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32) {
        let long = beats * self.beat;
        let f = hz(note);
        self.lay(at, long, amp, pan, 0.8, |t| {
            let shape = (t / long * PI).sin().powi(2);
            ((TAU * f * 0.9975 * t).sin() + (TAU * f * 1.0025 * t).sin() + 0.25 * (TAU * f * 2.0 * t).sin()) * 0.45 * shape
        });
    }

    /// Synthétiseur : deux dents de scie qui se disputent, derrière un filtre qui s'ouvre d'un coup et se referme.
    fn synth(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32, (open, shut): (f32, f32)) {
        let long = beats * self.beat;
        let f = hz(note);
        let (mut p, mut soft) = ([0.0, 0.5_f32], Sieve::default());
        self.lay(at, long, amp, pan, 0.45, |t| {
            let shake = 1.0 + 0.006 * (t * TAU * 5.2).sin() * (t * 2.5 - 0.6).clamp(0.0, 1.0);
            let mut v = 0.0;
            for (p, off) in p.iter_mut().zip([0.9955, 1.0045]) {
                *p = (*p + f * off * shake / RATE).fract();
                v += 2.0 * *p - 1.0;
            }
            let cut = f * (1.2 + open * (-t * shut).exp());
            soft.pass(v * 0.5, cut.min(8000.0), 1.1).0 * (t * 160.0).min(1.0) * ((long - t) * 30.0).clamp(0.0, 1.0)
        });
    }
    /// La caisse claire de ces années-là : énorme, et coupée net.
    fn gate(&mut self, at: f32, amp: f32) {
        let mut dice = self.dice.clone();
        let mut sieve = Sieve::default();
        self.lay(at, 0.21, amp, 0.0, 0.7, |t| {
            sieve.pass(dice.next() * 2.0 - 1.0, 1900.0, 0.6).1 * (t * 900.0).min(1.0) * (1.0 - t * 2.2) * ((0.21 - t) * 140.0).min(1.0)
        });
        self.dice.next();
        self.kick(at, amp * 0.5);
    }
    /// Une voix de console : un carré, et rien autour.
    fn blip(&mut self, at: f32, beats: f32, note: f32, amp: f32, pan: f32) {
        let long = beats * self.beat;
        let f = hz(note);
        let mut p = 0.0_f32;
        self.lay(at, long, amp, pan, 0.08, |t| {
            p = (p + f / RATE).fract();
            ((p * TAU).sin() * 5.0).tanh() * (0.45 + 0.55 * (-t * 9.0).exp()) * (t * 400.0).min(1.0) * ((long - t) * 60.0).clamp(0.0, 1.0)
        });
    }
    /// Piano électrique : le marteau tinte, puis la note reste, ronde.
    fn keys(&mut self, at: f32, note: f32, amp: f32, pan: f32) {
        let f = hz(note) * TAU;
        self.lay(at, 2.2, amp, pan, 0.45, |t| {
            let ring = 1.4 * (-t * 3.2).exp() * (f * t).sin() + 0.35 * (-t * 14.0).exp() * (f * 14.0 * t).sin();
            (f * t + ring).sin() * (-t * 1.7).exp() * (t * 300.0).min(1.0) * ((2.2 - t) * 6.0).min(1.0)
        });
    }

    /// Pour l'autoradio : une seule voie, il n'a qu'un haut-parleur qui marche.
    fn cassette(self, seconds: f32, wet: f32) -> Vec<u8> {
        let both = self.mix(seconds, wet);
        let mut one: Vec<f32> = both.chunks(2).map(|c| c[0] + c[1]).collect();
        level(&mut one, 0.85);
        wav(&one, 1)
    }
    fn finish(self, seconds: f32, wet: f32, peak: f32) -> Vec<u8> {
        let mut out = self.mix(seconds, wet);
        level(&mut out, peak);
        wav(&out, 2)
    }

    /// Mixe et réverbère. La réverbération tourne deux fois : la seconde a déjà la queue de la première.
    fn mix(self, seconds: f32, wet: f32) -> Vec<f32> {
        let mut room = Room::new(seconds);
        let mut out = vec![0.0; self.left.len() * 2];
        for pass in 0..2 {
            for (k, x) in self.wet.iter().enumerate() {
                let (a, b) = room.pass(*x);
                if pass == 1 {
                    out[k * 2] = self.left[k] + a * wet;
                    out[k * 2 + 1] = self.right[k] + b * wet;
                }
            }
        }
        // Un compresseur très simple : les crêtes s'arrondissent, l'ensemble reste régulier.
        level(&mut out, 1.7);
        out.iter_mut().for_each(|v| *v = v.tanh());
        out
    }
}

// ------------------------------------------------------------ les airs

const DAY_A: &str = "D5 B4 G4 B4 D5:2 r D5 | E5 D5 B4 D5 G5:3 r | E5 G5 E5 C5 E5:2 D5 C5 | D5:2 A4:2 D5:3 r | \
                     D5 B4 G4 B4 D5:2 r D5 | E5 F#5 G5 E5 B4:3 r | C5 B4 A4:2 D5 C5 A4 F#4 | G4:2 B4 D5 G4:3 r";
const DAY_A_CHORDS: &str = "G Em C D | G Em Am,D7 G";
const DAY_B: &str = "E5 r E5 r F#5 G5 F#5 E5 | D#5 r D#5 r B4:3 r | E5 r E5 r F#5 G5 A5 G5 | E5:2 C5:2 G4:3 r | \
                     A4 B4 C5 D5 E5:2 C5:2 | D5 B4 G4 B4 D5:3 r | C#5 D5 E5 G5 F#5 E5 C#5 A4 | D5:3 r C5 B4 A4 F#4";
const DAY_B_CHORDS: &str = "Em B7 Em C | Am G A7 D7";

fn day(bpm: f32, party: bool) -> Vec<u8> {
    let mut t = Tape::new(bpm, 128.0, 11);
    for (part, (tune, harmony)) in
        [(DAY_A, DAY_A_CHORDS), (DAY_A, DAY_A_CHORDS), (DAY_B, DAY_B_CHORDS), (DAY_A, DAY_A_CHORDS)].into_iter().enumerate()
    {
        let start = part as f32 * 32.0;
        for (at, long, note) in read(tune) {
            let at = start + at * 0.5;
            // On marche sur la pointe des pieds, puis quelqu'un se met à siffler.
            t.pluck(at, note, if part == 1 { 0.32 } else { 0.62 }, -0.15, 0.75);
            match part {
                1 => t.whistle(at, long * 0.5 * 0.94, note + 12.0, 0.2, 0.2),
                2 => t.xylo(at, note + 12.0, 0.2, 0.35),
                3 => {
                    t.glock(at, note + 12.0, 0.13, 0.4);
                    t.whistle(at, long * 0.5 * 0.94, note + 12.0, 0.13, -0.3);
                }
                _ => {}
            }
            if party && part != 0 {
                t.brass(at, long * 0.5 * 0.8, note, 0.16, -0.35);
            }
        }
        for (bar, halves) in chords(harmony).into_iter().enumerate() {
            let bar_at = start + bar as f32 * 4.0;
            for (h, name) in halves.into_iter().enumerate() {
                let (root, kind) = chord(name);
                let at = bar_at + h as f32 * 2.0;
                // Basse sur le temps, accord à contretemps.
                let low = near(root, 38.0);
                t.bass(at, if h == 1 && halves[0] == halves[1] { near(root + 7.0, 34.0) } else { low }, 0.42);
                for tone in kind {
                    let n = near(root + tone, 55.0);
                    t.reed(at + 1.0, 0.36, n, if part == 0 && !party { 0.05 } else { 0.085 }, 0.3);
                    if part > 0 {
                        t.pluck(at + 1.0, n + 12.0, 0.12, 0.45, 0.5);
                    }
                }
            }
            for k in 0..8 {
                t.shaker(bar_at + k as f32 * 0.5, if k % 2 == 1 { 0.3 } else { 0.14 });
            }
            t.clack(bar_at + 3.5, 0.1, -0.5, 1150.0);
            if party {
                for k in 0..4 {
                    let at = bar_at + k as f32;
                    if k % 2 == 0 { t.kick(at, 0.75) } else { t.snare(at, 0.5) }
                }
                if bar % 4 == 3 {
                    for k in 0..4 {
                        t.snare(bar_at + 3.0 + k as f32 * 0.25, 0.2 + k as f32 * 0.08);
                    }
                }
            }
        }
    }
    t.finish(1.1, 0.3, 0.8)
}

const CHASE: &str = "A4 C5 E5 C5 A5:2 E5:2 | A4 C5 E5 C5 C5:2 A4:2 | D5 F5 A5 F5 D5:2 A4:2 | E5 D5 C5 B4 G#4:2 r:2 | \
                     A4 C5 E5 C5 A5:2 E5:2 | F5 A5 C6 A5 F5:2 C5:2 | E5 G#5 B5 G#5 E5 D5 B4 G#4 | A4:2 r:2 A5 r A5 r | \
                     G5 r G5 E5 C5:2 E5:2 | D5 r D5 B4 G4:2 B4:2 | C5 r C5 A4 E4:2 A4:2 | B4 C5 B4 A4 G#4:2 r:2 | \
                     A4 C5 F5 C5 A5:2 F5:2 | D5 F5 A5 F5 D5:2 F5:2 | E5 F5 E5 D#5 E5 F5 E5 D#5 | E5 D5 B4 G#4 E4:2 r:2";
const CHASE_CHORDS: &str = "Am Am Dm E7 | Am F E7 Am | C G Am E7 | F Dm E7 E7";

fn chase() -> Vec<u8> {
    let mut t = Tape::new(168.0, 64.0, 23);
    for (at, long, note) in read(CHASE) {
        t.xylo(at * 0.5, note + 12.0, 0.34, 0.25);
        t.pluck(at * 0.5, note, 0.5, -0.25, 0.9);
        if at >= 64.0 {
            t.brass(at * 0.5, long * 0.5 * 0.7, note, 0.2, -0.3);
        }
    }
    for (bar, halves) in chords(CHASE_CHORDS).into_iter().enumerate() {
        let at = bar as f32 * 4.0;
        let (root, kind) = chord(halves[0]);
        let low = near(root, 33.0);
        for k in 0..8 {
            let when = at + k as f32 * 0.5;
            t.bass(when, if k % 4 == 3 { low + 12.0 } else { low }, if k % 2 == 0 { 0.6 } else { 0.36 });
            t.shaker(when, if k % 2 == 1 { 0.34 } else { 0.2 });
            if k % 2 == 1 {
                for tone in kind {
                    t.reed(when, 0.2, near(root + tone, 57.0), 0.085, 0.35);
                }
            }
        }
        for k in 0..4 {
            if k % 2 == 0 { t.kick(at + k as f32, 0.7) } else { t.snare(at + k as f32, 0.42) }
        }
        if bar % 4 == 3 {
            for k in 0..6 {
                t.snare(at + 2.5 + k as f32 * 0.25, 0.16 + k as f32 * 0.05);
            }
        }
    }
    t.finish(0.7, 0.2, 0.8)
}

const WALTZ_A: &str = "E5:4 G5:2 | E5:3 D5 C5:2 | D5:4 F5:2 | B4:6 | D5:3 E5 F5:2 | A5:2 G5:2 F5:2 | E5:4 D#5:2 | E5:6";
const WALTZ_A_CHORDS: &str = "C C G7 G7 | G7 G7 C C";
const WALTZ_C: &str = "E5:4 G5:2 | C6:3 Bb5 G5:2 | A5:4 F5:2 | Ab5:3 G5 F5:2 | G5:2 E5:2 C5:2 | D5:2 E5:2 B4:2 | C5:6 | r:2 G4:2 A4:2";
const WALTZ_C_CHORDS: &str = "C C7 F Fm | C G7 C C";
const WALTZ_B: &str = "C5:2 E5:2 A5:2 | A5:4 G5:2 | G#5:4 E5:2 | B4:6 | A4:2 C5:2 F5:2 | E5:4 C5:2 | F#5:2 E5:2 D5:2 | G5:6";
const WALTZ_B_CHORDS: &str = "Am Am E7 E7 | F C D7 G7";

fn evening() -> Vec<u8> {
    let mut t = Tape::new(104.0, 96.0, 37);
    for (part, (tune, harmony)) in
        [(WALTZ_A, WALTZ_A_CHORDS), (WALTZ_C, WALTZ_C_CHORDS), (WALTZ_B, WALTZ_B_CHORDS), (WALTZ_C, WALTZ_C_CHORDS)].into_iter().enumerate()
    {
        let start = part as f32 * 24.0;
        for (at, long, note) in read(tune) {
            let (at, beats) = (start + at * 0.5, long * 0.5);
            if part == 2 {
                t.whistle(at, beats * 0.95, note + 12.0, 0.2, 0.15);
            } else {
                t.reed(at, beats * 0.95, note, 0.24, -0.15);
            }
            if part == 3 {
                t.glock(at, note + 12.0, 0.12, 0.45);
            }
        }
        for (bar, halves) in chords(harmony).into_iter().enumerate() {
            let at = start + bar as f32 * 3.0;
            let (root, kind) = chord(halves[0]);
            t.bass(at, near(root + if bar % 2 == 1 { 7.0 } else { 0.0 }, 36.0), 0.6);
            for beat in [1.0, 2.0] {
                for (k, tone) in kind.iter().enumerate() {
                    // La guitare égrène l'accord d'un coup de pouce.
                    t.pluck(at + beat + k as f32 * 0.025, near(root + tone, 55.0), 0.24, 0.35, 0.45);
                }
                t.tick(at + beat, 0.12, 0.2, 5200.0, 0.8, 0.09);
            }
        }
    }
    t.finish(1.6, 0.36, 0.76)
}

const FLASH: &str = "D5 r F5 D5 A5 r F5 D5 | D5 r F5 D5 A5 G5 F5 E5 | D5 r F5 D5 Bb5 r F5 D5 | C#5 r E5 C#5 A5 r E5 C#5 | \
                     D5 r F5 D5 A5 r F5 D5 | G5 r Bb5 G5 D6 r Bb5 G5 | A5 G5 E5 C#5 A4 C#5 E5 G5 | A5 r A5 r A5:2 r:2";
const FLASH_CHORDS: &str = "Dm Dm Bb A7 | Dm Gm A7 A7";

fn flash() -> Vec<u8> {
    let mut t = Tape::new(138.0, 32.0, 41);
    for (at, _, note) in read(FLASH) {
        t.xylo(at * 0.5, note + 12.0, 0.36, 0.2);
        t.pluck(at * 0.5, note, 0.45, -0.3, 0.85);
    }
    for (bar, halves) in chords(FLASH_CHORDS).into_iter().enumerate() {
        let at = bar as f32 * 4.0;
        let (root, kind) = chord(halves[0]);
        let low = near(root, 36.0);
        for (when, up) in [(0.0, 0.0), (1.5, 0.0), (2.0, 7.0), (3.0, 12.0), (3.5, 7.0)] {
            t.bass(at + when, low + up, 0.55);
        }
        for tone in kind {
            t.brass(at, 0.3, near(root + tone, 57.0), 0.13, -0.3);
            t.brass(at + 1.5, 0.3, near(root + tone, 57.0), 0.13, 0.3);
        }
        // Tic, tac : le temps file.
        for k in 0..4 {
            t.clack(at + k as f32, 0.3, -0.4, if k % 2 == 0 { 1500.0 } else { 1120.0 });
            t.shaker(at + k as f32 + 0.5, 0.3);
            t.kick(at + k as f32, if k % 2 == 0 { 0.6 } else { 0.3 });
        }
    }
    t.finish(0.7, 0.22, 0.78)
}

fn cave() -> Vec<u8> {
    let mut t = Tape::new(60.0, 48.0, 53);
    let mut dice = Dice::new(5);
    for (k, name) in ["Dsus", "Bb9", "Gm9", "Fsus", "Dm9", "Asus"].into_iter().enumerate() {
        let (at, (root, kind)) = (k as f32 * 8.0, chord(name));
        t.pad(at - if k == 0 { 0.0 } else { 1.5 }, 11.0, near(root, 36.0), 0.4, 0.0);
        for (n, tone) in kind.iter().enumerate() {
            t.pad(at, 11.0, near(root + tone, 50.0) + if n == 1 { 12.0 } else { 0.0 }, 0.2, n as f32 * 0.5 - 0.6);
        }
        // Des gouttes tombent dans l'eau, toujours sur l'accord.
        for _ in 0..5 {
            let note = near(root + *dice.pick(kind), 74.0) + if dice.next() > 0.6 { 12.0 } else { 0.0 };
            t.glock(at + (dice.range(0.0, 7.5) * 2.0).round() / 2.0, note, dice.range(0.06, 0.16), dice.range(-0.8, 0.8));
        }
    }
    t.finish(3.6, 0.7, 0.6)
}

const NEON_A: &str = "E5:3 C5 A4:2 C5:2 | A4:3 C5 F5:2 E5:2 | G5:3 E5 C5:2 E5:2 | D5:6 B4:2 | \
                      E5:3 C5 A4:2 C5:2 | F5:3 E5 C5:2 A4:2 | D5:2 F5:2 A5:2 F5:2 | E5:6 r:2";
const NEON_A_CHORDS: &str = "Am F C G | Am F Dm E";
const NEON_B: &str = "A5:3 G5 F5:2 C5:2 | B5:3 A5 G5:2 D5:2 | C6:3 B5 A5:2 E5:2 | A5:6 G5 E5 | \
                      A5:3 G5 F5:2 A5:2 | G5:3 A5 B5:2 G5:2 | C6:4 G5:2 E5:2 | B5:2 G#5:2 E5:4";
const NEON_B_CHORDS: &str = "F G Am Am | F G C E";

/// Une autoroute, la nuit, dans un film que l'on a loué trop de fois.
fn neon() -> Vec<u8> {
    let mut t = Tape::new(104.0, 128.0, 67);
    let parts = [(NEON_A, NEON_A_CHORDS), (NEON_A, NEON_A_CHORDS), (NEON_B, NEON_B_CHORDS), (NEON_A, NEON_A_CHORDS)];
    for (part, (tune, harmony)) in parts.into_iter().enumerate() {
        let start = part as f32 * 32.0;
        for (at, long, note) in read(tune).into_iter().filter(|_| part > 0) {
            t.synth(start + at * 0.5, long * 0.5 * 0.96, note, 0.3, -0.1, (6.0, 1.5));
            if part == 3 {
                t.synth(start + at * 0.5, long * 0.5 * 0.96, note + 12.0, 0.1, 0.4, (3.0, 1.5));
            }
        }
        for (bar, halves) in chords(harmony).into_iter().enumerate() {
            let at = start + bar as f32 * 4.0;
            let (root, kind) = chord(halves[0]);
            let low = near(root, 33.0);
            for k in 0..8 {
                t.synth(at + k as f32 * 0.5, 0.42, if k == 7 { low + 12.0 } else { low }, 0.4, 0.0, (7.0, 14.0));
                t.shaker(at + k as f32 * 0.5, if k % 2 == 1 { 0.3 } else { 0.16 });
            }
            // L'arpège monte et redescend, sans jamais s'arrêter.
            for k in 0..16 {
                let step = [0, 1, 2, 3, 4, 3, 2, 1][k % 8];
                let tone = near(root, 57.0) + kind[step % 3] + 12.0 * (step / 3) as f32;
                t.synth(at + k as f32 * 0.25, 0.22, tone, 0.13, if k % 2 == 0 { 0.5 } else { -0.5 }, (5.0, 20.0));
            }
            for (k, tone) in kind.iter().enumerate() {
                t.synth(at, 3.9, near(root + tone, 52.0), 0.07, k as f32 * 0.6 - 0.6, (2.0, 0.4));
            }
            for k in 0..4 {
                if part > 0 || bar >= 4 {
                    t.kick(at + k as f32, 0.75);
                }
                if k % 2 == 1 && part > 0 {
                    t.gate(at + k as f32, 0.5);
                }
            }
            if bar == 7 {
                for k in 0..4 {
                    t.gate(at + 3.0 + k as f32 * 0.25, 0.24 + k as f32 * 0.06);
                }
            }
        }
    }
    t.cassette(1.9, 0.34)
}

const BITS_A: &str = "C5 E5 G5 E5 C6:2 G5:2 | E5 G5 C6 G5 E6:2 C6:2 | A5 F5 A5 C6 F6:2 C6:2 | B5 G5 B5 D6 G5:2 r:2 | \
                      C5 E5 G5 E5 C6:2 G5:2 | C6 B5 A5 G5 E5:2 A5:2 | F5 A5 C6 A5 G5 F5 E5 D5 | G5:2 B5 D6 G5:2 r:2";
const BITS_A_CHORDS: &str = "C C F G | C Am F G";
const BITS_B: &str = "A5:2 E5 A5 C6:2 A5:2 | B5:2 G5 B5 E6:2 B5:2 | C6:2 A5 C6 F6:2 C6:2 | G5 E5 G5 C6 E6:2 r:2 | \
                      D6 C6 A5 F5 D5:2 F5:2 | G5 B5 D6 B5 G5:2 D6:2 | E6 C6 G5 C6 E6 C6 G5 C6 | D6:2 B5:2 G5:2 r:2";
const BITS_B_CHORDS: &str = "Am Em F C | Dm G C G";

/// Quatre voix, pas une de plus : la cartouche est pleine.
fn bits() -> Vec<u8> {
    let mut t = Tape::new(150.0, 128.0, 71);
    let parts = [(BITS_A, BITS_A_CHORDS), (BITS_A, BITS_A_CHORDS), (BITS_B, BITS_B_CHORDS), (BITS_A, BITS_A_CHORDS)];
    for (part, (tune, harmony)) in parts.into_iter().enumerate() {
        let start = part as f32 * 32.0;
        for (at, long, note) in read(tune) {
            t.blip(start + at * 0.5, long * 0.5 * 0.85, note, 0.26, 0.0);
        }
        for (bar, halves) in chords(harmony).into_iter().enumerate() {
            let at = start + bar as f32 * 4.0;
            let (root, kind) = chord(halves[0]);
            for (k, up) in [0.0, 7.0, 12.0, 7.0, 0.0, 7.0, 12.0, 7.0].into_iter().enumerate() {
                t.bass(at + k as f32 * 0.5, near(root, 38.0) + up, 0.5);
            }
            // Un accord, joué une note à la fois mais très vite : la machine n'a pas d'autre moyen.
            for k in 0..16 * (part > 0) as usize {
                t.blip(at + k as f32 * 0.25, 0.2, near(root + kind[k % 3], 64.0), 0.08, 0.0);
            }
            for k in 0..8 {
                t.tick(at + k as f32 * 0.5, if k % 2 == 1 { 0.16 } else { 0.3 }, 0.0, 6200.0, 0.8, 0.04);
            }
            for k in 0..4 {
                if k % 2 == 0 { t.kick(at + k as f32, 0.6) } else { t.tick(at + k as f32, 0.6, 0.0, 2600.0, 0.6, 0.1) }
            }
        }
    }
    t.cassette(0.4, 0.12)
}

const SLOW_A: &str = "E5:4 D5:2 C5:2 | D5:6 B4:2 | C5:4 E5:2 A5:2 | A5:2 G5:2 F5:4 | E5:4 G5:2 E5:2 | D5:6 G4:2 | \
                      A4:2 C5:2 F5:2 A5:2 | G5:6 r:2";
const SLOW_A_CHORDS: &str = "C G Am F | C G F G";
const SLOW_B: &str = "C6:4 B5:2 A5:2 | B5:4 G5:2 E5:2 | A5:4 C6:2 A5:2 | G5:6 E5:2 | F5:4 A5:2 F5:2 | D5:2 G5:2 B5:4 | \
                      C6:4 A5:2 F5:2 | B5:4 G5:4";
const SLOW_B_CHORDS: &str = "Am Em F C | Dm G F G";

/// La lumière baisse, et il faut inviter quelqu'un.
fn slow() -> Vec<u8> {
    let mut t = Tape::new(72.0, 64.0, 73);
    for (part, (tune, harmony)) in [(SLOW_A, SLOW_A_CHORDS), (SLOW_B, SLOW_B_CHORDS)].into_iter().enumerate() {
        let start = part as f32 * 32.0;
        for (at, long, note) in read(tune) {
            t.synth(start + at * 0.5, long * 0.5 * 0.98, note, 0.24, 0.1, (3.2, 0.8));
        }
        for (bar, halves) in chords(harmony).into_iter().enumerate() {
            let at = start + bar as f32 * 4.0;
            let (root, kind) = chord(halves[0]);
            for (when, up) in [(0.0, 0.0), (1.5, 0.0), (2.0, 0.0), (3.5, 7.0)] {
                t.bass(at + when, near(root, 36.0) + up, 0.6);
            }
            // La main gauche balance l'accord, note après note.
            for k in 0..8 {
                let step = [0, 1, 2, 3, 2, 1, 2, 1][k];
                t.keys(at + k as f32 * 0.5, near(root, 55.0) + kind[step % 3] + 12.0 * (step / 3) as f32, 0.2, 0.35 - k as f32 * 0.1);
                t.shaker(at + k as f32 * 0.5, 0.12);
            }
            for (k, tone) in kind.iter().enumerate() {
                t.pad(at - 0.4, 4.8, near(root + tone, 60.0), 0.1, k as f32 * 0.7 - 0.7);
            }
            t.kick(at, 0.65);
            t.kick(at + 1.5, 0.35);
            t.gate(at + 2.0, 0.42);
        }
    }
    t.cassette(2.4, 0.42)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tous les airs : mélodie, accords, croches par mesure.
    const PAGES: [(&str, &str, f32); 13] = [
        (NEON_A, NEON_A_CHORDS, 8.0),
        (NEON_B, NEON_B_CHORDS, 8.0),
        (BITS_A, BITS_A_CHORDS, 8.0),
        (BITS_B, BITS_B_CHORDS, 8.0),
        (SLOW_A, SLOW_A_CHORDS, 8.0),
        (SLOW_B, SLOW_B_CHORDS, 8.0),
        (DAY_A, DAY_A_CHORDS, 8.0),
        (DAY_B, DAY_B_CHORDS, 8.0),
        (CHASE, CHASE_CHORDS, 8.0),
        (WALTZ_A, WALTZ_A_CHORDS, 6.0),
        (WALTZ_B, WALTZ_B_CHORDS, 6.0),
        (WALTZ_C, WALTZ_C_CHORDS, 6.0),
        (FLASH, FLASH_CHORDS, 8.0),
    ];

    #[test]
    fn every_bar_is_full() {
        for (tune, harmony, bar) in PAGES {
            let bars: Vec<&str> = tune.split('|').collect();
            assert_eq!(bars.len(), chords(harmony).len(), "{tune}");
            for b in bars {
                let sum: f32 = b.split_whitespace().map(|w| w.split_once(':').map_or(1.0, |(_, n)| n.parse().unwrap())).sum();
                assert_eq!(sum, bar, "{b}");
            }
        }
    }

    /// À défaut d'oreille : sur les temps forts, la mélodie tombe presque toujours sur une note de l'accord.
    #[test]
    fn melodies_agree_with_their_chords() {
        for (tune, harmony, bar) in PAGES {
            let harmony = chords(harmony);
            let (mut good, mut all) = (0, 0);
            for (at, long, note) in read(tune) {
                let strong = at % bar == 0.0 || (bar == 8.0 && at % 4.0 == 0.0) || long >= 3.0;
                if !strong {
                    continue;
                }
                let name = harmony[(at / bar) as usize][((at % bar) / bar * 2.0) as usize];
                let (root, kind) = chord(name);
                all += 1;
                // La quinte d'un accord de septième est sous-entendue.
                good += kind.iter().chain(&[7.0]).any(|t| (root + t - note).rem_euclid(12.0) == 0.0) as i32;
            }
            assert!(good as f32 >= all as f32 * 0.75, "{good} sur {all} : {tune}");
        }
    }

    #[test]
    fn tunes_loop_without_a_click() {
        for t in Tune::ALL {
            let bytes = t.make();
            // Une voie sur deux quand il y en a deux.
            let s: Vec<f32> =
                bytes[44..].chunks(bytes[22] as usize * 2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32_767.0).collect();
            let seconds = s.len() as f32 / RATE;
            assert!((12.0..75.0).contains(&seconds), "{t:?} dure {seconds} s");
            let loud = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
            assert!((0.04..0.4).contains(&loud), "{t:?} : force {loud}");
            let most = s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0_f32, f32::max);
            assert!((s[0] - s[s.len() - 1]).abs() <= most, "{t:?}");
        }
    }
}
