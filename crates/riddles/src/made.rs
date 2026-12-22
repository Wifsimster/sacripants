//! Énigmes fabriquées : chaque graine en donne une nouvelle, toujours avec une seule bonne réponse.

use crate::{Level, Riddle, make, normalize, rng::Rng, words::CATEGORIES};

pub fn sequences(level: Level, rng: &mut Rng) -> Riddle {
    let n = 5;
    let (terms, why): (Vec<i64>, String) = match (level, rng.below(4)) {
        (1, 0..=2) => {
            let (a, d) = (rng.int(1, 60), rng.int(2, 14));
            if rng.chance(0.3) {
                let a = a + d * 6;
                ((0..=n).map(|i| a - d * i).collect(), format!("On retire {d} à chaque fois."))
            } else {
                ((0..=n).map(|i| a + d * i).collect(), format!("On ajoute {d} à chaque fois."))
            }
        }
        (1, _) => {
            let (a, k) = (rng.int(1, 9), rng.int(2, 3));
            ((0..=n).map(|i| a * k.pow(i as u32)).collect(), format!("On multiplie par {k} à chaque fois."))
        }
        (2, 0) => {
            let (a, d, e) = (rng.int(1, 40), rng.int(1, 9), rng.int(1, 6));
            let terms = (0..=n).map(|i| a + d * i + e * i * (i - 1) / 2).collect();
            (terms, format!("L'écart commence à {d} et grandit de {e} à chaque pas."))
        }
        (2, 1) => {
            let (a, p, m) = (rng.int(10, 60), rng.int(5, 20), rng.int(1, 4));
            let mut t = vec![a];
            for i in 0..n {
                t.push(t[i as usize] + if i % 2 == 0 { p } else { -m });
            }
            (t, format!("On ajoute {p}, puis on retire {m}, en alternance."))
        }
        (2, 2) => {
            let (o, s) = (rng.int(0, 25), rng.int(1, 6));
            let extra = if o == 0 { String::new() } else { format!(", plus {o}") };
            ((s..=s + n).map(|i| i * i + o).collect(), format!("Ce sont les carrés qui se suivent{extra}."))
        }
        (2, _) => {
            let (a, b) = (rng.int(1, 12), rng.int(1, 9));
            let mut t = vec![a];
            for i in 0..n {
                t.push(t[i as usize] * 2 + b);
            }
            (t, format!("On double, puis on ajoute {b}."))
        }
        (_, 0) => {
            let mut t = vec![rng.int(1, 15), rng.int(2, 20)];
            for i in 2..=n as usize {
                t.push(t[i - 1] + t[i - 2]);
            }
            (t, "Chaque nombre est la somme des deux précédents.".into())
        }
        (_, 1) => {
            // Deux suites entrelacées : un terme de plus pour que chacune en montre trois.
            let (a, d, b, e) = (rng.int(1, 30), rng.int(2, 9), rng.int(40, 90), rng.int(2, 9));
            let t = (0..=n + 1).map(|i| if i % 2 == 0 { a + d * (i / 2) } else { b - e * (i / 2) }).collect();
            (t, format!("Deux suites se croisent : l'une avance de {d}, l'autre recule de {e}."))
        }
        (_, 2) => {
            let b = rng.int(1, 8);
            let mut t = vec![b + rng.int(1, 6)];
            for i in 0..n {
                t.push(t[i as usize] * 3 - b);
            }
            (t, format!("On triple, puis on retire {b}."))
        }
        (_, _) => {
            let (o, s) = (rng.int(1, 15), rng.int(1, 4));
            ((s..=s + n).map(|i| i * i * i + o).collect(), format!("Ce sont les cubes qui se suivent, plus {o}."))
        }
    };
    let (last, shown) = terms.split_last().expect("la suite n'est pas vide");
    let list = shown.iter().map(i64::to_string).collect::<Vec<_>>().join("  ");
    make::number(rng, "Quel nombre complète la suite ?", Some(format!("{list}  ?")), *last, why)
}

/// Calcule `a[0] op a[1] op …` avec la priorité de la multiplication.
fn apply(a: &[i64], ops: &[char]) -> i64 {
    let (mut sum, mut term) = (0, a[0]);
    for (v, op) in a[1..].iter().zip(ops) {
        match op {
            '×' => term *= v,
            '+' => (sum, term) = (sum + term, *v),
            _ => (sum, term) = (sum + term, -v),
        }
    }
    sum + term
}

