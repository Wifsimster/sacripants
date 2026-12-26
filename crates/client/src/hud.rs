//! L'interface en jeu : l'heure, les scores, ce qu'on peut faire ici, et ce qui vient d'arriver.
//! Chaque région est refaite seulement quand ce qu'elle montre change.

use std::collections::HashMap;

use arcade::Feat;
use bevy::prelude::*;
use game::play::{EVENING, MORNING};
use game::prizes::WORN;
use game::{
    Act, Ask, BodyId, Event, Find, FlashInfo, FlashKind, Fx, Heat, Item, Offer, PRIZES, Place, Places, PlayerId, PlayerInfo, Stage, Tier,
    View, Who, secrets,
};
use net::Status;

use crate::caps::cap;
use crate::casino::glint;
use crate::circuit::{self, lap_time};
use crate::controls::{Cap, Controls, Deed};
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
use crate::voice::Talk;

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
    /// Le tableau de bord du circuit.
    Race,
    Ask,
    Read,
    Lobby,
    Stuck,
    Sheet,
    /// La besace et le casino : la page, les jetons posés dessus, l'annonce, et la roulette vue de la salle.
    Casino,
    Chips,
    Call,
    Near,
    Gala,
    /// Combien de secondes avant la prochaine journée.
    Next,
    /// Les écrans : l'image, son meuble, ce qui bouge autour, et ce qui se passe dehors.
    Screen,
    Frame,
    Dash,
    Banner,
    /// Les messages écrits, la roue des phrases, le micro ouvert, et sa propre musique.
    Chat,
    Wheel,
    Micro,
    Song,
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
    /// La réponse visée à la manette.
    aim: usize,
}

/// Passe d'une réponse à l'autre : elles sont rangées deux par deux.
fn step_over(aim: usize, n: usize, way: IVec2) -> usize {
    let to = ivec2(aim as i32 % 2, aim as i32 / 2) + way;
    let k = to.y * 2 + to.x;
    if (0..2).contains(&to.x) && (0..n as i32).contains(&k) { k as usize } else { aim }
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
    pub sheet: Option<Sheet>,
    ask: Option<Question>,
    told: Option<Told>,
    read: Option<(String, String, f32)>,
    notice: Option<(String, f32)>,
    over: Option<(Vec<(String, u32, u32)>, String, f32, FlashKind)>,
    chased: Vec<Who>,
    /// E, F, le clic gauche, et la besace.
    pub offers: [Option<Offer>; 4],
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
            sheet: None,
            ask: None,
            told: None,
            read: None,
            notice: None,
            over: None,
            chased: vec![],
            offers: [const { None }; 4],
            zone: ("", -9.0),
            spade: None,
            calm: 0.0,
        }
    }
}

