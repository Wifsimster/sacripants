//! Miettes : une souris nettoie les allées d'un labyrinthe de haies, sous le nez de quatre villageois.

use super::{BAR, DT, Fizz, Game, Run, W, banner, bar};
use crate::canvas::{Art, Canvas, Pose, ink};
use crate::{Dice, Out, Pad, Sound, art, key, spaced};

const COLS: i32 = 29;
const ROWS: i32 = 21;
const TILE: i32 = 10;
const LEFT: i32 = (W - COLS * TILE) / 2;
const TOP: i32 = BAR + 8;
/// La souris part d'ici, et les friandises apparaissent là.
const START: [i32; 2] = [14, 17];
const TREAT: [i32; 2] = [14, 13];
const PORCH: [i32; 2] = [14, 7];
const KITCHEN: [i32; 2] = [14, 10];
const SIDES: [[i32; 2]; 4] = [[0, -1], [-1, 0], [0, 1], [1, 0]];
/// Le coin où chacun va bouder.
const CORNERS: [[i32; 2]; 4] = [[27, 0], [1, 0], [27, 20], [1, 20]];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tile {
    Hedge,
    Path,
    /// La cuisine, et sa porte : seuls les villageois y passent.
    House,
}

/// Les haies, les couloirs, et le nom de l'endroit. Du clair au sombre, puis la terre.
const PLACES: [([u8; 3], u8, &str); 5] = [
    ([ink::LIME, ink::GREEN, ink::PINE], ink::BARK, "Le jardin de Mamie Groseille"),
    ([ink::LILAC, ink::PURPLE, ink::PLUM], ink::DEEP, "Le champ de lavande"),
    ([ink::LEMON, ink::ORANGE, ink::BLOOD], ink::BARK, "Le parc, à l'automne"),
    ([ink::WHITE, ink::ICE, ink::SKY], ink::NAVY, "Le parc, sous la neige"),
    ([ink::MINT, ink::TEAL, ink::PINE], ink::NAVY, "Les algues, à marée basse"),
];

struct Walker {
    at: [i32; 2],
    dir: [i32; 2],
    go: f32,
}

