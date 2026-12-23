//! Le menu. L'écran titre est déjà le jeu : la bande traîne sur la place, et chaque page est un pas de caméra.
//! « Jouer » laisse simplement la caméra se poser derrière le personnage du joueur.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use bevy::ui_widgets::Activate;
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowFocused, WindowMode};
use game::{BodyId, CASSETTES, MAX_NAME, STATIONS, Stage};
use net::{Update, Updates};
use world::Walker;
use world::noise::Dice;
use world::secrets::{Kind, SECRETS};

use crate::eye::Eye;
use crate::look::library::Library;
use crate::look::specks::Specks;
use crate::look::{Hour, Land, Paints};
use crate::party::Party;
use crate::rig::{CLOTH, Figure, HAIR, HAIRS, SKIN, Stance, TORSOS, Wears, anyone};
use crate::settings::Settings;
use crate::stroll::{Focus, Hero};
use crate::tableaux::{self, Staged, You};
use crate::ui::{Face, Fonts, GOLD, Motion, Order, PAPER, PLUM, Pick, RED, SHADE, button, column, hex, key, plank, plural, row};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Page {
    #[default]
    Title,
    /// Le Minitel : on y tape le code d'un ami.
    Join,
    Me,
    Book,
    Settings,
    Play,
    Pause,
    /// Le choix de la musique, devant l'autoradio.
    Radio,
}

#[derive(Resource, Default)]
pub struct Menu {
    pub page: Page,
    /// L'autoradio que l'on règle.
    radio: BodyId,
    /// D'où l'on vient : les réglages s'ouvrent du titre comme de la pause.
    back: Page,
    code: String,
    note: String,
    naming: bool,
    /// Le personnage montre qu'il est content de sa tenue, jusqu'à cet instant.
    glad: f32,
    /// Séance photo : ni interface ni curseur capturé.
    pub photo: bool,
    update: Update,
}

impl Menu {
    /// Pas de menu du tout : l'île, et rien d'autre.
    pub fn photo() -> Self {
        Self { page: Page::Play, photo: true, ..default() }
    }
    pub fn tune(&mut self, radio: BodyId) {
        (self.page, self.back, self.radio) = (Page::Radio, Page::Play, radio);
    }
}

/// Ce que fait un bouton.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Act {
    Go(Page),
    Back,
    Quit,
    Title,
    /// L'hôte arrête d'enchaîner les journées.
    Lobby,
    /// Un programme de l'autoradio.
    Tune(u8),
    Dial,
    Name,
    Skin(u8),
    HairColor(u8),
    Cloth(u8),
    Hair(i8),
    Torso(i8),
    Random,
    Fullscreen,
    Invert,
    Mouse(i8),
    Image(i8),
    Music(i8),
    Sounds(i8),
    Updates,
    /// Passer à la nouvelle version, ou aller la chercher.
    Renew,
}

/// Un texte qui suit l'état du jeu.
#[derive(Component)]
struct Live(fn(&Menu, &Settings, f32) -> String);

/// Le code de la partie en cours, sur la page de pause.
#[derive(Component)]
struct Invite;

/// Une case de code sur le Minitel.
#[derive(Component)]
struct Cell(usize);

#[derive(Component)]
struct PageRoot;

/// Le coin du titre où se lit la version du jeu, et où s'annonce la suivante.
#[derive(Component)]
struct Corner;

pub const CODE: usize = 6;

/// Fixée par la chaîne de publication.
const VERSION: &str = match option_env!("SACRIPANTS_VERSION") {
    Some(v) => v,
    None => "version de travail",
};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .insert_resource(Settings::load())
            .add_observer(press)
            .add_systems(Update, (typing, escape, follow, turn_page, news, live, choices, pose, window, pointer, ticks).chain());
    }
}

/// Vrai quand le clavier et la souris mènent le personnage.
pub fn playing(menu: Res<Menu>) -> bool {
    menu.page == Page::Play
}

/// Vrai aussi pendant la pause : la partie, elle, continue.
pub fn inside(menu: Res<Menu>) -> bool {
    matches!(menu.page, Page::Play | Page::Pause | Page::Radio) || menu.page == Page::Settings && menu.back == Page::Pause
}

// ------------------------------------------------------------ gestes

