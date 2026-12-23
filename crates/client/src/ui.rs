//! Les briques de l'interface : les couleurs du logo, des planches penchées, du papier épais.
//! Tout est dessiné pour 1920 × 1080, puis mis à l'échelle de la fenêtre.

use bevy::ecs::system::NonSendMarker;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontWeight;
use bevy::ui::{Pressed, UiGlobalTransform};
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

use crate::controls::{Controls, Deed};

pub const PLUM: u32 = 0x43154f;
pub const DEEP: u32 = 0x2a0b36;
pub const PAPER: u32 = 0xfff8e2;
pub const SHADE: u32 = 0xf0dfbd;
pub const GOLD: u32 = 0xffc22e;
pub const RED: u32 = 0xf2413f;

/// La marque du pluriel : « 1 bouton », « 2 boutons ».
pub fn plural(n: u32) -> &'static str {
    if n > 1 { "s" } else { "" }
}

pub fn hex(c: u32) -> Color {
    let [_, r, g, b] = c.to_be_bytes();
    Color::srgb_u8(r, g, b)
}

#[derive(Resource)]
pub struct Fonts {
    title: Handle<Font>,
    body: Handle<Font>,
    pub logo: Handle<Image>,
    icon: Handle<Image>,
    fish: Handle<Image>,
    things: Handle<Image>,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            title: assets.load("fonts/LilitaOne.ttf"),
            body: assets.load("fonts/Fredoka.ttf"),
            logo: assets.load("ui/logo.png"),
            icon: assets.load("ui/icone.png"),
            fish: assets.load("ui/poissons.png"),
            things: assets.load("ui/objets.png"),
        }
    }
}

/// Où est cette chose sur `objets.png`. La planche et sa liste sortent ensemble de `tools/models/planche.ts`.
pub fn drawn(name: &str) -> Option<usize> {
    include_str!("objets.txt").lines().position(|l| l == name)
}

/// La ponctuation française ne passe jamais seule à la ligne. Une espace fine : l'insécable ordinaire se fait couper quand même.
fn typeset(text: &str) -> String {
    let mut out = text.replace("« ", "«\u{202f}");
    for mark in ["!", "?", ":", ";", "»"] {
        out = out.replace(&format!(" {mark}"), &format!("\u{202f}{mark}"));
    }
    out
}

impl Fonts {
    fn bold(&self, text: &str, size: f32, color: u32, side: Justify) -> impl Bundle + use<> {
        (
            Text::new(typeset(text)),
            TextFont { font: self.title.clone().into(), font_size: FontSize::Px(size), ..default() },
            TextColor(hex(color)),
            TextLayout::new(side, LineBreak::WordBoundary),
            Pickable::IGNORE,
        )
    }
    /// Le portrait de cette espèce, large de tant. `shade` : une ombre, plus ou moins dense.
    pub fn portrait(&self, k: usize, wide: f32, shade: Option<f32>) -> impl Bundle + use<> {
        Self::cell(&self.fish, k, wide, shade)
    }
    /// Pareil pour ce qui se ramasse, se porte ou se gagne, par le nom de son modèle ; `tenue3`… pour les tenues.
    pub fn thing(&self, name: &str, wide: f32, shade: Option<f32>) -> impl Bundle + use<> {
        match game::FISH.iter().position(|f| f.model == name) {
            Some(k) => Self::cell(&self.fish, k, wide, shade),
            None => Self::cell(&self.things, drawn(name).unwrap_or(0), wide, shade),
        }
    }
    /// Une case d'une planche de portraits : huit par rangée.
    fn cell(sheet: &Handle<Image>, k: usize, wide: f32, shade: Option<f32>) -> impl Bundle + use<> {
        const CELL: Vec2 = vec2(200.0, 150.0);
        let at = vec2((k % 8) as f32, (k / 8) as f32) * CELL;
        let color = shade.map_or(Color::WHITE, |a| hex(PLUM).with_alpha(a));
        (
            ImageNode { image: sheet.clone(), rect: Some(Rect::from_corners(at, at + CELL)), color, ..default() },
            Node { width: px(wide), height: px(wide * 0.75), flex_shrink: 0.0, ..default() },
            Pickable::IGNORE,
        )
    }
    /// Titres, boutons et chiffres.
    pub fn big(&self, text: &str, size: f32, color: u32) -> impl Bundle + use<> {
        self.bold(text, size, color, Justify::Center)
    }
    /// Un intitulé, calé à gauche.
    pub fn label(&self, text: &str, size: f32, color: u32) -> impl Bundle + use<> {
        self.bold(text, size, color, Justify::Left)
    }
    /// Texte courant.
    pub fn text(&self, text: &str, size: f32, color: u32) -> impl Bundle + use<> {
        self.plain(text, size, color, Justify::Left)
    }
    /// Texte courant, centré.
    pub fn middle(&self, text: &str, size: f32, color: u32) -> impl Bundle + use<> {
        self.plain(text, size, color, Justify::Center)
    }
    fn plain(&self, text: &str, size: f32, color: u32, side: Justify) -> impl Bundle + use<> {
        (
            Text::new(typeset(text)),
            TextFont { font: self.body.clone().into(), font_size: FontSize::Px(size), weight: FontWeight(550), ..default() },
            TextColor(hex(color)),
            TextLayout::new(side, LineBreak::WordBoundary),
            Pickable::IGNORE,
        )
    }
}

