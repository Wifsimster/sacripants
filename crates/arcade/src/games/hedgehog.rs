//! Le Hérisson : cinq terriers à regagner, de l'autre côté d'une route et d'une rivière.

use super::{BAR, DT, Fizz, Game, H, Run, W, banner, bar};
use crate::canvas::{Canvas, ink};
use crate::{Dice, Out, Pad, Sound, art, key};

const CELL: f32 = 16.0;
/// La rangée de départ ; les terriers sont en 0, la rivière de 1 à 5, la berge en 6, la route de 7 à 11.
const START: i32 = 12;
const BANK: i32 = 6;
const DENS: [f32; 5] = [32.0, 96.0, 160.0, 224.0, 288.0];
/// Le temps d'une traversée.
const TIME: f32 = 32.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Tractor,
    Car,
    Bike,
    Van,
    Hen,
    Log,
    Pads,
}

struct Lane {
    kind: Kind,
    /// Points par seconde, vers la droite si positif.
    speed: f32,
    long: f32,
    /// Les bords gauches, sur une boucle de `lap` points.
    at: Vec<f32>,
    lap: f32,
}

enum Phase {
    Ready(f32),
    Play,
    Lost(f32),
    Clear(f32),
}

pub struct Hedgehog {
    run: Run,
    dice: Dice,
    lanes: Vec<Lane>,
    x: f32,
    row: i32,
    /// Le saut en cours : d'où, et depuis quand.
    hop: Option<([f32; 2], f32)>,
    face: [f32; 2],
    best_row: i32,
    dens: [bool; 5],
    /// Un terrier où l'on trouve une pomme, ou le renard.
    guest: Option<(usize, bool, f32)>,
    left: f32,
    phase: Phase,
    wet: bool,
    clock: f32,
    fizz: Fizz,
    art: Vec<Canvas>,
}

fn lane_y(row: i32) -> f32 {
    BAR as f32 + (row as f32 + 0.5) * CELL
}

/// Les véhicules, de profil, tournés vers la droite.
fn garage() -> Vec<Canvas> {
    let wheel = |c: &mut Canvas, x: f32, y: f32, r: f32| {
        c.disc(x, y, r, ink::SLATE);
        c.disc(x, y, r * 0.45, ink::SILVER);
    };
    let mut tractor = Canvas::blank(32, 17);
    tractor.rect(3, 1, 12, 8, ink::RED);
    tractor.rect(5, 3, 8, 5, ink::ICE);
    tractor.rect(3, 8, 24, 5, ink::RED);
    tractor.rect(3, 8, 24, 1, ink::PINK);
    tractor.rect(22, 3, 2, 5, ink::LEAD);
    tractor.rect(27, 9, 1, 3, ink::GOLD);
    wheel(&mut tractor, 8.0, 10.5, 5.5);
    wheel(&mut tractor, 24.0, 12.5, 3.5);
    let mut car = Canvas::blank(28, 15);
    car.oval(13.0, 7.0, 8.0, 6.0, ink::SKY);
    car.rect(7, 3, 12, 4, ink::ICE);
    car.rect(12, 2, 1, 5, ink::SKY);
    car.oval(13.0, 9.0, 12.5, 4.0, ink::SKY);
    car.rect(3, 7, 20, 1, ink::WHITE);
    car.rect(24, 7, 2, 2, ink::LEMON);
    car.rect(1, 8, 1, 2, ink::RED);
    wheel(&mut car, 7.0, 11.5, 2.8);
    wheel(&mut car, 20.0, 11.5, 2.8);
    // Le facteur, qui n'a jamais freiné.
    let mut bike = Canvas::blank(22, 18);
    for x in [5.0, 16.0] {
        bike.ring(x, 13.0, 3.6, ink::SILVER);
        bike.ring(x, 13.0, 2.8, ink::LEAD);
    }
    bike.line(5, 13, 9, 8, ink::RED);
    bike.line(9, 8, 14, 8, ink::RED);
    bike.line(14, 7, 16, 13, ink::RED);
    bike.line(5, 13, 11, 13, ink::RED);
    bike.line(11, 13, 14, 8, ink::RED);
    bike.rect(7, 4, 4, 5, ink::BLUE);
    bike.rect(8, 1, 4, 3, ink::SKIN);
    bike.rect(7, 0, 6, 2, ink::NAVY);
    bike.line(10, 5, 14, 7, ink::SKIN);
    bike.line(9, 9, 11, 13, ink::NAVY);
    bike.rect(2, 7, 4, 4, ink::HONEY);
    let mut van = Canvas::blank(46, 18);
    // Lui roule vers la gauche : une enseigne ne se lit pas à l'envers.
    van.rect(14, 1, 30, 12, ink::PAPER);
    van.rect(14, 1, 30, 2, ink::RED);
    van.rect(3, 4, 11, 9, ink::PAPER);
    van.rect(5, 5, 6, 4, ink::ICE);
    van.rect(2, 12, 42, 2, ink::RED);
    van.bold(18, 4, "PAIN", ink::BROWN);
    van.rect(2, 9, 1, 2, ink::LEMON);
    wheel(&mut van, 9.0, 14.0, 3.2);
    wheel(&mut van, 36.0, 14.0, 3.2);
    [tractor, car, bike, van].into_iter().map(|c| c.edge(ink::DEEP)).collect()
}

