//! La Croûte : un petit pois, une baguette pour le renvoyer, et un mur de fromages à entamer.

use super::{BAR, DT, Fizz, Game, H, Run, W, banner, bar};
use crate::canvas::{Canvas, ink};
use crate::{Dice, Out, Pad, Sound, key};

const COLS: i32 = 16;
const BW: i32 = 19;
const BH: i32 = 9;
const SIDE: i32 = 8;
const TOP: i32 = BAR + 8;
const FIRST: i32 = TOP + 16;
const DECK: f32 = 222.0;
const R: f32 = 3.0;

/// Les murs. Une lettre par fromage ; « H » a la croûte dure, « X » est en pierre.
const WALLS: [(&str, [&str; 9]); 8] = [
    (
        "Le plateau du dimanche",
        [
            "................",
            "................",
            "rrrrrrrrrrrrrrrr",
            "oooooooooooooooo",
            "cccccccccccccccc",
            "bbbbbbbbbbbbbbbb",
            "vvvvvvvvvvvvvvvv",
            "................",
            "................",
        ],
    ),
    (
        "La part du voisin",
        [
            "................",
            "............HH..",
            ".........HHcccH.",
            "......HHccccocH.",
            "...HHccoccccccH.",
            ".HHcccccccoocccH",
            "HccocccccccocccH",
            "HcccccoccccccocH",
            "HHHHHHHHHHHHHHHH",
        ],
    ),
    (
        "Un mouton de profil",
        [
            "....bbbbbbb.....",
            "..bbbbbbbbbgg...",
            ".bbbbbbbbbgggg..",
            ".bbbbbbbbbgbggg.",
            ".bbbbbbbbbggggg.",
            "..bbbbbbbbbggg..",
            "...bbbbbbbb.....",
            "...gg...gg......",
            "...gg...gg......",
        ],
    ),
    (
        "La cave",
        [
            "o.o.o.o..o.o.o.o",
            "o.o.o.o..o.o.o.o",
            "c.c.c.c..c.c.c.c",
            "c.c.c.c..c.c.c.c",
            "v.v.v.v..v.v.v.v",
            "v.v.v.v..v.v.v.v",
            "X.X.X.X..X.X.X.X",
            "................",
            "bbbbbbbbbbbbbbbb",
        ],
    ),
    (
        "Un cœur de brebis",
        [
            "...rrr....rrr...",
            "..rrrrr..rrrrr..",
            ".rrbrrrrrrrrrrr.",
            ".rbbrrrrrrrrrrr.",
            ".rrrrrrrrrrrrrr.",
            "..rrrrrrrrrrrr..",
            "....HrrrrrrH....",
            "......HrrH......",
            ".......HH.......",
        ],
    ),
    (
        "Le poisson du jour",
        [
            ".....vvvvv.....v",
            "...vvvvvvvvv..vv",
            "..vgbvvvvvvvvvvv",
            ".vvggvvHvvHvvvv.",
            ".vvvvvvvHvvHvvv.",
            "..rrvvvvvvvvvvvv",
            "...bbbbbbbbb..vv",
            ".....bbbbb.....v",
            "................",
        ],
    ),
    (
        "Le moulin",
        [
            ".b....rr....b...",
            "..b..rrrr..b....",
            "...brrrrrrb.....",
            "....HbccbH......",
            "....HcbbcH......",
            "....HbccbH......",
            "...bHccccHb.....",
            "..b.HcXXcH.b....",
            "....HcXXcH......",
        ],
    ),
    (
        "Le coffre du maire",
        [
            "HHHHHHHHHHHHHHHH",
            "HooooooooooooooH",
            "HoccccccccccccoH",
            "HocXXXXXXXXXXcoH",
            "HocXrrrrrrrrXcoH",
            "HocXrbbbbbbrXcoH",
            "HocXrrrrrrrrXcoH",
            "HocXX......XXcoH",
            "Hocc........ccoH",
        ],
    ),
];

struct Kind {
    fill: u8,
    lit: u8,
    dark: u8,
    points: u32,
}

