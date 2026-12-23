//! Les murmures : ce que certains clins d'œil cachent encore, une fois trouvés.
//!
//! Chacun se déchiffre à sa façon (du morse, une bande à l'envers, des étoiles…) et donne un mot. Tapé sur le Minitel, le mot
//! répond et livre des signes. Tous réunis, ces signes font une seconde adresse, que l'anneau n'a encore jamais composée.

use std::ops::Range;

use crate::secrets::id;
use crate::signs::ADDRESS;

pub struct Whisper {
    /// Le clin d'œil qui le cache.
    pub egg: usize,
    /// En capitales et sans accent : ce que l'on tape après 3615.
    pub word: &'static str,
    /// Ce qu'en dit le carnet, à qui a trouvé le clin d'œil mais pas encore le mot.
    pub hint: &'static str,
    /// Ce que répond le Minitel.
    pub answer: &'static str,
}

pub const WHISPERS: [Whisper; 3] = [
    Whisper {
        egg: id::FIN,
        word: "BATEAU",
        hint: "Au large, une bouée sonne. Long, court… Le code est au dos d'une pancarte, à la plage.",
        answer: "Le bateau ? Quel bateau ? Il n'en reste que la cloche, qui sonne encore au large. Avant de rentrer à la nage, j'ai recopié \
                 ce que le requin porte, gravé, sur sa plus vieille dent. Je n'ai pas traîné.",
    },
    Whisper {
        egg: id::MONOLITH,
        word: "HIBOU",
        hint: "Le gardien de la chambre blanche porte un faux nom. Il suffit d'avancer d'un cran.",
        answer: "Grand duc de son état. Soixante ans de garde de nuit, un seul œil ouvert, et pas une plume de travers. Merci de \
                 l'avoir appelé par son nom. Il vous confie ce qu'il a lu dans les étoiles. Hou.",
    },
    Whisper {
        egg: id::RING_A,
        word: "FACTEUR",
        hint: "Anneau ouvert, iris fermé : quelqu'un frappe. La dalle de la grotte sait compter.",
        answer: "Un recommandé pour l'anneau, à remettre en main propre. Trente ans que je frappe. Trente ans que personne n'ouvre. \
                 Signez ici, ici, et là. Au dos du pli, il y avait ceci.",
    },
];

/// Le nom que s'est donné le gardien de la chambre blanche : lettre par lettre, un cran avant le vrai.
pub const ALIAS: &str = "GHANT";

/// Lesquels des six signes de la seconde adresse ce murmure livre.
pub fn share(k: usize) -> Range<usize> {
    let part = |k: usize| (k * ADDRESS).div_ceil(WHISPERS.len());
    part(k)..part(k + 1)
}

/// Les lettres telles qu'on les frappe contre un mur : la ligne d'abord, la colonne ensuite. Le W est en congé.
/// Le même fichier sert à graver la dalle de la grotte dans `tools/models`.
const GRID: &str = include_str!("../assets/grille.txt");

/// La place d'une lettre dans la grille, à partir de 1.
fn cell(letter: char) -> Option<(usize, usize)> {
    GRID.lines().enumerate().find_map(|(row, line)| Some((row + 1, line.find(letter)? + 1)))
}

/// Ce mot, frappé : l'instant de chaque coup, en secondes. Un souffle entre la ligne et la colonne, un plus long entre deux lettres.
pub fn raps(word: &str) -> Vec<f32> {
    let (mut t, mut out) = (0.0, vec![]);
    for (row, column) in word.chars().filter_map(cell) {
        for (n, rest) in [(row, 0.66), (column, 1.2)] {
            out.extend((0..n).map(|k| t + k as f32 * 0.25));
            t += (n - 1) as f32 * 0.25 + rest;
        }
    }
    out
}

/// Un signe de morse : son ou lumière si vrai, et combien de temps, en points.
pub type Beat = (bool, u8);