fn press(
    e: On<Activate>,
    acts: Query<&Act>,
    mut menu: ResMut<Menu>,
    mut set: ResMut<Settings>,
    (mut party, mut hero): (ResMut<Party>, ResMut<Hero>),
    (time, land): (Res<Time>, Res<Land>),
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(act) = acts.get(e.entity) else { return };
    let step = |v: u8, d: i8, n: u8| (v as i16 + d as i16).rem_euclid(n as i16) as u8;
    if *act != Act::Name {
        menu.naming = false;
    }
    let before = set.looks;
    match *act {
        Act::Go(p) => {
            if p == Page::Play && menu.page == Page::Title {
                // On joue chez soi, et la porte reste ouverte aux amis. On garde la place où l'on est déjà.
                *party = Party::host(&set, &land);
                hero.reset();
                hero.settled = true;
            }
            menu.back = menu.page;
            menu.page = p;
            menu.note.clear();
        }
        Act::Back => {
            if menu.page == Page::Join {
                *party = Party::default();
            }
            menu.page = menu.back;
        }
        Act::Title => {
            *party = Party::default();
            (menu.page, menu.back) = (Page::Title, Page::Title);
        }
        Act::Lobby => {
            party.act(game::Act::Lobby);
            menu.page = Page::Play;
        }
        Act::Tune(k) => {
            party.act(game::Act::Tune(menu.radio, k));
            menu.page = Page::Play;
        }
        Act::Quit => {
            exit.write(AppExit::Success);
        }
        Act::Dial => dial(&mut menu, &set, &mut party, &mut hero),
        Act::Name => menu.naming = !menu.naming,
        Act::Skin(k) => set.looks.skin = k,
        Act::HairColor(k) => set.looks.hair_color = k,
        Act::Cloth(k) => set.looks.cloth = k,
        Act::Hair(d) => set.looks.hair = step(before.hair, d, HAIRS),
        Act::Torso(d) => set.looks.torso = step(before.torso, d, TORSOS),
        Act::Random => set.looks = anyone(&mut Dice::new(time.elapsed().as_nanos() as u32)),
        Act::Fullscreen => set.fullscreen = !set.fullscreen,
        Act::Invert => set.invert = !set.invert,
        Act::Image(d) => set.image = set.image.saturating_add_signed(d).min(2),
        Act::Mouse(d) => set.mouse = set.mouse.saturating_add_signed(d).clamp(1, 10),
        Act::Music(d) => set.music = set.music.saturating_add_signed(d).min(10),
        Act::Sounds(d) => set.sounds = set.sounds.saturating_add_signed(d).min(10),
        Act::Updates => set.updates = !set.updates,
        Act::Renew => {
            let ready = matches!(menu.update, Update::Ready { .. });
            if ready && net::relaunch().inspect_err(|e| warn!("nouvelle version : {e}")).is_ok() {
                exit.write(AppExit::Success);
            } else if let Err(e) = net::browse() {
                // Rien à relancer, ou un antivirus s'y oppose : il reste la page de téléchargement.
                warn!("page de téléchargement : {e}");
            }
        }
    }
    if set.looks != before {
        menu.glad = time.elapsed_secs() + 0.7;
    }
    if !matches!(act, Act::Go(_) | Act::Dial | Act::Quit | Act::Renew) {
        set.save();
    }
}

fn dial(menu: &mut Menu, set: &Settings, party: &mut Party, hero: &mut Hero) {
    if party.on() {
        return;
    }
    menu.note = match net::Code::parse(&menu.code) {
        Some(code) => {
            *party = Party::join(set, code);
            hero.reset();
            hero.settled = false;
            "Numérotation… bip bip krrrrshh.".into()
        }
        None if menu.code.len() < CODE => "Il manque des lettres au code.".into(),
        None => "Ce code n'existe pas : une lettre a dû se tromper.".into(),
    };
}

/// La partie commence ou s'arrête : le menu suit.
fn follow(mut menu: ResMut<Menu>, mut party: ResMut<Party>) {
    if menu.photo {
        return;
    }
    if menu.page == Page::Join && party.ready() {
        menu.page = Page::Play;
        menu.note.clear();
    }
    if party.lost.is_some()
        && let Some(why) = party.lost.take()
    {
        // La raison se lit sur le Minitel, d'où l'on peut rappeler.
        (menu.page, menu.back) = (Page::Join, Page::Title);
        menu.note = why;
    }
}

/// Le curseur sort quand une page demande la souris.
fn pointer(
    menu: Res<Menu>,
    focus: Res<Focus>,
    mut back: MessageReader<WindowFocused>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    // Windows relâche le curseur quand on passe à une autre fenêtre : on le reprend au retour.
    let back = back.read().filter(|w| w.focused).count() > 0;
    if menu.photo {
        return;
    }
    let Ok(mut c) = cursor.single_mut() else { return };
    let free = menu.page != Page::Play || focus.pointer;
    if c.visible != free || back {
        c.visible = free;
        c.grab_mode = if free { CursorGrabMode::None } else { CursorGrabMode::Locked };
    }
}

fn typing(mut keys: MessageReader<KeyboardInput>, mut menu: ResMut<Menu>, mut set: ResMut<Settings>) {
    let code = menu.page == Page::Join;
    if !code && !menu.naming {
        keys.clear();
        return;
    }
    for k in keys.read().filter(|k| k.state == ButtonState::Pressed) {
        if k.logical_key == Key::Enter && !code {
            // Le bouton visé reçoit aussi Entrée : c'est lui qui referme le champ.
            continue;
        }
        if k.logical_key == Key::Backspace {
            if code {
                menu.code.pop();
            } else {
                set.name.pop();
            }
        }
        // En haut d'un clavier français, les chiffres demandent Maj : ici, la touche suffit.
        let top = [
            KeyCode::Digit0,
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
        ];
        let digit = top.iter().position(|d| *d == k.key_code).filter(|_| code).map(|d| d.to_string());
        let typed = digit.or_else(|| k.text.as_ref().map(|t| t.to_string())).unwrap_or_default();
        for c in typed.chars() {
            if code && c.is_ascii_alphanumeric() && menu.code.len() < CODE {
                menu.code.push(c.to_ascii_uppercase());
                menu.note.clear();
            } else if !code && !c.is_control() && set.name.chars().count() < MAX_NAME {
                set.name.push(c);
            }
        }
    }
}

