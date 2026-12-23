//! La Meule : grimper tout en haut du moulin, pendant que l'oie fait rouler les fromages.

use super::{BAR, DT, Fizz, Game, H, Run, W, banner, bar, flash};
use crate::canvas::{Art, Canvas, Pose, ink};
use crate::{Dice, Out, Pad, Sound, art, key, spaced};

/// Un plancher : d'où à où, un peu en pente ; et s'il avance tout seul, à quelle vitesse.
struct Floor {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    belt: f32,
}

const fn floor(x0: f32, y0: f32, x1: f32, y1: f32) -> Floor {
    Floor { x0, y0, x1, y1, belt: 0.0 }
}
const fn belt(x0: f32, x1: f32, y: f32, belt: f32) -> Floor {
    Floor { x0, y0: y, x1, y1: y, belt }
}

impl Floor {
    fn at(&self, x: f32) -> Option<f32> {
        (x >= self.x0 && x <= self.x1).then(|| self.y0 + (self.y1 - self.y0) * (x - self.x0) / (self.x1 - self.x0))
    }
    /// De quel côté ça roule.
    fn slope(&self) -> f32 {
        if self.belt != 0.0 { self.belt.signum() } else { (self.y1 - self.y0).signum() * if self.y1 == self.y0 { 0.0 } else { 1.0 } }
    }
}

/// Une échelle : où, et de quel plancher à quel autre, du bas vers le haut.
type Ladder = (f32, usize, usize);

struct Stage {
    name: &'static str,
    floors: &'static [Floor],
    ladders: &'static [Ladder],
    /// L'oie, son plancher ; la cloche, le sien ; le départ.
    goose: (f32, usize),
    goal: (f32, usize),
    start: f32,
    pins: &'static [(f32, usize)],
    rats: &'static [(f32, usize)],
}

static STAGES: [Stage; 3] = [
    Stage {
        name: "La pente douce",
        floors: &[
            floor(0.0, 228.0, 320.0, 234.0),
            floor(0.0, 188.0, 292.0, 198.0),
            floor(28.0, 164.0, 320.0, 154.0),
            floor(0.0, 120.0, 292.0, 130.0),
            floor(28.0, 96.0, 320.0, 86.0),
            floor(0.0, 60.0, 250.0, 64.0),
            floor(118.0, 38.0, 196.0, 38.0),
        ],
        ladders: &[
            (272.0, 0, 1),
            (120.0, 0, 1),
            (48.0, 1, 2),
            (170.0, 1, 2),
            (272.0, 2, 3),
            (110.0, 2, 3),
            (48.0, 3, 4),
            (196.0, 3, 4),
            (232.0, 4, 5),
            (180.0, 5, 6),
        ],
        goose: (44.0, 5),
        goal: (134.0, 6),
        start: 24.0,
        pins: &[(236.0, 1), (60.0, 3)],
        rats: &[],
    },
    Stage {
        name: "Les tapis de farine",
        floors: &[
            floor(0.0, 232.0, 320.0, 232.0),
            belt(20.0, 144.0, 196.0, 26.0),
            belt(176.0, 300.0, 196.0, -26.0),
            floor(0.0, 160.0, 96.0, 160.0),
            belt(112.0, 208.0, 160.0, 34.0),
            floor(224.0, 160.0, 320.0, 160.0),
            belt(28.0, 150.0, 126.0, -30.0),
            belt(170.0, 292.0, 126.0, 30.0),
            floor(0.0, 92.0, 320.0, 92.0),
            floor(40.0, 60.0, 280.0, 60.0),
            floor(120.0, 38.0, 200.0, 38.0),
        ],
        ladders: &[
            (36.0, 0, 1),
            (284.0, 0, 2),
            (84.0, 1, 3),
            (236.0, 2, 5),
            (136.0, 1, 4),
            (184.0, 2, 4),
            (52.0, 3, 6),
            (268.0, 5, 7),
            (120.0, 4, 6),
            (200.0, 4, 7),
            (76.0, 6, 8),
            (244.0, 7, 8),
            (160.0, 8, 9),
            (188.0, 9, 10),
        ],
        goose: (64.0, 9),
        goal: (134.0, 10),
        start: 160.0,
        pins: &[(16.0, 3), (304.0, 5)],
        rats: &[(100.0, 0), (30.0, 3)],
    },
    Stage {
        name: "Les poutres du grenier",
        floors: &[
            floor(0.0, 234.0, 320.0, 228.0),
            floor(0.0, 198.0, 120.0, 202.0),
            floor(150.0, 200.0, 320.0, 194.0),
            floor(30.0, 168.0, 186.0, 160.0),
            floor(214.0, 162.0, 304.0, 162.0),
            floor(0.0, 126.0, 104.0, 130.0),
            floor(130.0, 132.0, 290.0, 124.0),
            floor(20.0, 98.0, 200.0, 90.0),
            floor(226.0, 92.0, 320.0, 92.0),
            floor(60.0, 58.0, 300.0, 62.0),
            floor(130.0, 38.0, 206.0, 38.0),
        ],
        ladders: &[
            (24.0, 0, 1),
            (300.0, 0, 2),
            (100.0, 1, 3),
            (166.0, 2, 3),
            (232.0, 2, 4),
            (44.0, 3, 5),
            (150.0, 3, 6),
            (280.0, 4, 6),
            (30.0, 5, 7),
            (184.0, 6, 7),
            (240.0, 6, 8),
            (76.0, 7, 9),
            (290.0, 8, 9),
            (194.0, 9, 10),
        ],
        goose: (268.0, 9),
        goal: (146.0, 10),
        start: 160.0,
        pins: &[(20.0, 5), (296.0, 4)],
        rats: &[(60.0, 3), (240.0, 6), (120.0, 7)],
    },
];

