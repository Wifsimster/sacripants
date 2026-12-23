//! La page de l'autoradio : les vraies radios et les cassettes à gauche, ses propres morceaux à droite.

use bevy::prelude::*;
use bevy::text::LineBreak;
use game::{CASSETTES, STATIONS};

use super::{Act, Maker, Menu, QUIET};
use crate::deck::{Deck, Song, caption};
use crate::party::Party;
use crate::ui::{Face, Fonts, GOLD, Motion, Nudge, PAPER, PLUM, RED, SHADE, button, column, hex, plank, row};
use crate::voice::Talk;

/// Morceaux par feuillet.
const LINES: usize = 7;
/// Les boutons de cette colonne se refont à chaque feuillet : des numéros à eux gardent sa place à celui que l'on vise, et
/// les flèches y descendent sans passer par la colonne d'à côté.
const FIRST: usize = 100;
/// Au-delà, le titre ne tient plus sur sa ligne.
const LONG: usize = 38;

const EMPTY: &str = "Rien pour l'instant. Ouvrez le dossier et mettez-y vos morceaux (MP3, WAV, FLAC, OGG ou M4A) : ils apparaissent ici.";
const DROP: &str = "Un fichier lâché sur la fenêtre du jeu passe tout de suite, et seul.";
const RIGHTS: &str = "On l'entend à soixante mètres, et toute la bande voit son titre, ou le nom du fichier s'il n'en a pas. Ne passez que de la \
    musique que vous avez le droit de partager.";

/// La liste de ses morceaux, refaite quand le dossier change.
#[derive(Component)]
pub struct Shelf;

/// Qui passe quoi, ou ce qui n'a pas marché.
#[derive(Component)]
pub struct Air;

fn leaves(songs: usize) -> usize {
    songs.div_ceil(LINES).max(1)
}

/// Le feuillet d'après, en faisant le tour.
pub fn turn(leaf: usize, by: i8, songs: usize) -> usize {
    let n = leaves(songs) as isize;
    (leaf as isize + by as isize).rem_euclid(n) as usize
}

pub fn page(p: &mut ChildSpawnerCommands, m: &mut Maker) {
    let f = m.f;
    let node =
        Node { padding: UiRect::axes(px(38), px(32)), align_items: AlignItems::Stretch, align_self: AlignSelf::FlexStart, ..row(48.0) };
    p.spawn((plank(node, PAPER, 34.0), Motion::new(0, vec2(-1500.0, 0.0), -0.4), UiTransform::IDENTITY)).with_children(|p| {
        p.spawn(Node { width: px(674), ..column(17.0) }).with_children(|p| {
            p.spawn(f.label("L'autoradio", 54.0, RED));
            m.programmes(p, "En direct, de vraies radios", &STATIONS.map(|s| s.name), 1);
            m.programmes(p, "Les cassettes", &CASSETTES, STATIONS.len() as u8 + 1);
            p.spawn(Node { margin: UiRect::top(px(8)), ..row(18.0) }).with_children(|p| {
                m.small(p, "Éteindre", Act::Tune(0));
                m.small(p, "Retour", Act::Back);
            });
        });
        p.spawn(Node { width: px(560), ..column(14.0) }).with_children(|p| {
            p.spawn(f.label("Mes morceaux", 28.0, PLUM));
            p.spawn((column(12.0), Shelf));
            p.spawn(Node { flex_grow: 1.0, ..default() });
            let round = BorderRadius::all(px(18));
            let node = Node { padding: UiRect::axes(px(18), px(12)), min_height: px(84), border_radius: round, ..row(0.0) };
            p.spawn((node, BackgroundColor(hex(SHADE)))).with_children(|p| {
                p.spawn((f.text(DROP, 23.0, QUIET), Air)).insert(TextLayout::new(Justify::Left, LineBreak::WordOrCharacter));
            });
            p.spawn(f.text(RIGHTS, 21.0, QUIET));
        });
    });
}

/// Refait la liste : le dossier a changé, ou l'on a tourné la page.
pub fn fill(
    mut commands: Commands,
    (menu, deck, fonts): (Res<Menu>, Res<Deck>, Res<Fonts>),
    shelves: Query<(Entity, Ref<Shelf>)>,
    mut last: Local<(Vec<Song>, usize)>,
) {
    for (shelf, fresh) in &shelves {
        let leaf = menu.leaf.min(leaves(deck.songs.len()) - 1);
        if !fresh.is_added() && last.0 == deck.songs && last.1 == leaf {
            continue;
        }
        *last = (deck.songs.clone(), leaf);
        commands.entity(shelf).despawn_related::<Children>().with_children(|p| list(p, &fonts, &deck.songs, leaf));
    }
}

