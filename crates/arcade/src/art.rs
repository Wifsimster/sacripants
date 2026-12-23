//! Les habitants et les bêtes, en tout petit. Le contour sombre est ajouté à la pose : ici il n'y a que les couleurs.

use crate::canvas::Art;

/// La souris de Miettes, de profil, qui trottine.
pub const MOUSE: [Art; 2] = [
    &[
        "...oo.......",
        "..o44o.oo...",
        "..o44oo44o..",
        "..oooooo4o..",
        ".oooooooooo.",
        "oooooooo1ooo",
        "ooonnnooooo4",
        "4oonnnnoooo.",
        "4.ooooooo...",
        ".4.44..44...",
    ],
    &[
        "...oo.......",
        "..o44o.oo...",
        "..o44oo44o..",
        "..oooooo4o..",
        ".oooooooooo.",
        "oooooooo1ooo",
        "ooonnnooooo4",
        ".oonnnnoooo.",
        "44ooooooo...",
        "...4444.....",
    ],
];

/// La même de face, et de dos.
pub const MOUSE_DOWN: Art = &[
    "oo......oo",
    "o44o..o44o",
    ".o4oooo4o.",
    "..oooooo..",
    ".oo1oo1oo.",
    ".oooooooo.",
    "..oo44oo..",
    "..onnnno..",
    ".oonnnnoo.",
    "..oonnoo..",
    "..44..44..",
];
pub const MOUSE_UP: Art = &[
    "oo......oo",
    "oppo..oppo",
    ".opoooopo.",
    "..oooooo..",
    ".oooooooo.",
    ".oooooooo.",
    ".oooooooo.",
    "..oooooo..",
    "...oooo...",
    "....44....",
    "....4.....",
];

pub const MAMIE: Art = &[
    ".....oo.....",
    "....oooo....",
    "...oooooo...",
    "..oonnnnoo..",
    "..obbbbbbo..",
    "..o1mbb1mo..",
    "..bbbbbbbb..",
    "...bb55bb...",
    "..44444444..",
    ".b44aaaa44b.",
    ".b4aaaaaa4b.",
    "..4aaaaaa4..",
    "..44444444..",
    "...ee..ee...",
];

pub const GASTON: Art = &[
    "...jjjjjj...",
    "..jjjjjjjj..",
    "..jjj88jjj..",
    ".1111111111.",
    "..bb1bb1bb..",
    "..bbb55bbb..",
    "..dddddddd..",
    "..dddbbddd..",
    "..kkkjjkkk..",
    ".bkkkjjkkkb.",
    ".bkk8888kkb.",
    "..kkkkkkkk..",
    "..jjj..jjj..",
    "..ee....ee..",
];

pub const FIRMIN: Art = &[
    "....8888....",
    "...898888...",
    "..88888888..",
    ".uuuuuuuuuu.",
    "..bb1bb1bb..",
    "..bbb55bbb..",
    "..nnnnnnnn..",
    "..nnn66nnn..",
    "...nnnnnn...",
    ".88888u8888.",
    ".b8888u888b.",
    "..8888u888..",
    "..kk....kk..",
    "..ee....ee..",
];

/// Blanquette, de profil : toute en laine, une fleur sur l'oreille.
pub const EWE: [Art; 2] = [
    &[
        "...nnnnnn..4...",
        "..nnannnnn484..",
        ".nnnnnnannqq4..",
        "nnnannnnnqqqqq.",
        "nnnnnnnnnqnqqqq",
        "nannnnannqqqqqq",
        "nnnnnnnnnnqqqq.",
        ".nnnannnnnn....",
        "..nnnnnnnn.....",
        "...qq...qq.....",
        "...qq...qq.....",
    ],
    &[
        "...nnnnnn..4...",
        "..nnannnnn484..",
        ".nnnnnnannqq4..",
        "nnnannnnnqqqqq.",
        "nnnnnnnnnqnqqqq",
        "nannnnannqqqqqq",
        "nnnnnnnnnnqqqq.",
        ".nnnannnnnn....",
        "..nnnnnnnn.....",
        "....qq.qq......",
        "....qqqq.......",
    ],
];

/// Un agneau, vu d'en haut à peu près, qui suit le troupeau.
pub const LAMB: [Art; 2] = [
    &[
        "..nnnnnn....",
        ".nnnannnnqq.",
        "nnnnnnnnqqqq",
        "nannnannqnqq",
        "nnnnnnnnqqqq",
        ".nnnannnnqq.",
        "..nnnnnnn...",
        "..qq..qq....",
        "..qq..qq....",
    ],
    &[
        "..nnnnnn....",
        ".nnnannnnqq.",
        "nnnnnnnnqqqq",
        "nannnannqnqq",
        "nnnnnnnnqqqq",
        ".nnnannnnqq.",
        "..nnnnnnn...",
        "...qqqq.....",
        "...q.q......",
    ],
];

