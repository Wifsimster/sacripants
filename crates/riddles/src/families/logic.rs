//! Déductions. Chaque énigme est vérifiée par énumération : une seule solution possible.

use crate::{
    Answer, Level, Riddle, Show, make,
    rng::Rng,
    sketch::{Ink, Sketch},
};

pub const NAMES: [&str; 16] = [
    "Léa", "Tom", "Zoé", "Hugo", "Inès", "Noé", "Jade", "Malo", "Lina", "Sacha", "Rose", "Eliott", "Nina",
    "Basile", "Alma", "Gaspard",
];

pub fn suspects(level: Level, rng: &mut Rng) -> Riddle {
    let n = if level == 1 { 3 } else { 4 };
    let names = rng.sample(&NAMES, n);
    let thing = *rng.pick(&[
        "le gâteau",
        "la clé dorée",
        "le trésor",
        "la couronne",
        "le trophée",
        "la carte secrète",
        "le dernier croissant",
        "la formule",
    ]);
    loop {
        // (personne visée, vrai si « c'est elle », faux si « ce n'est pas elle »)
        let says: Vec<(usize, bool)> = (0..n).map(|_| (rng.below(n), rng.chance(0.5))).collect();
        if says.iter().enumerate().any(|(i, (who, yes))| *who == i && *yes) {
            continue; // Personne ne s'accuse soi-même.
        }
        let one_lies = level < 3 || rng.chance(0.5);
        let want = if one_lies { n - 1 } else { 1 };
        let fits: Vec<usize> =
            (0..n).filter(|c| says.iter().filter(|(who, yes)| (who == c) == *yes).count() == want).collect();
        let [guilty] = fits[..] else { continue };
        let mut s = Sketch::new(460.0, 50.0 * n as f32 + 10.0);
        for (i, (who, yes)) in says.iter().enumerate() {
            let what = match (*who == i, *yes) {
                (true, _) => "Ce n'est pas moi !".to_string(),
                (_, true) => format!("C'est {} !", names[*who]),
                (_, false) => format!("Ce n'est pas {}.", names[*who]),
            };
            let y = 5.0 + 50.0 * i as f32;
            s.rect(4.0, y + 2.0, 452.0, 44.0, 14.0, Ink::White);
            s.text(230.0, y + 24.0, 24.0, Ink::Dark, format!("{} : « {what} »", names[i]));
        }
        let (rule, why) = if one_lies {
            ("Une seule personne ment.", "C'est le seul coupable qui ne laisse qu'un mensonge.")
        } else {
            ("Une seule personne dit la vérité.", "C'est le seul coupable qui ne laisse qu'une phrase vraie.")
        };
        let options = names.iter().map(|s| s.to_string()).collect();
        return make::ordered(format!("{rule} Qui a pris {thing} ?"), Show::Sketch(s), options, guilty, why);
    }
}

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
                rules.push((
                    format!("{} arrive juste après {}.", names[b], names[a]),
                    Box::new(move |p| p.windows(2).any(|w| w == [a, b])),
                ));
            }
        }
        for not in (0..n).filter(|i| level > 1 && truth[*i] != a) {
            let ord = ["en tête", "en 2e position", "en 3e position", "en 4e position"][not];
            rules.push((format!("{} ne finit pas {ord}.", names[a]), Box::new(move |p| p[not] != a)));
        }
    }
    rng.shuffle(&mut rules);
    let mut left = perms;
    let mut kept: Vec<String> = Vec::new();
    for (text, ok) in rules {
        let next: Vec<_> = left.iter().filter(|p| ok(p)).cloned().collect();
        if next.len() < left.len() {
            left = next;
            kept.push(text);
        }
        if left.len() == 1 {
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
    make::ordered(ask, Show::Nothing, options, truth[asked], why)
}

/// Retour façon Mastermind : (bien placés, présents mais mal placés).
pub fn feedback(code: &[u8], guess: &[u8]) -> (usize, usize) {
    let exact = code.iter().zip(guess).filter(|(a, b)| a == b).count();
    let common = guess.iter().filter(|d| code.contains(d)).count();
    (exact, common - exact)
}

/// Tous les codes de `len` chiffres différents pris dans `0..digits`.
pub fn all_codes(len: usize, digits: u8) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = vec![vec![]];
    for _ in 0..len {
        let mut next = Vec::new();
        for code in &out {
            for d in (0..digits).filter(|d| !code.contains(d)) {
                next.push([code.as_slice(), &[d]].concat());
            }
        }
        out = next;
    }
    out
}

