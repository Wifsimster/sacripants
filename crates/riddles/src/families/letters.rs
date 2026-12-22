//! Jeux de lettres et messages codés.

use crate::{
    Level, Riddle, Show, make, normalize,
    rng::Rng,
    sketch::{Ink, Shape, Sketch},
    words::{CATEGORIES, Category},
};

/// Un mot dont la longueur convient au niveau, avec sa catégorie.
fn word(level: Level, rng: &mut Rng) -> (&'static Category, &'static str, String) {
    let (lo, hi) = [(4, 6), (6, 8), (8, 11)][level as usize - 1];
    loop {
        let cat = rng.pick(&CATEGORIES);
        let w = *rng.pick(cat.words);
        let plain = normalize(w);
        if (lo..=hi).contains(&plain.len()) {
            return (cat, w, plain);
        }
    }
}

fn spaced(s: &str) -> String {
    s.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
}

pub fn anagram(level: Level, rng: &mut Rng) -> Riddle {
    let (cat, w, plain) = word(level, rng);
    let mut mixed: Vec<char> = plain.chars().collect();
    while mixed.iter().collect::<String>() == plain {
        rng.shuffle(&mut mixed);
    }
    // Un même jeu de lettres peut donner plusieurs mots de la catégorie : tous sont acceptés.
    let sorted = |s: &str| {
        let mut c: Vec<char> = s.chars().collect();
        c.sort_unstable();
        c
    };
    let key = sorted(&plain);
    let mut answers = vec![w.to_string()];
    answers
        .extend(cat.words.iter().filter(|o| **o != w && sorted(&normalize(o)) == key).map(|o| o.to_string()));
    let show = Show::Big(spaced(&mixed.iter().collect::<String>()));
    make::word(
        format!("Remets les lettres dans l'ordre. Indice : {}.", cat.hint),
        show,
        answers,
        format!("C'était « {w} »."),
    )
}

pub fn caesar(level: Level, rng: &mut Rng) -> Riddle {
    let (cat, w, plain) = word(level, rng);
    let k = if level == 1 { rng.int(1, 2) } else { rng.int(1, 5) } as u8;
    let coded: String = plain.bytes().map(|b| char::from(b'A' + (b - b'A' + k) % 26)).collect();
    let step = if k == 1 { "1 cran".to_string() } else { format!("{k} crans") };
    let ask = format!("Chaque lettre a été avancée de {step} dans l'alphabet. Retrouve {}.", cat.hint);
    make::word(
        ask,
        Show::Big(spaced(&coded)),
        vec![w.to_string()],
        format!("En reculant de {step} : « {w} »."),
    )
}

const MORSE: [&str; 26] = [
    ".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--", "-.", "---",
    ".--.", "--.-", ".-.", "...", "-", "..-", "...-", ".--", "-..-", "-.--", "--..",
];

fn morse_mark(s: &mut Sketch, x: f32, y: f32, code: &str, u: f32, ink: Ink) -> f32 {
    let mut cx = x;
    for m in code.chars() {
        let w = if m == '-' { 2.6 * u } else { u };
        s.flat(cx, y - u / 2.0, w, u, u / 2.0, ink);
        cx += w + u * 0.7;
    }
    cx - x
}