pub fn escape(keys: Res<ButtonInput<KeyCode>>, focus: Res<Focus>, mut menu: ResMut<Menu>, mut party: ResMut<Party>, set: Res<Settings>) {
    // Une page ouverte en jeu se referme d'abord elle-même.
    if menu.photo || focus.busy || !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    if menu.naming {
        menu.naming = false;
        set.save();
        return;
    }
    if menu.page == Page::Join {
        *party = Party::default();
    }
    menu.page = match menu.page {
        Page::Title => Page::Title,
        Page::Play => Page::Pause,
        Page::Pause => Page::Play,
        _ => menu.back,
    };
}

// ------------------------------------------------------------ mise en scène

/// Change de page : la caméra se déplace, l'interface est refaite, la bande arrive ou s'en va.
fn turn_page(
    mut commands: Commands,
    menu: Res<Menu>,
    (land, library, paints, fonts, set): (Res<Land>, Res<Library>, Res<Paints>, Res<Fonts>, Res<Settings>),
    (mut eye, mut hero, mut pick, mut hour, party): (ResMut<Eye>, ResMut<Hero>, ResMut<Pick>, ResMut<Hour>, Res<Party>),
    specks: Option<ResMut<Specks>>,
    roots: Query<Entity, With<PageRoot>>,
    staged: Query<(Entity, &Transform, Has<You>, Has<Figure>), With<Staged>>,
    mut last: Local<Option<Page>>,
) {
    if menu.photo || *last == Some(menu.page) {
        return;
    }
    let was = last.replace(menu.page);
    let outside =
        |p: Page| matches!(p, Page::Title | Page::Join | Page::Me | Page::Book) || (p == Page::Settings && menu.back != Page::Pause);
    for e in &roots {
        commands.entity(e).despawn();
    }
    pick.0 = 0;

    if outside(menu.page) {
        if staged.is_empty() {
            tableaux::stage(&mut commands, &library, &paints, &tableaux::title(&land.0, set.looks));
            commands.entity(hero.body).insert(Visibility::Hidden);
            hour.phase = tableaux::MORNING;
        }
        let shot = tableaux::seat(&land.0, menu.page);
        if was.is_some() {
            eye.glide(1.1);
        }
        (eye.fixed, eye.fov) = (Some((shot.0, shot.1)), shot.2);
    } else if menu.page == Page::Play && !staged.is_empty() {
        // La bande disparaît dans un nuage, le joueur prend la place de son double.
        for (e, at, you, _) in &staged {
            if you {
                hero.walker = Walker::new(at.translation, at.rotation.to_euler(EulerRot::YXZ).0);
            }
            commands.entity(e).despawn();
        }
        if let Some(mut specks) = specks {
            for (_, at, ..) in staged.iter().filter(|s| s.3 && !s.2) {
                specks.dust(at.translation + Vec3::Y * 0.5, 12, 2.2);
            }
        }
        let mut figure = Figure::new(true, 0.3);
        figure.pack = true;
        commands.entity(hero.body).insert((Visibility::Inherited, figure, Wears(set.looks)));
        eye.glide(1.3);
        (eye.yaw, eye.pitch, eye.far, eye.now) = (tableaux::HOME.yaw, 0.24, 6.2, 6.2);
        eye.target = hero.walker.at + Vec3::Y * 1.35;
        (eye.fixed, eye.fov) = (None, Eye::default().fov);
    }
    let busy = party.host && matches!(party.stage(), Some(Stage::Day { .. } | Stage::Ceremony(_)));
    draw(&mut commands, &fonts, menu.page, busy);
}

/// La nouvelle version arrive pendant qu'on joue ; elle s'annonce dans un coin du titre, sans rien déranger d'autre.
fn news(
    mut commands: Commands,
    mut menu: ResMut<Menu>,
    (set, fonts): (Res<Settings>, Res<Fonts>),
    mut from: Local<Option<(bool, Updates)>>,
    corners: Query<(Entity, Ref<Corner>)>,
    buttons: Query<&Order>,
) {
    let was = std::mem::discriminant(&menu.update);
    if !menu.photo {
        // Le réglage a changé : on lâche la recherche en cours, ce qui l'arrête, pour en lancer une autre ou aucune.
        if from.as_ref().is_none_or(|f| f.0 != set.updates) {
            *from = Some((set.updates, net::update(VERSION, set.updates)));
        }
        let now = from.as_ref().map(|f| f.1.borrow().clone()).unwrap_or_default();
        if now != menu.update {
            menu.update = now;
        }
    }
    let turned = was != std::mem::discriminant(&menu.update);
    for (corner, _) in corners.iter().filter(|c| turned || c.1.is_added()) {
        let mut m = Maker { f: &fonts, n: buttons.iter().map(|b| b.0 + 1).max().unwrap_or(0) };
        commands.entity(corner).despawn_related::<Children>().with_children(|p| corner_text(p, &mut m, &menu.update));
    }
}