pub fn code_text(code: &[u8]) -> String {
    code.iter().map(|d| char::from(b'0' + d)).collect()
}

pub fn mastermind(level: Level, rng: &mut Rng) -> Riddle {
    let digits = [5, 6, 8][level as usize - 1];
    let codes = all_codes(3, digits);
    let code = rng.pick(&codes).clone();
    let mut left = codes.clone();
    let mut tries: Vec<(Vec<u8>, (usize, usize))> = Vec::new();
    while left.len() > 1 {
        // Parmi quelques essais au hasard, on garde le plus instructif : l'énoncé reste court.
        let best = (0..8)
            .map(|_| rng.pick(&codes).clone())
            .filter(|g| *g != code)
            .map(|g| {
                let f = feedback(&code, &g);
                (left.iter().filter(|c| feedback(c, &g) == f).count(), g, f)
            })
            .min_by_key(|t| t.0);
        if let Some((n, g, f)) = best
            && n < left.len()
        {
            left.retain(|c| feedback(c, &g) == f);
            tries.push((g, f));
        }
    }
    let mut s = Sketch::new(380.0, 54.0 * tries.len() as f32 + 6.0);
    for (i, (g, (exact, near))) in tries.iter().enumerate() {
        let y = 30.0 + 54.0 * i as f32;
        for (k, d) in g.iter().enumerate() {
            let x = 30.0 + 52.0 * k as f32;
            s.rect(x - 22.0, y - 22.0, 44.0, 44.0, 10.0, Ink::White).text(
                x,
                y,
                28.0,
                Ink::Dark,
                d.to_string(),
            );
        }
        let mut x = 210.0;
        for (count, ink) in [(*exact, Ink::Green), (*near, Ink::Orange)] {
            for _ in 0..count {
                s.circle(x, y, 13.0, ink);
                x += 34.0;
            }
        }
        if exact + near == 0 {
            s.text(280.0, y, 22.0, Ink::Grey, "rien de bon");
        }
    }
    let ask = format!(
        "Trouve le code : 3 chiffres différents, de 0 à {}. Vert : bien placé. Orange : présent mais mal placé.",
        digits - 1
    );
    let answer = code_text(&code);
    let mut riddle = make::number(ask, Show::Sketch(s), 0, format!("Le code était {answer}."));
    // Un code garde ses zéros de tête, contrairement à un nombre.
    riddle.answer = Answer::Text(vec![answer]);
    riddle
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
            let ask =
                format!("{a} et {b} ont {sum} ans à deux. {b} a {d} ans de plus que {a}. Quel âge a {a} ?");
            (ask, x, format!("({sum} − {d}) ÷ 2 = {x}."))
        }
        _ => {
            let (k, x, n) = (rng.int(2, 3), rng.int(3, 15), rng.int(2, 8));
            let y = k * (x + n) - n;
            let times = if k == 2 { "le double" } else { "le triple" };
            let ask = format!(
                "{a} a {x} ans. Dans {n} ans, {b} aura {times} de l'âge de {a}. Quel âge a {b} aujourd'hui ?"
            );
            (ask, y, format!("{k} × ({x} + {n}) − {n} = {y}."))
        }
    };
    make::number(ask, Show::Nothing, answer, why)
}
