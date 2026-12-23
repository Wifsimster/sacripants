//! Les images de la toile : toutes dessinées ici, toutes animées, c'était l'époque.

use crate::canvas::{Art, Canvas, Pose, ink};
use crate::{Town, art, font};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gif {
    /// La puce rouge brillante.
    Dot,
    New,
    Mail,
    Digger,
    Panel,
    Hen,
    Dance,
    Globe,
    Flame,
    Egg,
    Lulu,
    Webcam,
    Fish,
    Mayor,
    Cube,
    Sheep,
    /// Un bouton de 88 points sur 31.
    Badge(u8),
}

/// Ce que disent les petits boutons du bas des pages.
const BADGES: [(&str, &str, u8, u8); 8] = [
    ("Nautilune", "TOUT DE SUITE !", ink::TEAL, ink::WHITE),
    ("Fait main", "au bloc-notes", ink::NAVY, ink::LEMON),
    ("640 × 480", "sinon tant pis", ink::BLOOD, ink::WHITE),
    ("Site garanti", "sans cadres", ink::PINE, ink::LEMON),
    ("Prix de l'œuf", "d'or 1997", ink::HONEY, ink::DEEP),
    ("16 couleurs", "et fier de l'être", ink::PURPLE, ink::WHITE),
    ("Anneau", "des poules", ink::RED, ink::LEMON),
    ("Déposez", "vos miettes ici", ink::BARK, ink::PAPER),
];

impl Gif {
    pub fn size(self) -> (i32, i32) {
        match self {
            Gif::Dot => (9, 9),
            Gif::New => (38, 13),
            Gif::Mail => (34, 26),
            Gif::Digger => (58, 44),
            Gif::Panel => (44, 40),
            Gif::Hen => (40, 40),
            Gif::Dance => (190, 40),
            Gif::Globe => (44, 44),
            Gif::Flame => (20, 30),
            Gif::Egg => (34, 34),
            Gif::Lulu | Gif::Mayor => (76, 88),
            Gif::Webcam => (240, 150),
            Gif::Fish => (72, 40),
            Gif::Cube => (56, 60),
            Gif::Sheep => (56, 40),
            Gif::Badge(_) => (88, 31),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Gif::Dot => "puce_rouge",
            Gif::New => "nouveau",
            Gif::Mail => "enveloppe_qui_vole",
            Gif::Digger => "monsieur_travaux",
            Gif::Panel => "attention",
            Gif::Hen => "poule_qui_danse",
            Gif::Dance => "poules_qui_dansent",
            Gif::Globe => "terre_qui_tourne",
            Gif::Flame => "flamme",
            Gif::Egg => "oeuf_final_v2",
            Gif::Lulu => "moi_a_la_plage",
            Gif::Webcam => "statue_en_direct",
            Gif::Fish => "poisson_frais",
            Gif::Mayor => "portrait_officiel",
            Gif::Cube => "cube_3d",
            Gif::Sheep => "mouton",
            Gif::Badge(_) => "bouton",
        }
    }
}

/// Pose un dessin au milieu d'une boîte, par les pieds.
fn stand(c: &mut Canvas, a: Art, x: i32, y: i32, (w, h): (i32, i32), scale: f32, flip: bool, hop: i32) {
    c.put(a, (x + w / 2) as f32, (y + h - 1 - hop) as f32, Pose { flip, scale, edge: Some(ink::DEEP), ..Pose::default() });
}

