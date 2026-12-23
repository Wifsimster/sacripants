//! La toile : une petite image où chaque point porte un numéro de couleur, comme sur les machines d'autrefois.

use crate::font;

/// Un dessin écrit dans le code : une lettre par point, de « 0 » à « v » pour les trente-deux couleurs, un point pour rien.
pub type Art = &'static [&'static str];

/// Les couleurs de la maison, par leur nom.
pub mod ink {
    pub const BLACK: u8 = 0;
    pub const DEEP: u8 = 1;
    pub const PLUM: u8 = 2;
    pub const PURPLE: u8 = 3;
    pub const PINK: u8 = 4;
    pub const RED: u8 = 5;
    pub const BLOOD: u8 = 6;
    pub const ORANGE: u8 = 7;
    pub const GOLD: u8 = 8;
    pub const LEMON: u8 = 9;
    pub const PAPER: u8 = 10;
    pub const SKIN: u8 = 11;
    pub const TAN: u8 = 12;
    pub const BROWN: u8 = 13;
    pub const BARK: u8 = 14;
    pub const PINE: u8 = 15;
    pub const GREEN: u8 = 16;
    pub const LIME: u8 = 17;
    pub const TEAL: u8 = 18;
    pub const NAVY: u8 = 19;
    pub const BLUE: u8 = 20;
    pub const SKY: u8 = 21;
    pub const ICE: u8 = 22;
    pub const WHITE: u8 = 23;
    pub const SILVER: u8 = 24;
    pub const GREY: u8 = 25;
    pub const LEAD: u8 = 26;
    pub const SLATE: u8 = 27;
    pub const MINT: u8 = 28;
    pub const LILAC: u8 = 29;
    pub const HONEY: u8 = 30;
    pub const WHEAT: u8 = 31;
    /// Les huit gris du Minitel, du noir au blanc.
    pub const GREYS: u8 = 32;
    /// À partir d'ici, chacun mélange les siennes.
    pub const FREE: u8 = 64;
}

const HOUSE: [u32; 32] = [
    0x0b0614, 0x2a0b36, 0x43154f, 0x7b3fa0, 0xe06aa0, 0xf2413f, 0x9c1f3c, 0xff8a2a, 0xffc22e, 0xfff08a, 0xfff8e2, 0xf6c094, 0xc77f5a,
    0x7a4426, 0x43241c, 0x1f5a3a, 0x3fa34d, 0x9be25a, 0x1fa08c, 0x1b2a6b, 0x2f6be0, 0x58b8ff, 0xc0f0ff, 0xffffff, 0xc2c6d8, 0x8489a6,
    0x4c4f6e, 0x2c2e48, 0x7ff0c0, 0xc79bff, 0xd9921a, 0xd8b070,
];

/// Rien : ce numéro-là laisse voir ce qu'il y a dessous.
pub const CLEAR: u8 = 255;

/// La trame de Bayer : de quoi mêler deux couleurs sans en inventer une troisième.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    px: Vec<u8>,
    pal: [u32; 256],
    /// Rien ne se dessine hors de ce cadre : gauche, haut, droite, bas.
    clip: [i32; 4],
}

/// Comment poser un dessin.
#[derive(Clone, Copy)]
pub struct Pose {
    pub flip: bool,
    pub down: bool,
    pub scale: f32,
    /// Tout d'une seule couleur : une ombre, ou un éclair.
    pub flat: Option<u8>,
    /// Cerné de cette couleur, d'un point : nos dessins ne portent pas leur contour.
    pub edge: Option<u8>,
    /// Une couleur pour une autre.
    pub swap: &'static [(u8, u8)],
}

impl Default for Pose {
    fn default() -> Self {
        Self { flip: false, down: false, scale: 1.0, flat: None, edge: None, swap: &[] }
    }
}

