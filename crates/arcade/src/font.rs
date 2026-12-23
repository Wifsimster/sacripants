//! La police maison : cinq points sur sept, avec les accents. Dessinée ici, lettre par lettre.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Des rangées de lettres, puis leurs dessins côte à côte.
const SHEETS: [(&str, &str); 9] = [
    // Le « m » et le « w » gras : épaissis à la va-vite, ils font des pâtés.
    (
        "\u{e000}\u{e001}",
        "
....... .......
....... .......
######. ##.#.##
##.#.## ##.#.##
##.#.## ##.#.##
##.#.## #######
##.#.## .##.##.",
    ),
    (
        "ABCDEFGHIJKLM",
        "
.###. ####. .###. ####. ##### ##### .###. #...# ### ..### #...# #.... #...#
#...# #...# #...# #...# #.... #.... #...# #...# .#. ...#. #..#. #.... ##.##
#...# #...# #.... #...# #.... #.... #.... #...# .#. ...#. #.#.. #.... #.#.#
##### ####. #.... #...# ####. ####. #.### ##### .#. ...#. ##... #.... #.#.#
#...# #...# #.... #...# #.... #.... #...# #...# .#. ...#. #.#.. #.... #...#
#...# #...# #...# #...# #.... #.... #...# #...# .#. #..#. #..#. #.... #...#
#...# ####. .###. ####. ##### #.... .###. #...# ### .##.. #...# ##### #...#",
    ),
    (
        "NOPQRSTUVWXYZ",
        "
#...# .###. ####. .###. ####. .#### ##### #...# #...# #...# #...# #...# #####
##..# #...# #...# #...# #...# #.... ..#.. #...# #...# #...# #...# #...# ....#
#.#.# #...# #...# #...# #...# #.... ..#.. #...# #...# #...# .#.#. .#.#. ...#.
#.#.# #...# ####. #...# ####. .###. ..#.. #...# #...# #.#.# ..#.. ..#.. ..#..
#..## #...# #.... #.#.# #.#.. ....# ..#.. #...# #...# #.#.# .#.#. ..#.. .#...
#...# #...# #.... #..#. #..#. ....# ..#.. #...# .#.#. ##.## #...# ..#.. #....
#...# .###. #.... .##.# #...# ####. ..#.. .###. ..#.. #...# #...# ..#.. #####",
    ),
    (
        "abcdefghijklmı",
        "
.... #... .... ...# .... .## .... #... # ..# #... #. ..... .
.... #... .... ...# .... #.. .... #... . ... #... #. ..... .
.##. ###. .### .### .##. ### .### ###. # ..# #..# #. ####. #
...# #..# #... #..# #..# #.. #..# #..# # ..# #.#. #. #.#.# #
.### #..# #... #..# #### #.. #..# #..# # ..# ##.. #. #.#.# #
#..# #..# #... #..# #... #.. #..# #..# # ..# #.#. #. #.#.# #
.### ###. .### .### .### #.. .### #..# # ..# #..# .# #.#.# #
.... .... .... .... .... ... ...# .... . ..# .... .. ..... .
.... .... .... .... .... ... .##. .... . ##. .... .. ..... .",
    ),
    (
        "nopqrstuvwxyz",
        "
.... .... .... .... ... .... .#. .... ..... ..... ..... .... ....
.... .... .... .... ... .... .#. .... ..... ..... ..... .... ....
###. .##. ###. .### #.# .### ### #..# #...# #.#.# #...# #..# ####
#..# #..# #..# #..# ##. #... .#. #..# #...# #.#.# .#.#. #..# ..#.
#..# #..# #..# #..# #.. .##. .#. #..# .#.#. #.#.# ..#.. #..# .#..
#..# #..# #..# #..# #.. ...# .#. #..# .#.#. #.#.# .#.#. #..# #...
#..# .##. ###. .### #.. ###. ..# .### ..#.. .#.#. #...# .### ####
.... .... #... ...# ... .... ... .... ..... ..... ..... ...# ....
.... .... #... ...# ... .... ... .... ..... ..... ..... .##. ....",
    ),
    (
        "0123456789",
        "
.###. ..#.. .###. .###. ...#. ##### ..##. ##### .###. .###.
#...# .##.. #...# #...# ..##. #.... .#... ....# #...# #...#
#...# ..#.. ....# ....# .#.#. ####. #.... ...#. #...# #...#
#...# ..#.. ...#. ..##. #..#. ....# ####. ..#.. .###. .####
#...# ..#.. ..#.. ....# ##### ....# #...# ..#.. #...# ....#
#...# ..#.. .#... #...# ...#. #...# #...# ..#.. #...# ...#.
.###. .###. ##### .###. ...#. .###. .###. ..#.. .###. .##..",
    ),
    (
        "!?.,;:'\"()[]+-=*/\\%&#@_|°",
        "
# .###. . .. .. . # #.# .# #. ## ## ..... ... .... ..... ....# #.... ##..# .##.. .#.#. .###. ..... # .#.
# #...# . .. .. . # #.# #. .# #. .# ..#.. ... .... #.#.# ...#. .#... ##.#. #..#. .#.#. #...# ..... # #.#
# ....# . .. .. . . ... #. .# #. .# ..#.. ... #### .###. ...#. .#... ...#. #.#.. ##### #.### ..... # .#.
# ...#. . .. .# # . ... #. .# #. .# ##### ### .... ##### ..#.. ..#.. ..#.. .#... .#.#. #.#.# ..... # ...
# ..#.. . .. .. . . ... #. .# #. .# ..#.. ... #### .###. .#... ...#. .#... #.#.# ##### #.### ..... # ...
. ..... . .# .. . . ... #. .# #. .# ..#.. ... .... #.#.# .#... ...#. .#.## #..#. .#.#. #.... ..... # ...
# ..#.. # .# .# # . ... .# #. ## ## ..... ... .... ..... #.... ....# #..## .##.# .#.#. .#### ..... # ...
. ..... . #. #. . . ... .. .. .. .. ..... ... .... ..... ..... ..... ..... ..... ..... ..... ##### # ...",
    ),
    (
        "<>$^~`{}€«»…–—•·×",
        "
...# #... ..#.. ..#.. ..... #. ..# #.. ..### ..... ..... ..... .... ...... .. . .....
..#. .#.. .#### .#.#. ..... .# .#. .#. .#... ..... ..... ..... .... ...... .. . .....
.#.. ..#. #.#.. #...# .##.# .. .#. .#. ####. ..#.# #.#.. ..... .... ...... .. . #...#
#... ...# .###. ..... #..#. .. #.. ..# .#... .#.#. .#.#. ..... #### ###### ## # .#.#.
.#.. ..#. ..#.# ..... ..... .. .#. .#. ####. #.#.. ..#.# ..... .... ...... ## . ..#..
..#. .#.. ####. ..... ..... .. .#. .#. .#... .#.#. .#.#. ..... .... ...... .. . .#.#.
...# #... ..#.. ..... ..... .. ..# #.. ..### ..#.# #.#.. #.#.# .... ...... .. . #...#",
    ),
    (
        "œæŒ♥★→←↑↓►◄■●♪©",
        "
....... ....... .###### .##.##. ...#... ....... ....... ...#... ..###.. #.... ....# ....... ..###.. ...##.. ..###..
....... ....... #..#... ####### ...#... ....#.. ..#.... ..###.. ..###.. ##... ...## .#####. .#####. ...#.#. .#...#.
.##.##. .##.##. #..#... ####### ####### .....#. .#..... .#####. ..###.. ###.. ..### .#####. ####### ...#... #..##.#
#..#..# ...#..# #..###. ####### .#####. ####### ####### ####### ####### ####. .#### .#####. ####### ...#... #.#...#
#..#### .###### #..#... .#####. ..###.. .....#. .#..... ..###.. .#####. ###.. ..### .#####. ####### .###... #..##.#
#..#... #..#... #..#... ..###.. .##.##. ....#.. ..#.... ..###.. ..###.. ##... ...## .#####. .#####. .###... .#...#.
.##.### .###.## .###### ...#... .#...#. ....... ....... ..###.. ...#... #.... ....# ....... ..###.. ..#.... ..###..",
    ),
];

