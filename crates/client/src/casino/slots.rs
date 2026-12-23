//! Une machine à sous en plein écran : les rouleaux, le levier, et ce qu'elle paie vraiment.
//! L'hôte a déjà tiré les symboles quand ils se mettent à tourner : ici, on fait durer le plaisir.

use bevy::prelude::*;
use game::casino::SPIN;
use game::{MACHINES, Machine, Stake, Symbol};
use world::noise::hash;

use super::{Do, HALTS, Spin, Stand, View, broke, gain, jackpot, plate, staked, stakes, symbol};
use crate::controls::Cap;
use crate::hud::panel;
use crate::party::Party;
use crate::ui::{Face, GOLD, PAPER, PLUM, RED, column, hex, plank, row};

/// Le meuble de chaque machine : son corps, son filet, son ventre.
const THEMES: [[u32; 3]; 3] = [[0xd0343c, 0xffedc4, 0x7a1726], [0x3a4fb0, 0x5fe0e8, 0x1d2356], [0x1f8f94, GOLD, 0x0c4450]];
const FLASHY: [u32; 5] = [0xff5a4a, 0xffd84a, 0x8be06a, 0x5ad0ff, 0xff8ad0];

/// Une vignette, et la largeur d'un rouleau. On en voit trois : celle du milieu compte.
const TILE: f32 = 150.0;
const DRUM: f32 = 226.0;
/// Vignettes qui défilent sur chaque rouleau.
const RUN: [usize; 3] = [17, 25, 33];

/// Ce qui bouge sur la page sans qu'il faille la refaire.
#[derive(Component, Clone, Copy)]
enum Moving {
    /// Un rouleau : lequel, et combien de vignettes il porte.
    Strip(usize, usize),
    Ball,
    Coin(usize),
}

/// Ce qui s'allume.
#[derive(Component, Clone, Copy)]
enum Lit {
    Bulb(usize),
    /// Une ligne des gains, et le trait qui la lit sur les rouleaux.
    Line(usize),
    Ray,
}

/// Ce que raconte la machine.
#[derive(Component)]
struct Says(usize);

pub fn plug(app: &mut App) {
    app.add_systems(Update, (turn, light, speak).after(super::sheets));
}

/// Ce dont dépend la page, en plus des mains.
pub fn told(v: &View, k: usize) -> String {
    let nth = v.stand.spins.get(k).and_then(|s| s.as_ref()).map_or(0, |s| s.nth);
    format!("{nth}{}", v.party.state.as_ref().map_or(0, |s| s.fixtures.pot))
}

/// Une vignette au hasard, mais toujours la même : celles qui passent sans s'arrêter.
fn passing(m: &Machine, seed: u32) -> Symbol {
    m.reel[(hash(seed as i32, 7, 31) * 4.999) as usize].0
}

/// Ce que porte un rouleau, de haut en bas. Il descend : ce qui sort est tout en haut, ce qu'on voyait avant tout en bas.
fn strip(m: &Machine, spin: Option<&Spin>, rest: [Symbol; 3], reel: usize) -> Vec<Symbol> {
    let seed = |nth: u32, k: u32| passing(m, nth * 101 + reel as u32 * 17 + k);
    let Some(s) = spin else { return vec![seed(0, 1), rest[reel], seed(0, 2)] };
    let filler = (0..RUN[reel] as u32).map(|k| seed(s.nth, 5 + k));
    [seed(s.nth, 1), s.stops[reel], seed(s.nth, 2)]
        .into_iter()
        .chain(filler)
        .chain([seed(s.nth - 1, 1), s.was[reel], seed(s.nth - 1, 2)])
        .collect()
}

/// De combien de vignettes ce rouleau a encore à descendre, `t` secondes après le coup de levier.
fn left(t: f32, reel: usize, tiles: usize) -> f32 {
    let u = (t / HALTS[reel]).clamp(0.0, 1.0);
    // Il part lancé et freine d'un coup sec, avec un petit rebond.
    let far = (tiles as f32 - 3.0) * (1.0 - u).powf(1.6);
    let after = t - HALTS[reel];
    if after > 0.0 { -0.09 * (after * 26.0).sin() * (-9.0 * after).exp() } else { far }
}

