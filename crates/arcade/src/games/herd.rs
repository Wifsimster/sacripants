//! Le Troupeau : Blanquette ramène les moutons égarés, qui la suivent en file. Un loup compte les derniers.

use super::{BAR, DT, Fizz, Game, H, Run, W, banner, bar};
use crate::canvas::{Canvas, ink};
use crate::{Dice, Out, Pad, Sound, art, key};

const COLS: i32 = 20;
const ROWS: i32 = 14;
const CELL: i32 = 16;
/// Le portail de la bergerie, dans la barrière du haut.
const GATE: [i32; 2] = [9, 10];

/// Ce qui pousse au milieu du pré : haies, mares et rochers. La barrière fait le tour toute seule.
const FIELDS: [(&str, [&str; 12]); 6] = [
    ("Le pré du haut", ["..................", "", "", "", "", "", "", "", "", "", "", ""]),
    ("La mare aux canards", ["", "", "", "......OOOOOO", ".....OOOOOOOO", ".....OOOOOOOO", "......OOOOOO", "", "", "", "", ""]),
    (
        "Les quatre haies",
        [
            "",
            "...####....####...",
            "...#..........#...",
            "...#..........#...",
            "",
            "",
            "...#..........#...",
            "...#..........#...",
            "...####....####...",
            "",
            "",
            "",
        ],
    ),
    ("Le jardin du maire", ["", "", "..##############..", "", "", "########..########", "", "", "", "", "..#####....#####..", ""]),
    (
        "Les rochers de Firmin",
        [
            "",
            "..R....R....R.....",
            "",
            "....R.....OO...R..",
            "..........OOO.....",
            ".R....R....O...R..",
            "",
            "...R.....R....R...",
            "",
            "",
            ".....R......R..R..",
            "",
        ],
    ),
    (
        "Le labyrinthe de Mamie",
        [
            "",
            ".####.##..##.####.",
            ".#..............#.",
            ".#.####.##.####.#.",
            "...#..........#...",
            ".#.#.OO....OO.#.#.",
            ".#.#.OO....OO.#.#.",
            "...#..........#...",
            ".#.####.##.####.#.",
            "",
            ".####.######.####.",
            "",
        ],
    ),
];

struct Wolf {
    at: [i32; 2],
    from: [i32; 2],
    go: f32,
    /// Il s'enfuit, la queue basse ou la gueule pleine.
    away: bool,
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    /// On rentre à la bergerie, un par un.
    Home,
}

pub struct Herd {
    run: Run,
    dice: Dice,
    ground: Vec<u8>,
    /// Blanquette d'abord, puis chacun ; la dernière case est celle que la queue vient de quitter.
    path: Vec<[i32; 2]>,
    dir: [i32; 2],
    turns: Vec<[i32; 2]>,
    go: f32,
    stray: [i32; 2],
    clover: Option<([i32; 2], f32)>,
    need: usize,
    wolf: Option<Wolf>,
    next_wolf: f32,
    phase: Phase,
    home: usize,
    clock: f32,
    fizz: Fizz,
}

fn mid(p: [f32; 2]) -> (f32, f32) {
    ((p[0] + 0.5) * CELL as f32, BAR as f32 + (p[1] + 0.5) * CELL as f32)
}

