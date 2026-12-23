//! Le tapis de la roulette, en grand : on vise une case, on y pose sa mise. La table et sa bille restent visibles à gauche.

use bevy::prelude::*;
use game::casino::{Bet, call, red};
use game::{On, Phase, PlayerId, Stage, Stake, Wheel};

use super::{Do, Stand, View, broke, count, gain, heading, plate, stakes};
use crate::controls::Cap;
use crate::eye::Eye;
use crate::hud::{Hud, Regions, Slot, decide, paint, panel, shown};
use crate::look::Land;
use crate::menu::{Menu, Page};
use crate::pages::Sheet;
use crate::party::Party;
use crate::ui::{Face, Fonts, GOLD, Motion, PAPER, PLUM, Pick, RED, button, column, hex, plank, row};

const GREEN: u32 = 0x1f7a4d;
const SCARLET: u32 = 0xc8262f;
const BLACK: u32 = 0x26222c;
const CREAM: u32 = 0xf7ecd0;

/// Une case et l'écart jusqu'à la suivante ; tout le tapis se déduit de là.
const CELL: f32 = 76.0;
const STEP: f32 = 82.0;
const FELT: Vec2 = vec2(STEP * 13.0 - 6.0, STEP * 3.0 + 62.0 * 2.0 + 6.0);
/// Le panneau, posé contre le bord droit, et où le tapis y commence.
const WIDE: f32 = FELT.x + 60.0;
const TALL: f32 = 806.0;
const EDGE: f32 = 26.0;
const TOP: f32 = 150.0;

const EVENS: [On; 6] = [On::Low, On::Even, On::Red, On::Black, On::Odd, On::High];

/// Le coin et la taille de cette case, sur le tapis.
fn cell(on: On) -> (Vec2, Vec2) {
    let low = STEP * 3.0;
    match on {
        On::Number(0) => (Vec2::ZERO, vec2(CELL, low - 6.0)),
        On::Number(n) => (vec2(STEP * (1 + (n - 1) / 3) as f32, STEP * (2 - (n - 1) % 3) as f32), Vec2::splat(CELL)),
        On::Dozen(k) => (vec2(STEP * (1 + 4 * k) as f32, low), vec2(STEP * 4.0 - 6.0, 62.0)),
        _ => {
            let k = EVENS.iter().position(|e| *e == on).unwrap_or(0);
            (vec2(STEP * (1 + 2 * k) as f32, low + 68.0), vec2(STEP * 2.0 - 6.0, 62.0))
        }
    }
}

/// Toutes les cases, dans l'ordre de leurs boutons.
fn cells() -> impl Iterator<Item = On> {
    (0..37).map(On::Number).chain((0..3).map(On::Dozen)).chain(EVENS)
}

/// Le numéro du bouton de cette case.
pub fn order(on: On) -> usize {
    cells().position(|c| c == on).unwrap_or(0)
}

/// La bille roule, ou vient de tomber : on ne mise plus, on regarde.
fn watching(party: &Party) -> bool {
    match party.state.as_ref().map(|s| s.fixtures.wheel.phase) {
        Some(Phase::Rolling { .. }) => true,
        Some(Phase::Done { since, .. }) => party.since(since) < Wheel::GLOAT,
        _ => false,
    }
}

/// Ce dont dépend la page, en plus des mains ; rien pendant que la bille roule.
pub fn told(v: &View) -> Option<String> {
    let w = &v.party.state.as_ref()?.fixtures.wheel;
    (!watching(v.party)).then(|| format!("{:?}{}{}", w.past, w.ready >> v.me.id & 1, w.bets.iter().any(|b| b.by == v.me.id)))
}

/// Un texte refait sans toucher au reste : le temps qui reste, et ce que rapporte la case visée.
#[derive(Component, Clone, Copy)]
enum Word {
    Clock,
    Info,
}

pub fn plug(app: &mut App) {
    app.add_systems(Update, (chips, band, speak, lean).after(super::sheets).after(decide));
}

fn tint(n: u8) -> u32 {
    match n {
        0 => 0x2fa36f,
        _ if red(n) => SCARLET,
        _ => BLACK,
    }
}