pub fn operators(level: Level, rng: &mut Rng) -> Riddle {
    let count = if level == 1 { 1 } else { 2 };
    let mut all: Vec<Vec<char>> = vec![vec![]];
    for _ in 0..count {
        all = all.iter().flat_map(|p| ['+', '−', '×'].map(|s| [p.clone(), vec![s]].concat())).collect();
    }
    loop {
        let hi = [9, 12, 20][level as usize - 1];
        let nums: Vec<i64> = (0..=count).map(|_| rng.int(2, hi)).collect();
        let good = rng.pick(&all).clone();
        let target = apply(&nums, &good);
        if target < 0 || all.iter().filter(|o| apply(&nums, o) == target).count() != 1 {
            continue;
        }
        let show = nums.iter().map(i64::to_string).collect::<Vec<_>>().join("  ?  ");
        let text = |o: &[char]| o.iter().map(char::to_string).collect::<Vec<_>>().join("  puis  ");
        let mut bad: Vec<String> = all.iter().filter(|o| **o != good).map(|o| text(o)).collect();
        rng.shuffle(&mut bad);
        let mut full = nums[0].to_string();
        for (n, o) in nums[1..].iter().zip(&good) {
            full.push_str(&format!(" {o} {n}"));
        }
        let ask = if count == 1 { "Quel signe rend le calcul juste ?" } else { "Quels signes rendent le calcul juste ?" };
        let show = Some(format!("{show}  =  {target}"));
        return make::choice(rng, ask, show, text(&good), bad, format!("{full} = {target}."));
    }
}

const DAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const MONTHS: [(&str, i64); 12] = [
    ("janvier", 31),
    ("février", 28),
    ("mars", 31),
    ("avril", 30),
    ("mai", 31),
    ("juin", 30),
    ("juillet", 31),
    ("août", 31),
    ("septembre", 30),
    ("octobre", 31),
    ("novembre", 30),
    ("décembre", 31),
];

pub fn calendar(level: Level, rng: &mut Rng) -> Riddle {
    let day = rng.below(7);
    // On part de mars au plus tôt : la longueur de février dépend de l'année.
    let m = rng.int(2, 12 - i64::from(level)) as usize;
    let from = rng.int(1, 14);
    let to_month = m + level as usize - 1;
    let to = if level == 1 { rng.int(from + 5, MONTHS[m].1) } else { rng.int(1, 28) };
    let gap = (m..to_month).map(|i| MONTHS[i].1).sum::<i64>() + to - from;
    let good = DAYS[(day + gap as usize) % 7];
    let first = |d: i64| if d == 1 { "1er".to_string() } else { d.to_string() };
    let others: Vec<String> = DAYS.iter().filter(|d| **d != good).map(|d| d.to_string()).collect();
    let bad = rng.sample(&others, 3);
    let ask = format!(
        "Le {} {} tombe un {}. Quel jour tombe le {} {} de la même année ?",
        first(from),
        MONTHS[m].0,
        DAYS[day],
        first(to),
        MONTHS[to_month].0
    );
    let why = format!("{gap} jours d'écart : {} × 7 + {}.", gap / 7, gap % 7);
    make::choice(rng, ask, None, good, bad, why)
}