pub fn machine(p: &mut ChildSpawnerCommands, v: &View, k: usize) {
    let (f, k) = (v.f, k % MACHINES.len());
    let m = &MACHINES[k];
    let Some(state) = v.party.state.as_ref() else { return };
    let [body, trim, belly] = THEMES[k];
    let spin = v.stand.spins[k].as_ref();
    let node = Node { width: px(1560), padding: px(28).all(), align_self: AlignSelf::Center, ..column(18.0) };
    p.spawn((plank(node, body, 46.0), Outline::new(px(6), px(0), hex(trim)))).with_children(|p| {
        // Le fronton : le nom entre deux rangées d'ampoules, et la cagnotte.
        let node = Node { padding: UiRect::axes(px(28), px(20)), justify_content: JustifyContent::SpaceBetween, ..row(20.0) };
        p.spawn(panel(node, belly, 26.0)).with_children(|p| {
            for (n, side) in [(0, true), (24, false)] {
                let mut node = Node { position_type: PositionType::Absolute, left: px(26), right: px(26), ..row(0.0) };
                node.justify_content = JustifyContent::SpaceBetween;
                *(if side { &mut node.top } else { &mut node.bottom }) = px(5);
                p.spawn(node).with_children(|p| (0..24).for_each(|b| bulb(p, n + b)));
            }
            p.spawn(column(0.0)).with_children(|p| {
                p.spawn(f.label(m.name, 62.0, trim));
                p.spawn(f.text(m.motto, 23.0, 0xffffff));
            });
            p.spawn(row(20.0)).with_children(|p| {
                for (title, n) in [("Vous avez", v.me.purse), ("Cagnotte", state.fixtures.pot)] {
                    p.spawn(Node { align_items: AlignItems::Center, ..column(0.0) }).with_children(|p| {
                        p.spawn(f.big(title, 24.0, trim));
                        p.spawn(panel(Node { padding: UiRect::axes(px(18), px(0)), ..row(6.0) }, 0x14061c, 16.0)).with_children(|p| {
                            p.spawn(f.big(&n.to_string(), 56.0, GOLD));
                            p.spawn(f.thing("bigButton", 62.0, None));
                        });
                    });
                }
            });
        });
        p.spawn(Node { align_items: AlignItems::Stretch, ..row(22.0) }).with_children(|p| {
            window(p, v, k, spin, trim);
            lever(p, trim);
            pays(p, v, m);
        });
        // Ce qu'elle raconte, puis ce que l'on y met.
        let node = Node { height: px(58), justify_content: JustifyContent::Center, ..row(0.0) };
        p.spawn(panel(node, belly, 18.0)).with_children(|p| {
            p.spawn((f.big("", 32.0, 0xffffff), Says(k)));
        });
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, min_height: px(100), ..row(20.0) }).with_children(|p| {
            if v.all.is_empty() {
                p.spawn(Node { max_width: px(820), ..default() }).with_children(|p| broke(p, f, 0xffffff));
            } else {
                stakes(p, v, 10);
            }
            p.spawn(row(18.0)).with_children(|p| {
                plate(p, f, 90, Face(PAPER, 0xffe39a), Do::Leave, ("Partir", 25.0), Cap::Fixed("Échap", GamepadButton::East));
                plate(p, f, 0, Face(GOLD, 0xffdc6e), Do::Pull, ("Tirer le levier", 36.0), Cap::Fixed("Espace", GamepadButton::North));
            });
        });
        // Quand ça tombe, ça tombe.
        for c in 0..26 {
            let node = Node {
                position_type: PositionType::Absolute,
                left: percent(2.0 + hash(c as i32, 3, 5) * 90.0),
                top: px(-200),
                ..default()
            };
            p.spawn((node, Visibility::Hidden, Moving::Coin(c), GlobalZIndex(6), Pickable::IGNORE)).with_children(|p| {
                p.spawn(f.thing("bigButton", 64.0 + hash(c as i32, 9, 5) * 50.0, None));
            });
        }
    });
}

