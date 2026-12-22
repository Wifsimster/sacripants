//! Garde-fous sur des milliers d'énigmes de chaque famille.

use std::collections::HashSet;

use riddles::{Family, bank, curated, generate, normalize};

#[test]
fn riddles_are_well_formed() {
    for family in Family::ALL {
        for level in 1..=3 {
            for seed in 0..400 {
                let (r, at) = (generate(*family, level, seed), format!("{family:?} niveau {level} graine {seed}"));
                assert_eq!(r, generate(*family, level, seed), "{at} : la même graine rend la même énigme");
                assert!(r.prompt.len() > 5 && !r.why.is_empty(), "{at} : texte manquant");
                assert!(r.prompt.chars().count() < 210, "{at} : énoncé trop long : {}", r.prompt);
                assert!(r.big.as_ref().is_none_or(|b| b.chars().count() < 150), "{at} : {:?}", r.big);
                let distinct: HashSet<_> = r.options.iter().map(|o| o.to_lowercase()).collect();
                assert!(distinct.len() == r.options.len() && (2..=4).contains(&r.options.len()), "{at} : {:?}", r.options);
                assert!((r.good as usize) < r.options.len() && !r.solution().is_empty(), "{at}");
            }
        }
    }
}

#[test]
fn words_compare_loosely() {
    for (a, b) in [("Écureuil", "ecureuil"), ("un œuf", "OEUF"), ("  L'Étoile ", "étoile"), ("la clé", "cle")] {
        assert_eq!(normalize(a), normalize(b));
    }
    assert_ne!(normalize("chat"), normalize("chien"));
}

#[test]
fn handwritten_riddles_are_complete() {
    assert!(curated::count() >= 390, "{} énigmes", curated::count());
    for rows in [curated::teaser_rows(), curated::proverb_rows(), curated::idiom_rows()] {
        assert!(rows.iter().all(|r| r.len() == 2 && r.iter().all(|c| !c.is_empty())));
        let distinct: HashSet<_> = rows.iter().map(|r| r[0]).collect();
        assert_eq!(distinct.len(), rows.len(), "énoncé en double");
    }
    for rows in [curated::charade_rows(), curated::truth_rows()] {
        assert!(rows.iter().all(|r| r.len() == 3 && r.iter().all(|c| !c.is_empty())), "{:?}", rows.iter().find(|r| r.len() != 3));
    }
    assert!(curated::proverb_rows().iter().all(|r| r[0].contains('…')));
    assert!(curated::truth_rows().iter().all(|r| ["V", "F"].contains(&r[0])));
}

#[test]
fn nobody_will_run_out_of_questions() {
    let (facts, duels) = bank::census();
    println!("{facts} faits, {duels} duels possibles");
    assert!(facts >= 14_000 && duels > 1_000_000_000, "{facts} faits, {duels} duels");
}