/// Le double du joueur porte sa tenue, et réagit quand il en change.
fn pose(time: Res<Time>, menu: Res<Menu>, set: Res<Settings>, mut you: Query<(&mut Wears, &mut Figure), With<You>>) {
    for (mut wears, mut f) in &mut you {
        if wears.0 != set.looks {
            wears.0 = set.looks;
            f.squash = -0.35;
        }
        let t = time.elapsed_secs();
        f.stance = match menu.page {
            _ if t < menu.glad => Stance::Cheer,
            Page::Title if (t * 0.11).fract() < 0.22 => Stance::Wave,
            _ => Stance::Stand,
        };
    }
}

fn window(
    set: Res<Settings>,
    menu: Res<Menu>,
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut commands: Commands,
) {
    if menu.photo {
        return;
    }
    if keys.just_pressed(KeyCode::F11) {
        commands.queue(|w: &mut World| {
            let mut s = w.resource_mut::<Settings>();
            s.fullscreen = !s.fullscreen;
            s.save();
        });
    }
    // F12 garde un souvenir dans le dossier Images.
    if keys.just_pressed(KeyCode::F12) {
        let dir =
            std::env::var_os("USERPROFILE").map_or_else(std::env::temp_dir, std::path::PathBuf::from).join("Pictures").join("Sacripants");
        let now = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
        match std::fs::create_dir_all(&dir) {
            Ok(()) => {
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join(format!("sacripants-{now}.png"))));
            }
            Err(e) => warn!("photo impossible : {e}"),
        }
    }
    let Ok(mut w) = windows.single_mut() else { return };
    let mode = if set.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    if w.mode != mode {
        w.mode = mode;
    }
}

// ------------------------------------------------------------ dessin

fn live(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    set: Res<Settings>,
    party: Res<Party>,
    mut texts: Query<(&Live, &mut Text)>,
    mut cells: Query<(&Cell, &mut Text), Without<Live>>,
    mut invites: Query<&mut Text, (With<Invite>, Without<Live>, Without<Cell>)>,
) {
    let t = time.elapsed_secs();
    let put = |text: &mut Mut<Text>, now: String| {
        if text.0 != now {
            text.0 = now;
        }
    };
    for (l, mut text) in &mut texts {
        put(&mut text, l.0(&menu, &set, t));
    }
    for mut text in &mut invites {
        put(&mut text, if party.code.is_empty() { "…".into() } else { party.code.clone() });
    }
    for (c, mut text) in &mut cells {
        let caret = c.0 == menu.code.len() && t.fract() < 0.55;
        put(&mut text, menu.code.chars().nth(c.0).map_or(if caret { "_" } else { "·" }.into(), String::from));
    }
}

/// Entoure ce qui est choisi en ce moment.
fn choices(set: Res<Settings>, party: Res<Party>, mut all: Query<(&Act, &mut Outline)>) {
    let radio = party.state.as_ref().map_or(0, |s| s.fixtures.radio);
    for (act, mut ring) in &mut all {
        let on = match *act {
            Act::Skin(k) => set.looks.skin == k,
            Act::HairColor(k) => set.looks.hair_color == k,
            Act::Cloth(k) => set.looks.cloth == k,
            Act::Tune(k) => radio == k,
            _ => continue,
        };
        let color = if on { hex(RED) } else { Color::NONE };
        if ring.color != color {
            ring.color = color;
        }
    }
}

/// Numérote les boutons d'une page au fil de sa construction.
struct Maker<'a> {
    f: &'a Fonts,
    n: usize,
}

