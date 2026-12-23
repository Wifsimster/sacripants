//! Les pages qu'on ouvre en jeu : le carnet de bêtises, la carte de l'île et le cadran de l'anneau.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui_widgets::Activate;
use game::{Act, BodyId, CODE, FISH, Fish, Fixtures, PRANKS, PRIZES, PlayerInfo, State, secrets};
use world::Island;
use world::island::{CAVE, DEEP as BELOW, ROOM};
use world::lift::STATIONS;
use world::noise::smooth;
use world::secrets::Kind;
use world::signs::{ADDRESS, HOME, signs};
use world::whispers::{self, WHISPERS};

use crate::caps::cap;
use crate::casino::{glint, picture};
use crate::circuit::lap_time;
use crate::controls::{Cap, Deed};
use crate::hud::{Hud, Regions, Slot, dot, paint, panel, shown};
use crate::look::Land;
use crate::menu::Menu;
use crate::party::Party;
use crate::rod::tint;
use crate::settings::Settings;
use crate::stroll::Hero;
use crate::ui::{DEEP, Face, Fonts, GOLD, Motion, PAPER, PLUM, RED, SHADE, button, column, hex, plural, row};

/// Le cadran ouvert : à quel pupitre, et les signes déjà choisis.
#[derive(Clone, PartialEq, Debug)]
pub struct Dial {
    pub desk: u8,
    pub signs: Vec<u8>,
    /// L'anneau est ouvert, mais l'iris d'en face est fermé : on envoie un code, plus court.
    pub code: bool,
}

impl Dial {
    /// Une adresse qui a déjà servi se recompose toute seule. Celle que l'on n'a pas encore trouvée ne se montre pas.
    pub fn open(desk: u8, fix: &Fixtures) -> Self {
        let code = fix.barred(desk).is_some();
        let signs = [false, true].into_iter().filter(|far| !code && fix.known[usize::from(*far)]).map(|far| address(fix, far)).next();
        Self { desk, signs: signs.unwrap_or_default(), code }
    }
    /// Combien de signes attend le dôme.
    fn whole(&self) -> usize {
        if self.code { CODE } else { ADDRESS + 1 }
    }
}

/// Les sept signes de l'adresse des stèles, ou de celle des murmures.
fn address(fix: &Fixtures, far: bool) -> Vec<u8> {
    if far { fix.far } else { fix.address }.into_iter().chain([HOME]).collect()
}

#[derive(Clone, PartialEq, Debug)]
pub enum Sheet {
    /// Le carnet, et sa page.
    Book(usize),
    Map,
    Dial(Dial),
    /// La borne, le Minitel ou le cube, en plein écran, par leur numéro : `screens` s'en occupe.
    Screen(u8),
    /// La besace, la roulette, une machine à sous et la vitrine : `casino` s'en occupe.
    Bag,
    Table,
    Slot(u8),
    Window,
}

impl Sheet {
    pub fn casino(&self) -> bool {
        matches!(self, Sheet::Bag | Sheet::Table | Sheet::Slot(_) | Sheet::Window)
    }
}

/// Pages de bêtises dans le carnet ; puis viennent les clins d'œil, la pêche et les lots.
const PLAYS: usize = 2;
pub const PAGES: usize = PLAYS + 4;

/// Ce que fait un bouton du cadran.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Press {
    Sign(u8),
    Rub,
    Dome,
    /// Reprend une adresse qui a déjà servi : la seconde, si vrai.
    Known(bool),
}

/// Le nom du signe que l'on survole.
#[derive(Component)]
struct Named;

/// L'île vue d'en haut, peinte une fois au démarrage.
#[derive(Resource)]
struct Chart(Handle<Image>);

/// Un repère mobile sur la carte.
#[derive(Component)]
enum Mark {
    Me,
    Friend(BodyId),
}

pub struct PagesPlugin;

impl Plugin for PagesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, draw_chart)
            .add_systems(Update, (sheets, follow_marks, hover).chain().after(crate::menu::escape))
            .add_observer(press);
    }
}

// ------------------------------------------------------------ le cadran

fn press(e: On<Activate>, all: Query<&Press>, party: Res<Party>, mut hud: ResMut<Hud>) {
    let Ok(what) = all.get(e.entity) else { return };
    let Some(Sheet::Dial(d)) = &mut hud.sheet else { return };
    match *what {
        Press::Sign(k) => {
            // Un signe ne sert qu'une fois ; un second appui le retire.
            match d.signs.iter().position(|s| *s == k) {
                Some(n) => {
                    d.signs.remove(n);
                }
                None if d.signs.len() < d.whole() => d.signs.push(k),
                None => {}
            }
        }
        Press::Rub => {
            d.signs.pop();
        }
        Press::Dome => {
            let (desk, signs) = (d.desk, d.signs.as_slice());
            let act = if d.code {
                signs.try_into().ok().map(|signs| Act::Code { desk, signs })
            } else {
                signs.try_into().ok().map(|signs| Act::Dial { desk, signs })
            };
            if let Some(act) = act {
                party.act(act);
                hud.sheet = None;
            }
        }
        Press::Known(far) => {
            if let Some(s) = &party.state {
                d.signs = address(&s.fixtures, far);
            }
        }
    }
}