pub fn draw(c: &mut Canvas, gif: Gif, x: i32, y: i32, t: f32, town: &Town) {
    let (w, h) = gif.size();
    let frame = |fps: f32, n: usize| (t * fps) as usize % n;
    match gif {
        Gif::Dot => {
            c.disc(x as f32 + 4.0, y as f32 + 4.0, 4.0, ink::BLOOD);
            c.disc(x as f32 + 3.8, y as f32 + 3.6, 3.0, ink::RED);
            c.rect(x + 2, y + 1, 2, 2, ink::WHITE);
        }
        Gif::New => {
            let bow = [ink::RED, ink::ORANGE, ink::GREEN, ink::BLUE, ink::PURPLE];
            c.rect(x, y, w, h - 1, bow[frame(4.0, 5)]);
            c.frame(x, y, w, h - 1, ink::LEMON);
            c.bold_mid(x + w / 2, y + 3, "NOUV.!", ink::WHITE);
        }
        Gif::Mail => {
            let up = [0, 2, 4, 2][frame(5.0, 4)];
            let y = y + 5 - up;
            for (side, f) in [(x, 1), (x + 26, -1)] {
                let lift = if frame(5.0, 4) % 2 == 0 { 0 } else { 5 };
                for k in 0..4 {
                    c.rect(side + if f == 1 { k } else { 4 - k }, y + 3 + lift + k, 4, 2, ink::ICE);
                }
            }
            c.rect(x + 6, y + 3, 22, 15, ink::PAPER);
            c.frame(x + 6, y + 3, 22, 15, ink::DEEP);
            c.line(x + 7, y + 4, x + 17, y + 12, ink::TAN);
            c.line(x + 26, y + 4, x + 16, y + 12, ink::TAN);
            c.draw(art::HEART, x + 13, y + 8);
        }
        Gif::Digger => {
            let down = frame(3.0, 2) == 1;
            // Le tas, le bonhomme, et la pioche.
            c.slab((y as f32 + 30.0, x as f32 + 8.0, x as f32 + 16.0), (y as f32 + 42.0, x as f32, x as f32 + 28.0), ink::BROWN);
            c.rect(x + 34, y + 34, 5, 8, ink::NAVY);
            c.rect(x + 42, y + 34, 5, 8, ink::NAVY);
            c.rect(x + 33, y + 18, 15, 17, ink::ORANGE);
            c.rect(x + 33, y + 24, 15, 2, ink::LEMON);
            c.disc(x as f32 + 40.0, y as f32 + 13.0, 6.0, ink::SKIN);
            c.oval(x as f32 + 40.0, y as f32 + 9.0, 8.0, 4.0, ink::GOLD);
            c.rect(x + 31, y + 9, 18, 2, ink::HONEY);
            c.rect(x + 36, y + 13, 1, 2, ink::BLACK);
            let (tx, ty) = if down { (x + 15, y + 30) } else { (x + 18, y + 6) };
            for k in 0..2 {
                c.line(x + 40, y + 22 + k, tx, ty + k, ink::BARK);
            }
            if down {
                c.line(tx - 1, ty - 6, tx + 3, ty + 5, ink::SLATE);
                c.line(tx, ty - 6, tx + 4, ty + 5, ink::GREY);
                for (i, j) in [(6, 22), (22, 20), (2, 28)] {
                    c.rect(x + i, y + j, 2, 2, ink::TAN);
                }
            } else {
                c.line(tx - 8, ty + 4, tx + 6, ty - 4, ink::SLATE);
                c.line(tx - 8, ty + 5, tx + 6, ty - 3, ink::GREY);
            }
        }
        Gif::Panel => {
            let lit = frame(2.0, 2) == 0;
            for k in 0..36 {
                let half = k * 21 / 36;
                c.rect(x + 22 - half, y + 2 + k, half * 2 + 1, 1, ink::BLACK);
                if k > 4 && k < 33 {
                    let half = half - 3;
                    c.rect(x + 22 - half, y + 2 + k, (half * 2 + 1).max(0), 1, if lit { ink::GOLD } else { ink::HONEY });
                }
            }
            c.rect(x + 20, y + 14, 5, 12, ink::BLACK);
            c.rect(x + 20, y + 29, 5, 4, ink::BLACK);
        }
        Gif::Hen => stand(c, art::HEN[frame(5.0, 2)], x, y, (w, h), 2.0, frame(2.5, 2) == 1, [0, 3][frame(5.0, 2)]),
        Gif::Dance => {
            for k in 0..5 {
                let f = (frame(5.0, 2) + k) % 2;
                stand(c, art::HEN[f], x + k as i32 * 38, y, (38, h), 2.0, (frame(1.25, 2) + k) % 2 == 1, f as i32 * 4);
            }
        }
        Gif::Globe => globe(c, x, y, w, t),
        Gif::Flame => {
            for j in 0..h {
                let f = j as f32 / h as f32;
                let wave = ((t * 9.0 + j as f32 * 0.45).sin() * 2.4 * (1.0 - f)).round() as i32;
                let half = ((f * 1.25).min(1.0).powf(0.8) * 8.0 * (1.0 - ((f - 0.8).max(0.0) * 3.0))) as i32;
                for (cut, tint) in [(0, ink::RED), (3, ink::ORANGE), (5, ink::LEMON)] {
                    let half = half - cut;
                    if half > 0 {
                        c.rect(x + w / 2 + wave - half, y + j, half * 2, 1, tint);
                    }
                }
            }
        }
        Gif::Egg => {
            // Il remue, il se fend, et puis il recommence.
            let step = frame(2.0, 10);
            let lean = if (3..7).contains(&step) { [-2, 2][step % 2] } else { 0 };
            let (cx, cy) = ((x + 17 + lean) as f32, y as f32 + 19.0);
            if step >= 7 {
                stand(c, art::CHICK, x, y, (w, h - 9), 2.0, false, 0);
            }
            c.oval(cx, cy, 12.0, 14.0, ink::DEEP);
            c.oval(cx, cy, 11.0, 13.0, ink::PAPER);
            c.oval(cx - 3.0, cy - 4.0, 4.0, 5.0, ink::WHITE);
            if step >= 5 {
                for k in 0..5 {
                    c.line(cx as i32 - 11 + k * 5, y + 17 + k % 2 * 4, cx as i32 - 6 + k * 5, y + 21 - k % 2 * 4, ink::DEEP);
                }
            }
            if step >= 7 {
                c.oval(cx, cy - 9.0, 13.0, 7.0, ink::GREEN);
                stand(c, art::CHICK, x, y, (w, h - 13), 2.0, false, 0);
            }
        }
        Gif::Lulu => {
            // La photo de vacances, passée au scanner un peu de travers.
            c.rect(x, y, w, h, ink::WHITE);
            c.rect(x + 4, y + 4, w - 8, 40, ink::SKY);
            c.disc((x + 60) as f32, (y + 16) as f32, 7.0, ink::LEMON);
            c.rect(x + 4, y + 40, w - 8, 12, ink::BLUE);
            c.veil(x + 4, y + 40, w - 8, 12, ink::ICE, 3);
            c.rect(x + 4, y + 52, w - 8, 22, ink::WHEAT);
            c.put(art::KID[0], (x + 30) as f32, (y + 70) as f32, Pose { scale: 2.0, edge: Some(ink::DEEP), ..Pose::default() });
            stand(c, art::HEN_SIDE[frame(2.0, 2)], x + 42, y, (28, 72), 1.0, false, 0);
            c.text_mid(x + w / 2, y + 77, "Moi et Paulette", ink::SLATE);
        }
        Gif::Mayor => {
            c.rect(x, y, w, h, ink::HONEY);
            c.bevel(x, y, w, h, ink::LEMON, ink::BROWN);
            c.rect(x + 5, y + 5, w - 10, h - 10, ink::PINE);
            c.veil(x + 5, y + 5, w - 10, h - 10, ink::GREEN, 5);
            let (cx, cy) = ((x + 38) as f32, y as f32);
            let old = c.tighten(x + 5, y + 5, w - 10, h - 10);
            c.oval(cx, cy + 82.0, 28.0, 25.0, ink::DEEP);
            // L'écharpe, la moustache, et toute la dignité possible.
            for k in 0..9 {
                let tint = [ink::BLUE, ink::WHITE, ink::RED][k as usize / 3];
                c.line(x + 18 + k, y + 58, x + 50 + k, y + 84, tint);
            }
            c.disc(cx, cy + 40.0, 17.0, ink::SKIN);
            c.oval(cx, cy + 25.0, 14.0, 5.0, ink::SKIN);
            for s in [-1.0, 1.0] {
                c.disc(cx + s * 16.0, cy + 36.0, 5.0, ink::SILVER);
                c.disc(cx + s * 6.5, cy + 36.0, 2.0, ink::BLACK);
                c.oval(cx + s * 7.0, cy + 49.0, 7.0, 3.0, ink::SILVER);
            }
            // De temps en temps, il cligne : la secrétaire dit que c'est un bug.
            if t % 4.0 < 0.2 {
                c.rect(cx as i32 - 10, y + 33, 20, 6, ink::SKIN);
                c.rect(cx as i32 - 9, y + 36, 5, 1, ink::BROWN);
                c.rect(cx as i32 + 4, y + 36, 5, 1, ink::BROWN);
            }
            c.oval(cx, cy + 43.0, 4.0, 3.0, ink::PINK);
            c.loosen(old);
        }
        Gif::Webcam => webcam(c, x, y, (w, h), t, town),
        Gif::Fish => {
            c.rect(x, y, w, h, ink::NAVY);
            c.bevel(x, y, w, h, ink::SKY, ink::DEEP);
            for k in 0..6 {
                let rise = (t * 9.0 + k as f32 * 7.0) % 34.0;
                c.ring((x + 8 + k * 11) as f32, y as f32 + 36.0 - rise, 1.0 + (k % 2) as f32, ink::SKY);
            }
            let swim = (t * 1.6).sin() * 12.0;
            c.put(art::FISH, (x + 36) as f32 + swim, (y + 28) as f32, Pose { scale: 2.0, flip: (t * 1.6).cos() > 0.0, ..Pose::default() });
        }
        Gif::Cube => cube(c, x, y, t),
        Gif::Sheep => stand(c, art::EWE[frame(3.0, 2)], x, y, (w, h), 2.0, frame(0.5, 2) == 1, 0),
        Gif::Badge(k) => {
            let (top, low, back, front) = BADGES[k as usize % BADGES.len()];
            c.rect(x, y, w, h, back);
            c.bevel(x, y, w, h, ink::WHITE, ink::BLACK);
            c.bevel(x + 1, y + 1, w - 2, h - 2, ink::SILVER, ink::SLATE);
            c.bold_mid(x + w / 2, y + 7, top, front);
            let low = if font::width(low, false) > w - 6 { "…" } else { low };
            if k != 0 || t % 1.2 < 0.8 {
                c.text_mid(x + w / 2, y + 18, low, front);
            }
        }
    }
}

