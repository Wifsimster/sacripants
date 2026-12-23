//! Les Poules de l'espace : elles descendent en rangs, elles plongent, elles pondent. Un tracteur leur tient tête.

use super::{BAR, DT, Fizz, Game, H, Run, W, banner, bar};
use crate::canvas::{Art, Canvas, Pose, ink};
use crate::{Dice, Out, Pad, Sound, art, key, spaced};

const COLS: usize = 9;
const ROWS: usize = 4;
const GROUND: f32 = 226.0;
/// Le tracteur, vu de face, et son lance-pois.
const TRACTOR: Art = &[
    ".......gg.......",
    ".......hg.......",
    ".......hg.......",
    "......5555......",
    ".....5llll5.....",
    "....5l5555l5....",
    "....5lb11bl5....",
    "....5lbbbbl5....",
    ".qq5555555555qq.",
    ".qq5895555985qq.",
    "qrqq55pppp55qqrq",
    "qrqq66pppp66qqrq",
    "qrqq........qqrq",
    ".qq..........qq.",
];
const EGG: Art = &[".nn.", "nnnn", "naan", "naan", ".aa."];
const CRATE: Art =
    &["dccccccccd", "cdccccccdc", "ccdccccdcc", "cccd88dccc", "cccc88cccc", "cccd88dccc", "ccdccccdcc", "cdccccccdc", "dccccccccd"];
/// Une botte de foin, avec l'arche où se cacher ; un point vaut deux pixels.
const BALE: [&str; 7] =
    ["..#########..", ".###########.", "#############", "#############", "#############", "####.....####", "###.......###"];

#[derive(Clone, Copy, PartialEq)]
enum Fly {
    /// Arrive du haut, de sa place d'attente à son rang ; le temps est négatif tant qu'elle attend.
    In(f32),
    Rank,
    Dive(f32, [f32; 2]),
}

struct Hen {
    col: usize,
    row: usize,
    fly: Fly,
    at: [f32; 2],
    side: f32,
}

struct Boss {
    at: [f32; 2],
    hp: i32,
    full: i32,
    t: f32,
    hurt: f32,
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    Clear(f32),
}

pub struct Hens {
    run: Run,
    dice: Dice,
    x: f32,
    cool: f32,
    /// Double tir, et bouclier, tant qu'il en reste.
    twin: f32,
    shield: bool,
    safe: f32,
    peas: Vec<[f32; 2]>,
    eggs: Vec<[f32; 4]>,
    hens: Vec<Hen>,
    boss: Option<Boss>,
    /// Le coin du rang, son sens, et le prochain pas.
    ranks: [f32; 2],
    shown: [f32; 2],
    way: f32,
    beat: f32,
    step: u32,
    bales: Vec<([f32; 2], [bool; 91])>,
    saucer: Option<(f32, f32)>,
    next_saucer: f32,
    crate_: Option<[f32; 2]>,
    phase: Phase,
    clock: f32,
    fizz: Fizz,
    mother: [Canvas; 2],
}

/// La Poule Mère, ailes baissées ou levées. Elle a des sourcils.
fn mother(up: bool) -> Canvas {
    let mut c = Canvas::blank(92, 74);
    for x in [36, 52] {
        c.rect(x, 60, 3, 9, ink::ORANGE);
        c.rect(x - 4, 68, 11, 3, ink::ORANGE);
    }
    for s in [-1.0, 1.0] {
        let (y, dy) = if up { (26.0, -9.0) } else { (44.0, 7.0) };
        for (k, r) in [(0.0, 11.0), (9.0, 9.0), (17.0, 6.0)] {
            c.disc(46.0 + s * (22.0 + k), y + dy * k / 9.0, r, ink::SILVER);
            c.disc(46.0 + s * (21.0 + k), y - 2.0 + dy * k / 9.0, r - 1.5, ink::WHITE);
        }
    }
    c.oval(46.0, 44.0, 27.0, 21.0, ink::SILVER);
    c.oval(46.0, 42.0, 26.0, 20.0, ink::WHITE);
    c.oval(46.0, 24.0, 16.0, 16.0, ink::WHITE);
    for (x, y, r) in [(38.0, 7.0, 5.0), (46.0, 4.5, 5.5), (54.0, 7.0, 5.0)] {
        c.disc(x, y, r, ink::RED);
    }
    c.oval(46.0, 20.0, 15.0, 11.0, ink::WHITE);
    for s in [-1, 1] {
        c.disc((46 + s * 8) as f32, 21.0, 4.0, ink::LEMON);
        c.disc((46 + s * 7) as f32, 22.0, 2.0, ink::BLACK);
        for k in 0..3 {
            c.line(46 + s * 13, 13 + k, 46 + s * 4, 18 + k, ink::BLOOD);
        }
    }
    c.slab((24.0, 39.0, 53.0), (33.0, 45.0, 47.0), ink::ORANGE);
    c.rect(40, 27, 12, 1, ink::BLOOD);
    c.oval(43.0, 36.0, 2.5, 4.5, ink::RED);
    c.oval(49.0, 36.0, 2.5, 4.5, ink::RED);
    for (x, y) in [(34, 46), (42, 50), (52, 47), (58, 42), (47, 56), (36, 54), (56, 54)] {
        c.line(x, y, x + 2, y + 2, ink::SILVER);
        c.line(x + 2, y + 2, x + 4, y, ink::SILVER);
    }
    c.edge(ink::BLACK)
}