pub fn morse(level: Level, rng: &mut Rng) -> Riddle {
    let (cat, w, plain) = word(level.min(2), rng);
    let mut s = Sketch::new(560.0, 300.0);
    // Message, sur une ou deux lignes.
    let per_line = if plain.len() > 5 { plain.len().div_ceil(2) } else { plain.len() };
    for (i, b) in plain.bytes().enumerate() {
        let (col, row) = (i % per_line, i / per_line);
        let gap = 540.0 / per_line as f32;
        let (x, y) = (14.0 + col as f32 * gap, 26.0 + row as f32 * 44.0);
        s.flat(x - 4.0, y - 17.0, gap - 6.0, 34.0, 8.0, Ink::White);
        morse_mark(&mut s, x + 4.0, y, MORSE[(b - b'A') as usize], 10.0, Ink::Red);
    }
    // Table de lecture : complète, ou limitée aux lettres utiles et à quelques leurres.
    let mut letters: Vec<usize> = (0..26).collect();
    if level == 1 {
        let mut used: Vec<usize> = plain.bytes().map(|b| (b - b'A') as usize).collect();
        used.extend((0..4).map(|_| rng.below(26)));
        letters.retain(|l| used.contains(l));
    }
    for (k, l) in letters.iter().enumerate() {
        let (x, y) = (22.0 + (k % 7) as f32 * 78.0, 140.0 + (k / 7) as f32 * 40.0);
        s.text(x, y, 22.0, Ink::Dark, crate::letter(*l).to_string());
        morse_mark(&mut s, x + 13.0, y, MORSE[*l], 4.7, Ink::Dark);
    }
    let ask = format!("Déchiffre ce message en morse. Indice : {}.", cat.hint);
    make::word(ask, Show::Sketch(s), vec![w.to_string()], format!("Le message était « {w} »."))
}

pub fn vowels(level: Level, rng: &mut Rng) -> Riddle {
    loop {
        let (cat, w, plain) = word(level, rng);
        let is_vowel = |c: char| "AEIOUY".contains(c);
        let hidden = |s: &str| s.chars().map(|c| if is_vowel(c) { '_' } else { c }).collect::<String>();
        let mask = hidden(&plain);
        // Le trou doit désigner un seul mot de la catégorie, et garder assez de consonnes pour être lisible.
        let twins = cat.words.iter().filter(|o| hidden(&normalize(o)) == mask).count();
        if twins > 1 || mask.chars().filter(|c| *c != '_').count() < 2 {
            continue;
        }
        let ask = format!("Les voyelles se sont envolées ! Retrouve {}.", cat.hint);
        return make::word(ask, Show::Big(spaced(&mask)), vec![w.to_string()], format!("C'était « {w} »."));
    }
}

pub fn numbered(level: Level, rng: &mut Rng) -> Riddle {
    let (cat, w, plain) = word(level, rng);
    let back = level == 3;
    let code: Vec<String> = plain
        .bytes()
        .map(|b| {
            let n = b - b'A' + 1;
            (if back { 27 - n } else { n }).to_string()
        })
        .collect();
    let rule = if back { "A = 26, B = 25… Z = 1" } else { "A = 1, B = 2… Z = 26" };
    let ask = format!("{rule}. Retrouve {}.", cat.hint);
    make::word(ask, Show::Big(code.join(" · ")), vec![w.to_string()], format!("Le mot était « {w} »."))
}