/// Un accent, posé sur une lettre nue : deux rangées, et la lettre qui le porte.
const MARKS: [(&str, &str, [&str; 2]); 6] = [
    ("áéíóúÁÉÍÓÚ", "aeıouAEIOU", [".#", "#."]),
    ("àèùÀÈÙ", "aeuAEU", ["#.", ".#"]),
    ("âêîôûÂÊÎÔÛ", "aeıouAEIOU", [".#.", "#.#"]),
    ("äëïöüÄËÏÖÜ", "aeıouAEIOU", ["#.#", "..."]),
    ("ñÑ", "nN", [".#.#", "#.#."]),
    ("çÇ", "cC", [".#", "#."]),
];

/// Le premier rang d'un dessin est deux points au-dessus des capitales : c'est la place des accents.
const ABOVE: i32 = 2;
/// La hauteur d'une ligne de texte serrée.
pub const LINE: i32 = 11;

#[derive(Clone, Default)]
struct Glyph {
    wide: i32,
    /// Un bit par point, le plus à gauche d'abord.
    rows: [u16; 11],
}

fn glyphs() -> &'static HashMap<char, Glyph> {
    static ALL: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: HashMap<char, Glyph> = HashMap::new();
        for (names, drawing) in SHEETS {
            for (j, line) in drawing.lines().skip(1).enumerate() {
                for (name, cell) in names.chars().zip(line.split(' ')) {
                    let g = all.entry(name).or_default();
                    g.wide = cell.len() as i32;
                    g.rows[j + ABOVE as usize] = bits(cell);
                }
            }
        }
        for (names, bare, mark) in MARKS {
            for (name, bare) in names.chars().zip(bare.chars()) {
                let Some(mut g) = all.get(&bare).cloned() else { continue };
                let long = mark[0].len() as i32;
                if g.wide < long {
                    // Un « i » s'élargit pour porter son chapeau.
                    let by = (long - g.wide) / 2;
                    g.rows.iter_mut().for_each(|r| *r <<= by);
                    g.wide = long;
                }
                let over = (g.wide - long + 1) / 2;
                let row = match name {
                    'ç' | 'Ç' => 9,
                    _ if bare.is_lowercase() || bare == 'ı' => 1,
                    _ => 0,
                };
                for (k, m) in mark.iter().enumerate() {
                    g.rows[row + k] |= bits(m) << over;
                }
                all.insert(name, g);
            }
        }
        all
    })
}

