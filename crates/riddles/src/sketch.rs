//! Dessins vectoriels des énigmes.
//!
//! Un générateur décrit son illustration avec quelques formes simples. Le client sait dessiner ces formes
//! une fois pour toutes : ajouter une famille d'énigmes ne demande donc aucun code d'affichage.

use serde::{Deserialize, Serialize};

/// Encres de la charte du jeu. Le client choisit la teinte exacte.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    None,
    Dark,
    Grey,
    Light,
    White,
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

impl Ink {
    /// Couleurs vives, faciles à distinguer entre elles.
    pub const VIVID: [Ink; 6] = [Ink::Red, Ink::Blue, Ink::Yellow, Ink::Green, Ink::Purple, Ink::Orange];

    pub fn name(self) -> &'static str {
        match self {
            Ink::None => "transparent",
            Ink::Dark => "noir",
            Ink::Grey => "gris",
            Ink::Light => "gris clair",
            Ink::White => "blanc",
            Ink::Red => "rouge",
            Ink::Orange => "orange",
            Ink::Yellow => "jaune",
            Ink::Green => "vert",
            Ink::Teal => "turquoise",
            Ink::Blue => "bleu",
            Ink::Purple => "violet",
            Ink::Pink => "rose",
        }
    }
}

pub type Pt = (f32, f32);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Op {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        fill: Ink,
        line: f32,
    },
    Circle {
        x: f32,
        y: f32,
        r: f32,
        fill: Ink,
        line: f32,
    },
    Poly {
        pts: Vec<Pt>,
        fill: Ink,
        line: f32,
    },
    /// Trait à bouts ronds.
    Line {
        pts: Vec<Pt>,
        width: f32,
        ink: Ink,
    },
    /// Texte centré sur (x, y). `size` est la hauteur du corps.
    Text {
        x: f32,
        y: f32,
        size: f32,
        ink: Ink,
        text: String,
    },
}

/// Dessin de `w` × `h` unités, origine en haut à gauche. Les contours (`line`) sont toujours sombres.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Sketch {
    pub w: f32,
    pub h: f32,
    pub ops: Vec<Op>,
}

impl Sketch {
    pub fn new(w: f32, h: f32) -> Self {
        Sketch { w, h, ops: Vec::new() }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Ink) -> &mut Self {
        self.ops.push(Op::Rect { x, y, w, h, r, fill, line: 3.0 });
        self
    }

    /// Rectangle sans contour.
    pub fn flat(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Ink) -> &mut Self {
        self.ops.push(Op::Rect { x, y, w, h, r, fill, line: 0.0 });
        self
    }

    pub fn circle(&mut self, x: f32, y: f32, r: f32, fill: Ink) -> &mut Self {
        self.ops.push(Op::Circle { x, y, r, fill, line: 3.0 });
        self
    }

    pub fn dot(&mut self, x: f32, y: f32, r: f32, fill: Ink) -> &mut Self {
        self.ops.push(Op::Circle { x, y, r, fill, line: 0.0 });
        self
    }

    pub fn poly(&mut self, pts: Vec<Pt>, fill: Ink) -> &mut Self {
        self.ops.push(Op::Poly { pts, fill, line: 3.0 });
        self
    }

    pub fn line(&mut self, pts: Vec<Pt>, width: f32, ink: Ink) -> &mut Self {
        self.ops.push(Op::Line { pts, width, ink });
        self
    }

    pub fn text(&mut self, x: f32, y: f32, size: f32, ink: Ink, text: impl Into<String>) -> &mut Self {
        self.ops.push(Op::Text { x, y, size, ink, text: text.into() });
        self
    }

    /// Flèche de `a` vers `b`.
    pub fn arrow(&mut self, a: Pt, b: Pt, width: f32, ink: Ink) -> &mut Self {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let (ux, uy) = (dx / len, dy / len);
        let head = width * 3.2;
        let base = (b.0 - ux * head, b.1 - uy * head);
        self.line(vec![a, base], width, ink);
        self.ops.push(Op::Poly {
            pts: vec![
                b,
                (base.0 - uy * head * 0.7, base.1 + ux * head * 0.7),
                (base.0 + uy * head * 0.7, base.1 - ux * head * 0.7),
            ],
            fill: ink,
            line: 0.0,
        });
        self
    }

