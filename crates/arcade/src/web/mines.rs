//! Le démineur de la page des jeux : douze cases sur dix, dix-huit œufs pourris.

use super::{FACE, SHADE};
use crate::canvas::{Canvas, ink};
use crate::{Dice, Out, Pad, Sound, key};

pub const COLS: i32 = 12;
pub const ROWS: i32 = 10;
pub const EGGS: usize = 18;
const CELL: i32 = 16;
const HEAD: i32 = 26;
pub const W: i32 = COLS * CELL + 8;
pub const H: i32 = ROWS * CELL + HEAD + 6;

#[derive(Clone, Copy, Default, PartialEq)]
struct Cell {
    egg: bool,
    open: bool,
    flag: bool,
}

pub struct Mines {
    dice: Dice,
    grid: Vec<Cell>,
    /// Les œufs ne se posent qu'après le premier coup : on ne perd jamais tout de suite.
    laid: bool,
    pub over: bool,
    pub won: bool,
    time: f32,
    at: (i32, i32),
}

impl Mines {
    pub fn new(seed: u32) -> Self {
        let grid = vec![Cell::default(); (COLS * ROWS) as usize];
        Self { dice: Dice::new(seed), grid, laid: false, over: false, won: false, time: 0.0, at: (COLS / 2, ROWS / 2) }
    }

    pub fn restart(&mut self) {
        *self = Self { dice: self.dice.clone(), at: self.at, ..Self::new(0) };
    }

    #[cfg(test)]
    pub fn opened(&self) -> usize {
        self.grid.iter().filter(|c| c.open).count()
    }
    fn cell(&self, x: i32, y: i32) -> Option<Cell> {
        ((0..COLS).contains(&x) && (0..ROWS).contains(&y)).then(|| self.grid[(y * COLS + x) as usize])
    }

