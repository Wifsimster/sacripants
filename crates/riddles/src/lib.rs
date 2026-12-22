//! Les énigmes de Turbo Méninges.
//!
//! Tout part d'une graine : `generate(famille, niveau, graine)` rend toujours la même énigme. Rien ici ne
//! dépend du réseau ni de l'affichage, ce qui permet de tester des milliers d'énigmes par seconde.

pub mod bank;
pub mod curated;
mod families;
pub mod rng;
pub mod safe;
pub mod sketch;
mod words;

pub use families::Family;
use rng::Rng;
use serde::{Deserialize, Serialize};
use sketch::{Ink, Sketch};

/// Difficulté, de 1 (réflexe) à 3 (il faut réfléchir).
pub type Level = u8;

/// Ce que les joueurs voient au-dessus des réponses.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Show {
    Nothing,
    /// Un mot ou un nombre affiché en très grand.
    Big(String),
    Sketch(Sketch),
    /// Images montrées l'une après l'autre, puis masquées : énigmes de mémoire.
    Flash {
        frames: Vec<Sketch>,
        frame_ms: u16,
    },
}

/// Façon de répondre.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Input {
    Choice(Vec<String>),
    /// Choix entre des dessins.
    Pick(Vec<Sketch>),
    Number,
    /// Mot à taper. `len` est affiché comme aide quand il est connu.
    Word {
        len: Option<u8>,
    },
    /// Suite de boutons de couleur.
    Pads {
        pads: Vec<Ink>,
        len: u8,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Choice(u8),
    /// Toutes les réponses acceptées, la première étant celle affichée.
    Text(Vec<String>),
    Pads(Vec<u8>),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Guess {
    Choice(u8),
    Text(String),
    Pads(Vec<u8>),
}

/// Partie visible d'une énigme : c'est la seule envoyée aux joueurs tant qu'elle n'est pas résolue.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Question {
    pub family: Family,
    pub level: Level,
    pub prompt: String,
    pub show: Show,
    pub input: Input,
}

/// Énigme complète. Reste chez l'hôte.
#[derive(Clone, Debug, PartialEq)]
pub struct Riddle {
    pub question: Question,
    pub answer: Answer,
    /// Explication d'une phrase, montrée à la révélation.
    pub why: String,
}

impl Riddle {
    pub fn accepts(&self, guess: &Guess) -> bool {
        match (&self.answer, guess) {
            (Answer::Choice(a), Guess::Choice(g)) => a == g,
            (Answer::Pads(a), Guess::Pads(g)) => a == g,
            (Answer::Text(ok), Guess::Text(g)) => {
                let g = normalize(g);
                !g.is_empty() && ok.iter().any(|a| normalize(a) == g)
            }
            _ => false,
        }
    }

    /// Bonne réponse, en toutes lettres.
    pub fn solution(&self) -> String {
        match (&self.answer, &self.question.input) {
            (Answer::Choice(i), Input::Choice(c)) => c[*i as usize].clone(),
            (Answer::Choice(i), _) => format!("réponse {}", letter(*i as usize)),
            (Answer::Text(ok), _) => ok[0].clone(),
            (Answer::Pads(seq), Input::Pads { pads, .. }) => {
                seq.iter().map(|&i| pads[i as usize].name()).collect::<Vec<_>>().join(", ")
            }
            (Answer::Pads(_), _) => String::new(),
        }
    }

    /// Empreinte du contenu visible, stable d'une version à l'autre : sert à ne pas reposer une énigme déjà vue.
    pub fn fingerprint(&self) -> u64 {
        // FNV-1a sur une forme textuelle : simple, stable, suffisant pour un historique local.
        let text = format!(
            "{:?}|{:?}|{:?}|{:?}",
            self.question.prompt, self.question.show, self.question.input, self.answer
        );
        text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    }
}

pub fn letter(i: usize) -> char {
    (b'A' + i as u8) as char
}

