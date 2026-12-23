//! Les vrais enregistrements : les pas, la pelle, le vélo, les chats, la mer, les jetons et les machines du casino. Préparés par
//! `tools/sounds/make.py`, tous libres de droits.

use super::Noise;

macro_rules! takes {
    ($($file:literal),+) => { &[$(include_bytes!(concat!("../../sounds/", $file, ".ogg"))),+] };
}

/// Les prises de ce bruit ; aucune s'il est calculé.
pub fn recorded(noise: Noise) -> &'static [&'static [u8]] {
    match noise {
        Noise::Grass => takes!("herbe1", "herbe2", "herbe3", "herbe4", "herbe5"),
        Noise::Stone => takes!("pierre1", "pierre2", "pierre3", "pierre4", "pierre5"),
        Noise::Wood => takes!("bois1", "bois2", "bois3", "bois4", "bois5"),
        Noise::Snow => takes!("neige1", "neige2", "neige3", "neige4", "neige5"),
        Noise::Sand => takes!("sable1", "sable2", "sable3", "sable4", "sable5"),
        Noise::Wet => takes!("eau1", "eau2", "eau3", "eau4"),
        Noise::Jump => takes!("saut1", "saut2", "saut3"),
        Noise::Land => takes!("chute1", "chute2", "chute3", "chute4"),
        Noise::Dig => takes!("creuse1", "creuse2", "creuse3", "creuse4"),
        Noise::Pat => takes!("tape1", "tape2", "tape3", "tape4"),
        Noise::Clang => takes!("tinte1", "tinte2", "tinte3"),
        Noise::Dring => takes!("sonnette1", "sonnette2"),
        Noise::Crash => takes!("gamelle1", "gamelle2"),
        Noise::Ratchet => takes!("cliquet1", "cliquet2"),
        Noise::Sea => takes!("mer"),
        Noise::Chip => takes!("jeton1", "jeton2", "jeton3", "jeton4"),
        Noise::Ball => takes!("bille1", "bille2", "bille3", "bille4"),
        Noise::Coins => takes!("gain1", "gain2", "gain3"),
        Noise::Stop => takes!("rouleau1", "rouleau2", "rouleau3"),
        Noise::Lever => takes!("levier1", "levier2"),
        Noise::Bag => takes!("sac1", "sac2"),
        Noise::Meow => takes!("miaou1", "miaou2", "miaou3", "miaou4", "miaou5", "miaou6"),
        Noise::Chirp => takes!("roucoule1", "roucoule2"),
        Noise::Hiss => takes!("feule"),
        Noise::Yawn => takes!("baille"),
        Noise::Purr => takes!("ronron"),
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use bevy::audio::{AudioSource, Decodable};

    use super::*;

    #[test]
    fn recordings_play_and_loop_cleanly() {
        for n in Noise::ALL {
            for (k, bytes) in recorded(*n).iter().enumerate() {
                let s: Vec<f32> = AudioSource { bytes: bytes.to_vec().into() }.decoder().collect();
                let top = |s: &[f32]| s.iter().fold(0.0_f32, |a, v| a.max(v.abs()));
                assert!((0.05..=1.0).contains(&top(&s)), "{n:?} {k} : crête {}", top(&s));
                if *n == Noise::Sea {
                    // Deux voies, une cinquantaine de secondes, et aucun saut là où la fin rejoint le début.
                    assert!(s.len() > 2 * 44_100 * 45, "{} valeurs", s.len());
                    assert!((s[0] - s[s.len() - 2]).abs() < 0.08, "{} puis {}", s[s.len() - 2], s[0]);
                } else if *n == Noise::Purr {
                    assert!(s.len() > 44_100 * 4 && (s[0] - s[s.len() - 1]).abs() < 0.08, "{} puis {}", s[s.len() - 1], s[0]);
                } else {
                    assert!(top(&s[s.len() - 60..]) < top(&s) * 0.12, "{n:?} {k} finit sec");
                    assert!(s.len() < 2 * 44_100, "{n:?} {k} traîne");
                }
            }
        }
    }
}
