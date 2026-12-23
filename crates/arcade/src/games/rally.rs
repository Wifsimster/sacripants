//! Le Rallye de l'île : la route monte, tourne et se couvre de tracteurs. Blanquette est à la place du mort.

use super::{BAR, DT, Fizz, Game, H, Run, W, bar};
use crate::canvas::{Canvas, ink, mix};
use crate::{Dice, Out, Pad, Sound, key};

/// La longueur d'un tronçon, et combien on en voit devant soi.
const SEG: f32 = 200.0;
const AHEAD: usize = 100;
/// Tronçons d'une étape.
const STAGE: usize = 1_300;
const FAST: f32 = 11_000.0;
/// Demi-largeur de la route, hauteur de l'œil, et focale.
const ROAD: f32 = 1_000.0;
const EYE: f32 = 950.0;
const DEPTH: f32 = 0.84;
/// Où se trouve notre pare-chocs, devant l'œil.
const NOSE: f32 = EYE * DEPTH;
const HORIZON: f32 = BAR as f32 + 92.0;
const TALL: f32 = 124.0;
/// D'un point de dessin à l'écran, à cette profondeur.
const ZOOM: f32 = 950.0;

/// Les couleurs d'une étape : herbe, route, bord, ligne, haut et bas du ciel, collines loin et près.
struct Place {
    name: &'static str,
    grass: [u32; 2],
    road: [u32; 2],
    rim: [u32; 2],
    line: u32,
    sky: [u32; 2],
    hills: [u32; 2],
    props: [usize; 3],
    night: bool,
}

static PLACES: [Place; 5] = [
    Place {
        name: "LA PLAGE",
        grass: [0xf0d79a, 0xe8cb88],
        road: [0x8a8494, 0x827c8c],
        rim: [0xfff8e2, 0x58b8ff],
        line: 0xfff8e2,
        sky: [0x3a8fe8, 0xc0f0ff],
        hills: [0x4fb6d8, 0x2f9ac0],
        props: [0, 1, 2],
        night: false,
    },
    Place {
        name: "LE BOCAGE",
        grass: [0x5cb84a, 0x52aa42],
        road: [0x767486, 0x6e6c7e],
        rim: [0xf2413f, 0xfff8e2],
        line: 0xfff8e2,
        sky: [0x58b8ff, 0xfff0c8],
        hills: [0x7fc08a, 0x3f8f58],
        props: [3, 4, 5],
        night: false,
    },
    Place {
        name: "LES LAVANDES",
        grass: [0x9a6ad0, 0x7fae52],
        road: [0xb09a86, 0xa8927e],
        rim: [0xffc22e, 0xfff8e2],
        line: 0xfff8e2,
        sky: [0xe06aa0, 0xffd9a0],
        hills: [0xb87ab8, 0x7b4f9a],
        props: [6, 7, 5],
        night: false,
    },
    Place {
        name: "LE COL",
        grass: [0xf4f8ff, 0xe2ecfa],
        road: [0x9aa4bc, 0x929cb4],
        rim: [0x2f6be0, 0xfff8e2],
        line: 0x4c4f6e,
        sky: [0x7fa8d8, 0xeef6ff],
        hills: [0xb4c8e4, 0x8aa6cc],
        props: [8, 9, 8],
        night: false,
    },
    Place {
        name: "LA NUIT DU BAL",
        grass: [0x1c3a4a, 0x183442],
        road: [0x34304e, 0x302c48],
        rim: [0xffc22e, 0x7b3fa0],
        line: 0xffc22e,
        sky: [0x120a2c, 0x5a2a6a],
        hills: [0x2c1b4a, 0x1a1234],
        props: [10, 11, 10],
        night: true,
    },
];

struct Seg {
    curve: f32,
    y: f32,
    /// Ce qui borde la route : quel dessin, et de quel côté.
    prop: Option<(usize, f32)>,
}

struct Car {
    z: f32,
    x: f32,
    /// Une fraction de notre vitesse de pointe.
    pace: f32,
    kind: usize,
    passed: bool,
    sway: f32,
}

pub struct Rally {
    run: Run,
    dice: Dice,
    track: Vec<Seg>,
    at: f32,
    x: f32,
    speed: f32,
    lean: f32,
    left: f32,
    cars: Vec<Car>,
    /// Le feu de départ.
    ready: f32,
    stopped: f32,
    crash: f32,
    /// L'annonce d'une étape, tant qu'elle s'affiche.
    news: f32,
    turned: f32,
    hum: f32,
    clock: f32,
    fizz: Fizz,
    props: Vec<Canvas>,
    others: Vec<Canvas>,
    mine: Vec<Canvas>,
    arch: Canvas,
}

