//! Le cube : cinquante-quatre gommettes, et des tranches qui tournent. Rien d'autre à savoir, et pourtant.
//!
//! Les axes : x va vers la droite, y vers le haut, z vers nous. Une gommette est rangée par sa face
//! (droite, gauche, haut, bas, avant, arrière), puis par sa place sur les deux axes suivants.

use crate::Dice;

pub const STICKERS: usize = 54;

/// Un geste : quelle tranche, et combien de quarts de tour (-1, 1 ou 2) dans le sens positif de l'axe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Turn {
    pub axis: u8,
    pub layer: i8,
    pub quarters: i8,
}

impl Turn {
    /// D'après sa lettre : H haut, B bas, G gauche, D droite, A avant, P postérieur. `back` : dans l'autre sens.
    pub fn named(letter: char, back: bool) -> Option<Self> {
        let (axis, layer) = match letter.to_ascii_uppercase() {
            'D' => (0, 1),
            'G' => (0, -1),
            'H' => (1, 1),
            'B' => (1, -1),
            'A' => (2, 1),
            'P' => (2, -1),
            _ => return None,
        };
        // Dans le sens des aiguilles d'une montre, pour qui regarde la face bien en face.
        Some(Self { axis, layer, quarters: if back { layer } else { -layer } })
    }
    pub fn inverse(self) -> Self {
        Self { quarters: if self.quarters == 2 { 2 } else { -self.quarters }, ..self }
    }
}

/// Lit « D' B' D B ».
pub fn parse(text: &str) -> Vec<Turn> {
    text.split_whitespace().filter_map(|w| Turn::named(w.chars().next()?, w.ends_with('\''))).collect()
}

type Spot = [i8; 3];

/// Un quart de tour autour d'un axe.
fn quarter(v: Spot, axis: usize) -> Spot {
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut out = v;
    (out[b], out[c]) = (-v[c], v[b]);
    out
}

/// Où est cette gommette : son petit cube, et vers où elle regarde.
fn place(k: usize) -> (Spot, Spot) {
    let (axis, side) = (k / 9 / 2, if k / 9 % 2 == 0 { 1 } else { -1 });
    let (mut at, mut look) = ([0; 3], [0; 3]);
    (at[axis], look[axis]) = (side, side);
    at[(axis + 1) % 3] = (k % 9 / 3) as i8 - 1;
    at[(axis + 2) % 3] = (k % 3) as i8 - 1;
    (at, look)
}

