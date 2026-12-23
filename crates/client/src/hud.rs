//! L'interface en jeu : l'heure, les scores, ce qu'on peut faire ici, et ce qui vient d'arriver.
//! Chaque région est refaite seulement quand ce qu'elle montre change.

use std::collections::HashMap;

use arcade::Feat;
use bevy::prelude::*;
use game::play::{EVENING, MORNING};
use game::{
    Act, Ask, BodyId, Event, Find, FlashKind, Fx, Heat, Item, Offer, Place, Places, PlayerId, PlayerInfo, Stage, View, Who, secrets,
};
use net::Status;

use crate::gala::Gala;
use crate::look::Land;
use crate::menu::{Menu, Page, escape};
use crate::pages::{Dial, PAGES, Sheet};
use crate::party::{Heard, Party};
use crate::rig::CLOTH;
use crate::rod::Rod;
use crate::settings::Settings;
use crate::stroll::{Focus, Hero};
use crate::ui::{DEEP, Fonts, GOLD, Motion, PAPER, PLUM, RED, SHADE, column, hex, key, plank, plural, row};

/// Les régions de l'écran.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    Clock,
    Score,
    Pockets,
    Power,
    Fight,
    Prize,
    Flash,
    /// Le compte à rebours avant un défi.
    Herald,
    /// Ce que dit la pelle.
    Spade,
    Over,
    Notice,
    Offers,
    Chased,
    Zone,
    Ask,
    Read,
    Lobby,
    Stuck,
    Sheet,
    Gala,
    /// Combien de secondes avant la prochaine journée.
    Next,
    /// Les écrans : l'image, son meuble, ce qui bouge autour, et ce qui se passe dehors.
    Screen,
    Frame,
    Dash,
    Banner,
}

/// Ce qui est à l'écran, et de quoi savoir si c'est encore juste.
#[derive(Resource, Default)]
pub struct Regions(HashMap<Slot, (String, Entity)>);

impl Regions {
    /// Refait cette région si sa description a changé ; `None` l'enlève. `build` apprend si elle vient d'arriver.
    pub fn keep(&mut self, commands: &mut Commands, slot: Slot, want: Option<String>, build: impl FnOnce(&mut Commands, bool) -> Entity) {
        let was = self.0.get(&slot).map(|r| &r.0);
        if was == want.as_ref() {
            return;
        }
        let fresh = was.is_none();
        if let Some((_, e)) = self.0.remove(&slot) {
            commands.entity(e).despawn();
        }
        if let Some(text) = want {
            let e = build(commands, fresh);
            self.0.insert(slot, (text, e));
        }
    }
}

/// Une question à l'écran, ou sa réponse.
struct Question {
    ask: Ask,
    since: f32,
    chosen: Option<u8>,
}

struct Told {
    right: bool,
    answer: String,
    why: String,
    until: f32,
}

/// Ce que la partie vient de nous dire.
#[derive(Resource)]
pub struct Hud {
    places: Places,
    /// Durée choisie pour la journée ; 0 pour jouer sans fin.
    minutes: u8,
    pub sheet: Option<Sheet>,
    ask: Option<Question>,
    told: Option<Told>,
    read: Option<(String, String, f32)>,
    notice: Option<(String, f32)>,
    over: Option<(Vec<(PlayerId, u32)>, String, f32, Option<FlashKind>)>,
    chased: Vec<Who>,
    /// E, F, et le clic gauche.
    offers: [Option<Offer>; 3],
    zone: (&'static str, f32),
    spade: Option<Spade>,
    /// Devant un écran, Entrée sert à jouer. Quand on nous en arrache, elle ne lance rien avant cet instant.
    calm: f32,
}

/// Le dernier coup de pelle : chaud ou froid, ce qui est sorti, et jusqu'à quand le dire.
struct Spade {
    heat: Heat,
    find: String,
    until: f32,
}

impl FromWorld for Hud {
    fn from_world(world: &mut World) -> Self {
        Self {
            places: Places::new(&world.resource::<Land>().0),
            minutes: LENGTHS[1],
            sheet: None,
            ask: None,
            told: None,
            read: None,
            notice: None,
            over: None,
            chased: vec![],
            offers: [const { None }; 3],
            zone: ("", -9.0),
            spade: None,
            calm: 0.0,
        }
    }
}

/// Durées proposées pour une journée ; 0 pour jouer sans fin.
const LENGTHS: [u8; 4] = [15, 25, 40, 0];

impl Hud {
    /// Quelqu'un nous court après.
    pub fn hunted(&self) -> bool {
        !self.chased.is_empty()
    }
    /// La page ouverte, pour savoir quand elle change ; 0 : aucune.
    pub fn page(&self) -> u8 {
        match &self.sheet {
            None => 0,
            Some(Sheet::Map) => 1,
            Some(Sheet::Dial(_)) => 2,
            Some(Sheet::Book(n)) => 3 + *n as u8,
            Some(Sheet::Screen(k)) => 100 + *k,
        }
    }
    /// Un mot au milieu de l'écran, le temps de le lire.
    pub fn say(&mut self, text: &str, now: f32) {
        self.notice = Some((text.into(), now + 2.6 + text.chars().count() as f32 * 0.045));
    }
    /// Tout oublier, sauf la durée choisie.
    fn clear(&mut self) {
        (self.sheet, self.ask, self.told, self.read, self.notice, self.over) = (None, None, None, None, None, None);
        (self.offers, self.zone, self.spade) = ([const { None }; 3], ("", -9.0), None);
        self.chased.clear();
    }
}

/// Une jauge qui se vide : de quand à quand.
#[derive(Component)]
struct Bar(f32, f32);

/// Un message empilé à gauche, jusqu'à cet instant.
#[derive(Component)]
struct Toast(f32);

/// La pile des messages.
#[derive(Component)]
struct Stack;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hud>()
            .init_resource::<Regions>()
            .add_systems(Startup, pile)
            .add_systems(Update, (hear, decide, corners, middle, words, bars, expire).chain().after(escape));
    }
}

/// Vrai quand l'interface de jeu a lieu d'être.
pub fn shown(menu: &Menu, party: &Party) -> bool {
    menu.page == Page::Play && !menu.photo && party.ready()
}

pub fn paint(p: &PlayerInfo) -> u32 {
    CLOTH[p.looks.cloth as usize % CLOTH.len()]
}