/// Ce qui pousse au bord des routes.
fn garden() -> Vec<Canvas> {
    let paint = |w: i32, h: i32, f: &dyn Fn(&mut Canvas)| {
        let mut c = Canvas::blank(w, h);
        f(&mut c);
        c.edge(ink::DEEP)
    };
    vec![
        // Palmier.
        paint(44, 60, &|c| {
            for y in 18..58 {
                let x = 20 + ((58 - y) as f32 * 0.09) as i32;
                c.rect(x, y, 5, 1, if y % 5 < 3 { ink::TAN } else { ink::BROWN });
            }
            for (dx, dy) in [(-18, 6), (-16, -4), (-7, -12), (6, -13), (15, -6), (17, 6), (9, 12), (-10, 13)] {
                for k in 0..3 {
                    c.line(25, 16 + k, 25 + dx, 16 + dy + k + (dx * dx / 90), if k == 0 { ink::LIME } else { ink::GREEN });
                }
            }
            c.disc(24.0, 19.0, 2.5, ink::BROWN);
            c.disc(28.0, 20.0, 2.5, ink::BROWN);
        }),
        // Parasol, et serviette.
        paint(40, 34, &|c| {
            c.rect(19, 12, 2, 20, ink::PAPER);
            c.oval(20.0, 13.0, 18.0, 11.0, ink::RED);
            c.oval(20.0, 13.0, 11.0, 11.0, ink::PAPER);
            c.oval(20.0, 13.0, 5.0, 11.0, ink::RED);
            c.rect(1, 13, 38, 12, crate::canvas::CLEAR);
            c.rect(19, 13, 2, 19, ink::PAPER);
            c.rect(3, 29, 14, 3, ink::SKY);
        }),
        // Cabine de bain.
        paint(30, 42, &|c| {
            for k in 0..6 {
                c.rect(3 + k * 4, 14, 4, 27, if k % 2 == 0 { ink::PAPER } else { ink::SKY });
            }
            c.slab((3.0, 14.0, 16.0), (14.0, 1.0, 29.0), ink::ORANGE);
            c.rect(11, 22, 8, 19, ink::NAVY);
            c.rect(17, 31, 1, 2, ink::GOLD);
        }),
        // Chêne.
        paint(48, 56, &|c| {
            c.rect(20, 34, 8, 21, ink::BROWN);
            c.rect(20, 34, 2, 21, ink::TAN);
            for (x, y, r) in [(24.0, 16.0, 14.0), (12.0, 25.0, 10.0), (36.0, 25.0, 10.0), (24.0, 28.0, 13.0)] {
                c.disc(x, y, r, ink::PINE);
            }
            for (x, y, r) in [(21.0, 13.0, 10.0), (10.0, 22.0, 7.0), (33.0, 22.0, 7.0)] {
                c.disc(x, y, r, ink::GREEN);
            }
            for (x, y) in [(18, 7), (8, 19), (31, 18), (24, 12), (14, 27), (28, 28)] {
                c.rect(x, y, 4, 2, ink::LIME);
            }
        }),
        // Bottes de foin.
        paint(38, 30, &|c| {
            for (x, y) in [(10.0, 20.0), (27.0, 20.0), (18.0, 9.0)] {
                c.disc(x, y, 9.0, ink::GOLD);
                for r in [7.0, 4.5, 2.0] {
                    c.ring(x, y, r, ink::HONEY);
                }
            }
        }),
        // Vache, pas concernée.
        paint(40, 28, &|c| {
            c.oval(18.0, 12.0, 14.0, 8.0, ink::PAPER);
            c.oval(13.0, 10.0, 5.0, 4.0, ink::SLATE);
            c.oval(23.0, 14.0, 4.0, 3.0, ink::SLATE);
            for x in [7, 11, 23, 27] {
                c.rect(x, 17, 3, 10, ink::PAPER);
                c.rect(x, 25, 3, 2, ink::SLATE);
            }
            c.oval(33.0, 8.0, 5.0, 5.0, ink::PAPER);
            c.rect(32, 10, 7, 4, ink::PINK);
            c.rect(29, 2, 2, 3, ink::WHEAT);
            c.rect(36, 2, 2, 3, ink::WHEAT);
            c.rect(32, 6, 1, 2, ink::BLACK);
            c.rect(36, 6, 1, 2, ink::BLACK);
        }),
        // Cyprès.
        paint(20, 62, &|c| {
            c.rect(8, 52, 4, 9, ink::BROWN);
            c.oval(10.0, 28.0, 8.0, 27.0, ink::PINE);
            c.oval(8.0, 26.0, 4.0, 22.0, ink::GREEN);
        }),
        // Ruches.
        paint(36, 26, &|c| {
            for (x, tint) in [(2, ink::GOLD), (19, ink::MINT)] {
                c.rect(x, 8, 15, 14, tint);
                c.rect(x, 14, 15, 1, ink::HONEY);
                c.rect(x - 1, 5, 17, 3, ink::PAPER);
                c.rect(x + 5, 18, 5, 2, ink::DEEP);
                c.rect(x + 1, 22, 2, 3, ink::BROWN);
                c.rect(x + 12, 22, 2, 3, ink::BROWN);
            }
        }),
        // Sapin enneigé.
        paint(36, 60, &|c| {
            c.rect(15, 50, 6, 9, ink::BROWN);
            for (y, r) in [(4.0, 8.0), (16.0, 12.0), (30.0, 17.0)] {
                c.slab((y, 17.5, 18.5), (y + 22.0, 18.0 - r, 18.0 + r), ink::PINE);
                c.slab((y, 17.5, 18.5), (y + 9.0, 18.0 - r * 0.42, 18.0 + r * 0.42), ink::WHITE);
                c.slab((y + 19.0, 18.0 - r * 0.86, 18.0 + r * 0.5), (y + 22.0, 18.0 - r, 18.0 + r * 0.6), ink::ICE);
            }
        }),
        // Bonhomme de neige, et son chapeau de maire.
        paint(26, 42, &|c| {
            c.disc(13.0, 31.0, 10.0, ink::WHITE);
            c.disc(13.0, 16.0, 7.0, ink::WHITE);
            c.rect(6, 7, 14, 2, ink::SLATE);
            c.rect(8, 1, 10, 7, ink::SLATE);
            c.rect(10, 14, 2, 2, ink::BLACK);
            c.rect(15, 14, 2, 2, ink::BLACK);
            c.rect(13, 17, 6, 2, ink::ORANGE);
            c.rect(7, 22, 13, 3, ink::RED);
        }),
        // Lampion.
        paint(22, 58, &|c| {
            c.rect(10, 16, 3, 41, ink::LEAD);
            c.disc(11.0, 11.0, 9.0, ink::GOLD);
            c.disc(11.0, 11.0, 6.0, ink::LEMON);
            c.rect(3, 8, 17, 1, ink::ORANGE);
            c.rect(3, 13, 17, 1, ink::ORANGE);
            c.rect(8, 1, 7, 2, ink::RED);
        }),
        // Maison éclairée.
        paint(56, 46, &|c| {
            c.rect(6, 18, 44, 27, ink::PURPLE);
            c.slab((3.0, 14.0, 42.0), (19.0, 1.0, 55.0), ink::BLOOD);
            c.rect(40, 1, 6, 10, ink::PLUM);
            for x in [11, 36] {
                c.rect(x, 25, 9, 9, ink::LEMON);
                c.rect(x + 4, 25, 1, 9, ink::PURPLE);
            }
            c.rect(24, 28, 8, 17, ink::ORANGE);
        }),
    ]
}

