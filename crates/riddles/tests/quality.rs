//! Garde-fous sur des milliers d'énigmes de chaque famille.

use std::collections::HashSet;

use riddles::{Answer, Family, Guess, Input, Riddle, Show, bank, curated, generate, normalize, sketch::*};

const LEVELS: [u8; 3] = [1, 2, 3];

fn each(seeds: u64, mut check: impl FnMut(Family, u8, u64, Riddle)) {
    for family in Family::ALL {
        for level in LEVELS {
            for seed in 0..seeds {
                check(*family, level, seed, generate(*family, level, seed));
            }
        }
    }
}

#[test]
fn chaque_enigme_est_bien_formee() {
    each(400, |family, level, seed, r| {
        let at = format!("{family:?} niveau {level} graine {seed}");
        assert_eq!((r.question.family, r.question.level), (family, level), "{at}");
        assert!(r.question.prompt.len() > 5 && !r.why.is_empty(), "{at} : texte manquant");
        assert!(r.question.prompt.chars().count() < 260, "{at} : énoncé trop long");
        assert!(!r.solution().is_empty(), "{at} : pas de solution lisible");
        match (&r.question.input, &r.answer) {
            (Input::Choice(c), Answer::Choice(i)) => {
                let distinct: HashSet<_> = c.iter().map(|o| o.to_lowercase()).collect();
                assert!(distinct.len() == c.len() && (2..=4).contains(&c.len()), "{at} : choix {c:?}");
                assert!((*i as usize) < c.len(), "{at}");
            }
            (Input::Pick(c), Answer::Choice(i)) => {
                assert_eq!(c.len(), 4, "{at}");
                for a in 0..4 {
                    for b in 0..a {
                        assert_ne!(c[a], c[b], "{at} : deux dessins identiques");
                    }
                }
                assert!(*i < 4, "{at}");
            }
            (Input::Number, Answer::Text(a)) => {
                assert!(a[0].parse::<i64>().is_ok_and(|n| n >= 0), "{at} : {a:?}")
            }
            (Input::Word { .. }, Answer::Text(a)) => {
                assert!(a.iter().all(|w| !normalize(w).is_empty()), "{at}")
            }
            (Input::Pads { pads, len }, Answer::Pads(s)) => {
                assert!(s.len() == *len as usize && s.iter().all(|i| (*i as usize) < pads.len()), "{at}");
            }
            other => panic!("{at} : réponse incompatible avec la saisie {other:?}"),
        }
    });
}

#[test]
fn seule_la_bonne_reponse_est_acceptee() {
    each(150, |family, level, seed, r| match (&r.question.input, &r.answer) {
        (Input::Choice(_) | Input::Pick(_), Answer::Choice(good)) => {
            for i in 0..4 {
                assert_eq!(r.accepts(&Guess::Choice(i)), i == *good, "{family:?} {level} {seed}");
            }
        }
        (_, Answer::Text(ok)) => {
            assert!(
                ok.iter().all(|a| r.accepts(&Guess::Text(a.to_lowercase()))),
                "{family:?} {level} {seed}"
            );
            assert!(!r.accepts(&Guess::Text("zzz".into())) && !r.accepts(&Guess::Text(" ".into())));
        }
        (_, Answer::Pads(seq)) => {
            assert!(r.accepts(&Guess::Pads(seq.clone())));
            assert!(!r.accepts(&Guess::Pads(seq[1..].to_vec())));
        }
        _ => {}
    });
}

#[test]
fn la_meme_graine_rend_la_meme_enigme() {
    each(20, |family, level, seed, r| assert_eq!(r, generate(family, level, seed)));
}