impl Herd {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(3),
            dice: Dice::new(seed),
            ground: vec![],
            path: vec![],
            dir: [1, 0],
            turns: vec![],
            go: 0.0,
            stray: [12, 10],
            clover: None,
            need: 0,
            wolf: None,
            next_wolf: 0.0,
            phase: Phase::Ready(2.0),
            home: 0,
            clock: 0.0,
            fizz: Fizz::default(),
        };
        game.field();
        game
    }

    fn field(&mut self) {
        let (_, rows) = FIELDS[(self.run.level as usize - 1) % FIELDS.len()];
        self.ground = vec![b'.'; (COLS * ROWS) as usize];
        for y in 0..ROWS {
            for x in 0..COLS {
                let edge = x == 0 || y == 0 || x == COLS - 1 || y == ROWS - 1;
                let inside = || rows.get(y as usize - 1).and_then(|r| r.as_bytes().get(x as usize - 1)).copied().unwrap_or(b'.');
                self.ground[(y * COLS + x) as usize] = if edge { b'=' } else { inside() };
            }
        }
        self.need = (6 + self.run.level as usize * 2).min(20);
        self.line_up();
    }

    fn line_up(&mut self) {
        self.path = (0..4).map(|k| [5 - k, 10]).collect();
        (self.dir, self.go, self.home) = ([1, 0], 0.0, 0);
        self.turns.clear();
        self.wolf = None;
        self.next_wolf = 9.0;
        self.clover = None;
        self.stray = self.somewhere();
    }

    /// Combien de moutons suivent Blanquette.
    fn herd(&self) -> usize {
        self.path.len() - 2
    }
    fn open(&self) -> bool {
        self.herd() > self.need
    }

    fn blocked(&self, p: [i32; 2]) -> bool {
        if !(0..COLS).contains(&p[0]) || !(0..ROWS).contains(&p[1]) {
            return true;
        }
        if p[1] == 0 && GATE.contains(&p[0]) {
            return !self.open();
        }
        self.ground[(p[1] * COLS + p[0]) as usize] != b'.'
    }

    /// Une case libre, pas trop près du museau.
    fn somewhere(&mut self) -> [i32; 2] {
        let head = self.path[0];
        let far = |p: [i32; 2]| (p[0] - head[0]).abs() + (p[1] - head[1]).abs() > 4;
        for _ in 0..400 {
            let p = [1 + self.dice.index(18) as i32, 1 + self.dice.index(12) as i32];
            let taken = self.path.contains(&p) || self.clover.is_some_and(|c| c.0 == p) || p == self.stray;
            // Pas au fond d'un cul-de-sac : il faut pouvoir en ressortir.
            let ways = [[0, 1], [1, 0], [0, -1], [-1, 0]].iter().filter(|d| !self.blocked([p[0] + d[0], p[1] + d[1]])).count();
            if !self.blocked(p) && !taken && far(p) && ways >= 2 {
                return p;
            }
        }
        [1, 1]
    }

    fn trip(&mut self, out: &mut Out) {
        let (x, y) = mid(self.path[0].map(|v| v as f32));
        self.fizz.burst(&mut self.dice, x, y, 24, &[ink::WHITE, ink::PAPER, ink::PINK], 70.0);
        self.phase = Phase::Lost(1.3);
        out.bip(Sound::Lost);
    }

    /// Une case de plus.
    fn tread(&mut self, out: &mut Out) {
        while let Some(t) = (!self.turns.is_empty()).then(|| self.turns.remove(0)) {
            if t[0] * self.dir[0] + t[1] * self.dir[1] == 0 {
                self.dir = t;
                break;
            }
        }
        let head = [self.path[0][0] + self.dir[0], self.path[0][1] + self.dir[1]];
        // Le dernier s'en va : sa place est libre.
        let tail = self.path.len().saturating_sub(2);
        if self.blocked(head) || self.path[..tail].contains(&head) {
            self.go = 0.99;
            self.trip(out);
            return;
        }
        self.path.insert(0, head);
        if self.wolf.as_ref().is_some_and(|w| !w.away && w.at == head) {
            // Un coup de tête : il n'avait pas prévu ça.
            self.run.win(200, out);
            let (x, y) = mid(head.map(|v| v as f32));
            self.fizz.say(x, y - 10.0, "BÊÊÊ ! +200", ink::LEMON);
            out.bip(Sound::Smash);
            self.scare();
        }
        if head == self.stray {
            let n = self.herd() as u32;
            self.run.win(20 + n * 5, out);
            let (x, y) = mid(head.map(|v| v as f32));
            self.fizz.say(x, y - 8.0, format!("+{}", 20 + n * 5), ink::PAPER);
            out.at(Sound::Bleat, 1.0 + (n % 6) as f32 * 0.06);
            self.stray = self.somewhere();
            if self.open() && self.herd() == self.need + 1 {
                out.bip(Sound::Gate);
            }
            if self.dice.chance(0.3) && self.clover.is_none() {
                self.clover = Some((self.somewhere(), 7.0));
            }
        } else {
            self.path.pop();
        }
        if self.clover.is_some_and(|c| c.0 == head) {
            self.clover = None;
            self.run.win(150, out);
            let (x, y) = mid(head.map(|v| v as f32));
            self.fizz.say(x, y - 8.0, "+150", ink::MINT);
            out.bip(Sound::Fruit);
        }
        if head[1] == 0 {
            self.phase = Phase::Home;
            out.bip(Sound::Clear);
        }
    }

    fn scare(&mut self) {
        if let Some(w) = &mut self.wolf {
            w.away = true;
        }
        self.next_wolf = 12.0;
    }

    fn prowl(&mut self, out: &mut Out) {
        self.next_wolf -= DT;
        if self.wolf.is_none() && self.run.level >= 2 && self.next_wolf <= 0.0 {
            let y = 1 + self.dice.index(12) as i32;
            self.wolf = Some(Wolf { at: [19, y], from: [20, y], go: 0.0, away: false });
            out.bip(Sound::Howl);
        }
        let speed = (2.1 + self.run.level as f32 * 0.14).min(4.0);
        let tail = self.path[self.path.len() - 2];
        let ground = std::mem::take(&mut self.ground);
        let mut stolen = false;
        if let Some(w) = &mut self.wolf {
            w.go += DT * if w.away { 7.0 } else { speed };
            if w.go >= 1.0 {
                w.go -= 1.0;
                w.from = w.at;
                let goal = if w.away { [25, w.at[1]] } else { tail };
                // Il contourne ce qu'il peut ; il saute les haies s'il le faut.
                let mut ways = [[1, 0], [-1, 0], [0, 1], [0, -1]].map(|d| [w.at[0] + d[0], w.at[1] + d[1]]);
                ways.sort_by_key(|p| {
                    let wall = (0..COLS).contains(&p[0]) && (0..ROWS).contains(&p[1]) && ground[(p[1] * COLS + p[0]) as usize] != b'.';
                    ((goal[0] - p[0]).abs() + (goal[1] - p[1]).abs()) * 2 + if wall && !w.away { 3 } else { 0 }
                });
                w.at = ways[0];
            }
            stolen = !w.away && w.at == tail && w.go > 0.5;
            if w.at[0] > 21 {
                self.wolf = None;
            }
        }
        self.ground = ground;
        if stolen {
            if self.herd() > 1 {
                self.path.pop();
                let (x, y) = mid(tail.map(|v| v as f32));
                self.fizz.say(x, y - 10.0, "UN DE MOINS", ink::RED);
                self.fizz.burst(&mut self.dice, x, y, 12, &[ink::WHITE, ink::SILVER], 50.0);
                out.bip(Sound::Back);
            }
            self.scare();
        }
    }
}