/// Ceux que l'on double : tracteur, camion du pain, facteur, bétaillère.
fn traffic() -> Vec<Canvas> {
    let mut hay = Canvas::blank(52, 48);
    hay.rect(4, 6, 44, 30, ink::GOLD);
    for k in 0..26 {
        hay.rect(5 + (k * 13) % 39, 8 + (k * 7) % 27, 4, 1, if k % 2 == 0 { ink::HONEY } else { ink::LEMON });
    }
    hay.rect(2, 34, 48, 5, ink::BROWN);
    hay.rect(6, 36, 6, 2, ink::RED);
    hay.rect(40, 36, 6, 2, ink::RED);
    hay.rect(4, 38, 9, 9, ink::SLATE);
    hay.rect(39, 38, 9, 9, ink::SLATE);
    let mut van = Canvas::blank(48, 44);
    van.rect(3, 2, 42, 34, ink::PAPER);
    van.rect(3, 2, 42, 3, ink::RED);
    van.rect(23, 6, 1, 29, ink::SILVER);
    van.rect(8, 8, 12, 9, ink::SKY);
    van.rect(27, 8, 12, 9, ink::SKY);
    van.bold(13, 22, "PAIN", ink::BROWN);
    van.rect(3, 32, 42, 4, ink::LEAD);
    van.rect(4, 28, 4, 3, ink::RED);
    van.rect(40, 28, 4, 3, ink::RED);
    van.rect(6, 36, 8, 7, ink::SLATE);
    van.rect(34, 36, 8, 7, ink::SLATE);
    let mut post = Canvas::blank(24, 42);
    post.rect(10, 28, 4, 13, ink::SLATE);
    post.rect(5, 10, 14, 13, ink::BLUE);
    post.rect(3, 12, 3, 9, ink::BLUE);
    post.rect(18, 12, 3, 9, ink::BLUE);
    post.rect(6, 22, 12, 9, ink::NAVY);
    post.rect(8, 3, 8, 7, ink::SKIN);
    post.rect(7, 1, 10, 4, ink::NAVY);
    post.rect(7, 13, 11, 8, ink::HONEY);
    post.rect(7, 13, 11, 2, ink::GOLD);
    post.rect(1, 20, 5, 2, ink::SILVER);
    post.rect(18, 20, 5, 2, ink::SILVER);
    post.rect(10, 31, 4, 2, ink::RED);
    let mut sheep = Canvas::blank(52, 46);
    sheep.rect(3, 8, 46, 28, ink::TAN);
    for (x, y) in [(13.0, 17.0), (27.0, 15.0), (39.0, 18.0)] {
        sheep.disc(x, y, 7.0, ink::PAPER);
        sheep.disc(x, y + 1.0, 3.5, ink::SLATE);
        sheep.rect(x as i32 - 2, y as i32, 1, 1, ink::WHITE);
        sheep.rect(x as i32 + 1, y as i32, 1, 1, ink::WHITE);
    }
    for y in [6, 21, 27] {
        sheep.rect(2, y, 48, 3, ink::BROWN);
    }
    sheep.rect(2, 33, 48, 4, ink::LEAD);
    sheep.rect(5, 34, 5, 2, ink::RED);
    sheep.rect(42, 34, 5, 2, ink::RED);
    sheep.rect(6, 37, 9, 8, ink::SLATE);
    sheep.rect(37, 37, 9, 8, ink::SLATE);
    [hay, van, post, sheep].into_iter().map(|c| c.edge(ink::DEEP)).collect()
}

