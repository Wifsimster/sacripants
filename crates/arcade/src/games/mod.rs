//! Les jeux de la borne. Tous avancent d'un soixantième de seconde à la fois, sur la même petite toile.

mod bricks;
mod hedgehog;
mod hens;
mod herd;
mod maze;
mod mill;
mod rally;

use crate::canvas::{Canvas, Pose, ink};
use crate::{Dice, Feat, Out, Pad, Song, art, spaced};

pub const W: i32 = 320;
pub const H: i32 = 240;
/// La hauteur du bandeau des points.
pub const BAR: i32 = 16;
pub const DT: f32 = 1.0 / 60.0;

/// Où en est la partie.
#[derive(Clone, Debug)]
pub struct Run {
    pub points: u32,
    pub lives: u8,
    pub level: u8,
    pub over: bool,
    /// Le score à battre, pour le bandeau.
    pub best: u32,
    /// Le prochain cadeau d'une vie.
    gift: u32,
}

impl Run {
    fn new(lives: u8) -> Self {
        Self { points: 0, lives, level: 1, over: false, best: 0, gift: 10_000 }
    }
    fn win(&mut self, points: u32, out: &mut Out) {
        self.points = (self.points + points).min(9_999_990);
        if self.points >= self.gift {
            self.gift += 25_000;
            self.lives = (self.lives + 1).min(9);
            out.bip(crate::Sound::Life);
        }
    }
    /// Une vie de moins ; vrai si c'était la dernière.
    fn lose(&mut self) -> bool {
        self.lives = self.lives.saturating_sub(1);
        self.over |= self.lives == 0;
        self.over
    }
}

pub trait Game: Send + Sync {
    /// Un soixantième de seconde.
    fn step(&mut self, pad: &Pad, out: &mut Out);
    fn draw(&self, c: &mut Canvas);
    fn run(&self) -> &Run;
    fn run_mut(&mut self) -> &mut Run;
    /// Ce que ferait quelqu'un qui connaît le jeu : la borne se joue toute seule quand personne ne la regarde.
    fn pilot(&self) -> Pad;
    /// Où regarder, en points de la toile : le héros, d'ordinaire.
    fn eye(&self) -> (f32, f32);
    /// Tout droit à ce niveau : pour les essais et les photographies.
    fn skip(&mut self, level: u8);
}

/// Les jeux, dans l'ordre du menu.
pub const LIST: [Feat; 7] = [Feat::Maze, Feat::Hens, Feat::Bricks, Feat::Herd, Feat::Rally, Feat::Mill, Feat::Hedgehog];

pub fn start(feat: Feat, seed: u32) -> Box<dyn Game> {
    match feat {
        Feat::Hens => Box::new(hens::Hens::new(seed)),
        Feat::Bricks => Box::new(bricks::Bricks::new(seed)),
        Feat::Herd => Box::new(herd::Herd::new(seed)),
        Feat::Rally => Box::new(rally::Rally::new(seed)),
        Feat::Mill => Box::new(mill::Mill::new(seed)),
        Feat::Hedgehog => Box::new(hedgehog::Hedgehog::new(seed)),
        _ => Box::new(maze::Maze::new(seed)),
    }
}

pub fn song(feat: Feat) -> Song {
    match feat {
        Feat::Hens => Song::Hens,
        Feat::Bricks => Song::Bricks,
        Feat::Herd => Song::Herd,
        Feat::Rally => Song::Rally,
        Feat::Mill => Song::Mill,
        Feat::Hedgehog => Song::Hedgehog,
        _ => Song::Maze,
    }
}