fn bits(cell: &str) -> u16 {
    cell.bytes().enumerate().fold(0, |n, (k, b)| if b == b'#' { n | 1 << k } else { n })
}

fn glyph(c: char) -> Option<&'static Glyph> {
    let c = match c {
        '’' => '\'',
        '“' | '”' => '"',
        c => c,
    };
    glyphs().get(&c).or_else(|| (!c.is_whitespace()).then(|| glyphs().get(&'?')).flatten())
}

/// Vrai si cette lettre a son dessin.
pub fn known(c: char) -> bool {
    c.is_whitespace() || glyphs().contains_key(&c) || "’“”".contains(c)
}

/// Donne chaque point d'une lettre, et rend sa largeur.
pub fn each(c: char, bold: bool, mut dot: impl FnMut(i32, i32)) -> i32 {
    let (c, bold) = match c {
        'm' if bold => ('\u{e000}', false),
        'w' if bold => ('\u{e001}', false),
        '«' | '»' | '@' | '*' => (c, false),
        _ => (c, bold),
    };
    let Some(g) = glyph(c) else { return if c == '\u{202f}' { 2 } else { 3 } };
    for (j, row) in g.rows.iter().enumerate() {
        let row = if bold { row | row << 1 } else { *row };
        for i in 0..16 {
            if row >> i & 1 == 1 {
                dot(i, j as i32 - ABOVE);
            }
        }
    }
    g.wide + bold as i32
}

pub fn width(text: &str, bold: bool) -> i32 {
    text.chars().map(|c| each(c, bold, |_, _| {}) + 1).sum::<i32>() - 1
}

