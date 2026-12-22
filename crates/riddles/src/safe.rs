//! Le coffre-fort : un code, et des indices dispersés dans la salle. Ensemble, ils ne laissent qu'un code possible.

use crate::{
    Level,
    families::{all_codes, code_text},
    rng::Rng,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Safe {
    pub code: String,
    pub clues: Vec<String>,
}

type Test = Box<dyn Fn(&[u8]) -> bool>;

const RANK: [&str; 4] = ["1er", "2e", "3e", "4e"];

/// Tous les indices vrais pour ce code.
fn true_clues(code: &[u8], rng: &mut Rng) -> Vec<(String, Test)> {
    let mut out: Vec<(String, Test)> = Vec::new();
    let n = code.len();
    let sum: u8 = code.iter().sum();
    out.push((
        format!("La somme de tous les chiffres fait {sum}."),
        Box::new(move |c| c.iter().sum::<u8>() == sum),
    ));
    let top = *code.iter().max().expect("code non vide");
    out.push((format!("Le plus grand chiffre est {top}."), Box::new(move |c| c.iter().max() == Some(&top))));
    let low = *code.iter().min().expect("code non vide");
    out.push((format!("Le plus petit chiffre est {low}."), Box::new(move |c| c.iter().min() == Some(&low))));
    for i in 0..n {
        let v = code[i];
        let even = v % 2 == 0;
        let word = if even { "pair" } else { "impair" };
        out.push((format!("Le {} chiffre est {word}.", RANK[i]), Box::new(move |c| (c[i] % 2 == 0) == even)));
        let absent = (0..10u8).filter(|d| !code.contains(d)).collect::<Vec<_>>();
        let a = *rng.pick(&absent);
        out.push((format!("Le chiffre {a} n'est pas dans le code."), Box::new(move |c| !c.contains(&a))));
        for j in 0..n {
            if i == j {
                continue;
            }
            let (x, y) = (code[i], code[j]);
            if y > 0 && x == 2 * y {
                let text = format!("Le {} chiffre est le double du {}.", RANK[i], RANK[j]);
                out.push((text, Box::new(move |c| c[i] == 2 * c[j])));
            }
            if x > y {
                let d = x - y;
                let text = format!("Le {} chiffre vaut {d} de plus que le {}.", RANK[i], RANK[j]);
                out.push((text, Box::new(move |c| c[i] == c[j] + d)));
                let text = format!("Le {} chiffre est plus grand que le {}.", RANK[i], RANK[j]);
                out.push((text, Box::new(move |c| c[i] > c[j])));
            }
            if i < j && x + y <= 12 {
                let s = x + y;
                let text = format!("Le {} et le {} chiffre font {s} à eux deux.", RANK[i], RANK[j]);
                out.push((text, Box::new(move |c| c[i] + c[j] == s)));
            }
        }
    }
    out
}

pub fn generate(level: Level, seed: u64) -> Safe {
    let level = level.clamp(1, 3);
    let mut rng = Rng::new(seed ^ 0x5AFE_C0DE);
    let len = if level == 1 { 3 } else { 4 };
    let digits = if level == 1 { 8 } else { 10 };
    let codes = all_codes(len, digits);
    let wanted = [3..=4, 4..=5, 5..=6][level as usize - 1].clone();
    loop {
        let code = rng.pick(&codes).clone();
        let mut pool = true_clues(&code, &mut rng);
        rng.shuffle(&mut pool);
        let mut left = codes.clone();
        let mut kept: Vec<(String, Test)> = Vec::new();
        for (text, ok) in pool {
            let after = left.iter().filter(|c| ok(c)).count();
            if after < left.len() {
                left.retain(|c| ok(c));
                kept.push((text, ok));
            }
            if left.len() == 1 {
                break;
            }
        }
        // On retire ce qui est devenu inutile : chaque indice affiché compte vraiment.
        let mut i = 0;
        while i < kept.len() {
            let rest = |c: &&Vec<u8>| kept.iter().enumerate().all(|(k, (_, ok))| k == i || ok(c));
            if codes.iter().filter(rest).count() == 1 {
                drop(kept.remove(i));
            } else {
                i += 1;
            }
        }
        if left.len() == 1 && wanted.contains(&kept.len()) {
            return Safe { code: code_text(&code), clues: kept.into_iter().map(|k| k.0).collect() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Codes compatibles avec les indices, retrouvés en relisant leur texte.
    fn solve(clues: &[String], len: usize, digits: u8) -> Vec<String> {
        let rank = |w: &str| RANK.iter().position(|r| *r == w);
        let holds = |clue: &str, c: &[u8]| -> bool {
            let words: Vec<&str> = clue.trim_end_matches('.').split(' ').collect();
            let ranks: Vec<usize> = words.iter().filter_map(|w| rank(w)).collect();
            let nums: Vec<u8> = words.iter().filter_map(|w| w.parse().ok()).collect();
            if clue.starts_with("La somme") {
                c.iter().sum::<u8>() == nums[0]
            } else if clue.starts_with("Le plus grand") {
                c.iter().max() == Some(&nums[0])
            } else if clue.starts_with("Le plus petit") {
                c.iter().min() == Some(&nums[0])
            } else if clue.starts_with("Le chiffre") {
                !c.contains(&nums[0])
            } else if clue.ends_with(" pair.") {
                c[ranks[0]] % 2 == 0
            } else if clue.ends_with("impair.") {
                c[ranks[0]] % 2 == 1
            } else if clue.contains("double") {
                c[ranks[0]] == 2 * c[ranks[1]]
            } else if clue.contains("de plus que") {
                c[ranks[0]] == c[ranks[1]] + nums[0]
            } else if clue.contains("plus grand que") {
                c[ranks[0]] > c[ranks[1]]
            } else if clue.contains("à eux deux") {
                c[ranks[0]] + c[ranks[1]] == nums[0]
            } else {
                panic!("indice inconnu : {clue}")
            }
        };
        all_codes(len, digits)
            .iter()
            .filter(|c| clues.iter().all(|k| holds(k, c)))
            .map(|c| code_text(c))
            .collect()
    }

    #[test]
    fn les_indices_ne_laissent_qu_un_code() {
        for level in 1..=3 {
            for seed in 0..150 {
                let safe = generate(level, seed);
                let (len, digits) = if level == 1 { (3, 8) } else { (4, 10) };
                assert_eq!(
                    solve(&safe.clues, len, digits),
                    vec![safe.code.clone()],
                    "graine {seed} : {:?}",
                    safe.clues
                );
            }
        }
    }
}
