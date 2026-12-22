//! Questions de culture, assemblées à partir de tables de faits issues de Wikidata (CC0).
//!
//! Les tables sont triées du plus connu au moins connu : le niveau de difficulté élargit la fenêtre de tirage.

use std::sync::OnceLock;

use crate::{Level, Riddle, Show, make, normalize, rng::Rng};

/// Une ligne de table : le sujet, puis ses attributs.
pub struct Fact {
    pub name: &'static str,
    cells: Vec<&'static str>,
}

impl Fact {
    fn text(&self, col: usize) -> &'static str {
        self.cells.get(col).copied().unwrap_or_default()
    }

    fn number(&self, col: usize) -> Option<f64> {
        self.text(col).parse().ok()
    }
}

macro_rules! tables {
    ($($name:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(non_camel_case_types)]
        pub enum Table { $($name),* }

        impl Table {
            pub const ALL: &'static [Table] = &[$(Table::$name),*];

            pub fn facts(self) -> &'static [Fact] {
                static CACHE: [OnceLock<Vec<Fact>>; Table::ALL.len()] = [const { OnceLock::new() }; Table::ALL.len()];
                CACHE[self as usize].get_or_init(|| parse(match self {
                    $(Table::$name => include_str!(concat!("../data/", stringify!($name), ".tsv"))),*
                }))
            }
        }
    };
}

tables! {
    countries, cities, departments, rivers, mountains, elements, moons, inventions, films, animated, series, games,
    books, paintings, music, albums, people, heritage, museums, battles, olympics, dishes, brands, clubs, characters,
}

fn parse(text: &'static str) -> Vec<Fact> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut cells = l.split('\t');
            Fact { name: cells.next().unwrap_or_default(), cells: cells.collect() }
        })
        .collect()
}

/// Sujets assez connus pour le niveau.
fn window(table: Table, level: Level) -> &'static [Fact] {
    let all = table.facts();
    let share = [0.12, 0.38, 1.0][level as usize - 1];
    let n = ((all.len() as f32 * share) as usize).max(40).min(all.len());
    &all[..n]
}

/// Vrai si l'un des mots importants de `a` se lit déjà dans `b` : la question se trahirait.
fn leaks(a: &str, b: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 3).map(normalize).collect()
    };
    let in_b = words(b);
    words(a).iter().any(|w| in_b.contains(w))
}

/// « De quel X est-ce ? » : on montre le sujet, on demande l'attribut.
fn forward(level: Level, rng: &mut Rng, table: Table, col: usize, ask: &str, why: &str) -> Riddle {
    let facts = window(table, level);
    loop {
        let f = rng.pick(facts);
        let good = f.text(col);
        if good.is_empty() || good.contains('|') || leaks(good, f.name) {
            continue;
        }
        let mut bad: Vec<String> = Vec::new();
        for _ in 0..200 {
            let w = rng.pick(facts).text(col);
            if bad.len() < 3 && !w.is_empty() && !w.contains('|') && w != good && !bad.iter().any(|b| b == w)
            {
                bad.push(w.to_string());
            }
        }
        if bad.len() == 3 {
            let why = why.replace("{s}", f.name).replace("{a}", good);
            return make::choice(rng, ask, Show::Big(f.name.into()), good, bad, why);
        }
    }
}

/// Question inverse : on montre l'attribut, on demande le sujet.
fn reverse(level: Level, rng: &mut Rng, table: Table, col: usize, ask: &str, why: &str) -> Riddle {
    let facts = window(table, level);
    loop {
        let f = rng.pick(facts);
        let shown = f.text(col);
        if shown.is_empty() || shown.contains('|') || leaks(shown, f.name) {
            continue;
        }
        let mut bad: Vec<String> = Vec::new();
        for _ in 0..200 {
            let w = rng.pick(facts);
            let other = !w.text(col).is_empty() && w.text(col).split('|').all(|t| t != shown);
            if bad.len() < 3 && other && !leaks(shown, w.name) && !bad.iter().any(|b| b == w.name) {
                bad.push(w.name.to_string());
            }
        }
        if bad.len() == 3 {
            let why = why.replace("{s}", f.name).replace("{a}", shown);
            return make::choice(rng, ask, Show::Big(shown.into()), f.name, bad, why);
        }
    }
}

/// « En quelle année ? », avec des dates voisines comme leurres.
fn dated(level: Level, rng: &mut Rng, table: Table, col: usize, ask: &str, why: &str) -> Riddle {
    let facts = window(table, level);
    loop {
        let f = rng.pick(facts);
        let Some(year) = f.number(col).map(|y| y as i64) else { continue };
        if f.name.contains(&year.to_string()) {
            continue;
        }
        // Plus l'époque est lointaine, plus les leurres s'écartent.
        let spread = [14, 9, 6][level as usize - 1] + (2026 - year).max(0) / 25;
        let mut bad: Vec<String> = Vec::new();
        while bad.len() < 3 {
            let y = year + rng.int(-spread, spread);
            let far = |other: i64| (other - y).abs() >= (spread / 6).max(1);
            let apart = far(year) && bad.iter().all(|b| b.parse().is_ok_and(far));
            if apart && y <= 2026 && y > 0 {
                bad.push(y.to_string());
            }
        }
        let why = why.replace("{s}", f.name).replace("{a}", &year.to_string());
        return make::choice(rng, ask, Show::Big(f.name.into()), year.to_string(), bad, why);
    }
}