/// Comment une pièce entre en scène, penche, et réagit quand on la vise.
#[derive(Component, Clone, Copy)]
pub struct Motion {
    delay: f32,
    age: f32,
    from: Vec2,
    tilt: f32,
    /// De 0 à 1 : visée ou non.
    lit: f32,
    /// Glisse vers la droite quand on la vise.
    slide: f32,
}

impl Motion {
    pub fn new(order: usize, from: Vec2, tilt: f32) -> Self {
        Self { delay: order as f32 * 0.055, age: 0.0, from, tilt: tilt.to_radians(), lit: 0.0, slide: 0.0 }
    }
    /// Déjà en place : rien n'entre en scène.
    pub fn settled(tilt: f32) -> Self {
        Self { age: 9.0, ..Self::new(0, Vec2::ZERO, tilt) }
    }
    pub fn slide(mut self, by: f32) -> Self {
        self.slide = by;
        self
    }
}

/// Un bouton que le clavier peut atteindre, dans cet ordre. Chaque centaine est une colonne à part : de haut en bas, on y reste.
#[derive(Component, Clone, Copy)]
pub struct Order(pub usize);

/// Un cran en moins ou en plus : gauche et droite tournent le réglage sans avoir à viser l'un puis l'autre.
#[derive(Component, Clone, Copy)]
pub struct Nudge(pub i8);

/// Le bouton visé, à la souris ou au clavier.
#[derive(Resource, Default)]
pub struct Pick(pub usize);

/// La couleur d'un bouton au repos, et quand il est visé.
#[derive(Component, Clone, Copy)]
pub struct Face(pub u32, pub u32);

/// Bord épais et tranche visible, comme les lettres du logo.
pub fn plank(node: Node, color: u32, round: f32) -> impl Bundle {
    (
        Node { border: px(6).all(), border_radius: BorderRadius::all(px(round)), ..node },
        BackgroundColor(hex(color)),
        BorderColor::all(hex(PLUM)),
        BoxShadow::new(hex(DEEP), px(0), px(9), px(0), px(0)),
    )
}

/// Un bouton. `act` dit à la page ce qu'il fait.
pub fn button<A: Component>(node: Node, face: Face, round: f32, order: usize, motion: Motion, act: A) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        act,
        Order(order),
        face,
        motion,
        plank(Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..node }, face.0, round),
        UiTransform::IDENTITY,
    )
}

pub fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

pub fn row(gap: f32) -> Node {
    Node { align_items: AlignItems::Center, column_gap: px(gap), ..default() }
}

/// Une touche de clavier dessinée.
pub fn key(p: &mut ChildSpawnerCommands, f: &Fonts, text: &str) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(12), px(2)),
            min_width: px(40),
            justify_content: JustifyContent::Center,
            border: UiRect { left: px(3), right: px(3), top: px(3), bottom: px(6) },
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(hex(PAPER)),
        BorderColor::all(hex(PLUM)),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(f.big(text, 22.0, PLUM));
    });
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fonts>().init_resource::<Pick>().add_systems(Update, ((scale, aim, keys, shake).chain(), badge));
    }
}

fn scale(window: Query<&Window, With<PrimaryWindow>>, mut ui: ResMut<UiScale>) {
    let Ok(w) = window.single() else { return };
    let k = (w.height() / 1080.0).min(w.width() / 1720.0).max(0.3);
    if (ui.0 - k).abs() > 0.001 {
        ui.0 = k;
    }
}