const WHEEL: Art = &[
    "...88888...",
    ".889998888.",
    ".899u88988.",
    "8998888888u",
    "8988888u88u",
    "888u888888u",
    "8888888888u",
    "888888u88uu",
    ".88u88888u.",
    ".u888888uu.",
    "...uuuuu...",
];
const PIN: Art = &["..........d.", ".vvvvvvvv.dd", "dvcvvvvcvvd.", ".vvvvvvvv...", "............"];
const RAT: [Art; 2] = [
    &["......44....", ".....4oo4...", "..oooooooo..", ".oooooooo1o4", "4ooooooooo..", "4.oo...oo..."],
    &["......44....", ".....4oo4...", "..oooooooo..", ".oooooooo1o4", "4ooooooooo..", ".4..ooo....."],
];

struct Cheese {
    at: [f32; 2],
    fall: f32,
    floor: Option<usize>,
    ladder: Option<Ladder>,
    dir: f32,
    /// Déjà sauté : on ne paie qu'une fois.
    jumped: bool,
    spin: f32,
}

struct Rat {
    x: f32,
    floor: usize,
    dir: f32,
    out: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Floor(usize),
    Ladder(Ladder),
    Air,
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    Clear(f32),
}

pub struct Mill {
    run: Run,
    dice: Dice,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    way: Way,
    left: bool,
    stride: f32,
    pins: Vec<(f32, usize)>,
    pin: f32,
    cheeses: Vec<Cheese>,
    rats: Vec<Rat>,
    next: f32,
    honk: f32,
    bonus: f32,
    phase: Phase,
    clock: f32,
    fizz: Fizz,
}

