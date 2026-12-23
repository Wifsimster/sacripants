//! Le Bouton d'Or vu d'ici : la besace, le tapis, les machines, la vitrine, et la salle qui vit autour.
//!
//! L'hôte tire les numéros et tient les comptes. Ici, on demande, et l'on montre ce qu'il a décidé.

mod bag;
mod felt;
mod hall;
mod slots;

pub use hall::Shining;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game::casino::SPIN;
use game::{Act, Event, Hat, MACHINES, Machine, Make, On, Phase, PlayerId, PlayerInfo, Stake, Symbol, Tier, Wager, What};

use crate::caps::cap;
use crate::controls::{Cap, Controls};
use crate::hud::{Hud, Regions, Slot, decide, panel, shown};
use crate::look::Land;
use crate::menu::Menu;
use crate::pages::Sheet;
use crate::party::{Heard, Party};
use crate::settings::Settings;
use crate::sound::{Noise, Play};
use crate::stroll::Hero;
use crate::ui::{DEEP, Face, Fonts, GOLD, Motion, PAPER, PLUM, Pick, RED, button, column, hex, plural, row};

/// La couleur d'une rareté, la même que sur la vitrine.
pub fn glint(tier: Tier) -> u32 {
    match tier {
        Tier::Common => 0x8b939b,
        Tier::Nice => 0x4f9a48,
        Tier::Rare => 0x3f8fd0,
        Tier::Fabulous => 0x8a4fa8,
        Tier::Legend => GOLD,
    }
}

/// Le portrait d'un lot, pour `Fonts::thing`.
pub fn picture(what: What) -> String {
    match what {
        What::Hat(h) => h.model().into(),
        What::Outfit(n) => format!("tenue{n}"),
        What::Item(i) => i.look().0.into(),
    }
}

/// Le portrait d'un symbole.
fn symbol(s: Symbol) -> &'static str {
    match s {
        Symbol::Tomato => "tomato",
        Symbol::Hen => "chicken0",
        Symbol::Sheep => "sheep",
        Symbol::Hat => "topHat",
        Symbol::Button => "bigButton",
        Symbol::Boot => "oldBoot",
        Symbol::Sardine => "fish:sardine",
        Symbol::Crab => "fish:crabe",
        Symbol::Chest => "chest",
        Symbol::Tape => "tape",
        Symbol::Cube => "rubik",
        Symbol::Rocket => "rocket",
        Symbol::Robot => "robotFace",
    }
}

/// « 3 boutons »
fn buttons(n: u16) -> String {
    format!("{n} bouton{}", plural(n.into()))
}

/// Ce que rend une mise gagnante : `times` fois, la mise comprise. Un objet revient toujours, avec un lot ou des boutons.
fn gain(stake: Stake, times: u16) -> String {
    let more = match stake.wins(times) {
        (_, Some(tier)) => format!("un lot {}", tier.name().to_lowercase()),
        (coins, _) => buttons(coins),
    };
    match stake {
        Stake::Buttons(_) => more,
        Stake::Thing(m) if times <= 1 => m.name(),
        Stake::Thing(m) => format!("{} et {more}", m.name()),
    }
}

/// Ce que donne le gros lot d'une machine.
fn jackpot(m: &Machine) -> String {
    format!("Toute la cagnotte, et un lot {}", m.prize.name().to_lowercase())
}

/// Ce que fait un bouton de ces pages.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Do {
    /// Ressortir de la besace ce que montre cette case.
    Take(u8, Make),
    Stow,
    /// Ce que l'on s'apprête à miser, et sur quelle case du tapis.
    Choose(Wager),
    Put(On),
    Unbet,
    Roll,
    Pull,
    /// Une place de la vitrine et le lot qu'on y voit, puis un lot de la malle.
    Buy(u8, u8),
    Wear(u8),
    Leave,
}