impl Hedgehog {
    pub fn new(seed: u32) -> Self {
        let mut game = Self {
            run: Run::new(4),
            dice: Dice::new(seed),
            lanes: vec![],
            x: W as f32 / 2.0,
            row: START,
            hop: None,
            face: [0.0, -1.0],
            best_row: START,
            dens: [false; 5],
            guest: None,
            left: TIME,
            phase: Phase::Ready(2.0),
            wet: false,
            clock: 0.0,
            fizz: Fizz::default(),
            art: garage(),
        };
        game.traffic();
        game
    }

    fn traffic(&mut self) {
        let k = 1.0 + (self.run.level as f32 - 1.0) * 0.13;
        let more = (self.run.level as usize - 1).min(2);
        let plan = [
            // La rivière, du haut vers le bas.
            (Kind::Log, 34.0, 64.0, 3),
            (Kind::Pads, -30.0, 32.0, 5),
            (Kind::Log, 52.0, 96.0, 2),
            (Kind::Log, -24.0, 48.0, 4),
            (Kind::Pads, 38.0, 48.0, 4),
            // La berge.
            (Kind::Log, 0.0, 0.0, 0),
            // La route.
            (Kind::Van, -48.0, 46.0, 2 + more.min(1)),
            (Kind::Bike, 88.0, 20.0, 2 + more),
            (Kind::Car, -62.0, 28.0, 3 + more),
            (Kind::Hen, 30.0, 13.0, 4 + more),
            (Kind::Tractor, -26.0, 32.0, 3 + more.min(1)),
        ];
        self.lanes = plan
            .into_iter()
            .map(|(kind, speed, long, n)| {
                let lap = W as f32 + long + 40.0;
                let shift = self.dice.range(0.0, 80.0);
                let at = (0..n).map(|k| shift + lap / n as f32 * k as f32 + self.dice.range(-7.0, 7.0)).collect();
                Lane { kind, speed: speed * k, long, at, lap }
            })
            .collect();
    }

    fn restart(&mut self) {
        (self.x, self.row, self.best_row, self.hop, self.left) = (W as f32 / 2.0, START, START, None, TIME);
        self.face = [0.0, -1.0];
    }