/// La Terre, telle que tout le monde l'avait mise sur sa page.
fn globe(c: &mut Canvas, x: i32, y: i32, w: i32, t: f32) {
    let r = w as f32 / 2.0 - 1.0;
    for j in 0..w {
        for i in 0..w {
            let (u, v) = ((i as f32 + 0.5 - w as f32 / 2.0) / r, (j as f32 + 0.5 - w as f32 / 2.0) / r);
            let d = u * u + v * v;
            if d > 1.0 {
                continue;
            }
            let z = (1.0 - d).sqrt();
            let lon = u.atan2(z) - (t * 1.4 * 8.0).floor() / 8.0;
            let land = (lon * 2.0).sin() * (v * 3.1 + 0.6).cos() + (lon * 3.0 + v * 4.0).sin() * 0.6 + (lon * 5.0 - v * 6.0).cos() * 0.3;
            let light = z * 0.75 - u * 0.4 - v * 0.4;
            let tint = if v.abs() > 0.88 {
                ink::WHITE
            } else if land > 0.35 {
                if light > 0.5 { ink::LIME } else { ink::GREEN }
            } else if light > 0.95 {
                ink::ICE
            } else if light > 0.45 {
                ink::SKY
            } else if light > 0.05 {
                ink::BLUE
            } else {
                ink::NAVY
            };
            c.set(x + i, y + j, tint);
        }
    }
}