/// Compare quatre sujets sur une mesure. `largest` : on cherche la plus grande valeur.
fn compare(
    level: Level,
    rng: &mut Rng,
    table: Table,
    col: usize,
    largest: bool,
    ask: &str,
    unit: &str,
) -> Riddle {
    let facts = window(table, level);
    let dated = unit.is_empty();
    loop {
        let mut picks: Vec<(&str, f64)> = Vec::new();
        while picks.len() < if level == 1 { 3 } else { 4 } {
            let f = rng.pick(facts);
            if let Some(v) = f.number(col)
                && !picks.iter().any(|p| p.0 == f.name)
            {
                picks.push((f.name, v));
            }
        }
        picks.sort_by(|a, b| if largest { b.1.total_cmp(&a.1) } else { a.1.total_cmp(&b.1) });
        let (best, next) = (picks[0].1, picks[1].1);
        // Un écart net évite les questions discutables : sources et années de mesure varient.
        let clear = if dated { (best - next).abs() >= 2.0 } else { best.max(next) > best.min(next) * 1.12 };
        let spoiled = dated && picks.iter().any(|p| p.0.contains(|c: char| c.is_ascii_digit()));
        if !clear || spoiled {
            continue;
        }
        // Les tables sont en mètres et en mètres carrés.
        let scale = match unit {
            "km" => 1e3,
            "km²" => 1e6,
            _ => 1.0,
        };
        let show = |v: f64| if dated { format!("{v:.0}") } else { format!("{} {unit}", grouped(v / scale)) };
        let why = format!("{} : {}. Ensuite, {} : {}.", picks[0].0, show(best), picks[1].0, show(next));
        let bad = picks[1..].iter().map(|p| p.0.to_string()).collect();
        return make::choice(rng, ask, Show::Nothing, picks[0].0, bad, why);
    }
}