    fn near(x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> {
        (0..9)
            .filter(|k| *k != 4)
            .map(move |k| (x + k % 3 - 1, y + k / 3 - 1))
            .filter(|(x, y)| (0..COLS).contains(x) && (0..ROWS).contains(y))
    }

    fn count(&self, x: i32, y: i32) -> usize {
        Self::near(x, y).filter(|(i, j)| self.cell(*i, *j).is_some_and(|c| c.egg)).count()
    }

    fn lay(&mut self, x: i32, y: i32) {
        let mut free: Vec<usize> = (0..self.grid.len())
            .filter(|k| {
                let (i, j) = (*k as i32 % COLS, *k as i32 / COLS);
                (i - x).abs() > 1 || (j - y).abs() > 1
            })
            .collect();
        self.dice.shuffle(&mut free);
        for k in free.into_iter().take(EGGS) {
            self.grid[k].egg = true;
        }
        self.laid = true;
    }

    fn open(&mut self, x: i32, y: i32, out: &mut Out) {
        if !self.laid {
            self.lay(x, y);
        }
        let mut todo = vec![(x, y)];
        while let Some((x, y)) = todo.pop() {
            let k = (y * COLS + x) as usize;
            let c = self.grid[k];
            if c.open || c.flag {
                continue;
            }
            self.grid[k].open = true;
            if c.egg {
                self.over = true;
                out.bip(Sound::Splat);
                out.bip(Sound::Lost);
                return;
            }
            if self.count(x, y) == 0 {
                todo.extend(Self::near(x, y));
            }
        }
        out.bip(Sound::Tick);
        if self.grid.iter().all(|c| c.open != c.egg) {
            (self.over, self.won) = (true, true);
            out.bip(Sound::Clear);
        }
    }

    /// Fouiller une case ; ou, sur un chiffre dont les drapeaux y sont, toutes ses voisines.
    fn dig(&mut self, out: &mut Out) {
        let (x, y) = self.at;
        let Some(c) = self.cell(x, y) else { return };
        if !c.open {
            return self.open(x, y, out);
        }
        let flags = Self::near(x, y).filter(|(i, j)| self.cell(*i, *j).is_some_and(|c| c.flag)).count();
        if flags > 0 && flags == self.count(x, y) {
            for (i, j) in Self::near(x, y).collect::<Vec<_>>() {
                if !self.over && self.cell(i, j).is_some_and(|c| !c.open && !c.flag) {
                    self.open(i, j, out);
                }
            }
        }
    }

    /// Un instant de plus ; rend le temps, en dixièmes, quand c'est gagné.
    pub fn step(&mut self, pad: &Pad, dt: f32, (x, y): (i32, i32), out: &mut Out) -> Option<u32> {
        let mut inside = false;
        if let Some((mx, my)) = pad.at {
            let (i, j) = (((mx as i32) - x - 4).div_euclid(CELL), ((my as i32) - y - HEAD).div_euclid(CELL));
            inside = self.cell(i, j).is_some();
            if inside && (pad.moved || pad.click || pad.hit(key::B)) {
                self.at = (i, j);
            }
            let face = (mx as i32 - x - W / 2).abs() < 11 && (my as i32 - y - 13).abs() < 11;
            if pad.click && face {
                self.restart();
                out.bip(Sound::Tick);
                return None;
            }
        }
        if self.over {
            if pad.hit(key::A) {
                self.restart();
            }
            return None;
        }
        self.time += if self.laid { dt } else { 0.0 };
        for (k, dx, dy) in [(key::LEFT, -1, 0), (key::RIGHT, 1, 0), (key::UP, 0, -1), (key::DOWN, 0, 1)] {
            if pad.hit(k) {
                self.at = ((self.at.0 + dx).rem_euclid(COLS), (self.at.1 + dy).rem_euclid(ROWS));
            }
        }
        if pad.hit(key::B) {
            let c = &mut self.grid[(self.at.1 * COLS + self.at.0) as usize];
            c.flag = !c.flag && !c.open;
            out.bip(Sound::Key);
        } else if pad.hit(key::A) || pad.click && inside {
            self.dig(out);
        }
        self.won.then(|| crate::tenths(self.time))
    }

    pub fn draw(&self, c: &mut Canvas, x: i32, y: i32) {
        c.rect(x, y, W, H, FACE);
        c.bevel(x, y, W, H, ink::WHITE, ink::BLACK);
        let left = EGGS as i32 - self.grid.iter().filter(|c| c.flag).count() as i32;
        for (at, n) in [(x + 5, left.max(0)), (x + W - 37, (self.time as i32).min(999))] {
            c.rect(at, y + 5, 32, 17, ink::BLACK);
            c.bevel(at, y + 5, 32, 17, SHADE, ink::WHITE);
            for (k, d) in format!("{n:03}").chars().enumerate() {
                c.bold(at + 4 + k as i32 * 9, y + 10, &d.to_string(), ink::RED);
            }
        }
        // La figure du milieu, qui prend tout très à cœur.
        let (fx, fy) = (x + W / 2, y + 13);
        c.rect(fx - 10, fy - 10, 20, 20, FACE);
        c.bevel(fx - 10, fy - 10, 20, 20, ink::WHITE, SHADE);
        c.disc(fx as f32, fy as f32, 8.0, ink::BLACK);
        c.disc(fx as f32, fy as f32, 7.0, ink::GOLD);
        if self.over && !self.won {
            for dx in [-3, 3] {
                c.line(fx + dx - 1, fy - 3, fx + dx + 1, fy - 1, ink::BLACK);
                c.line(fx + dx + 1, fy - 3, fx + dx - 1, fy - 1, ink::BLACK);
            }
            c.rect(fx - 3, fy + 3, 6, 1, ink::BLACK);
        } else {
            let tall = if self.won { 1 } else { 2 };
            c.rect(fx - 4, fy - 3, 2, tall, ink::BLACK);
            c.rect(fx + 2, fy - 3, 2, tall, ink::BLACK);
            c.rect(fx - 4, fy + 2, 1, 1, ink::BLACK);
            c.rect(fx + 3, fy + 2, 1, 1, ink::BLACK);
            c.rect(fx - 3, fy + 3, 6, 1, ink::BLACK);
        }
        for j in 0..ROWS {
            for i in 0..COLS {
                self.tile(c, x + 4 + i * CELL, y + HEAD + j * CELL, i, j);
            }
        }
    }

    fn tile(&self, c: &mut Canvas, x: i32, y: i32, i: i32, j: i32) {
        let Some(cell) = self.cell(i, j) else { return };
        let shown = cell.open || self.over && cell.egg && !cell.flag;
        if shown {
            c.rect(x, y, CELL, CELL, if cell.open && cell.egg { ink::RED } else { FACE });
            c.rect(x, y, CELL, 1, SHADE);
            c.rect(x, y, 1, CELL, SHADE);
            if cell.egg {
                c.oval(x as f32 + 8.5, y as f32 + 9.0, 5.0, 6.0, ink::BLACK);
                c.oval(x as f32 + 8.5, y as f32 + 9.0, 4.0, 5.0, ink::LIME);
                c.line(x + 5, y + 8, x + 8, y + 11, ink::PINE);
                c.line(x + 8, y + 11, x + 11, y + 8, ink::PINE);
            } else {
                let n = self.count(i, j);
                let tint = [ink::BLACK, ink::BLUE, ink::PINE, ink::RED, ink::NAVY, ink::BLOOD, ink::TEAL, ink::BLACK, ink::SLATE][n.min(8)];
                if n > 0 {
                    c.bold_mid(x + 9, y + 5, &n.to_string(), tint);
                }
            }
        } else {
            c.rect(x, y, CELL, CELL, FACE);
            c.bevel(x, y, CELL, CELL, ink::WHITE, SHADE);
            c.bevel(x + 1, y + 1, CELL - 2, CELL - 2, ink::WHITE, SHADE);
            if cell.flag {
                c.rect(x + 8, y + 3, 1, 9, ink::BLACK);
                c.slab((y as f32 + 3.0, x as f32 + 7.0, x as f32 + 8.0), (y as f32 + 8.0, x as f32 + 3.0, x as f32 + 8.0), ink::RED);
                c.rect(x + 5, y + 12, 7, 1, ink::BLACK);
                if self.over && !cell.egg {
                    c.line(x + 3, y + 3, x + 12, y + 12, ink::BLACK);
                    c.line(x + 12, y + 3, x + 3, y + 12, ink::BLACK);
                }
            }
        }
        if self.at == (i, j) && !self.over {
            c.frame(x + 1, y + 1, CELL - 2, CELL - 2, ink::ORANGE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(m: &mut Mines, x: i32, y: i32, k: u16) -> Option<u32> {
        let at = Some(((4 + x * CELL + 8) as f32, (HEAD + y * CELL + 8) as f32));
        m.step(&Pad { at, click: k == 0, hit: k, moved: true, ..Pad::default() }, 0.1, (0, 0), &mut Out::default())
    }

    #[test]
    fn the_first_dig_is_always_safe() {
        for seed in 0..200 {
            let mut m = Mines::new(seed);
            play(&mut m, seed as i32 % COLS, seed as i32 % ROWS, 0);
            assert!(!m.over || m.won);
            assert_eq!(m.grid.iter().filter(|c| c.egg).count(), EGGS);
            assert!(m.grid.iter().filter(|c| c.open).count() > 1, "la première case ouvre un champ");
        }
    }

    #[test]
    fn it_can_be_won_and_lost() {
        let mut m = Mines::new(3);
        play(&mut m, 0, 0, 0);
        let mut time = None;
        for k in 0..m.grid.len() {
            if !m.grid[k].egg && !m.grid[k].open {
                time = play(&mut m, k as i32 % COLS, k as i32 / COLS, 0);
            }
        }
        assert!(m.won && time.is_some_and(|t| t > 0));
        // Une fois fini, c'est fini : pas deux scores pour une grille.
        assert_eq!(play(&mut m, 2, 2, 0), None);
        let mut m = Mines::new(4);
        play(&mut m, 0, 0, 0);
        let Some(egg) = m.grid.iter().position(|c| c.egg) else { panic!("pas un œuf") };
        let (x, y) = (egg as i32 % COLS, egg as i32 / COLS);
        // Un drapeau protège du clic.
        play(&mut m, x, y, key::B);
        play(&mut m, x, y, 0);
        assert!(!m.over);
        play(&mut m, x, y, key::B);
        play(&mut m, x, y, 0);
        assert!(m.over && !m.won);
        play(&mut m, x, y, key::A);
        assert!(!m.over && !m.laid);
    }

    #[test]
    fn random_clicks_never_crash() {
        let (mut m, mut dice, mut out) = (Mines::new(9), Dice::new(2), Out::default());
        let mut c = Canvas::new(W, H);
        for k in 0..10_000 {
            let at = Some((dice.range(-9.0, W as f32 + 9.0), dice.range(-9.0, H as f32 + 9.0)));
            let hit = *dice.pick(&[0, 0, key::A, key::B, key::LEFT, key::DOWN]);
            m.step(&Pad { at, hit, moved: true, click: dice.chance(0.3), ..Pad::default() }, 0.1, (0, 0), &mut out);
            if k % 100 == 0 {
                m.draw(&mut c, 0, 0);
            }
        }
    }
}