fn kind(b: u8) -> Kind {
    let (fill, lit, dark, points) = match b {
        b'r' => (ink::RED, ink::PINK, ink::BLOOD, 70),
        b'o' => (ink::ORANGE, ink::GOLD, ink::TAN, 60),
        b'c' => (ink::GOLD, ink::LEMON, ink::HONEY, 50),
        b'b' => (ink::PAPER, ink::WHITE, ink::WHEAT, 40),
        b'v' => (ink::SKY, ink::ICE, ink::BLUE, 30),
        b'g' => (ink::LEAD, ink::GREY, ink::SLATE, 50),
        b'H' => (ink::HONEY, ink::WHEAT, ink::BROWN, 100),
        _ => (ink::GREY, ink::SILVER, ink::LEAD, 0),
    };
    Kind { fill, lit, dark, points }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Gift {
    Wide,
    Many,
    Jam,
    Slow,
    Gun,
    Hot,
    Life,
}

impl Gift {
    fn look(self) -> (&'static str, u8, &'static str) {
        match self {
            Gift::Wide => ("B", ink::GOLD, "BEURRE : plus large"),
            Gift::Many => ("P", ink::LIME, "PETITS POIS"),
            Gift::Jam => ("C", ink::PINK, "CONFITURE : ça colle"),
            Gift::Slow => ("T", ink::MINT, "TISANE : doucement"),
            Gift::Gun => ("M", ink::HONEY, "MOUTARDE : tirez"),
            Gift::Hot => ("!", ink::RED, "PIMENT : ça traverse"),
            Gift::Life => ("♥", ink::WHITE, "UNE VIE"),
        }
    }
}

struct Ball {
    at: [f32; 2],
    go: [f32; 2],
    /// Collée à la baguette, à cette distance de son milieu.
    stuck: Option<f32>,
    /// Depuis combien de temps elle n'a rien entamé.
    idle: f32,
    trail: [[f32; 2]; 6],
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    Clear(f32),
}

pub struct Bricks {
    run: Run,
    dice: Dice,
    wall: Vec<u8>,
    x: f32,
    wide: f32,
    want: f32,
    balls: Vec<Ball>,
    gifts: Vec<([f32; 2], Gift)>,
    shots: Vec<[f32; 2]>,
    jam: f32,
    gun: f32,
    hot: f32,
    cool: f32,
    speed: f32,
    phase: Phase,
    combo: u32,
    clock: f32,
    shake: f32,
    fizz: Fizz,
}

impl Bricks {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(3),
            dice: Dice::new(seed),
            wall: vec![],
            x: W as f32 / 2.0,
            wide: 46.0,
            want: 46.0,
            balls: vec![],
            gifts: vec![],
            shots: vec![],
            jam: 0.0,
            gun: 0.0,
            hot: 0.0,
            cool: 0.0,
            speed: 0.0,
            phase: Phase::Ready(2.0),
            combo: 0,
            clock: 0.0,
            shake: 0.0,
            fizz: Fizz::default(),
        };
        game.build();
        game
    }

    fn build(&mut self) {
        let k = self.run.level as usize - 1;
        self.wall = WALLS[k % WALLS.len()].1.concat().into_bytes();
        // Au deuxième tour, les croûtes ont durci.
        for b in &mut self.wall {
            if k >= WALLS.len() && !b".XH".contains(b) && self.dice.chance(0.18 * (k / WALLS.len()) as f32) {
                *b = b'H';
            }
        }
        self.serve();
    }

    fn serve(&mut self) {
        (self.jam, self.gun, self.hot) = (0.0, 0.0, 0.0);
        self.want = (46.0 - self.run.level as f32).max(34.0);
        self.speed = (138.0 + self.run.level as f32 * 7.0).min(200.0);
        self.gifts.clear();
        self.shots.clear();
        self.balls = vec![Ball { at: [self.x, DECK - R], go: [0.0; 2], stuck: Some(4.0), idle: 0.0, trail: [[self.x, DECK]; 6] }];
    }

    fn cell(&self, x: f32, y: f32) -> Option<usize> {
        let (i, j) = (((x - SIDE as f32) / BW as f32).floor() as i32, ((y - FIRST as f32) / BH as f32).floor() as i32);
        ((0..COLS).contains(&i) && (0..9).contains(&j)).then(|| (j * COLS + i) as usize).filter(|k| self.wall[*k] != b'.')
    }

    /// Entame un fromage. Vrai s'il en reste.
    fn bite(&mut self, k: usize, out: &mut Out) -> bool {
        let b = self.wall[k];
        let (x, y) = ((SIDE + k as i32 % COLS * BW) as f32 + BW as f32 / 2.0, (FIRST + k as i32 / COLS * BH) as f32 + BH as f32 / 2.0);
        match b {
            b'X' => {
                out.bip(Sound::Stone);
                self.fizz.burst(&mut self.dice, x, y, 3, &[ink::SILVER], 30.0);
                return true;
            }
            b'H' => {
                self.wall[k] = b'c';
                out.at(Sound::Stone, 1.4);
                self.fizz.burst(&mut self.dice, x, y, 6, &[ink::HONEY, ink::BROWN], 40.0);
                self.run.win(20, out);
                return true;
            }
            _ => {}
        }
        self.wall[k] = b'.';
        self.combo += 1;
        let look = kind(b);
        self.run.win(look.points + (self.combo - 1).min(20) * 5, out);
        out.at(Sound::Brick, 1.0 + (self.combo as f32 * 0.06).min(1.0));
        self.fizz.burst(&mut self.dice, x, y, 9, &[look.fill, look.lit, look.dark], 60.0);
        if self.dice.chance(0.15) && self.gifts.len() < 3 {
            let gift = *self.dice.pick(&[
                Gift::Wide,
                Gift::Wide,
                Gift::Many,
                Gift::Many,
                Gift::Jam,
                Gift::Slow,
                Gift::Gun,
                Gift::Gun,
                Gift::Hot,
                Gift::Life,
            ]);
            self.gifts.push(([x, y], gift));
        }
        false
    }

    fn take(&mut self, gift: Gift, out: &mut Out) {
        let (_, tint, say) = gift.look();
        self.fizz.say(self.x.clamp(60.0, W as f32 - 60.0), DECK - 22.0, say, tint);
        out.bip(Sound::Bonus);
        self.run.win(100, out);
        match gift {
            Gift::Wide => self.want = (self.want + 18.0).min(84.0),
            Gift::Jam => self.jam = 14.0,
            Gift::Slow => self.speed = (self.speed * 0.72).max(110.0),
            Gift::Gun => self.gun = 9.0,
            Gift::Hot => self.hot = 6.0,
            Gift::Life => {
                self.run.lives = (self.run.lives + 1).min(9);
                out.bip(Sound::Life);
            }
            Gift::Many => {
                let from: Vec<_> = self.balls.iter().filter(|b| b.stuck.is_none()).map(|b| (b.at, b.go, b.trail)).collect();
                for (at, go, trail) in from {
                    for a in [-0.45_f32, 0.45] {
                        if self.balls.len() < 9 {
                            let turned = [go[0] * a.cos() - go[1] * a.sin(), go[0] * a.sin() + go[1] * a.cos()];
                            self.balls.push(Ball { at, go: turned, stuck: None, idle: 0.0, trail });
                        }
                    }
                }
            }
        }
    }

    fn paddle(&mut self, pad: &Pad, out: &mut Out) {
        self.wide += (self.want - self.wide) * 0.12;
        let half = self.wide / 2.0;
        self.x += pad.dx() * 235.0 * DT;
        if pad.moved
            && let Some((x, _)) = pad.at
        {
            self.x = x;
        }
        self.x = self.x.clamp(SIDE as f32 + half, (W - SIDE) as f32 - half);
        (self.jam, self.gun, self.hot, self.cool) = (self.jam - DT, self.gun - DT, self.hot - DT, self.cool - DT);
        let fire = pad.hit(key::A) || pad.click;
        if fire {
            for b in &mut self.balls {
                if let Some(off) = b.stuck.take() {
                    b.go = aim(off, half);
                    out.bip(Sound::Bounce);
                }
            }
        }
        if self.gun > 0.0 && self.cool <= 0.0 && (fire || pad.held(key::A) || pad.down) {
            self.cool = 0.25;
            self.shots.extend([[self.x - half + 4.0, DECK - 4.0], [self.x + half - 4.0, DECK - 4.0]]);
            out.at(Sound::Shot, 1.3);
        }
    }

    fn roll(&mut self, out: &mut Out) {
        let half = self.wide / 2.0;
        self.speed = (self.speed + 1.6 * DT).min(265.0);
        let mut balls = std::mem::take(&mut self.balls);
        for b in &mut balls {
            b.trail.rotate_right(1);
            b.trail[0] = b.at;
            if let Some(off) = &mut b.stuck {
                *off = off.clamp(-half, half);
                b.at = [self.x + *off, DECK - R - 1.0];
                continue;
            }
            b.idle += DT;
            for _ in 0..3 {
                let part = self.speed * DT / 3.0;
                for axis in 0..2 {
                    let before = b.at[axis];
                    b.at[axis] += b.go[axis] * part;
                    let sign = b.go[axis].signum();
                    let mut edge = b.at;
                    edge[axis] += sign * R;
                    let hit = self.cell(edge[0], edge[1]).or_else(|| {
                        // Les deux coins de ce côté-là.
                        [-R * 0.7, R * 0.7].into_iter().find_map(|o| {
                            let mut c = edge;
                            c[axis] -= sign * 0.8;
                            c[1 - axis] += o;
                            self.cell(c[0], c[1])
                        })
                    });
                    if let Some(k) = hit {
                        let stone = self.wall[k] == b'X';
                        if !stone {
                            b.idle = 0.0;
                        }
                        let left = self.bite(k, out);
                        if !(self.hot > 0.0 && !stone && !left) {
                            b.at[axis] = before;
                            b.go[axis] = -b.go[axis];
                        }
                    }
                }
                if b.at[0] < SIDE as f32 + R || b.at[0] > (W - SIDE) as f32 - R {
                    b.at[0] = b.at[0].clamp(SIDE as f32 + R, (W - SIDE) as f32 - R);
                    b.go[0] = -b.go[0];
                    out.at(Sound::Bounce, 0.8);
                }
                if b.at[1] < TOP as f32 + R {
                    b.at[1] = TOP as f32 + R;
                    b.go[1] = b.go[1].abs();
                    out.at(Sound::Bounce, 0.8);
                }
                if b.go[1] > 0.0 && b.at[1] > DECK - R && b.at[1] < DECK + 5.0 && (b.at[0] - self.x).abs() < half + R {
                    let off = b.at[0] - self.x;
                    self.combo = 0;
                    b.at[1] = DECK - R;
                    b.go = aim(off, half);
                    if self.jam > 0.0 {
                        b.stuck = Some(off);
                        out.bip(Sound::Stick);
                    } else {
                        out.bip(Sound::Bounce);
                    }
                    break;
                }
            }
            // Un pois qui tourne en rond finit par prendre un autre chemin.
            if b.idle > 9.0 {
                b.idle = 4.0;
                let a = self.dice.range(-0.5, 0.5);
                b.go = [b.go[0] * a.cos() - b.go[1] * a.sin(), b.go[0] * a.sin() + b.go[1] * a.cos()];
            }
            if b.go[1].abs() < 0.22 {
                b.go[1] = 0.22 * if b.go[1] < 0.0 { -1.0 } else { 1.0 };
                let n = b.go[0].hypot(b.go[1]);
                b.go = b.go.map(|v| v / n);
            }
        }
        balls.retain(|b| b.at[1] < H as f32 + 8.0);
        self.balls = balls;
    }
}