/// Où se pose le panneau, ou ce qui doit le recouvrir exactement.
fn place() -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: px(EDGE),
        top: percent(50),
        margin: UiRect::top(px(-TALL / 2.0)),
        width: px(WIDE),
        height: px(TALL),
        ..default()
    }
}

pub fn table(p: &mut ChildSpawnerCommands, v: &View) {
    let f = v.f;
    let Some(state) = v.party.state.as_ref() else { return };
    let wheel = &state.fixtures.wheel;
    let mine = wheel.bets.iter().any(|b| b.by == v.me.id);
    let node = Node { padding: px(24).all(), flex_direction: FlexDirection::Column, ..place() };
    p.spawn(plank(node, PAPER, 34.0)).with_children(|p| {
        p.spawn(Node { height: px(TOP - 30.0), ..column(6.0) }).with_children(|p| {
            heading(p, f, "La roulette", RED, v.me.purse);
            // Les derniers sortis, et quand part la bille.
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(12.0) }).with_children(|p| {
                p.spawn(row(5.0)).with_children(|p| {
                    p.spawn(f.text(if wheel.past.is_empty() { "Aucun numéro sorti aujourd'hui" } else { "Déjà sortis" }, 21.0, 0x7a5c80));
                    for n in &wheel.past {
                        let node = Node { width: px(38), height: px(32), justify_content: JustifyContent::Center, ..row(0.0) };
                        let round = Node { border_radius: BorderRadius::all(px(9)), ..node };
                        p.spawn((round, BackgroundColor(hex(tint(*n))), Pickable::IGNORE)).with_children(|p| {
                            p.spawn(f.big(&n.to_string(), 20.0, 0xffffff));
                        });
                    }
                });
                p.spawn((f.label("", 25.0, PLUM), Word::Clock));
            });
        });
        // Le tapis.
        let node = Node { width: px(FELT.x), height: px(FELT.y), flex_shrink: 0.0, ..default() };
        p.spawn(node).with_children(|p| {
            let sheet = Node {
                position_type: PositionType::Absolute,
                left: px(-12),
                top: px(-12),
                width: px(FELT.x + 24.0),
                height: px(FELT.y + 24.0),
                border_radius: BorderRadius::all(px(22)),
                ..default()
            };
            p.spawn((sheet, BackgroundColor(hex(GREEN)), Pickable::IGNORE));
            for (k, on) in cells().enumerate() {
                let (at, size) = cell(on);
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                };
                let (color, text) = match on {
                    On::Number(n) => (tint(n), n.to_string()),
                    On::Dozen(k) => (GREEN, format!("{} à {}", k * 12 + 1, k * 12 + 12)),
                    On::Low => (GREEN, "1 à 18".into()),
                    On::High => (GREEN, "19 à 36".into()),
                    On::Red => (SCARLET, "Rouge".into()),
                    On::Black => (BLACK, "Noir".into()),
                    On::Even => (GREEN, "Pair".into()),
                    On::Odd => (GREEN, "Impair".into()),
                };
                // Assez clair pour se voir visé, assez sombre pour que le chiffre reste blanc.
                let lit = hex(color).mix(&hex(GOLD), 0.55).to_srgba().to_u8_array();
                let lit = u32::from_be_bytes([0, lit[0], lit[1], lit[2]]);
                p.spawn(button(node, Face(color, lit), 12.0, k, Motion::settled(0.0), Do::Put(on)))
                    .insert((BorderColor::all(hex(CREAM)), BoxShadow::default()))
                    .entry::<Node>()
                    .and_modify(|mut n| n.border = px(3).all());
                let label = Node { justify_content: JustifyContent::Center, ..row(0.0) };
                let over = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(size.x),
                    height: px(size.y),
                    ..label
                };
                p.spawn((over, Pickable::IGNORE)).with_children(|p| {
                    p.spawn(f.big(&text, if matches!(on, On::Number(_)) { 34.0 } else { 27.0 }, 0xffffff));
                });
            }
        });
        // Ce que rapporte la case visée.
        let node = Node { height: px(76), justify_content: JustifyContent::Center, margin: UiRect::top(px(20)), ..column(0.0) };
        p.spawn(node).with_children(|p| {
            p.spawn((f.text("", 24.0, PLUM), Word::Info));
        });
        p.spawn(Node { height: px(92), ..row(14.0) }).with_children(|p| {
            if v.all.is_empty() {
                broke(p, f, 0x7a5c80);
            } else {
                stakes(p, v, 50);
            }
        });
        p.spawn(Node { margin: UiRect::top(px(14)), justify_content: JustifyContent::SpaceBetween, ..row(16.0) }).with_children(|p| {
            let plain = Face(0xffffff, 0xffe39a);
            plate(p, f, 72, plain, Do::Leave, ("Se lever", 25.0), Cap::Fixed("Échap", GamepadButton::East));
            if mine {
                p.spawn(row(16.0)).with_children(|p| {
                    plate(p, f, 70, plain, Do::Unbet, ("Tout reprendre", 25.0), Cap::Fixed("Retour arr.", GamepadButton::West));
                    let ready = wheel.ready >> v.me.id & 1 == 1;
                    let text = if ready { "On attend les autres…" } else { "Lancez la bille !" };
                    plate(p, f, 71, Face(GOLD, 0xffdc6e), Do::Roll, (text, 27.0), Cap::Fixed("Espace", GamepadButton::North));
                });
            }
        });
    });
}