/// Le numéro de couleur d'une lettre, ou rien.
pub fn shade(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'v' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// Largeur et hauteur d'un dessin.
pub fn size(art: Art) -> (i32, i32) {
    (art.first().map_or(0, |r| r.len() as i32), art.len() as i32)
}

pub fn mix(a: u32, b: u32, f: f32) -> u32 {
    let part = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * f.clamp(0.0, 1.0)).round() as u32) << s
    };
    part(16) | part(8) | part(0)
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        let mut pal = [0; 256];
        pal[..32].copy_from_slice(&HOUSE);
        // Le vieux tube noir et blanc tire un peu sur le bleu.
        for (k, v) in [0x07090d, 0x4a5160, 0x646c7d, 0x7d8697, 0x979fae, 0xb0b8c5, 0xcdd3dc, 0xf4f7fb].into_iter().enumerate() {
            pal[ink::GREYS as usize + k] = v;
        }
        Self { w, h, px: vec![0; (w * h) as usize], pal, clip: [0, 0, w, h] }
    }

    /// Une feuille transparente, pour y peindre un dessin que l'on collera ailleurs.
    pub fn blank(w: i32, h: i32) -> Self {
        let mut c = Self::new(w, h);
        c.clear(CLEAR);
        c
    }

    pub fn paint(&mut self, k: u8, rgb: u32) {
        self.pal[k as usize] = rgb;
    }
    /// Un dégradé de `n` couleurs à partir du numéro `k`.
    pub fn ramp(&mut self, k: u8, n: u8, from: u32, to: u32) {
        for i in 0..n {
            self.pal[k as usize + i as usize] = mix(from, to, i as f32 / (n.max(2) - 1) as f32);
        }
    }
    pub fn rgb(&self, k: u8) -> u32 {
        self.pal[k as usize]
    }

    /// Ne dessine plus que là-dedans, jusqu'à `whole`.
    pub fn within(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.clip = [x.max(0), y.max(0), (x + w).min(self.w), (y + h).min(self.h)];
    }
    pub fn whole(&mut self) {
        self.clip = [0, 0, self.w, self.h];
    }
    /// Resserre encore le cadre, et rend l'ancien : on le remet avec `loosen`.
    pub fn tighten(&mut self, x: i32, y: i32, w: i32, h: i32) -> [i32; 4] {
        let [l, t, r, b] = self.clip;
        self.clip = [x.max(l), y.max(t), (x + w).min(r), (y + h).min(b)];
        [l, t, r, b]
    }
    pub fn loosen(&mut self, old: [i32; 4]) {
        self.clip = old;
    }

    pub fn clear(&mut self, c: u8) {
        self.px.fill(c);
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) { self.px[(y * self.w + x) as usize] } else { 0 }
    }
    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        let [l, t, r, b] = self.clip;
        if x >= l && x < r && y >= t && y < b {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        let [l, t, r, b] = self.clip;
        let (x0, x1) = (x.max(l), (x + w).min(r));
        if x0 >= x1 {
            return;
        }
        for j in y.max(t)..(y + h).min(b) {
            let row = (j * self.w) as usize;
            self.px[row + x0 as usize..row + x1 as usize].fill(c);
        }
    }
    /// Un cadre d'un point d'épaisseur.
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
    /// Un relief : clair en haut à gauche, sombre en bas à droite.
    pub fn bevel(&mut self, x: i32, y: i32, w: i32, h: i32, lit: u8, dark: u8) {
        self.rect(x, y, w - 1, 1, lit);
        self.rect(x, y, 1, h - 1, lit);
        self.rect(x, y + h - 1, w, 1, dark);
        self.rect(x + w - 1, y, 1, h, dark);
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).clamp(1, 4000);
        for k in 0..=n {
            let f = k as f32 / n as f32;
            self.set(x0 + ((x1 - x0) as f32 * f).round() as i32, y0 + ((y1 - y0) as f32 * f).round() as i32, c);
        }
    }
    pub fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u8) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            let v = (y as f32 + 0.5 - cy) / ry.max(0.1);
            if v.abs() < 1.0 {
                let half = (1.0 - v * v).sqrt() * rx;
                let (a, b) = ((cx - half).round() as i32, (cx + half).round() as i32);
                self.rect(a, y, b - a, 1, c);
            }
        }
    }
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: u8) {
        self.oval(cx, cy, r, r, c);
    }
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, c: u8) {
        let n = (r * 7.0) as i32 + 8;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            self.set((cx + a.cos() * r).floor() as i32, (cy + a.sin() * r).floor() as i32, c);
        }
    }
    /// Un trapèze entre deux lignes : c'est ainsi que l'on fait des routes.
    pub fn slab(&mut self, (y0, l0, r0): (f32, f32, f32), (y1, l1, r1): (f32, f32, f32), c: u8) {
        let (a, b) = (y0.round() as i32, y1.round() as i32);
        for y in a..b {
            let f = (y as f32 + 0.5 - y0) / (y1 - y0).max(0.01);
            let (l, r) = ((l0 + (l1 - l0) * f).round() as i32, (r0 + (r1 - r0) * f).round() as i32);
            self.rect(l, y, r - l, 1, c);
        }
    }
    /// Sème des points selon la trame ; `level` de 0 (rien) à 16 (plein).
    pub fn veil(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8, level: u8) {
        for j in y.max(0)..(y + h).min(self.h) {
            for i in x.max(0)..(x + w).min(self.w) {
                if BAYER[j as usize & 3][i as usize & 3] < level {
                    self.set(i, j, c);
                }
            }
        }
    }
    /// Un fond qui passe d'une couleur du dégradé à la suivante, ligne à ligne, en trame.
    pub fn sweep(&mut self, y: i32, h: i32, from: u8, n: u8) {
        for j in 0..h {
            let v = j as f32 / h.max(1) as f32 * (n - 1) as f32;
            let (k, f) = (v as u8, (v.fract() * 16.0) as u8);
            self.rect(0, y + j, self.w, 1, from + k);
            self.veil(0, y + j, self.w, 1, from + (k + 1).min(n - 1), f);
        }
    }

    pub fn draw(&mut self, art: Art, x: i32, y: i32) {
        self.stamp(art, x as f32, y as f32, Pose::default());
    }
    /// Un personnage : cerné de sombre, tourné vers la gauche ou non, posé par le milieu de ses pieds.
    pub fn stand(&mut self, art: Art, x: f32, y: f32, flip: bool) {
        self.put(art, x, y, Pose { flip, edge: Some(ink::DEEP), ..Pose::default() });
    }
    /// Pose un dessin par le milieu de sa dernière ligne.
    pub fn put(&mut self, art: Art, x: f32, y: f32, how: Pose) {
        let (w, h) = size(art);
        self.stamp(art, x - w as f32 * how.scale / 2.0, y - h as f32 * how.scale, how);
    }
    /// Pose un dessin, coin en haut à gauche.
    pub fn stamp(&mut self, art: Art, x: f32, y: f32, how: Pose) {
        let (w, h) = size(art);
        if let Some(edge) = how.edge {
            let flat = Pose { edge: None, flat: Some(edge), ..how };
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                self.stamp(art, x.round() + dx, y.round() + dy, flat);
            }
        }
        let k = how.scale;
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        let (wide, tall) = ((w as f32 * k).round() as i32, (h as f32 * k).round() as i32);
        if wide <= 0 || tall <= 0 {
            return;
        }
        let [l, t, r, b] = self.clip;
        for j in (t - y0).max(0)..tall.min(b - y0) {
            let v = (((j as f32 + 0.5) / k) as i32).min(h - 1);
            let row = art[if how.down { h - 1 - v } else { v } as usize].as_bytes();
            for i in (l - x0).max(0)..wide.min(r - x0) {
                let u = (((i as f32 + 0.5) / k) as i32).min(w - 1);
                let Some(c) = row.get(if how.flip { w - 1 - u } else { u } as usize).and_then(|b| shade(*b)) else { continue };
                let c = how.flat.unwrap_or_else(|| how.swap.iter().find(|s| s.0 == c).map_or(c, |s| s.1));
                self.px[((y0 + j) * self.w + x0 + i) as usize] = c;
            }
        }
    }

    /// Colle une autre feuille, par le milieu de son bas, à n'importe quelle taille.
    pub fn paste(&mut self, src: &Canvas, x: f32, y: f32, k: f32, flip: bool) {
        let (wide, tall) = ((src.w as f32 * k).round() as i32, (src.h as f32 * k).round() as i32);
        let (x0, y0) = ((x - src.w as f32 * k / 2.0).round() as i32, (y - src.h as f32 * k).round() as i32);
        let [l, t, r, b] = self.clip;
        for j in (t - y0).max(0)..tall.min(b - y0) {
            let v = (((j as f32 + 0.5) / k) as i32).min(src.h - 1);
            for i in (l - x0).max(0)..wide.min(r - x0) {
                let u = (((i as f32 + 0.5) / k) as i32).min(src.w - 1);
                let c = src.px[(v * src.w + if flip { src.w - 1 - u } else { u }) as usize];
                if c != CLEAR {
                    self.px[((y0 + j) * self.w + x0 + i) as usize] = c;
                }
            }
        }
    }
    /// Une fenêtre sur une autre toile, point pour point, avec ses couleurs à elle (de `FREE` à 127).
    pub fn window(&mut self, src: &Canvas, (sx, sy): (i32, i32), x: i32, y: i32, w: i32, h: i32) {
        let own = ink::FREE as usize..128;
        self.pal[own.clone()].copy_from_slice(&src.pal[own]);
        for j in 0..h {
            for i in 0..w {
                self.set(x + i, y + j, src.get(sx + i, sy + j));
            }
        }
    }
    /// Cerne tout ce qui est peint sur une feuille transparente.
    pub fn edge(mut self, c: u8) -> Self {
        let old = self.px.clone();
        let at = |x: i32, y: i32| (0..self.w).contains(&x) && (0..self.h).contains(&y) && old[(y * self.w + x) as usize] != CLEAR;
        for y in 0..self.h {
            for x in 0..self.w {
                if !at(x, y) && (at(x - 1, y) || at(x + 1, y) || at(x, y - 1) || at(x, y + 1)) {
                    self.px[(y * self.w + x) as usize] = c;
                }
            }
        }
        self
    }

    // -------------------------------------------------------------- le texte

    /// Écrit, et rend la largeur. `y` : le haut des capitales.
    pub fn text(&mut self, x: i32, y: i32, text: &str, c: u8) -> i32 {
        self.write(x, y, text, c, false)
    }
    pub fn bold(&mut self, x: i32, y: i32, text: &str, c: u8) -> i32 {
        self.write(x, y, text, c, true)
    }
    fn write(&mut self, x: i32, y: i32, text: &str, c: u8, bold: bool) -> i32 {
        let mut at = x;
        for ch in text.chars() {
            at += font::each(ch, bold, |i, j| self.set(at + i, y + j, c)) + 1;
        }
        at - x - 1
    }
    /// Gras, bordé de sombre : se lit sur n'importe quoi.
    pub fn shout(&mut self, x: i32, y: i32, text: &str, c: u8) -> i32 {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, 1), (0, 2), (1, 2)] {
            self.bold(x + dx, y + dy, text, ink::DEEP);
        }
        self.bold(x, y, text, c)
    }
    /// Les trois mêmes, centrés sur `x`.
    pub fn text_mid(&mut self, x: i32, y: i32, text: &str, c: u8) {
        self.text(x - font::width(text, false) / 2, y, text, c);
    }
    pub fn bold_mid(&mut self, x: i32, y: i32, text: &str, c: u8) {
        self.bold(x - font::width(text, true) / 2, y, text, c);
    }
    pub fn shout_mid(&mut self, x: i32, y: i32, text: &str, c: u8) {
        self.shout(x - font::width(text, true) / 2, y, text, c);
    }
    /// Calé à droite.
    pub fn bold_end(&mut self, x: i32, y: i32, text: &str, c: u8) {
        self.bold(x - font::width(text, true), y, text, c);
    }

    /// De grandes lettres lissées, bordées, avec un dégradé de haut en bas : `fill` va du haut au bas de la lettre.
    pub fn title(&mut self, cx: i32, y: i32, text: &str, twice: bool, fill: &[u8], edge: u8) {
        let mask = font::large(text, twice);
        let x = cx - mask.w / 2;
        for (i, j) in mask.dots() {
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (0, 2), (1, 2), (-1, 2)] {
                self.set(x + i + dx, y + j + dy, edge);
            }
        }
        for (i, j) in mask.dots() {
            let k = j.max(0) as usize * fill.len() / mask.body as usize;
            self.set(x + i, y + j, fill[k.min(fill.len() - 1)]);
        }
    }

    /// L'image, prête pour la carte graphique : rouge, vert, bleu, opacité.
    pub fn rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.px.len() * 4);
        for p in &self.px {
            let [_, r, g, b] = self.pal[*p as usize].to_be_bytes();
            out.extend([r, g, b, 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leaves_the_canvas() {
        let mut c = Canvas::new(40, 30);
        c.rect(-10, -10, 500, 500, 3);
        c.disc(39.0, 0.0, 60.0, 4);
        c.line(-50, -50, 900, 40, 5);
        c.title(20, -5, "ÉÀ!", true, &[7, 8], 1);
        c.stamp(&["12", "34"], -3.0, 25.0, Pose { scale: 9.5, flip: true, ..Pose::default() });
        c.slab((-9.0, -9.0, 400.0), (90.0, 3.0, 5.0), 2);
        c.within(5, 5, 10, 10);
        c.clear(0);
        c.rect(0, 0, 40, 30, 9);
        assert_eq!((c.get(4, 5), c.get(5, 5), c.get(14, 14), c.get(15, 15)), (0, 9, 9, 0));
        let mut out = vec![];
        c.rgba(&mut out);
        assert_eq!(out.len(), 40 * 30 * 4);
    }
}