/// 12345 devient « 12 345 ».
pub fn spaced(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn rank(k: usize) -> String {
    if k == 0 { "1er".into() } else { format!("{}e", k + 1) }
}

/// Glisse en place à son arrivée ; une région simplement mise à jour ne bouge pas.
fn slide(fresh: bool, from: Vec2, tilt: f32) -> impl Bundle {
    (if fresh { Motion::new(0, from, tilt) } else { Motion::settled(tilt) }, UiTransform::IDENTITY)
}

/// Un panneau : bord épais et tranche, comme les planches du menu.
pub fn panel(node: Node, face: u32, round: f32) -> impl Bundle {
    (
        Node { border: px(4).all(), border_radius: BorderRadius::all(px(round)), ..node },
        BackgroundColor(hex(face)),
        BorderColor::all(hex(PLUM)),
        BoxShadow::new(hex(DEEP).with_alpha(0.85), px(0), px(7), px(0), px(0)),
        Pickable::IGNORE,
    )
}

/// Un nœud posé dans un coin de l'écran.
fn pinned(node: Node) -> Node {
    Node { position_type: PositionType::Absolute, ..node }
}

/// Une bande sur toute la largeur, qui centre ce qu'elle contient.
fn strip(node: Node) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..node
        },
        Pickable::IGNORE,
    )
}

fn pile(mut commands: Commands) {
    let node =
        Node { position_type: PositionType::Absolute, left: px(34), top: px(190), align_items: AlignItems::FlexStart, ..column(14.0) };
    commands.spawn((Stack, node, Pickable::IGNORE));
}

// ------------------------------------------------------------ ce qu'on apprend

fn hear(
    mut commands: Commands,
    time: Res<Time>,
    (party, fonts, menu, land, hero): (Res<Party>, Res<Fonts>, Res<Menu>, Res<Land>, Res<Hero>),
    (mut hud, mut set): (ResMut<Hud>, ResMut<Settings>),
    mut heard: MessageReader<Heard>,
    stack: Query<Entity, With<Stack>>,
) {
    let now = time.elapsed_secs();
    let me = party.me;
    let mut toast = |title: &str, sub: &str, points: u32, face: u32, big: bool| {
        let Ok(stack) = stack.single() else { return };
        if menu.photo {
            return;
        }
        let ink = if face == PAPER || face == GOLD { PLUM } else { 0xffffff };
        let pad = if big { UiRect::axes(px(22), px(11)) } else { UiRect::axes(px(16), px(5)) };
        let id = commands
            .spawn((
                plank(Node { padding: pad, ..row(20.0) }, face, if big { 22.0 } else { 16.0 }),
                Motion::new(0, vec2(-700.0, 0.0), if big { -1.2 } else { 0.0 }),
                UiTransform::IDENTITY,
                Toast(now + if big { 5.5 } else { 3.4 }),
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn(column(0.0)).with_children(|p| {
                    p.spawn(fonts.label(title, if big { 32.0 } else { 23.0 }, ink));
                    if !sub.is_empty() {
                        p.spawn(fonts.text(sub, 20.0, ink));
                    }
                });
                if points > 0 {
                    p.spawn(fonts.big(&format!("+{points}"), if big { 40.0 } else { 25.0 }, if ink == PLUM { RED } else { GOLD }));
                }
            })
            .id();
        commands.entity(stack).add_child(id);
    };
    for Heard(e) in heard.read() {
        match e {
            Event::Prank { player, prank, points, first, unseen } => {
                let title = prank.entry().title;
                let mut sub = vec![];
                if *unseen {
                    sub.push("Ni vu ni connu !");
                }
                if *first && party.state.as_ref().is_some_and(|s| s.players.len() > 1) {
                    sub.push("Première fois aujourd'hui !");
                }
                if *player == me {
                    toast(title, &sub.join("  "), *points, GOLD, true);
                } else {
                    toast(&format!("{} : {title}", party.name(*player)), "", *points, PAPER, false);
                }
            }
            Event::Secret { player, k, points } => {
                let title = secrets::SECRETS[*k as usize % secrets::SECRETS.len()].title;
                if *player == me {
                    toast(title, "Un clin d'œil de plus dans le carnet", *points, 0x8a4fc0, true);
                    if set.found.insert(*k) {
                        set.save();
                    }
                } else {
                    toast(&format!("{} a déniché un clin d'œil", party.name(*player)), "", 0, PAPER, false);
                }
            }
            Event::Points { player, points, why } if *player == me => toast(why, "", *points, PAPER, false),
            Event::Catch { player, fish, .. } if *player == me => {
                let best = set.catches.entry(fish.k).or_default();
                if fish.cm > *best {
                    *best = fish.cm;
                    set.save();
                }
            }
            Event::Catch { player, fish, points, record, .. } => {
                let what = format!("{} : {}, {}", party.name(*player), fish.kind().plain(), fish.size());
                toast(&what, if *record { "Record du jour !" } else { "" }, *points, if *record { GOLD } else { PAPER }, false);
            }
            Event::Star { player, .. } if *player != me => {
                toast(&format!("{} a trouvé une boule à étoiles", party.name(*player)), "", 0, PAPER, false);
            }
            Event::Sign { player, .. } if *player != me => {
                toast(&format!("{} a relevé un signe", party.name(*player)), "", 0, PAPER, false);
            }
            Event::Joined(id) if *id == me => hud.chased.clear(),
            Event::Joined(id) => toast(&format!("{} arrive !", party.name(*id)), "", 0, PAPER, false),
            Event::Left(id) => toast(&format!("{} s'en va", party.name(*id)), "", 0, PAPER, false),
            Event::Notice(text) => hud.say(text, now),
            Event::Record { player, game, points } => {
                let Some(feat) = Feat::from_u8(*game) else { continue };
                let who = if *player == me { "Record battu".into() } else { format!("{} bat un record", party.name(*player)) };
                toast(&format!("{who} : {}", feat.name()), &feat.show(*points), 0, PAPER, false);
            }
            Event::Mail { player, .. } if *player != me => {
                toast(&format!("{} écrit sur le 3615 AMIS", party.name(*player)), "", 0, PAPER, false)
            }
            Event::Read { title, text } => hud.read = Some((title.clone(), text.clone(), now + 5.0 + text.chars().count() as f32 * 0.05)),
            Event::Ask(ask) => {
                (hud.ask, hud.told, hud.read) = (Some(Question { ask: ask.clone(), since: now, chosen: None }), None, None);
            }
            Event::Unask => hud.ask = None,
            Event::Told { right, answer, why } => {
                hud.ask = None;
                hud.told = Some(Told { right: *right, answer: answer.clone(), why: why.clone(), until: now + 5.0 });
            }
            Event::FlashOver { ranking, text } => {
                // L'annonce devance l'état : le défi qui s'achève y est encore.
                let kind = party.state.as_ref().and_then(|s| Some(s.flash.as_ref()?.kind));
                hud.over = Some((ranking.clone(), text.clone(), now + 6.0, kind));
            }
            Event::Chased { player, by, on } if *player == me => {
                hud.chased.retain(|w| w != by);
                if *on {
                    hud.chased.push(*by);
                }
            }
            Event::Dig { player, find, heat, .. } if *player == me => {
                let find = match find {
                    Find::Stone => "Trop dur ! Dans l'herbe, le sable ou la neige, ça ira mieux.".into(),
                    Find::Worm => "Un ver ! Il servira d'appât.".into(),
                    Find::Button => "Un bouton !".into(),
                    Find::Junk(item) => format!("Tiens, {} !", item.name()),
                    Find::Nothing if *heat == Heat::Cold => "Pas de coffre par ici.".into(),
                    Find::Nothing => String::new(),
                    Find::Chest | Find::Hoard => "Un coffre !".into(),
                };
                hud.spade = Some(Spade { heat: *heat, find, until: now + 2.2 });
            }
            Event::Caught { player, by } if *player == me => {
                hud.chased.clear();
                toast(&format!("{} vous tient !", by.sheet().name), "", 0, RED, true);
            }
            _ => {}
        }
    }
    if !party.ready() {
        hud.clear();
        return;
    }
    // Une affiche annonce chaque endroit où l'on arrive.
    let zone = land.0.zone(hero.walker.at).map_or("", |z| z.name);
    if zone != hud.zone.0 {
        hud.zone = (zone, now);
    }
    hud.notice.take_if(|n| now > n.1);
    hud.spade.take_if(|s| now > s.until);
    hud.read.take_if(|r| now > r.2);
    hud.told.take_if(|t| now > t.until);
    hud.over.take_if(|o| now > o.2);
    hud.ask.take_if(|q| now > q.since + q.ask.seconds + 1.5);
}