/// Les mises de tout le monde, posées sur le tapis. À part : ainsi, rien d'autre ne bouge quand un voisin mise.
fn chips(mut commands: Commands, (party, menu, fonts, hud): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Hud>), mut regions: ResMut<Regions>) {
    let on = hud.sheet == Some(Sheet::Table) && shown(&menu, &party) && !watching(&party);
    let state = party.state.as_ref().filter(|s| on && !s.fixtures.wheel.bets.is_empty());
    // Une bille déjà tombée : ces mises-là sont jouées.
    let bets = state.map(|s| &s.fixtures.wheel).filter(|w| matches!(w.phase, Phase::Open { .. })).map(|w| &w.bets);
    regions.keep(&mut commands, Slot::Chips, bets.map(|b| format!("{b:?}")), |commands, _| {
        commands
            .spawn((place(), GlobalZIndex(6), Pickable::IGNORE))
            .with_children(|p| {
                for (k, b) in bets.into_iter().flatten().enumerate() {
                    let before = bets.into_iter().flatten().take(k).filter(|o| o.on == b.on).count();
                    let (at, size) = cell(b.on);
                    // Au coin de la case, décalées les unes des autres : le chiffre reste lisible.
                    let low = if at.y + size.y > FELT.y - 12.0 { 13.0 } else { 21.0 };
                    let c = at + vec2(26.0 + before as f32 * 16.0 % size.x.max(1.0), TOP + size.y - low);
                    let color = party.state.as_ref().and_then(|s| s.player(b.by)).map_or(GOLD, paint);
                    chip(p, &fonts, b.stake, color, c);
                }
            })
            .id()
    });
}

/// Un jeton de la couleur de son joueur, ou l'objet misé.
fn chip(p: &mut ChildSpawnerCommands, f: &Fonts, stake: Stake, color: u32, at: Vec2) {
    let side = if matches!(stake, Stake::Buttons(_)) { 40.0 } else { 54.0 };
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(at.x + 24.0 - side / 2.0),
        top: px(at.y - side / 2.0),
        width: px(side),
        height: px(side),
        border: px(4).all(),
        border_radius: BorderRadius::all(px(side / 2.0)),
        justify_content: JustifyContent::Center,
        ..row(0.0)
    };
    let shadow = BoxShadow::new(Color::BLACK.with_alpha(0.45), px(0), px(4), px(0), px(3));
    p.spawn((node, BackgroundColor(hex(color)), BorderColor::all(hex(CREAM)), shadow, Pickable::IGNORE)).with_children(|p| match stake {
        Stake::Buttons(n) => {
            p.spawn(f.big(&n.to_string(), 23.0, 0xffffff));
        }
        Stake::Thing(m) => {
            p.spawn(f.thing(m.look().0, 52.0, None));
        }
    });
}