/// Les rouleaux d'une machine, au dernier coup.
#[derive(Clone, PartialEq, Debug)]
struct Spin {
    player: PlayerId,
    stops: [Symbol; 3],
    /// Ce qu'ils montraient avant.
    was: [Symbol; 3],
    line: Option<usize>,
    stake: Stake,
    since: f32,
    /// Le combientième, pour savoir quand tout redessiner.
    nth: u32,
}

/// Quand chaque rouleau s'arrête, en secondes.
const HALTS: [f32; 3] = [SPIN * 0.54, SPIN * 0.76, SPIN * 0.98];

/// Où l'on en est, de ce côté-ci de l'écran.
#[derive(Resource)]
struct Stand {
    wager: Wager,
    spins: [Option<Spin>; 3],
    /// Jusqu'à quand chaque machine boude.
    tilt: [f32; 3],
    nth: u32,
}

impl Default for Stand {
    fn default() -> Self {
        Self { wager: Wager::Buttons(1), spins: [const { None }; 3], tilt: [0.0; 3], nth: 0 }
    }
}

impl Stand {
    /// Les symboles que montre cette machine, une fois arrêtée.
    fn rest(&self, k: usize) -> [Symbol; 3] {
        let r = &MACHINES[k].reel;
        self.spins[k].as_ref().map_or([r[1].0, r[4].0, r[0].0], |s| s.stops)
    }
}

pub struct CasinoPlugin;

impl Plugin for CasinoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stand>().add_observer(press).add_systems(Update, (listen, remember, keys, sheets, near).chain().after(decide));
        felt::plug(app);
        slots::plug(app);
        hall::plug(app);
    }
}

// ------------------------------------------------------------ ce qu'on apprend

fn listen(
    time: Res<Time>,
    (party, land): (Res<Party>, Res<Land>),
    mut stand: ResMut<Stand>,
    mut heard: MessageReader<Heard>,
    mut play: MessageWriter<Play>,
) {
    let now = time.elapsed_secs();
    if !party.on() && stand.nth > 0 {
        *stand = Stand::default();
    }
    for Heard(e) in heard.read() {
        match e {
            Event::Reels { player, k, stops, line, stake } if (*k as usize) < MACHINES.len() => {
                let (was, nth, at) = (stand.rest(*k as usize), stand.nth + 1, land.0.nth("machine", *k).at + Vec3::Y * 1.3);
                stand.nth = nth;
                let line = line.map(usize::from).filter(|l| *l < MACHINES[*k as usize].pays.len());
                stand.spins[*k as usize] = Some(Spin { player: *player, stops: *stops, was, line, stake: *stake, since: now, nth });
                play.write(Play::at(Noise::Lever, at));
                for halt in HALTS {
                    play.write(Play::at(Noise::Stop, at).after(halt));
                }
                if let Some(line) = line {
                    let pot = MACHINES[*k as usize].pays[line].pays == 0;
                    play.write(Play::at(Noise::Coins, at).after(SPIN));
                    if pot {
                        play.write(Play::at(Noise::First, at).after(SPIN));
                        play.write(Play::at(Noise::Cheer, at).after(SPIN + 0.6));
                    }
                }
            }
            Event::Tilt { k, .. } if (*k as usize) < MACHINES.len() => {
                stand.tilt[*k as usize] = now + 8.0;
                play.write(Play::at(Noise::PadBad, land.0.nth("machine", *k).at + Vec3::Y));
            }
            _ => {}
        }
    }
}

/// Ce que l'on savait de l'hôte et de soi à l'image d'avant.
#[derive(Clone, Copy, PartialEq)]
struct Known {
    greeted: u32,
    turn: u32,
    looks: (Option<Hat>, Option<u8>),
}