/// Qui se tient à ce rang : le dessin, ses couleurs, et ce qu'elle vaut.
fn breed(row: usize) -> (&'static [(u8, u8)], u32) {
    match row {
        0 => (&[(ink::WHITE, ink::SLATE), (ink::SILVER, ink::NAVY), (ink::BLACK, ink::GOLD), (ink::DEEP, ink::GOLD)], 50),
        1 => (&[(ink::WHITE, ink::TAN), (ink::SILVER, ink::BROWN)], 30),
        2 => (&[(ink::WHITE, ink::PINK), (ink::SILVER, ink::PURPLE)], 20),
        _ => (&[], 10),
    }
}

impl Hens {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(3),
            dice: Dice::new(seed),
            x: W as f32 / 2.0,
            cool: 0.0,
            twin: 0.0,
            shield: false,
            safe: 0.0,
            peas: vec![],
            eggs: vec![],
            hens: vec![],
            boss: None,
            ranks: [0.0; 2],
            shown: [0.0; 2],
            way: 1.0,
            beat: 0.0,
            step: 0,
            bales: vec![],
            saucer: None,
            next_saucer: 14.0,
            crate_: None,
            phase: Phase::Ready(2.0),
            clock: 0.0,
            fizz: Fizz::default(),
            mother: [false, true].map(mother),
        };
        game.wave();
        game
    }

    fn is_boss(&self) -> bool {
        self.run.level.is_multiple_of(5)
    }

    /// Une nouvelle vague : toutes les cinq, la Poule Mère.
    fn wave(&mut self) {
        let lvl = self.run.level as f32;
        self.ranks = [34.0, 44.0 + (lvl * 5.0).min(34.0)];
        self.shown = self.ranks;
        (self.way, self.beat, self.step) = (1.0, 0.8, 0);
        (self.peas, self.eggs, self.saucer) = (vec![], vec![], None);
        if self.is_boss() {
            let full = 24 + self.run.level as i32 * 4;
            self.boss = Some(Boss { at: [W as f32 / 2.0, -60.0], hp: full, full, t: 0.0, hurt: 0.0 });
            self.hens.clear();
        } else {
            self.boss = None;
            self.hens = (0..COLS * ROWS)
                .map(|k| {
                    let (col, row) = (k % COLS, k / COLS);
                    let side = if row % 2 == 0 { 1.0 } else { -1.0 };
                    Hen { col, row, fly: Fly::In(-(row as f32 * 0.35 + col as f32 * 0.07)), at: [-40.0, -40.0], side }
                })
                .collect();
        }
        let mut cells = [false; 91];
        for (j, row) in BALE.iter().enumerate() {
            for (i, b) in row.bytes().enumerate() {
                cells[j * 13 + i] = b == b'#';
            }
        }
        self.bales = (0..4).map(|k| ([31.0 + k as f32 * 77.0, 176.0], cells)).collect();
    }

    fn slot(&self, h: &Hen) -> [f32; 2] {
        [self.shown[0] + h.col as f32 * 25.0, self.shown[1] + h.row as f32 * 18.0]
    }

    /// Un projectile entame-t-il une botte de foin ?
    fn nibble(&mut self, at: [f32; 2], reach: f32) -> bool {
        for (corner, cells) in &mut self.bales {
            let [i, j] = [(at[0] - corner[0]) / 2.0, (at[1] - corner[1]) / 2.0];
            if !(0.0..13.0).contains(&i) || !(0.0..7.0).contains(&j) || !cells[j as usize * 13 + i as usize] {
                continue;
            }
            for (k, cell) in cells.iter_mut().enumerate() {
                let (dx, dy) = ((k % 13) as f32 + 0.5 - i, (k / 13) as f32 + 0.5 - j);
                if dx * dx + dy * dy < reach * reach {
                    *cell = false;
                }
            }
            self.fizz.burst(&mut self.dice, at[0], at[1], 5, &[ink::GOLD, ink::WHEAT], 40.0);
            return true;
        }
        false
    }

    fn drive(&mut self, pad: &Pad, out: &mut Out) {
        self.x = (self.x + pad.dx() * 130.0 * DT).clamp(12.0, W as f32 - 12.0);
        self.cool -= DT;
        self.twin -= DT;
        self.safe -= DT;
        let most = if self.twin > 0.0 { 8 } else { 3 };
        if (pad.hit(key::A) || pad.held(key::A) && self.cool < -0.12) && self.cool <= 0.0 && self.peas.len() < most {
            self.cool = 0.16;
            if self.twin > 0.0 {
                self.peas.extend([[self.x - 6.0, GROUND - 14.0], [self.x + 6.0, GROUND - 14.0]]);
            } else {
                self.peas.push([self.x, GROUND - 15.0]);
            }
            out.bip(Sound::Shot);
        }
    }

    fn march(&mut self, out: &mut Out) {
        let alive = self.hens.len();
        for k in 0..2 {
            self.shown[k] += (self.ranks[k] - self.shown[k]) * 0.16;
        }
        self.beat -= DT;
        if self.beat > 0.0 || alive == 0 {
            return;
        }
        let hurry = 1.0 - (self.run.level as f32 * 0.04).min(0.35);
        self.beat = (0.07 + 0.62 * alive as f32 / (COLS * ROWS) as f32) * hurry;
        self.step += 1;
        out.at(Sound::March, [1.0, 0.92, 0.85, 0.8][self.step as usize % 4]);
        let cols = self.hens.iter().map(|h| h.col);
        let (lo, hi) = (cols.clone().min().unwrap_or(0) as f32 * 25.0, cols.max().unwrap_or(0) as f32 * 25.0);
        let x = self.ranks[0] + self.way * 5.0;
        if x + lo < 14.0 || x + hi > W as f32 - 14.0 {
            self.way = -self.way;
            self.ranks[1] += 6.0;
        } else {
            self.ranks[0] = x;
        }
    }

    fn fly(&mut self, out: &mut Out) {
        let lvl = self.run.level as f32;
        let divers = self.hens.iter().filter(|h| matches!(h.fly, Fly::Dive(..))).count();
        let calm = self.hens.iter().all(|h| !matches!(h.fly, Fly::In(_)));
        if calm && divers < (self.run.level as usize).div_ceil(2).min(4) && self.dice.chance((0.12 + lvl * 0.05) * DT * 2.0) {
            let k = self.dice.index(self.hens.len());
            if let Some(h) = self.hens.get_mut(k)
                && h.fly == Fly::Rank
            {
                h.fly = Fly::Dive(0.0, h.at);
                h.side = if h.at[0] < W as f32 / 2.0 { 1.0 } else { -1.0 };
                out.bip(Sound::Cluck);
            }
        }
        let lay = (0.35 + lvl * 0.11).min(1.7);
        if calm && !self.hens.is_empty() && self.dice.chance(lay * DT) {
            // Celle du bas de la colonne la plus gênante, une fois sur deux.
            let aim = self.dice.chance(0.5);
            let near = |h: &&Hen| if aim { (h.at[0] - self.x).abs() as i32 / 20 } else { 0 };
            let k = self.dice.index(COLS);
            let from = self.hens.iter().filter(|h| aim || h.col == k).min_by_key(|h| (near(h), 9 - h.row)).map(|h| h.at);
            if let Some([x, y]) = from {
                self.eggs.push([x, y, 0.0, 70.0 + lvl * 6.0]);
            }
        }
        let (slots, aim): (Vec<_>, _) = (self.hens.iter().map(|h| self.slot(h)).collect(), self.x);
        let mut dropped = vec![];
        for (h, slot) in self.hens.iter_mut().zip(slots) {
            match &mut h.fly {
                Fly::Rank => h.at = slot,
                Fly::In(t) => {
                    *t += DT;
                    let f = (*t / 1.1).clamp(0.0, 1.0);
                    let ease = 1.0 - (1.0 - f).powi(3);
                    let from = [W as f32 / 2.0 + h.side * 190.0, -30.0];
                    let loop_ = (f * std::f32::consts::PI).sin() * 46.0;
                    h.at = [from[0] + (slot[0] - from[0]) * ease, from[1] + (slot[1] - from[1]) * ease + loop_];
                    if f >= 1.0 {
                        h.fly = Fly::Rank;
                    }
                }
                Fly::Dive(t, from) => {
                    let before = *t;
                    *t += DT * (1.0 + lvl * 0.05).min(1.6);
                    let f = *t;
                    let sway = (f * 2.6).sin() * 44.0 * h.side * (f * 2.0).min(1.0);
                    h.at = [from[0] + (aim - from[0]) * (f / 2.6).min(0.8) + sway, from[1] - (f * 5.0).sin().max(0.0) * 8.0 + f * f * 34.0];
                    if (before / 0.7) as i32 != (f / 0.7) as i32 && h.at[1] < 170.0 {
                        dropped.push([h.at[0], h.at[1], 0.0, 95.0 + lvl * 5.0]);
                    }
                    if h.at[1] > H as f32 + 14.0 {
                        h.fly = Fly::In(0.0);
                    }
                }
            }
        }
        self.eggs.extend(dropped);
    }

    fn brood(&mut self, out: &mut Out) {
        let lvl = self.run.level as f32;
        let Some(b) = &mut self.boss else { return };
        b.t += DT;
        b.hurt -= DT;
        let before = b.t - DT;
        b.at = [
            W as f32 / 2.0 + (b.t * (0.7 + lvl * 0.02)).sin() * 96.0,
            78.0 - (1.0 - (b.t / 2.0).min(1.0)).powi(2) * 130.0 + (b.t * 2.1).sin() * 8.0,
        ];
        let every = (1.5 - lvl * 0.04).max(0.7) * if b.hp * 2 < b.full { 0.7 } else { 1.0 };
        if b.t > 2.0 && (before / every) as i32 != (b.t / every) as i32 {
            out.bip(Sound::Cluck);
            let fan = if (b.t / every) as i32 % 3 == 0 { -2..=2 } else { -1..=1 };
            for k in fan {
                self.eggs.push([b.at[0], b.at[1] + 24.0, k as f32 * 30.0, 85.0 + lvl * 2.0]);
            }
        }
    }

    fn hit_hens(&mut self, out: &mut Out) {
        let mut peas = std::mem::take(&mut self.peas);
        peas.retain(|p| {
            if let Some((x, points)) = self.saucer
                && (p[0] - x).abs() < 13.0
                && (p[1] - 26.0).abs() < 8.0
            {
                self.saucer = None;
                self.run.win(points as u32, out);
                self.fizz.say(x, 22.0, spaced(points as u32), ink::PINK);
                self.fizz.burst(&mut self.dice, x, 26.0, 30, &[ink::ORANGE, ink::SILVER, ink::LEMON], 90.0);
                self.crate_ = Some([x, 30.0]);
                out.bip(Sound::Boom);
                return false;
            }
            if let Some(b) = &mut self.boss
                && (p[0] - b.at[0]).abs() < 28.0
                && (p[1] - b.at[1]).abs() < 24.0
            {
                b.hp -= 1;
                b.hurt = 0.08;
                self.fizz.burst(&mut self.dice, p[0], p[1], 4, &[ink::WHITE, ink::SILVER], 50.0);
                out.bip(Sound::Stone);
                self.run.win(10, out);
                return false;
            }
            let Some(k) = self.hens.iter().position(|h| (p[0] - h.at[0]).abs() < 8.0 && (p[1] - h.at[1]).abs() < 7.5) else { return true };
            let h = self.hens.swap_remove(k);
            let dive = matches!(h.fly, Fly::Dive(..));
            let points = breed(h.row).1 * if dive { 3 } else { 1 };
            self.run.win(points, out);
            if dive {
                self.fizz.say(h.at[0], h.at[1] - 6.0, points.to_string(), ink::LEMON);
            }
            self.fizz.burst(&mut self.dice, h.at[0], h.at[1], 14, &[ink::WHITE, ink::WHITE, ink::SILVER, ink::RED], 55.0);
            out.at(Sound::Boom, 1.5 + h.row as f32 * 0.1);
            false
        });
        self.peas = peas;
        if self.boss.as_ref().is_some_and(|b| b.hp <= 0)
            && let Some(b) = self.boss.take()
        {
            let points = 2_000 + self.run.level as u32 * 200;
            self.run.win(points, out);
            self.fizz.say(b.at[0], b.at[1], spaced(points), ink::LEMON);
            for k in 0..5 {
                self.fizz.burst(&mut self.dice, b.at[0] - 20.0 + k as f32 * 10.0, b.at[1], 26, &[ink::WHITE, ink::GOLD, ink::RED], 110.0);
            }
            out.at(Sound::Boom, 0.6);
        }
    }

    fn hurt(&mut self, out: &mut Out) {
        if self.safe > 0.0 {
            return;
        }
        if self.shield {
            (self.shield, self.safe) = (false, 1.0);
            out.bip(Sound::Zap);
            return;
        }
        self.fizz.burst(&mut self.dice, self.x, GROUND - 8.0, 40, &[ink::RED, ink::ORANGE, ink::GOLD, ink::LEAD], 100.0);
        out.bip(Sound::Lost);
        self.phase = Phase::Lost(1.7);
        self.twin = 0.0;
    }

    fn fall(&mut self, out: &mut Out) {
        let mut eggs = std::mem::take(&mut self.eggs);
        let mut hurt = false;
        eggs.retain_mut(|e| {
            e[0] += e[2] * DT;
            e[1] += e[3] * DT;
            if self.nibble([e[0], e[1] + 2.0], 1.9) {
                return false;
            }
            if (e[0] - self.x).abs() < 8.0 && (e[1] - (GROUND - 6.0)).abs() < 7.0 {
                hurt = true;
                return false;
            }
            if e[1] > GROUND {
                self.fizz.burst(&mut self.dice, e[0], GROUND, 6, &[ink::GOLD, ink::WHITE], 35.0);
                out.at(Sound::Splat, 1.4);
                return false;
            }
            true
        });
        self.eggs = eggs;
        hurt |= self.hens.iter().any(|h| (h.at[0] - self.x).abs() < 13.0 && (h.at[1] - (GROUND - 7.0)).abs() < 11.0);
        if hurt {
            self.hurt(out);
        }
        if let Some(c) = &mut self.crate_ {
            c[1] += 52.0 * DT;
            if (c[0] - self.x).abs() < 14.0 && c[1] > GROUND - 16.0 && c[1] < GROUND + 4.0 {
                let say = if self.dice.chance(0.6) {
                    self.twin = 12.0;
                    "DOUBLE POIS"
                } else {
                    self.shield = true;
                    "COUVERCLE"
                };
                self.fizz.say(self.x, GROUND - 26.0, say, ink::MINT);
                out.bip(Sound::Bonus);
                self.crate_ = None;
            } else if c[1] > H as f32 {
                self.crate_ = None;
            }
        }
    }
}