/// Un signe dessiné d'étoile en étoile.
fn glyph(p: &mut ChildSpawnerCommands, sign: u8, size: f32, color: u32) {
    p.spawn((Node { width: px(size), height: px(size), ..default() }, Pickable::IGNORE)).with_children(|p| {
        let on = |v: Vec2| vec2(v.x + 1.0, 1.0 - v.y) * size / 2.0;
        let thick = (size / 17.0).max(2.0);
        for line in &signs()[sign as usize % signs().len()].lines {
            for w in line.windows(2) {
                let (a, b) = (on(w[0]), on(w[1]));
                let (mid, gap) = ((a + b) / 2.0, b - a);
                let long = gap.length() + thick;
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(mid.x - long / 2.0),
                        top: px(mid.y - thick / 2.0),
                        width: px(long),
                        height: px(thick),
                        border_radius: BorderRadius::all(px(thick / 2.0)),
                        ..default()
                    },
                    BackgroundColor(hex(color)),
                    UiTransform::from_rotation(Rot2::radians(gap.y.atan2(gap.x))),
                    Pickable::IGNORE,
                ));
            }
        }
    });
}

fn dial(p: &mut ChildSpawnerCommands, f: &Fonts, d: &Dial, state: &State) {
    const SIDE: f32 = 880.0;
    const STONE: u32 = 0x6d6f80;
    let fix = &state.fixtures;
    let ring = Node { width: px(SIDE), height: px(SIDE), ..default() };
    p.spawn(panel(ring, 0x3c3e4c, SIDE / 2.0)).with_children(|p| {
        // Deux couronnes de touches : vingt-deux dehors, dix-sept dedans.
        for k in 0..39_u8 {
            let (n, of, r) = if k < 22 { (k, 22.0, 378.0) } else { (k - 22, 17.0, 268.0) };
            let a = n as f32 / of * TAU;
            let at = vec2(a.sin(), -a.cos()) * r + SIDE / 2.0 - 4.0;
            let chosen = d.signs.contains(&k);
            let size = 88.0;
            let node = Node {
                position_type: PositionType::Absolute,
                left: px(at.x - size / 2.0),
                top: px(at.y - size / 2.0),
                width: px(size),
                height: px(size),
                ..default()
            };
            let face = if chosen { Face(GOLD, GOLD) } else { Face(STONE, 0x9a9cb0) };
            p.spawn(button(node, face, 22.0, k as usize, Motion::settled(0.0), Press::Sign(k)))
                .with_children(|p| glyph(p, k, 54.0, if chosen { PLUM } else { 0xf4ecd8 }));
        }
        // Le dôme rouge, qui ne s'allume qu'avec tous ses signes.
        let (n, whole) = (d.signs.len(), d.whole());
        let full = n == whole;
        let size = 270.0;
        let node = Node {
            position_type: PositionType::Absolute,
            left: px((SIDE - size) / 2.0 - 4.0),
            top: px((SIDE - size) / 2.0 - 4.0),
            width: px(size),
            height: px(size),
            ..default()
        };
        let face = if full { Face(0xff4a2e, 0xff7a4a) } else { Face(0x7a2a2a, 0x7a2a2a) };
        p.spawn(button(node, face, size / 2.0, 39, Motion::settled(0.0), Press::Dome)).with_children(|p| {
            let text = if !full { format!("{n} / {whole}") } else { if d.code { "ENVOYER" } else { "ACTIVER" }.into() };
            p.spawn(f.big(&text, 46.0, if full { 0xffffff } else { 0xe0a8a0 }));
        });
    });
    p.spawn(panel(Node { width: px(640), padding: px(32).all(), ..column(18.0) }, PAPER, 34.0)).with_children(|p| {
        let (title, help, line) = if d.code {
            (
                "Le code de l'iris",
                "L'anneau est ouvert, mais en face, quelqu'un a fermé l'iris. Trois signes le rouvrent. Ils flottent au-dessus du \
                 pupitre de là-bas : demandez-les gentiment, ou criez.",
                "Le code",
            )
        } else {
            (
                "Le cadran de l'anneau",
                "Six signes dans l'ordre, puis le point d'origine : l'île elle-même. Six stèles sont cachées dehors, et leurs points \
                 donnent le rang.",
                "L'adresse",
            )
        };
        p.spawn(f.label(title, 44.0, RED));
        p.spawn(f.text(help, 23.0, PLUM));
        p.spawn(f.label(line, 29.0, PLUM));
        p.spawn(row(8.0)).with_children(|p| {
            for k in 0..d.whole() {
                let node = Node { width: px(74), height: px(82), justify_content: JustifyContent::Center, ..row(0.0) };
                p.spawn(panel(node, if k < d.signs.len() { GOLD } else { SHADE }, 14.0)).with_children(|p| {
                    if let Some(s) = d.signs.get(k) {
                        glyph(p, *s, 48.0, PLUM);
                    }
                });
            }
        });
        if !d.code {
            stones(p, f, fix);
        }
        p.spawn(Node { height: px(36), ..default() }).with_children(|p| {
            p.spawn((f.label("", 28.0, 0x7a5c80), Named));
        });
        p.spawn(row(16.0)).with_children(|p| {
            let node = Node { padding: UiRect::axes(px(26), px(8)), ..default() };
            p.spawn(button(node, Face(SHADE, GOLD), 20.0, 40, Motion::settled(0.0), Press::Rub)).with_children(|p| {
                p.spawn(f.big("Effacer", 28.0, PLUM));
            });
            cap(p, Cap::Of(Deed::Close));
            p.spawn(f.text("refermer", 23.0, PLUM));
        });
    });
}