/// La poule de l'espace, de face : ailes baissées, ailes levées.
pub const HEN: [Art; 2] = [
    &[
        ".....55......",
        "....5555.....",
        "....nnnn.....",
        "...nnnnnn....",
        "...n1nn1n....",
        "...nn88nn....",
        "n..nn88nn..n.",
        "nnnnn55nnnnn.",
        "nnnnnnnnnnnn.",
        "onnnnnnnnnno.",
        "..onnnnnno...",
        "...88..88....",
    ],
    &[
        ".....55......",
        "nn..5555..nn.",
        "nnn.nnnn.nnn.",
        "onnnnnnnnnno.",
        ".onn1nn1nno..",
        "..nnn88nnn...",
        "...nn88nn....",
        "...nn55nn....",
        "...nnnnnn....",
        "...onnnno....",
        "....oooo.....",
        "...8....8....",
    ],
];

/// La même, de profil, qui vaque.
pub const HEN_SIDE: [Art; 2] = [
    &[
        "........55..",
        "n......555..",
        "nn.....nnn..",
        "nnn...nn1n88",
        "nnnnnnnnnn..",
        "nnnnnnnnn5..",
        "nnoonnnnn...",
        ".nnoonnnn...",
        "..nnnnnn....",
        "...8..8.....",
        "...8..88....",
    ],
    &[
        "........55..",
        "n......555..",
        "nn.....nnn..",
        "nnn...nn1n88",
        "nnnnnnnnnn..",
        "nnnnnnnnn5..",
        "nnoonnnnn...",
        ".nnoonnnn...",
        "..nnnnnn....",
        "..8....8....",
        "..88...88...",
    ],
];

pub const CHICK: Art = &["...888..", "..88818.", "..888877", "88888888", ".888888.", "..8888..", "...77..."];

/// Le sacripant : casquette rouge, chemise bleue. Debout, deux foulées, en l'air.
pub const KID: [Art; 4] = [
    &[
        "..55555.....",
        ".5555555....",
        ".555555555..",
        ".ddbb1b1b...",
        ".dbbbbbbbb..",
        "..bbbbb5b...",
        "...bbbbb....",
        "..kkkkkk....",
        ".kkkkkkkk...",
        ".bkkkkkkb...",
        ".bjjjjjjb...",
        "..jjjjjj....",
        "..jj..jj....",
        "..ee..eee...",
    ],
    &[
        "..55555.....",
        ".5555555....",
        ".555555555..",
        ".ddbb1b1b...",
        ".dbbbbbbbb..",
        "..bbbbb5b...",
        "...bbbbb....",
        "..kkkkkkb...",
        ".bkkkkkkbb..",
        "bbkkkkkk....",
        "..jjjjjj....",
        ".jjjj.jjjj..",
        "ejj.....jje.",
        "ee.......ee.",
    ],
    &[
        "..55555.....",
        ".5555555....",
        ".555555555..",
        ".ddbb1b1b...",
        ".dbbbbbbbb..",
        "..bbbbb5b...",
        "...bbbbb....",
        "..kkkkkk....",
        "..kbbkkk....",
        "..kbbkkk....",
        "..jjjjjj....",
        "...jjjj.....",
        "...jjj......",
        "...eeee.....",
    ],
    &[
        "..55555..bb.",
        ".5555555.bb.",
        ".555555555k.",
        ".ddbb1b1bkk.",
        ".dbbbbbbbbk.",
        "..bbbbb5b...",
        ".b.bbbbb....",
        "bbkkkkkk....",
        ".kkkkkkk....",
        "..kkkkkk....",
        "..jjjjjjjj..",
        ".jjjj..jjje.",
        ".ej.....ee..",
        ".ee.........",
    ],
];

/// Le même, de dos, à l'échelle.
pub const KID_BACK: Art = &[
    "...55555....",
    "..5555555...",
    "..5555555...",
    "b.ddddddd...",
    "bbddddddd...",
    ".kbbbbbbb.b.",
    ".kkbbbbb.bb.",
    "..kkkkkkkk..",
    "..kkkkkkk...",
    "..kkkkkk....",
    "..jjjjjj....",
    "..jjjjjj....",
    "..ee..jj....",
    "......ee....",
];

/// L'oie, qui n'a jamais rien pardonné.
pub const GOOSE: [Art; 2] = [
    &[
        "............nnn...",
        "...........nnnnn..",
        "...........nn1nn..",
        "...........nnnn777",
        "...........nnn777.",
        "...........nnn....",
        "n..........nnn....",
        "nnn.......nnnn....",
        "nnnnnnnnnnnnnn....",
        "onnnnnnnnnnnnn....",
        ".onnooonnnnnnn....",
        "..onnnooonnnnn....",
        "...onnnnnnnnn.....",
        "....oonnnnno......",
        "......7...7.......",
        "......77..77......",
    ],
    &[
        "......nn....nnn...",
        ".....nnnn..nnnnn..",
        "....nnnnn..nn1nn..",
        "....nnnnnn.nnnn777",
        "...onnnnnn.nnn777.",
        "...onnnnnnnnnn....",
        "n...onnnnnnnnn....",
        "nnn..onnnnnnnn....",
        "nnnnnnnnnnnnnn....",
        "onnnnnnnnnnnnn....",
        ".onnnnnnnnnnnn....",
        "..onnnnnnnnnnn....",
        "...onnnnnnnnn.....",
        "....oonnnnno......",
        ".....77...77......",
        "....77.....77.....",
    ],
];