pub fn word_grid(level: Level, rng: &mut Rng) -> Riddle {
    let n = [6, 7, 9][level as usize - 1];
    let cat = rng.pick(&CATEGORIES);
    let fit: Vec<&str> =
        cat.words.iter().copied().filter(|w| (4..=n).contains(&normalize(w).len())).collect();
    let picks = rng.sample(&fit, 4);
    let plain = normalize(picks[0]);
    let dirs: &[(i32, i32)] = match level {
        1 => &[(1, 0), (0, 1)],
        2 => &[(1, 0), (0, 1), (1, 1)],
        _ => &[(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, -1), (1, -1), (-1, 1)],
    };
    let count = |grid: &[u8], w: &str| {
        let w = w.as_bytes();
        let at = |x: i32, y: i32| {
            let ok = (0..n as i32).contains(&x) && (0..n as i32).contains(&y);
            ok.then(|| grid[(y * n as i32 + x) as usize])
        };
        let all = [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, -1), (1, -1), (-1, 1)];
        let mut hits = 0;
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                for (dx, dy) in all {
                    let mut chars = w.iter().enumerate();
                    hits +=
                        usize::from(chars.all(|(i, b)| at(x + dx * i as i32, y + dy * i as i32) == Some(*b)));
                }
            }
        }
        hits
    };
    loop {
        // Des lettres prises dans les mots proposés : chercher une lettre rare ne suffit pas.
        let pool: Vec<u8> =
            picks.iter().flat_map(|w| normalize(w).into_bytes()).chain(*b"AEIRSTLNO").collect();
        let mut grid: Vec<u8> = (0..n * n).map(|_| *rng.pick(&pool)).collect();
        let (dx, dy) = *rng.pick(dirs);
        let len = plain.len() as i32;
        let span = |d: i32| match d {
            1 => (0, n as i32 - len),
            -1 => (len - 1, n as i32 - 1),
            _ => (0, n as i32 - 1),
        };
        let ((x0, x1), (y0, y1)) = (span(dx), span(dy));
        let (x, y) = (rng.int(x0.into(), x1.into()) as i32, rng.int(y0.into(), y1.into()) as i32);
        for (i, b) in plain.bytes().enumerate() {
            grid[((y + dy * i as i32) * n as i32 + x + dx * i as i32) as usize] = b;
        }
        if picks[1..].iter().any(|w| count(&grid, &normalize(w)) > 0) {
            continue;
        }
        let u = 270.0 / n as f32;
        let mut s = Sketch::new(286.0, 286.0);
        s.rect(4.0, 4.0, 278.0, 278.0, 14.0, Ink::White);
        for (i, b) in grid.iter().enumerate() {
            let (cx, cy) = (8.0 + (i % n) as f32 * u + u / 2.0, 8.0 + (i / n) as f32 * u + u / 2.0);
            s.text(cx, cy, u * 0.68, Ink::Dark, char::from(*b).to_string());
        }
        let bad = picks[1..].iter().map(|w| normalize(w)).collect();
        let why = format!("« {plain} » était caché dans la grille.");
        return make::choice(rng, "Quel mot se cache dans la grille ?", Show::Sketch(s), plain, bad, why);
    }
}

pub fn odd_word(level: Level, rng: &mut Rng) -> Riddle {
    // Au niveau 3, les catégories se ressemblent davantage.
    let close: [(usize, usize); 6] = [(1, 2), (2, 1), (4, 11), (11, 4), (1, 12), (12, 1)];
    let (a, b) = if level == 3 {
        *rng.pick(&close)
    } else {
        let s = rng.sample(&(0..CATEGORIES.len()).collect::<Vec<_>>(), 2);
        (s[0], s[1])
    };
    let good = *rng.pick(CATEGORIES[b].words);
    let bad = rng.sample(CATEGORIES[a].words, 3).iter().map(|w| w.to_string()).collect();
    let why = format!("Les trois autres sont des {}.", CATEGORIES[a].plural);
    make::choice(rng, "Quel est l'intrus ?", Show::Nothing, good, bad, why)
}