/// La malle voyage avec soi : l'hôte l'apprend à chaque accueil, même au retour d'une coupure. Dans l'autre sens, on retient
/// tout ce que l'état dit gagné, y compris pendant que l'on n'était pas là, et ce que l'on a mis.
fn remember(
    time: Res<Time>,
    party: Res<Party>,
    (mut set, mut hud): (ResMut<Settings>, ResMut<Hud>),
    (mut was, mut back): (Local<Option<Known>>, Local<f32>),
) {
    let Some(me) = party.me() else {
        *was = None;
        return;
    };
    let t = time.elapsed_secs();
    let now = Known { greeted: party.greeted, turn: party.turn, looks: (me.looks.hat, me.looks.suit) };
    let old = was.replace(now);
    if old == Some(now) {
        return;
    }
    if old.is_none_or(|o| o.greeted != now.greeted) {
        *back = t;
        party.act(Act::Trunk(set.trunk()));
    }
    let new = if me.trunk & !set.trunk() != 0 { set.keep(me.trunk) } else { vec![] };
    // Gagné en direct, on l'a vu passer ; gagné pendant une coupure, il faut le dire.
    if !new.is_empty() && t - *back < 2.0 {
        let names: Vec<_> = new.iter().map(|p| p.name).collect();
        hud.say(&format!("Gagné pendant votre absence : {}.", names.join(", ")), t);
    }
    let dressed = old.is_some_and(|o| o.looks != now.looks);
    if dressed {
        (set.looks.hat, set.looks.suit) = now.looks;
    }
    if dressed || !new.is_empty() {
        set.save();
    }
}

// ------------------------------------------------------------ les mains

/// Ce que l'on tient, si cela peut se miser.
fn held(party: &Party, me: &PlayerInfo) -> Option<Make> {
    let make = party.state.as_ref()?.prop(me.hold?)?.make();
    make.stows().then_some(make)
}

/// Tout ce que l'on peut poser ici, dans l'ordre des touches 1, 2, 3… Une machine recrache ce qui vaut moins que son prix.
fn wagers(party: &Party, me: &PlayerInfo, sheet: &Sheet) -> Vec<(Wager, Option<Make>)> {
    let chips = piles(sheet);
    let least = if let (Sheet::Slot(_), Some(n)) = (sheet, chips.first()) { u16::from(*n) } else { 0 };
    let coins = chips.into_iter().filter(|n| me.purse >= u16::from(*n)).map(|n| (Wager::Buttons(n), None));
    let bag = me.bag.iter().enumerate().map(|(k, m)| (Wager::Bag(k as u8, *m), *m));
    let things = bag.chain(held(party, me).map(|m| (Wager::Hand, m)));
    coins.chain(things.filter(|(_, m)| m.worth() >= least).map(|(w, m)| (w, Some(m)))).collect()
}

/// Ce que vaut la mise choisie, si on l'a toujours.
fn staked(party: &Party, me: &PlayerInfo, wager: Wager) -> Option<Stake> {
    match wager {
        Wager::Buttons(n) => (me.purse >= n.into()).then_some(Stake::Buttons(n)),
        Wager::Bag(k, m) => (me.bag.get(k as usize) == Some(&m)).then_some(Stake::Thing(m)),
        Wager::Hand => held(party, me).map(Stake::Thing),
    }
}

/// Les piles de boutons que l'on pose d'un geste, ici ou là.
fn piles(sheet: &Sheet) -> Vec<u8> {
    match sheet {
        Sheet::Slot(k) => vec![MACHINES[*k as usize % MACHINES.len()].cost],
        Sheet::Table => vec![1, 2, 5, 10],
        _ => vec![],
    }
}