impl Game for Hens {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.fizz.step();
        match &mut self.phase {
            Phase::Ready(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.phase = Phase::Play;
                }
                self.drive(pad, out);
                self.peas.clear();
            }
            Phase::Lost(t) => {
                *t -= DT;
                if *t <= 0.0 && !self.run.lose() {
                    (self.phase, self.safe) = (Phase::Play, 2.5);
                    self.eggs.clear();
                }
            }
            Phase::Clear(t) => {
                *t -= DT;
                let done = *t <= 0.0;
                self.drive(pad, out);
                self.peas.clear();
                if done {
                    self.run.level = self.run.level.saturating_add(1);
                    self.wave();
                    self.phase = Phase::Ready(1.8);
                }
            }
            Phase::Play => {
                self.drive(pad, out);
                self.march(out);
                self.fly(out);
                self.brood(out);
                for _ in 0..2 {
                    self.peas.iter_mut().for_each(|p| p[1] -= 135.0 * DT);
                    let mut peas = std::mem::take(&mut self.peas);
                    peas.retain(|p| p[1] > BAR as f32 && !self.nibble(*p, 1.2));
                    self.peas = peas;
                    self.hit_hens(out);
                }
                self.fall(out);
                self.next_saucer -= DT;
                if self.next_saucer <= 0.0 && self.saucer.is_none() {
                    self.next_saucer = self.dice.range(16.0, 26.0);
                    self.saucer = Some((-20.0, *self.dice.pick(&[100.0, 150.0, 200.0, 300.0])));
                    out.bip(Sound::Saucer);
                }
                if let Some((x, _)) = &mut self.saucer {
                    *x += 62.0 * DT;
                    if *x > W as f32 + 20.0 {
                        self.saucer = None;
                    }
                }
                // Elles touchent le sol : c'est fini pour ce tracteur, et elles remontent.
                if self.hens.iter().any(|h| h.fly == Fly::Rank && h.at[1] > 200.0) && matches!(self.phase, Phase::Play) {
                    (self.shield, self.safe) = (false, 0.0);
                    self.hurt(out);
                    self.ranks[1] = 50.0;
                }
                if self.hens.is_empty() && self.boss.is_none() && matches!(self.phase, Phase::Play) {
                    self.phase = Phase::Clear(1.6);
                    let bonus = 100 * self.run.level as u32;
                    self.run.win(bonus, out);
                    self.fizz.say(W as f32 / 2.0, 110.0, format!("VAGUE REPOUSSÉE  +{bonus}"), ink::MINT);
                    out.bip(Sound::Clear);
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas) {
        c.ramp(ink::FREE, 6, 0x07040f, 0x2c1b52);
        c.sweep(0, H, ink::FREE, 6);
        // Trois rideaux d'étoiles, et une planète en forme d'œuf.
        let mut sky = Dice::new(12);
        for k in 0..70 {
            let speed = [4.0, 9.0, 18.0][k % 3];
            let (x, y) = (sky.index(W as usize) as i32, (sky.range(0.0, H as f32) + self.clock * speed) % H as f32);
            c.set(x, y as i32, [ink::LEAD, ink::LILAC, ink::WHITE][k % 3]);
        }
        c.oval(262.0, 70.0, 23.0, 29.0, ink::PURPLE);
        c.oval(258.0, 66.0, 19.0, 25.0, ink::LILAC);
        for (x, y, r) in [(250.0, 58.0, 4.0), (264.0, 72.0, 5.0), (252.0, 78.0, 3.0), (263.0, 50.0, 2.0)] {
            c.disc(x, y, r, ink::PURPLE);
        }
        // Le pré, et le poulailler vide.
        c.oval(160.0, 292.0, 260.0, 64.0, ink::PINE);
        c.rect(0, GROUND as i32 + 2, W, 14, ink::PINE);
        for x in (0..W).step_by(7) {
            c.rect(x + (x * 7) % 5, GROUND as i32 + 2 + (x * 3) % 7, 3, 1, ink::GREEN);
        }
        for (corner, cells) in &self.bales {
            for (k, cell) in cells.iter().enumerate() {
                if *cell {
                    let (i, j) = ((k % 13) as i32, (k / 13) as i32);
                    let shade = if j == 0 || (i * 5 + j * 3) % 7 == 0 {
                        ink::LEMON
                    } else if (i + j * 2) % 5 == 0 {
                        ink::HONEY
                    } else {
                        ink::GOLD
                    };
                    c.rect(corner[0] as i32 + i * 2, corner[1] as i32 + j * 2, 2, 2, shade);
                }
            }
        }
        for h in &self.hens {
            let wing = match h.fly {
                Fly::Rank => (self.step as usize + h.col) % 2,
                _ => (self.clock * 9.0) as usize % 2,
            };
            let how = Pose { swap: breed(h.row).0, edge: Some(ink::BLACK), ..Pose::default() };
            c.put(art::HEN[wing], h.at[0], h.at[1] + 6.0, how);
        }
        if let Some(b) = &self.boss {
            let wing = (self.clock * 3.0) as usize % 2;
            let jolt = if b.hurt > 0.0 { 2.0 } else { 0.0 };
            c.paste(&self.mother[wing], b.at[0], b.at[1] + 36.0 - jolt, 1.0, false);
            let wide = 120;
            c.rect(W / 2 - wide / 2 - 1, BAR + 4, wide + 2, 6, ink::DEEP);
            c.rect(W / 2 - wide / 2, BAR + 5, wide * b.hp.max(0) / b.full.max(1), 4, ink::RED);
        }
        if let Some((x, _)) = self.saucer {
            c.stand(art::SAUCER, x, 32.0, false);
        }
        if let Some([x, y]) = self.crate_ {
            c.stand(CRATE, x, y + 5.0, false);
        }
        for p in &self.peas {
            c.rect(p[0] as i32 - 1, p[1] as i32 - 2, 2, 5, ink::LIME);
            c.rect(p[0] as i32 - 1, p[1] as i32 - 2, 2, 1, ink::WHITE);
        }
        for e in &self.eggs {
            c.stand(EGG, e[0], e[1] + 2.0, false);
        }
        let blink = self.safe > 0.0 && self.clock % 0.16 < 0.08;
        if !matches!(self.phase, Phase::Lost(_)) && !blink {
            c.stand(TRACTOR, self.x, GROUND + 3.0, false);
            if self.shield {
                c.ring(self.x, GROUND - 5.0, 13.0, ink::MINT);
                c.ring(self.x, GROUND - 5.0, 14.0, ink::ICE);
            }
        }
        self.fizz.draw(c);
        if matches!(self.phase, Phase::Ready(_)) {
            if self.is_boss() {
                banner(c, 104, "LA POULE MÈRE", "Elle n'est pas contente.");
            } else {
                banner(c, 104, &format!("VAGUE {}", self.run.level), "");
            }
        }
        bar(c, &self.run);
    }

    fn run(&self) -> &Run {
        &self.run
    }
    fn run_mut(&mut self) -> &mut Run {
        &mut self.run
    }
    fn pilot(&self) -> Pad {
        let danger = self.eggs.iter().find(|e| (e[0] - self.x).abs() < 14.0 && e[1] > 150.0);
        let prey = self.hens.iter().max_by(|a, b| (a.at[1] - (a.at[0] - self.x).abs()).total_cmp(&(b.at[1] - (b.at[0] - self.x).abs())));
        let goal = self.boss.as_ref().map(|b| b.at[0]).or(prey.map(|h| h.at[0] + self.way * 6.0)).unwrap_or(160.0);
        let go = match danger {
            Some(e) => self.x - e[0] + 0.1,
            None => goal - self.x,
        };
        let side = if go > 3.0 || danger.is_some() && go > 0.0 {
            key::RIGHT
        } else if go < -3.0 || danger.is_some() {
            key::LEFT
        } else {
            0
        };
        super::press(side | key::A)
    }
    fn eye(&self) -> (f32, f32) {
        (self.x, 130.0)
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.wave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pea_plucks_a_hen_and_an_egg_costs_a_life() {
        let (mut g, mut out) = (Hens::new(3), Out::default());
        for _ in 0..400 {
            g.step(&Pad::default(), &mut out);
            g.eggs.clear();
        }
        let n = g.hens.len();
        g.peas = vec![[g.hens[0].at[0], g.hens[0].at[1] + 4.0]];
        g.step(&Pad::default(), &mut out);
        assert_eq!(g.hens.len(), n - 1);
        assert!(g.run.points > 0);
        g.eggs = vec![[g.x, GROUND - 8.0, 0.0, 60.0]];
        for _ in 0..120 {
            g.step(&Pad::default(), &mut out);
        }
        assert_eq!(g.run.lives, 2);
    }

    #[test]
    fn the_mother_hen_comes_every_five_waves() {
        let mut g = Hens::new(3);
        g.run.level = 5;
        g.wave();
        assert!(g.boss.is_some() && g.hens.is_empty());
    }
}