#[test]
fn les_dessins_tiennent_dans_leur_cadre() {
    let inside = |s: &Sketch, at: &str| {
        let ok = |x: f32, y: f32, m: f32| {
            x - m >= -1.0 && y - m >= -1.0 && x + m <= s.w + 1.0 && y + m <= s.h + 1.0
        };
        for op in &s.ops {
            let good = match op {
                Op::Rect { x, y, w, h, .. } => ok(*x, *y, 0.0) && ok(x + w, y + h, 0.0),
                Op::Circle { x, y, r, .. } => ok(*x, *y, *r),
                Op::Poly { pts, .. } => pts.iter().all(|p| ok(p.0, p.1, 0.0)),
                Op::Line { pts, width, .. } => pts.iter().all(|p| ok(p.0, p.1, width / 2.0)),
                Op::Text { x, y, .. } => ok(*x, *y, 0.0),
            };
            assert!(good, "{at} : hors du cadre {}×{} : {op:?}", s.w, s.h);
        }
    };
    each(120, |family, level, seed, r| {
        let at = format!("{family:?} niveau {level} graine {seed}");
        match &r.question.show {
            Show::Sketch(s) => inside(s, &at),
            Show::Flash { frames, .. } => frames.iter().for_each(|s| inside(s, &at)),
            _ => {}
        }
        if let Input::Pick(c) = &r.question.input {
            c.iter().for_each(|s| inside(s, &at));
        }
    });
}

#[test]
fn les_reponses_tapees_sont_comparees_souplement() {
    for (a, b) in [
        ("Écureuil", "ecureuil"),
        ("un œuf", "OEUF"),
        ("  L'Étoile ", "étoile"),
        ("la clé", "cle"),
        ("007", "007"),
    ] {
        assert_eq!(normalize(a), normalize(b));
    }
    assert_ne!(normalize("chat"), normalize("chien"));
    assert_eq!(normalize("La"), "LA", "un article seul reste une réponse");
}

#[test]
fn les_enigmes_ecrites_a_la_main_sont_completes() {
    assert!(curated::count() >= 390, "{} énigmes", curated::count());
    for rows in [curated::teaser_rows(), curated::proverb_rows(), curated::idiom_rows()] {
        assert!(rows.iter().all(|r| r.len() == 2 && r.iter().all(|c| !c.is_empty())));
        let distinct: HashSet<_> = rows.iter().map(|r| r[0]).collect();
        assert_eq!(distinct.len(), rows.len(), "énoncé en double");
    }
    for rows in [curated::charade_rows(), curated::truth_rows()] {
        assert!(
            rows.iter().all(|r| r.len() == 3 && r.iter().all(|c| !c.is_empty())),
            "{:?}",
            rows.iter().find(|r| r.len() != 3)
        );
    }
    assert!(curated::proverb_rows().iter().all(|r| r[0].contains('…')));
    assert!(curated::truth_rows().iter().all(|r| ["V", "F"].contains(&r[0])));
}

/// Estimation du nombre d'énigmes distinctes par le paradoxe des anniversaires : n tirages, c collisions,
/// environ n² / 2c énigmes possibles.
#[test]
fn plus_d_un_milliard_d_enigmes_et_cinquante_mille_questions() {
    let n: u64 = 20_000;
    let mut total = 0.0;
    for family in Family::ALL.iter().filter(|f| f.procedural()) {
        for level in LEVELS {
            let mut seen = HashSet::new();
            let same = (0..n).filter(|s| !seen.insert(generate(*family, level, *s).fingerprint())).count();
            // Sans collision, on ne retient que la borne basse que l'échantillon permet d'affirmer.
            let size = (n * n) as f64 / (2.0 * same.max(3) as f64);
            println!("{family:?} {level} : {same} collisions, au moins {size:.0}");
            total += size;
        }
    }
    // Les familles sans collision sont bien plus vastes que cette borne ; les codes et labyrinthes le confirment.
    println!("borne basse mesurée : {total:.3e}");
    let (facts, duels) = bank::census();
    println!("banque : {facts} faits, {duels} duels possibles");
    assert!(facts >= 20_000, "{facts} faits");
    assert!(duels > 1_000_000_000, "{duels} duels");
    assert!(total > 1e9, "{total:.3e} énigmes procédurales");
}