impl Hud {
    /// Quelqu'un nous court après.
    pub fn hunted(&self) -> bool {
        !self.chased.is_empty()
    }
    /// Le titre de la question qui attend sa réponse.
    pub fn asked(&self) -> Option<&str> {
        self.ask.as_ref().filter(|q| q.chosen.is_none()).map(|q| q.ask.title.as_str())
    }
    /// La page ouverte, pour savoir quand elle change ; 0 : aucune.
    pub fn page(&self) -> u8 {
        match &self.sheet {
            None => 0,
            Some(Sheet::Map) => 1,
            Some(Sheet::Dial(_)) => 2,
            Some(Sheet::Book(n)) => 3 + *n as u8,
            Some(Sheet::Bag) => 60,
            Some(Sheet::Table) => 61,
            Some(Sheet::Window) => 62,
            Some(Sheet::Slot(k)) => 70 + *k,
            Some(Sheet::Screen(k)) => 100 + *k,
        }
    }
    /// Un mot au milieu de l'écran, le temps de le lire.
    pub fn say(&mut self, text: &str, now: f32) {
        self.notice = Some((text.into(), now + 2.6 + text.chars().count() as f32 * 0.045));
    }
    /// La besace ou une page du casino est ouverte.
    pub fn plays(&self) -> bool {
        self.sheet.as_ref().is_some_and(Sheet::casino)
    }
    /// Il y a tant à faire ici que les gestes prennent toute la largeur : ce qui est dans les coins monte d'un cran.
    pub fn crowded(&self) -> bool {
        self.sheet.is_none() && self.offers.iter().flatten().count() > 2
    }
    /// Tout oublier.
    fn clear(&mut self) {
        (self.sheet, self.ask, self.told, self.read, self.notice, self.over) = (None, None, None, None, None, None);
        (self.offers, self.zone, self.spade) = ([const { None }; 4], ("", -9.0), None);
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
            .add_systems(PreUpdate, answer.after(crate::controls::read))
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
pub fn slide(fresh: bool, from: Vec2, tilt: f32) -> impl Bundle {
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
pub fn pinned(node: Node) -> Node {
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
    commands.spawn((Stack, node, GlobalZIndex(0), Pickable::IGNORE));
}

// ------------------------------------------------------------ ce qu'on apprend

fn hear(
    mut commands: Commands,
    time: Res<Time>,
    (party, fonts, menu, land, hero, talk): (Res<Party>, Res<Fonts>, Res<Menu>, Res<Land>, Res<Hero>, Res<Talk>),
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
            Event::Won { player, prize } => {
                let Some(lot) = PRIZES.get(*prize as usize) else { continue };
                if *player == me {
                    let keeps = (*prize as usize) < WORN;
                    let sub = if keeps { "À vous pour toujours, dans « Mon garnement » aussi." } else { lot.note };
                    toast(&format!("{} : {}", lot.tier.name(), lot.name), sub, 0, glint(lot.tier), true);
                } else if lot.tier >= Tier::Rare {
                    toast(&format!("{} gagne un lot : {}", party.name(*player), lot.name), "", 0, PAPER, false);
                }
            }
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
            Event::Mail { player, .. } if *player != me && !talk.mutes(&party, *player) => {
                toast(&format!("{} écrit sur le 3615 AMIS", party.name(*player)), "", 0, PAPER, false)
            }
            Event::Read { title, text } => hud.read = Some((title.clone(), text.clone(), now + 5.0 + text.chars().count() as f32 * 0.05)),
            Event::Ask(ask) => {
                (hud.ask, hud.told, hud.read) = (Some(Question { ask: ask.clone(), since: now, chosen: None, aim: 0 }), None, None);
            }
            Event::Unask => hud.ask = None,
            Event::Told { right, answer, why } => {
                hud.ask = None;
                hud.told = Some(Told { right: *right, answer: answer.clone(), why: why.clone(), until: now + 5.0 });
            }
            Event::FlashOver { kind, ranking, order, text } => {
                // Au Grand Prix, les villageois montent aussi sur le podium.
                let list = match kind {
                    FlashKind::GrandPrix => {
                        order.iter().filter_map(|b| circuit::racer(&party, *b)).map(|(name, color)| (name, color, 0)).collect()
                    }
                    _ => scores(&party, ranking),
                };
                hud.over = Some((list, text.clone(), now + 6.0, *kind));
            }
            Event::Lap { player, time, best, record } if *player == me => {
                let sub = match () {
                    _ if *record => "Le meilleur tour du jour !",
                    _ if *best => "Ton meilleur tour",
                    _ => "",
                };
                toast(&format!("Tour bouclé : {}", lap_time(*time)), sub, 0, if *record { GOLD } else { PAPER }, *record);
            }
            Event::Lap { player, time, record: true, .. } => {
                toast(&format!("{} : {} au tour", party.name(*player), lap_time(*time)), "Le meilleur tour du jour !", 0, PAPER, false);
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

fn expire(
    mut commands: Commands,
    (time, party, hud): (Res<Time>, Res<Party>, Res<Hud>),
    all: Query<(Entity, &Toast)>,
    stack: Query<&Children, With<Stack>>,
    mut pile: Query<(&mut GlobalZIndex, &mut Node), With<Stack>>,
) {
    // Un lot gagné se lit par-dessus la machine qui vient de le donner.
    if let Ok((mut z, mut node)) = pile.single_mut() {
        let (depth, top) = if hud.plays() { (6, px(24)) } else { (0, px(190)) };
        z.set_if_neq(GlobalZIndex(depth));
        if node.top != top {
            node.top = top;
        }
    }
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

/// Répond à la question posée. Passe avant tout le reste : le même appui ne doit ni faire sauter, ni rien attraper.
pub fn answer(time: Res<Time>, (party, menu): (Res<Party>, Res<Menu>), (mut controls, mut hud): (ResMut<Controls>, ResMut<Hud>)) {
    /// A sert aussi à sauter : une question qui nous surprend en plein bond n'a pas encore sa réponse.
    const SURPRISE: f32 = 0.6;
    let on = shown(&menu, &party) && hud.sheet.is_none() && !matches!(party.stage(), Some(Stage::Ceremony(_)));
    let Some(q) = hud.ask.as_mut().filter(|q| on && q.chosen.is_none()) else { return };
    let n = q.ask.options.len();
    // À la manette, la croix choisit et A répond.
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp, South};
    for (b, way) in [(DPadUp, IVec2::NEG_Y), (DPadDown, IVec2::Y), (DPadLeft, IVec2::NEG_X), (DPadRight, IVec2::X)] {
        if controls.pad_hit(b) {
            q.aim = step_over(q.aim, n, way);
        }
    }
    let sure = controls.pad_hit(South) && time.elapsed_secs() > q.since + SURPRISE;
    if let Some(k) = controls.number.map(usize::from).or(sure.then_some(q.aim)).filter(|k| *k < n) {
        q.chosen = Some(k as u8);
        party.act(Act::Answer(k as u8));
        controls.eat();
    }
}

/// Touches de l'interface, et ce qu'on peut faire là où l'on est.
pub fn decide(
    (time, podium): (Res<Time>, Res<Gala>),
    (mut controls, mut set): (ResMut<Controls>, ResMut<Settings>),
    (party, land, hero): (Res<Party>, Res<Land>, Res<Hero>),
    (mut menu, mut hud, mut focus): (ResMut<Menu>, ResMut<Hud>, ResMut<Focus>),
) {
    let hud = &mut *hud;
    let now = time.elapsed_secs();
    if matches!(hud.sheet, Some(Sheet::Screen(_))) {
        hud.calm = now + 1.2;
    }
    let on = shown(&menu, &party);
    let open = hud.sheet.is_some();
    let gala = matches!(party.stage(), Some(Stage::Ceremony(_)));
    if !on || gala {
        (hud.sheet, hud.offers) = (None, [const { None }; 4]);
    }
    if on
        && gala
        && party.host
        && podium.feast()
        && controls.hit(Deed::Ok)
        && let Some(day) = party.state.as_ref().map(|s| s.day)
    {
        party.act(Act::Skip(day));
    }
    if on && !gala {
        // Devant un écran, les mains sont à lui : un seul bouton le rend.
        let screen = matches!(hud.sheet, Some(Sheet::Screen(_)));
        let close = if screen { controls.hit(Deed::Leave) } else { controls.hit(Deed::Close) || controls.hit(Deed::Pause) };
        if hud.sheet.is_some() && close {
            hud.sheet = None;
            // Sinon le même bouton ferait autre chose dans la foulée.
            controls.eat();
        }
        let hit = |d: Deed| controls.hit(d);
        if hit(Deed::Book) && !screen {
            hud.sheet = if matches!(hud.sheet, Some(Sheet::Book(_))) { None } else { Some(Sheet::Book(0)) };
        }
        if hit(Deed::Map) && !screen {
            hud.sheet = if matches!(hud.sheet, Some(Sheet::Map)) { None } else { Some(Sheet::Map) };
        }
        // À la manette, la même flèche choisit dans la page : c'est B qui la referme.
        let shut = hit(Deed::Bag) && !controls.pad && matches!(hud.sheet, Some(Sheet::Bag));
        if shut {
            hud.sheet = None;
        }
        if let Some(Sheet::Book(page)) = &mut hud.sheet {
            let step = (hit(Deed::Next) || hit(Deed::Right)) as usize + (PAGES - 1) * (hit(Deed::Prev) || hit(Deed::Left)) as usize;
            *page = (*page + step) % PAGES;
        }
        if party.host && party.stage() == Some(&Stage::Lobby) && hud.sheet.is_none() && now > hud.calm {
            if hit(Deed::Begin) {
                party.act(Act::Start(set.minutes));
            }
            if hit(Deed::Length) {
                set.longer();
                set.save();
            }
        }
        look_for_offers(hud, &party, &land, &hero);
        if hud.sheet.is_none() {
            if hit(Deed::Use) {
                if hud.read.take().is_none()
                    && let Some(o) = &hud.offers[0]
                {
                    match &o.act {
                        // On s'assoit ici ; l'hôte ne s'en mêle qu'à la première mise.
                        Act::Use(Place::Table) => hud.sheet = Some(Sheet::Table),
                        Act::Use(Place::Slot(k)) => hud.sheet = Some(Sheet::Slot(*k)),
                        Act::Use(Place::Window) => hud.sheet = Some(Sheet::Window),
                        // Le cadran s'ouvre ici ; l'hôte ne s'en mêle qu'une fois l'adresse composée.
                        Act::Use(Place::Desk(k)) => {
                            hud.sheet = party.state.as_ref().map(|s| Sheet::Dial(Dial::open(*k, &s.fixtures)));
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
            } else if hit(Deed::More)
                && let Some(o) = &hud.offers[1]
            {
                match &o.act {
                    Act::Tune(radio, _) => menu.tune(*radio),
                    act => party.act(act.clone()),
                }
            } else if hit(Deed::Bag) && !shut && !(controls.pad && hud.ask.as_ref().is_some_and(|q| q.chosen.is_none())) {
                // Les mains pleines, on range ; sinon, on regarde ce que l'on a.
                match &hud.offers[3] {
                    Some(o) => party.act(o.act.clone()),
                    None => hud.sheet = Some(Sheet::Bag),
                }
            }
        }
        // On ne joue ni de loin, ni dans les bras de quelqu'un.
        if hud.plays() {
            let place = match hud.sheet {
                Some(Sheet::Table) => Some(Place::Table),
                Some(Sheet::Slot(k)) => Some(Place::Slot(k)),
                Some(Sheet::Window) => Some(Place::Window),
                _ => None,
            };
            let spot = place.and_then(|p| hud.places.at(p, &land.0, 0));
            let far = spot.is_some_and(|(at, reach)| hero.walker.at.xz().distance(at.xz()) > reach + 0.5);
            if far || hero.stun > 0.0 || party.me().is_some_and(|m| m.by.is_some()) {
                hud.sheet = None;
                hud.say("Eh ! On jouait, là !", now);
            }
        }
        // On ne compose rien à distance, ni une fois l'anneau en marche.
        if let Some(Sheet::Dial(d)) = &hud.sheet
            && (!hud.offers[0].as_ref().is_some_and(|o| o.act == Act::Use(Place::Desk(d.desk)))
                || party.state.as_ref().is_some_and(|s| s.fixtures.barred(d.desk).is_some() != d.code))
        {
            hud.sheet = None;
        }
    }
    if hud.sheet.is_some() && !open {
        controls.forget();
    }
    let want = Focus {
        busy: hud.sheet.is_some(),
        pointer: matches!(hud.sheet, Some(Sheet::Dial(_) | Sheet::Screen(_))) || hud.plays(),
        asked: hud.ask.as_ref().is_some_and(|q| q.chosen.is_none()),
    };
    if *focus != want {
        *focus = want;
    }
}

fn look_for_offers(hud: &mut Hud, party: &Party, land: &Land, hero: &Hero) {
    let Some(state) = party.state.as_ref() else { return };
    let bodies = |id: BodyId| party.at(id).map(|p| p.at);
    let view = View {
        island: &land.0,
        places: &hud.places,
        state,
        me: party.me,
        at: hero.walker.at,
        yaw: hero.walker.yaw,
        now: party.clock() as f32,
        bodies: &bodies,
    };
    let mut all = if hero.stun > 0.0 { vec![] } else { game::offers(&view) };
    let mut first = |k: game::Key| all.iter().position(|o| o.key == k).map(|n| all.remove(n));
    hud.offers = [first(game::Key::Use), first(game::Key::More), first(game::Key::Tool), first(game::Key::Bag)];
}

// ------------------------------------------------------------ les coins

fn corners(
    mut commands: Commands,
    (party, menu, fonts, hero, rod): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Hero>, Res<Rod>),
    (hud, set, controls): (Res<Hud>, Res<Settings>, Res<Controls>),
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
    // Aux pages du casino, la bourse est déjà écrite en grand.
    let me = party.me().filter(|_| on && day.is_some() && !hud.plays());
    let lift = if hud.crowded() { 134.0 } else { 34.0 };
    let pockets = me.map(|m| (m.purse, m.snow as u16, m.worms as u16, m.bag.len())).filter(|m| *m != (0, 0, 0, 0));
    regions.keep(&mut commands, Slot::Pockets, pockets.map(|p| format!("{p:?}{lift}")), |commands, fresh| {
        let node = Node { right: px(38), bottom: px(lift), ..row(16.0) };
        commands
            .spawn((pinned(node), slide(fresh, vec2(0.0, 200.0), 0.0), Pickable::IGNORE))
            .with_children(|p| {
                let (purse, snow, worms, bag) = pockets.unwrap_or_default();
                if bag > 0 {
                    p.spawn(panel(Node { padding: UiRect::axes(px(16), px(8)), ..row(10.0) }, PAPER, 20.0)).with_children(|p| {
                        cap(p, Cap::Of(Deed::Bag));
                        p.spawn(f.big(&bag.to_string(), 34.0, PLUM));
                        p.spawn(f.text("dans la besace", 19.0, PLUM));
                    });
                }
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
        format!("{names}{}{}{}{:?}", controls.pad, set.minutes, party.code, party.status.as_ref().map(std::mem::discriminant))
    });
    regions.keep(&mut commands, Slot::Lobby, lobby, |commands, fresh| welcome(commands, f, &party, &set, controls.pad, fresh));
}

pub fn dot(p: &mut ChildSpawnerCommands, color: u32, size: f32) {
    p.spawn((
        Node { width: px(size), height: px(size), border: px(3).all(), border_radius: BorderRadius::all(px(size / 2.0)), ..default() },
        BackgroundColor(hex(color)),
        BorderColor::all(hex(PLUM)),
        Pickable::IGNORE,
    ));
}

fn welcome(commands: &mut Commands, f: &Fonts, party: &Party, set: &Settings, pad: bool, fresh: bool) -> Entity {
    let node = Node { left: px(44), top: px(150), width: px(560), padding: px(32).all(), ..column(15.0) };
    commands
        .spawn((panel(pinned(node), PAPER, 34.0), slide(fresh, vec2(-800.0, 0.0), -0.8)))
        .with_children(|p| {
            let again = party.state.as_ref().is_some_and(|s| s.day > 0);
            p.spawn(f.label(if again { "On remet ça ?" } else { "Avant la bêtise" }, 46.0, RED));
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
                // À la manette, les deux se trouvent dans le menu.
                let how = if pad { [Cap::Of(Deed::Pause); 2] } else { [Cap::Of(Deed::Length), Cap::Of(Deed::Begin)] };
                for (k, what, color) in [(how[0], set.day().as_str(), PLUM), (how[1], "C'est parti !", RED)] {
                    p.spawn(row(14.0)).with_children(|p| {
                        cap(p, k);
                        p.spawn(f.label(what, 28.0, color));
                    });
                }
            } else {
                p.spawn(f.label("L'hôte donnera le départ.", 28.0, RED));
            }
            p.spawn(f.text(
                if set.minutes == 0 && party.host {
                    "Pas de podium : on joue tant qu'on veut."
                } else {
                    "Podium le soir, et l'on repart quand vous voulez. En attendant, l'île est à vous."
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
    (hud, controls): (Res<Hud>, Res<Controls>),
    mut regions: ResMut<Regions>,
) {
    let on = shown(&menu, &party) && !matches!(party.stage(), Some(Stage::Ceremony(_)));
    let clear = on && hud.sheet.is_none();
    let now = time.elapsed_secs();
    let f = &*fonts;
    let state = party.state.as_ref().filter(|_| on);

    // Le défi éclair du moment. De l'autre côté de la pierre noire, on n'en est pas : il se joue sans nous.
    let ours = clear && !world::beyond::away(hero.walker.at);
    let flash = state.and_then(|s| s.flash.as_ref()).filter(|_| ours);
    // Le Grand Prix a son propre tableau, en bas à droite.
    let counts = |x: &FlashInfo| !matches!(x.kind, FlashKind::Quiz | FlashKind::GrandPrix) && x.scores.iter().any(|s| s.1 > 0);
    let start = circuit::start(&party);
    let text = flash.map(|x| format!("{}{}{}{:?}{start:?}", x.title, x.text, x.red, counts(x).then_some(&x.scores)));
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
                    match start {
                        Some(start) => circuit::lamps(p, f, start),
                        None => _ = p.spawn(f.text(&x.text, 24.0, 0xfff2dc)),
                    }
                    if counts(x) {
                        // De longs prénoms passent à la ligne plutôt que de sortir du bandeau.
                        let line =
                            Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, row_gap: px(10), ..row(14.0) };
                        p.spawn(line).with_children(|p| podium_line(p, f, &scores(&party, &x.scores), 3, x.kind));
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
    let herald = state.and_then(|s| s.herald).filter(|_| ours && flash.is_none());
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

    let over = hud.over.as_ref().filter(|_| ours && flash.is_none() && herald.is_none());
    regions.keep(&mut commands, Slot::Over, over.map(|o| format!("{o:?}")), |commands, _| {
        commands
            .spawn(strip(Node { top: px(24), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(30), px(14)), align_items: AlignItems::Center, ..column(8.0) };
                p.spawn((panel(node, GOLD, 26.0), slide(true, vec2(0.0, -300.0), 0.0))).with_children(|p| {
                    let Some((ranking, text, _, kind)) = over else { return };
                    p.spawn(f.big(text, 32.0, PLUM));
                    p.spawn(row(26.0)).with_children(|p| podium_line(p, f, ranking, 3, *kind));
                });
            })
            .id()
    });

    // Un mot du jeu.
    // Pendant qu'on joue au casino, il se range tout en haut, à la place du bandeau des défis quand il n'y en a pas.
    let banner = party.state.as_ref().is_some_and(|s| s.herald.is_some() || s.flash.is_some());
    let notice = hud.notice.as_ref().filter(|_| clear || on && hud.plays() && !banner);
    // … et entre les bêtises du coin gauche et le tableau du coin droit.
    let (top, padding) =
        if hud.plays() { (px(14), UiRect { left: px(640), right: px(300), ..default() }) } else { (percent(23), default()) };
    regions.keep(&mut commands, Slot::Notice, notice.map(|n| format!("{}{top:?}", n.0)), |commands, _| {
        commands
            .spawn((strip(Node { top, padding, ..default() }), GlobalZIndex(7)))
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
    let [first, more, tool, bag] = &hud.offers;
    // Le clic gauche fait déjà la même chose que F : une bulle suffit.
    let more = more.as_ref().filter(|m| tool.as_ref().is_none_or(|t| t.act != m.act));
    let hands = party.me().filter(|m| !m.rod && m.seat.is_none() && m.by.is_none());
    let throw = hands.and_then(|m| match tool {
        _ if m.hold.is_none() && m.carry.is_none() && m.snow > 0 => Some((Deed::Aim, "Lancer une boule de neige")),
        _ if m.hold.is_none() => None,
        Some(_) => Some((Deed::Aim, "Lancer")),
        None => Some((Deed::Hit, "Lancer")),
    });
    let what = |d: Deed, o: Option<&'_ Offer>| o.map(|o| (Cap::Of(d), o.label.clone()));
    let all = [
        what(Deed::Use, first.as_ref()),
        what(Deed::More, more),
        what(Deed::Hit, tool.as_ref()),
        throw.map(|(d, label)| (Cap::Of(d), label.to_string())),
        what(Deed::Bag, bag.as_ref()),
    ];
    let labels: Vec<_> = all.into_iter().flatten().filter(|_| quiet).collect();
    regions.keep(&mut commands, Slot::Offers, (!labels.is_empty()).then(|| format!("{labels:?}")), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(62), ..default() }))
            .with_children(|p| {
                let line = Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, row_gap: px(12), ..row(18.0) };
                p.spawn((line, Pickable::IGNORE)).with_children(|p| {
                    for (k, label) in &labels {
                        p.spawn(panel(Node { padding: UiRect::axes(px(20), px(9)), ..row(14.0) }, PAPER, 22.0)).with_children(|p| {
                            cap(p, *k);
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
    let low = flash.map(counts);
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
    let stuck = me.and_then(|m| {
        let (jump, hit) = (controls.name(Deed::Jump), controls.name(Deed::Hit));
        let two = |a: Deed, b: Deed, stick: &str| {
            if controls.pad { stick.to_string() } else { format!("{} et {}", controls.name(a), controls.name(b)) }
        };
        Some(match () {
            _ if m.by.is_some() => format!("On vous porte ! Martelez {jump} pour vous débattre."),
            _ if m.fx == Some(Fx::Snowman) => "Te voilà bonhomme de neige. Patience, ça fond.".into(),
            _ if matches!(m.seat, Some(game::Seat::Swing(_))) => {
                let push = two(Deed::Ahead, Deed::Back, "Le stick, d'avant en arrière,");
                format!("{push} en rythme pour prendre de l'élan, {jump} pour sauter.")
            }
            _ if m.seat == Some(game::Seat::Sled) => {
                format!("{} pour tourner, {jump} pour bondir.", two(Deed::Left, Deed::Right, "Le stick"))
            }
            _ if hero.drive.is_some() && now - hero.since < 9.0 => {
                let kart = m.ride.and_then(|r| state?.prop(r)).is_some_and(|p| p.item == Item::Kart);
                let verb = if kart { "conduire" } else { "pédaler et tourner" };
                let steer = if controls.pad {
                    format!("Le stick pour {verb}")
                } else {
                    let keys = [Deed::Ahead, Deed::Left, Deed::Back, Deed::Right].map(|d| controls.name(d));
                    format!("{} pour {verb}", keys.join(" "))
                };
                if kart {
                    format!("{steer}. Garde {jump} dans un virage pour déraper, lâche pour le turbo.")
                } else {
                    format!("{steer}, {jump} pour sauter, {} pour sonner.", controls.name(Deed::More))
                }
            }
            _ if matches!(m.seat, Some(game::Seat::Rack(_))) => format!("Accroche-toi ! {jump} pour sauter en marche."),
            _ if m.fx == Some(Fx::Woozy) => "Tout tangue. Ce champignon n'était pas une bonne idée.".into(),
            _ if m.fx == Some(Fx::Starry) && !hero.walker.grounded => "Des étoiles plein les yeux, et plus rien ne pèse.".into(),
            _ if rod.fight.is_some() => return None,
            _ if rod.bites(m.id) => format!("ÇA MORD ! {hit} !"),
            _ if m.line.is_some_and(|l| l.pull == game::Pull::Wait) => "Attends que le bouchon plonge…".into(),
            _ if m.line.is_some() => return None,
            _ if m.rod && rod.charge.is_none() => format!("Garde « {hit} » enfoncé pour viser, lâche pour lancer."),
            _ if m.hold.and_then(|h| state?.prop(h)).is_some_and(|p| p.item.lifts()) && !hero.walker.grounded => {
                format!("Garde « {jump} » enfoncé pour planer.")
            }
            _ => return None,
        })
    });
    regions.keep(&mut commands, Slot::Stuck, stuck.clone(), |commands, _| {
        commands
            .spawn(strip(Node { bottom: px(206), ..default() }))
            .with_children(|p| {
                let node = Node { padding: UiRect::axes(px(26), px(9)), border_radius: BorderRadius::all(px(22)), ..default() };
                p.spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.82)))).with_children(|p| {
                    p.spawn(f.big(stuck.as_deref().unwrap_or(""), 28.0, 0xfff8e2));
                });
            })
            .id()
    });
}

/// Prénom, couleur et points de chacun.
fn scores(party: &Party, list: &[(PlayerId, u32)]) -> Vec<(String, u32, u32)> {
    let one = |(id, n): &(PlayerId, u32)| {
        let p = party.state.as_ref()?.player(*id)?;
        Some((p.name.clone(), paint(p), *n))
    };
    list.iter().filter_map(one).collect()
}

/// « 1er Lila 12   2e Milo 9 »
fn podium_line(p: &mut ChildSpawnerCommands, f: &Fonts, list: &[(String, u32, u32)], most: usize, kind: FlashKind) {
    for (k, (name, color, n)) in list.iter().take(most).enumerate() {
        p.spawn(panel(Node { padding: UiRect::axes(px(12), px(4)), ..row(9.0) }, PAPER, 15.0)).with_children(|p| {
            p.spawn(f.big(&rank(k), 20.0, RED));
            dot(p, *color, 18.0);
            p.spawn(f.big(name, 22.0, PLUM));
            match kind {
                // Une place se passe de points.
                FlashKind::GrandPrix => {}
                FlashKind::Fishing => _ = p.spawn(f.big(&format!("{n} cm"), 24.0, PLUM)),
                _ => _ = p.spawn(f.big(&n.to_string(), 24.0, PLUM)),
            }
        });
    }
}

// ------------------------------------------------------------ questions et lectures

fn words(
    mut commands: Commands,
    (party, menu, fonts): (Res<Party>, Res<Menu>, Res<Fonts>),
    (hud, controls): (Res<Hud>, Res<Controls>),
    mut regions: ResMut<Regions>,
) {
    let on = shown(&menu, &party) && hud.sheet.is_none();
    let f = &*fonts;
    let ask = hud.ask.as_ref().filter(|_| on);
    let told = hud.told.as_ref().filter(|_| on && ask.is_none());
    let want = match (ask, told) {
        (Some(q), _) => Some(format!("{}{:?}{:?}", q.ask.text, q.chosen, controls.pad.then_some(q.aim))),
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
                        question(p, f, q, controls.pad);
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
                        cap(p, Cap::Of(Deed::Use));
                        p.spawn(f.text("refermer", 21.0, 0x7a5c80));
                    });
                });
            })
            .id()
    });
}

fn question(p: &mut ChildSpawnerCommands, f: &Fonts, q: &Question, pad: bool) {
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
            let aimed = pad && q.chosen.is_none() && q.aim == k;
            let node = Node { width: px(468), padding: UiRect::axes(px(16), px(9)), ..row(14.0) };
            p.spawn(panel(
                node,
                if mine {
                    GOLD
                } else if aimed {
                    0xffe39a
                } else {
                    SHADE
                },
                18.0,
            ))
            .with_children(|p| {
                match pad {
                    true if aimed => cap(p, Cap::Button(GamepadButton::South)),
                    true => dot(p, PAPER, 26.0),
                    false => key(p, f, &(k + 1).to_string()),
                }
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
    fn the_cross_walks_over_the_answers() {
        // Cinq réponses : deux, deux, une.
        let go = |aim, x, y| step_over(aim, 5, ivec2(x, y));
        assert_eq!((go(0, 1, 0), go(0, 0, 1), go(3, -1, 0), go(2, 0, 1)), (1, 2, 2, 4));
        assert_eq!((go(0, -1, 0), go(0, 0, -1), go(1, 1, 0), go(4, 1, 0), go(3, 0, 1)), (0, 0, 1, 4, 3), "au bord, on reste");
    }

    /// A sert à sauter et à répondre : jamais les deux, et jamais avant d'avoir pu lire.
    #[test]
    fn one_press_answers_and_nothing_else() {
        use crate::controls::wires::Desk;
        let island = std::sync::Arc::new(world::Island::new());
        let mut game = game::Game::new(island.clone(), 1);
        game.join("Lila", default(), [1; 16]).unwrap();
        let mut d = Desk::new();
        d.app.insert_resource(Land(island)).init_resource::<Party>().init_resource::<Menu>().init_resource::<Hud>();
        d.app.world_mut().resource_mut::<Party>().state = Some(game.state());
        d.app.world_mut().resource_mut::<Menu>().page = Page::Play;
        d.app.add_systems(PreUpdate, answer.after(crate::controls::read));
        let since = d.app.world().resource::<Time>().elapsed_secs();
        let ask = Ask { title: "Essai".into(), text: "2 + 2 ?".into(), big: None, options: vec!["3".into(), "4".into()], seconds: 16.0 };
        d.app.world_mut().resource_mut::<Hud>().ask = Some(Question { ask, since, chosen: None, aim: 0 });
        let said = |d: &Desk| d.app.world().resource::<Hud>().ask.as_ref().map(|q| (q.chosen, q.aim));
        let (pad, a, right) = (d.pad, GamepadButton::South, GamepadButton::DPadRight);

        // La question tombe en plein bond : on saute, on ne répond pas.
        d.button(pad, a, true);
        assert!(d.now().hit(Deed::Jump) && said(&d) == Some((None, 0)));
        d.wait(60);
        assert_eq!(said(&d), Some((None, 0)), "tenir A ne répond pas non plus");
        d.button(pad, a, false);

        // Le carnet la cache : rien ne la touche.
        d.app.world_mut().resource_mut::<Hud>().sheet = Some(Sheet::Book(0));
        for b in [right, a] {
            d.button(pad, b, true);
            d.button(pad, b, false);
        }
        assert_eq!(said(&d), Some((None, 0)));
        d.app.world_mut().resource_mut::<Hud>().sheet = None;

        d.button(pad, right, true);
        d.button(pad, a, true);
        assert_eq!(said(&d), Some((Some(1), 1)));
        assert!(!d.now().hit(Deed::Jump) && !d.now().pad_any(), "l'appui a servi");
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!(spaced(0), "0");
        assert_eq!(spaced(950), "950");
        assert_eq!(spaced(12345), "12 345");
        assert_eq!(spaced(1234567), "1 234 567");
        assert_eq!((rank(0), rank(1), rank(7)), ("1er".into(), "2e".into(), "8e".into()));
    }
}