fn expire(mut commands: Commands, time: Res<Time>, party: Res<Party>, all: Query<(Entity, &Toast)>, stack: Query<&Children, With<Stack>>) {
    let now = time.elapsed_secs();
    for (e, t) in &all {
        if now > t.0 || !party.on() {
            commands.entity(e).despawn();
        }
    }
    // Pas plus de six messages : les plus anciens cèdent leur place.
    let Ok(list) = stack.single() else { return };
    for e in list.iter().take(list.len().saturating_sub(6)).filter(|e| all.contains(*e)) {
        commands.entity(e).despawn();
    }
}

// ------------------------------------------------------------ ce qu'on décide

/// Touches de l'interface, et ce qu'on peut faire là où l'on est.
pub fn decide(
    (time, keys, podium): (Res<Time>, Res<ButtonInput<KeyCode>>, Res<Gala>),
    (party, land, hero): (Res<Party>, Res<Land>, Res<Hero>),
    (mut menu, mut hud, mut focus): (ResMut<Menu>, ResMut<Hud>, ResMut<Focus>),
) {
    let hud = &mut *hud;
    let now = time.elapsed_secs();
    if matches!(hud.sheet, Some(Sheet::Screen(_))) {
        hud.calm = now + 1.2;
    }
    let on = shown(&menu, &party);
    let gala = matches!(party.stage(), Some(Stage::Ceremony(_)));
    if !on || gala {
        (hud.sheet, hud.offers) = (None, [const { None }; 3]);
    }
    if on
        && gala
        && party.host
        && podium.feast()
        && keys.just_pressed(KeyCode::Enter)
        && let Some(day) = party.state.as_ref().map(|s| s.day)
    {
        party.act(Act::Skip(day));
    }
    if on && !gala {
        let hit = |k: KeyCode| keys.just_pressed(k);
        if hit(KeyCode::Escape) {
            hud.sheet = None;
        }
        // Devant un écran, le clavier lui appartient.
        let screen = matches!(hud.sheet, Some(Sheet::Screen(_)));
        if hit(KeyCode::Tab) && !screen {
            hud.sheet = if matches!(hud.sheet, Some(Sheet::Book(_))) { None } else { Some(Sheet::Book(0)) };
        }
        if hit(KeyCode::KeyC) && !screen {
            hud.sheet = if matches!(hud.sheet, Some(Sheet::Map)) { None } else { Some(Sheet::Map) };
        }
        if let Some(Sheet::Book(page)) = &mut hud.sheet {
            let step = keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) as usize
                + (PAGES - 1) * keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) as usize;
            *page = (*page + step) % PAGES;
        }
        if party.host && party.stage() == Some(&Stage::Lobby) && hud.sheet.is_none() && now > hud.calm {
            if hit(KeyCode::Enter) {
                party.act(Act::Start(hud.minutes));
            }
            if hit(KeyCode::KeyL) {
                hud.minutes = LENGTHS[(LENGTHS.iter().position(|m| *m == hud.minutes).unwrap_or(0) + 1) % LENGTHS.len()];
            }
        }
        if let Some(q) = hud.ask.as_mut().filter(|_| !screen) {
            let digits = [
                (KeyCode::Digit1, KeyCode::Numpad1),
                (KeyCode::Digit2, KeyCode::Numpad2),
                (KeyCode::Digit3, KeyCode::Numpad3),
                (KeyCode::Digit4, KeyCode::Numpad4),
                (KeyCode::Digit5, KeyCode::Numpad5),
                (KeyCode::Digit6, KeyCode::Numpad6),
                (KeyCode::Digit7, KeyCode::Numpad7),
                (KeyCode::Digit8, KeyCode::Numpad8),
                (KeyCode::Digit9, KeyCode::Numpad9),
            ];
            let k = digits.iter().take(q.ask.options.len()).position(|(a, b)| hit(*a) || hit(*b));
            if let Some(k) = k.filter(|_| q.chosen.is_none()) {
                q.chosen = Some(k as u8);
                party.act(Act::Answer(k as u8));
            }
        }
        look_for_offers(hud, &party, &land, &hero);
        if hud.sheet.is_none() {
            if hit(KeyCode::KeyE) {
                if hud.read.take().is_none()
                    && let Some(o) = &hud.offers[0]
                {
                    match &o.act {
                        // Le cadran s'ouvre ici ; l'hôte ne s'en mêle qu'une fois l'adresse composée.
                        Act::Use(Place::Desk(k)) => {
                            let known = party.state.as_ref().filter(|s| s.fixtures.known);
                            let signs = known.map_or(vec![], |s| s.fixtures.address.iter().copied().chain([0]).collect());
                            hud.sheet = Some(Sheet::Dial(Dial { desk: *k, signs }));
                        }
                        // L'hôte compte le clin d'œil ; l'écran, lui, s'allume ici.
                        Act::Use(Place::Secret(k)) if game::records::is_screen(*k as usize) => {
                            party.act(o.act.clone());
                            hud.sheet = Some(Sheet::Screen(*k));
                        }
                        // Tenir E, c'est viser : `rod.rs` s'en occupe.
                        Act::Cast { .. } => {}
                        act => party.act(act.clone()),
                    }
                }
            } else if hit(KeyCode::KeyF)
                && let Some(o) = &hud.offers[1]
            {
                match &o.act {
                    Act::Tune(radio, _) => menu.tune(*radio),
                    act => party.act(act.clone()),
                }
            }
        }
        // On ne compose rien à distance, ni une fois l'anneau en marche.
        if let Some(Sheet::Dial(d)) = &hud.sheet
            && !hud.offers[0].as_ref().is_some_and(|o| o.act == Act::Use(Place::Desk(d.desk)))
        {
            hud.sheet = None;
        }
    }
    let want = Focus {
        busy: hud.sheet.is_some(),
        pointer: matches!(hud.sheet, Some(Sheet::Dial(_) | Sheet::Screen(_))),
        asked: hud.ask.as_ref().is_some_and(|q| q.chosen.is_none()),
    };
    if *focus != want {
        *focus = want;
    }
}