/// Un cube qui tourne, en fil de fer rempli : trois faces au plus.
fn cube(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let turn = (t * 0.8) % std::f32::consts::FRAC_PI_2;
    let at = |a: f32, h: f32| (x as f32 + 28.0 + a.cos() * 26.0, y as f32 + 20.0 + a.sin() * 9.0 + h);
    let q = std::f32::consts::FRAC_PI_2;
    let corner: Vec<f32> = (0..4).map(|k| turn + k as f32 * q).collect();
    let side = (t * 0.8 / q) as usize;
    let tints = [ink::RED, ink::BLUE, ink::ORANGE, ink::GREEN];
    // Le dessus, ligne à ligne.
    for j in 0..40 {
        for i in 0..56 {
            let (u, v) = ((i as f32 - 28.0) / 26.0, (j as f32 - 20.0) / 9.0);
            let (a, b) = (u * (turn + q / 2.0).cos() + v * (turn + q / 2.0).sin(), v * (turn + q / 2.0).cos() - u * (turn + q / 2.0).sin());
            let k = std::f32::consts::FRAC_1_SQRT_2;
            if a.abs() < k && b.abs() < k {
                let line = |p: f32| ((p / k + 1.0) * 1.5).fract();
                let gap = [line(a), line(b)].iter().any(|f| !(0.09..0.91).contains(f));
                c.set(x + i, y + j, if gap { ink::BLACK } else { ink::GOLD });
            }
        }
    }
    for k in 0..4 {
        let (a, b) = (at(corner[k], 0.0), at(corner[(k + 1) % 4], 0.0));
        // Une face tournée vers nous a son bord avant de droite à gauche.
        if a.0 <= b.0 {
            continue;
        }
        let tint = tints[(k + 4 - side % 4) % 4];
        for i in b.0 as i32..=a.0 as i32 {
            let f = (i as f32 - b.0) / (a.0 - b.0).max(0.01);
            let top = b.1 + (a.1 - b.1) * f;
            for j in 0..30 {
                let gap = !(0.09..0.91).contains(&(f * 3.0).fract()) || j % 10 == 0;
                c.set(i, top as i32 + j, if gap { ink::BLACK } else { tint });
            }
        }
    }
}