/// Notre petite voiture rouge, de dos ; Blanquette regarde par la lunette. `lean` : elle penche dans les virages.
fn mine(lean: i32) -> Canvas {
    let mut c = Canvas::blank(60, 42);
    let l = lean * 3;
    c.rect(5, 29 + (lean > 0) as i32, 11, 12 - (lean > 0) as i32, ink::SLATE);
    c.rect(44, 29 + (lean < 0) as i32, 11, 12 - (lean < 0) as i32, ink::SLATE);
    c.slab((3.0, 17.0 + l as f32, 43.0 + l as f32), (18.0, 10.0 + l as f32 * 0.5, 50.0 + l as f32 * 0.5), ink::RED);
    c.slab((6.0, 18.0 + l as f32, 42.0 + l as f32), (17.0, 14.0 + l as f32 * 0.6, 46.0 + l as f32 * 0.6), ink::NAVY);
    // La casquette, et la laine.
    c.disc(22.0 + l as f32, 13.0, 4.0, ink::DEEP);
    c.rect(18 + l, 9, 9, 4, ink::RED);
    c.disc(37.0 + l as f32, 13.0, 5.0, ink::PAPER);
    c.rect(36 + l, 7, 3, 3, ink::PINK);
    c.rect(1, 9, 58, 6, crate::canvas::CLEAR);
    c.slab((9.0, 17.0 + l as f32, 43.0 + l as f32), (17.0, 14.5 + l as f32 * 0.6, 45.5 + l as f32 * 0.6), ink::NAVY);
    c.disc(22.0 + l as f32, 13.5, 4.0, ink::SKIN);
    c.rect(18 + l, 9, 9, 4, ink::BLOOD);
    c.disc(37.0 + l as f32, 14.0, 4.6, ink::PAPER);
    c.rect(38 + l, 9, 3, 3, ink::PINK);
    c.oval(30.0, 25.0, 27.0, 9.5, ink::RED);
    c.rect(4, 22, 52, 11, ink::RED);
    c.rect(8, 18, 44, 2, ink::PINK);
    c.rect(4, 31, 52, 3, ink::BLOOD);
    c.rect(3, 33, 54, 3, ink::SILVER);
    c.disc(10.0, 25.0, 3.4, ink::ORANGE);
    c.disc(50.0, 25.0, 3.4, ink::ORANGE);
    c.rect(9, 24, 2, 1, ink::LEMON);
    c.rect(49, 24, 2, 1, ink::LEMON);
    c.rect(20, 24, 20, 8, ink::PAPER);
    c.text(23, 25, "BÊÊ", ink::DEEP);
    c.edge(ink::DEEP)
}

impl Rally {
    pub fn new(seed: u32) -> Self {
        let mut run = Run::new(0);
        run.gift = u32::MAX;
        let mut arch = Canvas::blank(150, 60);
        arch.rect(2, 4, 6, 55, ink::PAPER);
        arch.rect(142, 4, 6, 55, ink::PAPER);
        for k in 0..18 {
            arch.rect(3 + k * 8, 3, 8, 18, if k % 2 == 0 { ink::RED } else { ink::PAPER });
        }
        arch.rect(28, 5, 94, 14, ink::DEEP);
        arch.bold_mid(75, 9, "★ ÉTAPE ★", ink::GOLD);
        let mut game = Self {
            run,
            dice: Dice::new(seed),
            track: vec![],
            at: 0.0,
            x: 0.0,
            speed: 0.0,
            lean: 0.0,
            left: 46.0,
            cars: vec![],
            ready: 3.2,
            stopped: 0.0,
            crash: 0.0,
            news: 0.0,
            turned: 0.0,
            hum: 0.0,
            clock: 0.0,
            fizz: Fizz::default(),
            props: garden(),
            others: traffic(),
            mine: [-1, 0, 1].map(mine).into(),
            arch: arch.edge(ink::DEEP),
        };
        game.pave(60, 0.0, 0.0);
        game.extend();
        for k in 0..13 {
            let car = game.car(90.0 + k as f32 * 55.0);
            game.cars.push(car);
        }
        game
    }