/// Et l'inverse.
pub fn index(at: Spot, look: Spot) -> usize {
    let axis = look.iter().position(|v| *v != 0).unwrap_or(0);
    let face = axis * 2 + (look[axis] < 0) as usize;
    face * 9 + (at[(axis + 1) % 3] + 1) as usize * 3 + (at[(axis + 2) % 3] + 1) as usize
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cube(pub [u8; STICKERS]);

impl Default for Cube {
    fn default() -> Self {
        Self(std::array::from_fn(|k| (k / 9) as u8))
    }
}

impl Cube {
    pub fn turn(&mut self, t: Turn) {
        for _ in 0..t.quarters.rem_euclid(4) {
            let old = self.0;
            for (k, sticker) in old.into_iter().enumerate() {
                let (at, look) = place(k);
                if at[t.axis as usize] == t.layer {
                    self.0[index(quarter(at, t.axis as usize), quarter(look, t.axis as usize))] = sticker;
                }
            }
        }
    }

    /// Rangé : chaque face d'une seule couleur, de quelque côté qu'on le tienne.
    pub fn solved(&self) -> bool {
        self.0.chunks(9).all(|face| face.iter().all(|s| *s == face[0]))
    }
}

/// Un mélange : des gestes, donc toujours de quoi revenir en arrière.
pub fn scramble(dice: &mut Dice, n: usize) -> Vec<Turn> {
    let mut out: Vec<Turn> = vec![];
    while out.len() < n {
        let t = Turn { axis: dice.index(3) as u8, layer: *dice.pick(&[-1, 1]), quarters: *dice.pick(&[-1, 1, 2]) };
        // Deux fois la même tranche ne mélange rien ; trois fois le même axe non plus.
        let same = |k: usize| out.len().checked_sub(k).and_then(|i| out.get(i)).copied();
        let twice = same(1).is_some_and(|p| p.axis == t.axis && p.layer == t.layer);
        let thrice = same(1).is_some_and(|p| p.axis == t.axis) && same(2).is_some_and(|p| p.axis == t.axis);
        if !twice && !thrice {
            out.push(t);
        }
    }
    out
}

/// Les gestes qui défont ceux-là.
pub fn undone(turns: &[Turn]) -> Vec<Turn> {
    turns.iter().rev().map(|t| t.inverse()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque gommette porte son numéro : on peut les suivre une à une.
    fn marked() -> Cube {
        Cube(std::array::from_fn(|k| k as u8))
    }

    fn play(c: &mut Cube, turns: &[Turn]) {
        turns.iter().for_each(|t| c.turn(*t));
    }

    fn every_turn() -> Vec<Turn> {
        (0..3).flat_map(|axis| (-1..=1).flat_map(move |layer| [-1, 1, 2].map(move |quarters| Turn { axis, layer, quarters }))).collect()
    }

    #[test]
    fn places_and_numbers_agree() {
        for k in 0..STICKERS {
            let (at, look) = place(k);
            assert_eq!(index(at, look), k);
        }
    }

    #[test]
    fn four_quarters_change_nothing() {
        for t in every_turn() {
            let mut c = marked();
            c.turn(t);
            assert_ne!(c, marked());
            for _ in 0..if t.quarters == 2 { 1 } else { 3 } {
                c.turn(t);
            }
            assert_eq!(c, marked(), "{t:?}");
            c.turn(t);
            c.turn(t.inverse());
            assert_eq!(c, marked(), "{t:?}");
        }
    }

    #[test]
    fn a_scramble_can_always_be_undone() {
        for seed in 0..500 {
            let turns = scramble(&mut Dice::new(seed), 22);
            let mut c = marked();
            play(&mut c, &turns);
            assert_ne!(c, marked());
            play(&mut c, &undone(&turns));
            assert_eq!(c, marked());
            let mut c = Cube::default();
            play(&mut c, &turns);
            assert!(!c.solved(), "un mélange qui ne mélange pas : {seed}");
        }
    }

    #[test]
    fn nine_stickers_of_each_colour_forever() {
        let (mut c, mut dice, all) = (Cube::default(), Dice::new(8), every_turn());
        for _ in 0..5_000 {
            c.turn(*dice.pick(&all));
            for colour in 0..6 {
                assert_eq!(c.0.iter().filter(|s| **s == colour).count(), 9);
            }
        }
    }

    /// Tenu la tête en bas, un cube rangé reste rangé.
    #[test]
    fn solved_from_any_side() {
        let mut c = Cube::default();
        for layer in -1..=1 {
            c.turn(Turn { axis: 0, layer, quarters: 1 });
            assert_eq!(c.solved(), layer == 1);
        }
    }

    /// Le sens des lettres : « D » monte la face avant vers le haut, « H » envoie l'avant à gauche.
    #[test]
    fn letters_turn_clockwise() {
        let mut c = Cube::default();
        play(&mut c, &parse("D"));
        assert_eq!(c.0[index([1, 1, 0], [0, 1, 0])], 4);
        let mut c = Cube::default();
        play(&mut c, &parse("H"));
        assert_eq!(c.0[index([-1, 1, 0], [-1, 0, 0])], 4);
        let mut c = Cube::default();
        play(&mut c, &parse("A"));
        assert_eq!(c.0[index([1, 0, 1], [1, 0, 0])], 2);
        assert_eq!(parse("D' x H").len(), 2);
    }

    /// Ce que Célestine écrit sur sa page est vrai.
    #[test]
    fn the_recipes_of_the_web_page_work() {
        let kept = |text: &str, keep: &dyn Fn(Spot) -> bool| {
            let mut c = marked();
            play(&mut c, &parse(text));
            (0..STICKERS).filter(|k| keep(place(*k).0)).all(|k| c.0[k] == k as u8)
        };
        let find = |name: &str| crate::web::RECIPES.iter().find(|r| r.0 == name).map_or("", |r| r.1);
        // Au plus six fois, et tout revient.
        assert!(kept(&[find("coin"); 6].join(" "), &|_| true));
        // Le milieu : seule la place de devant à droite change, sous l'étage du haut.
        assert!(kept(find("milieu"), &|p| p[1] < 1 && p != [1, 0, 1]));
        assert!(!kept(find("milieu"), &|p| p[1] < 1));
        for name in ["croix", "tour", "place"] {
            assert!(kept(find(name), &|p| p[1] < 1), "{name}");
        }
        // Les bras tournent sans se retourner, et l'un d'eux ne bouge pas.
        let mut c = marked();
        play(&mut c, &parse(find("tour")));
        let arms = [[0, 1, 1], [1, 1, 0], [0, 1, -1], [-1, 1, 0]];
        assert!(arms.iter().all(|a| c.0[index(*a, [0, 1, 0])] / 9 == 2));
        assert_eq!(arms.iter().filter(|a| c.0[index(**a, [0, 1, 0])] == index(**a, [0, 1, 0]) as u8).count(), 1);
        // Trois coins tournent ; le bras et le coin de devant à droite restent.
        assert!(kept(find("place"), &|p| p[1] < 1 || p[0] == 0 || p[2] == 0 || p == [1, 1, 1]));
        assert!(kept(&[find("place"); 3].join(" "), &|_| true));
    }
}
