//! Énigmes de nombres.

use crate::{
    Level, Riddle, Show, make,
    rng::Rng,
    sketch::{Ink, Shape, Sketch},
};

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
            (
                (s..=s + n).map(|i| i * i * i + o).collect(),
                format!("Ce sont les cubes qui se suivent, plus {o}."),
            )
        }
    };
    let (last, shown) = terms.split_last().expect("la suite n'est pas vide");
    let list = shown.iter().map(i64::to_string).collect::<Vec<_>>().join("  ");
    make::number("Quel nombre complète la suite ?", Show::Big(format!("{list}  ?")), *last, why)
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
        let ask = if count == 1 {
            "Quel signe rend le calcul juste ?"
        } else {
            "Quels signes rendent le calcul juste ?"
        };
        let show = Show::Big(format!("{show}  =  {target}"));
        return make::choice(rng, ask, show, text(&good), bad, format!("{full} = {target}."));
    }
}

/// Complète des triplets « a + b = c » par déductions successives. Rend `false` si `goal` reste inconnu.
fn deduce(known: &mut [bool], triples: &[(usize, usize, usize)], goal: usize) -> bool {
    loop {
        let mut moved = false;
        for &(a, b, c) in triples {
            if [a, b, c].iter().filter(|i| known[**i]).count() == 2 {
                [a, b, c].iter().for_each(|i| known[*i] = true);
                moved = true;
            }
        }
        if known[goal] || !moved {
            return known[goal];
        }
    }
}

pub fn pyramid(level: Level, rng: &mut Rng) -> Riddle {
    let rows = if level == 1 { 3 } else { 4 };
    // La rangée r (0 = sommet) commence à la case r(r+1)/2.
    let at = |r: usize, c: usize| r * (r + 1) / 2 + c;
    let total = at(rows, 0);
    let mut v = vec![0i64; total];
    for c in 0..rows {
        v[at(rows - 1, c)] = rng.int(1, [9, 12, 20][level as usize - 1]);
    }
    let mut triples = Vec::new();
    for r in (0..rows - 1).rev() {
        for c in 0..=r {
            v[at(r, c)] = v[at(r + 1, c)] + v[at(r + 1, c + 1)];
            triples.push((at(r + 1, c), at(r + 1, c + 1), at(r, c)));
        }
    }
    let goal = if level == 1 { 0 } else { rng.below(total) };
    let mut known = vec![true; total];
    known[goal] = false;
    let mut order: Vec<usize> = (0..total).filter(|i| *i != goal).collect();
    rng.shuffle(&mut order);
    let keep = [3, 5, 4][level as usize - 1];
    for i in order {
        if known.iter().filter(|k| **k).count() <= keep {
            break;
        }
        known[i] = false;
        if !deduce(&mut known.clone(), &triples, goal) {
            known[i] = true;
        }
    }
    let (bw, bh) = (92.0, 54.0);
    let mut s = Sketch::new(bw * rows as f32 + 20.0, bh * rows as f32 + 16.0);
    for r in 0..rows {
        for c in 0..=r {
            let x = s.w / 2.0 - (r + 1) as f32 * bw / 2.0 + c as f32 * bw;
            let y = 8.0 + r as f32 * bh;
            let i = at(r, c);
            let fill = if i == goal { Ink::Yellow } else { [Ink::Light, Ink::White][usize::from(known[i])] };
            s.rect(x + 2.0, y + 2.0, bw - 4.0, bh - 4.0, 10.0, fill);
            if i == goal {
                s.text(x + bw / 2.0, y + bh / 2.0, 34.0, Ink::Dark, "?");
            } else if known[i] {
                s.text(x + bw / 2.0, y + bh / 2.0, 28.0, Ink::Dark, v[i].to_string());
            }
        }
    }
    let ask = "Chaque brique est la somme des deux briques en dessous. Que vaut « ? » ?";
    make::number(ask, Show::Sketch(s), v[goal], format!("La brique vaut {}.", v[goal]))
}

