//! Catalogue des familles d'énigmes.

mod letters;
mod logic;
mod memory;
mod numbers;
mod spatial;

pub(crate) use logic::{all_codes, code_text};

use serde::{Deserialize, Serialize};

use crate::{Level, Riddle, bank, curated, rng::Rng};

macro_rules! families {
    ($($name:ident $label:literal $build:path),* $(,)?) => {
        /// Une famille d'énigmes. L'ordre fait partie du protocole et des graines : on ajoute à la fin.
        #[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum Family { $($name),* }

        impl Family {
            pub const ALL: &'static [Family] = &[$(Family::$name),*];

            /// Nom affiché au-dessus de l'énigme.
            pub fn label(self) -> &'static str {
                match self { $(Family::$name => $label),* }
            }
        }

        pub(crate) fn build(family: Family, level: Level, rng: &mut Rng) -> Riddle {
            match family { $(Family::$name => $build(level, rng)),* }
        }
    };
}

families! {
    Sequences "Suite logique" numbers::sequences,
    Operators "Signes perdus" numbers::operators,
    Pyramid "Pyramide" numbers::pyramid,
    Magic "Carré magique" numbers::magic,
    Symbols "Équation en formes" numbers::symbols,
    Coins "Tirelire" numbers::coins,
    Calendar "Calendrier" numbers::calendar,
    Clock "Horloge" numbers::clock,
    Lamps "Lampes" numbers::lamps,
    Balance "Balances" numbers::balance,
    Suspects "Menteurs" logic::suspects,
    Ranking "Classement" logic::ranking,
    Mastermind "Code secret" logic::mastermind,
    Ages "Âges" logic::ages,
    Simon "Mémoire de couleurs" memory::simon,
    Recall "Mémoire flash" memory::recall,
    Vanished "Disparition" memory::vanished,
    Cubes "Cubes cachés" spatial::cubes,
    Maze "Labyrinthe" spatial::maze,
    Wires "Fils emmêlés" spatial::wires,
    Laser "Rayon laser" spatial::laser,
    Robot "Robot" spatial::robot,
    Gears "Engrenages" spatial::gears,
    Rotation "Pièce tournée" spatial::rotation,
    Folding "Pliage" spatial::folding,
    Matrix "Matrice" spatial::matrix,
    OddOne "Assiette intruse" spatial::odd_one,
    Sudoku "Mini-sudoku" spatial::sudoku,
    Dominoes "Dominos" spatial::dominoes,
    Crowd "Coup d'œil" spatial::crowd,
    Counting "Comptage" spatial::counting,
    Anagram "Anagramme" letters::anagram,
    Caesar "Code de César" letters::caesar,
    Morse "Morse" letters::morse,
    Vowels "Voyelles envolées" letters::vowels,
    Numbered "Lettres en chiffres" letters::numbered,
    WordGrid "Mot caché" letters::word_grid,
    OddWord "Mot intrus" letters::odd_word,
    Glyphs "Symboles" letters::glyphs,
    Stroop "Encre piégée" letters::stroop,
    Initials "Acrostiche" letters::initials,
    Geography "Géographie" bank::geography,
    Science "Sciences" bank::science,
    Arts "Arts et lettres" bank::arts,
    Screen "Écrans" bank::screen,
    History "Histoire" bank::history,
    Versus "Le duel" bank::versus,
    Teasers "Devinette" curated::teasers,
    Proverbs "Proverbe" curated::proverbs,
    Charades "Charade" curated::charades,
    TrueFalse "Vrai ou faux" curated::true_false,
    Idioms "Expression" curated::idioms,
}

impl Family {
    /// Questions de culture, tirées de la banque ou écrites à la main.
    pub const TRIVIA: &'static [Family] = &[
        Family::Geography,
        Family::Science,
        Family::Arts,
        Family::Screen,
        Family::History,
        Family::Versus,
        Family::Proverbs,
        Family::TrueFalse,
        Family::Idioms,
    ];

    /// Énigmes à choix de texte, lisibles d'un coup d'œil : celles des épreuves au chrono serré.
    pub const QUICK: &'static [Family] = &[
        Family::Operators,
        Family::Coins,
        Family::Clock,
        Family::OddWord,
        Family::Stroop,
        Family::Recall,
        Family::Vanished,
        Family::Wires,
        Family::Gears,
        Family::WordGrid,
        Family::Geography,
        Family::Science,
        Family::Arts,
        Family::Screen,
        Family::History,
        Family::Versus,
        Family::Proverbs,
        Family::TrueFalse,
        Family::Idioms,
    ];

    /// Familles générées par le code, sans données ni texte écrit à la main.
    pub fn procedural(self) -> bool {
        self < Family::Geography
    }

    /// Temps de réflexion raisonnable, en secondes. Sert au rythme des épreuves et aux bots.
    pub fn seconds(self, level: Level) -> f32 {
        let base = match self {
            Family::Stroop | Family::Crowd | Family::TrueFalse | Family::OddWord => 4.0,
            Family::Recall | Family::Vanished | Family::Versus | Family::Proverbs => 6.0,
            Family::Geography | Family::Science | Family::Arts | Family::Screen | Family::History => 6.0,
            Family::Mastermind | Family::Suspects | Family::Sudoku | Family::Folding | Family::Morse => 18.0,
            Family::Numbered | Family::Caesar | Family::Balance | Family::Robot | Family::Glyphs => 15.0,
            _ => 10.0,
        };
        base * [0.8, 1.0, 1.3][level.clamp(1, 3) as usize - 1]
    }
}