fn perform(what: Do, party: &Party, hud: &mut Hud, stand: &mut Stand) {
    let first = |hud: &Hud| hud.sheet.as_ref().and_then(|s| piles(s).first().copied()).map_or(Wager::Buttons(1), Wager::Buttons);
    match what {
        Do::Take(k, make) => {
            party.act(Act::Unpack(k, make));
            hud.sheet = None;
        }
        Do::Stow => party.act(Act::Stow),
        Do::Choose(w) => stand.wager = w,
        Do::Put(on) => party.act(Act::Bet { on, wager: stand.wager }),
        Do::Unbet => party.act(Act::Unbet),
        Do::Roll => party.act(Act::Roll),
        Do::Pull => {
            if let Some(Sheet::Slot(k)) = hud.sheet {
                party.act(Act::Pull { k, wager: stand.wager });
            }
        }
        Do::Buy(k, prize) => party.act(Act::Shop { k, prize }),
        Do::Wear(k) => party.act(Act::PutOn(k)),
        Do::Leave => hud.sheet = None,
    }
    // Les cases se resserrent quand un objet part : la même ne contient déjà plus la même chose.
    if matches!(what, Do::Put(_) | Do::Pull) && !matches!(stand.wager, Wager::Buttons(_)) {
        stand.wager = first(hud);
    }
}

fn press(e: On_, all: Query<&Do>, party: Res<Party>, mut hud: ResMut<Hud>, mut stand: ResMut<Stand>) {
    if let Ok(what) = all.get(e.entity) {
        perform(*what, &party, &mut hud, &mut stand);
    }
}
/// `On` est déjà une case du tapis.
type On_<'w, 't> = bevy::prelude::On<'w, 't, Activate>;

/// Les raccourcis de chaque page, en plus des boutons que l'on vise.
fn keys(
    (controls, raw): (Res<Controls>, Res<ButtonInput<KeyCode>>),
    party: Res<Party>,
    (mut hud, mut stand, mut pick): (ResMut<Hud>, ResMut<Stand>, ResMut<Pick>),
    mut was: Local<u8>,
) {
    let page = hud.page();
    let fresh = std::mem::replace(&mut *was, page) != page;
    let (Some(sheet), Some(me)) = (hud.sheet.clone().filter(Sheet::casino), party.me()) else { return };
    let chips = piles(&sheet);
    if fresh {
        stand.wager = Wager::Buttons(chips.first().copied().unwrap_or(1));
        pick.0 = match sheet {
            Sheet::Table => felt::order(On::Red),
            _ => 0,
        };
        // La touche qui vient d'ouvrir la page n'y fait rien d'autre.
        return;
    }
    let all = wagers(&party, me, &sheet);
    if !all.iter().any(|w| w.0 == stand.wager) {
        stand.wager = all.first().map_or(Wager::Buttons(chips.first().copied().unwrap_or(1)), |w| w.0);
    }
    let tapped = |k: KeyCode, b: GamepadButton| raw.just_pressed(k) || controls.pad_hit(b);
    use GamepadButton::{LeftTrigger2, North, RightTrigger2, West};
    let what = match (&sheet, controls.number) {
        (Sheet::Bag, Some(k)) if (k as usize) < me.bag.len() => Do::Take(k, me.bag[k as usize]),
        (Sheet::Bag, _) if tapped(KeyCode::Space, North) => Do::Stow,
        (Sheet::Window, Some(k)) if k < 5 => Do::Buy(k, party.state.as_ref().map_or(u8::MAX, |s| s.fixtures.window[k as usize])),
        (Sheet::Table | Sheet::Slot(_), Some(k)) if (k as usize) < all.len() => Do::Choose(all[k as usize].0),
        (Sheet::Table, _) if tapped(KeyCode::Space, North) => Do::Roll,
        (Sheet::Table, _) if tapped(KeyCode::Backspace, West) => Do::Unbet,
        (Sheet::Slot(_), _) if tapped(KeyCode::Space, North) => Do::Pull,
        (Sheet::Table | Sheet::Slot(_), _) if !all.is_empty() => {
            let by = controls.pad_hit(RightTrigger2) as isize - controls.pad_hit(LeftTrigger2) as isize;
            if by == 0 {
                return;
            }
            let k = all.iter().position(|w| w.0 == stand.wager).unwrap_or(0) as isize + by;
            Do::Choose(all[k.rem_euclid(all.len() as isize) as usize].0)
        }
        _ => return,
    };
    perform(what, &party, &mut hud, &mut stand);
}