impl Mill {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(3),
            dice: Dice::new(seed),
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            way: Way::Floor(0),
            left: false,
            stride: 0.0,
            pins: vec![],
            pin: 0.0,
            cheeses: vec![],
            rats: vec![],
            next: 1.5,
            honk: 0.0,
            bonus: 0.0,
            phase: Phase::Ready(2.0),
            clock: 0.0,
            fizz: Fizz::default(),
        };
        game.enter();
        game
    }

    fn stage(&self) -> &'static Stage {
        &STAGES[(self.run.level as usize - 1) % STAGES.len()]
    }

    fn enter(&mut self) {
        let s = self.stage();
        self.x = s.start;
        self.y = s.floors[0].at(s.start).unwrap_or(230.0);
        (self.vx, self.vy, self.way, self.left, self.pin) = (0.0, 0.0, Way::Floor(0), false, 0.0);
        self.pins = s.pins.to_vec();
        self.cheeses.clear();
        self.rats = s.rats.iter().map(|(x, f)| Rat { x: *x, floor: *f, dir: 1.0, out: 0.0 }).collect();
        self.next = 1.2;
        self.bonus = 5_000.0;
    }

    fn walk(&mut self, pad: &Pad, out: &mut Out) {
        let s = self.stage();
        let before = self.y;
        match self.way {
            Way::Floor(f) => {
                self.vx = pad.dx() * 62.0;
                if self.vx != 0.0 {
                    self.left = self.vx < 0.0;
                    let old = self.stride;
                    self.stride += DT * 9.0;
                    if (old / 2.0) as i32 != (self.stride / 2.0) as i32 {
                        out.at(Sound::Step, 1.0);
                    }
                }
                self.x = (self.x + (self.vx + s.floors[f].belt) * DT).clamp(6.0, W as f32 - 6.0);
                match s.floors[f].at(self.x) {
                    Some(y) => self.y = y,
                    None => (self.way, self.vy) = (Way::Air, 0.0),
                }
                if self.pin <= 0.0 {
                    if pad.hit(key::A) {
                        (self.way, self.vy) = (Way::Air, -112.0);
                        out.bip(Sound::Jump);
                    } else if pad.held(key::UP | key::DOWN) {
                        let up = pad.held(key::UP);
                        let near = |l: &&Ladder| (l.0 - self.x).abs() < 6.0 && if up { l.1 == f } else { l.2 == f };
                        if let Some(l) = s.ladders.iter().find(near) {
                            self.way = Way::Ladder(*l);
                            self.x = l.0;
                        }
                    }
                }
            }
            Way::Ladder(l) => {
                let (low, high) = ends(s, l);
                self.y += pad.dy() * 46.0 * DT;
                if pad.dy() != 0.0 {
                    let old = self.stride;
                    self.stride += DT * 7.0;
                    if (old / 2.0) as i32 != (self.stride / 2.0) as i32 {
                        out.bip(Sound::Climb);
                    }
                }
                if self.y <= high {
                    (self.y, self.way) = (high, Way::Floor(l.2));
                } else if self.y >= low {
                    (self.y, self.way) = (low, Way::Floor(l.1));
                }
            }
            Way::Air => {
                self.x = (self.x + self.vx * DT).clamp(6.0, W as f32 - 6.0);
                self.vy = (self.vy + 340.0 * DT).min(220.0);
                self.y += self.vy * DT;
                if self.vy > 0.0 {
                    let under = |f: &Floor| f.at(self.x).filter(|y| before <= y + 2.0 && self.y >= *y);
                    if let Some((k, y)) = s.floors.iter().enumerate().find_map(|(k, f)| Some((k, under(f)?))) {
                        (self.y, self.way, self.vy) = (y, Way::Floor(k), 0.0);
                    }
                }
            }
        }
        if let Some(k) =
            self.pins.iter().position(|(x, f)| (x - self.x).abs() < 9.0 && s.floors[*f].at(*x).is_some_and(|y| (y - self.y).abs() < 22.0))
        {
            self.pins.remove(k);
            self.pin = 8.0;
            self.run.win(100, out);
            out.bip(Sound::Bonus);
        }
        self.pin -= DT;
    }

    fn throw(&mut self, out: &mut Out) {
        let s = self.stage();
        self.next -= DT;
        self.honk -= DT;
        if self.next > 0.0 {
            return;
        }
        let lvl = self.run.level as f32;
        self.next = self.dice.range(0.8, 1.2) * (2.7 - lvl * 0.13).max(1.3);
        self.honk = 0.5;
        let (x, f) = s.goose;
        let dir = if s.floors[f].slope() == 0.0 { if self.dice.chance(0.5) { 1.0 } else { -1.0 } } else { s.floors[f].slope() };
        let at = [x + dir * 14.0, s.floors[f].at(x).unwrap_or(60.0)];
        self.cheeses.push(Cheese { at, fall: 0.0, floor: Some(f), ladder: None, dir, jumped: false, spin: 0.0 });
        out.bip(Sound::Honk);
    }

    fn roll(&mut self) {
        let s = self.stage();
        let speed = (66.0 + self.run.level as f32 * 5.0).min(118.0);
        let hero = self.y;
        for c in &mut self.cheeses {
            c.spin += DT * c.dir * 9.0;
            if let Some(l) = c.ladder {
                c.at[1] += speed * 0.7 * DT;
                let (low, _) = ends(s, l);
                if c.at[1] >= low {
                    c.at[1] = low;
                    (c.ladder, c.floor) = (None, Some(l.1));
                    c.dir = turn(&s.floors[l.1], -c.dir);
                }
            } else if let Some(f) = c.floor {
                let old = c.at[0];
                c.at[0] += c.dir * speed * DT;
                match s.floors[f].at(c.at[0]) {
                    Some(y) => c.at[1] = y,
                    None => (c.floor, c.fall) = (None, 10.0),
                }
                // Une échelle ? Peut-être, et surtout si quelqu'un grimpe dessous.
                let crossed = s.ladders.iter().find(|l| l.2 == f && (l.0 - old) * (l.0 - c.at[0]) <= 0.0);
                if let Some(l) = crossed
                    && hero > c.at[1] + 6.0
                    && self.dice.chance(0.3)
                {
                    c.ladder = Some(*l);
                    c.floor = None;
                    c.at[0] = l.0;
                }
            } else {
                let before = c.at[1];
                c.fall = (c.fall + 320.0 * DT).min(200.0);
                c.at[1] += c.fall * DT;
                c.at[0] += c.dir * 22.0 * DT;
                let land = s
                    .floors
                    .iter()
                    .enumerate()
                    .find_map(|(k, f)| f.at(c.at[0]).filter(|y| before <= y + 1.0 && c.at[1] >= *y).map(|y| (k, y)));
                if let Some((k, y)) = land {
                    (c.floor, c.at[1]) = (Some(k), y);
                    c.dir = turn(&s.floors[k], -c.dir);
                }
            }
        }
        self.cheeses.retain(|c| c.at[0] > -12.0 && c.at[0] < W as f32 + 12.0 && c.at[1] < H as f32 + 12.0);
        for r in &mut self.rats {
            r.out -= DT;
            if r.out > 0.0 {
                continue;
            }
            r.x += r.dir * (24.0 + self.run.level as f32 * 2.0) * DT;
            let f = &s.floors[r.floor];
            if r.x < f.x0.max(0.0) + 8.0 || r.x > f.x1.min(W as f32) - 8.0 {
                r.dir = if r.x < (f.x0 + f.x1) / 2.0 { 1.0 } else { -1.0 };
            }
        }
    }

    fn meet(&mut self, out: &mut Out) {
        let s = self.stage();
        let (x, y) = (self.x, self.y);
        let reach = if self.left { x - 13.0..x + 5.0 } else { x - 5.0..x + 13.0 };
        let mut hits = vec![];
        let mut hurt = false;
        for c in &mut self.cheeses {
            let (dx, dy) = ((c.at[0] - x).abs(), c.at[1] - y);
            if self.pin > 0.0 && reach.contains(&c.at[0]) && dy.abs() < 16.0 {
                hits.push(c.at);
                c.at[1] = 1_000.0;
            } else if dx < 8.5 && dy > -13.0 && dy < 8.0 {
                hurt = true;
            } else if self.way == Way::Air && dx < 5.0 && (8.0..32.0).contains(&dy) && !c.jumped {
                c.jumped = true;
                self.run.win(100, out);
                self.fizz.say(x, y - 20.0, "100", ink::LEMON);
                out.bip(Sound::Pick);
            }
        }
        for r in self.rats.iter_mut().filter(|r| r.out <= 0.0) {
            let ry = s.floors[r.floor].at(r.x).unwrap_or(0.0);
            if self.pin > 0.0 && reach.contains(&r.x) && (ry - y).abs() < 14.0 {
                hits.push([r.x, ry]);
                r.out = 9.0;
            } else if (r.x - x).abs() < 9.0 && ry - y < 6.0 && ry - y > -12.0 {
                hurt = true;
            }
        }
        for [hx, hy] in hits {
            let points = *self.dice.pick(&[300, 300, 500, 800]);
            self.run.win(points, out);
            self.fizz.say(hx, hy - 16.0, spaced(points), ink::GOLD);
            self.fizz.burst(&mut self.dice, hx, hy - 6.0, 16, &[ink::GOLD, ink::LEMON, ink::HONEY], 80.0);
            out.bip(Sound::Smash);
        }
        let (gx, gf) = s.goose;
        hurt |= (gx - x).abs() < 12.0 && s.floors[gf].at(gx).is_some_and(|gy| (gy - y).abs() < 14.0);
        self.bonus -= 42.0 * DT;
        if hurt || self.bonus <= 0.0 {
            self.phase = Phase::Lost(1.8);
            self.vy = -90.0;
            out.bip(Sound::Lost);
            return;
        }
        let (bx, bf) = s.goal;
        if (bx - x).abs() < 9.0 && s.floors[bf].at(bx).is_some_and(|by| (by - y).abs() < 6.0) {
            let points = self.bonus as u32 / 100 * 100;
            self.run.win(points, out);
            self.fizz.say(x, y - 18.0, format!("+{}", spaced(points)), ink::MINT);
            self.phase = Phase::Clear(2.2);
            out.bip(Sound::Bell);
            out.bip(Sound::Clear);
        }
    }
}