fn look_for_offers(hud: &mut Hud, party: &Party, land: &Land, hero: &Hero) {
    let Some(state) = party.state.as_ref() else { return };
    let bodies = |id: BodyId| party.at(id).map(|p| p.at);
    let view =
        View { island: &land.0, places: &hud.places, state, me: party.me, at: hero.walker.at, yaw: hero.walker.yaw, bodies: &bodies };
    let mut all = if hero.stun > 0.0 { vec![] } else { game::offers(&view) };
    let mut first = |k: game::Key| all.iter().position(|o| o.key == k).map(|n| all.remove(n));
    hud.offers = [first(game::Key::Use), first(game::Key::More), first(game::Key::Tool)];
}

// ------------------------------------------------------------ les coins

fn corners(
    mut commands: Commands,
    (party, menu, fonts, hero, rod): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Hero>, Res<Rod>),
    hud: Res<Hud>,
    mut regions: ResMut<Regions>,
) {
    let on = shown(&menu, &party);
    let state = party.state.as_ref().filter(|_| on);
    let day = state.and_then(|s| if let Stage::Day { minutes } = s.stage { Some(minutes) } else { None });
    let f = &*fonts;

    // L'heure : le soleil traverse la journée.
    let along = ((party.phase() - MORNING) / (EVENING - MORNING)).clamp(0.0, 1.0);
    let left = day.map(|m| (m as f32 * 60.0 * (1.0 - along)).ceil() as u32);
    let clock = day.map(|m| match left {
        _ if m == 0 => "Journée sans fin".to_string(),
        Some(s) if s < 60 => format!("Plus que {s} s !"),
        s => format!("La fête dans {} min", s.unwrap_or(0).div_ceil(60)),
    });
    let sun = (along * 60.0) as u32;
    let nth = state.map_or(0, |s| s.day);
    regions.keep(&mut commands, Slot::Clock, clock.as_ref().map(|c| format!("{c}{sun}{nth}")), |commands, fresh| {
        let hurry = left.is_some_and(|s| s < 60) && day != Some(0);
        let node = Node { left: px(34), top: px(30), padding: UiRect::axes(px(22), px(12)), width: px(320), ..column(9.0) };
        commands
            .spawn((panel(pinned(node), if hurry { RED } else { PAPER }, 24.0), slide(fresh, vec2(-420.0, 0.0), -1.0)))
            .with_children(|p| {
                p.spawn(f.label(clock.as_deref().unwrap_or(""), 29.0, if hurry { 0xffffff } else { PLUM }));
                if nth > 1 {
                    p.spawn(f.text(&format!("Journée {nth}"), 20.0, if hurry { 0xffffff } else { 0x7a5c80 }));
                }
                p.spawn((
                    Node { width: percent(100), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() },
                    BackgroundGradient::from(LinearGradient::to_right(vec![
                        ColorStop::auto(hex(0xffb36b)),
                        ColorStop::auto(hex(0x7fd0f0)),
                        ColorStop::auto(hex(0x5a4a9a)),
                    ])),
                ))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(sun as f32 / 60.0 * 92.0),
                            top: px(-7),
                            width: px(26),
                            height: px(26),
                            border: px(4).all(),
                            border_radius: BorderRadius::all(px(13)),
                            ..default()
                        },
                        BackgroundColor(hex(GOLD)),
                        BorderColor::all(hex(PLUM)),
                    ));
                });
            })
            .id()
    });

    // Les scores, du plus sacripant au plus sage.
    let mut list: Vec<&PlayerInfo> = state.iter().flat_map(|s| &s.players).filter(|p| p.online).collect();
    list.sort_by_key(|p| std::cmp::Reverse(p.score));
    let text = day.map(|_| list.iter().map(|p| format!("{}{}{}{}{};", p.id, p.name, p.score, p.looks.cloth, p.crowns)).collect::<String>());
    regions.keep(&mut commands, Slot::Score, text, |commands, fresh| {
        let node = Node { right: px(34), top: px(30), padding: UiRect::axes(px(14), px(12)), min_width: px(270), ..column(5.0) };
        commands
            .spawn((panel(pinned(node), PAPER, 24.0), slide(fresh, vec2(420.0, 0.0), 1.0)))
            .with_children(|p| {
                for i in &list {
                    let mine = i.id == party.me;
                    p.spawn((
                        Node {
                            padding: UiRect::axes(px(12), px(3)),
                            border_radius: BorderRadius::all(px(12)),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row(18.0)
                        },
                        BackgroundColor(if mine { hex(0xffdf8a) } else { Color::NONE }),
                    ))
                    .with_children(|p| {
                        p.spawn(row(10.0)).with_children(|p| {
                            dot(p, paint(i), 20.0);
                            p.spawn(f.label(&i.name, 25.0, PLUM));
                            // Une pièce d'or par journée gagnée.
                            p.spawn(row(3.0)).with_children(|p| (0..i.crowns.min(6)).for_each(|_| dot(p, GOLD, 13.0)));
                        });
                        p.spawn(f.big(&spaced(i.score), 27.0, if mine { RED } else { PLUM }));
                    });
                }
            })
            .id()
    });

    // Ce que l'on a en poche.
    let me = party.me().filter(|_| on && day.is_some());
    let pockets = me.filter(|m| m.purse > 0 || m.snow > 0 || m.worms > 0).map(|m| (m.purse, m.snow, m.worms));
    regions.keep(&mut commands, Slot::Pockets, pockets.map(|p| format!("{p:?}")), |commands, fresh| {
        let node = Node { right: px(38), bottom: px(34), ..row(16.0) };
        commands
            .spawn((pinned(node), slide(fresh, vec2(0.0, 200.0), 0.0), Pickable::IGNORE))
            .with_children(|p| {
                let (purse, snow, worms) = pockets.unwrap_or_default();
                let all = [
                    (worms, 0xe58f86, format!("ver{} de terre", plural(worms.into()))),
                    (purse, GOLD, format!("bouton{}", plural(purse.into()))),
                    (snow, 0xffffff, format!("boule{} de neige", plural(snow.into()))),
                ];
                for (n, color, name) in all.iter().filter(|a| a.0 > 0) {
                    p.spawn(panel(Node { padding: UiRect::axes(px(16), px(8)), ..row(10.0) }, PAPER, 20.0)).with_children(|p| {
                        dot(p, *color, 28.0);
                        p.spawn(f.big(&n.to_string(), 34.0, PLUM));
                        p.spawn(f.text(name, 19.0, PLUM));
                    });
                }
            })
            .id()
    });

    // L'élan d'un lancer.
    let power = hero.power.or(rod.charge.map(|c| 1.0 - (1.0 - c).abs())).filter(|_| on).map(|p| (p * 16.0).round() as u32);
    regions.keep(&mut commands, Slot::Power, power.map(|p| p.to_string()), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(168), ..default() }))
            .with_children(|p| {
                p.spawn(panel(Node { width: px(300), height: px(30), ..default() }, DEEP, 15.0)).with_children(|p| {
                    let full = power.unwrap_or(0) as f32 / 16.0;
                    p.spawn((
                        Node { width: percent(full * 100.0), height: percent(100), border_radius: BorderRadius::all(px(8)), ..default() },
                        BackgroundColor(hex(0xffd23a).mix(&hex(RED), full)),
                    ));
                });
            })
            .id()
    });

    // L'accueil, tant que la journée n'a pas commencé.
    let lobby = state.filter(|s| s.stage == Stage::Lobby && hud.sheet.is_none()).map(|s| {
        let names: String = s.players.iter().filter(|p| p.online).map(|p| format!("{}{};", p.name, p.looks.cloth)).collect();
        format!("{names}{}{}{:?}", hud.minutes, party.code, party.status.as_ref().map(std::mem::discriminant))
    });
    regions.keep(&mut commands, Slot::Lobby, lobby, |commands, fresh| welcome(commands, f, &party, hud.minutes, fresh));
}