const NAMES: [&str; 16] =
    ["Léa", "Tom", "Zoé", "Hugo", "Inès", "Noé", "Jade", "Malo", "Lina", "Sacha", "Rose", "Eliott", "Nina", "Basile", "Alma", "Gaspard"];

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..n {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

pub fn ranking(level: Level, rng: &mut Rng) -> Riddle {
    let n = if level == 1 { 3 } else { 4 };
    let names = rng.sample(&NAMES, n);
    let perms = permutations(n);
    let truth = rng.pick(&perms).clone(); // truth[place] = personne
    let place = |p: &[usize], who: usize| p.iter().position(|x| *x == who).expect("personne classée");
    type Rule = (String, Box<dyn Fn(&[usize]) -> bool>);
    let mut rules: Vec<Rule> = Vec::new();
    for a in 0..n {
        for b in 0..n {
            if place(&truth, a) < place(&truth, b) {
                rules.push((
                    format!("{} arrive avant {}.", names[a], names[b]),
                    Box::new(move |p| p.iter().position(|x| *x == a) < p.iter().position(|x| *x == b)),
                ));
            }
            if level > 1 && place(&truth, a) + 1 == place(&truth, b) {
                rules
                    .push((format!("{} arrive juste après {}.", names[b], names[a]), Box::new(move |p| p.windows(2).any(|w| w == [a, b]))));
            }
        }
        for not in (0..n).filter(|i| level > 1 && truth[*i] != a) {
            let ord = ["en tête", "en 2e position", "en 3e position", "en 4e position"][not];
            rules.push((format!("{} ne finit pas {ord}.", names[a]), Box::new(move |p| p[not] != a)));
        }
    }
    let (mut left, mut kept): (Vec<Vec<usize>>, Vec<String>);
    // Plus de quatre indices ne se lisent plus d'un coup d'œil.
    loop {
        rng.shuffle(&mut rules);
        (left, kept) = (perms.clone(), vec![]);
        for (text, ok) in &rules {
            let next: Vec<_> = left.iter().filter(|p| ok(p)).cloned().collect();
            if next.len() < left.len() {
                left = next;
                kept.push(text.clone());
            }
            if left.len() == 1 {
                break;
            }
        }
        if kept.len() <= 4 {
            break;
        }
    }
    debug_assert_eq!(left, vec![truth.clone()]);
    let asked = rng.below(n);
    let rank = if asked == n - 1 { "dernière place" } else { ["1re place", "2e place", "3e place"][asked] };
    let order: Vec<&str> = truth.iter().map(|i| names[*i]).collect();
    let options = names.iter().map(|s| s.to_string()).collect();
    let why = format!("Ordre d'arrivée : {}.", order.join(", "));
    let ask = format!("{} Qui prend la {rank} ?", kept.join(" "));
    make::ordered(ask, None, options, truth[asked], why)
}

pub fn ages(level: Level, rng: &mut Rng) -> Riddle {
    let names = rng.sample(&NAMES, 2);
    let (a, b) = (names[0], names[1]);
    let (ask, answer, why) = match level {
        1 => {
            let (x, d, n) = (rng.int(5, 40), rng.int(2, 15), rng.int(2, 12));
            let ask = format!("{a} a {x} ans. {b} a {d} ans de plus. Quel âge aura {b} dans {n} ans ?");
            (ask, x + d + n, format!("{x} + {d} + {n} = {}.", x + d + n))
        }
        2 => {
            let (x, d) = (rng.int(4, 40), rng.int(2, 24));
            let sum = 2 * x + d;
            let ask = format!("{a} et {b} ont {sum} ans à deux. {b} a {d} ans de plus que {a}. Quel âge a {a} ?");
            (ask, x, format!("({sum} − {d}) ÷ 2 = {x}."))
        }
        _ => {
            let (k, x, n) = (rng.int(2, 3), rng.int(3, 15), rng.int(2, 8));
            let y = k * (x + n) - n;
            let times = if k == 2 { "le double" } else { "le triple" };
            let ask = format!("{a} a {x} ans. Dans {n} ans, {b} aura {times} de l'âge de {a}. Quel âge a {b} aujourd'hui ?");
            (ask, y, format!("{k} × ({x} + {n}) − {n} = {y}."))
        }
    };
    make::number(rng, ask, None, answer, why)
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
    make::choice(rng, "Quel est l'intrus ?", None, good, bad, why)
}

/// Un mot sans ses voyelles, à reconnaître parmi d'autres de la même famille.
pub fn vowels(level: Level, rng: &mut Rng) -> Riddle {
    let (lo, hi) = [(4, 6), (5, 8), (6, 11)][level as usize - 1];
    let mask = |w: &str| normalize(w).chars().filter(|c| !"AEIOUY".contains(*c)).map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
    loop {
        let cat = rng.pick(&CATEGORIES);
        let good = *rng.pick(cat.words);
        let shown = mask(good);
        if !(lo..=hi).contains(&good.chars().count()) || shown.len() < 3 {
            continue;
        }
        // Les leurres partagent si possible la première consonne.
        let mut others: Vec<&str> = cat.words.iter().copied().filter(|w| mask(w) != shown).collect();
        rng.shuffle(&mut others);
        others.sort_by_key(|w| mask(w).chars().next() != shown.chars().next());
        let bad = others.iter().take(3).map(|w| w.to_string()).collect();
        let ask = format!("Les voyelles se sont envolées. Retrouvez {}.", cat.hint);
        return make::choice(rng, ask, Some(shown), good, bad, format!("C'était « {good} »."));
    }
}