/// Le bas et le haut d'une échelle.
fn ends(s: &Stage, l: Ladder) -> (f32, f32) {
    (s.floors[l.1].at(l.0).unwrap_or(230.0), s.floors[l.2].at(l.0).unwrap_or(60.0))
}

/// De quel côté repart un fromage : la pente décide, sinon l'élan.
fn turn(f: &Floor, or: f32) -> f32 {
    if f.slope() == 0.0 { or } else { f.slope() }
}

impl Game for Mill {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.fizz.step();
        match &mut self.phase {
            Phase::Ready(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.phase = Phase::Play;
                }
            }
            Phase::Lost(t) => {
                *t -= DT;
                let done = *t <= 0.0;
                self.vy += 300.0 * DT;
                self.y += self.vy * DT;
                if done && !self.run.lose() {
                    self.enter();
                    self.phase = Phase::Ready(1.0);
                }
            }
            Phase::Clear(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.run.level = self.run.level.saturating_add(1);
                    self.enter();
                    self.phase = Phase::Ready(2.0);
                }
            }
            Phase::Play => {
                self.walk(pad, out);
                self.throw(out);
                self.roll();
                self.meet(out);
            }
        }
    }

    fn draw(&self, c: &mut Canvas) {
        let s = self.stage();
        // L'intérieur d'un moulin, le soir : des planches, une lucarne, la grande roue.
        let (a, b) = [(0x2a1a3c, 0x33204a), (0x16283c, 0x1c3350), (0x33201c, 0x402a22)][(self.run.level as usize - 1) % 3];
        c.paint(ink::FREE, a);
        c.paint(ink::FREE + 1, b);
        c.paint(ink::FREE + 2, crate::canvas::mix(a, 0xffffff, 0.12));
        c.clear(ink::FREE);
        for x in 0..W / 20 + 1 {
            c.rect(x * 20, BAR, 19, H, ink::FREE + 1);
        }
        c.disc(286.0, 60.0, 21.0, ink::FREE + 2);
        c.disc(286.0, 60.0, 18.0, ink::NAVY);
        c.disc(294.0, 52.0, 5.0, ink::PAPER);
        c.disc(296.5, 50.5, 4.5, ink::NAVY);
        c.rect(285, 42, 2, 36, ink::FREE + 2);
        c.rect(268, 59, 36, 2, ink::FREE + 2);
        for k in 0..8 {
            let a = self.clock * 0.25 + k as f32 * std::f32::consts::FRAC_PI_4;
            let (x, y) = (160.0 + a.cos() * 74.0, 150.0 + a.sin() * 74.0);
            c.line(160, 150, x as i32, y as i32, ink::FREE + 2);
            c.disc(x, y, 5.0, ink::FREE + 2);
        }
        for r in [60.0, 61.0, 62.0] {
            c.ring(160.0, 150.0, r, ink::FREE + 2);
        }
        for l in s.ladders {
            let (low, high) = ends(s, *l);
            let x = l.0 as i32;
            c.rect(x - 6, high as i32, 2, (low - high) as i32, ink::SKY);
            c.rect(x + 5, high as i32, 2, (low - high) as i32, ink::SKY);
            for k in 0..((low - high) / 5.0) as i32 {
                c.rect(x - 4, high as i32 + 3 + k * 5, 9, 1, ink::ICE);
            }
        }
        for f in s.floors {
            let (x0, x1) = (f.x0 as i32, f.x1 as i32);
            for x in x0..x1 {
                let y = f.at(x as f32).unwrap_or(0.0).round() as i32;
                if f.belt != 0.0 {
                    let roll = ((x as f32 - self.clock * f.belt) / 5.0).floor() as i32;
                    c.rect(x, y, 1, 2, if roll.rem_euclid(2) == 0 { ink::SILVER } else { ink::GREY });
                    c.rect(x, y + 2, 1, 4, ink::SLATE);
                    if (x - x0) % 16 == 8 {
                        c.disc(x as f32, y as f32 + 4.0, 2.0, ink::GREY);
                    }
                } else {
                    c.rect(x, y, 1, 1, ink::PINK);
                    c.rect(x, y + 1, 1, 5, ink::RED);
                    c.rect(x, y + 6, 1, 1, ink::BLOOD);
                    // Une poutre en treillis.
                    let k = (x - x0).rem_euclid(10);
                    c.rect(x, y + 1 + if k < 5 { k } else { 9 - k }, 1, 1, ink::BLOOD);
                }
            }
        }
        let spot = |(x, f): (f32, usize)| (x, s.floors[f].at(x).unwrap_or(0.0));
        let (bx, by) = spot(s.goal);
        let swing = if matches!(self.phase, Phase::Clear(_)) { ((self.clock * 14.0).sin() * 2.0).round() } else { 0.0 };
        c.stand(art::BELL, bx + swing, by - 3.0, false);
        let (gx, gy) = spot(s.goose);
        let faces = s.floors[s.goose.1].slope() < 0.0;
        c.stand(art::GOOSE[(self.honk > 0.0) as usize], gx, gy, faces);
        // Sa réserve.
        for (i, j) in [(0, 0), (12, 0), (6, 10)] {
            c.stand(WHEEL, gx + if faces { 26.0 } else { -36.0 } + i as f32, gy - j as f32, false);
        }
        for p in &self.pins {
            let (x, y) = spot(*p);
            c.stand(PIN, x, y - 10.0 + (self.clock * 4.0).sin(), false);
        }
        for ch in &self.cheeses {
            let turn = ch.spin.rem_euclid(4.0) as i32;
            let how = Pose { flip: turn == 1 || turn == 2, down: turn >= 2, edge: Some(ink::DEEP), ..Pose::default() };
            c.put(WHEEL, ch.at[0], ch.at[1] + 0.5, how);
        }
        for r in self.rats.iter().filter(|r| r.out <= 0.0) {
            let (x, y) = spot((r.x, r.floor));
            c.stand(RAT[(self.clock * 8.0) as usize % 2], x, y, r.dir < 0.0);
        }
        let (x, y) = (self.x, self.y);
        if let Phase::Lost(t) = self.phase {
            let how = Pose { down: t < 1.4, edge: Some(ink::DEEP), ..Pose::default() };
            if y < H as f32 + 20.0 {
                c.put(art::KID[3], x, y, how);
            }
        } else {
            let frame = match self.way {
                Way::Ladder(_) => None,
                Way::Air => Some(3),
                Way::Floor(_) if self.vx != 0.0 => Some([1, 0, 2, 0][self.stride as usize % 4]),
                Way::Floor(_) => Some(0),
            };
            match frame {
                Some(k) => c.stand(art::KID[k], x, y, self.left),
                None => c.stand(art::KID_BACK, x, y, self.stride as usize % 2 == 0),
            }
            if self.pin > 0.0 && (self.pin > 2.0 || self.pin % 0.3 < 0.2) {
                // Le rouleau monte et s'abat.
                let side = if self.left { -1.0 } else { 1.0 };
                let (px, py) = if self.clock % 0.3 < 0.15 { (x + side * 2.0, y - 17.0) } else { (x + side * 11.0, y - 4.0) };
                c.stand(PIN, px, py, !self.left);
            }
            if self.pin > 0.0 && self.pin < 2.0 && self.pin % 0.3 < 0.1 {
                c.put(art::KID[0], x, y, flash(ink::PAPER));
            }
        }
        self.fizz.draw(c);
        // Le temps, en points qui fondent.
        c.rect(W - 62, BAR + 4, 58, 13, ink::DEEP);
        c.frame(W - 62, BAR + 4, 58, 13, ink::PURPLE);
        c.bold_end(
            W - 8,
            BAR + 7,
            &spaced(self.bonus.max(0.0) as u32 / 100 * 100),
            if self.bonus < 1_000.0 { ink::RED } else { ink::MINT },
        );
        if matches!(self.phase, Phase::Ready(_)) {
            banner(c, 108, &format!("ÉTAGE {}", self.run.level), s.name);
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
        let s = self.stage();
        let f = match self.way {
            Way::Floor(f) => f,
            Way::Ladder(_) => return super::press(key::UP),
            Way::Air => return Pad::default(),
        };
        // Un fromage arrive : on saute.
        let close = |x: f32, y: f32, dir: f32| (y - self.y).abs() < 9.0 && (x - self.x) * dir < 0.0 && (x - self.x).abs() < 21.0;
        let roll = self.cheeses.iter().any(|c| close(c.at[0], c.at[1], c.dir));
        if roll || self.rats.iter().any(|r| r.floor == f && r.out <= 0.0 && close(r.x, self.y, r.dir)) {
            return super::press(key::A);
        }
        // À chaque vie, il essaie une autre échelle.
        let ways: Vec<f32> = s.ladders.iter().filter(|l| l.1 == f).map(|l| l.0).collect();
        let goal = if f == s.goal.1 { Some(s.goal.0) } else { ways.get((f + self.run.lives as usize) % ways.len().max(1)).copied() };
        let goal = goal.unwrap_or(160.0);
        let side = goal - self.x;
        // Quelque chose va passer par là : on attend.
        let looms = |c: &Cheese| {
            c.at[1] < self.y + 6.0
                && c.at[1] > self.y - 48.0
                && (c.at[0] - goal).abs() < 46.0
                && (c.floor.is_none() || (goal - c.at[0]) * c.dir > -24.0)
        };
        if side.abs() < 62.0 && self.cheeses.iter().any(looms) {
            return Pad::default();
        }
        let k = if side.abs() < 4.0 {
            key::UP
        } else if side > 0.0 {
            key::RIGHT
        } else {
            key::LEFT
        };
        Pad { held: k, ..Pad::default() }
    }
    fn eye(&self) -> (f32, f32) {
        (self.x, self.y - 24.0)
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.enter();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_can_be_climbed() {
        for s in &STAGES {
            for l in s.ladders {
                assert!(
                    s.floors[l.1].at(l.0).is_some() && s.floors[l.2].at(l.0).is_some(),
                    "{} : une échelle dans le vide en {}",
                    s.name,
                    l.0
                );
                let (low, high) = ends(s, *l);
                assert!(low > high + 12.0, "{} : une échelle à l'envers en {}", s.name, l.0);
            }
            let (mut seen, mut stack) = (vec![0], vec![0]);
            while let Some(f) = stack.pop() {
                for l in s.ladders.iter().filter(|l| l.1 == f || l.2 == f) {
                    let n = if l.1 == f { l.2 } else { l.1 };
                    if !seen.contains(&n) {
                        seen.push(n);
                        stack.push(n);
                    }
                }
            }
            assert_eq!(seen.len(), s.floors.len(), "{} : un plancher inaccessible", s.name);
            for (x, f) in s.pins.iter().chain(s.rats).chain([&s.goose, &s.goal]) {
                assert!(s.floors[*f].at(*x).is_some(), "{} : quelqu'un flotte en {x}", s.name);
            }
        }
    }

    #[test]
    fn climbing_works_and_cheese_hurts() {
        let (mut g, mut out) = (Mill::new(4), Out::default());
        g.phase = Phase::Play;
        (g.x, g.next) = (120.0, 99.0);
        g.y = STAGES[0].floors[0].at(120.0).unwrap_or(0.0);
        for _ in 0..90 {
            g.step(&Pad { held: key::UP, ..Pad::default() }, &mut out);
        }
        assert_eq!(g.way, Way::Floor(1), "on arrive en haut de l'échelle");
        g.cheeses.push(Cheese { at: [g.x - 20.0, g.y], fall: 0.0, floor: Some(1), ladder: None, dir: 1.0, jumped: false, spin: 0.0 });
        for _ in 0..200 {
            g.step(&Pad::default(), &mut out);
        }
        assert_eq!(g.run.lives, 2);
    }

    #[test]
    fn the_bell_opens_the_next_floor() {
        let (mut g, mut out) = (Mill::new(4), Out::default());
        g.phase = Phase::Play;
        let (x, f) = STAGES[0].goal;
        (g.x, g.way) = (x, Way::Floor(f));
        g.y = STAGES[0].floors[f].at(x).unwrap_or(0.0);
        for _ in 0..200 {
            g.step(&Pad::default(), &mut out);
        }
        assert_eq!(g.run.level, 2);
        assert!(g.run.points >= 4_000);
    }
}