/// Ce que l'on sait déjà : les signes relevés sur les stèles, et les adresses qui ont servi.
fn stones(p: &mut ChildSpawnerCommands, f: &Fonts, fix: &Fixtures) {
    p.spawn(f.label(&format!("Signes relevés : {} sur 6", fix.signs.count_ones()), 29.0, PLUM));
    p.spawn(row(8.0)).with_children(|p| {
        for k in 0..6 {
            let node = Node { width: px(74), height: px(104), align_items: AlignItems::Center, padding: px(4).all(), ..column(4.0) };
            let got = fix.signs & (1 << k) != 0;
            p.spawn(panel(node, if got { 0xbfe6f5 } else { SHADE }, 14.0)).with_children(|p| {
                if got {
                    glyph(p, fix.address[k], 46.0, PLUM);
                } else {
                    p.spawn(f.big("?", 40.0, 0xb79f7a));
                }
                p.spawn(f.big(&format!("n° {}", k + 1), 18.0, PLUM));
            });
        }
        let node = Node { width: px(74), height: px(104), align_items: AlignItems::Center, padding: px(4).all(), ..column(4.0) };
        p.spawn(panel(node, 0xffe0b0, 14.0)).with_children(|p| {
            glyph(p, HOME, 46.0, RED);
            p.spawn(f.big("l'île", 18.0, RED));
        });
    });
    let again = [(false, "Adresse des stèles"), (true, "Adresse murmurée")];
    p.spawn(row(12.0)).with_children(|p| {
        for (k, (far, name)) in again.into_iter().enumerate().filter(|(k, _)| fix.known[*k]) {
            let node = Node { padding: UiRect::axes(px(20), px(6)), ..default() };
            p.spawn(button(node, Face(SHADE, GOLD), 18.0, 41 + k, Motion::settled(0.0), Press::Known(far))).with_children(|p| {
                p.spawn(f.big(name, 23.0, PLUM));
            });
        }
    });
}

fn hover(all: Query<(&Hovered, &Press)>, mut named: Query<&mut Text, With<Named>>) {
    let Ok(mut text) = named.single_mut() else { return };
    let sign = all.iter().find(|(h, _)| h.get()).and_then(|(_, p)| if let Press::Sign(k) = p { Some(*k) } else { None });
    let now = sign.map_or("", |k| signs()[k as usize].name);
    if text.0 != now {
        text.0 = now.into();
    }
}

// ------------------------------------------------------------ le carnet

const WINKS: usize = PLAYS;
const MURMURS: usize = PLAYS + 1;
const CATCHES: usize = PLAYS + 2;

const KINDS: [(Kind, u32); 5] =
    [(Kind::SciFi, 0x4f86c6), (Kind::Film, 0xe4572e), (Kind::Game, 0x76b041), (Kind::Manga, 0xe06aa0), (Kind::Retro, 0xa56cc1)];