pub fn dot(p: &mut ChildSpawnerCommands, color: u32, size: f32) {
    p.spawn((
        Node { width: px(size), height: px(size), border: px(3).all(), border_radius: BorderRadius::all(px(size / 2.0)), ..default() },
        BackgroundColor(hex(color)),
        BorderColor::all(hex(PLUM)),
        Pickable::IGNORE,
    ));
}

fn welcome(commands: &mut Commands, f: &Fonts, party: &Party, minutes: u8, fresh: bool) -> Entity {
    let node = Node { left: px(44), top: px(150), width: px(560), padding: px(32).all(), ..column(15.0) };
    commands
        .spawn((panel(pinned(node), PAPER, 34.0), slide(fresh, vec2(-800.0, 0.0), -0.8)))
        .with_children(|p| {
            p.spawn(f.label("Avant la bêtise", 46.0, RED));
            let (line, open) = match &party.status {
                Some(Status::Open { world: true, .. }) | Some(Status::Joined) => ("Donnez ce code à vos amis :", true),
                Some(Status::Open { .. }) => ("Pas d'accès à Internet. Sur le même réseau, ce code marche :", true),
                Some(Status::Alone) => ("Pas de réseau : aujourd'hui, les bêtises se font en solo.", false),
                Some(Status::Reconnecting) => ("La ligne a sauté, on rappelle…", false),
                _ => ("On ouvre la ligne pour vos amis…", false),
            };
            p.spawn(f.text(line, 25.0, PLUM));
            if open {
                p.spawn(row(9.0)).with_children(|p| {
                    for c in party.code.chars() {
                        let node = Node { width: px(70), height: px(84), justify_content: JustifyContent::Center, ..row(0.0) };
                        p.spawn(panel(node, GOLD, 16.0)).with_children(|p| {
                            p.spawn(f.big(&c.to_string(), 54.0, PLUM));
                        });
                    }
                });
            }
            let friends: Vec<_> = party.state.iter().flat_map(|s| &s.players).filter(|p| p.online).collect();
            p.spawn(f.label(&format!("{} sur {}", friends.len(), game::MAX_PLAYERS), 24.0, PLUM));
            p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(10), row_gap: px(12), ..default() }).with_children(|p| {
                for i in friends {
                    p.spawn(panel(Node { padding: UiRect::axes(px(13), px(5)), ..row(9.0) }, SHADE, 16.0)).with_children(|p| {
                        dot(p, paint(i), 20.0);
                        p.spawn(f.label(&i.name, 24.0, PLUM));
                    });
                }
            });
            p.spawn(Node { height: px(4), ..default() });
            if party.host {
                let long = if minutes == 0 { "Journée sans fin".into() } else { format!("Journée de {minutes} minutes") };
                for (k, what) in [("L", long.as_str()), ("Entrée", "C'est parti !")] {
                    p.spawn(row(14.0)).with_children(|p| {
                        key(p, f, k);
                        p.spawn(f.label(what, 28.0, if k == "L" { PLUM } else { RED }));
                    });
                }
            } else {
                p.spawn(f.label("L'hôte donnera le départ.", 28.0, RED));
            }
            p.spawn(f.text(
                if minutes == 0 && party.host {
                    "Pas de podium : on joue tant qu'on veut."
                } else {
                    "Podium tous les soirs, puis une nouvelle journée commence. En attendant, l'île est à vous."
                },
                22.0,
                0x7a5c80,
            ));
        })
        .id()
}