/// En deux lignes : de quoi il s'agit, et sur quoi appuyer.
pub fn pitch(feat: Feat) -> [&'static str; 2] {
    match feat {
        Feat::Hens => ["Les poules ont pris la fusée du 14. Défendez le poulailler.", "←\u{a0}→\u{a0}bouger   ESPACE\u{a0}tirer"],
        Feat::Bricks => {
            ["Une baguette, un petit pois, et tout le rayon fromages.", "←\u{a0}→\u{a0}ou\u{a0}la\u{a0}souris   ESPACE\u{a0}lancer"]
        }
        Feat::Herd => ["Blanquette rentre les moutons égarés. La queue s'allonge.", "FLÈCHES tourner"],
        Feat::Rally => ["Le tour de l'île avant midi. Le facteur vous regarde.", "↑\u{a0}rouler   ↓\u{a0}freiner   ←\u{a0}→\u{a0}tourner"],
        Feat::Mill => ["Tout en haut du moulin, l'oie. Et elle a des fromages.", "FLÈCHES\u{a0}marcher,\u{a0}grimper   ESPACE\u{a0}sauter"],
        Feat::Hedgehog => ["Un hérisson rentre chez lui. Il y a la route, puis l'eau.", "FLÈCHES sauter d'une case"],
        _ => ["Une souris, des miettes, trois villageois et un mouton.", "FLÈCHES trottiner"],
    }
}

/// La touche d'une direction.
fn toward(d: [i32; 2]) -> u16 {
    match d {
        [0, y] if y < 0 => crate::key::UP,
        [0, y] if y > 0 => crate::key::DOWN,
        [x, _] if x < 0 => crate::key::LEFT,
        [x, _] if x > 0 => crate::key::RIGHT,
        _ => 0,
    }
}

/// Une manette tenue par le pilote. `hit` et `held` : les mêmes touches.
fn press(k: u16) -> Pad {
    Pad { held: k, hit: k, ..Pad::default() }
}

/// Le bandeau : les points, le meilleur, le niveau, les vies.
fn bar(c: &mut Canvas, run: &Run) {
    c.rect(0, 0, W, BAR, ink::DEEP);
    c.rect(0, BAR - 1, W, 1, ink::PLUM);
    c.bold(5, 4, &spaced(run.points), ink::GOLD);
    let best = run.best.max(run.points);
    c.text_mid(W / 2 - 24, 4, &format!("MIEUX {}", spaced(best)), if best == run.points { ink::LEMON } else { ink::LILAC });
    c.text_mid(W / 2 + 52, 4, &format!("NIV. {}", run.level), ink::PAPER);
    for k in 0..run.lives.min(6) as i32 {
        c.draw(art::HEART, W - 12 - k * 9, 5);
    }
}

/// Les étincelles, les plumes, et les points qui s'envolent.
#[derive(Default)]
struct Fizz {
    dots: Vec<Dot>,
    notes: Vec<Note>,
}

struct Dot {
    at: [f32; 2],
    go: [f32; 2],
    left: f32,
    ink: u8,
    fall: f32,
    big: i32,
}

struct Note {
    at: [f32; 2],
    left: f32,
    text: String,
    ink: u8,
}

impl Fizz {
    fn burst(&mut self, dice: &mut Dice, x: f32, y: f32, n: usize, inks: &[u8], speed: f32) {
        for _ in 0..n {
            let (a, v) = (dice.range(0.0, std::f32::consts::TAU), dice.range(0.25, 1.0) * speed);
            self.dots.push(Dot {
                at: [x, y],
                go: [a.cos() * v, a.sin() * v - speed * 0.3],
                left: dice.range(0.25, 0.7),
                ink: *dice.pick(inks),
                fall: speed * 2.0,
                big: 1 + dice.chance(0.4) as i32,
            });
        }
        // Au-delà, plus personne ne compte.
        let extra = self.dots.len().saturating_sub(260);
        self.dots.drain(..extra);
    }
    fn say(&mut self, x: f32, y: f32, text: impl Into<String>, ink: u8) {
        self.notes.push(Note { at: [x, y], left: 0.9, text: text.into(), ink });
    }
    fn step(&mut self) {
        for d in &mut self.dots {
            d.left -= DT;
            d.go[1] += d.fall * DT;
            d.at[0] += d.go[0] * DT;
            d.at[1] += d.go[1] * DT;
        }
        for n in &mut self.notes {
            n.left -= DT;
            n.at[1] -= 18.0 * DT;
        }
        self.dots.retain(|d| d.left > 0.0);
        self.notes.retain(|n| n.left > 0.0);
    }
    fn draw(&self, c: &mut Canvas) {
        for d in &self.dots {
            c.rect(d.at[0] as i32, d.at[1] as i32, d.big, d.big, d.ink);
        }
        for n in &self.notes {
            c.shout_mid(n.at[0] as i32, n.at[1] as i32, &n.text, n.ink);
        }
    }
}