fn list(p: &mut ChildSpawnerCommands, f: &Fonts, songs: &[Song], leaf: usize) {
    // La planche entre en scène ; ce qui est posé dessus n'a pas à le faire aussi.
    let still = Motion::settled(0.0);
    for (k, song) in songs.iter().enumerate().skip(leaf * LINES).take(LINES) {
        let node = Node { height: px(46), padding: UiRect::axes(px(16), px(0)), overflow: Overflow::clip(), ..default() };
        p.spawn(button(node, Face(0xffffff, 0xfff0c2), 16.0, FIRST + k % LINES, still, Act::Own(k)))
            .insert(Outline::new(px(4), px(1), Color::NONE))
            .with_children(|p| {
                p.spawn(f.text(&short(&song.name), 25.0, PLUM)).insert(TextLayout::new(Justify::Center, LineBreak::NoWrap));
            });
    }
    if songs.is_empty() {
        p.spawn(f.text(EMPTY, 24.0, PLUM));
    }
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(18.0) }).with_children(|p| {
        let node = Node { padding: UiRect::axes(px(22), px(7)), ..default() };
        p.spawn(button(node, Face(PAPER, GOLD), 24.0, FIRST + 12, still, Act::Folder)).with_children(|p| {
            p.spawn(f.big("Ouvrir le dossier", 28.0, PLUM));
        });
        if leaves(songs.len()) > 1 {
            p.spawn(row(12.0)).with_children(|p| {
                for (by, sign) in [(-1, "<"), (1, ">")] {
                    if by > 0 {
                        p.spawn(f.big(&format!("{} / {}", leaf + 1, leaves(songs.len())), 26.0, PLUM));
                    }
                    let node = Node { width: px(54), height: px(48), ..default() };
                    let n = FIRST + 10 + (by > 0) as usize;
                    p.spawn((button(node, Face(PAPER, GOLD), 22.0, n, still, Act::Leaf(by)), Nudge(by))).with_children(|p| {
                        p.spawn(f.big(sign, 28.0, PLUM));
                    });
                }
            });
        }
    });
}

fn short(name: &str) -> String {
    match name.char_indices().nth(LONG) {
        Some((end, _)) => format!("{}…", name[..end].trim_end()),
        None => name.into(),
    }
}

/// Dit qui passe quoi, ou pourquoi un morceau n'a pas voulu passer.
pub fn on_air(
    time: Res<Time>,
    (party, talk, deck): (Res<Party>, Res<Talk>, Res<Deck>),
    mut all: Query<(&mut Text, &mut TextColor), With<Air>>,
) {
    for (mut text, mut paint) in &mut all {
        let on = party.state.as_ref().and_then(|s| s.fixtures.deck.as_ref());
        let (now, color) = match (deck.wrong(time.elapsed_secs()), on) {
            (Some(why), _) => (why.to_string(), RED),
            (None, Some(d)) if talk.mutes(&party, d.who) => {
                (format!("{} est en sourdine, et son morceau aussi.", party.name(d.who)), QUIET)
            }
            (None, Some(d)) => (format!("{}.", caption(party.name(d.who), &d.title)), PLUM),
            (None, None) => (DROP.into(), QUIET),
        };
        if text.0 != now {
            (text.0, paint.0) = (now, hex(color));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::ui::Order;

    #[test]
    fn the_shelf_holds_any_folder_and_keeps_its_numbers_apart() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Font>().init_asset::<Image>();
        let fonts = Fonts::from_world(app.world_mut());
        for (songs, leaf, lines) in [(0, 0, 0), (3, 0, 3), (LINES, 0, LINES), (200, 0, LINES), (200, 28, 4)] {
            let songs: Vec<Song> = (0..songs).map(|k| Song { path: PathBuf::from(k.to_string()), name: "é".repeat(60) }).collect();
            let root = app.world_mut().spawn_empty().id();
            app.world_mut().commands().entity(root).with_children(|p| list(p, &fonts, &songs, leaf));
            app.world_mut().flush();
            let mut found = app.world_mut().query::<(&Order, &Act)>();
            let mut orders: Vec<usize> = found.iter(app.world()).map(|b| b.0.0).collect();
            let own = found.iter(app.world()).filter(|b| matches!(b.1, Act::Own(k) if *k < songs.len())).count();
            assert_eq!(own, lines);
            orders.sort_unstable();
            let n = orders.len();
            orders.dedup();
            assert!(orders.len() == n && n == lines + if songs.len() > LINES { 3 } else { 1 }, "{orders:?}");
            app.world_mut().entity_mut(root).despawn();
        }
    }

    #[test]
    fn leaves_go_round() {
        assert_eq!([(0, 1, 15), (2, 1, 15), (0, -1, 15), (9, -1, 3), (0, 1, 0)].map(|(l, by, n)| turn(l, by, n)), [1, 0, 2, 0, 0]);
        assert_eq!((short("court"), short(&"é".repeat(50)).chars().count()), ("court".into(), LONG + 1));
    }
}