// ------------------------------------------------------------ le haut et le bas

fn middle(
    mut commands: Commands,
    time: Res<Time>,
    (party, menu, fonts, hero, rod): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Hero>, Res<Rod>),
    hud: Res<Hud>,
    mut regions: ResMut<Regions>,
) {
    let on = shown(&menu, &party) && !matches!(party.stage(), Some(Stage::Ceremony(_)));
    let clear = on && hud.sheet.is_none();
    let now = time.elapsed_secs();
    let f = &*fonts;
    let state = party.state.as_ref().filter(|_| on);

    // Le défi éclair du moment.
    let flash = state.and_then(|s| s.flash.as_ref()).filter(|_| clear);
    let scores = |list: &[(PlayerId, u32)]| -> Vec<(String, u32, u32)> {
        let one = |(id, n): &(PlayerId, u32)| {
            let p = party.state.as_ref()?.player(*id)?;
            Some((p.name.clone(), paint(p), *n))
        };
        list.iter().filter_map(one).collect()
    };
    let text = flash.map(|x| format!("{}{}{}{:?}", x.title, x.text, x.red, x.scores));
    regions.keep(&mut commands, Slot::Flash, text, |commands, fresh| {
        let Some(x) = flash else { return commands.spawn_empty().id() };
        let lights = x.kind == FlashKind::Lights;
        let face = if lights && !x.red { 0x3f9f4a } else { RED };
        commands
            .spawn(strip(Node { top: px(24), ..default() }))
            .with_children(|p| {
                let node = Node { width: px(820), padding: UiRect::axes(px(26), px(14)), align_items: AlignItems::Center, ..column(6.0) };
                p.spawn((panel(node, face, 26.0), slide(fresh, vec2(0.0, -300.0), 0.0))).with_children(|p| {
                    let title =
                        if lights { if x.red { "SOLEIL ! Plus un geste !" } else { "Un… deux… trois…" } } else { x.title.as_str() };
                    p.spawn(f.big(title, 42.0, 0xffffff));
                    p.spawn(f.text(&x.text, 24.0, 0xfff2dc));
                    if x.kind != FlashKind::Quiz && x.scores.iter().any(|s| s.1 > 0) {
                        // De longs prénoms passent à la ligne plutôt que de sortir du bandeau.
                        let line =
                            Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, row_gap: px(10), ..row(14.0) };
                        p.spawn(line).with_children(|p| podium_line(p, f, &scores(&x.scores), 3, Some(x.kind)));
                    }
                    let track = Node { width: percent(100), height: px(10), border_radius: BorderRadius::all(px(5)), ..default() };
                    p.spawn((track, BackgroundColor(hex(DEEP).with_alpha(0.4)))).with_children(|p| {
                        // Les instants du défi sont ceux de l'hôte : on les ramène aux nôtres.
                        let (from, to) = (now - party.since(x.start), now - party.since(x.until));
                        p.spawn((
                            Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(5)), ..default() },
                            BackgroundColor(hex(GOLD)),
                            Bar(from, to),
                        ));
                    });
                });
            })
            .id()
    });

    // Un défi arrive : son nom, et de quoi s'y préparer.
    let herald = state.and_then(|s| s.herald).filter(|_| clear && flash.is_none());
    let left = herald.map_or(0, |h| (-party.since(h.at)).ceil().max(0.0) as u32);
    regions.keep(&mut commands, Slot::Herald, herald.map(|h| format!("{:?}{left}", h.kind)), |commands, fresh| {
        let Some(h) = herald else { return commands.spawn_empty().id() };
        let last = left <= 3;
        commands
            .spawn(strip(Node { top: px(24), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(26), px(14)), align_items: AlignItems::Center, ..row(24.0) };
                p.spawn((panel(node, if last { RED } else { GOLD }, 28.0), slide(fresh, vec2(0.0, -300.0), 0.0))).with_children(|p| {
                    let ink = if last { 0xffffff } else { PLUM };
                    p.spawn(Node { width: px(84), justify_content: JustifyContent::Center, ..default() }).with_children(|p| {
                        p.spawn(f.big(&left.to_string(), 78.0, ink));
                    });
                    p.spawn(Node { align_items: AlignItems::Center, ..column(4.0) }).with_children(|p| {
                        p.spawn(f.text("Le prochain défi commence dans un instant", 22.0, ink));
                        p.spawn(f.big(h.kind.title(), 40.0, ink));
                        p.spawn(f.text(h.kind.advice(), 24.0, ink));
                    });
                });
            })
            .id()
    });

    // Tiède, chaud, brûlant.
    let spade = hud.spade.as_ref().filter(|_| clear);
    regions.keep(&mut commands, Slot::Spade, spade.map(|s| format!("{:?}{}{}", s.heat, s.find, s.until)), |commands, _| {
        let Some(s) = spade else { return commands.spawn_empty().id() };
        let (face, ink, size) = match s.heat {
            Heat::Cold => (0x9fd2f2, PLUM, 34.0),
            Heat::Warm => (0xffe08a, PLUM, 42.0),
            Heat::Hot => (0xff9a3a, 0xffffff, 52.0),
            Heat::Burning => (RED, 0xffffff, 66.0),
        };
        commands
            .spawn(strip(Node { bottom: px(150), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(26), px(8)), align_items: AlignItems::Center, ..column(2.0) };
                p.spawn((panel(node, face, 24.0), slide(true, vec2(0.0, 60.0), 0.0))).with_children(|p| {
                    let hard = s.find.starts_with("Trop dur");
                    if !hard {
                        p.spawn(f.big(s.heat.word(), size, ink));
                    }
                    if !s.find.is_empty() {
                        p.spawn(f.text(&s.find, 24.0, ink));
                    }
                });
            })
            .id()
    });

    let over = hud.over.as_ref().filter(|_| clear && flash.is_none() && herald.is_none());
    regions.keep(&mut commands, Slot::Over, over.map(|o| format!("{o:?}")), |commands, _| {
        commands
            .spawn(strip(Node { top: px(24), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(30), px(14)), align_items: AlignItems::Center, ..column(8.0) };
                p.spawn((panel(node, GOLD, 26.0), slide(true, vec2(0.0, -300.0), 0.0))).with_children(|p| {
                    let Some((ranking, text, _, kind)) = over else { return };
                    p.spawn(f.big(text, 32.0, PLUM));
                    p.spawn(row(26.0)).with_children(|p| podium_line(p, f, &scores(ranking), 3, *kind));
                });
            })
            .id()
    });

    // Un mot du jeu.
    let notice = hud.notice.as_ref().filter(|_| clear);
    regions.keep(&mut commands, Slot::Notice, notice.map(|n| n.0.clone()), |commands, _| {
        commands
            .spawn(strip(Node { top: percent(23), ..default() }))
            .with_children(|p| {
                let node = Node {
                    max_width: px(1000),
                    padding: UiRect::axes(px(28), px(12)),
                    border_radius: BorderRadius::all(px(24)),
                    ..default()
                };
                p.spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.82)), slide(true, vec2(0.0, -60.0), 0.0))).with_children(|p| {
                    p.spawn(f.text(notice.map_or("", |n| n.0.as_str()), 28.0, 0xfff8e2));
                });
            })
            .id()
    });

    // Ce que l'on peut faire ici.
    let quiet = clear && hud.ask.is_none() && hud.read.is_none();
    let [first, more, tool] = &hud.offers;
    // Le clic gauche fait déjà la même chose que F : une bulle suffit.
    let more = more.as_ref().filter(|m| tool.as_ref().is_none_or(|t| t.act != m.act));
    let full = party.me().is_some_and(|m| m.hold.is_some() && !m.rod && m.seat.is_none());
    let throw = match tool {
        _ if !full => None,
        Some(_) => Some(("Clic droit", "Lancer")),
        None => Some(("Clic", "Lancer")),
    };
    let what = |k: &'static str, o: Option<&'_ Offer>| o.map(|o| (k, o.label.clone()));
    let all =
        [what("E", first.as_ref()), what("F", more), what("Clic gauche", tool.as_ref()), throw.map(|(k, label)| (k, label.to_string()))];
    let labels: Vec<_> = all.into_iter().flatten().filter(|_| quiet).collect();
    regions.keep(&mut commands, Slot::Offers, (!labels.is_empty()).then(|| format!("{labels:?}")), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(62), ..default() }))
            .with_children(|p| {
                let line = Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, row_gap: px(12), ..row(18.0) };
                p.spawn((line, Pickable::IGNORE)).with_children(|p| {
                    for (k, label) in &labels {
                        p.spawn(panel(Node { padding: UiRect::axes(px(20), px(9)), ..row(14.0) }, PAPER, 22.0)).with_children(|p| {
                            key(p, f, k);
                            p.spawn(f.label(label, 28.0, PLUM));
                        });
                    }
                });
            })
            .id()
    });

    // Quelqu'un est à nos trousses.
    let hunted = (clear && !hud.chased.is_empty()).then(|| {
        // Le prénom suffit : quand on court, on ne lit pas les titres.
        let mut names: Vec<_> = hud.chased.iter().map(|w| w.sheet().name.split(',').next().unwrap_or("").to_string()).collect();
        let verb = if names.len() > 1 { "vous poursuivent" } else { "vous poursuit" };
        if names.len() > 2 {
            let others = names.len() - 1;
            names.truncate(1);
            names.push(format!("{others} autres"));
        }
        format!("{} {verb} !", names.join(" et "))
    });
    let low = flash.map(|x| x.scores.iter().any(|s| s.1 > 0));
    regions.keep(&mut commands, Slot::Chased, hunted.as_ref().map(|h| format!("{h}{low:?}")), |commands, _| {
        commands
            .spawn(strip(Node { top: px(low.map_or(34.0, |scores| if scores { 246.0 } else { 208.0 })), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(24), px(9)), align_items: AlignItems::Center, ..column(0.0) };
                p.spawn((panel(node, RED, 22.0), slide(true, vec2(0.0, -200.0), 0.0))).with_children(|p| {
                    p.spawn(f.big(hunted.as_deref().unwrap_or(""), 27.0, 0xffffff));
                    p.spawn(f.text("Courez, ou cachez-vous dans un buisson.", 21.0, 0xffffff));
                });
            })
            .id()
    });

    // Où l'on arrive.
    let fresh = quiet && now - hud.zone.1 < 3.2 && !hud.zone.0.is_empty();
    regions.keep(&mut commands, Slot::Zone, fresh.then(|| hud.zone.0.to_string()), |commands, _| {
        commands
            // Au-dessus de la rangée de bulles, qui peut être longue.
            .spawn((pinned(Node { left: px(48), bottom: px(140), ..default() }), slide(true, vec2(-600.0, 0.0), -1.5), Pickable::IGNORE))
            .with_children(|p| {
                p.spawn((f.big(hud.zone.0, 58.0, 0xffffff), TextShadow { offset: vec2(0.0, 5.0), color: hex(PLUM) }));
            })
            .id()
    });

    // Quand on ne peut plus bouger, dire pourquoi.
    let me = party.me().filter(|_| clear);
    let stuck = me.and_then(|m| match () {
        _ if m.by.is_some() => Some("On vous porte ! Martelez Espace pour vous débattre."),
        _ if m.fx == Some(Fx::Snowman) => Some("Te voilà bonhomme de neige. Patience, ça fond."),
        _ if matches!(m.seat, Some(game::Seat::Swing(_))) => Some("Z et S en rythme pour prendre de l'élan, Espace pour sauter."),
        _ if m.seat == Some(game::Seat::Sled) => Some("Q et D pour tourner, Espace pour bondir."),
        _ if m.fx == Some(Fx::Woozy) => Some("Tout tangue. Ce champignon n'était pas une bonne idée."),
        _ if rod.fight.is_some() => None,
        _ if rod.bites(m.id) => Some("ÇA MORD ! Clique !"),
        _ if m.line.is_some_and(|l| l.pull == game::Pull::Wait) => Some("Attends que le bouchon plonge…"),
        _ if m.line.is_some() => None,
        _ if m.rod && rod.charge.is_none() => Some("Garde le clic enfoncé pour viser, lâche pour lancer."),
        _ if matches!(m.hold.and_then(|h| state?.prop(h)).map(|p| p.item), Some(Item::Hen | Item::GoldHen)) && !hero.walker.grounded => {
            Some("Garde Espace enfoncé pour planer.")
        }
        _ => None,
    });
    regions.keep(&mut commands, Slot::Stuck, stuck.map(String::from), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(206), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(26), px(9)), border_radius: BorderRadius::all(px(22)), ..default() };
                p.spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.82)))).with_children(|p| {
                    p.spawn(f.big(stuck.unwrap_or(""), 28.0, 0xfff8e2));
                });
            })
            .id()
    });
}

