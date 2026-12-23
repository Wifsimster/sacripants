//! Le cube dans les mains : on le tourne en tirant à côté, on tourne une tranche en tirant dessus.
//!
//! La souris compte ici depuis le milieu de l'écran, en demi-hauteurs, vers la droite et vers le bas.

use crate::cube::{Cube, Turn, index, scramble, undone};
use crate::{Dice, Feat, Out, Pad, Score, Sound, Town, key, plain_letter};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};

/// Combien de gestes pour mélanger.
const MIX: usize = 22;
/// L'œil : assez haut pour voir la nappe.
const EYE: Vec3 = vec3(0.0, 4.4, 9.4);
const AIM: Vec3 = vec3(0.0, -0.35, 0.0);
/// La moitié de la hauteur de l'écran, à une longueur de bras.
const LENS: f32 = 0.4;
/// Un petit cube, de son milieu à son bord ; le grand va donc de -1,5 à 1,5.
const HALF: f32 = 1.5;

/// L'œil, puis sa droite, son haut et son devant : les deux premiers mis à l'échelle de l'écran.
pub fn camera() -> [Vec3; 4] {
    let ahead = (AIM - EYE).normalize();
    let right = ahead.cross(Vec3::Y).normalize();
    [EYE, right * LENS, right.cross(ahead) * LENS, ahead]
}