/// Un mouton vu d'en haut : une boule de laine, et une tête du côté où il va.
fn sheep(c: &mut Canvas, x: f32, y: f32, dir: [f32; 2], look: usize, step: f32) {
    let (wool, curl) = [(ink::PAPER, ink::SILVER), (ink::WHITE, ink::WHEAT), (ink::PAPER, ink::SILVER), (ink::LEAD, ink::SLATE)][look % 4];
    let side = [-dir[1], dir[0]];
    for (a, b) in [(3.0, 5.0), (3.0, -5.0), (-4.0, 5.0), (-4.0, -5.0)] {
        let swing = (step + if a * b > 0.0 { 0.0 } else { std::f32::consts::PI }).sin() * 1.5;
        c.disc(x + dir[0] * (a + swing) + side[0] * b, y + dir[1] * (a + swing) + side[1] * b, 1.6, ink::DEEP);
    }
    let r = if look == 0 { 7.0 } else { 6.0 };
    c.disc(x, y, r + 1.0, ink::DEEP);
    c.disc(x + dir[0] * 7.0, y + dir[1] * 7.0, 4.4, ink::DEEP);
    c.disc(x, y, r, wool);
    for (a, b) in [(-3.0, 2.0), (0.0, -3.0), (2.0, 3.0), (-3.0, -3.0)] {
        c.rect((x + a) as i32, (y + b) as i32, 2, 1, curl);
    }
    let (hx, hy) = (x + dir[0] * 7.0, y + dir[1] * 7.0);
    c.disc(hx, hy, 3.4, if look % 4 == 3 { ink::PAPER } else { ink::SLATE });
    for s in [-2.0, 2.0] {
        c.rect((hx + side[0] * s) as i32, (hy + side[1] * s) as i32, 1, 1, if look % 4 == 3 { ink::BLACK } else { ink::WHITE });
    }
    if look == 0 {
        // La fleur de Blanquette.
        let (fx, fy) = ((x + dir[0] * 3.0 + side[0] * 4.0) as i32, (y + dir[1] * 3.0 + side[1] * 4.0) as i32);
        c.rect(fx - 2, fy, 5, 1, ink::PINK);
        c.rect(fx, fy - 2, 1, 5, ink::PINK);
        c.rect(fx - 1, fy - 1, 3, 3, ink::PINK);
        c.set(fx, fy, ink::GOLD);
    }
}