    fn place(level: u8) -> &'static Place {
        &PLACES[(level.max(1) as usize - 1) % PLACES.len()]
    }

    /// Ajoute des tronçons : un virage et une côte, amenés en douceur.
    fn pave(&mut self, n: usize, curve: f32, climb: f32) {
        let base = self.track.last().map_or(0.0, |s| s.y);
        let place = Self::place((self.track.len() / STAGE % PLACES.len()) as u8 + 1);
        for k in 0..n {
            let f = k as f32 / n as f32;
            let ease = 0.5 - (f * std::f32::consts::PI).cos() * 0.5;
            let bend = (f * 4.0).min((1.0 - f) * 4.0).clamp(0.0, 1.0);
            let i = self.track.len();
            let prop = (i.is_multiple_of(3) && self.dice.chance(0.7)).then(|| {
                let side = if self.dice.chance(0.5) { 1.0 } else { -1.0 };
                (*self.dice.pick(&place.props), side * self.dice.range(1.5, 3.4))
            });
            self.track.push(Seg { curve: curve * bend, y: base + climb * ease, prop });
        }
    }

    /// Toujours deux étapes d'avance.
    fn extend(&mut self) {
        let need = (self.at / SEG) as usize + STAGE * 2;
        while self.track.len() < need {
            let lvl = (self.track.len() / STAGE) as f32;
            let hard = (2.4 + lvl * 0.7).min(6.5);
            let curve =
                if self.dice.chance(0.25) { 0.0 } else { self.dice.range(1.0, hard) * if self.dice.chance(0.5) { 1.0 } else { -1.0 } };
            let climb = if self.dice.chance(0.35) { 0.0 } else { self.dice.range(-5_500.0, 5_500.0) };
            // Rester à peu près au niveau de la mer.
            let base = self.track.last().map_or(0.0, |s| s.y);
            let n = 60 + self.dice.index(80);
            self.pave(n, curve, if base + climb < -3_000.0 { climb.abs() } else { climb });
        }
    }

    fn car(&mut self, ahead: f32) -> Car {
        let kind = self.dice.index(self.others.len());
        Car {
            z: self.at + ahead * SEG,
            x: *self.dice.pick(&[-0.66, 0.0, 0.66]) + self.dice.range(-0.08, 0.08),
            pace: [0.22, 0.42, 0.3, 0.34][kind] * self.dice.range(0.9, 1.15),
            kind,
            passed: false,
            sway: self.dice.range(0.0, 6.0),
        }
    }

    fn seg(&self, i: usize) -> &Seg {
        &self.track[i.min(self.track.len() - 1)]
    }
    fn height(&self, z: f32) -> f32 {
        let (i, f) = ((z / SEG) as usize, (z / SEG).fract());
        self.seg(i).y + (self.seg(i + 1).y - self.seg(i).y) * f
    }

    fn drive(&mut self, pad: &Pad, out: &mut Out) {
        let gas = self.left > 0.0 && (pad.held(key::UP) || pad.held(key::A));
        let pct = self.speed / FAST;
        let push = if gas {
            FAST * 0.34 * (1.15 - pct)
        } else if pad.held(key::DOWN) || self.left <= 0.0 {
            -FAST * 0.8
        } else {
            -FAST * 0.17
        };
        self.speed = (self.speed + push * DT).clamp(0.0, FAST);
        let wild = self.x.abs() > 1.05;
        if wild && self.speed > FAST * 0.33 {
            self.speed -= FAST * 0.75 * DT;
        }
        let steer = pad.dx() * (pct * 2.0).min(1.0);
        self.lean += (steer - self.lean) * 0.14;
        let here = self.seg(((self.at + NOSE) / SEG) as usize).curve;
        self.x = (self.x + (steer * 1.9 * pct.max(0.25) - here * pct * pct * 0.29) * DT).clamp(-2.4, 2.4);
        self.turned += here * pct * DT;
        if (here.abs() > 2.5 && pct > 0.8 && steer * here > 0.0 || pad.held(key::DOWN) && pct > 0.5) && self.clock % 0.22 < DT {
            out.bip(Sound::Skid);
        }
        let before = (self.at / SEG) as usize;
        self.at += self.speed * DT;
        let after = (self.at / SEG) as usize;
        self.run.win((after - before) as u32 * 5, out);
        if wild && self.speed > 1_500.0 {
            let tint = if Self::place(self.run.level).name == "LE COL" { ink::WHITE } else { ink::TAN };
            let x = W as f32 / 2.0 + self.dice.range(-24.0, 24.0);
            self.fizz.burst(&mut self.dice, x, H as f32 - 12.0, 1, &[tint, ink::WHEAT], 50.0);
            // Un arbre ne se pousse pas.
            let i = ((self.at + NOSE) / SEG) as usize;
            let hit = (before + 4..=i + 1).any(|k| self.seg(k).prop.is_some_and(|(_, x)| (x - self.x).abs() < 0.42));
            if hit && self.crash <= 0.0 && self.speed > FAST * 0.2 {
                (self.speed, self.crash) = (FAST * 0.08, 0.7);
                self.x *= 0.8;
                out.bip(Sound::Crash);
                self.fizz.burst(&mut self.dice, W as f32 / 2.0, H as f32 - 30.0, 24, &[ink::GREEN, ink::BROWN, ink::LIME], 110.0);
            }
        }
        let level = (after / STAGE + 1).min(250) as u8;
        if level > self.run.level {
            self.run.level = level;
            let gain = (36.0 - level as f32 * 0.9).max(26.0);
            self.run.win(1_000 + self.left as u32 * 50, out);
            self.left += gain;
            self.news = 3.0;
            out.bip(Sound::Clear);
            let more = self.car(130.0);
            if self.cars.len() < 26 {
                self.cars.push(more);
            }
        }
        self.extend();
    }

    fn mingle(&mut self, out: &mut Out) {
        let mine = self.at + NOSE;
        for k in 0..self.cars.len() {
            let c = &mut self.cars[k];
            c.sway += DT;
            c.z += c.pace * FAST * DT;
            let x = c.x + if c.kind == 2 { (c.sway * 1.3).sin() * 0.12 } else { 0.0 };
            let gap = c.z - mine;
            let wide = if c.kind == 2 { 0.27 } else { 0.42 };
            if gap.abs() < SEG * 0.9 && (x - self.x).abs() < wide && self.crash <= 0.0 && self.speed > c.pace * FAST {
                // On ne passe pas à travers un tracteur.
                self.speed = c.pace * FAST * 0.5;
                self.crash = 0.6;
                c.z = mine + SEG;
                let kind = c.kind;
                out.bip(Sound::Crash);
                let bits: &[u8] =
                    [&[ink::GOLD, ink::HONEY][..], &[ink::WHEAT, ink::TAN], &[ink::PAPER, ink::WHITE], &[ink::PAPER, ink::SILVER]][kind];
                self.fizz.burst(&mut self.dice, W as f32 / 2.0, H as f32 - 40.0, 30, bits, 120.0);
            } else if gap < -SEG && !c.passed {
                c.passed = true;
                self.run.win(100, out);
                self.fizz.say(W as f32 / 2.0 + (x - self.x) * 90.0, H as f32 - 60.0, "+100", ink::LEMON);
                out.at(Sound::Pick, 0.9);
            }
            if gap < -SEG * 30.0 {
                let ahead = self.dice.range(110.0, 230.0);
                self.cars[k] = self.car(ahead);
            }
        }
    }
}