// ------------------------------------------------------------ les pages

/// Ce dont une page a besoin pour se dessiner.
struct View<'a> {
    f: &'a Fonts,
    party: &'a Party,
    me: &'a PlayerInfo,
    stand: &'a Stand,
    /// Ce que l'on peut miser ici, et ce que l'on tient.
    all: Vec<(Wager, Option<Make>)>,
    held: Option<Make>,
    pad: bool,
}

/// Une page à la fois : la besace, le tapis, une machine ou la vitrine. Elle n'est refaite que si ce qu'elle montre change.
fn sheets(
    mut commands: Commands,
    (party, menu, fonts, controls): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Controls>),
    (hud, set, stand): (Res<Hud>, Res<Settings>, Res<Stand>),
    mut regions: ResMut<Regions>,
) {
    let open = hud.sheet.as_ref().filter(|s| s.casino() && shown(&menu, &party)).zip(party.me());
    let view = open.map(|(sheet, me)| {
        let all = wagers(&party, me, sheet);
        View { f: &fonts, party: &party, me, stand: &stand, all, held: held(&party, me), pad: controls.pad }
    });
    let want = open.zip(view.as_ref()).and_then(|((sheet, me), v)| {
        // Ce que l'on peut miser, et ce que l'on s'apprête à miser : toutes les pages en dépendent.
        let hands = format!("{:?}{:?}{:?}{}{}", v.all, v.held, stand.wager, me.purse, v.pad);
        match sheet {
            Sheet::Bag => Some(format!("besace{:?}{hands}", me.bag)),
            Sheet::Window => {
                Some(format!("vitrine{:?}{:?}{:?}{}{}", party.state.as_ref()?.fixtures.window, me.looks, me.hat, me.purse, set.won.len()))
            }
            Sheet::Table => felt::told(v).map(|t| format!("tapis{t}{hands}")),
            Sheet::Slot(k) => Some(format!("machine{k}{}{hands}", slots::told(v, *k as usize))),
            _ => None,
        }
    });
    regions.keep(&mut commands, Slot::Casino, want, |commands, _| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            ..row(0.0)
        };
        let sheet = open.map(|o| o.0);
        // Au tapis, on voit la table derrière ; ailleurs, la salle s'efface.
        let dim = if sheet == Some(&Sheet::Table) { 0.0 } else { 0.55 };
        commands
            .spawn((node, BackgroundColor(hex(DEEP).with_alpha(dim)), GlobalZIndex(5), Pickable::IGNORE))
            .with_children(|p| {
                let (Some(sheet), Some(v)) = (sheet, view.as_ref()) else { return };
                match sheet {
                    Sheet::Bag => bag::bag(p, v),
                    Sheet::Window => bag::window(p, v, &set),
                    Sheet::Table => felt::table(p, v),
                    Sheet::Slot(k) => slots::machine(p, v, *k as usize),
                    _ => {}
                }
            })
            .id()
    });
}

// ------------------------------------------------------------ les briques communes