/// « 1er Lila 12   2e Milo 9 »
fn podium_line(p: &mut ChildSpawnerCommands, f: &Fonts, list: &[(String, u32, u32)], most: usize, kind: Option<FlashKind>) {
    for (k, (name, color, n)) in list.iter().take(most).enumerate() {
        p.spawn(panel(Node { padding: UiRect::axes(px(12), px(4)), ..row(9.0) }, PAPER, 15.0)).with_children(|p| {
            p.spawn(f.big(&rank(k), 20.0, RED));
            dot(p, *color, 18.0);
            p.spawn(f.big(name, 22.0, PLUM));
            p.spawn(f.big(&if kind == Some(FlashKind::Fishing) { format!("{n} cm") } else { n.to_string() }, 24.0, PLUM));
        });
    }
}

// ------------------------------------------------------------ questions et lectures

fn words(mut commands: Commands, (party, menu, fonts): (Res<Party>, Res<Menu>, Res<Fonts>), hud: Res<Hud>, mut regions: ResMut<Regions>) {
    let on = shown(&menu, &party) && hud.sheet.is_none();
    let f = &*fonts;
    let ask = hud.ask.as_ref().filter(|_| on);
    let told = hud.told.as_ref().filter(|_| on && ask.is_none());
    let want = match (ask, told) {
        (Some(q), _) => Some(format!("{}{:?}", q.ask.text, q.chosen)),
        (None, Some(t)) => Some(format!("{}{}", t.answer, t.why)),
        _ => None,
    };
    regions.keep(&mut commands, Slot::Ask, want, |commands, fresh| {
        commands
            // Une réponse laisse voir, dessous, ce que l'on peut faire.
            .spawn(strip(Node { bottom: px(if ask.is_some() { 46.0 } else { 200.0 }), ..default() }))
            .with_children(|p| {
                let node = Node { width: px(1040), padding: UiRect::axes(px(32), px(22)), align_items: AlignItems::Center, ..column(14.0) };
                p.spawn((panel(node, PAPER, 32.0), slide(fresh, vec2(0.0, 500.0), 0.0))).with_children(|p| {
                    if let Some(q) = ask {
                        question(p, f, q);
                    } else if let Some(t) = told {
                        p.spawn(f.big(if t.right { "Bien vu !" } else { "Raté !" }, 44.0, if t.right { 0x3f9f4a } else { RED }));
                        p.spawn(f.big(&t.answer, 34.0, PLUM));
                        if !t.why.is_empty() {
                            p.spawn(f.text(&t.why, 24.0, 0x7a5c80));
                        }
                    }
                });
            })
            .id()
    });

    let read = hud.read.as_ref().filter(|_| on && ask.is_none() && told.is_none());
    regions.keep(&mut commands, Slot::Read, read.map(|r| format!("{}{}", r.0, r.1)), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(54), ..default() }))
            .with_children(|p| {
                let Some((title, text, _)) = read else { return };
                let node = Node { width: px(900), padding: UiRect::axes(px(34), px(22)), ..column(11.0) };
                p.spawn((panel(node, PAPER, 30.0), slide(true, vec2(0.0, 400.0), -0.4))).with_children(|p| {
                    p.spawn(f.label(title, 34.0, RED));
                    p.spawn(f.text(text, 29.0, PLUM));
                    p.spawn(Node { align_self: AlignSelf::FlexEnd, ..row(10.0) }).with_children(|p| {
                        key(p, f, "E");
                        p.spawn(f.text("refermer", 21.0, 0x7a5c80));
                    });
                });
            })
            .id()
    });
}