impl Walker {
    fn new(at: [i32; 2]) -> Self {
        Self { at, dir: [0, 0], go: 0.0 }
    }
    fn spot(&self) -> [f32; 2] {
        [0, 1].map(|k| self.at[k] as f32 + self.dir[k] as f32 * self.go)
    }
    fn turn_back(&mut self) {
        self.at = next(self.at, self.dir);
        self.dir = self.dir.map(|d| -d);
        self.go = 1.0 - self.go;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// À la cuisine, encore un moment.
    Home(f32),
    Leaving,
    Out,
    /// Il ne reste que les sabots, qui rentrent.
    Clogs,
}

struct Foe {
    who: usize,
    w: Walker,
    mood: Mood,
    scared: bool,
    nap: f32,
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    Clear(f32),
}

pub struct Maze {
    run: Run,
    dice: Dice,
    tiles: Vec<Tile>,
    /// 0 rien, 1 une miette, 2 une tarte.
    food: Vec<u8>,
    left: u32,
    total: u32,
    mouse: Walker,
    wish: [i32; 2],
    looks_left: bool,
    foes: Vec<Foe>,
    phase: Phase,
    /// Encore combien de temps tout le monde a peur, et combien on en a déjà attrapé.
    fear: f32,
    caught: u32,
    /// Une pause, le temps de lire les points.
    hold: f32,
    clock: f32,
    treat: f32,
    /// Par où est passée la souris : Blanquette suit à l'odeur.
    trail: Vec<[i32; 2]>,
    fizz: Fizz,
}

fn next(at: [i32; 2], dir: [i32; 2]) -> [i32; 2] {
    [(at[0] + dir[0]).rem_euclid(COLS), at[1] + dir[1]]
}

fn at(p: [i32; 2]) -> usize {
    (p[1].clamp(0, ROWS - 1) * COLS + p[0].rem_euclid(COLS)) as usize
}

/// Des haies tirées au sort, symétriques, sans impasse, autour d'une cuisine.
fn plant(dice: &mut Dice) -> Vec<Tile> {
    let mut t = vec![Tile::Hedge; (COLS * ROWS) as usize];
    let blocked = |c: [i32; 2]| c[0] == 6 && (c[1] == 4 || c[1] == 5);
    let room = |c: [i32; 2]| (0..7).contains(&c[0]) && (0..10).contains(&c[1]) && !blocked(c);
    let tile = |c: [i32; 2]| [c[0] * 2 + 1, c[1] * 2 + 1];
    // Un arbre qui passe partout.
    let (mut seen, mut stack) = (vec![[0, 0]], vec![[0, 0]]);
    t[at(tile([0, 0]))] = Tile::Path;
    while let Some(c) = stack.last().copied() {
        let around: Vec<_> =
            SIDES.iter().filter(|d| room([c[0] + d[0], c[1] + d[1]]) && !seen.contains(&[c[0] + d[0], c[1] + d[1]])).collect();
        if around.is_empty() {
            stack.pop();
            continue;
        }
        let d = **dice.pick(&around);
        let (n, p) = ([c[0] + d[0], c[1] + d[1]], tile(c));
        t[at([p[0] + d[0], p[1] + d[1]])] = Tile::Path;
        t[at(tile(n))] = Tile::Path;
        seen.push(n);
        stack.push(n);
    }
    // Le tour de la cuisine, le tunnel, et de quoi passer d'une moitié à l'autre.
    for k in 7..=13 {
        t[at([11, k])] = Tile::Path;
    }
    for x in 11..=14 {
        t[at([x, 7])] = Tile::Path;
        t[at([x, 13])] = Tile::Path;
    }
    t[at([0, 11])] = Tile::Path;
    t[at(START)] = Tile::Path;
    for y in [1, 3, 5, 15, 19] {
        if dice.chance(0.4) {
            t[at([14, y])] = Tile::Path;
        }
    }
    // Plus une seule impasse, et quelques raccourcis.
    for c in seen {
        let p = tile(c);
        let shut: Vec<_> = SIDES
            .iter()
            .map(|d| [p[0] + d[0], p[1] + d[1]])
            .filter(|n| (1..=14).contains(&n[0]) && (1..ROWS - 1).contains(&n[1]) && t[at(*n)] == Tile::Hedge)
            .filter(|n| !(n[0] >= 12 && (8..=12).contains(&n[1])))
            .collect();
        let open = SIDES.iter().filter(|d| t[at([p[0] + d[0], p[1] + d[1]])] == Tile::Path).count();
        if !shut.is_empty() && (open < 2 || dice.chance(0.09)) {
            t[at(*dice.pick(&shut))] = Tile::Path;
        }
    }
    for y in 0..ROWS {
        for x in 0..14 {
            t[at([COLS - 1 - x, y])] = t[at([x, y])];
        }
    }
    for y in 9..=11 {
        for x in 13..=15 {
            t[at([x, y])] = Tile::House;
        }
    }
    t[at([14, 8])] = Tile::House;
    t
}

impl Maze {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(3),
            dice: Dice::new(seed),
            tiles: vec![],
            food: vec![],
            left: 0,
            total: 0,
            mouse: Walker::new(START),
            wish: [0, 0],
            looks_left: false,
            foes: vec![],
            phase: Phase::Ready(2.4),
            fear: 0.0,
            caught: 0,
            hold: 0.0,
            clock: 0.0,
            treat: 0.0,
            trail: vec![],
            fizz: Fizz::default(),
        };
        game.lay();
        game.place();
        game
    }

    /// Un labyrinthe neuf, et de quoi manger.
    fn lay(&mut self) {
        self.tiles = plant(&mut self.dice);
        self.food = self.tiles.iter().map(|t| (*t == Tile::Path) as u8).collect();
        for p in [START, [0, 11], [28, 11]] {
            self.food[at(p)] = 0;
        }
        for p in [[1, 3], [27, 3], [1, 15], [27, 15]] {
            self.food[at(p)] = 2;
        }
        self.total = self.food.iter().filter(|f| **f > 0).count() as u32;
        self.left = self.total;
    }

    /// Chacun à sa place.
    fn place(&mut self) {
        self.mouse = Walker::new(START);
        self.wish = [0, 0];
        self.trail.clear();
        (self.fear, self.treat, self.clock) = (0.0, 0.0, 0.0);
        let first = (4.0 - self.run.level as f32 * 0.5).max(1.0);
        self.foes = (0..4)
            .map(|who| {
                let (spot, mood) = if who == 0 { (PORCH, Mood::Out) } else { ([12 + who as i32, 10], Mood::Home(first * who as f32)) };
                Foe { who, w: Walker::new(spot), mood, scared: false, nap: 0.0 }
            })
            .collect();
    }

    fn open(&self, p: [i32; 2], house: bool) -> bool {
        (0..ROWS).contains(&p[1])
            && match self.tiles[at(p)] {
                Tile::Hedge => false,
                Tile::Path => true,
                Tile::House => house,
            }
    }

    /// Le pas qui rapproche le plus vite de `goal`, en passant par la cuisine s'il le faut.
    fn way(&self, from: [i32; 2], goal: [i32; 2]) -> [i32; 2] {
        let (mut far, mut queue) = (vec![u16::MAX; self.tiles.len()], std::collections::VecDeque::from([goal]));
        far[at(goal)] = 0;
        while let Some(p) = queue.pop_front() {
            if p == from {
                break;
            }
            for n in SIDES.map(|d| next(p, d)) {
                if self.open(n, true) && far[at(n)] == u16::MAX {
                    far[at(n)] = far[at(p)] + 1;
                    queue.push_back(n);
                }
            }
        }
        SIDES.into_iter().filter(|d| self.open(next(from, *d), true)).min_by_key(|d| far[at(next(from, *d))]).unwrap_or([0, 0])
    }

    /// Ce que chacun a en tête.
    fn target(&self, foe: &Foe) -> [i32; 2] {
        let calm = (6.0 - self.run.level as f32 * 0.6).max(1.0);
        if self.clock % 26.0 < calm {
            return CORNERS[foe.who];
        }
        let m = self.mouse.at;
        match foe.who {
            // Mamie Groseille va droit au but.
            0 => m,
            // Gaston coupe la route.
            1 => [m[0] + self.mouse.dir[0] * 4, m[1] + self.mouse.dir[1] * 4],
            // Blanquette suit à l'odeur.
            2 => self.trail.first().copied().unwrap_or(m),
            // Firmin approche, puis pense à autre chose.
            _ if (foe.w.at[0] - m[0]).pow(2) + (foe.w.at[1] - m[1]).pow(2) > 60 => m,
            _ => CORNERS[3],
        }
    }

    fn walk_foe(&mut self, k: usize) {
        let mut foe =
            std::mem::replace(&mut self.foes[k], Foe { who: k, w: Walker::new(KITCHEN), mood: Mood::Out, scared: false, nap: 0.0 });
        let lvl = self.run.level.min(12) as f32;
        let mut speed = match foe.mood {
            Mood::Home(_) => 0.0,
            Mood::Leaving => 4.0,
            Mood::Clogs => 15.0,
            Mood::Out if foe.scared => 4.2,
            Mood::Out => 6.0 + lvl * 0.17 + if foe.who == 0 && self.left * 3 < self.total { 0.5 } else { 0.0 },
        };
        if foe.w.at[1] == 11 && (foe.w.at[0] < 4 || foe.w.at[0] > 24) && foe.mood == Mood::Out {
            speed *= 0.6;
        }
        if foe.nap > 0.0 {
            foe.nap -= DT;
            speed = 0.0;
        }
        if let Mood::Home(t) = &mut foe.mood {
            *t -= DT;
            if *t <= 0.0 {
                foe.mood = Mood::Leaving;
            }
        }
        foe.w.go += speed * DT;
        if foe.w.go >= 1.0 || (foe.w.dir == [0, 0] && speed > 0.0) {
            if foe.w.go >= 1.0 {
                foe.w.at = next(foe.w.at, foe.w.dir);
                foe.w.go -= 1.0;
            }
            let here = foe.w.at;
            match foe.mood {
                Mood::Leaving if here == PORCH => (foe.mood, foe.scared) = (Mood::Out, false),
                Mood::Clogs if here == KITCHEN => (foe.mood, foe.scared) = (Mood::Leaving, false),
                _ => {}
            }
            foe.w.dir = match foe.mood {
                Mood::Leaving => self.way(here, PORCH),
                Mood::Clogs => self.way(here, KITCHEN),
                _ => {
                    let back = foe.w.dir.map(|d| -d);
                    let mut ways: Vec<_> = SIDES.into_iter().filter(|d| self.open(next(here, *d), false) && *d != back).collect();
                    if ways.is_empty() {
                        ways.push(back);
                    }
                    if foe.scared {
                        *self.dice.pick(&ways)
                    } else {
                        // Firmin s'assoit parfois au milieu du chemin.
                        if foe.who == 3 && self.dice.chance(0.012) {
                            foe.nap = 3.0;
                        }
                        let goal = self.target(&foe);
                        let far = |d: &[i32; 2]| (here[0] + d[0] - goal[0]).pow(2) + (here[1] + d[1] - goal[1]).pow(2);
                        ways.into_iter().min_by_key(far).unwrap_or(back)
                    }
                }
            };
        }
        self.foes[k] = foe;
    }

    fn walk_mouse(&mut self, pad: &Pad, out: &mut Out) {
        for (k, d) in [(key::UP, [0, -1]), (key::DOWN, [0, 1]), (key::LEFT, [-1, 0]), (key::RIGHT, [1, 0])] {
            if pad.hit(k) || (pad.held(k) && self.wish == [0, 0]) {
                self.wish = d;
            }
        }
        let m = &mut self.mouse;
        if self.wish == m.dir.map(|d| -d) && m.dir != [0, 0] {
            m.turn_back();
        }
        m.go += if m.dir == [0, 0] { 0.0 } else { 7.4 * DT };
        let late = m.go < 0.34 && self.wish != m.dir && self.wish != [0, 0];
        let (here, arrived) = if m.go >= 1.0 { (next(m.at, m.dir), true) } else { (m.at, m.dir == [0, 0] || late) };
        if arrived {
            let turn = self.open(next(here, self.wish), false) && self.wish != [0, 0];
            let ahead = self.open(next(here, self.mouse.dir), false);
            let m = &mut self.mouse;
            if m.go >= 1.0 {
                m.at = here;
                m.go -= 1.0;
                self.trail.push(here);
                if self.trail.len() > 26 {
                    self.trail.remove(0);
                }
                if !turn && !ahead {
                    (m.dir, m.go) = ([0, 0], 0.0);
                }
            }
            if turn {
                m.dir = self.wish;
            }
        }
        if self.mouse.dir[0] != 0 {
            self.looks_left = self.mouse.dir[0] < 0;
        }
        // On mange ce qui se trouve sous la moustache.
        let [x, y] = self.mouse.spot().map(|v| v.round() as i32);
        let food = std::mem::take(&mut self.food[at([x, y])]);
        if food == 0 {
            return;
        }
        self.left -= 1;
        self.run.win(if food == 1 { 10 } else { 50 }, out);
        if food == 1 {
            out.at(Sound::Crumb, if self.left.is_multiple_of(2) { 1.0 } else { 1.15 });
        } else {
            out.bip(Sound::Feast);
            self.fear = (8.0 - self.run.level as f32 * 0.6).max(2.0);
            self.caught = 0;
            for f in &mut self.foes {
                if matches!(f.mood, Mood::Out) {
                    f.scared = true;
                    f.nap = 0.0;
                    if f.w.dir != [0, 0] {
                        f.w.turn_back();
                    }
                }
            }
        }
        let eaten = self.total - self.left;
        if eaten == self.total * 2 / 5 || eaten == self.total * 3 / 4 {
            self.treat = 9.0;
        }
        if self.left == 0 {
            self.phase = Phase::Clear(2.2);
            out.bip(Sound::Clear);
        }
    }

    fn meet(&mut self, out: &mut Out) {
        let m = self.mouse.spot();
        let near = |p: [f32; 2]| (p[0] - m[0]).abs() + (p[1] - m[1]).abs() < 0.8;
        if self.treat > 0.0 && near(TREAT.map(|v| v as f32)) {
            let (_, points) = treat(self.run.level);
            self.treat = 0.0;
            self.run.win(points, out);
            let (x, y) = pixel(m);
            self.fizz.say(x, y - 10.0, spaced(points), ink::PINK);
            out.bip(Sound::Fruit);
        }
        for k in 0..self.foes.len() {
            if self.foes[k].mood != Mood::Out || !near(self.foes[k].w.spot()) {
                continue;
            }
            if self.foes[k].scared {
                let points = 200 << self.caught.min(3);
                self.caught += 1;
                self.foes[k].mood = Mood::Clogs;
                self.run.win(points, out);
                let (x, y) = pixel(m);
                self.fizz.say(x, y - 12.0, spaced(points), ink::ICE);
                self.fizz.burst(&mut self.dice, x, y, 14, &[ink::PAPER, ink::SKY, ink::LILAC], 60.0);
                out.at(Sound::Catch, 1.0 + self.caught as f32 * 0.12);
                self.hold = 0.35;
            } else {
                self.phase = Phase::Lost(1.8);
                out.bip(Sound::Lost);
                return;
            }
        }
    }
}

