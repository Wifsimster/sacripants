//! Les briques de l'interface : les couleurs du logo, des planches penchées, du papier épais.
//! Tout est dessiné pour 1920 × 1080, puis mis à l'échelle de la fenêtre.

use bevy::ecs::system::NonSendMarker;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontWeight;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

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
        }
    }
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
    /// Le portrait de cette espèce, large de tant : la planche en a huit par rangée. `shade` : une ombre, plus ou moins dense.
    pub fn portrait(&self, k: usize, wide: f32, shade: Option<f32>) -> impl Bundle + use<> {
        const CELL: Vec2 = vec2(200.0, 150.0);
        let at = vec2((k % 8) as f32, (k / 8) as f32) * CELL;
        let color = shade.map_or(Color::WHITE, |a| hex(PLUM).with_alpha(a));
        (
            ImageNode { image: self.fish.clone(), rect: Some(Rect::from_corners(at, at + CELL)), color, ..default() },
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

/// Un bouton que le clavier peut atteindre, dans cet ordre.
#[derive(Component, Clone, Copy)]
pub struct Order(pub usize);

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

/// Les flèches passent d'un bouton à l'autre, Entrée appuie dessus.
fn keys(mut commands: Commands, mut keys: ResMut<ButtonInput<KeyCode>>, all: Query<(Entity, &Order)>, mut pick: ResMut<Pick>) {
    let Some(last) = all.iter().map(|b| b.1.0).max() else { return };
    let step = keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::ArrowRight]) as usize;
    let back = keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::ArrowLeft]) as usize;
    if step + back > 0 {
        pick.0 = (pick.0.min(last) + step + (last + 1) * back - back) % (last + 1);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        && let Some((e, _)) = all.iter().find(|b| b.1.0 == pick.0)
    {
        commands.trigger(Activate { entity: e });
        // Cet appui a servi : il ne doit pas en plus lancer la journée.
        keys.clear_just_pressed(KeyCode::Enter);
        keys.clear_just_pressed(KeyCode::NumpadEnter);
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