/// Un mot en morse, avec le long silence qui le sépare de sa répétition.
pub fn morse(word: &str) -> Vec<Beat> {
    const CODE: [&str; 26] = [
        ".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--", "-.", "---", ".--.", "--.-", ".-.",
        "...", "-", "..-", "...-", ".--", "-..-", "-.--", "--..",
    ];
    let mut out: Vec<Beat> = vec![];
    for c in word.bytes().filter(u8::is_ascii_uppercase) {
        for sign in CODE[usize::from(c - b'A')].bytes() {
            out.extend([(true, if sign == b'-' { 3 } else { 1 }), (false, 1)]);
        }
        // Un point de silence dans une lettre, trois entre deux, et quatorze pour souffler.
        out.last_mut().expect("une lettre a au moins un signe").1 = 3;
    }
    if let Some(last) = out.last_mut() {
        last.1 = 14;
    }
    out
}

/// Ce morse, répété sans fin : est-ce allumé, tant de points après le début ? Et le combientième signe est-ce ?
pub fn blink(beats: &[Beat], points: f32) -> (bool, usize) {
    let whole: f32 = beats.iter().map(|b| f32::from(b.1)).sum();
    let mut left = points.rem_euclid(whole.max(1.0));
    for (k, (on, long)) in beats.iter().enumerate() {
        left -= f32::from(*long);
        if left < 0.0 {
            return (*on, k);
        }
    }
    (false, beats.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whispers_can_be_typed_and_share_the_whole_address() {
        for w in &WHISPERS {
            assert!((3..=11).contains(&w.word.len()) && w.word.bytes().all(|c| c.is_ascii_uppercase()), "{}", w.word);
            assert!(WHISPERS.iter().filter(|o| o.word == w.word || o.egg == w.egg).count() == 1, "{} en double", w.word);
            // Huit lignes de trente-six : au-delà, le Minitel écrit sur les signes.
            assert!(w.answer.chars().count() <= 240, "{} : réponse trop longue", w.word);
        }
        let all: Vec<usize> = (0..WHISPERS.len()).flat_map(share).collect();
        assert_eq!(all, (0..ADDRESS).collect::<Vec<_>>());
        assert!((0..WHISPERS.len()).all(|k| !share(k).is_empty()), "un murmure pour rien");
    }

    #[test]
    fn the_keeper_is_one_letter_away_from_his_name() {
        let true_name: String = ALIAS.bytes().map(|c| char::from(c + 1)).collect();
        assert!(WHISPERS.iter().any(|w| w.egg == id::MONOLITH && w.word == true_name), "{true_name}");
    }

    #[test]
    fn whoever_counts_the_raps_reads_the_word() {
        // On n'a que ses oreilles : des paquets de coups, et des silences courts ou longs.
        let grid: Vec<&str> = GRID.lines().collect();
        let word = WHISPERS.iter().find(|w| w.egg == id::RING_A).unwrap().word;
        let times = raps(word);
        let (mut heard, mut packs) = (String::new(), vec![1]);
        for gap in times.windows(2).map(|t| t[1] - t[0]).chain([9.0]) {
            if gap < 0.4 {
                *packs.last_mut().unwrap() += 1;
            } else if gap < 0.9 {
                packs.push(1);
            } else {
                let [row, column] = packs[..] else { panic!("{packs:?}") };
                heard.push(grid[row - 1].as_bytes()[column - 1] as char);
                packs = vec![1];
            }
        }
        assert_eq!(heard, word);
        assert!(*times.last().unwrap() < 19.0, "l'anneau se referme avant la fin : {:?}", times.last());
        assert_eq!(grid.concat().len(), 25);
    }

    #[test]
    fn morse_reads_as_it_should() {
        assert_eq!(morse("SO")[..6], [(true, 1), (false, 1), (true, 1), (false, 1), (true, 1), (false, 3)]);
        assert_eq!(morse("SO").len(), 12);
        assert_eq!(morse("SO").last(), Some(&(false, 14)));
        // ... --- et on recommence.
        let whole: u32 = morse("SO").iter().map(|b| u32::from(b.1)).sum();
        let lit = |points: f32| blink(&morse("SO"), points).0;
        assert!(lit(0.5) && !lit(1.5) && lit(9.0) && lit(whole as f32 + 0.5));
    }
}