/// Une annonce au milieu de l'écran : « NIVEAU 3 », « PRÊT ? ».
fn banner(c: &mut Canvas, y: i32, big: &str, small: &str) {
    c.title(W / 2, y, big, false, &[ink::LEMON, ink::GOLD, ink::ORANGE], ink::DEEP);
    if !small.is_empty() {
        c.shout_mid(W / 2, y + 22, small, ink::PAPER);
    }
}

/// Posé par les pieds, cerné, tout d'une couleur : pour les ombres et les éclairs.
fn flash(ink_: u8) -> Pose {
    Pose { flat: Some(ink_), edge: Some(ink::DEEP), ..Pose::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key;

    /// Un joueur ivre : il appuie sur tout, n'importe quand.
    fn drunk(dice: &mut Dice, pad: &mut Pad) {
        let before = pad.held;
        if dice.chance(0.12) {
            pad.held = [key::UP, key::DOWN, key::LEFT, key::RIGHT, key::A][dice.index(5)] | if dice.chance(0.5) { key::A } else { 0 };
        }
        pad.hit = pad.held & !before;
        pad.moved = dice.chance(0.05);
        pad.at = pad.moved.then(|| (dice.range(-20.0, 340.0), dice.range(-20.0, 260.0)));
        pad.click = dice.chance(0.02);
    }

    #[test]
    fn every_game_survives_ten_thousand_steps() {
        for feat in LIST {
            let (mut best, mut overs) = (0, 0);
            for seed in 0..4 {
                let (mut game, mut dice, mut pad, mut out) = (start(feat, seed), Dice::new(seed + 99), Pad::default(), Out::default());
                let mut c = Canvas::new(W, H);
                for k in 0..10_000 {
                    drunk(&mut dice, &mut pad);
                    let before = game.run().points;
                    game.step(&pad, &mut out);
                    assert!(game.run().points >= before, "{feat:?} : les points ne redescendent pas");
                    best = best.max(game.run().points);
                    if k % 50 == 0 {
                        game.draw(&mut c);
                    }
                    if game.run().over {
                        overs += 1;
                        game = start(feat, seed + overs);
                    }
                    out.bips.clear();
                }
            }
            assert!(best > 0 && feat.sane(best), "{feat:?} ne donne pas de points");
            assert!(overs > 0, "{feat:?} : même ivre mort, on ne perd pas ?");
        }
    }

    #[test]
    fn someone_who_knows_the_games_goes_far() {
        for feat in LIST {
            let mut far = 0;
            for seed in 0..6 {
                let (mut game, mut out) = (start(feat, seed), Out::default());
                for _ in 0..60 * 240 {
                    let pad = game.pilot();
                    game.step(&pad, &mut out);
                    if game.run().over || game.run().level >= 2 {
                        break;
                    }
                }
                far = far.max(game.run().level);
            }
            assert!(far >= 2, "{feat:?} : même le pilote reste au premier niveau");
        }
    }

    #[test]
    fn every_game_has_its_pitch() {
        for feat in LIST {
            for line in pitch(feat) {
                assert!(line.chars().all(crate::font::known), "{line}");
                assert!(crate::font::width(line, false) <= W - 12, "{line}");
            }
        }
    }

    #[test]
    fn ten_thousand_points_buy_a_life() {
        let (mut run, mut out) = (Run::new(3), Out::default());
        run.win(9_990, &mut out);
        assert_eq!(run.lives, 3);
        run.win(10, &mut out);
        assert_eq!((run.lives, out.bips.len()), (4, 1));
        assert!(!run.lose() && !run.lose() && !run.lose() && run.lose());
    }
}