/// La statue de la place, en direct, une image toutes les huit secondes. En gris : la couleur était en option.
fn webcam(c: &mut Canvas, x: i32, y: i32, (w, h): (i32, i32), t: f32, town: &Town) {
    let g = |k: i32| ink::GREYS + k.clamp(0, 7) as u8;
    let day = (6.5..20.5).contains(&town.hour);
    let shot = (t / 8.0) as u32;
    let mut dice = crate::Dice::new(shot * 31 + 5);
    let sky = if day { 6 } else { 1 };
    c.rect(x, y, w, h, g(sky));
    c.veil(x, y, w, 60, g(if day { 5 } else { 0 }), 9);
    if !day {
        for _ in 0..16 {
            c.set(x + dice.index(w as usize) as i32, y + dice.index(60) as i32, g(7));
        }
    }
    // Les maisons du fond, la place, la statue.
    for k in 0..6 {
        let (hx, tall) = (x + k * 42 - 6, 28 + (k * 37 % 19));
        c.rect(hx, y + 96 - tall, 36, tall, g(sky - 2));
        for j in 0..10 {
            c.rect(hx - 2 + j, y + 96 - tall - j, 40 - j * 2, 1, g(sky - 3));
        }
        let lit = if day { sky - 3 } else { 6 };
        c.rect(hx + 8, y + 104 - tall, 6, 7, g(lit));
        c.rect(hx + 22, y + 104 - tall, 6, 7, g(lit));
    }
    c.rect(x, y + 94, w, h - 94, g(sky - 1));
    c.veil(x, y + 94, w, h - 94, g(sky - 2), 5);
    let (sx, sy) = ((x + 118) as f32, y as f32);
    let (stone, dark) = (g(if day { 5 } else { 4 }), g(if day { 2 } else { 0 }));
    c.oval(sx + 14.0, sy + 128.0, 48.0, 8.0, g(sky - 3));
    c.rect(x + 92, y + 100, 52, 28, dark);
    c.rect(x + 94, y + 102, 48, 26, stone);
    c.rect(x + 88, y + 96, 60, 6, stone);
    c.rect(x + 88, y + 101, 60, 1, dark);
    c.text_mid(x + 118, y + 111, "À NOUS", dark);
    // Les deux fondateurs, main dans la main depuis 1712.
    for (k, dx) in [(0, -11.0), (1, 12.0)] {
        c.slab((sy + 52.0, sx + dx - 7.0, sx + dx + 7.0), (sy + 96.0, sx + dx - 11.0, sx + dx + 11.0), dark);
        c.slab((sy + 53.0, sx + dx - 6.0, sx + dx + 5.0), (sy + 96.0, sx + dx - 10.0, sx + dx + 8.0), stone);
        c.disc(sx + dx, sy + 44.0, 9.0, dark);
        c.disc(sx + dx - 0.8, sy + 43.4, 7.6, stone);
        c.rect((sx + dx) as i32 - 10, y + 36 - k * 3, 20, 3 + k * 3, dark);
    }
    // Ce qui passe devant l'objectif change à chaque image.
    let grey =
        &[(ink::DEEP, 33), (ink::PAPER, 39), (ink::WHITE, 39), (ink::RED, 34), (ink::GOLD, 37), (ink::ORANGE, 36), (ink::SILVER, 37)];
    let how = Pose { scale: 2.0, swap: grey, edge: Some(33), ..Pose::default() };
    match shot % 5 {
        0 => c.put(art::HEN_SIDE[0], (x + 46) as f32, (y + 138) as f32, how),
        1 => c.put(art::HEN_SIDE[1], (x + 118) as f32, (y + 38) as f32, Pose { scale: 1.0, ..how }),
        2 => {
            // Un pouce.
            c.disc((x + 226) as f32, (y + 130) as f32, 44.0, g(2));
            c.disc((x + 230) as f32, (y + 134) as f32, 40.0, g(3));
        }
        3 => c.put(art::KID_BACK, (x + 190) as f32, (y + 142) as f32, how),
        _ => {}
    }
    // La neige du capteur, et la légende qui n'est pas à l'heure.
    for _ in 0..240 {
        c.set(x + dice.index(w as usize) as i32, y + dice.index(h as usize) as i32, g(dice.index(8) as i32));
    }
    c.rect(x, y + h - 12, w, 12, g(0));
    let (hh, mm) = (town.hour as i32, (town.hour.fract() * 60.0) as i32);
    c.text(x + 4, y + h - 10, &format!("CAMÉRA DE LA PLACE  {hh:02}:{mm:02}  image {}", 48_213 + shot), g(7));
    c.frame(x, y, w, h, g(0));
}