/// Où tombe un point du monde sur l'écran.
fn project(p: Vec3) -> Vec2 {
    let [eye, right, up, ahead] = camera();
    let (p, k) = (p - eye, LENS * LENS);
    let deep = p.dot(ahead).max(0.01);
    vec2(p.dot(right), -p.dot(up)) / k / deep
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Mixing,
    /// Mélangé, le chrono attend le premier geste.
    Ready,
    Running,
    /// Rangé, dans les règles.
    Done,
    /// Rangé par quelqu'un d'autre, ou rien en cours : on joue pour rien.
    Free,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Why {
    Player,
    Undo,
    Mix,
    Help,
}

/// Une tranche en train de tourner.
struct Spin {
    turn: Turn,
    from: f32,
    goal: f32,
    angle: f32,
    /// De 0 à 1, en `lasts` secondes.
    along: f32,
    lasts: f32,
    why: Why,
}

enum Grab {
    None,
    /// À côté du cube : c'est lui qui tourne.
    View(Vec2),
    /// Sur une gommette, sans savoir encore dans quel sens on tire.
    Sticker {
        from: Vec2,
        point: Vec3,
        look: usize,
    },
    /// `pull` : le chemin de la souris, à l'écran, pour un radian.
    Slice {
        from: Vec2,
        axis: usize,
        layer: i8,
        pull: Vec2,
    },
}

pub struct Toy {
    cube: Cube,
    dice: Dice,
    /// Tous les gestes depuis un cube rangé ; les `mixed` premiers sont le mélange, et ne s'annulent pas.
    past: Vec<Turn>,
    mixed: usize,
    queue: VecDeque<(Turn, Why)>,
    spin: Option<Spin>,
    grab: Grab,
    pub view: Quat,
    whirl: Vec2,
    pub phase: Phase,
    pub time: f32,
    pub moves: u32,
    /// La gommette sous la souris.
    pub hover: Option<usize>,
    /// Depuis combien de temps on fait la fête ; zéro s'il n'y a rien à fêter.
    pub party: f32,
}

fn home() -> Quat {
    Quat::from_rotation_x(0.06) * Quat::from_rotation_y(-0.62)
}

impl Toy {
    /// Il est déjà mélangé. Ce n'est pas nous.
    pub fn new(seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let past = scramble(&mut dice, MIX);
        let mut cube = Cube::default();
        past.iter().for_each(|t| cube.turn(*t));
        Self {
            cube,
            dice,
            mixed: past.len(),
            past,
            queue: VecDeque::new(),
            spin: None,
            grab: Grab::None,
            view: home(),
            whirl: Vec2::ZERO,
            phase: Phase::Ready,
            time: 0.0,
            moves: 0,
            hover: None,
            party: 0.0,
        }
    }

    pub fn stickers(&self) -> &[u8; 54] {
        &self.cube.0
    }
    /// La tranche qui bouge : son axe, son étage, et de combien.
    pub fn turning(&self) -> Option<(usize, i8, f32)> {
        self.spin.as_ref().map(|s| (s.turn.axis as usize, s.turn.layer, s.angle))
    }
    /// De quoi le ranger, depuis là où il en est.
    pub fn solution(&self) -> Vec<Turn> {
        undone(&self.past)
    }
    /// Joue la solution à la place du joueur, comme si c'était lui : pour les essais.
    pub fn cheat(&mut self) {
        let turns = self.solution();
        self.hands_on();
        self.queue.extend(turns.into_iter().map(|t| (t, Why::Player)));
    }

    pub fn shuffle(&mut self, out: &mut Out) {
        self.grab = Grab::None;
        self.spin = None;
        self.queue.clear();
        if self.cube.solved() {
            self.past.clear();
        }
        self.mixed = self.past.len();
        self.queue.extend(scramble(&mut self.dice, MIX).into_iter().map(|t| (t, Why::Mix)));
        (self.phase, self.time, self.moves, self.party) = (Phase::Mixing, 0.0, 0, 0.0);
        out.bip(Sound::Mix);
    }

    fn undo(&mut self, out: &mut Out) {
        let free = matches!(self.grab, Grab::None | Grab::View(_));
        if free && self.spin.is_none() && self.queue.is_empty() && self.phase != Phase::Mixing {
            match self.past.last() {
                Some(t) if self.past.len() > self.mixed => self.queue.push_back((t.inverse(), Why::Undo)),
                _ => out.bip(Sound::Bad),
            }
        }
    }

    /// Commence à compter, si l'on comptait.
    fn hands_on(&mut self) {
        if self.phase == Phase::Ready {
            self.phase = Phase::Running;
        }
    }

    /// Quelle gommette est là : son point sur le cube, sa face, son numéro.
    fn pick(&self, at: Vec2) -> Option<(Vec3, usize, usize)> {
        let [eye, right, up, ahead] = camera();
        let back = self.view.inverse();
        let (o, d) = (back * eye, back * (ahead + right * at.x - up * at.y));
        let inv = d.recip();
        let (a, b) = ((-HALF - o) * inv, (HALF - o) * inv);
        let (near, far) = (a.min(b), a.max(b));
        let t = near.max_element();
        if t > far.min_element() || t < 0.0 {
            return None;
        }
        let axis = near.max_position();
        let p = o + d * t;
        let mut cell = [0i8; 3];
        for (k, c) in cell.iter_mut().enumerate() {
            *c = p[k].round().clamp(-1.0, 1.0) as i8;
        }
        let mut look = [0i8; 3];
        look[axis] = if p[axis] > 0.0 { 1 } else { -1 };
        cell[axis] = look[axis];
        Some((p, axis, index(cell, look)))
    }

    /// Le chemin de ce point à l'écran si sa tranche tournait d'un radian autour de cet axe.
    fn pull(&self, point: Vec3, axis: usize) -> Vec2 {
        let way = Vec3::AXES[axis].cross(point) * 0.02;
        (project(self.view * (point + way)) - project(self.view * (point - way))) / 0.04
    }

    fn hands(&mut self, pad: &Pad, dt: f32, out: &mut Out) {
        // Une fenêtre réduite n'a pas de taille, et tout ce que l'on en tire est infini.
        let at = pad.at.map(|(x, y)| vec2(x, y)).filter(|a| a.is_finite());
        self.hover = at.filter(|_| self.spin.is_none() && matches!(self.grab, Grab::None)).and_then(|a| self.pick(a)).map(|p| p.2);
        if pad.click
            && let Some(a) = at
        {
            self.grab = match self.pick(a) {
                Some((point, look, _)) if self.spin.is_none() && self.queue.is_empty() => Grab::Sticker { from: a, point, look },
                Some(_) => Grab::None,
                None => Grab::View(a),
            };
        }
        if !pad.down {
            self.let_go();
        }
        let Some(a) = at else { return };
        match &mut self.grab {
            Grab::None => {}
            Grab::View(last) => {
                let by = a - *last;
                *last = a;
                self.whirl = self.whirl.lerp(by * 2.6 / dt.max(0.001), 0.5);
                self.roll(by * 2.6);
            }
            Grab::Sticker { from, point, look } => {
                let (from, point, look) = (*from, *point, *look);
                let drag = a - from;
                if drag.length() > 0.025 {
                    // Des deux tranches possibles, celle qui suit le mieux la main.
                    let best = (0..3).filter(|k| *k != look).map(|k| (k, self.pull(point, k))).max_by(|x, y| {
                        let fit = |p: Vec2| drag.dot(p.normalize_or_zero()).abs();
                        fit(x.1).total_cmp(&fit(y.1))
                    });
                    if let Some((axis, pull)) = best {
                        let layer = point[axis].round().clamp(-1.0, 1.0) as i8;
                        let turn = Turn { axis: axis as u8, layer, quarters: 1 };
                        self.spin = Some(Spin { turn, from: 0.0, goal: 0.0, angle: 0.0, along: 0.0, lasts: 0.0, why: Why::Player });
                        self.grab = Grab::Slice { from, axis, layer, pull };
                        self.hands_on();
                        out.at(Sound::Turn, 0.95);
                    }
                }
            }
            Grab::Slice { from, axis, layer, pull } => {
                let angle = (a - *from).dot(*pull) / pull.length_squared().max(0.02);
                if let Some(s) = &mut self.spin
                    && s.turn.axis as usize == *axis
                    && s.turn.layer == *layer
                {
                    // Un léger cran à chaque quart de tour.
                    let snap = (angle / FRAC_PI_2).round() * FRAC_PI_2;
                    let pullback = (1.0 - ((angle - snap).abs() / 0.22).min(1.0)) * 0.6;
                    let goal = (angle + (snap - angle) * pullback).clamp(-TAU_AND_A_BIT, TAU_AND_A_BIT);
                    s.angle += (goal - s.angle) * (1.0 - (-32.0 * dt).exp());
                }
            }
        }
    }

    /// Lâche ce que l'on tenait ; une tranche finit seule vers le quart de tour le plus proche.
    fn let_go(&mut self) {
        if let (Grab::Slice { .. }, Some(s)) = (&self.grab, &mut self.spin) {
            // On pardonne un geste un peu court.
            let n = ((s.angle.abs() / FRAC_PI_2 + 0.22).round() * s.angle.signum()) as i32;
            s.turn.quarters = [0, 1, 2, -1][n.rem_euclid(4) as usize];
            (s.from, s.goal, s.along, s.lasts) = (s.angle, n as f32 * FRAC_PI_2, 0.0, 0.13);
        }
        if matches!(self.grab, Grab::View(_)) && self.whirl.length() < 0.3 {
            self.whirl = Vec2::ZERO;
        }
        self.grab = Grab::None;
    }

    fn roll(&mut self, by: Vec2) {
        let [_, right, up, _] = camera();
        let turn = Quat::from_axis_angle(up.normalize(), by.x) * Quat::from_axis_angle(right.normalize(), by.y);
        self.view = (turn * self.view).normalize();
    }

    fn keys(&mut self, pad: &Pad, out: &mut Out) {
        for l in &pad.typed {
            let Some(c) = plain_letter(l.c) else { continue };
            match c {
                'M' => self.shuffle(out),
                'Z' => self.undo(out),
                'R' => (self.view, self.whirl) = (home(), Vec2::ZERO),
                // Ce qui est en l'air s'arrête net : la solution part de ce qui est posé.
                'S' if self.phase != Phase::Mixing && !self.cube.solved() => {
                    (self.grab, self.spin) = (Grab::None, None);
                    self.queue = self.solution().into_iter().map(|t| (t, Why::Help)).collect();
                    self.phase = Phase::Free;
                }
                c => {
                    let busy = matches!(self.phase, Phase::Mixing) || self.queue.iter().any(|q| q.1 == Why::Help) || self.queue.len() > 5;
                    if let Some(t) = Turn::named(c, l.c.is_uppercase())
                        && !busy
                        && matches!(self.grab, Grab::None | Grab::View(_))
                    {
                        self.queue.push_back((t, Why::Player));
                        self.hands_on();
                    }
                }
            }
        }
        if pad.hit(key::RUB) || pad.hit(key::BACK) {
            self.undo(out);
        }
        if pad.hit(key::START) && matches!(self.phase, Phase::Done | Phase::Free) {
            self.shuffle(out);
        }
    }

    pub fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out) {
        let dt = dt.min(0.1);
        self.keys(pad, out);
        self.hands(pad, dt, out);
        let turn = vec2(pad.dx(), pad.dy());
        if turn != Vec2::ZERO {
            self.whirl = turn * 2.2;
        }
        if !matches!(self.grab, Grab::View(_)) {
            self.roll(self.whirl * dt);
            self.whirl *= (-4.5 * dt).exp();
        }
        if self.phase == Phase::Running {
            self.time += dt;
        }
        if self.party > 0.0 {
            self.party += dt;
            self.roll(vec2((3.0 - self.party).clamp(0.0, 2.0) * 1.8 * dt, 0.0));
        }
        if self.spin.is_none()
            && let Some((turn, why)) = self.queue.pop_front()
        {
            let goal = turn.quarters as f32 * FRAC_PI_2;
            let long = if turn.quarters == 2 { 1.5 } else { 1.0 };
            let lasts = long
                * if why == Why::Mix {
                    0.055
                } else if self.queue.len() > 2 {
                    0.13
                } else {
                    0.19
                };
            self.spin = Some(Spin { turn, from: 0.0, goal, angle: 0.0, along: 0.0, lasts, why });
            if why != Why::Mix {
                out.at(Sound::Turn, 0.9 + self.dice.unit() * 0.2);
            }
        }
        let held = matches!(self.grab, Grab::Slice { .. });
        let Some(s) = &mut self.spin else { return };
        if held {
            return;
        }
        s.along = (s.along + dt / s.lasts.max(0.01)).min(1.0);
        let f = s.along;
        // Part d'un coup, arrive en douceur.
        s.angle = s.from + (s.goal - s.from) * (1.0 - (1.0 - f).powi(3));
        if f >= 1.0
            && let Some(s) = self.spin.take()
        {
            self.land(s.turn, s.why, town, out);
        }
    }

    /// La tranche est arrivée : cette fois c'est joué.
    fn land(&mut self, turn: Turn, why: Why, town: &Town, out: &mut Out) {
        if turn.quarters == 0 {
            return;
        }
        self.cube.turn(turn);
        if why != Why::Mix {
            out.at(Sound::Snap, 0.92 + self.dice.unit() * 0.16);
        }
        match why {
            Why::Mix => {
                self.past.push(turn);
                self.mixed = self.past.len();
                if self.queue.is_empty() {
                    self.phase = Phase::Ready;
                }
            }
            Why::Player => {
                self.past.push(turn);
                self.moves += 1;
            }
            // Ces deux-là rejouent le dernier geste à l'envers.
            Why::Undo | Why::Help => {
                self.past.pop();
                self.moves = self.moves.saturating_sub((why == Why::Undo) as u32);
            }
        }
        if why != Why::Mix && self.cube.solved() {
            self.queue.clear();
            self.past.clear();
            self.mixed = 0;
            if self.phase == Phase::Running {
                self.phase = Phase::Done;
                self.party = 0.001;
                out.bip(Sound::Fanfare);
                let tag = if town.tag.len() == 3 { town.tag.clone() } else { crate::tag_of(&town.name) };
                out.scores.push(Score { feat: Feat::Cube, points: crate::tenths(self.time), tag });
            }
        }
    }
}