/// Les mises possibles, en rangée : des boutons, puis ce que l'on a sur soi. `from` : le numéro du premier bouton.
fn stakes(p: &mut ChildSpawnerCommands, v: &View, from: usize) {
    let f = v.f;
    p.spawn(row(8.0)).with_children(|p| {
        for (k, (wager, make)) in v.all.iter().enumerate() {
            let on = *wager == v.stand.wager;
            let node = Node { width: px(86), height: px(86), flex_direction: FlexDirection::Column, ..default() };
            let face = if on { Face(GOLD, 0xffdc6e) } else { Face(0xffffff, 0xffe39a) };
            p.spawn(button(node, face, 18.0, from + k, Motion::settled(0.0), Do::Choose(*wager)))
                .insert(Outline::new(px(4), px(1), if on { hex(RED) } else { Color::NONE }))
                .with_children(|p| {
                    match (wager, make) {
                        (Wager::Buttons(n), _) => {
                            p.spawn(row(2.0)).with_children(|p| {
                                p.spawn(f.big(&n.to_string(), if *n > 9 { 29.0 } else { 34.0 }, PLUM));
                                p.spawn(f.thing("bigButton", if *n > 9 { 30.0 } else { 36.0 }, None));
                            });
                        }
                        (_, Some(m)) => {
                            p.spawn(f.thing(m.look().0, 68.0, None));
                            // Ce qu'il vaut en boutons : c'est de là que se comptent les gains.
                            let at = Node {
                                position_type: PositionType::Absolute,
                                right: px(2),
                                top: px(2),
                                padding: UiRect::axes(px(5), px(0)),
                                ..default()
                            };
                            p.spawn(panel(at, GOLD, 9.0)).with_children(|p| {
                                p.spawn(f.big(&m.worth().to_string(), 16.0, PLUM));
                            });
                        }
                        _ => {}
                    }
                    // La touche qui la choisit, en coin.
                    if !v.pad && k < 9 {
                        let at = Node { position_type: PositionType::Absolute, left: px(5), top: px(-2), ..default() };
                        p.spawn(at).with_children(|p| {
                            p.spawn(f.big(&(k + 1).to_string(), 19.0, 0x9a7aa0));
                        });
                    }
                    if *wager == Wager::Hand {
                        p.spawn(f.text("en main", 14.0, 0x7a5c80));
                    }
                });
        }
    });
}

/// Rien à miser : dire où cela se trouve.
fn broke(p: &mut ChildSpawnerCommands, f: &Fonts, ink: u32) {
    p.spawn(f.text(
        "Rien en poche ! Des boutons dorés traînent partout sur l'île, et presque tout ce qui se ramasse entre dans la besace.",
        23.0,
        ink,
    ));
}

/// Un raccourci et ce qu'il fait.
fn hint(p: &mut ChildSpawnerCommands, f: &Fonts, what: Cap, text: &str, ink: u32) {
    p.spawn(row(9.0)).with_children(|p| {
        cap(p, what);
        p.spawn(f.text(text, 22.0, ink));
    });
}

/// Un bouton de texte.
fn plate(p: &mut ChildSpawnerCommands, f: &Fonts, order: usize, face: Face, what: Do, (text, size): (&str, f32), shortcut: Cap) {
    let node = Node { padding: UiRect::axes(px(20), px(7)), column_gap: px(12), ..default() };
    p.spawn(button(node, face, 22.0, order, Motion::settled(0.0), what)).with_children(|p| {
        cap(p, shortcut);
        p.spawn(f.big(text, size, PLUM));
    });
}

/// Un titre de page, et la bourse en face.
fn heading(p: &mut ChildSpawnerCommands, f: &Fonts, title: &str, color: u32, purse: u16) {
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, width: percent(100), ..row(30.0) }).with_children(|p| {
        p.spawn(f.label(title, 46.0, color));
        p.spawn(panel(Node { padding: UiRect::axes(px(14), px(3)), ..row(6.0) }, 0xffffff, 18.0)).with_children(|p| {
            p.spawn(f.thing("bigButton", 48.0, None));
            p.spawn(f.big(&purse.to_string(), 32.0, PLUM));
        });
    });
}