fn book(p: &mut ChildSpawnerCommands, f: &Fonts, page: usize, me: &PlayerInfo, fix: &Fixtures, set: &Settings) {
    let catches = &set.catches;
    let node = Node { width: px(1700), height: px(990), padding: UiRect::axes(px(44), px(26)), ..column(10.0) };
    p.spawn((panel(node, PAPER, 36.0), Motion::settled(-0.4), UiTransform::IDENTITY)).with_children(|p| {
        let done = me.pranks.count_ones();
        let seen = me.secrets.count_ones();
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(20.0) }).with_children(|p| {
            let (title, sub) = match page {
                0..PLAYS => (format!("Bêtises ({} / {PLAYS})", page + 1), format!("{done} faite{} sur {}", plural(done), PRANKS.len())),
                WINKS => ("Clins d'œil".into(), format!("{seen} déniché{} sur {}", plural(seen), secrets::SECRETS.len())),
                MURMURS => {
                    let n = fix.whispers.count_ones();
                    ("Murmures".into(), format!("{n} déchiffré{} sur {}, à toute la bande", plural(n), WHISPERS.len()))
                }
                CATCHES => {
                    let (n, today) = (catches.len() as u32, me.fish.count_ones());
                    ("Pêche".into(), format!("{n} espèce{} sur {}, dont {today} aujourd'hui", plural(n), FISH.len()))
                }
                _ => {
                    let n = set.trunk().count_ones();
                    ("Lots du Bouton d'Or".into(), format!("{n} gagné{} sur {}", plural(n), PRIZES.len()))
                }
            };
            p.spawn(f.label(&title, 46.0, RED));
            p.spawn(f.label(&sub, 30.0, PLUM));
            p.spawn(row(12.0)).with_children(|p| {
                cap(p, Cap::Pages);
                p.spawn(f.text("tourner la page", 23.0, PLUM));
                cap(p, Cap::Of(Deed::Book));
                p.spawn(f.text("refermer", 23.0, PLUM));
            });
        });
        let node =
            Node { flex_direction: FlexDirection::Column, flex_wrap: FlexWrap::Wrap, height: px(850), column_gap: px(30), ..default() };
        if page < PLAYS {
            // Quatre colonnes sur deux pages, quel que soit le nombre de bêtises : les lignes se serrent.
            let half = PRANKS.len().div_ceil(4) * 2;
            let tall = lines(PRANKS.len());
            p.spawn(node).with_children(|p| {
                for e in PRANKS.iter().skip(page * half).take(half) {
                    let done = me.pranks & e.prank.bit() != 0;
                    let hidden = e.secret && !done;
                    let line = Node { width: px(785), height: px(tall), ..row(14.0) };
                    p.spawn(line).with_children(|p| {
                        tick(p, f, done, GOLD);
                        p.spawn(column(0.0)).with_children(|p| {
                            p.spawn(row(12.0)).with_children(|p| {
                                p.spawn(f.label(if hidden { "Bêtise secrète" } else { e.title }, 24.0, if done { RED } else { PLUM }));
                                p.spawn(f.label(&format!("{}", e.points), 20.0, 0xb08a4a));
                            });
                            let hint = if hidden { "Personne n'en parle. C'est bien le problème." } else { e.hint };
                            p.spawn(f.text(hint, 18.0, 0x6a4a72));
                        });
                    });
                }
            });
        } else if page == MURMURS {
            murmurs(p, f, me, fix);
        } else if page == CATCHES {
            fishes(p, f, me, catches);
        } else if page > CATCHES {
            lots(p, f, set.trunk());
        } else {
            p.spawn(node).with_children(|p| {
                for (kind, color) in KINDS {
                    p.spawn(Node { width: px(385), height: px(54), ..row(0.0) }).with_children(|p| {
                        p.spawn(f.label(kind.name(), 29.0, color));
                    });
                    for (k, s) in secrets::SECRETS.iter().enumerate().filter(|(_, s)| s.kind == kind) {
                        let done = me.secrets & (1 << k) != 0;
                        p.spawn(Node { width: px(385), height: px(47), ..row(12.0) }).with_children(|p| {
                            tick(p, f, done, color);
                            p.spawn(f.label(if done { s.title } else { "?" }, 22.0, if done { PLUM } else { 0xb79f7a }));
                        });
                    }
                }
            });
        }
    });
}