    /// Les nénuphars plongent de temps en temps, et préviennent.
    fn sunk(&self, k: usize, later: f32) -> f32 {
        let t = (self.clock + later + k as f32 * 2.3) % 7.0;
        if k.is_multiple_of(2) { ((t - 5.0) / 0.6).clamp(0.0, 1.0) * ((7.0 - t) / 0.4).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// Ce qui se trouve sous ce point, dans cette rangée.
    fn thing(&self, row: i32, x: f32, slack: f32) -> Option<usize> {
        let lane = self.lanes.get(row as usize - 1)?;
        lane.at.iter().position(|a| {
            let left = a.rem_euclid(lane.lap) - lane.long;
            x > left - slack && x < left + lane.long + slack
        })
    }

    fn die(&mut self, wet: bool, out: &mut Out) {
        let y = lane_y(self.row);
        let inks: &[u8] = if wet { &[ink::ICE, ink::SKY, ink::WHITE] } else { &[ink::BROWN, ink::TAN, ink::BARK] };
        self.fizz.burst(&mut self.dice, self.x, y, 26, inks, 80.0);
        out.bip(if wet { Sound::Splash } else { Sound::Honk });
        out.bip(Sound::Lost);
        self.wet = wet;
        self.phase = Phase::Lost(1.3);
    }

    fn land(&mut self, out: &mut Out) {
        if self.row < self.best_row {
            self.run.win(10 * (self.best_row - self.row) as u32, out);
            self.best_row = self.row;
        }
        if self.row > 0 {
            return;
        }
        // Devant les terriers : il faut viser juste, et qu'il n'y ait personne.
        let Some(k) = DENS.iter().position(|d| (d - self.x).abs() < 13.0) else { return self.die(false, out) };
        if self.dens[k] || self.guest.is_some_and(|g| g.0 == k && !g.1) {
            return self.die(false, out);
        }
        self.dens[k] = true;
        let mut points = 50 + self.left as u32 * 10;
        if self.guest.is_some_and(|g| g.0 == k) {
            points += 200;
            self.guest = None;
        }
        self.run.win(points, out);
        self.fizz.say(DENS[k], BAR as f32 + 22.0, format!("+{points}"), ink::LEMON);
        self.fizz.burst(&mut self.dice, DENS[k], BAR as f32 + 8.0, 16, &[ink::PINK, ink::GOLD, ink::MINT], 60.0);
        out.bip(Sound::Good);
        self.restart();
        if self.dens.iter().all(|d| *d) {
            self.run.win(1_000, out);
            self.phase = Phase::Clear(1.8);
            out.bip(Sound::Clear);
        }
    }

    fn play(&mut self, pad: &Pad, out: &mut Out) {
        self.left -= DT;
        if let Some((_, t)) = &mut self.hop {
            *t += DT / 0.12;
            if *t >= 1.0 {
                self.hop = None;
                self.land(out);
                if !matches!(self.phase, Phase::Play) {
                    return;
                }
            }
        } else {
            for (k, d) in [(key::UP, [0.0, -1.0]), (key::DOWN, [0.0, 1.0]), (key::LEFT, [-1.0, 0.0]), (key::RIGHT, [1.0, 0.0])] {
                let (x, row) = (self.x + d[0] * CELL, self.row + d[1] as i32);
                if pad.hit(k) && row <= START && (8.0..=W as f32 - 8.0).contains(&x) {
                    self.hop = Some(([self.x, lane_y(self.row)], 0.0));
                    (self.x, self.row, self.face) = (x, row, d);
                    out.bip(Sound::Hop);
                    break;
                }
            }
        }
        let river = (1..BANK).contains(&self.row);
        if river {
            if let Some(k) = self.thing(self.row, self.x, 3.0) {
                self.x += self.lanes[self.row as usize - 1].speed * DT;
                let pads = self.lanes[self.row as usize - 1].kind == Kind::Pads;
                if self.hop.is_none() && (pads && self.sunk(k, 0.0) > 0.8 || !(0.0..=W as f32).contains(&self.x)) {
                    return self.die(true, out);
                }
            } else if self.hop.is_none() {
                return self.die(true, out);
            }
        } else if self.row > BANK && self.row < START && self.thing(self.row, self.x, 3.0).is_some() {
            return self.die(false, out);
        }
        if self.left <= 0.0 {
            self.die(false, out);
        }
    }
}

impl Game for Hedgehog {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.fizz.step();
        for lane in &mut self.lanes {
            for a in &mut lane.at {
                *a = (*a + lane.speed * DT).rem_euclid(lane.lap);
            }
        }
        match &mut self.guest {
            Some((_, _, t)) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.guest = None;
                }
            }
            None if self.dice.chance(0.25 * DT) => {
                let k = self.dice.index(5);
                if !self.dens[k] {
                    self.guest = Some((k, self.run.level < 2 || self.dice.chance(0.55), 6.0));
                }
            }
            None => {}
        }
        match &mut self.phase {
            Phase::Ready(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.phase = Phase::Play;
                }
            }
            Phase::Play => self.play(pad, out),
            Phase::Lost(t) => {
                *t -= DT;
                if *t <= 0.0 && !self.run.lose() {
                    self.restart();
                    self.phase = Phase::Play;
                }
            }
            Phase::Clear(t) => {
                *t -= DT;
                if *t <= 0.0 {
                    self.run.level = self.run.level.saturating_add(1);
                    self.dens = [false; 5];
                    self.traffic();
                    self.phase = Phase::Ready(1.8);
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas) {
        let row = |r: i32| BAR + r * CELL as i32;
        // La rive des terriers.
        c.rect(0, row(0), W, 16, ink::PINE);
        for x in 0..W / 4 {
            c.rect(x * 4 + (x * 7) % 3, row(0) + (x * 5) % 14, 2, 1, ink::GREEN);
        }
        for (k, x) in DENS.iter().enumerate() {
            c.oval(*x, row(0) as f32 + 9.0, 14.0, 9.0, ink::BROWN);
            c.oval(*x, row(0) as f32 + 11.0, 11.0, 8.0, ink::BLACK);
            c.rect(*x as i32 - 14, row(1) - 1, 28, 1, ink::PINE);
            if self.dens[k] {
                c.stand(art::HEDGEHOG[0], *x, row(1) as f32 - 1.0, false);
            } else if let Some((g, apple, _)) = self.guest
                && g == k
            {
                if apple {
                    c.stand(art::APPLE, *x, row(1) as f32 - 2.0, false);
                } else {
                    // Deux yeux jaunes. On ne discute pas.
                    c.rect(*x as i32 - 5, row(0) + 8, 3, 2, ink::GOLD);
                    c.rect(*x as i32 + 3, row(0) + 8, 3, 2, ink::GOLD);
                    c.rect(*x as i32 - 1, row(0) + 12, 3, 1, ink::RED);
                }
            }
        }
        // La rivière.
        c.rect(0, row(1), W, 80, ink::BLUE);
        for r in 1..BANK {
            let drift = self.clock * self.lanes[r as usize - 1].speed * 0.5;
            for k in 0..9 {
                let x = (k as f32 * 41.0 + r as f32 * 17.0 + drift).rem_euclid(W as f32 + 20.0) - 10.0;
                c.rect(x as i32, row(r) + 4 + (k * 5) % 9, 7, 1, ink::SKY);
            }
        }
        for y in [BANK, START] {
            c.rect(0, row(y), W, 16, ink::GREEN);
            for x in 0..W / 5 {
                c.rect(x * 5 + (x * 7) % 4, row(y) + (x * 11) % 15, 2, 1, if x % 3 == 0 { ink::LIME } else { ink::PINE });
            }
            c.rect(0, row(y) + 15, W, 1, ink::PINE);
        }
        // La route.
        c.rect(0, row(7), W, 80, ink::SLATE);
        c.rect(0, row(7), W, 1, ink::SILVER);
        c.rect(0, row(START) - 1, W, 1, ink::SILVER);
        for r in 8..START {
            for x in 0..W / 24 + 1 {
                c.rect(x * 24 + (r * 9) % 24 - 12, row(r), 11, 1, if r == 9 { ink::GOLD } else { ink::GREY });
            }
        }
        c.rect(0, row(START + 1), W, H, ink::DEEP);
        for (k, lane) in self.lanes.iter().enumerate() {
            let y = row(k as i32 + 1);
            for (n, a) in lane.at.iter().enumerate() {
                let x = a.rem_euclid(lane.lap) - lane.long;
                let (xi, wide) = (x.round() as i32, lane.long as i32);
                let flip = lane.speed < 0.0;
                let middle = x + lane.long / 2.0;
                match lane.kind {
                    Kind::Log => {
                        c.rect(xi, y + 2, wide, 13, ink::DEEP);
                        c.rect(xi + 1, y + 3, wide - 2, 10, ink::BROWN);
                        c.rect(xi + 1, y + 3, wide - 2, 2, ink::TAN);
                        c.rect(xi + 1, y + 11, wide - 2, 2, ink::BARK);
                        for i in 0..wide / 14 {
                            c.rect(xi + 5 + i * 14, y + 7 + i % 2 * 2, 6, 1, ink::BARK);
                        }
                        c.oval((xi + wide - 3) as f32, y as f32 + 8.0, 3.0, 5.5, ink::WHEAT);
                        c.oval((xi + wide - 3) as f32, y as f32 + 8.0, 1.5, 2.8, ink::TAN);
                    }
                    Kind::Pads => {
                        let down = self.sunk(n, 0.0);
                        for i in 0..wide / 16 {
                            let (cx, cy) = ((xi + i * 16 + 8) as f32, y as f32 + 8.0);
                            if down > 0.85 {
                                c.ring(cx, cy, 5.0, ink::SKY);
                                continue;
                            }
                            let r = 7.5 - down * 3.0;
                            c.disc(cx, cy, r, ink::DEEP);
                            c.disc(cx, cy, r - 1.0, if down > 0.0 { ink::PINE } else { ink::GREEN });
                            c.line(cx as i32, cy as i32, cx as i32 + 5, cy as i32 - 4, ink::BLUE);
                            c.line(cx as i32, cy as i32 + 1, cx as i32 + 5, cy as i32 - 3, ink::BLUE);
                            if i == 0 && down == 0.0 && n % 2 == 1 {
                                c.disc(cx - 2.0, cy - 1.0, 2.5, ink::PINK);
                                c.rect(cx as i32 - 2, cy as i32 - 2, 1, 1, ink::LEMON);
                            }
                        }
                    }
                    Kind::Hen => c.stand(art::HEN_SIDE[(self.clock * 9.0) as usize % 2], middle, y as f32 + 14.0, flip),
                    _ => c.paste(&self.art[lane.kind as usize], middle, y as f32 + 16.0, 1.0, flip != (lane.kind == Kind::Van)),
                }
            }
        }
        if !matches!(self.phase, Phase::Lost(_) | Phase::Clear(_)) {
            let (mut x, mut y, mut frame) = (self.x, lane_y(self.row), 0);
            if let Some((from, t)) = self.hop {
                x = from[0] + (x - from[0]) * t;
                y = from[1] + (y - from[1]) * t - (t * std::f32::consts::PI).sin() * 4.0;
                frame = 1;
            }
            if self.face[1] > 0.0 {
                c.put(art::HEDGEHOG[frame], x, y + 6.0, crate::canvas::Pose { down: true, edge: Some(ink::DEEP), ..Default::default() });
            } else if self.face[0] != 0.0 {
                // De profil : la même boule, le museau de côté.
                c.disc(x, y, 7.0, ink::DEEP);
                c.disc(x + self.face[0] * 5.0, y, 4.0, ink::DEEP);
                c.disc(x + self.face[0] * 5.0, y, 3.0, ink::SKIN);
                c.disc(x - self.face[0], y, 6.0, ink::BROWN);
                for (a, b) in [(-3, -3), (1, -4), (-4, 1), (0, 0), (2, 3), (-2, 4)] {
                    c.rect(x as i32 + a, y as i32 + b, 2, 1, ink::TAN);
                }
                c.rect((x + self.face[0] * 5.0) as i32, y as i32 - 2, 1, 2, ink::BLACK);
                c.rect((x + self.face[0] * 8.0) as i32, y as i32, 1, 1, ink::BLACK);
            } else {
                c.stand(art::HEDGEHOG[frame], x, y + 6.0, false);
            }
        }
        self.fizz.draw(c);
        // Le temps qui reste.
        let wide = (self.left.max(0.0) / TIME * 200.0) as i32;
        c.text(8, H - 12, "TEMPS", ink::PAPER);
        c.rect(48, H - 12, 202, 8, ink::PLUM);
        c.rect(49, H - 11, wide, 6, if self.left < 8.0 { ink::RED } else { ink::LIME });
        c.text(262, H - 12, &format!("{} / 5", self.dens.iter().filter(|d| **d).count()), ink::GOLD);
        match self.phase {
            Phase::Ready(_) => banner(c, 108, &format!("SOIR {}", self.run.level), "Cinq terriers, un seul à la fois."),
            Phase::Clear(_) => banner(c, 108, "TOUS AU CHAUD !", "+1000"),
            Phase::Lost(_) if self.wet => c.shout_mid(self.x as i32, lane_y(self.row) as i32 - 12, "plouf", ink::ICE),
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
        // Il regarde deux rangées et trois secondes devant lui, et n'y va que s'il connaît la suite.
        if self.hop.is_some() || self.row == 0 {
            return Pad::default();
        }
        const BEAT: f32 = 0.14;
        let safe = |row: i32, x: f32, t: f32| {
            let shift = |t: f32| self.lanes[row as usize - 1].speed * t;
            match row {
                0 => DENS
                    .iter()
                    .enumerate()
                    .any(|(k, d)| (d - x).abs() < 11.0 && !self.dens[k] && !self.guest.is_some_and(|g| g.0 == k && !g.1)),
                r if r < BANK => {
                    let pads = self.lanes[r as usize - 1].kind == Kind::Pads;
                    (4.0..W as f32 - 4.0).contains(&x)
                        && self
                            .thing(r, x - shift(t), -4.0)
                            .is_some_and(|k| !pads || self.sunk(k, t) == 0.0 && self.sunk(k, t + BEAT) < 0.8)
                }
                r if r > BANK && r < START => [0.0, 0.5, 1.0].iter().all(|k| self.thing(r, x - shift(t + k * BEAT), 6.0).is_none()),
                _ => true,
            }
        };
        let goal = (self.row - 2).max(0);
        let mut seen = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::from([(self.row, self.x, 0, 0)]);
        while let Some((row, x, n, first)) = queue.pop_front() {
            if n > 0 && row <= goal {
                return super::press(first);
            }
            if n >= 22 || !seen.insert((row, (x / 6.0) as i32, n)) {
                continue;
            }
            let ride = if (1..BANK).contains(&row) { self.lanes[row as usize - 1].speed * BEAT } else { 0.0 };
            for (k, dx, dy) in [(key::UP, 0.0, -1), (0, ride, 0), (key::LEFT, -CELL, 0), (key::RIGHT, CELL, 0), (key::DOWN, 0.0, 1)] {
                let (r, x) = (row + dy, x + dx);
                if r <= START && (8.0..=W as f32 - 8.0).contains(&x) && safe(r, x, n as f32 * BEAT) {
                    queue.push_back((r, x, n + 1, if n == 0 { k } else { first }));
                }
            }
        }
        Pad::default()
    }
    fn eye(&self) -> (f32, f32) {
        (self.x, lane_y(self.row))
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.traffic();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hop(g: &mut Hedgehog, k: u16) {
        let mut out = Out::default();
        g.step(&Pad { hit: k, ..Pad::default() }, &mut out);
        for _ in 0..12 {
            g.step(&Pad::default(), &mut out);
        }
    }

    #[test]
    fn the_road_hurts_the_water_too_and_logs_carry() {
        let mut g = Hedgehog::new(1);
        g.phase = Phase::Play;
        for lane in &mut g.lanes {
            lane.at.clear();
        }
        for _ in 0..6 {
            hop(&mut g, key::UP);
        }
        assert_eq!((g.row, g.run.points), (BANK, 60));
        // Un tronc large comme la rivière : on dérive avec lui.
        g.lanes[4] = Lane { kind: Kind::Log, speed: 60.0, long: 300.0, at: vec![320.0], lap: 700.0 };
        let x = g.x;
        hop(&mut g, key::UP);
        assert!(matches!(g.phase, Phase::Play) && g.x > x + 5.0);
        hop(&mut g, key::UP);
        assert!(matches!(g.phase, Phase::Lost(_)) && g.wet, "sans tronc, on boit la tasse");
    }

    #[test]
    fn five_dens_and_it_starts_again() {
        let (mut g, mut out) = (Hedgehog::new(1), Out::default());
        g.phase = Phase::Play;
        for d in DENS {
            (g.x, g.row, g.guest) = (d, 0, None);
            g.land(&mut out);
        }
        assert!(matches!(g.phase, Phase::Clear(_)));
        assert!(g.run.points > 1_250);
        g.phase = Phase::Play;
        (g.x, g.row) = (DENS[0], 0);
        g.land(&mut out);
        assert!(matches!(g.phase, Phase::Lost(_)), "déjà occupé");
    }
}
