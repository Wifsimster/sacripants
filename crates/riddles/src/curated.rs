//! Énigmes écrites à la main. Une ligne de fichier par énigme, champs séparés par « | ».

use std::sync::OnceLock;

use crate::{Level, Riddle, make, rng::Rng};

type Rows = Vec<Vec<&'static str>>;

fn rows(cell: &'static OnceLock<Rows>, text: &'static str) -> &'static Rows {
    cell.get_or_init(|| {
        text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('|').map(str::trim).collect()).collect()
    })
}

macro_rules! file {
    ($fn:ident, $path:literal) => {
        pub fn $fn() -> &'static Rows {
            static CELL: OnceLock<Rows> = OnceLock::new();
            rows(&CELL, include_str!(concat!("../data/", $path)))
        }
    };
}

file!(teaser_rows, "devinettes.txt");
file!(proverb_rows, "proverbes.txt");
file!(charade_rows, "charades.txt");
file!(truth_rows, "vraifaux.txt");
file!(idiom_rows, "expressions.txt");

/// Trois autres valeurs de la même colonne, différentes de `good`.
fn others(rng: &mut Rng, rows: &Rows, col: usize, good: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    while out.len() < 3 {
        let w = rng.pick(rows)[col].split(';').next().unwrap_or_default().trim();
        if w != good && !out.iter().any(|o| o == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// Le mot sans son article : « l'ombre » et « ton ombre » sont une seule et même réponse.
fn bare(answer: &str) -> String {
    let answer = answer.trim().to_lowercase();
    let cut = ["l'", "le ", "la ", "les ", "un ", "une ", "des ", "ton ", "ta ", "tes ", "mon ", "ma ", "mes ", "son ", "sa ", "ses "];
    cut.iter().find_map(|a| answer.strip_prefix(a)).unwrap_or(&answer).to_string()
}

pub fn teasers(_level: Level, rng: &mut Rng) -> Riddle {
    let row = rng.pick(teaser_rows());
    let fits = |w: &str| row[1].split(';').any(|v| bare(v) == bare(w));
    let good = row[1].split(';').next().unwrap_or_default().trim();
    let bad = loop {
        // Aucun leurre ne doit être, lui aussi, une réponse acceptable.
        let bad = others(rng, teaser_rows(), 1, good);
        if !bad.iter().any(|w| fits(w)) {
            break bad;
        }
    };
    make::choice(rng, row[0], None, good, bad, format!("Réponse : {good}."))
}

pub fn proverbs(_level: Level, rng: &mut Rng) -> Riddle {
    let row = rng.pick(proverb_rows());
    let bad = others(rng, proverb_rows(), 1, row[1]);
    let why = row[0].replace('…', &format!(" {} ", row[1])).split_whitespace().collect::<Vec<_>>().join(" ");
    let why = why.replace("' ", "'").replace(" .", ".");
    let why = if why.ends_with(['.', '»']) { why } else { format!("{why}.") };
    make::choice(rng, "Complète le proverbe.", Some(row[0].into()), row[1], bad, why)
}

pub fn charades(_level: Level, rng: &mut Rng) -> Riddle {
    let row = rng.pick(charade_rows());
    let bad = others(rng, charade_rows(), 2, row[2]);
    make::choice(rng, format!("{} {} Mon tout ?", row[0], row[1]), None, row[2], bad, format!("Mon tout est « {} ».", row[2]))
}

pub fn true_false(_level: Level, rng: &mut Rng) -> Riddle {
    let row = rng.pick(truth_rows());
    let options = vec!["Vrai".to_string(), "Faux".to_string()];
    make::ordered("Vrai ou faux ?", Some(row[1].into()), options, usize::from(row[0] == "F"), row[2])
}

pub fn idioms(_level: Level, rng: &mut Rng) -> Riddle {
    let row = rng.pick(idiom_rows());
    let bad = others(rng, idiom_rows(), 1, row[1]);
    let why = format!("« {} » : {}.", row[0], row[1]);
    make::choice(rng, "Que veut dire cette expression ?", Some(row[0].into()), row[1], bad, why)
}

/// Nombre d'énigmes écrites à la main.
pub fn count() -> usize {
    [teaser_rows(), proverb_rows(), charade_rows(), truth_rows(), idiom_rows()].iter().map(|r| r.len()).sum()
}
