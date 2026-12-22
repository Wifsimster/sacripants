//! Les trente-neuf signes de l'anneau : l'île, point d'origine, et trente-huit constellations.
//! Le même fichier sert à graver l'anneau dans `tools/models`.

use std::sync::OnceLock;

use glam::{Vec2, vec2};

pub struct Sign {
    pub name: &'static str,
    /// Des lignes brisées, d'étoile en étoile, dans un carré de -1 à 1, `y` vers le haut.
    pub lines: Vec<Vec<Vec2>>,
}

/// Le point d'origine, qui termine toute adresse.
pub const HOME: u8 = 0;
/// Signes à trouver avant le point d'origine.
pub const ADDRESS: usize = 6;

pub fn signs() -> &'static [Sign] {
    static ALL: OnceLock<Vec<Sign>> = OnceLock::new();
    ALL.get_or_init(|| {
        let point = |p: &str| {
            let (x, y) = p.split_once(',').expect("un point s'écrit x,y");
            vec2(x.parse().expect("nombre"), y.parse().expect("nombre"))
        };
        include_str!("../assets/signes.txt")
            .lines()
            .map(|l| {
                let (name, rest) = l.split_once('|').expect("nom|lignes");
                Sign { name, lines: rest.split(';').map(|s| s.split_whitespace().map(point).collect()).collect() }
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_nine_signs() {
        let all = signs();
        assert_eq!(all.len(), 39);
        for s in all {
            assert!(s.lines.iter().all(|l| l.len() >= 2 && l.iter().all(|p| p.abs().max_element() <= 1.0)), "{}", s.name);
        }
    }
}
