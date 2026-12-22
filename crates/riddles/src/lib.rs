//! Les énigmes posées par Célestine, le Père la Trouille, le Sphinx et les défis éclairs.
//!
//! Tout part d'une graine : `generate(famille, niveau, graine)` rend toujours la même énigme.

pub mod bank;
pub mod curated;
mod made;
pub mod rng;
mod words;

use rng::Rng;

/// Difficulté, de 1 (réflexe) à 3 (il faut réfléchir).
pub type Level = u8;

macro_rules! families {
    ($($name:ident $build:path),* $(,)?) => {
        /// Une famille d'énigmes. L'ordre fait partie des graines : on ajoute à la fin.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Family { $($name),* }

        impl Family {
            pub const ALL: &'static [Family] = &[$(Family::$name),*];
        }

        fn build(family: Family, level: Level, rng: &mut Rng) -> Riddle {
            match family { $(Family::$name => $build(level, rng)),* }
        }
    };
}

families! {
    Sequences made::sequences,
    Operators made::operators,
    Calendar made::calendar,
    Ranking made::ranking,
    Ages made::ages,
    OddWord made::odd_word,
    Vowels made::vowels,
    Geography bank::geography,
    Science bank::science,
    Arts bank::arts,
    Screen bank::screen,
    Versus bank::versus,
    Teasers curated::teasers,
    Proverbs curated::proverbs,
    Charades curated::charades,
    TrueFalse curated::true_false,
    Idioms curated::idioms,
}

/// Une question à choix, et sa réponse. Reste chez l'hôte : les joueurs n'en reçoivent que l'énoncé.
#[derive(Clone, Debug, PartialEq)]
pub struct Riddle {
    pub prompt: String,
    /// Un mot, un calcul ou un titre à montrer en grand.
    pub big: Option<String>,
    pub options: Vec<String>,
    pub good: u8,
    /// Explication d'une phrase, montrée à la révélation.
    pub why: String,
}

impl Riddle {
    pub fn solution(&self) -> &str {
        &self.options[self.good as usize]
    }

    /// Empreinte de ce qui est demandé : sert à ne pas reposer une énigme déjà vue.
    pub fn fingerprint(&self) -> u64 {
        // FNV-1a : simple, stable, suffisant pour un historique local.
        let text = format!("{}|{:?}|{}", self.prompt, self.big, self.solution());
        text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    }
}

/// Forme comparable d'un mot : sans accents, sans ponctuation, sans article de tête, en majuscules.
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
    build(family, level, &mut Rng::new(seed ^ salt.wrapping_mul(0xD6E8_FEB8_6659_FD93)))
}

/// Outils partagés par les générateurs.
pub(crate) mod make {
    use super::*;

    /// `good` et `bad` sont mélangés, les doublons écartés.
    pub fn choice(
        rng: &mut Rng,
        prompt: impl Into<String>,
        big: Option<String>,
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
        rng.shuffle(&mut options);
        let at = options.iter().position(|o| *o == good).expect("la bonne réponse est dans la liste");
        ordered(prompt, big, options, at, why)
    }

    /// L'ordre des réponses compte : vrai puis faux.
    pub fn ordered(prompt: impl Into<String>, big: Option<String>, options: Vec<String>, good: usize, why: impl Into<String>) -> Riddle {
        Riddle { prompt: prompt.into(), big, options, good: good as u8, why: why.into() }
    }

    /// Un nombre à trouver, parmi des voisins plausibles.
    pub fn number(rng: &mut Rng, prompt: impl Into<String>, big: Option<String>, good: i64, why: impl Into<String>) -> Riddle {
        let mut bad = vec![];
        while bad.len() < 3 {
            let step = *rng.pick(&[1, 2, 3, 5, 10, (good / 6).max(4)]);
            let n = good + if rng.chance(0.5) { step } else { -step };
            if n >= 0 && !bad.contains(&n) {
                bad.push(n);
            }
        }
        choice(rng, prompt, big, good.to_string(), bad.iter().map(i64::to_string).collect(), why)
    }
}