impl Game for Herd {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.fizz.step();
        for (k, d) in [(key::UP, [0, -1]), (key::DOWN, [0, 1]), (key::LEFT, [-1, 0]), (key::RIGHT, [1, 0])] {
            let last = self.turns.last().copied().unwrap_or(self.dir);
            if pad.hit(k) && last != d && self.turns.len() < 2 {
                self.turns.push(d);
            }
        }
        let speed = (5.6 + self.run.level as f32 * 0.3 + self.herd() as f32 * 0.06).min(10.5);
        match &mut self.phase {
            Phase::Ready(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.phase = Phase::Play;
                }
            }
            Phase::Lost(t) => {
                *t -= DT;
                if *t <= 0.0 && !self.run.lose() {
                    self.line_up();
                    self.phase = Phase::Ready(1.0);
                }
            }
            Phase::Home => {
                self.go += 14.0 * DT;
                if self.go >= 1.0 {
                    self.go -= 1.0;
                    // Tout le monde passe le portail, l'un derrière l'autre.
                    self.path.insert(0, [self.path[0][0], self.path[0][1] - 1]);
                    self.path.pop();
                    self.home += 1;
                    self.run.win(50, out);
                    out.at(Sound::Bleat, 1.0 + (self.home % 5) as f32 * 0.08);
                    if self.path.iter().all(|p| p[1] < 0) {
                        self.run.win(500, out);
                        self.run.level = self.run.level.saturating_add(1);
                        self.field();
                        self.phase = Phase::Ready(2.0);
                    }
                }
            }
            Phase::Play => {
                self.go += speed * DT;
                if self.go >= 1.0 {
                    self.go -= 1.0;
                    self.tread(out);
                }
                if let Some((_, left)) = &mut self.clover {
                    *left -= DT;
                    if *left <= 0.0 {
                        self.clover = None;
                    }
                }
                if matches!(self.phase, Phase::Play) {
                    self.prowl(out);
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas) {
        let dry = (self.run.level as usize - 1) / FIELDS.len() % 2 == 1;
        c.paint(ink::FREE, if dry { 0x8a7a34 } else { 0x3a8a44 });
        c.paint(ink::FREE + 1, if dry { 0x96863c } else { 0x43964a });
        for y in 0..ROWS {
            for x in 0..COLS {
                let (px, py) = (x * CELL, BAR + y * CELL);
                c.rect(px, py, CELL, CELL, ink::FREE + (x % 2) as u8);
                let mut d = Dice::new((y * 31 + x + self.run.level as i32 * 1_000) as u32);
                if d.chance(0.5) {
                    let (i, j) = (px + 2 + d.index(11) as i32, py + 3 + d.index(10) as i32);
                    c.line(i, j, i - 1, j - 2, ink::PINE);
                    c.line(i + 1, j, i + 2, j - 2, ink::PINE);
                }
                if d.chance(0.13) {
                    let (i, j) = (px + 4 + d.index(8) as i32, py + 4 + d.index(8) as i32);
                    let tint = *d.pick(&[ink::WHITE, ink::PINK, ink::GOLD]);
                    for (a, b) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                        c.set(i + a, j + b, tint);
                    }
                    c.set(i, j, ink::HONEY);
                }
            }
        }
        for y in 0..ROWS {
            for x in 0..COLS {
                let (px, py) = (x * CELL, BAR + y * CELL);
                let same = |dx: i32, dy: i32, b: u8| {
                    let (i, j) = (x + dx, y + dy);
                    (0..COLS).contains(&i) && (0..ROWS).contains(&j) && self.ground[(j * COLS + i) as usize] == b
                };
                match self.ground[(y * COLS + x) as usize] {
                    b'=' if y == 0 && GATE.contains(&x) => {
                        c.rect(px, py, CELL, CELL, ink::HONEY);
                        if !self.open() {
                            for k in 0..4 {
                                c.rect(px + k * 4, py + 2, 3, 13, ink::BROWN);
                            }
                            c.rect(px, py + 5, CELL, 2, ink::TAN);
                        } else if self.clock % 0.5 < 0.3 {
                            c.bold_mid(px + 8, py + 4, "↑", ink::DEEP);
                        }
                    }
                    b'=' => {
                        // Une barrière de bois, vue d'un peu haut.
                        let flat = y == 0 || y == ROWS - 1;
                        if flat {
                            c.rect(px, py + 5, CELL, 3, ink::TAN);
                            c.rect(px, py + 8, CELL, 1, ink::BARK);
                            c.rect(px, py + 10, CELL, 2, ink::TAN);
                            c.rect(px, py + 12, CELL, 1, ink::BARK);
                        }
                        if !flat || x == 0 || x == COLS - 1 {
                            c.rect(px + 7, py, 3, CELL, ink::TAN);
                            c.rect(px + 10, py, 1, CELL, ink::BARK);
                        }
                        c.rect(px + 6, py + 2, 5, 12, ink::BROWN);
                        c.rect(px + 6, py + 2, 4, 2, ink::WHEAT);
                    }
                    b'#' => {
                        let (l, r, u, d) =
                            (!same(-1, 0, b'#') as i32, !same(1, 0, b'#') as i32, !same(0, -1, b'#') as i32, !same(0, 1, b'#') as i32);
                        c.rect(px + l, py + u + 2, CELL - l - r, CELL - u - 2, ink::DEEP);
                        c.rect(px + l, py + u, CELL - l - r, CELL - u - d * 3, ink::PINE);
                        c.rect(px + l * 2, py + u, CELL - l * 2 - r * 2, CELL - u - d * 6, ink::GREEN);
                        let mut leaf = Dice::new((y * 57 + x) as u32);
                        for k in 0..8 {
                            let (i, j) = (px + 2 + leaf.index(12) as i32, py + 2 + leaf.index(8) as i32);
                            c.rect(i, j, 2, 1, if k < 5 { ink::LIME } else { ink::PINE });
                        }
                    }
                    b'O' => {
                        let (l, r, u, d) = (
                            !same(-1, 0, b'O') as i32 * 2,
                            !same(1, 0, b'O') as i32 * 2,
                            !same(0, -1, b'O') as i32 * 2,
                            !same(0, 1, b'O') as i32 * 2,
                        );
                        c.rect(px + l / 2, py + u / 2, CELL - l / 2 - r / 2, CELL - u / 2 - d / 2, ink::BARK);
                        c.rect(px + l, py + u, CELL - l - r, CELL - u - d, ink::BLUE);
                        let k = ((self.clock * 3.0) as i32 + x * 3 + y * 5) % 12;
                        c.rect(px + 2 + k, py + 5 + (x + y) % 3 * 3, 4.min(14 - k), 1, ink::SKY);
                    }
                    b'R' => {
                        c.disc(px as f32 + 8.0, py as f32 + 9.0, 7.0, ink::DEEP);
                        c.disc(px as f32 + 8.0, py as f32 + 8.0, 6.0, ink::GREY);
                        c.disc(px as f32 + 7.0, py as f32 + 6.0, 3.6, ink::SILVER);
                    }
                    _ => {}
                }
            }
        }
        if let Some((p, left)) = self.clover
            && (left > 2.0 || left % 0.3 < 0.18)
        {
            let (x, y) = mid(p.map(|v| v as f32));
            c.stand(art::CLOVER, x, y + 5.0, false);
        }
        if !self.open() || !matches!(self.phase, Phase::Home) {
            let (x, y) = mid(self.stray.map(|v| v as f32));
            let hop = (self.clock * 5.0).sin().abs() * 2.0;
            let look = 1 + (self.stray[0] + self.stray[1]) as usize % 3;
            sheep(c, x, y - hop, [if (self.clock * 0.7).sin() > 0.0 { 1.0 } else { -1.0 }, 0.0], look, 0.0);
            c.bold_mid(x as i32, y as i32 - 18 - hop as i32, "?", ink::PAPER);
        }
        // Du dernier à Blanquette, pour que les museaux passent devant.
        let go = if matches!(self.phase, Phase::Ready(_)) { 0.0 } else { self.go };
        for k in (0..self.path.len() - 1).rev() {
            let (a, b) = (self.path[k + 1], self.path[k]);
            let dir = [(b[0] - a[0]).signum() as f32, (b[1] - a[1]).signum() as f32];
            let (x, y) = mid([a[0] as f32 + dir[0] * go, a[1] as f32 + dir[1] * go]);
            if y < BAR as f32 - 8.0 {
                continue;
            }
            let look = if k == 0 { 0 } else { 1 + (k * 7) % 5 % 3 };
            sheep(c, x, y, dir, look, self.clock * 14.0 + k as f32);
        }
        if let Some(w) = &self.wolf {
            let f = |k: usize| w.from[k] as f32 + (w.at[k] - w.from[k]) as f32 * w.go;
            let (x, y) = mid([f(0), f(1)]);
            c.stand(art::WOLF[(self.clock * 8.0) as usize % 2], x, y + 6.0, w.at[0] < w.from[0] || (w.at[0] == w.from[0] && !w.away));
        }
        self.fizz.draw(c);
        // Combien il en manque.
        let left = (self.need + 1).saturating_sub(self.herd());
        let say = if left > 0 { format!("encore {left}") } else { "au portail !".into() };
        if matches!(self.phase, Phase::Play) {
            c.shout_mid(W / 2, H - 13, &say, if left > 0 { ink::PAPER } else { ink::LEMON });
        }
        if matches!(self.phase, Phase::Ready(_)) {
            let k = (self.run.level as usize - 1) % FIELDS.len();
            banner(c, 96, &format!("PRÉ {}", self.run.level), FIELDS[k].0);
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
        let goal = if self.open() { GATE.map(|x| [x, 0]).to_vec() } else { vec![self.stray] };
        let mut seen = vec![self.path[0]];
        let start = [[0, -1], [0, 1], [-1, 0], [1, 0]].into_iter().filter(|d| d[0] * self.dir[0] + d[1] * self.dir[1] >= 0);
        let mut queue: std::collections::VecDeque<_> = start.map(|d| ([self.path[0][0] + d[0], self.path[0][1] + d[1]], d)).collect();
        let mut way = self.dir;
        while let Some((p, first)) = queue.pop_front() {
            if seen.contains(&p) || self.blocked(p) || self.path.contains(&p) {
                continue;
            }
            seen.push(p);
            way = first;
            if goal.contains(&p) {
                break;
            }
            queue.extend([[0, -1], [0, 1], [-1, 0], [1, 0]].map(|d| ([p[0] + d[0], p[1] + d[1]], first)));
        }
        super::press(super::toward(way))
    }
    fn eye(&self) -> (f32, f32) {
        mid(self.path[0].map(|v| v as f32))
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.field();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_leave_room_to_start() {
        for level in 1..=6 {
            let mut g = Herd::new(level as u32);
            g.run.level = level;
            g.field();
            assert!((1..=8).all(|x| !g.blocked([x, 10])), "pré {level}");
            let (_, rows) = FIELDS[level as usize - 1];
            assert!(rows.iter().all(|r| r.len() <= 18));
        }
    }

    #[test]
    fn the_herd_grows_then_goes_home() {
        let (mut g, mut out) = (Herd::new(2), Out::default());
        g.phase = Phase::Play;
        g.stray = [6, 10];
        while g.path[0] != [6, 10] {
            g.step(&Pad::default(), &mut out);
        }
        assert_eq!(g.herd(), 3);
        // Le portail s'ouvre dès que la file est assez longue.
        assert!(g.blocked([9, 0]));
        g.path = (0..g.need as i32 + 4).map(|k| [9, 1 + k]).collect();
        g.dir = [0, -1];
        assert!(!g.blocked([9, 0]));
        for _ in 0..600 {
            g.step(&Pad::default(), &mut out);
            if g.run.level == 2 {
                break;
            }
        }
        assert_eq!((g.run.level, g.run.lives), (2, 3));
    }

    #[test]
    fn walls_and_tails_hurt() {
        let (mut g, mut out) = (Herd::new(2), Out::default());
        g.phase = Phase::Play;
        g.stray = [1, 1];
        for _ in 0..600 {
            g.step(&Pad::default(), &mut out);
            g.stray = [1, 1];
        }
        assert!(g.run.lives < 3);
    }
}