    /// Une des formes du jeu, centrée, inscrite dans un cercle de rayon `r`, tournée de `turn` tours.
    pub fn shape(&mut self, shape: Shape, x: f32, y: f32, r: f32, turn: f32, fill: Ink) -> &mut Self {
        if shape == Shape::Circle {
            return self.circle(x, y, r * 0.9, fill);
        }
        let pts = shape
            .outline()
            .into_iter()
            .map(|(px, py)| {
                let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
                (x + (px * c - py * s) * r, y + (px * s + py * c) * r)
            })
            .collect();
        self.poly(pts, fill)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Circle,
    Square,
    Triangle,
    Star,
    Diamond,
    Hexagon,
    Cross,
    Heart,
}

impl Shape {
    pub const ALL: [Shape; 8] = [
        Shape::Circle,
        Shape::Square,
        Shape::Triangle,
        Shape::Star,
        Shape::Diamond,
        Shape::Hexagon,
        Shape::Cross,
        Shape::Heart,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Shape::Circle => "rond",
            Shape::Square => "carré",
            Shape::Triangle => "triangle",
            Shape::Star => "étoile",
            Shape::Diamond => "losange",
            Shape::Hexagon => "hexagone",
            Shape::Cross => "croix",
            Shape::Heart => "cœur",
        }
    }

    pub fn feminine(self) -> bool {
        matches!(self, Shape::Star | Shape::Cross)
    }

    /// « croix violette », « ronds verts ».
    pub fn described(self, ink: Ink, plural: bool) -> String {
        let mut color = match (ink, self.feminine()) {
            (Ink::Blue, true) => "bleue".to_string(),
            (Ink::Green, true) => "verte".to_string(),
            (Ink::Purple, true) => "violette".to_string(),
            _ => ink.name().to_string(),
        };
        let mut name = self.name().to_string();
        if plural {
            // « croix » finit déjà par un x, et « orange » reste invariable.
            if !name.ends_with('x') {
                name.push('s');
            }
            if ink != Ink::Orange {
                color.push('s');
            }
        }
        format!("{name} {color}")
    }

    fn outline(self) -> Vec<Pt> {
        let ring = |n: usize, start: f32| -> Vec<Pt> {
            (0..n)
                .map(|i| {
                    let a = start + i as f32 / n as f32 * std::f32::consts::TAU;
                    (a.sin(), -a.cos())
                })
                .collect()
        };
        match self {
            Shape::Circle => ring(32, 0.0),
            Shape::Square => vec![(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)],
            Shape::Triangle => vec![(0.0, -0.95), (0.95, 0.75), (-0.95, 0.75)],
            Shape::Star => ring(10, 0.0)
                .into_iter()
                .enumerate()
                .map(|(i, (x, y))| if i % 2 == 0 { (x, y) } else { (x * 0.48, y * 0.48) })
                .collect(),
            Shape::Diamond => vec![(0.0, -1.0), (0.7, 0.0), (0.0, 1.0), (-0.7, 0.0)],
            Shape::Hexagon => ring(6, 0.0),
            Shape::Cross => {
                let (a, b) = (0.32, 0.9);
                vec![
                    (-a, -b),
                    (a, -b),
                    (a, -a),
                    (b, -a),
                    (b, a),
                    (a, a),
                    (a, b),
                    (-a, b),
                    (-a, a),
                    (-b, a),
                    (-b, -a),
                    (-a, -a),
                ]
            }
            Shape::Heart => (0..28)
                .map(|i| {
                    let t = i as f32 / 28.0 * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3);
                    let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                    (x / 17.0, -y / 17.0)
                })
                .collect(),
        }
    }
}