pub fn glyphs(level: Level, rng: &mut Rng) -> Riddle {
    let (cat, w, plain) = word(level.min(2), rng);
    let mut letters: Vec<char> = plain.chars().collect();
    letters.sort_unstable();
    letters.dedup();
    let mut signs: Vec<(Shape, Ink)> =
        Shape::ALL.iter().flat_map(|s| [Ink::Red, Ink::Blue, Ink::Green].map(|i| (*s, i))).collect();
    rng.shuffle(&mut signs);
    let sign = |c: char| signs[letters.iter().position(|l| *l == c).expect("lettre du mot")];
    let u = (540.0 / plain.len() as f32).min(70.0);
    let mut s = Sketch::new(560.0, 200.0);
    let x0 = 280.0 - u * (plain.len() - 1) as f32 / 2.0;
    for (i, c) in plain.chars().enumerate() {
        let x = x0 + i as f32 * u;
        s.rect(x - u / 2.0 + 3.0, 10.0, u - 6.0, u, 10.0, Ink::White);
        let (shape, ink) = sign(c);
        s.shape(shape, x, 10.0 + u / 2.0, u * 0.32, 0.0, ink);
    }
    // La légende donne presque toutes les lettres ; les manquantes se devinent.
    let missing = [0, 1, 2][level as usize - 1];
    let mut key = letters.clone();
    rng.shuffle(&mut key);
    let shown = key.len() - missing.min(key.len() - 2);
    let gap = 540.0 / shown as f32;
    for (i, c) in key[..shown].iter().enumerate() {
        let x = 10.0 + gap * (i as f32 + 0.5);
        let (shape, ink) = sign(*c);
        s.shape(shape, x - 13.0, 150.0, 13.0, 0.0, ink).text(x + 14.0, 150.0, 26.0, Ink::Dark, c.to_string());
    }
    let ask = if missing == 0 {
        "Déchiffre le message."
    } else {
        "Déchiffre le message, même si la légende est incomplète."
    };
    make::word(
        format!("{ask} Indice : {}.", cat.hint),
        Show::Sketch(s),
        vec![w.to_string()],
        format!("C'était « {w} »."),
    )
}

pub fn stroop(level: Level, rng: &mut Rng) -> Riddle {
    let inks = rng.sample(&Ink::VIVID, 4);
    let (word, color) = (inks[0], inks[1]);
    let by_word = level > 1 && rng.chance(0.5);
    let mut s = Sketch::new(420.0, 130.0);
    s.rect(4.0, 4.0, 412.0, 122.0, 24.0, if level == 3 { inks[2] } else { Ink::White });
    if level == 3 {
        s.flat(40.0, 24.0, 340.0, 82.0, 18.0, Ink::White);
    }
    s.text(210.0, 65.0, 64.0, color, word.name().to_uppercase());
    let good = if by_word { word } else { color };
    let bad = inks.iter().filter(|i| **i != good).map(|i| i.name().to_string()).collect();
    let ask = if by_word { "Quel mot est écrit ?" } else { "De quelle couleur est l'encre du mot ?" };
    let why = format!("Le mot « {} » était écrit en {}.", word.name(), color.name());
    make::choice(rng, ask, Show::Sketch(s), good.name(), bad, why)
}

pub fn initials(level: Level, rng: &mut Rng) -> Riddle {
    let (lo, hi, last) = [(4, 5, false), (5, 6, false), (5, 6, true)][level as usize - 1];
    let all: Vec<&str> = CATEGORIES.iter().flat_map(|c| c.words.iter().copied()).collect();
    loop {
        let cat = rng.pick(&CATEGORIES);
        let w = *rng.pick(cat.words);
        let plain = normalize(w);
        if !(lo..=hi).contains(&plain.len()) {
            continue;
        }
        let mut lines: Vec<String> = Vec::new();
        for c in plain.chars() {
            let fits = |o: &&str| {
                let n = normalize(o);
                (if last { n.ends_with(c) } else { n.starts_with(c) }) && n != plain && !lines.contains(&n)
            };
            let options: Vec<&str> = all.iter().copied().filter(|o| fits(o)).collect();
            if options.is_empty() {
                break;
            }
            lines.push(normalize(rng.pick(&options)));
        }
        if lines.len() < plain.len() {
            continue;
        }
        let which = if last { "dernière" } else { "première" };
        let ask = format!("Lis la {which} lettre de chaque mot. Indice : {}.", cat.hint);
        let mut s = Sketch::new(300.0, 46.0 * lines.len() as f32 + 8.0);
        for (i, l) in lines.iter().enumerate() {
            let y = 4.0 + 46.0 * i as f32;
            s.rect(4.0, y + 2.0, 292.0, 40.0, 10.0, Ink::White).text(
                150.0,
                y + 22.0,
                24.0,
                Ink::Dark,
                l.clone(),
            );
        }
        return make::word(ask, Show::Sketch(s), vec![w.to_string()], format!("On lisait « {w} »."));
    }
}