/// Le renard, dans sa soucoupe.
pub const SAUCER: Art = &[
    ".......7....7.......",
    ".......77..77.......",
    ".......777777.......",
    "......77177177......",
    "......7nn77nn7......",
    ".....m7nnn1nn7m.....",
    "..ppoooooooooooopp..",
    ".pooooooooooooooopp.",
    "pp8pp5pp8pp5pp8pp5pp",
    ".qqqqqqqqqqqqqqqqqq.",
    "...qqqqqqqqqqqqqq...",
];

/// Le loup du Troupeau, à pas de loup.
pub const WOLF: [Art; 2] = [
    &[
        "...........q..q.",
        "..........qqqqq.",
        "..........q8q8q.",
        "qq.......qqqqqqq",
        ".qqqqqqqqqqqqpp1",
        "..qqqqqqqqqqqnn.",
        "..qqqqqqqqqqq...",
        "..pqqqqqqqqp....",
        "..qq.qp..qq.p...",
        "..q...p..q...p..",
    ],
    &[
        "...........q..q.",
        "..........qqqqq.",
        "..........q8q8q.",
        ".........qqqqqqq",
        "qqqqqqqqqqqqqpp1",
        "q.qqqqqqqqqqqnn.",
        "..qqqqqqqqqqq...",
        "..pqqqqqqqqp....",
        "...qqp....qqp...",
        "...q.p....q.p...",
    ],
];

/// Le hérisson, qui saute vers le haut de l'écran.
pub const HEDGEHOG: [Art; 2] = [
    &[
        ".....11.....",
        "....bbbb....",
        "...b1bb1b...",
        "..dbbbbbbd..",
        ".ddddccdddd.",
        "ddcddddddcdd",
        "dddddccddddd",
        "dcddddddddcd",
        "ddddcddcdddd",
        ".dddddddddd.",
        "..dddccddd..",
        "..bb....bb..",
    ],
    &[
        ".....11.....",
        ".b..bbbb..b.",
        ".bbb1bb1bbb.",
        "..dbbbbbbd..",
        ".ddddccdddd.",
        "ddcddddddcdd",
        "dddddccddddd",
        "dcddddddddcd",
        "ddddcddcdddd",
        ".dddddddddd.",
        ".bdddccdddb.",
        "bb........bb",
    ],
];

/// Tout ce qui reste d'un villageois vexé : ses sabots, qui rentrent seuls.
pub const CLOGS: Art = &["dd...dd..", "ddd..ddd.", "ddddddddd", "eeee.eeee"];
/// Un petit cœur de vie.
pub const HEART: Art = &[".55.55.", "5n55555", "5555555", ".55555.", "..555..", "...5..."];
pub const CLOVER: Art = &["..gg.gg..", ".ghggghg.", ".gghgghg.", "..ggggg..", ".gggfggg.", ".ghgfghg.", "..g.f.g..", "...ff...."];
/// Une part de tarte aux fraises.
pub const TART: Art = &["...55.55...", "..5555555..", ".n55n55n55.", "88888888888", "u8u8u8u8u8u", ".uuuuuuuuu.", "..ddddddd.."];
pub const CHERRY: Art = &[".....ff..", "....fgf..", "...f.f...", "..f..f...", ".55..55..", "5n555n55.", "55555555.", ".55..55.."];
pub const CHEESE: Art =
    &[".....8888..", "...8999998.", ".899999u998", "88888888888", "8u988898898", "88988u88888", "u88888988u8", "uuuuuuuuuuu"];
pub const APPLE: Art = &["....e.g..", "....egg..", ".555e555.", "5n5555555", "5n5555555", "555555556", ".5555566.", "..55.56.."];
pub const FISH: Art = &["...kkkk....l", ".klllllk..kl", "kl1lllllkkl.", "klllllllklk.", ".kmmmmmk..kl", "...kkkk....l"];
pub const BELL: Art =
    &["....8....", "...898...", "..89888..", "..89888..", "..89888..", ".8988888.", "888888888", "uuuuuuuuu", "....d...."];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::shade;

    #[test]
    fn every_row_has_the_same_length() {
        let all: Vec<Art> = [
            &MOUSE[..],
            &[
                MOUSE_DOWN, MOUSE_UP, MAMIE, GASTON, FIRMIN, CHICK, KID_BACK, SAUCER, CLOGS, HEART, CLOVER, TART, CHERRY, CHEESE, APPLE,
                FISH, BELL,
            ],
            &EWE,
            &LAMB,
            &HEN,
            &HEN_SIDE,
            &KID,
            &GOOSE,
            &WOLF,
            &HEDGEHOG,
        ]
        .concat();
        for (k, art) in all.iter().enumerate() {
            assert!(art.iter().all(|r| r.len() == art[0].len()), "dessin {k} : {art:#?}");
            assert!(art.iter().flat_map(|r| r.bytes()).all(|b| b == b'.' || shade(b).is_some()));
        }
    }
}