const TAU_AND_A_BIT: f32 = 2.2 * PI;

#[cfg(test)]
mod tests {
    use super::*;

    /// Une fenêtre réduite pendant que l'on tire donne des positions infinies : le cube n'en garde rien.
    #[test]
    fn a_vanishing_window_does_not_break_it() {
        let mut t = Toy::new(4);
        let mut out = Out::default();
        let town = Town::default();
        for (k, at) in [(1.4, 0.0), (f32::INFINITY, f32::NAN), (1.3, 0.1)].into_iter().enumerate() {
            t.step(&Pad { at: Some(at), down: true, click: k == 0, ..Pad::default() }, 0.016, &town, &mut out);
        }
        assert!(t.view.is_finite() && t.whirl.is_finite());
    }

    /// Même après une heure, un cube rangé s'inscrit au tableau.
    #[test]
    fn patience_still_counts() {
        assert!(Feat::Cube.sane(crate::tenths(9_000.0)) && Feat::Mines.sane(crate::tenths(9_000.0)));
    }

    fn wait(t: &mut Toy, secs: f32, out: &mut Out) {
        for _ in 0..(secs * 60.0) as i32 {
            t.step(&Pad::default(), 1.0 / 60.0, &Town::default(), out);
        }
    }
    fn say(t: &mut Toy, text: &str, out: &mut Out) {
        for c in text.chars() {
            t.step(&Pad { typed: vec![c.into()], ..Pad::default() }, 1.0 / 60.0, &Town::default(), out);
            wait(t, 0.4, out);
        }
    }