impl Maker<'_> {
    fn plate(&mut self, p: &mut ChildSpawnerCommands, node: Node, face: Face, tilt: f32, act: Act, label: &str, size: f32, ink: u32) {
        let k = self.n;
        self.n += 1;
        let motion = Motion::new(k + 1, vec2(-900.0, 0.0), tilt).slide(16.0);
        p.spawn(button(node, face, 26.0, k, motion, act)).with_children(|p| {
            p.spawn(self.f.big(label, size, ink));
        });
    }
    /// Une grande ligne de menu.
    fn line(&mut self, p: &mut ChildSpawnerCommands, label: &str, act: Act) {
        let tilt = if self.n.is_multiple_of(2) { -1.3 } else { 1.0 };
        let first = self.n == 0;
        let (size, face) = if first { (60.0, Face(GOLD, 0xffdc6e)) } else { (40.0, Face(PAPER, GOLD)) };
        let node = Node {
            width: px(if first { 470.0 } else { 410.0 }),
            padding: UiRect::axes(px(26), px(if first { 13.0 } else { 9.0 })),
            ..default()
        };
        self.plate(p, node, face, tilt, act, label, size, PLUM);
    }
    fn small(&mut self, p: &mut ChildSpawnerCommands, label: &str, act: Act) {
        let node = Node { padding: UiRect::axes(px(30), px(8)), align_self: AlignSelf::FlexStart, ..default() };
        self.plate(p, node, Face(PAPER, GOLD), 0.0, act, label, 32.0, PLUM);
    }
    fn swatch(&mut self, p: &mut ChildSpawnerCommands, color: u32, act: Act) {
        let k = self.n;
        self.n += 1;
        p.spawn(button(
            Node { width: px(54), height: px(54), ..default() },
            Face(color, color),
            18.0,
            k,
            Motion::new(k / 4, vec2(-900.0, 0.0), 0.0),
            act,
        ))
        .insert(Outline::new(px(4), px(2), Color::NONE));
    }
    fn swatches(&mut self, p: &mut ChildSpawnerCommands, title: &str, colors: &[u32], act: fn(u8) -> Act) {
        p.spawn(self.f.label(title, 28.0, PLUM));
        p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(16), ..default() }).with_children(|p| {
            for (k, c) in colors.iter().enumerate() {
                self.swatch(p, *c, act(k as u8));
            }
        });
    }
    /// Les programmes de l'autoradio, deux par ligne ; le premier porte ce numéro.
    fn programmes(&mut self, p: &mut ChildSpawnerCommands, title: &str, names: &[&str], from: u8) {
        p.spawn(self.f.label(title, 28.0, PLUM));
        p.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(14), row_gap: px(16), ..default() }).with_children(|p| {
            for (k, name) in names.iter().enumerate() {
                let n = self.n;
                self.n += 1;
                let node = Node { width: px(330), padding: UiRect::axes(px(18), px(9)), ..default() };
                let motion = Motion::new(k / 2 + 1, vec2(-900.0, 0.0), 0.0);
                p.spawn(button(node, Face(0xffffff, 0xfff0c2), 18.0, n, motion, Act::Tune(from + k as u8)))
                    .insert(Outline::new(px(4), px(1), Color::NONE))
                    .with_children(|p| {
                        p.spawn(self.f.big(name, 26.0, PLUM));
                    });
            }
        });
    }
    /// Un choix qu'on fait défiler : ◄ valeur ►.
    fn stepper(&mut self, p: &mut ChildSpawnerCommands, title: &str, value: fn(&Menu, &Settings, f32) -> String, act: fn(i8) -> Act) {
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(18.0) }).with_children(|p| {
            p.spawn(self.f.big(title, 28.0, PLUM));
            p.spawn(row(14.0)).with_children(|p| {
                let node = || Node { width: px(58), height: px(54), ..default() };
                self.plate(p, node(), Face(PAPER, GOLD), 0.0, act(-1), "<", 30.0, PLUM);
                p.spawn(Node { width: px(120), justify_content: JustifyContent::Center, ..default() }).with_children(|p| {
                    p.spawn((self.f.big("", 30.0, PLUM), Live(value)));
                });
                self.plate(p, node(), Face(PAPER, GOLD), 0.0, act(1), ">", 30.0, PLUM);
            });
        });
    }
}

fn screen(node: Node) -> impl Bundle {
    (PageRoot, Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..node }, Pickable::IGNORE)
}

/// Le papier d'une page, posé à gauche ; le personnage reste visible à droite.
fn sheet(width: f32) -> impl Bundle {
    (
        plank(Node { width: px(width), padding: UiRect::all(px(38)), ..column(17.0) }, PAPER, 34.0),
        Motion::new(0, vec2(-1100.0, 0.0), -0.7),
        UiTransform::IDENTITY,
    )
}

fn hints(p: &mut ChildSpawnerCommands, f: &Fonts, list: &[(&str, &str)]) {
    p.spawn((Node { position_type: PositionType::Absolute, right: px(46), bottom: px(34), ..row(26.0) }, Pickable::IGNORE)).with_children(
        |p| {
            for (k, what) in list {
                p.spawn(row(10.0)).with_children(|p| {
                    key(p, f, k);
                    p.spawn((f.text(what, 25.0, 0xffffff), TextShadow { offset: vec2(0.0, 3.0), color: hex(PLUM) }));
                });
            }
        },
    );
}