/// La direction que donne la baguette, selon l'endroit où l'on tape.
fn aim(off: f32, half: f32) -> [f32; 2] {
    let a = (off / half).clamp(-1.0, 1.0) * 1.05;
    [a.sin(), -a.cos()]
}

impl Game for Bricks {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.shake -= DT;
        self.fizz.step();
        self.paddle(pad, out);
        if let Phase::Ready(t) | Phase::Lost(t) | Phase::Clear(t) = &mut self.phase {
            *t -= DT;
            let done = *t <= 0.0;
            for b in &mut self.balls {
                if let Some(off) = b.stuck {
                    b.at = [self.x + off, DECK - R - 1.0];
                }
            }
            if !done {
                return;
            }
            match self.phase {
                Phase::Lost(_) if self.run.lose() => return,
                Phase::Lost(_) => self.serve(),
                Phase::Clear(_) => {
                    self.run.level = self.run.level.saturating_add(1);
                    self.build();
                    self.phase = Phase::Ready(1.8);
                    return;
                }
                _ => {}
            }
            self.phase = Phase::Play;
            return;
        }
        self.roll(out);
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            s[1] -= 260.0 * DT;
            match self.cell(s[0], s[1]) {
                Some(k) => {
                    self.bite(k, out);
                    false
                }
                None => s[1] > TOP as f32,
            }
        });
        self.shots = shots;
        let half = self.wide / 2.0 + 7.0;
        let mut taken = vec![];
        self.gifts.retain_mut(|(at, gift)| {
            at[1] += 58.0 * DT;
            let caught = (at[1] - DECK).abs() < 7.0 && (at[0] - self.x).abs() < half;
            if caught {
                taken.push(*gift);
            }
            !caught && at[1] < H as f32 + 8.0
        });
        for g in taken {
            self.take(g, out);
        }
        if self.wall.iter().all(|b| b".X".contains(b)) {
            self.run.win(500 + self.run.level as u32 * 100, out);
            self.phase = Phase::Clear(1.6);
            out.bip(Sound::Clear);
        } else if self.balls.is_empty() {
            self.fizz.burst(&mut self.dice, self.x, DECK, 30, &[ink::HONEY, ink::WHEAT, ink::BROWN], 90.0);
            self.shake = 0.35;
            self.phase = Phase::Lost(1.2);
            out.bip(Sound::Lost);
        }
    }

    fn draw(&self, c: &mut Canvas) {
        // Une nappe à carreaux, dans la pénombre ; elle change à chaque mur.
        let cloths = [
            (0x2a1220, 0x4a1a2c, 0x6b2038),
            (0x101a38, 0x182a58, 0x22407c),
            (0x10261e, 0x17402f, 0x1f5c40),
            (0x261433, 0x3c1f52, 0x553073),
        ];
        let (a, b, d) = cloths[(self.run.level as usize - 1) % cloths.len()];
        c.paint(ink::FREE, a);
        c.paint(ink::FREE + 1, b);
        c.paint(ink::FREE + 2, d);
        for y in 0..H / 12 + 1 {
            for x in 0..W / 12 + 1 {
                c.rect(x * 12, y * 12, 12, 12, ink::FREE + (x % 2 + y % 2) as u8);
            }
        }
        let jog = if self.shake > 0.0 { ((self.clock * 90.0).sin() * 3.0) as i32 } else { 0 };
        // Le cadre de bois du garde-manger.
        for (x, y, w, h) in [(0, BAR, SIDE, H), (W - SIDE, BAR, SIDE, H), (0, BAR, W, TOP - BAR)] {
            c.rect(x, y, w, h, ink::BROWN);
            c.bevel(x, y, w, h, ink::TAN, ink::BARK);
        }
        for (k, b) in self.wall.iter().enumerate() {
            if *b == b'.' {
                continue;
            }
            let (x, y) = (SIDE + k as i32 % COLS * BW + jog, FIRST + k as i32 / COLS * BH);
            let look = kind(*b);
            c.rect(x + 1, y + 2, BW - 1, BH - 1, ink::BLACK);
            c.rect(x, y, BW - 1, BH - 1, look.fill);
            c.bevel(x, y, BW - 1, BH - 1, look.lit, look.dark);
            match b {
                b'c' | b'o' => {
                    for (i, j) in [(4, 3), (11, 2), (14, 5), (7, 5)] {
                        c.rect(x + i, y + j, 2, 1, look.dark);
                    }
                }
                b'v' => {
                    for (i, j) in [(3, 2), (8, 4), (13, 3), (5, 5), (15, 5)] {
                        c.set(x + i, y + j, ink::NAVY);
                        c.set(x + i + 1, y + j, ink::BLUE);
                    }
                }
                b'H' => {
                    c.rect(x + 2, y + 2, BW - 5, 1, ink::WHEAT);
                    c.line(x + 5, y + 5, x + 9, y + 3, ink::BROWN);
                    c.line(x + 11, y + 5, x + 15, y + 3, ink::BROWN);
                }
                b'X' => {
                    c.rect(x + 5, y + 3, 3, 1, ink::LEAD);
                    c.rect(x + 11, y + 5, 4, 1, ink::LEAD);
                }
                _ => {}
            }
        }
        for (at, gift) in &self.gifts {
            let (letter, tint, _) = gift.look();
            let (x, y) = (at[0] as i32 - 8, at[1] as i32 - 5);
            c.rect(x, y - 1, 16, 12, ink::DEEP);
            c.rect(x - 1, y, 18, 10, ink::DEEP);
            c.rect(x, y, 16, 10, tint);
            c.rect(x + 1, y, 14, 1, ink::WHITE);
            c.bold_mid(x + 8, y + 2, letter, ink::DEEP);
        }
        for s in &self.shots {
            c.rect(s[0] as i32 - 1, s[1] as i32 - 3, 2, 6, ink::GOLD);
        }
        if !matches!(self.phase, Phase::Lost(_)) {
            let (w, y) = (self.wide.round() as i32, DECK as i32);
            let x = self.x.round() as i32 - w / 2;
            c.rect(x - 1, y - 1, w + 2, 9, ink::DEEP);
            c.rect(x + 1, y - 2, w - 2, 11, ink::DEEP);
            c.rect(x, y, w, 7, if self.jam > 0.0 { ink::PINK } else { ink::HONEY });
            c.rect(x + 1, y - 1, w - 2, 9, if self.jam > 0.0 { ink::PINK } else { ink::HONEY });
            c.rect(x + 2, y, w - 4, 2, ink::GOLD);
            c.rect(x + 2, y + 6, w - 4, 2, ink::BROWN);
            for k in 0..(w - 8) / 9 {
                c.line(x + 5 + k * 9, y + 5, x + 9 + k * 9, y + 1, ink::LEMON);
            }
            if self.gun > 0.0 {
                for i in [x + 2, x + w - 6] {
                    c.rect(i, y - 5, 4, 5, ink::GOLD);
                    c.rect(i, y - 6, 4, 1, ink::RED);
                }
            }
        }
        for b in &self.balls {
            let hot = self.hot > 0.0;
            for (k, t) in b.trail.iter().enumerate().skip(1) {
                if b.stuck.is_none() && k % 2 == 1 {
                    c.disc(t[0], t[1], 2.4 - k as f32 * 0.35, if hot { ink::ORANGE } else { ink::GREEN });
                }
            }
            c.disc(b.at[0], b.at[1], R + 1.0, ink::DEEP);
            c.disc(b.at[0], b.at[1], R, if hot { ink::RED } else { ink::LIME });
            c.rect(b.at[0] as i32 - 1, b.at[1] as i32 - 2, 2, 1, ink::WHITE);
        }
        self.fizz.draw(c);
        match self.phase {
            Phase::Ready(_) => {
                let k = self.run.level as usize - 1;
                banner(c, 146, &format!("MUR {}", self.run.level), WALLS[k % WALLS.len()].0);
            }
            Phase::Play if self.balls.iter().any(|b| b.stuck.is_some()) && self.clock % 1.0 < 0.65 => {
                c.shout_mid(W / 2, 176, "UN BOUTON pour lancer", ink::PAPER);
            }
            Phase::Clear(_) => banner(c, 120, "TOUT MANGÉ !", ""),
            _ => {}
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
        let low = self.balls.iter().filter(|b| b.go[1] > 0.0).max_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        let gift = self.gifts.iter().find(|g| g.0[1] > 130.0).map(|g| g.0[0]);
        let goal = low.map(|b| b.at[0] + (self.clock * 0.7).sin() * self.wide * 0.4).or(gift).unwrap_or(self.x) - self.x;
        super::press(
            key::A
                | if goal > 4.0 {
                    key::RIGHT
                } else if goal < -4.0 {
                    key::LEFT
                } else {
                    0
                },
        )
    }
    fn eye(&self) -> (f32, f32) {
        (160.0, if self.balls.iter().any(|b| b.at[1] < 120.0) { 90.0 } else { 180.0 })
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.build();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_well_built() {
        for (name, wall) in WALLS {
            assert!(wall.iter().all(|r| r.len() == COLS as usize), "{name}");
        }
    }

    #[test]
    fn a_ball_eats_bounces_and_never_leaves_sideways() {
        for level in 1..=8 {
            let (mut g, mut out) = (Bricks::new(level as u32), Out::default());
            g.run.level = level;
            g.build();
            g.phase = Phase::Play;
            let start = g.wall.iter().filter(|b| **b != b'.').count();
            for k in 0..6_000 {
                // Une baguette parfaite : elle suit la balle la plus basse.
                let low = g.balls.iter().max_by(|a, b| a.at[1].total_cmp(&b.at[1])).map_or(160.0, |b| b.at[0]);
                let pad = Pad { hit: key::A, moved: true, at: Some((low + (k % 37) as f32 - 18.0, 0.0)), ..Pad::default() };
                g.step(&pad, &mut out);
                assert!(g.balls.iter().all(|b| b.at[0] >= SIDE as f32 && b.at[0] <= (W - SIDE) as f32 && b.at[1] >= TOP as f32));
                if g.run.level > level {
                    break;
                }
            }
            assert!(g.run.level > level || g.wall.iter().filter(|b| **b != b'.').count() < start / 2, "mur {level} trop coriace");
        }
    }
}