fn bulb(p: &mut ChildSpawnerCommands, k: usize) {
    let node = Node { width: px(12), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() };
    p.spawn((node, BackgroundColor(hex(FLASHY[k % 5])), Lit::Bulb(k), Pickable::IGNORE));
}

/// Les trois rouleaux derrière leur vitre.
fn window(p: &mut ChildSpawnerCommands, v: &View, k: usize, spin: Option<&Spin>, trim: u32) {
    let node = Node { padding: px(14).all(), flex_shrink: 0.0, ..row(12.0) };
    p.spawn((panel(node, 0x14061c, 28.0), Outline::new(px(5), px(0), hex(trim)))).with_children(|p| {
        for reel in 0..3 {
            let all = strip(&MACHINES[k], spin, v.stand.rest(k), reel);
            let node = Node {
                width: px(DRUM),
                height: px(TILE * 3.0),
                border_radius: BorderRadius::all(px(14)),
                overflow: Overflow::clip(),
                ..default()
            };
            p.spawn((node, BackgroundColor(hex(0xfffaf0)), Pickable::IGNORE)).with_children(|p| {
                let node = Node { position_type: PositionType::Absolute, width: percent(100), ..column(0.0) };
                p.spawn((node, Moving::Strip(reel, all.len()), Pickable::IGNORE)).with_children(|p| {
                    for s in &all {
                        let node = Node {
                            height: px(TILE),
                            flex_shrink: 0.0,
                            justify_content: JustifyContent::Center,
                            border: UiRect::bottom(px(3)),
                            ..row(0.0)
                        };
                        p.spawn((node, BorderColor::all(hex(0xeadfc8)), Pickable::IGNORE)).with_children(|p| {
                            p.spawn(v.f.thing(symbol(*s), 186.0, None));
                        });
                    }
                });
                // Le rouleau est rond : ses bords se perdent dans l'ombre.
                let dark = |a: f32| ColorStop::auto(hex(0x14061c).with_alpha(a));
                p.spawn((
                    Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
                    BackgroundGradient::from(LinearGradient::to_bottom(vec![dark(0.72), dark(0.0), dark(0.0), dark(0.72)])),
                    Pickable::IGNORE,
                ));
            });
        }
        // La ligne qui compte.
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(6),
            right: px(6),
            top: px(14.0 + TILE),
            height: px(TILE),
            border: px(6).all(),
            border_radius: BorderRadius::all(px(18)),
            ..default()
        };
        p.spawn((node, BorderColor::all(hex(RED)), Lit::Ray, Pickable::IGNORE));
    });
}

fn lever(p: &mut ChildSpawnerCommands, trim: u32) {
    let at = |x: f32, y: f32, w: f32, h: f32| Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        border: px(4).all(),
        border_radius: BorderRadius::all(px(w.min(h) / 2.0)),
        ..default()
    };
    p.spawn(Node { width: px(76), flex_shrink: 0.0, ..default() }).with_children(|p| {
        let mut part = |node: Node, color: u32| {
            p.spawn((node, BackgroundColor(hex(color)), BorderColor::all(hex(PLUM)), Pickable::IGNORE));
        };
        part(at(24.0, 60.0, 28.0, 380.0), 0x14061c);
        part(at(8.0, 210.0, 60.0, 76.0), trim);
        p.spawn((at(6.0, 36.0, 64.0, 64.0), BackgroundColor(hex(RED)), BorderColor::all(hex(PLUM)), Moving::Ball, Pickable::IGNORE));
    });
}