fn question(p: &mut ChildSpawnerCommands, f: &Fonts, q: &Question) {
    p.spawn(f.big(&q.ask.title, 30.0, RED));
    p.spawn(f.text(&q.ask.text, 30.0, PLUM));
    if let Some(big) = &q.ask.big {
        let long = big.chars().count();
        p.spawn(f.big(big, if long > 26 { 38.0 } else { 58.0 }, PLUM));
    }
    let grid = Node { width: percent(100), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, ..default() };
    p.spawn(Node { column_gap: px(16), row_gap: px(16), ..grid }).with_children(|p| {
        for (k, o) in q.ask.options.iter().enumerate() {
            let mine = q.chosen == Some(k as u8);
            let node = Node { width: px(468), padding: UiRect::axes(px(16), px(9)), ..row(14.0) };
            p.spawn(panel(node, if mine { GOLD } else { SHADE }, 18.0)).with_children(|p| {
                key(p, f, &(k + 1).to_string());
                p.spawn(Node { flex_shrink: 1.0, ..default() }).with_children(|p| {
                    p.spawn(f.label(o, if o.chars().count() > 26 { 21.0 } else { 27.0 }, PLUM));
                });
            });
        }
    });
    let track = Node { width: percent(100), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() };
    p.spawn((track, BackgroundColor(hex(SHADE)))).with_children(|p| {
        let bar = Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(6)), ..default() };
        p.spawn((bar, BackgroundColor(hex(RED)), Bar(q.since, q.since + q.ask.seconds)));
    });
}

fn bars(time: Res<Time>, mut all: Query<(&Bar, &mut Node)>) {
    let now = time.elapsed_secs();
    for (b, mut node) in &mut all {
        node.width = percent(((b.1 - now) / (b.1 - b.0).max(0.1)).clamp(0.0, 1.0) * 100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_well() {
        assert_eq!(spaced(0), "0");
        assert_eq!(spaced(950), "950");
        assert_eq!(spaced(12345), "12 345");
        assert_eq!(spaced(1234567), "1 234 567");
        assert_eq!((rank(0), rank(1), rank(7)), ("1er".into(), "2e".into(), "8e".into()));
    }
}
