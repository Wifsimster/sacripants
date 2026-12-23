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

pub const WHISPERS: [Whisper; 2] = [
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
];

/// Le nom que s'est donné le gardien de la chambre blanche : lettre par lettre, un cran avant le vrai.
pub const ALIAS: &str = "GHANT";

/// Lesquels des six signes de la seconde adresse ce murmure livre.
pub fn share(k: usize) -> Range<usize> {
    let part = |k: usize| (k * ADDRESS).div_ceil(WHISPERS.len());
    part(k)..part(k + 1)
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