/// Attache la ponctuation double au mot qu'elle suit : une ligne ne commence jamais par « ! ».
pub fn tied(text: &str) -> String {
    let mut out: String = text.replace("« ", "«\u{a0}");
    for p in ["!", "?", ":", ";", "»"] {
        out = out.replace(&format!(" {p}"), &format!("\u{a0}{p}"));
    }
    out
}

/// Coupe un texte en lignes qui tiennent dans cette largeur.
pub fn wrap(text: &str, wide: i32, bold: bool) -> Vec<String> {
    let mut out = vec![];
    for part in tied(text).split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(&longer, bold) > wide {
                out.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = longer;
            }
        }
        out.push(line);
    }
    out
}

/// Un texte en points noirs et blancs, prêt à être agrandi.
pub struct Mask {
    pub w: i32,
    h: i32,
    /// Où commencent les capitales, et leur hauteur.
    top: i32,
    pub body: i32,
    on: Vec<bool>,
}

impl Mask {
    fn at(&self, x: i32, y: i32) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y) && self.on[(y * self.w + x) as usize]
    }
    /// Double la taille en arrondissant les escaliers.
    fn double(&self) -> Mask {
        let (w, h) = (self.w * 2, self.h * 2);
        let mut on = vec![false; (w * h) as usize];
        for y in 0..self.h {
            for x in 0..self.w {
                let p = self.at(x, y);
                let (a, b, c, d) = (self.at(x, y - 1), self.at(x + 1, y), self.at(x - 1, y), self.at(x, y + 1));
                let four = [
                    if c == a && c != d && a != b { a } else { p },
                    if a == b && a != c && b != d { b } else { p },
                    if d == c && d != b && c != a { c } else { p },
                    if b == d && b != a && d != c { d } else { p },
                ];
                for (k, v) in four.into_iter().enumerate() {
                    on[((y * 2 + k as i32 / 2) * w + x * 2 + k as i32 % 2) as usize] = v;
                }
            }
        }
        Mask { w, h, top: self.top * 2, body: self.body * 2, on }
    }
    /// Les points allumés, comptés depuis le haut des capitales.
    pub fn dots(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h).flat_map(move |y| (0..self.w).filter(move |x| self.at(*x, y)).map(move |x| (x, y - self.top)))
    }
}

/// En deux fois plus grand, ou quatre.
pub fn large(text: &str, twice: bool) -> Mask {
    let (w, h) = (width(text, true).max(1), 11);
    let mut m = Mask { w, h, top: ABOVE, body: 7, on: vec![false; (w * h) as usize] };
    let mut at = 0;
    for c in text.chars() {
        at += each(c, true, |i, j| {
            let (x, y) = (at + i, j + ABOVE);
            if x < w && y < h {
                m.on[(y * w + x) as usize] = true;
            }
        }) + 1;
    }
    let mut m = m.double();
    if twice {
        m = m.double();
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_can_be_written() {
        let all = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 éèêëàâäîïôöùûüçœæÉÈÊËÀÂÎÏÔÙÛÇŒ!?.,;:'’\"()[]+-=*/\\%&#@_|°<>$^~`{}€«»…–—•·×♥★→←↑↓►◄■●♪©";
        for c in all.chars() {
            assert!(known(c), "il manque « {c} »");
            let mut n = 0;
            let w = each(c, false, |_, _| n += 1);
            assert!(w > 0 && (n > 0 || c == ' '), "« {c} » est vide");
        }
    }

    #[test]
    fn every_drawing_is_square() {
        for (names, drawing) in SHEETS {
            for line in drawing.lines().skip(1) {
                assert_eq!(line.split(' ').count(), names.chars().count(), "{names} : {line}");
            }
            for (k, name) in names.chars().enumerate() {
                let widths: Vec<_> = drawing.lines().skip(1).map(|l| l.split(' ').nth(k).map(str::len)).collect();
                assert!(widths.windows(2).all(|w| w[0] == w[1]), "« {name} » penche");
            }
        }
    }

    #[test]
    fn lines_fit() {
        for l in wrap("Le maire tient beaucoup à son haut-de-forme, et plus encore à son discours de midi.", 90, false) {
            assert!(width(&l, false) <= 90, "{l}");
        }
        assert_eq!(wrap("un\ndeux", 90, false).len(), 2);
    }
}