/// La salle, du trottoir : la roulette attend, et tout le monde sait combien de temps.
fn near(
    mut commands: Commands,
    time: Res<Time>,
    (party, menu, fonts, land, hero, mut hud): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Land>, Res<Hero>, ResMut<Hud>),
    mut regions: ResMut<Regions>,
    (mut open, mut quiet): (Local<bool>, Local<f32>),
) {
    let wheel = party.state.as_ref().map(|s| &s.fixtures.wheel);
    // Ailleurs sur l'île, on apprend qu'une partie se monte, mais pas à chaque tour.
    let opens = wheel.is_some_and(|w| matches!(w.phase, Phase::Open { .. }));
    if opens
        && !std::mem::replace(&mut *open, opens)
        && time.elapsed_secs() > *quiet
        && let Some(by) = wheel.and_then(|w| w.bets.first()).map(|b| b.by).filter(|b| *b != party.me)
    {
        *quiet = time.elapsed_secs() + 120.0;
        hud.say(&format!("{} mise à la roulette du Bouton d'Or. Qui d'autre ?", party.name(by)), time.elapsed_secs());
    }
    *open = opens;
    let here = hero.walker.at.distance(land.0.spot("tapis").at) < 26.0 && hud.sheet.is_none() && shown(&menu, &party);
    let text = wheel.filter(|_| here).and_then(|w| match w.phase {
        Phase::Open { until } => {
            let left = (-party.since(until)).ceil().max(0.0) as u32;
            Some((format!("La roulette part dans {left} s"), format!("{} sur le tapis", count(w.bets.len(), "mise")), left <= 5))
        }
        Phase::Rolling { .. } => Some(("Rien ne va plus !".into(), "La bille roule…".into(), false)),
        Phase::Done { n, .. } => Some((format!("{n}"), game::casino::call(n), false)),
        Phase::Idle => None,
    });
    let lift = if hud.crowded() { 134.0 } else { 34.0 };
    regions.keep(&mut commands, Slot::Near, text.as_ref().map(|t| format!("{t:?}{lift}")), |commands, fresh| {
        let node = Node { position_type: PositionType::Absolute, left: px(38), bottom: px(lift), ..default() };
        let from = Motion::new(0, vec2(-500.0, 0.0), 0.0);
        let motion = if fresh { from } else { Motion::settled(0.0) };
        commands
            .spawn((node, motion, UiTransform::IDENTITY, Pickable::IGNORE))
            .with_children(|p| {
                let Some((title, sub, hurry)) = &text else { return };
                let node = Node { padding: UiRect::axes(px(20), px(9)), ..column(0.0) };
                p.spawn(panel(node, if *hurry { RED } else { PAPER }, 20.0)).with_children(|p| {
                    let ink = if *hurry { 0xffffff } else { PLUM };
                    p.spawn(fonts.label(title, 27.0, ink));
                    p.spawn(fonts.text(sub, 20.0, ink));
                });
            })
            .id()
    });
}

/// « 1 mise », « 3 mises »
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", plural(n as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::drawn;
    use game::{FISH, Item, PRIZES};

    /// Un portrait manquant se verrait comme une tarte : tout ce qui se range, se gagne ou tourne doit avoir le sien.
    #[test]
    fn everything_has_its_portrait() {
        let known = |name: &str| drawn(name).is_some() || FISH.iter().any(|f| f.model == name);
        for item in Item::ALL.iter().filter(|i| Make { item: **i, fish: None }.stows()) {
            assert!(known(item.look().0), "{item:?}");
        }
        for lot in &PRIZES {
            assert!(known(&picture(lot.what)), "{}", lot.name);
        }
        for s in MACHINES.iter().flat_map(|m| m.reel) {
            assert!(known(symbol(s.0)), "{:?}", s.0);
        }
    }

    #[test]
    fn gains_are_told_plainly() {
        assert_eq!(gain(Stake::Buttons(5), 2), "10 boutons");
        let pie = Stake::Thing(Make { item: Item::Pie, fish: None });
        assert_eq!(gain(pie, 1), Item::Pie.name());
        assert!(gain(pie, 36).ends_with(" et un lot légendaire"), "{}", gain(pie, 36));
        // Trop peu pour un lot : des boutons, et le compte y est.
        assert!(gain(pie, 2).ends_with(" et 3 boutons"), "{}", gain(pie, 2));
    }
}