    #[test]
    fn a_letter_and_its_capital_cancel_out() {
        let (mut t, mut out) = (Toy::new(1), Out::default());
        let before = t.cube.clone();
        say(&mut t, "hDaGbP", &mut out);
        assert_ne!(t.cube, before);
        assert_eq!((t.moves, t.phase), (6, Phase::Running));
        say(&mut t, "pBgAdH", &mut out);
        assert_eq!(t.cube, before);
        say(&mut t, "hd", &mut out);
        for _ in 0..2 {
            t.step(&Pad { hit: key::RUB, ..Pad::default() }, 0.02, &Town::default(), &mut out);
            wait(&mut t, 0.4, &mut out);
        }
        assert_eq!(t.cube, before);
        assert_eq!(t.moves, 12);
    }

    /// On range, on compte une fois, on fête une fois.
    #[test]
    fn solving_is_celebrated_once() {
        let (mut t, mut out) = (Toy::new(5), Out::default());
        say(&mut t, "had", &mut out);
        let hands: Vec<Turn> = t.solution();
        assert_eq!(hands.len(), MIX + 3);
        t.cheat();
        wait(&mut t, 12.0, &mut out);
        assert!(t.cube.solved() && t.phase == Phase::Done && t.party > 0.0);
        assert_eq!(out.scores.len(), 1);
        assert!(Feat::Cube.sane(out.scores[0].points) && out.scores[0].tag == "AAA");
        // Tourner et revenir ne compte plus.
        say(&mut t, "hH", &mut out);
        assert_eq!(out.scores.len(), 1);
        say(&mut t, "m", &mut out);
        wait(&mut t, 4.0, &mut out);
        assert!(!t.cube.solved() && t.phase == Phase::Ready && t.solution().len() == MIX);
        // Se faire aider ne rapporte rien.
        say(&mut t, "s", &mut out);
        wait(&mut t, 12.0, &mut out);
        assert!(t.cube.solved() && t.phase == Phase::Free);
        assert_eq!(out.scores.len(), 1);
    }