/// Un point de la route, vu d'ici : échelle, milieu, hauteur, demi-largeur.
fn project(x: f32, y: f32, z: f32) -> [f32; 4] {
    let k = DEPTH / z.max(0.01);
    [k, W as f32 / 2.0 + k * x * W as f32 / 2.0, HORIZON - k * y * TALL, k * ROAD * W as f32 / 2.0]
}

impl Game for Rally {
    fn step(&mut self, pad: &Pad, out: &mut Out) {
        self.clock += DT;
        self.fizz.step();
        self.news -= DT;
        if self.ready > 0.0 {
            let before = self.ready;
            self.ready -= DT;
            if before.ceil() != self.ready.ceil() {
                out.bip(if self.ready > 0.0 { Sound::Beep } else { Sound::Go });
            }
            return;
        }
        self.crash -= DT;
        let before = self.left;
        self.left -= DT;
        if self.left < 6.0 && self.left > 0.0 && before.ceil() != self.left.ceil() {
            out.bip(Sound::Beep);
        }
        self.drive(pad, out);
        self.mingle(out);
        self.hum -= DT;
        if self.hum <= 0.0 && self.left > 0.0 {
            self.hum = 0.1;
            out.at(Sound::Engine, 0.7 + self.speed / FAST * 1.1);
        }
        if self.left <= 0.0 && self.speed <= 1.0 {
            self.stopped += DT;
            self.run.over |= self.stopped > 1.6;
        }
    }