/// Ce qu'elle paie, et combien de fois : tout est écrit.
fn pays(p: &mut ChildSpawnerCommands, v: &View, m: &Machine) {
    let f = v.f;
    let stake = staked(v.party, v.me, v.stand.wager).unwrap_or(Stake::Buttons(m.cost));
    let node = Node { flex_grow: 1.0, flex_basis: px(0), padding: UiRect::axes(px(16), px(12)), ..column(4.0) };
    p.spawn(panel(node, PAPER, 26.0)).with_children(|p| {
        p.spawn(f.label("Ce qu'elle paie", 28.0, RED));
        for (n, l) in m.pays.iter().enumerate() {
            let node =
                Node { padding: UiRect::axes(px(8), px(1)), border_radius: BorderRadius::all(px(12)), min_height: px(46), ..row(10.0) };
            p.spawn((node, BackgroundColor(Color::NONE), Lit::Line(n), Pickable::IGNORE)).with_children(|p| {
                p.spawn(Node { width: px(168), flex_shrink: 0.0, ..row(0.0) }).with_children(|p| {
                    for _ in 0..l.count {
                        p.spawn(f.thing(symbol(l.symbol), 56.0, None));
                    }
                });
                let text = if l.pays == 0 { jackpot(m) } else { gain(stake, l.pays) };
                let size = if text.chars().count() > 26 { 17.0 } else { 23.0 };
                p.spawn(Node { flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|p| {
                    p.spawn(f.label(&text, size, PLUM));
                });
                p.spawn(f.text(&format!("1 fois sur {:.0}", m.odds(n)), 18.0, 0x7a5c80));
            });
        }
        let least = if m.cost > 1 { format!(" Un objet s'y mise s'il en vaut au moins {}.", m.cost) } else { String::new() };
        let text = format!("Sur 100 boutons joués, elle en rend {:.0} en moyenne, plus le lot de la cagnotte.{least}", m.returns() * 100.0);
        p.spawn(Node { margin: UiRect::top(px(4)), ..default() }).with_children(|p| {
            p.spawn(f.text(&text, 18.0, 0x7a5c80));
        });
    });
}

// ------------------------------------------------------------ ce qui bouge

/// La machine à l'écran, son dernier coup, et depuis quand.
fn shown<'a>(says: &Query<&Says>, stand: &'a Stand, now: f32) -> Option<(usize, Option<(&'a Spin, f32)>)> {
    let k = says.iter().next()?.0;
    Some((k, stand.spins[k].as_ref().map(|s| (s, now - s.since))))
}

fn turn(time: Res<Time>, stand: Res<Stand>, says: Query<&Says>, mut all: Query<(&Moving, &mut Node, &mut Visibility)>) {
    let Some((_, spin)) = shown(&says, &stand, time.elapsed_secs()) else { return };
    let t = spin.map_or(99.0, |s| s.1);
    let won = spin.is_some_and(|s| s.0.line.is_some());
    for (what, mut node, mut seen) in &mut all {
        let top = match *what {
            Moving::Strip(reel, tiles) => -TILE * if spin.is_some() { left(t, reel, tiles) } else { 0.0 },
            // On le tire, il remonte tout seul.
            Moving::Ball => 36.0 + 330.0 * (((t / 0.75).clamp(0.0, 1.0)).powf(0.6) * std::f32::consts::PI).sin().max(0.0),
            Moving::Coin(c) => {
                let u = t - SPIN - hash(c as i32, 1, 5) * 0.9;
                let on = won && (0.0..1.6).contains(&u);
                seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
                -140.0 + if on { 260.0 * u + 480.0 * u * u } else { 0.0 }
            }
        };
        if node.top != px(top) {
            node.top = px(top);
        }
    }
}

fn light(
    time: Res<Time>,
    stand: Res<Stand>,
    says: Query<&Says>,
    mut all: Query<(&Lit, Option<&mut BackgroundColor>, Option<&mut BorderColor>), Without<Moving>>,
) {
    let now = time.elapsed_secs();
    let Some((k, spin)) = shown(&says, &stand, now) else { return };
    let line = spin.filter(|s| s.1 > SPIN).and_then(|s| s.0.line);
    let turning = spin.is_some_and(|s| s.1 < SPIN);
    let sulks = stand.tilt[k] > now;
    // Les ampoules courent, plus vite quand ça tourne, et clignotent toutes quand ça gagne.
    let party = line.is_some() && spin.is_some_and(|s| s.1 < SPIN + 4.0);
    let beat = (now * if turning { 14.0 } else { 5.0 }) as usize;
    let blink = (now * 7.0) as usize % 2 == 0;
    for (what, face, edge) in &mut all {
        match *what {
            Lit::Bulb(b) => {
                let on = !sulks && if party { blink } else { (b + beat).is_multiple_of(3) };
                let c = if on { hex(FLASHY[b % 5]) } else { hex(FLASHY[b % 5]).mix(&hex(0x14061c), 0.72) };
                if let Some(mut f) = face.filter(|f| f.0 != c) {
                    f.0 = c;
                }
            }
            Lit::Line(n) => {
                let c = if line == Some(n) && (blink || !party) { hex(GOLD) } else { Color::NONE };
                if let Some(mut f) = face.filter(|f| f.0 != c) {
                    f.0 = c;
                }
            }
            Lit::Ray => {
                let c = BorderColor::all(hex(if line.is_some() && (blink || !party) { GOLD } else { RED }));
                if let Some(mut e) = edge {
                    e.set_if_neq(c);
                }
            }
        }
    }
}

fn speak(time: Res<Time>, (party, stand): (Res<Party>, Res<Stand>), says: Query<&Says>, mut texts: Query<(&Says, &mut Text)>) {
    let now = time.elapsed_secs();
    let Some((k, spin)) = shown(&says, &stand, now) else { return };
    let text = if stand.tilt[k] > now {
        "Elle boude. Fallait pas cogner !".into()
    } else {
        spin.map_or("Une mise, un coup de levier, et l'on croise les doigts.".into(), |(s, t)| result(&MACHINES[k], s, t, &party))
    };
    for (_, mut t) in &mut texts {
        if t.0 != text {
            t.0.clone_from(&text);
        }
    }
}

fn result(m: &Machine, s: &Spin, t: f32, party: &Party) -> String {
    let mine = s.player == party.me;
    let who = party.name(s.player);
    if t < SPIN {
        return if mine { "Ça tourne…".into() } else { format!("{who} joue…") };
    }
    let Some(line) = s.line.map(|l| &m.pays[l]) else {
        return if mine { "Rien, cette fois.".into() } else { format!("{who} n'a rien gagné.") };
    };
    let many = if line.count == 3 { "Trois" } else { "Deux" };
    let text = if line.pays == 0 { format!("JACKPOT ! {}", jackpot(m)) } else { gain(s.stake, line.pays) };
    let to = if mine { String::new() } else { format!(" pour {who}") };
    format!("{many} {} : {text}{to} !", line.symbol.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les rouleaux s'arrêtent sur ce que l'hôte a tiré, en partant de ce qu'on voyait.
    #[test]
    fn reels_stop_on_what_was_drawn() {
        let m = &MACHINES[1];
        let was = [Symbol::Tape, Symbol::Robot, Symbol::Button];
        let stops = [Symbol::Cube, Symbol::Rocket, Symbol::Tape];
        let spin = Spin { player: 0, stops, was, line: None, stake: Stake::Buttons(2), since: 0.0, nth: 4 };
        for reel in 0..3 {
            let all = strip(m, Some(&spin), was, reel);
            let seen = |t: f32| all[(left(t, reel, all.len()) + 1.0).round() as usize];
            assert_eq!((seen(0.0), seen(HALTS[reel]), seen(SPIN)), (was[reel], stops[reel], stops[reel]));
            assert!(all.iter().all(|s| m.reel.iter().any(|r| r.0 == *s)));
        }
    }
}