    /// Tirer une gommette vers la droite fait bien partir sa rangée vers la droite.
    #[test]
    fn a_sticker_follows_the_hand() {
        let (mut t, mut out) = (Toy::new(2), Out::default());
        t.view = Quat::IDENTITY;
        let before = t.cube.clone();
        let from = project(vec3(-1.0, 1.0, 1.5));
        assert_eq!(t.pick(from).map(|p| p.2), Some(index([-1, 1, 1], [0, 0, 1])));
        let to = project(vec3(1.0, 1.0, 1.5));
        let mut pad = Pad { at: Some(from.into()), down: true, click: true, ..Pad::default() };
        t.step(&pad, 0.02, &Town::default(), &mut out);
        pad.click = false;
        for k in 0..=30 {
            pad.at = Some(from.lerp(to, k as f32 / 30.0).into());
            t.step(&pad, 0.02, &Town::default(), &mut out);
        }
        assert!(matches!(t.turning(), Some((1, 1, a)) if a > 0.5), "{:?}", t.turning());
        wait(&mut t, 0.5, &mut out);
        let mut after = before;
        after.turn(Turn { axis: 1, layer: 1, quarters: 1 });
        assert_eq!(t.cube, after);
        // À côté du cube, c'est tout le cube qui tourne, et rien ne compte.
        let (view, moves) = (t.view, t.moves);
        assert!(t.pick(vec2(0.95, 0.9)).is_none());
        t.step(&Pad { at: Some((0.95, 0.9)), down: true, click: true, ..Pad::default() }, 0.02, &Town::default(), &mut out);
        t.step(&Pad { at: Some((0.8, 0.8)), down: true, ..Pad::default() }, 0.02, &Town::default(), &mut out);
        assert!(t.view.angle_between(view) > 0.1 && t.moves == moves);
    }

    #[test]
    fn ten_thousand_clumsy_steps() {
        let (mut t, mut dice, mut out) = (Toy::new(3), Dice::new(4), Out::default());
        let mut pad = Pad::default();
        for _ in 0..10_000 {
            pad.typed = if dice.chance(0.05) {
                vec![(*dice.pick(&['h', 'B', 'd', 'G', 'a', 'P', 'm', 'z', 's', 'r', '4'])).into()]
            } else {
                vec![]
            };
            if dice.chance(0.3) {
                pad.at = Some((dice.range(-1.5, 1.5), dice.range(-1.0, 1.0)));
            }
            let down = dice.chance(0.85);
            pad.click = down && !pad.down;
            pad.down = down;
            pad.hit = if dice.chance(0.02) { key::RUB } else { 0 };
            t.step(&pad, 0.02, &Town::default(), &mut out);
            assert!(t.view.is_finite());
        }
        // Quoi qu'on ait fait, la solution range.
        t.step(&Pad::default(), 0.02, &Town::default(), &mut out);
        wait(&mut t, 20.0, &mut out);
        let mut c = t.cube.clone();
        t.solution().iter().for_each(|s| c.turn(*s));
        assert!(c.solved());
    }
}