/// 1234567 → « 1 234 567 ».
fn grouped(v: f64) -> String {
    let digits = format!("{v:.0}");
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

pub fn geography(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(16) {
        0..=2 => {
            forward(level, rng, countries, 0, "Quelle est la capitale de ce pays ?", "{s} : capitale {a}.")
        }
        3..=4 => {
            reverse(level, rng, countries, 0, "De quel pays est-ce la capitale ?", "{a} : capitale, {s}.")
        }
        5 => forward(level, rng, countries, 1, "Sur quel continent se trouve ce pays ?", "{s} : {a}."),
        6..=7 => forward(level, rng, cities, 0, "Dans quel pays se trouve cette ville ?", "{s} : {a}."),
        8 => reverse(level, rng, cities, 0, "Laquelle de ces villes se trouve dans ce pays ?", "{a} : {s}."),
        9 => forward(level, rng, departments, 1, "Quel est le chef-lieu de ce département ?", "{s} : {a}."),
        10 => forward(level, rng, departments, 0, "Quel est le numéro de ce département ?", "{s} : {a}."),
        11 => forward(level, rng, rivers, 0, "Où se jette ce cours d'eau ?", "{s} : {a}."),
        12 => forward(level, rng, mountains, 0, "Dans quel pays se trouve ce relief ?", "{s} : {a}."),
        13 => {
            forward(level, rng, heritage, 0, "Dans quel pays se trouve ce site de l'Unesco ?", "{s} : {a}.")
        }
        14 => forward(level, rng, dishes, 0, "De quel pays vient cette spécialité ?", "{s} : {a}."),
        _ => forward(level, rng, museums, 0, "Dans quelle ville se trouve ce musée ?", "{s} : {a}."),
    }
}

pub fn science(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(8) {
        0..=1 => forward(level, rng, elements, 0, "Quel est le symbole chimique ?", "{s} : {a}."),
        2 => reverse(
            level,
            rng,
            elements,
            0,
            "Quel élément chimique se cache derrière ce symbole ?",
            "{a} : {s}.",
        ),
        3 => forward(level, rng, elements, 1, "Quel est le numéro atomique ?", "{s} : {a}."),
        4 => forward(level, rng, moons, 0, "Autour de quel astre tourne ce satellite ?", "{s} : {a}."),
        _ => forward(
            level,
            rng,
            inventions,
            0,
            "À qui attribue-t-on cette découverte ou invention ?",
            "{s} : {a}.",
        ),
    }
}

pub fn arts(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(10) {
        0..=2 => forward(level, rng, books, 0, "Qui a écrit cette œuvre ?", "« {s} » : {a}."),
        3 => reverse(
            level,
            rng,
            books,
            0,
            "Laquelle de ces œuvres a été écrite par cette personne ?",
            "{a} : « {s} ».",
        ),
        4..=5 => forward(level, rng, paintings, 0, "Qui a peint ce tableau ?", "« {s} » : {a}."),
        6 => {
            reverse(level, rng, paintings, 0, "Lequel de ces tableaux est de cette main ?", "{a} : « {s} ».")
        }
        7..=8 => forward(level, rng, music, 0, "Qui a composé cette œuvre ?", "« {s} » : {a}."),
        _ => forward(level, rng, characters, 0, "Qui a créé ce personnage ?", "{s} : {a}."),
    }
}

pub fn screen(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(12) {
        0..=2 => forward(level, rng, films, 0, "Qui a réalisé ce film ?", "« {s} » : {a}."),
        3 => reverse(level, rng, films, 0, "Lequel de ces films est de cette personne ?", "{a} : « {s} »."),
        4..=5 => dated(level, rng, films, 1, "En quelle année ce film est-il sorti ?", "« {s} » : {a}."),
        6 => dated(
            level,
            rng,
            animated,
            1,
            "En quelle année ce film d'animation est-il sorti ?",
            "« {s} » : {a}.",
        ),
        7 => forward(level, rng, games, 0, "Quel studio a développé ce jeu vidéo ?", "« {s} » : {a}."),
        8 => dated(level, rng, games, 1, "En quelle année ce jeu vidéo est-il sorti ?", "« {s} » : {a}."),
        9 => {
            dated(level, rng, series, 1, "En quelle année cette série a-t-elle commencé ?", "« {s} » : {a}.")
        }
        10 => forward(level, rng, albums, 0, "De qui est cet album ?", "« {s} » : {a}."),
        _ => dated(level, rng, albums, 1, "En quelle année cet album est-il sorti ?", "« {s} » : {a}."),
    }
}

pub fn history(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(9) {
        0..=2 => dated(level, rng, people, 0, "En quelle année est née cette personnalité ?", "{s} : {a}."),
        3..=4 => {
            dated(level, rng, battles, 0, "En quelle année cette bataille a-t-elle eu lieu ?", "{s} : {a}.")
        }
        5 => dated(level, rng, brands, 1, "En quelle année cette entreprise est-elle née ?", "{s} : {a}."),
        6 => forward(level, rng, brands, 0, "De quel pays vient cette entreprise ?", "{s} : {a}."),
        7 => dated(level, rng, people, 1, "En quelle année est morte cette personnalité ?", "{s} : {a}."),
        _ => forward(level, rng, olympics, 0, "Quelle ville a accueilli ces Jeux ?", "{s} : {a}."),
    }
}

pub fn versus(level: Level, rng: &mut Rng) -> Riddle {
    use Table::*;
    match rng.below(14) {
        0 => compare(level, rng, countries, 2, true, "Quel pays est le plus peuplé ?", "habitants"),
        1 => compare(level, rng, countries, 2, false, "Quel pays est le moins peuplé ?", "habitants"),
        2 => compare(level, rng, countries, 3, true, "Quel pays est le plus vaste ?", "km²"),
        3 => compare(level, rng, cities, 1, true, "Quelle ville est la plus peuplée ?", "habitants"),
        4 => compare(level, rng, rivers, 1, true, "Quel cours d'eau est le plus long ?", "km"),
        5 => compare(level, rng, mountains, 1, true, "Quel sommet est le plus haut ?", "m"),
        6..=7 => compare(level, rng, films, 1, false, "Quel film est sorti en premier ?", ""),
        8 => compare(level, rng, games, 1, false, "Quel jeu vidéo est sorti en premier ?", ""),
        9 => compare(level, rng, albums, 1, false, "Quel album est sorti en premier ?", ""),
        10..=11 => compare(level, rng, people, 0, false, "Qui est né en premier ?", ""),
        12 => compare(level, rng, battles, 0, false, "Quelle bataille a eu lieu en premier ?", ""),
        _ => compare(level, rng, brands, 1, false, "Quelle entreprise est la plus ancienne ?", ""),
    }
}

/// Nombre de faits, et nombre de questions distinctes qu'ils permettent (hors ordre et choix des leurres).
pub fn census() -> (usize, u128) {
    let facts: usize =
        Table::ALL.iter().map(|t| t.facts().iter().map(|f| f.cells.len()).sum::<usize>()).sum();
    let sets = |table: Table, col: usize| -> u128 {
        let n = table.facts().iter().filter(|f| f.number(col).is_some()).count() as u128;
        if n < 4 { 0 } else { n * (n - 1) * (n - 2) * (n - 3) / 24 }
    };
    use Table::*;
    let duels = 2 * sets(countries, 2)
        + sets(countries, 3)
        + sets(cities, 1)
        + sets(rivers, 1)
        + sets(mountains, 1)
        + sets(films, 1)
        + sets(games, 1)
        + sets(albums, 1)
        + sets(people, 0)
        + sets(battles, 0)
        + sets(brands, 1);
    (facts, duels)
}