/// Forme comparable d'une réponse tapée : sans accents, sans ponctuation, sans article de tête, en majuscules.
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.trim().to_lowercase().chars() {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'î' | 'ï' | 'í' => out.push('i'),
            'ô' | 'ö' | 'ó' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
            'ç' => out.push('c'),
            'ÿ' => out.push('y'),
            'ñ' => out.push('n'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            '\'' | '’' | '-' | '_' | '.' | ',' => out.push(' '),
            c if c.is_alphanumeric() || c == ' ' => out.push(c),
            _ => {}
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    let skip = match words.as_slice() {
        [first, _, ..] if ["le", "la", "les", "l", "un", "une", "des", "du", "de", "d"].contains(first) => 1,
        _ => 0,
    };
    words[skip..].concat().to_uppercase()
}

/// Fabrique l'énigme numéro `seed` de la famille, au niveau demandé.
pub fn generate(family: Family, level: Level, seed: u64) -> Riddle {
    let level = level.clamp(1, 3);
    let salt = (family as u64) << 8 | u64::from(level);
    let mut rng = Rng::new(seed ^ salt.wrapping_mul(0xD6E8_FEB8_6659_FD93));
    let mut riddle = families::build(family, level, &mut rng);
    riddle.question.family = family;
    riddle.question.level = level;
    riddle
}

/// Outils partagés par les générateurs.
pub(crate) mod make {
    use super::*;

    fn wrap(prompt: String, show: Show, input: Input, answer: Answer, why: String) -> Riddle {
        // Famille et niveau sont posés par `generate`.
        Riddle {
            question: Question { family: Family::Sequences, level: 1, prompt, show, input },
            answer,
            why,
        }
    }

    /// Question à choix : `good` et `bad` sont mélangés, les doublons écartés.
    pub fn choice(
        rng: &mut Rng,
        prompt: impl Into<String>,
        show: Show,
        good: impl Into<String>,
        bad: Vec<String>,
        why: impl Into<String>,
    ) -> Riddle {
        let good = good.into();
        let mut options = vec![good.clone()];
        for b in bad {
            if options.len() < 4 && !options.contains(&b) {
                options.push(b);
            }
        }
        debug_assert!(options.len() >= 2, "pas assez de choix pour « {good} »");
        rng.shuffle(&mut options);
        let at = options.iter().position(|o| *o == good).expect("la bonne réponse est dans la liste");
        wrap(prompt.into(), show, Input::Choice(options), Answer::Choice(at as u8), why.into())
    }

    /// Question à choix dont l'ordre des réponses compte (lettres repérées sur un dessin, oui/non).
    pub fn ordered(
        prompt: impl Into<String>,
        show: Show,
        options: Vec<String>,
        good: usize,
        why: impl Into<String>,
    ) -> Riddle {
        wrap(prompt.into(), show, Input::Choice(options), Answer::Choice(good as u8), why.into())
    }

    /// Choix entre dessins. `bad` ne doit pas contenir de dessin égal à `good`.
    pub fn pick(
        rng: &mut Rng,
        prompt: impl Into<String>,
        show: Show,
        good: Sketch,
        bad: Vec<Sketch>,
        why: impl Into<String>,
    ) -> Riddle {
        let mut options = vec![good.clone()];
        for b in bad {
            if options.len() < 4 && !options.contains(&b) {
                options.push(b);
            }
        }
        debug_assert!(options.len() >= 2, "pas assez de dessins");
        rng.shuffle(&mut options);
        let at = options.iter().position(|o| *o == good).expect("le bon dessin est dans la liste");
        wrap(prompt.into(), show, Input::Pick(options), Answer::Choice(at as u8), why.into())
    }

    pub fn number(prompt: impl Into<String>, show: Show, answer: i64, why: impl Into<String>) -> Riddle {
        wrap(prompt.into(), show, Input::Number, Answer::Text(vec![answer.to_string()]), why.into())
    }

    pub fn word(
        prompt: impl Into<String>,
        show: Show,
        answers: Vec<String>,
        why: impl Into<String>,
    ) -> Riddle {
        let len = answers[0].chars().filter(|c| c.is_alphabetic()).count();
        let len = (!answers[0].contains(' ')).then_some(len as u8);
        wrap(prompt.into(), show, Input::Word { len }, Answer::Text(answers), why.into())
    }

    pub fn pads(
        prompt: impl Into<String>,
        show: Show,
        pads: Vec<Ink>,
        seq: Vec<u8>,
        why: impl Into<String>,
    ) -> Riddle {
        let len = seq.len() as u8;
        wrap(prompt.into(), show, Input::Pads { pads, len }, Answer::Pads(seq), why.into())
    }
}