/// Toutes les touches, d'un coup d'œil.
fn keyboard(p: &mut ChildSpawnerCommands, f: &Fonts) {
    let list = [
        ("ZQSD", "courir, deux fois Z pour filer"),
        ("Espace", "sauter, se débattre"),
        ("Maj", "marcher sur la pointe des pieds"),
        ("E", "prendre, parler, se servir"),
        ("F", "l'autre idée : manger, coiffer…"),
        ("Clic", "cogner, lancer, creuser, allumer"),
        ("Clic droit", "lancer, ou boule de neige"),
        ("R", "canne à pêche"),
        ("1 à 6", "gestes"),
        ("Tab", "carnet"),
        ("C", "carte"),
    ];
    let node = Node { position_type: PositionType::Absolute, right: px(70), top: px(210), padding: UiRect::all(px(30)), ..column(11.0) };
    p.spawn((plank(node, PAPER, 30.0), Motion::new(1, vec2(1100.0, 0.0), 0.8), UiTransform::IDENTITY)).with_children(|p| {
        for (k, what) in list {
            p.spawn(row(16.0)).with_children(|p| {
                p.spawn(Node { width: px(148), justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|p| key(p, f, k));
                p.spawn(f.text(what, 26.0, PLUM));
            });
        }
    });
}

/// La version du jeu, et la suivante s'il y en a une.
fn corner_text(p: &mut ChildSpawnerCommands, m: &mut Maker, update: &Update) {
    let f = m.f;
    p.spawn(f.text(VERSION, 22.0, PAPER));
    let (text, act) = match update {
        Update::None => return,
        Update::Coming { .. } => {
            let live = |m: &Menu, _: &Settings, _: f32| match &m.update {
                Update::Coming { version, part } => format!("La version {version} arrive… {part} %"),
                _ => String::new(),
            };
            p.spawn((f.text("", 22.0, PAPER), Live(live)));
            return;
        }
        Update::Ready { version } => (format!("La version {version} est prête !"), "Relancer le jeu"),
        Update::Manual { version } => (format!("La version {version} est sortie !"), "La télécharger"),
    };
    let node = Node { padding: UiRect::axes(px(28), px(20)), align_items: AlignItems::Center, ..column(14.0) };
    p.spawn((plank(node, PAPER, 28.0), Motion::new(0, vec2(700.0, 0.0), 0.8), UiTransform::IDENTITY)).with_children(|p| {
        p.spawn(f.text(&text, 27.0, PLUM));
        // Il entre avec sa planche : une entrée à lui le laisserait seul au milieu de l'écran.
        let node = Node { padding: UiRect::axes(px(26), px(7)), ..default() };
        p.spawn(button(node, Face(GOLD, 0xffdc6e), 26.0, m.n, Motion::settled(0.0), Act::Renew)).with_children(|p| {
            p.spawn(f.big(act, 32.0, PLUM));
        });
        m.n += 1;
    });
}

/// `busy` : on mène une journée, que l'on peut arrêter.
fn draw(commands: &mut Commands, f: &Fonts, page: Page, busy: bool) {
    let mut m = Maker { f, n: 0 };
    let left = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        padding: UiRect::left(px(78)),
        row_gap: px(20),
        ..default()
    };
    match page {
        Page::Title => {
            commands
                .spawn(screen(Node {
                    padding: UiRect { left: px(64), top: px(20), ..default() },
                    justify_content: JustifyContent::FlexStart,
                    ..left
                }))
                .with_children(|p| {
                    p.spawn((
                        ImageNode::new(f.logo.clone()),
                        Node { width: px(860), height: px(322), margin: UiRect::bottom(px(20)), ..default() },
                        Motion::new(0, vec2(0.0, -500.0), -1.5),
                        UiTransform::IDENTITY,
                        Pickable::IGNORE,
                    ));
                    p.spawn((Node { padding: UiRect::left(px(46)), ..column(19.0) }, Pickable::IGNORE)).with_children(|p| {
                        m.line(p, "Jouer", Act::Go(Page::Play));
                        m.line(p, "Rejoindre un ami", Act::Go(Page::Join));
                        m.line(p, "Mon garnement", Act::Go(Page::Me));
                        m.line(p, "Mon carnet", Act::Go(Page::Book));
                        m.line(p, "Réglages", Act::Go(Page::Settings));
                        m.line(p, "Quitter", Act::Quit);
                    });
                    hints(p, f, &[("Flèches", "choisir"), ("Entrée", "valider")]);
                    let corner = Node {
                        position_type: PositionType::Absolute,
                        right: px(28),
                        top: px(20),
                        align_items: AlignItems::FlexEnd,
                        ..column(14.0)
                    };
                    p.spawn((corner, Corner, Pickable::IGNORE));
                });
        }
        Page::Join => {
            commands.spawn(screen(left)).with_children(|p| minitel(p, &mut m));
        }
        Page::Me => {
            commands.spawn(screen(left)).with_children(|p| {
                p.spawn(sheet(690.0)).with_children(|p| {
                    p.spawn(f.label("Mon garnement", 54.0, RED));
                    let k = m.n;
                    m.n += 1;
                    let node = Node { height: px(70), ..default() };
                    p.spawn(button(node, Face(0xffffff, 0xfff0c2), 20.0, k, Motion::new(1, vec2(-900.0, 0.0), 0.0), Act::Name))
                        .with_children(|p| {
                            p.spawn((f.big("", 36.0, PLUM), Live(name_text)));
                        });
                    m.swatches(p, "Peau", &SKIN, Act::Skin);
                    m.stepper(p, "Coiffure", |_, s, _| format!("{} / {HAIRS}", s.looks.hair + 1), Act::Hair);
                    m.swatches(p, "Cheveux", &HAIR, Act::HairColor);
                    m.stepper(p, "Tenue", |_, s, _| format!("{} / {TORSOS}", s.looks.torso + 1), Act::Torso);
                    m.swatches(p, "Tissu", &CLOTH, Act::Cloth);
                    p.spawn(Node { margin: UiRect::top(px(10)), ..row(18.0) }).with_children(|p| {
                        m.small(p, "C'est moi !", Act::Back);
                        m.small(p, "Au hasard", Act::Random);
                    });
                });
            });
        }
        Page::Book => {
            commands.spawn(screen(left)).with_children(|p| book(p, &mut m));
        }
        Page::Settings => {
            commands.spawn(screen(left)).with_children(|p| {
                p.spawn(sheet(690.0)).with_children(|p| {
                    p.spawn(f.label("Réglages", 54.0, RED));
                    toggle(p, &mut m, "Plein écran", |_, s, _| yes(s.fullscreen), Act::Fullscreen);
                    m.stepper(p, "Image", |_, s, _| ["légère", "belle", "grandiose"][s.image.min(2) as usize].into(), Act::Image);
                    m.stepper(p, "Musique", |_, s, _| s.music.to_string(), Act::Music);
                    m.stepper(p, "Bruitages", |_, s, _| s.sounds.to_string(), Act::Sounds);
                    m.stepper(p, "Vitesse de la souris", |_, s, _| s.mouse.to_string(), Act::Mouse);
                    toggle(p, &mut m, "Regard inversé", |_, s, _| yes(s.invert), Act::Invert);
                    toggle(p, &mut m, "Mise à jour automatique", |_, s, _| yes(s.updates), Act::Updates);
                    p.spawn(Node { height: px(8), ..default() });
                    m.small(p, "Retour", Act::Back);
                });
                hints(p, f, &[("F11", "plein écran"), ("F12", "photo"), ("Échap", "retour")]);
            });
        }
        Page::Radio => {
            commands.spawn(screen(left)).with_children(|p| {
                p.spawn(sheet(766.0)).with_children(|p| {
                    p.spawn(f.label("L'autoradio", 54.0, RED));
                    m.programmes(p, "En direct, de vraies radios", &STATIONS.map(|s| s.name), 1);
                    m.programmes(p, "Les cassettes", &CASSETTES, STATIONS.len() as u8 + 1);
                    p.spawn(Node { margin: UiRect::top(px(8)), ..row(18.0) }).with_children(|p| {
                        m.small(p, "Éteindre", Act::Tune(0));
                        m.small(p, "Retour", Act::Back);
                    });
                });
                hints(p, f, &[("Flèches", "choisir"), ("Entrée", "écouter"), ("Échap", "retour")]);
            });
        }
        Page::Pause => {
            commands.spawn((screen(left), BackgroundColor(hex(crate::ui::DEEP).with_alpha(0.42)))).with_children(|p| {
                p.spawn((
                    f.label("On souffle un peu", 66.0, PAPER),
                    TextShadow { offset: vec2(0.0, 6.0), color: hex(PLUM) },
                    Motion::new(0, vec2(-900.0, 0.0), -1.5),
                    UiTransform::IDENTITY,
                ));
                m.line(p, "Reprendre", Act::Go(Page::Play));
                m.line(p, "Réglages", Act::Go(Page::Settings));
                if busy {
                    m.line(p, "Arrêter la journée", Act::Lobby);
                }
                m.line(p, "Rentrer au titre", Act::Title);
                p.spawn((
                    plank(
                        Node {
                            padding: UiRect::axes(px(26), px(12)),
                            align_self: AlignSelf::FlexStart,
                            margin: UiRect::top(px(14)),
                            ..row(18.0)
                        },
                        PAPER,
                        26.0,
                    ),
                    Motion::new(5, vec2(-900.0, 0.0), 0.8),
                    UiTransform::IDENTITY,
                ))
                .with_children(|p| {
                    p.spawn(f.text("Code pour vos amis", 26.0, PLUM));
                    p.spawn((f.big("", 44.0, RED), Invite));
                });
                keyboard(p, f);
            });
        }
        Page::Play => {}
    }
}