pub fn magic(level: Level, rng: &mut Rng) -> Riddle {
    const LO_SHU: [i64; 9] = [2, 7, 6, 9, 5, 1, 4, 3, 8];
    const LINES: [[usize; 3]; 8] =
        [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];
    let (k, b) = (rng.int(1, 4), rng.int(0, 15));
    let mut v: Vec<i64> = LO_SHU.iter().map(|n| n * k + b).collect();
    for _ in 0..rng.below(4) {
        v = (0..9).map(|i| v[(2 - i % 3) * 3 + i / 3]).collect();
    }
    if rng.chance(0.5) {
        v = (0..9).map(|i| v[i / 3 * 3 + 2 - i % 3]).collect();
    }
    let sum = v[0] + v[1] + v[2];
    let solvable = |known: &[bool], goal: usize| {
        let mut known = known.to_vec();
        // Au niveau 1 la somme est donnée ; ensuite, il faut une ligne complète pour la connaître.
        if level > 1 && !LINES.iter().any(|l| l.iter().all(|i| known[*i])) {
            return false;
        }
        while let Some(l) = LINES.iter().find(|l| l.iter().filter(|i| !known[**i]).count() == 1) {
            l.iter().for_each(|i| known[*i] = true);
        }
        known[goal]
    };
    let goal = rng.below(9);
    let mut known = vec![true; 9];
    known[goal] = false;
    let mut order: Vec<usize> = (0..9).filter(|i| *i != goal).collect();
    rng.shuffle(&mut order);
    for i in order {
        if known.iter().filter(|k| **k).count() <= [5, 5, 4][level as usize - 1] {
            break;
        }
        known[i] = false;
        if !solvable(&known, goal) {
            known[i] = true;
        }
    }
    let mut s = Sketch::new(250.0, 250.0);
    for i in 0..9 {
        let (x, y) = (5.0 + (i % 3) as f32 * 80.0, 5.0 + (i / 3) as f32 * 80.0);
        let fill = if i == goal { Ink::Yellow } else { [Ink::Light, Ink::White][usize::from(known[i])] };
        s.rect(x + 2.0, y + 2.0, 76.0, 76.0, 12.0, fill);
        if i == goal || known[i] {
            let t = if i == goal { "?".to_string() } else { v[i].to_string() };
            s.text(x + 40.0, y + 40.0, 32.0, Ink::Dark, t);
        }
    }
    let ask = if level == 1 {
        format!("Chaque ligne, colonne et diagonale fait {sum}. Que vaut « ? » ?")
    } else {
        "Lignes, colonnes et diagonales ont la même somme. Que vaut « ? » ?".into()
    };
    make::number(ask, Show::Sketch(s), v[goal], format!("La somme commune est {sum}."))
}

pub fn symbols(level: Level, rng: &mut Rng) -> Riddle {
    let shapes = rng.sample(&Shape::ALL, 3);
    let inks = rng.sample(&Ink::VIVID, 3);
    let pool: Vec<i64> = (1..=[9, 12, 20][level as usize - 1]).collect();
    let vals = rng.sample(&pool, 3);
    type Row = (Vec<usize>, Vec<char>);
    // Chaque ligne n'introduit qu'une inconnue : toujours soluble dans l'ordre.
    let k = rng.int(2, 3) as usize;
    let mut rows: Vec<Row> = vec![(vec![0; k], vec!['+'; k - 1])];
    rows.push(if rng.chance(0.5) { (vec![0, 1], vec!['+']) } else { (vec![1, 0, 1], vec!['+', '+']) });
    if level > 1 {
        rows.push(if rng.chance(0.5) { (vec![1, 2], vec!['+']) } else { (vec![2, 0, 1], vec!['+', '+']) });
    }
    // La dernière ligne ne doit jamais répéter une ligne déjà donnée.
    let last: Row = match level {
        1 => (rng.sample(&[0, 0, 1], 3), vec!['+', '+']),
        2 => {
            let other = rng.below(2);
            (rng.sample(&[other, 2, 2], 3), vec!['+', '+'])
        }
        _ => (rng.sample(&[0, 1, 2], 3), vec!['+', '×']),
    };
    let eval = |(terms, ops): &Row| apply(&terms.iter().map(|t| vals[*t]).collect::<Vec<_>>(), ops);
    let answer = eval(&last);
    let mut s = Sketch::new(420.0, 62.0 * (rows.len() + 1) as f32 + 8.0);
    for (r, row) in rows.iter().chain([&last]).enumerate() {
        let y = 35.0 + r as f32 * 62.0;
        let asked = r == rows.len();
        if asked {
            s.flat(4.0, y - 29.0, 412.0, 58.0, 14.0, Ink::Yellow);
        }
        for (i, t) in row.0.iter().enumerate() {
            let x = 45.0 + 94.0 * i as f32;
            if i > 0 {
                s.text(x - 47.0, y, 32.0, Ink::Dark, row.1[i - 1].to_string());
            }
            // Sur la ligne jaune, un fond blanc garde toutes les couleurs lisibles.
            if asked {
                s.dot(x, y, 28.0, Ink::White);
            }
            s.shape(shapes[*t], x, y, 23.0, 0.0, inks[*t]);
        }
        s.text(306.0, y, 32.0, Ink::Dark, "=");
        s.text(362.0, y, 32.0, Ink::Dark, if asked { "?".into() } else { eval(row).to_string() });
    }
    let used = (0..if level == 1 { 2 } else { 3 }).map(|i| format!("{} = {}", shapes[i].name(), vals[i]));
    let ask = if level == 3 {
        "Combien fait la dernière ligne ? Le × passe avant le +."
    } else {
        "Combien fait la dernière ligne ?"
    };
    make::number(ask, Show::Sketch(s), answer, format!("Valeurs : {}.", used.collect::<Vec<_>>().join(", ")))
}