/// L'icône de la fenêtre et de la barre des tâches, dès que l'image est là. Les fenêtres n'existent que sur le fil
/// principal, d'où `NonSendMarker`.
fn badge(
    fonts: Res<Fonts>,
    images: Res<Assets<Image>>,
    window: Query<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
    _: NonSendMarker,
) {
    if *done {
        return;
    }
    let (Some(image), Ok(e)) = (images.get(&fonts.icon), window.single()) else { return };
    let (w, h) = (image.width(), image.height());
    let Some(icon) = image.data.clone().and_then(|d| Icon::from_rgba(d, w, h).ok()) else { return };
    WINIT_WINDOWS.with_borrow(|all| {
        if let Some(window) = all.get_window(e) {
            #[cfg(windows)]
            winit::platform::windows::WindowExtWindows::set_taskbar_icon(&**window, Some(icon.clone()));
            window.set_window_icon(Some(icon));
            *done = true;
        }
    });
}

/// La souris vise ce qu'elle survole.
fn aim(all: Query<(&Hovered, &Order), Changed<Hovered>>, mut pick: ResMut<Pick>) {
    for (h, o) in &all {
        if h.get() {
            pick.0 = o.0;
        }
    }
}

/// Le voisin de `me`, qui est en `from`, dans cette direction, parmi des boutons donnés par leur numéro et leur milieu. Au bord, on repart
/// de l'autre côté.
fn neighbour(me: usize, from: Vec2, way: Vec2, all: &[(usize, Vec2)]) -> Option<usize> {
    /// Deux boutons à moins de tant l'un de l'autre sont sur la même ligne.
    const LINE: f32 = 26.0;
    let mine = all.iter().filter(|b| way.y == 0.0 || b.0 / 100 == me / 100);
    let gaps: Vec<_> = mine.map(|(k, at)| (*k, (at - from).dot(way), (at - from).perp_dot(way).abs())).collect();
    let least = |list: Vec<(usize, f32)>| list.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0);
    if way.y == 0.0 {
        let near = gaps.iter().filter(|g| g.1 > 4.0 && g.2 < g.1).map(|g| (g.0, g.1 + 2.0 * g.2)).collect();
        return least(near).or_else(|| least(gaps.iter().filter(|g| g.1 < -4.0 && g.2 < LINE).map(|g| (g.0, g.1)).collect()));
    }
    // De haut en bas, aucune ligne n'est sautée : la plus proche, puis son bouton le mieux aligné.
    let ahead: Vec<_> = gaps.iter().filter(|g| g.1 > LINE).collect();
    let rows = if ahead.is_empty() { gaps.iter().filter(|g| g.1 < -LINE).collect() } else { ahead };
    let first = rows.iter().map(|g| g.1).min_by(f32::total_cmp)?;
    least(rows.iter().filter(|g| g.1 < first + LINE).map(|g| (g.0, g.2)).collect())
}