fn yes(on: bool) -> String {
    if on { "Oui" } else { "Non" }.into()
}

fn name_text(m: &Menu, s: &Settings, t: f32) -> String {
    match (m.naming, s.name.is_empty()) {
        (true, _) => format!("{}{}", s.name, if t.fract() < 0.55 { "|" } else { " " }),
        (false, true) => "Choisissez un nom".into(),
        (false, false) => s.name.clone(),
    }
}

fn toggle(p: &mut ChildSpawnerCommands, m: &mut Maker, title: &str, value: fn(&Menu, &Settings, f32) -> String, act: Act) {
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(18.0) }).with_children(|p| {
        p.spawn(m.f.big(title, 28.0, PLUM));
        let k = m.n;
        m.n += 1;
        p.spawn(button(
            Node { width: px(264), height: px(54), ..default() },
            Face(PAPER, GOLD),
            20.0,
            k,
            Motion::new(k + 1, vec2(-900.0, 0.0), 0.0),
            act,
        ))
        .with_children(|p| {
            p.spawn((m.f.big("", 30.0, PLUM), Live(value)));
        });
    });
}

/// L'écran d'un Minitel : fond noir, huit gris, et le bip qui va avec.
fn minitel(p: &mut ChildSpawnerCommands, m: &mut Maker) {
    let f = m.f;
    let case = plank(
        Node { width: px(850), padding: UiRect { left: px(34), right: px(34), top: px(34), bottom: px(24) }, ..column(22.0) },
        0xc9b48f,
        40.0,
    );
    p.spawn((case, Motion::new(0, vec2(-1100.0, 0.0), -0.7), UiTransform::IDENTITY)).with_children(|p| {
        let glass = Node {
            padding: UiRect::all(px(34)),
            border: px(6).all(),
            border_radius: BorderRadius::all(px(30)),
            align_items: AlignItems::Center,
            ..column(20.0)
        };
        p.spawn((glass, BackgroundColor(hex(0x10131a)), BorderColor::all(hex(0x5c4c36)))).with_children(|p| {
            p.spawn(Node { width: percent(100), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|p| {
                p.spawn(f.big("3615 SACRI", 32.0, 0x10131a)).insert(BackgroundColor(hex(0xe8ebf0)));
                p.spawn(f.big("C", 32.0, 0xaab0bb));
            });
            p.spawn(f.big("Code de votre ami", 40.0, 0xe8ebf0));
            p.spawn(row(16.0)).with_children(|p| {
                for k in 0..CODE {
                    p.spawn((
                        Node {
                            width: px(92),
                            height: px(112),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(px(6)),
                            ..default()
                        },
                        BackgroundColor(hex(0x232936)),
                        BorderColor::all(hex(0xe8ebf0)),
                    ))
                    .with_children(|p| {
                        p.spawn((f.big("", 78.0, 0xffffff), Cell(k)));
                    });
                }
            });
            p.spawn(Node { height: px(40), ..default() }).with_children(|p| {
                p.spawn((
                    f.text("", 28.0, 0xffd24a),
                    Live(|m, _, _| if m.note.is_empty() { "Six lettres ou chiffres, puis Envoi.".into() } else { m.note.clone() }),
                ));
            });
        });
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(px(10), px(4)), ..default() }).with_children(
            |p| {
                let node = || Node { padding: UiRect::axes(px(34), px(9)), ..default() };
                m.plate(p, node(), Face(GOLD, 0xffdc6e), 0.0, Act::Dial, "Envoi", 34.0, PLUM);
                m.plate(p, node(), Face(PAPER, GOLD), 0.0, Act::Title, "Sommaire", 34.0, PLUM);
            },
        );
    });
}