fn euros(cents: i64) -> String {
    format!("{},{:02} €", cents / 100, cents % 100)
}

pub fn coins(level: Level, rng: &mut Rng) -> Riddle {
    const COINS: [(i64, &str, f32, Ink); 6] = [
        (200, "2 €", 34.0, Ink::Yellow),
        (100, "1 €", 31.0, Ink::Light),
        (50, "50c", 30.0, Ink::Yellow),
        (20, "20c", 27.0, Ink::Yellow),
        (10, "10c", 24.0, Ink::Yellow),
        (5, "5c", 24.0, Ink::Orange),
    ];
    let (n, cols) = [(5, 5), (8, 4), (12, 6)][level as usize - 1];
    let mut total = 0;
    let mut s =
        Sketch::new(cols as f32 * 78.0 + 10.0, (n / cols + usize::from(n % cols > 0)) as f32 * 78.0 + 10.0);
    for i in 0..n {
        let (v, label, r, ink) = *rng.pick(&COINS);
        total += v;
        let x = 44.0 + (i % cols) as f32 * 78.0 + rng.float(-4.0, 4.0);
        let y = 44.0 + (i / cols) as f32 * 78.0 + rng.float(-4.0, 4.0);
        s.circle(x, y, r, ink).text(x, y, 20.0, Ink::Dark, label);
    }
    let mut bad: Vec<String> = Vec::new();
    while bad.len() < 3 {
        let t = total + rng.pick(&[-100, -50, -20, -10, -5, 5, 10, 20, 50, 100]);
        if t > 0 && !bad.contains(&euros(t)) {
            bad.push(euros(t));
        }
    }
    let why = format!("Le total fait {}.", euros(total));
    make::choice(rng, "Combien y a-t-il dans la tirelire ?", Show::Sketch(s), euros(total), bad, why)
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
    make::choice(rng, ask, Show::Nothing, good, bad, why)
}

pub fn clock(level: Level, rng: &mut Rng) -> Riddle {
    let step = [15, 5, 5][level as usize - 1];
    let mirrored = level > 1;
    // À 6 h et 12 h pile, l'horloge est identique dans le miroir : on les écarte.
    let time = loop {
        let t = rng.int(0, 720 / step - 1) * step;
        if !mirrored || t % 360 != 0 {
            break t;
        }
    };
    let add = if level == 3 { rng.int(2, 22) * 5 } else { 0 };
    let hm = |t: i64| {
        let t = t.rem_euclid(720);
        format!("{} h {:02}", if t < 60 { 12 } else { t / 60 }, t % 60)
    };
    let mut s = Sketch::new(240.0, 240.0);
    s.circle(120.0, 120.0, 108.0, Ink::White);
    let at = |turn: f32, r: f32| {
        let a = turn * std::f32::consts::TAU;
        let x = a.sin() * r;
        (120.0 + if mirrored { -x } else { x }, 120.0 - a.cos() * r)
    };
    for i in 0..12 {
        let (inner, width) = if i % 3 == 0 { (84.0, 7.0) } else { (92.0, 4.0) };
        let t = i as f32 / 12.0;
        s.line(vec![at(t, inner), at(t, 98.0)], width, Ink::Dark);
    }
    s.line(vec![(120.0, 120.0), at(time as f32 / 720.0, 50.0)], 11.0, Ink::Dark);
    s.line(vec![(120.0, 120.0), at((time % 60) as f32 / 60.0, 80.0)], 7.0, Ink::Red);
    s.dot(120.0, 120.0, 9.0, Ink::Dark);
    let good = hm(time + add);
    let mut bad = if add > 0 {
        vec![hm(time), hm(add - time), hm(time + add + 60), hm(time + add - 30), hm(time + add + 10)]
    } else {
        vec![hm(-time), hm(time + 60), hm(time + 30), hm(time + 180), hm(time - 60)]
    };
    bad.retain(|b| *b != good);
    let ask = match level {
        1 => "Quelle heure est-il ?".to_string(),
        2 => "Cette horloge est vue dans un miroir. Quelle heure est-il ?".to_string(),
        _ => format!("Cette horloge est vue dans un miroir. Quelle heure sera-t-il dans {add} minutes ?"),
    };
    let why =
        if add > 0 { format!("Il est {}, plus {add} minutes.", hm(time)) } else { format!("Il est {good}.") };
    make::choice(rng, ask, Show::Sketch(s), good, bad, why)
}