/// Pendant que la bille roule : ses mises, puis le numéro et ce qu'il rapporte.
fn band(mut commands: Commands, (party, menu, fonts, hud): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Hud>), mut regions: ResMut<Regions>) {
    let on = hud.sheet == Some(Sheet::Table) && shown(&menu, &party) && watching(&party);
    let wheel = party.state.as_ref().filter(|_| on).map(|s| &s.fixtures.wheel);
    regions.keep(&mut commands, Slot::Call, wheel.map(|w| format!("{:?}{:?}", w.phase, w.bets)), |commands, fresh| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(40),
            justify_content: JustifyContent::Center,
            ..row(0.0)
        };
        commands
            .spawn((node, GlobalZIndex(6), Pickable::IGNORE))
            .with_children(|p| {
                let Some(w) = wheel else { return };
                let out = if let Phase::Done { n, .. } = w.phase { Some(n) } else { None };
                let (title, sub) = verdict(w, party.me, out);
                let node = Node { padding: UiRect::axes(px(30), px(16)), max_width: px(1400), ..row(24.0) };
                let from = if fresh || out.is_some() { Motion::new(0, vec2(0.0, 220.0), 0.0) } else { Motion::settled(0.0) };
                p.spawn((panel(node, PAPER, 30.0), from, UiTransform::IDENTITY)).with_children(|p| {
                    if let Some(n) = out {
                        let node = Node { width: px(128), height: px(112), justify_content: JustifyContent::Center, ..row(0.0) };
                        p.spawn(panel(node, tint(n), 22.0)).with_children(|p| {
                            p.spawn(fonts.big(&n.to_string(), 78.0, 0xffffff));
                        });
                    }
                    p.spawn(column(2.0)).with_children(|p| {
                        p.spawn(fonts.label(&title, 40.0, if sub.0 { RED } else { PLUM }));
                        p.spawn(fonts.text(&sub.1, 25.0, PLUM));
                    });
                });
            })
            .id()
    });
}

/// Ce qu'on annonce à celui qui regarde : un titre, puis s'il a gagné, et quoi.
fn verdict(w: &Wheel, me: PlayerId, out: Option<u8>) -> (String, (bool, String)) {
    let mine: Vec<&Bet> = w.bets.iter().filter(|b| b.by == me).collect();
    let list = |all: &[&Bet]| all.iter().map(|b| b.on.name()).collect::<Vec<_>>().join(", ");
    let Some(n) = out else {
        let sub =
            if mine.is_empty() { "On regarde la bille des autres.".into() } else { format!("Vous avez misé sur : {}.", list(&mine)) };
        return ("Rien ne va plus !".into(), (false, sub));
    };
    let won: Vec<&&Bet> = mine.iter().filter(|b| b.on.wins(n)).collect();
    // Les boutons s'additionnent, les objets se nomment.
    let coins: u16 = won.iter().map(|b| if let Stake::Buttons(k) = b.stake { b.on.pays() * u16::from(k) } else { 0 }).sum();
    let things = won.iter().filter(|b| matches!(b.stake, Stake::Thing(_))).map(|b| gain(b.stake, b.on.pays()));
    let all: Vec<String> = (coins > 0).then(|| super::buttons(coins)).into_iter().chain(things).collect();
    let sub = match (mine.is_empty(), all.is_empty()) {
        (true, _) => (false, "Vous n'aviez rien misé sur ce coup.".into()),
        (_, true) => (false, format!("Perdu : {}. La maison garde tout.", count(mine.len(), "mise"))),
        _ => (true, format!("Gagné ! La maison vous rend {}.", all.join(", puis "))),
    };
    (call(n), sub)
}