    fn draw(&self, c: &mut Canvas) {
        // Les couleurs glissent d'une étape à l'autre ; au loin, tout tire vers le ciel.
        let here = Self::place(self.run.level);
        let old = Self::place(self.run.level.saturating_sub(1));
        let f = if self.run.level > 1 { (1.0 - (self.news - 1.6) / 1.4).clamp(0.0, 1.0) } else { 1.0 };
        let blend = |a: u32, b: u32| mix(b, a, f);
        let sky = [blend(here.sky[0], old.sky[0]), blend(here.sky[1], old.sky[1])];
        let inks = [
            blend(here.grass[0], old.grass[0]),
            blend(here.grass[1], old.grass[1]),
            blend(here.road[0], old.road[0]),
            blend(here.road[1], old.road[1]),
            blend(here.rim[0], old.rim[0]),
            blend(here.rim[1], old.rim[1]),
            blend(here.line, old.line),
        ];
        for (k, rgb) in inks.into_iter().enumerate() {
            for fog in 0..4 {
                c.paint(ink::FREE + (k * 4 + fog) as u8, mix(rgb, sky[1], fog as f32 * 0.22));
            }
        }
        let vault = ink::FREE + 32;
        c.ramp(vault, 8, sky[0], sky[1]);
        c.paint(ink::FREE + 41, blend(here.hills[0], old.hills[0]));
        c.paint(ink::FREE + 42, blend(here.hills[1], old.hills[1]));
        c.sweep(BAR, HORIZON as i32 - BAR + 40, vault, 8);
        if here.night {
            let mut star = Dice::new(5);
            for _ in 0..60 {
                let (x, y) = (star.index(W as usize) as i32, BAR + star.index(80) as i32);
                c.set(x, y, if star.chance(0.3) { ink::WHITE } else { ink::LILAC });
            }
        }
        let sun = (W as f32 * 0.7 - self.turned * 9.0).rem_euclid(W as f32 + 80.0) - 40.0;
        c.disc(sun, 60.0, 14.0, if here.night { ink::PAPER } else { ink::LEMON });
        if here.night {
            c.disc(sun + 6.0, 56.0, 11.0, vault + 2);
        } else {
            c.ring(sun, 60.0, 16.0, ink::LEMON);
        }
        for (k, (drift, tall, tint)) in [(14.0, 24.0, ink::FREE + 41), (26.0, 13.0, ink::FREE + 42)].into_iter().enumerate() {
            for x in 0..W {
                let u = x as f32 + self.turned * drift;
                let bump = (u * 0.021 + k as f32 * 2.0).sin() * 0.5 + (u * 0.047).sin() * 0.3 + (u * 0.11).sin() * 0.08 + 0.6;
                let top = HORIZON - bump.max(0.05) * tall;
                c.rect(x, top as i32, 1, 40, tint);
            }
        }

        let base = (self.at / SEG) as usize;
        let part = (self.at / SEG).fract();
        let eye = self.height(self.at + NOSE) + EYE;
        let mut floor = H as f32;
        let (mut x, mut dx) = (0.0, -self.seg(base).curve * part);
        // Ce qu'il faut pour poser les dessins ensuite, du fond vers nous.
        let mut spots: Vec<([f32; 4], f32)> = Vec::with_capacity(AHEAD);
        c.within(0, BAR, W, H - BAR);
        for n in 0..AHEAD {
            let i = base + n;
            let (near, far) = (self.seg(i), self.seg(i + 1));
            let z = i as f32 * SEG - self.at;
            let a = project(x - self.x * ROAD, near.y - eye, z);
            let b = project(x + dx - self.x * ROAD, far.y - eye, z + SEG);
            x += dx;
            dx += near.curve;
            spots.push((a, floor));
            if z <= DEPTH * 100.0 {
                continue;
            }
            if b[2] >= a[2] || b[2] >= floor {
                continue;
            }
            let fog = (n * 4 / AHEAD) as u8;
            let band = (i / 3 % 2) as u8;
            let tint = |k: u8| ink::FREE + k * 4 + fog;
            let (top, low) = (b[2], a[2].min(floor));
            // Tout le tronçon est coupé à la même hauteur que ce qui le cache.
            let cut = |side: f32, wide: f32| {
                let at = |y: f32| {
                    let g = (y - b[2]) / (a[2] - b[2]);
                    let (cx, w) = (b[1] + (a[1] - b[1]) * g, b[3] + (a[3] - b[3]) * g);
                    (y, cx + w * (side - wide), cx + w * (side + wide))
                };
                (at(top), at(low))
            };
            c.rect(0, top.round() as i32, W, (low.round() - top.round()) as i32, tint(band));
            let (p, q) = cut(0.0, 1.12);
            c.slab(p, q, tint(4 + band));
            let (p, q) = cut(0.0, 1.0);
            c.slab(p, q, tint(2 + band));
            if i % STAGE < 4 && i >= STAGE {
                // La ligne d'étape, en damier.
                for k in 0..8 {
                    if (k + i as i32) % 2 == 0 {
                        let (p, q) = cut(-0.875 + k as f32 * 0.25, 0.125);
                        c.slab(p, q, tint(6));
                    }
                }
            } else if band == 0 {
                for side in [-0.33, 0.33] {
                    let (p, q) = cut(side, 0.018);
                    c.slab(p, q, tint(6));
                }
            }
            floor = top;
        }
        for n in (1..spots.len()).rev() {
            let i = base + n;
            let ([k, cx, y, w], clip) = spots[n];
            if k <= 0.0 || i as f32 * SEG - self.at < NOSE * 0.6 {
                continue;
            }
            c.within(0, BAR, W, clip.round() as i32 - BAR);
            if let Some((kind, off)) = self.seg(i).prop {
                c.paste(&self.props[kind], cx + w * off, y, k * ZOOM * 2.4, off < 0.0);
            }
            if i.is_multiple_of(STAGE) && i > 0 {
                c.paste(&self.arch, cx, y, w * 2.4 / self.arch.w as f32, false);
            }
            for car in self.cars.iter().filter(|c| (c.z / SEG) as usize == i) {
                let g = (car.z / SEG).fract();
                let next = spots.get(n + 1).map_or([k, cx, y, w], |s| s.0);
                let at = |j: usize| spots[n].0[j] + (next[j] - spots[n].0[j]) * g;
                let sway = if car.kind == 2 { (car.sway * 1.3).sin() * 0.12 } else { 0.0 };
                let art = &self.others[car.kind];
                let (px, py, k) = (at(1) + at(3) * (car.x + sway), at(2), at(0) * ZOOM);
                c.oval(px, py, art.w as f32 * k * 0.5, 2.5 * k, ink::DEEP);
                c.paste(art, px, py, k, false);
            }
        }
        c.whole();
        // Nous.
        let pct = self.speed / FAST;
        let shake = if pct > 0.05 {
            ((self.clock * (22.0 + pct * 20.0)).sin() * (0.4 + (self.x.abs() > 1.05) as i32 as f32 * 1.6)).round()
        } else {
            0.0
        };
        let spin = if self.crash > 0.0 { (self.crash * 40.0).sin() * 5.0 } else { 0.0 };
        let (cx, cy) = (W as f32 / 2.0 + self.lean * 8.0 + spin, H as f32 - 8.0 + shake);
        c.oval(W as f32 / 2.0 + self.lean * 8.0, H as f32 - 9.0, 29.0, 3.5, ink::DEEP);
        let pose = if self.lean < -0.35 {
            0
        } else if self.lean > 0.35 {
            2
        } else {
            1
        };
        c.paste(&self.mine[pose], cx, cy, 1.0, false);
        self.fizz.draw(c);

        // Le tableau de bord.
        let low = self.left < 8.0;
        let tint: &[u8] = if low && self.clock % 0.4 < 0.2 { &[ink::RED, ink::BLOOD] } else { &[ink::LEMON, ink::GOLD, ink::ORANGE] };
        c.title(W / 2, BAR + 6, &format!("{}", self.left.max(0.0).ceil() as i32), false, tint, ink::DEEP);
        c.shout(6, H - 14, &format!("{} km/h", (pct * 148.0) as i32), ink::PAPER);
        let done = (self.at / SEG) % STAGE as f32 / STAGE as f32;
        c.rect(W - 82, H - 13, 76, 7, ink::DEEP);
        c.rect(W - 81, H - 12, (done * 74.0) as i32, 5, ink::MINT);
        c.shout(W - 6 - crate::font::width(here.name, true), H - 25, here.name, ink::PAPER);
        if self.ready > 0.0 {
            for k in 0..3 {
                let on = self.ready.ceil() as i32 <= 3 - k;
                c.disc(136.0 + k as f32 * 24.0, 96.0, 10.0, ink::DEEP);
                c.disc(136.0 + k as f32 * 24.0, 96.0, 8.0, if on { ink::GOLD } else { ink::SLATE });
            }
            c.shout_mid(W / 2, 114, "Gardez ↑ enfoncé", ink::PAPER);
        } else if self.ready > -1.0 && self.at < SEG * 40.0 {
            super::banner(c, 86, "PARTEZ !", "");
        } else if self.left <= 0.0 {
            super::banner(c, 86, "TROP TARD", "Midi a sonné.");
        } else if self.news > 0.0 {
            super::banner(c, 60, here.name, "Temps ajouté !");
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
        let mine = self.at + NOSE;
        let near = self.cars.iter().filter(|c| c.z > mine && c.z < mine + SEG * 14.0 && (c.x - self.x).abs() < 0.6);
        let goal = match near.min_by(|a, b| a.z.total_cmp(&b.z)) {
            Some(c) if c.x > 0.0 => c.x - 0.75,
            Some(c) => c.x + 0.75,
            None => 0.0,
        };
        let side = goal - self.x;
        super::press(
            key::UP
                | if side > 0.08 {
                    key::RIGHT
                } else if side < -0.08 {
                    key::LEFT
                } else {
                    0
                },
        )
    }
    fn eye(&self) -> (f32, f32) {
        (160.0, 184.0)
    }
    fn skip(&mut self, level: u8) {
        self.run.level = level;
        self.at = (level as usize - 1) as f32 * STAGE as f32 * SEG;
        self.extend();
        for (k, car) in self.cars.iter_mut().enumerate() {
            car.z = self.at + (30.0 + k as f32 * 22.0) * SEG;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_throttle_reaches_the_next_stage() {
        let (mut g, mut out) = (Rally::new(3), Out::default());
        g.cars.clear();
        for _ in 0..60 * 45 {
            // Un pilote raisonnable : il reste au milieu.
            let side = if g.x > 0.1 {
                key::LEFT
            } else if g.x < -0.1 {
                key::RIGHT
            } else {
                0
            };
            g.step(&Pad { held: key::UP | side, ..Pad::default() }, &mut out);
        }
        assert!(g.run.level >= 2, "{} tronçons", g.at / SEG);
        assert!(g.x.abs() < 1.0);
    }

    #[test]
    fn without_petrol_noon_strikes() {
        let (mut g, mut out) = (Rally::new(3), Out::default());
        for _ in 0..60 * 60 {
            g.step(&Pad::default(), &mut out);
        }
        assert!(g.run.over);
    }
}