pub fn lamps(level: Level, rng: &mut Rng) -> Riddle {
    let bits = [4, 5, 6][level as usize - 1];
    let n = rng.int(3, (1 << bits) - 1);
    let mut s = Sketch::new(bits as f32 * 80.0 + 10.0, 130.0);
    for i in 0..bits {
        let v = 1 << (bits - 1 - i);
        let x = 45.0 + i as f32 * 80.0;
        s.rect(x - 12.0, 66.0, 24.0, 22.0, 4.0, Ink::Grey);
        s.circle(x, 44.0, 30.0, if n & v != 0 { Ink::Yellow } else { Ink::Dark });
        // Au niveau 3, seules les deux dernières valeurs sont données : à chacun de remonter la chaîne.
        let (ink, label) =
            if level < 3 || i >= bits - 2 { (Ink::Dark, v.to_string()) } else { (Ink::Grey, "?".into()) };
        s.text(x, 110.0, 26.0, ink, label);
    }
    let ask = if level < 3 {
        "Additionne la valeur des lampes allumées."
    } else {
        "Chaque lampe vaut le double de sa voisine de droite. Additionne les lampes allumées."
    };
    make::number(ask, Show::Sketch(s), n, format!("Le total fait {n}."))
}

pub fn balance(level: Level, rng: &mut Rng) -> Riddle {
    let shapes = rng.sample(&Shape::ALL, 3);
    let inks = rng.sample(&Ink::VIVID, 3);
    // La forme 0 pèse p fois la forme 1, qui pèse q fois la forme 2.
    let (p, q) = (rng.int(2, 3), if level == 1 { rng.int(2, 3) } else { rng.int(2, 4) });
    let (na, nb) = match level {
        1 => (1, 0),
        2 => (1, rng.int(1, 3)),
        _ => (rng.int(1, 2), rng.int(1, 3)),
    };
    let answer = (na * p + nb) * q;
    let mut s = Sketch::new(470.0, 330.0);
    let mut scale = |y: f32, left: &[(usize, i64)], right: &[(usize, i64)]| {
        s.poly(vec![(235.0, y + 4.0), (252.0, y + 34.0), (218.0, y + 34.0)], Ink::Grey);
        s.line(vec![(40.0, y), (430.0, y)], 8.0, Ink::Dark);
        for (cx, side) in [(130.0, left), (340.0, right)] {
            let n: i64 = side.iter().map(|x| x.1).sum();
            let gap = (170.0 / n.max(1) as f32).min(40.0);
            let mut x = cx - gap * (n - 1) as f32 / 2.0;
            for &(k, count) in side {
                for _ in 0..count {
                    s.shape(shapes[k], x, y - 24.0, 18.0, 0.0, inks[k]);
                    x += gap;
                }
            }
        }
        if right.is_empty() {
            s.text(312.0, y - 26.0, 38.0, Ink::Red, "?  ×");
            s.shape(shapes[2], 372.0, y - 26.0, 18.0, 0.0, inks[2]);
        }
    };
    scale(58.0, &[(0, 1)], &[(1, p)]);
    scale(168.0, &[(1, 1)], &[(2, q)]);
    scale(278.0, &[(0, na), (1, nb)], &[]);
    let [a, b, c] = [0, 1, 2].map(|i| shapes[i].name());
    let ask = "Combien de pièces faut-il à droite pour équilibrer la dernière balance ?";
    make::number(ask, Show::Sketch(s), answer, format!("1 {a} = {p} × {b}, et 1 {b} = {q} × {c}."))
}