/// Ce que les clins d'œil cachent encore : un indice quand on a trouvé le clin d'œil, le mot et ses signes une fois déchiffré.
fn murmurs(p: &mut ChildSpawnerCommands, f: &Fonts, me: &PlayerInfo, fix: &Fixtures) {
    let intro = "Certains clins d'œil murmurent. Trouvez le mot qu'ils cachent, et tapez-le après 3615 sur le Minitel.";
    p.spawn(f.text(intro, 24.0, 0x6a4a72));
    let got = |k: usize| fix.whispers & (1 << k) != 0;
    for (k, w) in WHISPERS.iter().enumerate() {
        let (found, got) = (me.secrets & (1 << w.egg) != 0 || got(k), got(k));
        let node = Node { width: px(1600), height: px(92), padding: UiRect::horizontal(px(18)), ..row(20.0) };
        p.spawn(panel(node, SHADE, 20.0)).with_children(|p| {
            tick(p, f, got, GOLD);
            p.spawn(Node { width: px(1060), ..column(2.0) }).with_children(|p| {
                let title = if found { secrets::SECRETS[w.egg].title } else { "?" };
                p.spawn(f.label(title, 26.0, if got { RED } else { PLUM }));
                let line =
                    if got { format!("3615 {}", w.word) } else { (if found { w.hint } else { "Pas un bruit, pour l'instant." }).into() };
                p.spawn(f.text(&line, 21.0, 0x6a4a72));
            });
            for s in fix.far[whispers::share(k)].iter().filter(|_| got) {
                glyph(p, *s, 60.0, PLUM);
            }
        });
    }
    if (0..WHISPERS.len()).all(got) {
        p.spawn(Node { margin: UiRect::top(px(14)), ..row(26.0) }).with_children(|p| {
            p.spawn(f.label("La seconde adresse", 30.0, RED));
            for s in fix.far.iter().chain(&[HOME]) {
                glyph(p, *s, 64.0, if *s == HOME { RED } else { PLUM });
            }
        });
    }
}

/// Hauteur d'une ligne de bêtise, pour que les quatre colonnes tiennent dans la page.
fn lines(pranks: usize) -> f32 {
    (848.0 / pranks.div_ceil(4) as f32).floor().min(65.0)
}

/// Toutes les espèces : le portrait et le record de celles qu'on a vues, une ombre et une devinette pour les autres.
fn fishes(p: &mut ChildSpawnerCommands, f: &Fonts, me: &PlayerInfo, catches: &BTreeMap<u8, u16>) {
    let grid = Node { flex_wrap: FlexWrap::Wrap, column_gap: px(8), row_gap: px(6), ..default() };
    p.spawn(grid).with_children(|p| {
        for (k, kind) in FISH.iter().enumerate() {
            let best = catches.get(&(k as u8)).copied();
            let today = me.fish & (1 << k) != 0;
            let node = Node { width: px(192), height: px(164), align_items: AlignItems::Center, padding: px(3).all(), ..column(0.0) };
            let face = match best {
                Some(_) if today => hex(GOLD).with_alpha(0.55),
                Some(_) => hex(tint(kind.rank)).with_alpha(0.3),
                None => hex(SHADE).with_alpha(0.55),
            };
            p.spawn((Node { border_radius: BorderRadius::all(px(16)), ..node }, BackgroundColor(face))).with_children(|p| match best {
                Some(cm) => {
                    p.spawn(f.portrait(k, 136.0, None));
                    let title = kind.title();
                    p.spawn(f.big(&title, if title.chars().count() > 17 { 15.5 } else { 18.0 }, PLUM));
                    p.spawn(f.big(&Fish { k: k as u8, cm }.size(), 18.0, RED));
                }
                None => {
                    p.spawn(f.portrait(k, 86.0, Some(0.32)));
                    p.spawn(f.middle(kind.clue, if kind.clue.chars().count() > 78 { 13.5 } else { 15.0 }, 0x7a5c80));
                }
            });
        }
    });
}

/// Tout ce que le casino peut donner, du plus courant au légendaire : une ombre pour ce qui reste à gagner.
fn lots(p: &mut ChildSpawnerCommands, f: &Fonts, won: u32) {
    let mut all: Vec<_> = PRIZES.iter().enumerate().collect();
    all.sort_by_key(|(_, lot)| lot.tier);
    let grid = Node { flex_wrap: FlexWrap::Wrap, column_gap: px(8), row_gap: px(8), ..default() };
    p.spawn(grid).with_children(|p| {
        for (k, lot) in all {
            let got = won & (1 << k) != 0;
            let node = Node { width: px(192), height: px(202), align_items: AlignItems::Center, padding: px(4).all(), ..column(0.0) };
            let face = if got { hex(glint(lot.tier)).with_alpha(0.55) } else { hex(SHADE).with_alpha(0.55) };
            p.spawn((Node { border_radius: BorderRadius::all(px(16)), ..node }, BackgroundColor(face))).with_children(|p| {
                p.spawn(f.thing(&picture(lot.what), if got { 142.0 } else { 118.0 }, (!got).then_some(0.32)));
                p.spawn(f.big(if got { lot.name } else { "?" }, if lot.name.chars().count() > 20 { 15.5 } else { 17.0 }, PLUM));
                p.spawn(f.middle(if got { lot.note } else { lot.tier.name() }, 14.0, 0x6a4a72));
            });
        }
    });
}