/// Ce qui apparaît au milieu : mieux à chaque niveau.
fn treat(level: u8) -> (Art, u32) {
    match level {
        0 | 1 => (art::CHERRY, 100),
        2 => (art::APPLE, 300),
        3 | 4 => (art::CHEESE, 500),
        5 | 6 => (art::FISH, 1_000),
        _ => (art::BELL, 3_000),
    }
}

/// Le milieu d'une case, sur la toile.
fn pixel(p: [f32; 2]) -> (f32, f32) {
    (LEFT as f32 + (p[0] + 0.5) * TILE as f32, TOP as f32 + (p[1] + 0.5) * TILE as f32)
}

impl Game for Maze {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.fizz.step();
        if self.hold > 0.0 {
            self.hold -= DT;
            return;
        }
        match &mut self.phase {
            Phase::Ready(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.phase = Phase::Play;
                }
            }
            Phase::Play => {
                self.clock += DT;
                self.treat -= DT;
                if self.fear > 0.0 {
                    self.fear -= DT;
                    if self.fear <= 0.0 {
                        self.foes.iter_mut().for_each(|f| f.scared = false);
                    }
                }
                self.walk_mouse(pad, out);
                for k in 0..self.foes.len() {
                    self.walk_foe(k);
                }
                if matches!(self.phase, Phase::Play) {
                    self.meet(out);
                }
            }
            Phase::Lost(t) => {
                *t -= DT;
                if *t <= 0.0 && !self.run.lose() {
                    self.place();
                    self.phase = Phase::Ready(1.6);
                }
            }
            Phase::Clear(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.run.level = self.run.level.saturating_add(1);
                    self.lay();
                    self.place();
                    self.phase = Phase::Ready(2.4);
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas) {
        let (mut hedge, soil, name) = PLACES[(self.run.level as usize - 1) % PLACES.len()];
        // À la fin, le jardin applaudit.
        if matches!(self.phase, Phase::Clear(t) if t % 0.36 < 0.18) {
            hedge = [ink::WHITE, ink::LEMON, ink::GOLD];
        }
        c.clear(soil);
        let tick = (self.clock * 60.0) as i32;
        for y in 0..ROWS {
            for x in 0..COLS {
                let (px, py) = (LEFT + x * TILE, TOP + y * TILE);
                match self.tiles[at([x, y])] {
                    Tile::Hedge => {
                        // Une haie s'arrondit là où elle s'arrête.
                        let wall = |dx: i32, dy: i32| {
                            let (i, j) = (x + dx, y + dy);
                            (0..COLS).contains(&i) && (0..ROWS).contains(&j) && self.tiles[at([i, j])] == Tile::Hedge
                        };
                        let (l, r, u, d) = (!wall(-1, 0) as i32, !wall(1, 0) as i32, !wall(0, -1) as i32, !wall(0, 1) as i32);
                        c.rect(px + l, py + u + 1, TILE - l - r, TILE - u - d, hedge[2]);
                        c.rect(px + l * 2, py + u, TILE - l * 2 - r * 2, TILE - u - d * 2, hedge[1]);
                        if u == 1 {
                            c.rect(px + l * 2 + 1, py + 1, TILE - l * 2 - r * 2 - 2, 1, hedge[0]);
                        }
                        let mut leaf = Dice::new((y * 57 + x) as u32);
                        for k in 0..4 {
                            let (i, j) = (px + 2 + leaf.index(6) as i32, py + 2 + leaf.index(6) as i32);
                            c.set(i, j, hedge[if k < 2 { 0 } else { 2 }]);
                        }
                    }
                    Tile::House => c.rect(px, py, TILE, TILE, if (x + y) % 2 == 0 { ink::WHEAT } else { ink::TAN }),
                    Tile::Path => {}
                }
                match self.food[at([x, y])] {
                    1 => c.rect(px + 4, py + 4, 2, 2, ink::WHEAT),
                    2 if self.clock % 0.5 < 0.36 => c.draw(art::TART, px - 1, py + 1),
                    _ => {}
                }
            }
        }
        // Les murs de la cuisine : des briques, et une porte.
        let (x, y) = (LEFT + 12 * TILE, TOP + 8 * TILE);
        for (i, j, w, h) in [(3, 3, 17, 5), (30, 3, 17, 5), (3, 42, 44, 5), (3, 3, 5, 44), (42, 3, 5, 44)] {
            c.rect(x + i, y + j, w, h, ink::RED);
            c.bevel(x + i, y + j, w, h, ink::PINK, ink::BLOOD);
        }
        c.rect(x + 20, y + 4, 10, 2, ink::HONEY);
        if self.treat > 0.0 {
            let (x, y) = pixel(TREAT.map(|v| v as f32));
            c.stand(treat(self.run.level).0, x, y + 4.0, false);
        }
        for f in &self.foes {
            let (x, y) = pixel(f.w.spot());
            let hop = if f.w.dir != [0, 0] { (tick / 7 + f.who as i32) % 2 } else { 0 };
            let feet = y + 6.0 - hop as f32;
            let left = f.w.dir[0] < 0;
            let body = [art::MAMIE, art::GASTON, art::EWE[(tick / 8 % 2) as usize], art::FIRMIN][f.who];
            if f.mood == Mood::Clogs {
                c.stand(art::CLOGS, x, y + 5.0, left);
            } else if f.scared {
                // Tout pâles : la peur d'une souris bien nourrie.
                let end = self.fear < 1.8 && self.fear % 0.3 < 0.15;
                c.put(body, x, feet, super::flash(if end { ink::ICE } else { ink::BLUE }));
                let (i, j) = (x as i32 + if f.who == 2 { 3 } else { 0 }, feet as i32 - 9);
                for k in [-3, 1] {
                    c.rect(i + k, j, 2, 3, ink::WHITE);
                }
                for k in -3..3 {
                    c.set(i + k, j + 5 - (k & 1), ink::WHITE);
                }
            } else {
                c.stand(body, x, feet, left);
            }
            if f.nap > 0.0 {
                let up = (f.nap * 2.0) as i32 % 3;
                c.shout(x as i32 + 5 + up, feet as i32 - 22 - up * 2, "z", ink::ICE);
            }
        }
        let (x, y) = pixel(self.mouse.spot());
        match self.phase {
            // Elle s'envole, vexée.
            Phase::Lost(t) if t < 1.4 => {
                let k = (t / 1.4).max(0.05);
                let how = Pose { scale: k, edge: Some(ink::DEEP), flip: (t * 14.0) as i32 % 2 == 0, ..Pose::default() };
                c.put(art::MOUSE_DOWN, x, y + 5.0 - (1.4 - t) * 14.0, how);
            }
            _ => match self.mouse.dir {
                [0, -1] => c.stand(art::MOUSE_UP, x, y + 5.0 - (tick / 5 % 2) as f32, false),
                [0, 1] => c.stand(art::MOUSE_DOWN, x, y + 5.0 - (tick / 5 % 2) as f32, false),
                d => c.stand(art::MOUSE[if d == [0, 0] { 0 } else { (tick / 5 % 2) as usize }], x, y + 5.0, self.looks_left),
            },
        }
        self.fizz.draw(c);
        if let Phase::Ready(t) = self.phase {
            if t > 1.6 {
                banner(c, 148, &format!("NIVEAU {}", self.run.level), name);
            } else {
                banner(c, 148, "PRÊTE ?", "");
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
        // La miette la plus proche, en évitant ceux qui nous en veulent.
        let from = if self.mouse.go > 0.5 { next(self.mouse.at, self.mouse.dir) } else { self.mouse.at };
        let risky = |p: [i32; 2]| {
            self.foes.iter().any(|f| f.mood == Mood::Out && !f.scared && [0, 1].iter().map(|k| (f.w.at[*k] - p[*k]).abs()).sum::<i32>() < 4)
        };
        let mut seen = vec![from];
        let mut queue: std::collections::VecDeque<_> =
            SIDES.into_iter().filter(|d| self.open(next(from, *d), false)).map(|d| (next(from, d), d)).collect();
        let mut flee = [0, 0];
        while let Some((p, first)) = queue.pop_front() {
            if seen.contains(&p) || risky(p) {
                continue;
            }
            seen.push(p);
            flee = first;
            if self.food[at(p)] > 0 {
                break;
            }
            queue.extend(SIDES.into_iter().map(|d| (next(p, d), first)).filter(|(n, _)| self.open(*n, false)));
        }
        super::press(super::toward(flee))
    }
    fn eye(&self) -> (f32, f32) {
        pixel(self.mouse.spot())
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.lay();
        self.place();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mazes_have_no_dead_end_and_reach_everywhere() {
        for seed in 0..60 {
            let t = plant(&mut Dice::new(seed));
            let path = |p: [i32; 2]| (0..ROWS).contains(&p[1]) && t[at(p)] == Tile::Path;
            let (mut seen, mut stack) = (vec![START], vec![START]);
            while let Some(p) = stack.pop() {
                for n in SIDES.map(|d| next(p, d)) {
                    if path(n) && !seen.contains(&n) {
                        seen.push(n);
                        stack.push(n);
                    }
                }
            }
            assert_eq!(seen.len(), t.iter().filter(|t| **t == Tile::Path).count(), "graine {seed} : un coin perdu");
            for p in seen {
                assert!(SIDES.iter().filter(|d| path(next(p, **d))).count() >= 2, "graine {seed} : une impasse en {p:?}");
            }
        }
    }

    #[test]
    fn a_tart_turns_the_tables() {
        let (mut m, mut out) = (Maze::new(1), Out::default());
        m.phase = Phase::Play;
        m.food[at(START)] = 2;
        m.foes[0].w = Walker::new([START[0], START[1]]);
        m.step(&Pad::default(), &mut out);
        assert!(m.fear > 0.0 && matches!(m.foes[0].mood, Mood::Clogs), "attrapée du même coup de dent");
        assert_eq!(m.run.points, 250);
        m.hold = 0.0;
        m.fear = 0.0;
        m.foes[1].w = Walker::new(START);
        m.foes[1].mood = Mood::Out;
        m.step(&Pad::default(), &mut out);
        assert!(matches!(m.phase, Phase::Lost(_)));
        for _ in 0..200 {
            m.step(&Pad::default(), &mut out);
        }
        assert_eq!(m.run.lives, 2);
    }
}