/// Le temps qui reste, et ce que rapporte la case visée.
fn speak(party: Res<Party>, pick: Res<Pick>, stand: Res<Stand>, mut words: Query<(&Word, &mut Text, &mut TextColor)>) {
    if words.is_empty() {
        return;
    }
    let (Some(state), Some(me)) = (party.state.as_ref(), party.me()) else { return };
    let w = &state.fixtures.wheel;
    let stake = super::staked(&party, me, stand.wager);
    for (word, mut text, mut color) in &mut words {
        let (say, ink) = match word {
            Word::Clock => match w.phase {
                Phase::Open { until } => {
                    let left = (-party.since(until)).ceil().max(0.0);
                    (format!("La bille part dans {left} s"), if left <= 5.0 { RED } else { PLUM })
                }
                _ => ("Faites vos jeux !".into(), PLUM),
            },
            Word::Info => {
                let mut say = match (cells().nth(pick.0), stake) {
                    (Some(on), Some(stake)) => {
                        let many = (0..37).filter(|n| on.wins(*n)).count();
                        let chance = if many == 1 { "une chance".into() } else { format!("{many} chances") };
                        format!("{} : {chance} sur 37. Si ça tombe, la maison rend {}.", on.name(), gain(stake, on.pays()))
                    }
                    _ => "Choisissez votre mise en bas, puis la case où la poser. Le zéro ne fait gagner que lui-même.".into(),
                };
                let mine = w.bets.iter().filter(|b| b.by == me.id).count();
                if mine > 0 && matches!(w.phase, Phase::Open { .. }) {
                    say = format!("{say} {} en jeu.", count(mine, "mise"));
                }
                (say, PLUM)
            }
        };
        if text.0 != say {
            text.0 = say;
        }
        if color.0 != hex(ink) {
            color.0 = hex(ink);
        }
    }
}

/// L'œil se penche sur la table tant qu'on y joue : le cylindre à gauche du tapis, puis en grand quand la bille roule.
fn lean(
    (party, hud, menu, land): (Res<Party>, Res<Hud>, Res<Menu>, Res<Land>),
    mut eye: ResMut<Eye>,
    window: Query<&Window>,
    mut was: Local<u8>,
) {
    let on = hud.sheet == Some(Sheet::Table) && shown(&menu, &party);
    let now = if !on { 0 } else { 1 + watching(&party) as u8 };
    let old = std::mem::replace(&mut *was, now);
    if old == now {
        return;
    }
    let bowl = land.0.spot("cylindre");
    match now {
        // Ailleurs que dans la journée, quelqu'un d'autre tient la caméra.
        0 if menu.page == Page::Play && !matches!(party.stage(), Some(Stage::Ceremony(_))) => {
            eye.glide(0.6);
            eye.fixed = None;
        }
        0 => {}
        1 => {
            eye.glide(if old == 0 { 0.8 } else { 1.0 });
            // Le milieu de ce que le panneau laisse voir.
            let wide = window.single().map_or(1.78, |w| w.width() / w.height()) * 1080.0;
            let free = (wide - WIDE - EDGE) / 2.0;
            let from = vec3(0.0, 2.05, 1.75);
            let side = (1.0 - free / (wide / 2.0)) * (wide / 1080.0) * from.length() * (eye.fov / 2.0).to_radians().tan();
            eye.fixed = Some((bowl.local(side, from.y, from.z), bowl.local(side, 0.0, 0.0)));
        }
        _ => {
            eye.glide(0.9);
            eye.fixed = Some((bowl.local(0.0, 1.95, 1.05), bowl.local(0.0, 0.0, 0.16)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aucune case n'en recouvre une autre, et toutes tiennent sur le tapis.
    #[test]
    fn cells_share_the_felt() {
        let all: Vec<_> = cells().map(cell).collect();
        assert_eq!(all.len(), 46);
        for (k, (a, s)) in all.iter().enumerate() {
            assert!(a.x + s.x <= FELT.x && a.y + s.y <= FELT.y, "{k}");
            assert!(all[..k].iter().all(|(b, t)| a.x >= b.x + t.x || b.x >= a.x + s.x || a.y >= b.y + t.y || b.y >= a.y + s.y), "{k}");
        }
    }

    #[test]
    fn verdicts_add_up() {
        let bet = |by, on, n| Bet { by, on, stake: Stake::Buttons(n) };
        let w = Wheel { bets: vec![bet(0, On::Red, 5), bet(0, On::Number(3), 1), bet(1, On::Black, 2)], ..default() };
        let say = |me, n| verdict(&w, me, Some(n)).1;
        assert_eq!(say(0, 3), (true, "Gagné ! La maison vous rend 46 boutons.".into()));
        assert_eq!(say(0, 2), (false, "Perdu : 2 mises. La maison garde tout.".into()));
        assert!(say(1, 2).0 && !say(2, 2).0);
    }
}