fn tick(p: &mut ChildSpawnerCommands, f: &Fonts, on: bool, color: u32) {
    let node = Node { width: px(34), height: px(34), justify_content: JustifyContent::Center, flex_shrink: 0.0, ..row(0.0) };
    p.spawn(panel(node, if on { color } else { SHADE }, 9.0)).with_children(|p| {
        if on {
            p.spawn(f.big("X", 22.0, PLUM));
        }
    });
}

// ------------------------------------------------------------ la carte

/// Côté de l'image, et moitié de ce qu'elle montre, en mètres.
const PIXELS: usize = 480;
const SPAN: f32 = 168.0;

fn color(c: u32) -> Vec3 {
    let [_, r, g, b] = c.to_be_bytes().map(|v| v as f32 / 255.0);
    vec3(r, g, b)
}

fn chart(island: &Island) -> Vec<u8> {
    let step = 2.0 * SPAN / PIXELS as f32;
    let mut out = Vec::with_capacity(PIXELS * PIXELS * 4);
    for j in 0..PIXELS {
        for i in 0..PIXELS {
            let p = vec2(i as f32 + 0.5, j as f32 + 0.5) * step - SPAN;
            let inland = island.inland(p.x, p.y);
            let mut c = if inland < 0.0 {
                // Des vaguelettes à distance du rivage, comme sur les vieilles cartes.
                let wave = smooth(0.62, 0.9, (inland * 0.42).sin()) * smooth(-26.0, -3.0, inland);
                color(0x4fb4cf).lerp(color(0x9ae0e4), smooth(-14.0, 0.0, inland)).lerp(color(0xd8f6f2), wave * 0.6)
            } else {
                let n = island.normal(p.x, p.y);
                let mut c = color(0xf2dda0).lerp(color(0x9ccb5c), smooth(3.0, 7.0, inland));
                c = c.lerp(color(0xb0a898), smooth(0.86, 0.74, n.y));
                c = c.lerp(color(0xfafdff), island.snow_at(p.x, p.y).clamp(0.0, 1.0));
                c = c.lerp(color(0xe8c98a), smooth(1.0, 0.0, island.path_distance(p)) * 0.95);
                if island.water(p.x, p.y).is_some() {
                    c = color(0x6ac4dc);
                }
                // Le relief, éclairé par le haut à gauche.
                c * (0.82 + 0.34 * n.dot(vec3(-0.5, 0.75, -0.43))).clamp(0.6, 1.12)
            };
            c = c.lerp(color(PLUM), smooth(1.1, 0.4, inland.abs()));
            out.extend(c.to_array().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            out.push(255);
        }
    }
    // Les maisons et les arbres, d'un coup de tampon.
    let mut stamp = |at: Vec3, r: f32, shade: u32| {
        let c = (at.xz() + SPAN) / step;
        let r = r / step;
        for j in (c.y - r).max(0.0) as usize..=((c.y + r) as usize).min(PIXELS - 1) {
            for i in (c.x - r).max(0.0) as usize..=((c.x + r) as usize).min(PIXELS - 1) {
                let d = vec2(i as f32 + 0.5, j as f32 + 0.5).distance(c);
                if d < r {
                    let c = if d > r - 1.0 { color(shade) * 0.6 } else { color(shade) };
                    let k = (j * PIXELS + i) * 4;
                    out[k..k + 3].copy_from_slice(&c.to_array().map(|v| (v * 255.0) as u8));
                }
            }
        }
    };
    for t in island.things.iter().filter(|t| t.at.y > BELOW) {
        match t.model.as_str() {
            m if m.starts_with("oak") && !m.contains("Trunk") => stamp(t.at, 1.7, 0x5fa044),
            m if m.starts_with("birch") && !m.contains("Trunk") => stamp(t.at, 1.5, 0x8fbf4a),
            m if m.starts_with("pine") && !m.contains("Trunk") => stamp(t.at, 1.6, 0x3d7a55),
            m if m.starts_with("house") || m.starts_with("cottage") => stamp(t.at, 2.7, 0xe06a3e),
            "casino" => stamp(t.at, 6.2, 0xe8b02a),
            "hall" | "library" | "forge" | "market" | "lighthouse" | "granary" => stamp(t.at, 3.3, 0xc8433a),
            _ => {}
        }
    }
    // Le circuit : du goudron, et sa ligne d'arrivée.
    for p in &island.track.line {
        stamp(*p, 2.3, 0x6b6474);
    }
    for p in &island.track.line {
        stamp(*p, 1.5, 0x8a8296);
    }
    stamp(island.track.line[0], 2.2, 0xffffff);
    // Le téléphérique : un trait, et une pastille par gare.
    for w in STATIONS.windows(2) {
        for k in 0..=100 {
            stamp(w[0].lerp(w[1], k as f32 / 100.0).extend(0.0).xzy(), 0.8, 0x5a3a78);
        }
    }
    for s in STATIONS {
        stamp(s.extend(0.0).xzy(), 3.4, GOLD);
    }
    out
}

fn draw_chart(mut commands: Commands, land: Res<Land>, mut images: ResMut<Assets<Image>>) {
    let side = PIXELS as u32;
    let image = Image::new(
        Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        TextureDimension::D2,
        chart(&land.0),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    commands.insert_resource(Chart(images.add(image)));
}

/// Côté de la carte à l'écran.
const PAPER_SIDE: f32 = 900.0;

/// Du monde à la carte, en unités de l'interface.
fn on_map(at: Vec3) -> Vec2 {
    (at.xz() / SPAN).clamp(Vec2::splat(-0.985), Vec2::splat(0.985)) * PAPER_SIDE / 2.0 + PAPER_SIDE / 2.0
}

fn map(p: &mut ChildSpawnerCommands, f: &Fonts, land: &Land, chart: &Chart, state: &State, me: BodyId) {
    let outer = Node { padding: px(20).all(), column_gap: px(30), ..row(0.0) };
    p.spawn((panel(outer, PAPER, 36.0), Motion::settled(0.4), UiTransform::IDENTITY)).with_children(|p| {
        let at = |v: Vec2, half: Vec2| Node {
            position_type: PositionType::Absolute,
            left: px(v.x - half.x),
            top: px(v.y - half.y),
            ..default()
        };
        let side = Node { width: px(PAPER_SIDE), height: px(PAPER_SIDE), border_radius: BorderRadius::all(px(24)), ..default() };
        p.spawn((ImageNode::new(chart.0.clone()), side)).with_children(|p| {
            // Les grands coins seulement : le reste se découvre à pied.
            for z in land.0.zones.iter().filter(|z| z.radius < 40.0 && ![CAVE.xz(), ROOM.xz()].contains(&z.at)) {
                let v = on_map(vec3(z.at.x, 0.0, z.at.y));
                let node = Node { width: px(200), justify_content: JustifyContent::Center, ..at(v, vec2(100.0, 14.0)) };
                p.spawn(node).with_children(|p| {
                    p.spawn((f.big(z.name, 19.0, PLUM), TextShadow { offset: vec2(1.0, 2.0), color: hex(PAPER) }));
                });
            }
            // Les stèles déjà trouvées portent leur signe.
            for k in (0..6).filter(|k| state.fixtures.signs & (1 << k) != 0) {
                let v = on_map(land.0.spot(&format!("signe{k}")).at) + vec2(0.0, 34.0);
                p.spawn(panel(Node { padding: px(3).all(), ..at(v, Vec2::splat(21.0)) }, 0xbfe6f5, 10.0))
                    .with_children(|p| glyph(p, state.fixtures.address[k], 30.0, PLUM));
            }
            if let Some(t) = state.flash.as_ref().and_then(|x| x.target) {
                let v = on_map(Vec3::from(t));
                p.spawn(at(v, Vec2::splat(20.0))).with_children(|p| dot(p, RED, 40.0));
            }
            for i in state.players.iter().filter(|i| i.online && i.id as BodyId != me) {
                p.spawn((at(Vec2::ZERO, Vec2::splat(15.0)), Mark::Friend(i.id as BodyId))).with_children(|p| dot(p, paint(i), 30.0));
            }
            // Soi-même : une flèche vers où l'on regarde.
            let node = Node { width: px(34), height: px(34), ..at(Vec2::ZERO, Vec2::splat(17.0)) };
            p.spawn((node, Mark::Me, UiTransform::IDENTITY)).with_children(|p| {
                dot(p, RED, 34.0);
                p.spawn((
                    Node { position_type: PositionType::Absolute, left: px(13), top: px(-16), width: px(8), height: px(22), ..default() },
                    BackgroundColor(hex(RED)),
                    Outline::new(px(3), px(0), hex(PLUM)),
                ));
            });
        });
        p.spawn(Node { width: px(420), ..column(16.0) }).with_children(|p| {
            p.spawn(f.label("L'île", 54.0, RED));
            for i in state.players.iter().filter(|i| i.online) {
                p.spawn(row(12.0)).with_children(|p| {
                    dot(p, if i.id as BodyId == me { RED } else { paint(i) }, 26.0);
                    p.spawn(f.label(&i.name, 27.0, PLUM));
                });
            }
            p.spawn(row(12.0)).with_children(|p| {
                dot(p, GOLD, 26.0);
                p.spawn(f.text("Les gares du téléphérique", 25.0, PLUM));
            });
            let fix = &state.fixtures;
            p.spawn(Node { height: px(12), ..default() });
            for (n, of, what) in [(fix.stars.count_ones(), 7, "Boules à étoiles"), (fix.signs.count_ones(), 6, "Signes relevés")] {
                p.spawn(f.text(&format!("{what} : {n} sur {of}"), 25.0, PLUM));
            }
            if let Some((who, time)) = state.race {
                let name = state.player(who).map_or("…", |p| p.name.as_str());
                p.spawn(f.text(&format!("Tour de l'île : {name}, {} s", format!("{time:.1}").replace('.', ",")), 25.0, PLUM));
            }
            if let Some((who, time)) = state.lap {
                let name = state.player(who).map_or("…", |p| p.name.as_str());
                p.spawn(f.text(&format!("Tour de circuit : {name}, {}", lap_time(time)), 25.0, PLUM));
            }
            p.spawn(Node { height: px(12), ..default() });
            p.spawn(row(12.0)).with_children(|p| {
                cap(p, Cap::Of(Deed::Map));
                p.spawn(f.text("replier la carte", 23.0, PLUM));
            });
        });
    });
}

fn follow_marks(party: Res<Party>, hero: Res<Hero>, land: Res<Land>, mut all: Query<(&Mark, &mut Node, Option<&mut UiTransform>)>) {
    for (m, mut node, turn) in &mut all {
        let (at, half) = match m {
            Mark::Me => (Some(hero.walker.at), 17.0),
            Mark::Friend(id) => (party.at(*id).map(|p| p.at), 15.0),
        };
        let Some(mut at) = at else { continue };
        if at.y < BELOW {
            // Sous terre, on est quelque part sous l'anneau.
            at = land.0.spot("puits").at;
        }
        let v = on_map(at);
        (node.left, node.top) = (px(v.x - half), px(v.y - half));
        if let Some(mut turn) = turn {
            // Le nord de la carte est vers les z négatifs.
            turn.rotation = Rot2::radians(std::f32::consts::PI - hero.walker.yaw);
        }
    }
}

// ------------------------------------------------------------ ouvrir et fermer

fn sheets(
    mut commands: Commands,
    (party, menu, fonts, land, chart): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Land>, Res<Chart>),
    (hud, set): (Res<Hud>, Res<Settings>),
    mut regions: ResMut<Regions>,
) {
    let open = hud.sheet.as_ref().filter(|s| shown(&menu, &party) && !matches!(s, Sheet::Screen(_)) && !s.casino());
    let (state, me) = (party.state.as_ref(), party.me());
    let want = open.map(|s| match s {
        Sheet::Book(k) => {
            let heard = state.map(|s| s.fixtures.whispers);
            format!("carnet{k}{:?}{}{heard:?}", me.map(|m| (m.pranks, m.secrets, m.fish)), set.won.len())
        }
        Sheet::Dial(d) => format!("cadran{:?}{}{:?}", d.signs, d.code, state.map(|s| (s.fixtures.signs, s.fixtures.known))),
        Sheet::Map => {
            let who: Vec<_> = state.iter().flat_map(|s| &s.players).filter(|p| p.online).map(|p| (p.id, &p.name)).collect();
            let more = state.map(|s| (s.fixtures.stars, s.fixtures.signs, s.race, s.lap, s.flash.as_ref().and_then(|f| f.target)));
            format!("carte{who:?}{more:?}")
        }
        _ => String::new(),
    });
    regions.keep(&mut commands, Slot::Sheet, want, |commands, _| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            ..row(36.0)
        };
        commands
            .spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.55)), GlobalZIndex(5)))
            .with_children(|p| {
                let (Some(open), Some(state), Some(me)) = (open, state, me) else { return };
                match open {
                    Sheet::Book(k) => book(p, &fonts, *k, me, &state.fixtures, &set),
                    Sheet::Map => map(p, &fonts, &land, &chart, state, party.me as BodyId),
                    Sheet::Dial(d) => dial(p, &fonts, d, state),
                    _ => {}
                }
            })
            .id()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::island::HALF;

    #[test]
    fn the_map_shows_the_whole_island() {
        const { assert!(SPAN <= HALF) };
        let island = Island::new();
        for s in ["phare", "ilotSphinx", "tresor", "souvenir", "anneauA", "col"] {
            let at = island.spot(s).at;
            assert!(at.xz().abs().max_element() < SPAN, "{s} sort de la carte");
        }
        assert_eq!(on_map(Vec3::ZERO), Vec2::splat(PAPER_SIDE / 2.0));
        assert_eq!(chart(&island).len(), PIXELS * PIXELS * 4);
    }

    #[test]
    fn every_wink_has_a_page() {
        assert!(secrets::SECRETS.iter().all(|s| KINDS.iter().any(|k| k.0 == s.kind)));
        assert!(lines(PRANKS.len()) >= 52.0, "le carnet déborde");
        // Et quatre rangées de huit lots.
        assert!(PRIZES.len() <= 32, "l'album déborde");
    }
}