type Place = (Entity, &'static Order, &'static ComputedNode, &'static UiGlobalTransform, &'static UiTransform, Option<&'static Nudge>);

/// Les flèches, la croix ou le stick passent d'un bouton à l'autre ; Entrée ou A appuie dessus.
fn keys(
    mut commands: Commands,
    (mut controls, mut raw): (ResMut<Controls>, ResMut<ButtonInput<KeyCode>>),
    all: Query<Place>,
    mut pick: ResMut<Pick>,
) {
    let ways = [(Deed::Up, Vec2::NEG_Y), (Deed::Down, Vec2::Y), (Deed::Prev, Vec2::NEG_X), (Deed::Next, Vec2::X)];
    let way = ways.into_iter().find(|w| controls.hit(w.0)).map(|w| w.1);
    let mut press = controls.hit(Deed::Ok);
    if way.is_none() && !press {
        return;
    }
    let Some(now) = all.iter().find(|b| b.1.0 == pick.0).or_else(|| all.iter().min_by_key(|b| b.1.0)) else { return };
    pick.0 = now.1.0;
    if let Some(way) = way {
        let by = way.x as i8;
        match now.5 {
            Some(Nudge(n)) if by != 0 => {
                if *n != by {
                    pick.0 = pick.0.saturating_add_signed(by as isize);
                }
                press = true;
            }
            _ => {
                // Sa place une fois posé, même s'il est encore en train d'arriver.
                let middle = |b: &<Place as bevy::ecs::query::QueryData>::Item<'_, '_>| {
                    let own = |v: Val| if let Val::Px(x) = v { x } else { 0.0 };
                    let t = b.4.translation;
                    b.3.translation * b.2.inverse_scale_factor() - vec2(own(t.x), own(t.y))
                };
                let list: Vec<_> = all.iter().filter(|b| b.1.0 != pick.0).map(|b| (b.1.0, middle(&b))).collect();
                pick.0 = neighbour(pick.0, middle(&now), way, &list).unwrap_or(pick.0);
            }
        }
    }
    if press && let Some(b) = all.iter().find(|b| b.1.0 == pick.0) {
        commands.trigger(Activate { entity: b.0 });
        // Cet appui a servi : il ne doit pas en plus lancer la journée, ni faire sauter le personnage.
        controls.eat();
        raw.clear_just_pressed(KeyCode::Enter);
        raw.clear_just_pressed(KeyCode::NumpadEnter);
    }
}

fn shake(
    time: Res<Time<Real>>,
    pick: Res<Pick>,
    mut all: Query<(&mut Motion, &mut UiTransform, Option<&Order>, Option<&Face>, Option<&mut BackgroundColor>, Has<Pressed>)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut m, mut t, order, face, paint, pressed) in &mut all {
        m.age += dt;
        let aimed = order.is_some_and(|o| o.0 == pick.0) as u8 as f32;
        m.lit += (aimed - m.lit) * (1.0 - (-16.0 * dt).exp());
        // Dépasse un peu sa place avant de s'y poser.
        let f = ((m.age - m.delay) / 0.42).clamp(0.0, 1.0) - 1.0;
        let there = 1.0 + 2.2 * f * f * f + 1.2 * f * f;
        let gone = m.from * (1.0 - there);
        let sink = if pressed { 5.0 } else { 0.0 };
        t.translation = Val2::px(gone.x + m.slide * m.lit, gone.y + sink);
        t.rotation = Rot2::radians(m.tilt * (1.0 - m.lit));
        t.scale = Vec2::splat(1.0 + 0.03 * m.lit);
        if let (Some(face), Some(mut paint)) = (face, paint) {
            let c = hex(face.0).mix(&hex(face.1), m.lit);
            if paint.0 != c {
                paint.0 = c;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_where_they_point() {
        // Deux colonnes de trois lignes, et une dernière ligne d'un seul bouton, à gauche.
        let mut all: Vec<_> = (0..6).map(|k| (k, vec2((k % 2) as f32 * 300.0, (k / 2) as f32 * 60.0))).collect();
        all.push((6, vec2(20.0, 180.0)));
        let from = |k: usize, way: Vec2| {
            let rest: Vec<_> = all.iter().copied().filter(|b| b.0 != k).collect();
            neighbour(all[k].0, all[k].1, way, &rest)
        };
        assert_eq!((from(0, Vec2::X), from(0, Vec2::Y), from(3, Vec2::NEG_X), from(3, Vec2::NEG_Y)), (Some(1), Some(2), Some(2), Some(1)));
        // Du bas d'une colonne, on passe par la dernière ligne sans la sauter ; du bord, on fait le tour.
        assert_eq!((from(5, Vec2::Y), from(6, Vec2::Y), from(0, Vec2::NEG_Y), from(1, Vec2::X)), (Some(6), Some(0), Some(6), Some(0)));
        // Rien à côté : on ne bouge pas.
        assert_eq!((from(6, Vec2::NEG_X), neighbour(0, Vec2::ZERO, Vec2::X, &[])), (None, None));
        // Une colonne à part, dont les lignes tombent entre celles des autres : on y entre de côté, on y reste de haut en bas.
        let side = [(100, vec2(700.0, 20.0)), (101, vec2(700.0, 75.0)), (102, vec2(700.0, 130.0))];
        let whole: Vec<_> = all.iter().chain(&side).copied().collect();
        let from = |k: usize, way: Vec2| neighbour(whole[k].0, whole[k].1, way, &[&whole[..k], &whole[k + 1..]].concat());
        assert_eq!(
            (from(1, Vec2::X), from(7, Vec2::Y), from(9, Vec2::Y), from(7, Vec2::NEG_X)),
            (Some(100), Some(101), Some(100), Some(1))
        );
        assert_eq!(from(1, Vec2::Y), Some(3));
    }
}