/// Le carnet : ce que l'on a déjà déniché, toutes parties confondues.
fn book(p: &mut ChildSpawnerCommands, m: &mut Maker) {
    let f = m.f;
    p.spawn(sheet(760.0)).with_children(|p| {
        p.spawn(f.label("Mon carnet", 54.0, RED));
        p.spawn((
            f.text("", 28.0, PLUM),
            Live(|_, s, _| {
                let n = s.found.len() as u32;
                format!("{n} clin{} d'œil déniché{} sur {}", plural(n), plural(n), SECRETS.len())
            }),
        ));
        for (kind, color) in
            [(Kind::SciFi, 0x4f86c6), (Kind::Film, 0xe4572e), (Kind::Game, 0x76b041), (Kind::Manga, 0xe06aa0), (Kind::Retro, 0xa56cc1)]
        {
            let all = SECRETS.iter().filter(|s| s.kind == kind).count();
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(20.0) }).with_children(|p| {
                p.spawn(f.big(kind.name(), 30.0, PLUM));
                p.spawn(Node { column_gap: px(5), ..default() }).with_children(|p| {
                    for k in 0..all {
                        p.spawn((
                            Node {
                                width: px(23),
                                height: px(23),
                                border: px(3).all(),
                                border_radius: BorderRadius::all(px(7)),
                                ..default()
                            },
                            BackgroundColor(hex(SHADE)),
                            BorderColor::all(hex(PLUM)),
                            Tick { kind, k, color },
                        ));
                    }
                });
            });
        }
        p.spawn(f.text("Une page se remplit à chaque découverte. Le reste, il faut le chercher.", 25.0, 0x7a5c80));
        m.small(p, "Refermer", Act::Back);
    });
}

/// Une case du carnet, remplie quand on a trouvé ce clin d'œil.
#[derive(Component)]
struct Tick {
    kind: Kind,
    k: usize,
    color: u32,
}

fn ticks(set: Res<Settings>, mut all: Query<(&Tick, &mut BackgroundColor), Added<Tick>>) {
    for (t, mut paint) in &mut all {
        let found = SECRETS.iter().enumerate().filter(|(k, s)| s.kind == t.kind && set.found.contains(&(*k as u8))).count();
        if t.k < found {
            paint.0 = hex(t.color);
        }
    }
}
