//! Les écrans du village, en plein écran : la borne, le Minitel, et le cube, qui n'en est pas un mais se tient de près.
//! `hud.rs` ouvre la page (`Sheet::Screen`) ; ici, on la fait vivre. Les jeux eux-mêmes sont dans `crates/arcade`.

mod cube;
mod frame;
mod tube;

use arcade::cab::Cab;
use arcade::minitel::Minitel;
use arcade::toy::Toy;
use arcade::{Best, Canvas, Feat, Letter, Murmur, Out, Pad, Screen, Town, key};
use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::{CursorMoved, CursorOptions, PrimaryWindow};
use game::play::{EVENING, MORNING};
use game::{Act, Event, PRANKS, secret, secrets};
use world::signs::signs;
use world::whispers;

use self::cube::{Plastic, Watch};
use self::frame::FnKey;
use self::tube::{Case, Place, Tube};
use crate::controls::{Controls, Deed};
use crate::hud::{Hud, Regions, Slot, decide};
use crate::look::sky::darkness;
use crate::look::{Hour, Land};
use crate::pages::Sheet;
use crate::party::{Heard, Party};
use crate::settings::Settings;
use crate::sound::{Beep, Jingle};
use crate::stroll::Hero;
use crate::ui::{Fonts, GOLD, hex};
use crate::voice::Talk;

/// Devant tout le reste, sauf les mots du dehors.
const FRONT: GlobalZIndex = GlobalZIndex(40);
/// Au-delà, on ne nous a pas poussé : on nous a emporté.
const DRAGGED: f32 = 2.5;

enum Kind {
    /// Une image de vieux tube : la borne ou le Minitel.
    Glass {
        screen: Box<dyn Screen>,
        canvas: Box<Canvas>,
        image: Handle<Image>,
        tube: Handle<Tube>,
    },
    Cube(Handle<Plastic>),
}

struct Open {
    k: u8,
    kind: Kind,
    town: Town,
    /// Le tour de la partie que raconte `town`.
    told: u32,
    /// Où se tient le personnage.
    at: Vec3,
    age: f32,
    /// La touche qui a ouvert l'écran n'est pas encore relâchée.
    eager: bool,
    light: Vec3,
}

#[derive(Resource, Default)]
pub struct Screens {
    open: Option<Open>,
    /// On repose le cube comme on l'a laissé.
    toy: Option<Box<Toy>>,
    mail: Vec<(String, String)>,
    /// Une nouvelle qui nous concerne, jusqu'à cet instant.
    word: Option<(String, f32)>,
    /// La souris, en pixels de la fenêtre.
    pointer: Vec2,
    /// Depuis combien de temps elle n'a pas bougé.
    still: f32,
    /// Sur la toile, la manette vient de mener la flèche : A clique. Sinon, il suit le lien choisi.
    points: bool,
    /// Un essai joue à notre place.
    pilot: bool,
}

impl Screens {
    /// Pour les essais : le jeu en cours se joue tout seul, ou le cube se range.
    pub fn pilot(&mut self) {
        self.pilot = !self.pilot;
        if let (Some(Open { kind: Kind::Cube(_), .. }), Some(toy)) = (&self.open, &mut self.toy) {
            toy.cheat();
            self.pilot = false;
        }
    }
}

pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((UiMaterialPlugin::<Tube>::default(), UiMaterialPlugin::<Plastic>::default()))
            .init_resource::<Screens>()
            .add_systems(Update, (listen, run, dress, banner).chain().after(decide))
            .add_systems(PostUpdate, tidy_cursor);
    }
}

// ------------------------------------------------------------ les mains

/// Le clavier et la souris, tels qu'un écran les attend.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    letters: MessageReader<'w, 's, KeyboardInput>,
    wheel: MessageReader<'w, 's, MouseWheel>,
    moves: MessageReader<'w, 's, CursorMoved>,
}

/// Ce que vaut chaque touche, quoi qu'il arrive.
const KEYS: [(KeyCode, u16); 14] = [
    (KeyCode::ArrowUp, key::UP),
    (KeyCode::ArrowDown, key::DOWN),
    (KeyCode::ArrowLeft, key::LEFT),
    (KeyCode::ArrowRight, key::RIGHT),
    (KeyCode::Enter, key::START),
    (KeyCode::NumpadEnter, key::START),
    (KeyCode::Tab, key::TAB),
    (KeyCode::ShiftLeft, key::SHIFT),
    (KeyCode::ShiftRight, key::SHIFT),
    (KeyCode::Home, key::HOME),
    (KeyCode::End, key::AGAIN),
    (KeyCode::PageDown, key::NEXT),
    (KeyCode::PageUp, key::PREV),
    (KeyCode::Delete, key::RUB),
];
/// Et les lettres, quand on n'est pas en train d'écrire.
const LETTERS: [(KeyCode, u16); 6] = [
    (KeyCode::KeyW, key::UP),
    (KeyCode::KeyS, key::DOWN),
    (KeyCode::KeyA, key::LEFT),
    (KeyCode::KeyD, key::RIGHT),
    (KeyCode::Space, key::A),
    (KeyCode::KeyB, key::B),
];
/// Les chiffres du haut d'un clavier français demandent Maj : ici, la touche suffit.
const DIGITS: [KeyCode; 10] = [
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

/// Ce que vaut chaque bouton de la manette devant cet écran ; `None` : le cube.
fn thumbs(controls: &Controls, before: Option<Case>, points: &mut bool, pad: &mut Pad) {
    use GamepadButton::*;
    let mut on = |b: GamepadButton, bits: u16| {
        pad.held |= if controls.pad_down(b) { bits } else { 0 };
        pad.hit |= if controls.pad_hit(b) { bits } else { 0 };
    };
    match before {
        Some(Case::Cabinet) => {
            for (b, bits) in
                [(South, key::A), (West, key::A), (East, key::B), (North, key::B), (Start, key::START), (LeftTrigger, key::BACK)]
            {
                on(b, bits);
            }
        }
        Some(Case::Minitel) => {
            for (b, bits) in [
                (South, key::START),
                (East, key::PREV),
                (West, key::RUB),
                (North, key::HOME),
                (Start, key::START),
                (LeftTrigger, key::PREV),
                (RightTrigger, key::NEXT),
                (RightThumb, key::AGAIN),
            ] {
                on(b, bits);
            }
            // Tenir la croix fait défiler les numéros.
            pad.hit |= if controls.pad && controls.hit(Deed::Up) { key::UP } else { 0 };
            pad.hit |= if controls.pad && controls.hit(Deed::Down) { key::DOWN } else { 0 };
        }
        Some(Case::Computer) => {
            *points |= controls.gaze != Vec2::ZERO;
            // Un lien ou une case choisis au bouton reprennent la main à la flèche.
            *points &= ![LeftTrigger, RightTrigger, DPadUp, DPadDown, DPadLeft, DPadRight].into_iter().any(|b| controls.pad_hit(b));
            let push = if *points { 0 } else { key::START | key::A };
            for (b, bits) in [
                (South, push),
                (East, key::BACK),
                (West, key::B),
                (North, key::HOME),
                (LeftTrigger, key::TAB | key::SHIFT),
                (RightTrigger, key::TAB),
            ] {
                on(b, bits);
            }
            for b in [South, RightTrigger2] {
                let clicks = b != South || *points;
                pad.down |= clicks && controls.pad_down(b);
                pad.click |= clicks && controls.pad_hit(b);
            }
        }
        // Le cube : une tranche par bouton. La gâchette gauche les fait tourner à l'envers.
        None => {
            let back = controls.pad_down(LeftTrigger2);
            for (b, c) in [(North, 'h'), (South, 'b'), (West, 'g'), (East, 'd'), (RightTrigger, 'a'), (LeftTrigger, 'p')] {
                if controls.pad_hit(b) {
                    pad.typed.push(if back { c.to_ascii_uppercase() } else { c }.into());
                }
            }
            for (b, c) in [(Start, 'm'), (RightThumb, 'r')] {
                if controls.pad_hit(b) {
                    pad.typed.push(c.into());
                }
            }
            on(RightTrigger2, key::BACK);
        }
    }
    for (b, bit) in [(DPadUp, key::UP), (DPadDown, key::DOWN), (DPadLeft, key::LEFT), (DPadRight, key::RIGHT)] {
        let (held, hit) = controls.lean(b);
        pad.held |= if held { bit } else { 0 };
        pad.hit |= if hit { bit } else { 0 };
    }
}

/// Le seul endroit où l'on lit le clavier et la souris. `writes` : les lettres servent à écrire.
fn read_pad(hands: &mut Hands, writes: bool, pointer: &mut Vec2, scale: f32) -> Pad {
    let mut pad = Pad::default();
    let letters = LETTERS.iter().filter(|_| !writes);
    let rub = (KeyCode::Backspace, if writes { key::RUB } else { key::BACK });
    for (code, bit) in KEYS.iter().chain(letters).chain([&rub]) {
        if hands.keys.pressed(*code) {
            pad.held |= bit;
        }
        if hands.keys.just_pressed(*code) {
            pad.hit |= bit;
        }
    }
    for k in hands.letters.read().filter(|k| k.state == ButtonState::Pressed) {
        // Effacer se répète tant qu'on appuie, comme partout.
        if k.repeat && k.key_code == KeyCode::Backspace && writes {
            pad.hit |= key::RUB | key::STILL;
        }
        let digit = DIGITS.iter().position(|d| *d == k.key_code).and_then(|d| char::from_digit(d as u32, 10));
        let text = k.text.as_ref().map(|t| t.to_string()).unwrap_or_default();
        pad.typed.extend(text.chars().filter(|c| !c.is_control()).map(|c| Letter { c, digit }));
    }
    for w in hands.wheel.read() {
        pad.wheel += w.y / if w.unit == MouseScrollUnit::Line { 1.0 } else { 40.0 };
    }
    if let Some(m) = hands.moves.read().last() {
        *pointer = m.position * scale;
        pad.moved = true;
    }
    pad.down = hands.mouse.pressed(MouseButton::Left);
    pad.click = hands.mouse.just_pressed(MouseButton::Left);
    if hands.mouse.just_pressed(MouseButton::Right) {
        pad.hit |= key::B;
    }
    pad
}

// ------------------------------------------------------------ ce qui se passe dehors

/// Retient le courrier, et referme l'écran de ceux qui viennent de se faire attraper.
fn listen(
    time: Res<Time>,
    (party, hero, talk): (Res<Party>, Res<Hero>, Res<Talk>),
    (mut hud, mut screens): (ResMut<Hud>, ResMut<Screens>),
    mut heard: MessageReader<Heard>,
) {
    let now = time.elapsed_secs();
    let on = matches!(hud.sheet, Some(Sheet::Screen(_)));
    let mut hey = hero.stun > 0.0 || party.me().is_some_and(|m| m.by.is_some());
    hey |= screens.open.as_ref().is_some_and(|o| o.at.distance(hero.walker.at) > DRAGGED);
    for Heard(e) in heard.read() {
        match e {
            Event::Mail { player, text } if !talk.mutes(&party, *player) => {
                screens.mail.push((party.name(*player).into(), text.clone()));
                // Le Minitel compte les messages pour savoir s'il en est arrivé : on en jette beaucoup, mais rarement.
                if screens.mail.len() > 60 {
                    screens.mail.drain(..40);
                }
            }
            Event::Joined(id) if *id == party.me => screens.mail.clear(),
            Event::Caught { player, .. } => hey |= *player == party.me,
            Event::Points { player, points, why } if *player == party.me => screens.word = Some((format!("{why} : +{points}"), now + 4.0)),
            Event::Record { player, game, points } => {
                let Some(feat) = Feat::from_u8(*game) else { continue };
                let who = if *player == party.me { "Record battu".into() } else { format!("{} bat le record", party.name(*player)) };
                screens.word = Some((format!("{who} : {}, {}", feat.name(), feat.show(*points)), now + 5.0));
            }
            _ => {}
        }
    }
    if on && hey {
        hud.sheet = None;
        hud.say("Eh ! On jouait, là !", now);
    }
}

/// De 0 à 24 : le jeu commence à huit heures et la fête à vingt.
fn oclock(phase: f32) -> f32 {
    let day = (phase - MORNING) / (EVENING - MORNING);
    if (0.0..=1.0).contains(&day) {
        return 8.0 + day * 12.0;
    }
    let night = (phase - EVENING).rem_euclid(1.0) / (1.0 - EVENING + MORNING);
    (20.0 + night * 12.0) % 24.0
}

/// Un murmure, tel que le Minitel le raconte : le mot, la réponse, et les signes qu'il livre.
fn murmur(k: usize, w: &whispers::Whisper, far: &[u8]) -> Murmur {
    let sign = |s: &u8| {
        let s = &signs()[usize::from(*s) % signs().len()];
        (s.name.to_string(), s.lines.iter().map(|l| l.iter().map(|p| (p.x, p.y)).collect()).collect())
    };
    Murmur { word: w.word.into(), answer: w.answer.into(), signs: far[whispers::share(k)].iter().map(sign).collect() }
}

/// Ce que le village a de neuf à raconter à ses écrans.
fn gossip(party: &Party, set: &Settings, land: &Land, mail: &[(String, String)]) -> Town {
    let (Some(state), Some(me)) = (&party.state, party.me()) else { return Town::default() };
    let best = |r: &game::Record| {
        let feat = Feat::from_u8(r.game)?;
        Some(Best { feat, points: r.points, tag: r.tag.clone(), name: r.name.clone(), mine: r.name == me.name })
    };
    let hidden = secrets::SECRETS.iter().enumerate().filter(|(k, _)| me.secrets & (1 << k) == 0);
    let wink = |s: &secrets::Secret| {
        let zone = land.0.zone(vec3(s.x, land.0.ground(s.x, s.z), s.z)).map_or("Quelque part sur l'île", |z| z.name);
        (s.kind.name().to_string(), zone.to_string())
    };
    Town {
        name: me.name.clone(),
        tag: set.tag.clone(),
        bests: state.records.iter().filter_map(best).collect(),
        mine: set.scores.iter().filter_map(|(k, n)| Some((Feat::from_u8(*k)?, *n))).collect(),
        friends: state.players.iter().filter(|p| p.online && p.id != me.id).map(|p| p.name.clone()).collect(),
        mail: mail.to_vec(),
        pranks: PRANKS
            .iter()
            .filter(|e| !e.secret && me.pranks & e.prank.bit() == 0)
            .map(|e| (e.title.into(), e.hint.into(), e.points))
            .collect(),
        winks: hidden.map(|(_, s)| wink(s)).collect(),
        done: [me.pranks.count_ones(), PRANKS.len() as u32, me.secrets.count_ones(), secrets::SECRETS.len() as u32],
        hour: oclock(party.phase()),
        sky: state.fixtures.dragon.then(|| "Un dragon tourne au-dessus de l'île. Risque d'averses de flammes.".into()),
        whispers: whispers::WHISPERS.iter().enumerate().map(|(k, w)| murmur(k, w, &state.fixtures.far)).collect(),
        guests: set.guests.clone(),
        visits: set.visits,
        thumbs: false,
    }
}

// ------------------------------------------------------------ la vie d'un écran

fn run(
    mut commands: Commands,
    (time, clock): (Res<Time<Real>>, Res<Time>),
    (party, hero, land, hour): (Res<Party>, Res<Hero>, Res<Land>, Res<Hour>),
    (mut hud, mut screens, mut set, mut jingle): (ResMut<Hud>, ResMut<Screens>, ResMut<Settings>, ResMut<Jingle>),
    (mut hands, controls): (Hands, Res<Controls>),
    (mut window, buttons): (Query<&mut Window, With<PrimaryWindow>>, Query<(&FnKey, &ComputedNode, &UiGlobalTransform)>),
    (mut images, mut tubes, mut plastics): (ResMut<Assets<Image>>, ResMut<Assets<Tube>>, ResMut<Assets<Plastic>>),
    (mut regions, mut beeps): (ResMut<Regions>, MessageWriter<Beep>),
) {
    let screens = &mut *screens;
    let Ok(mut window) = window.single_mut() else { return };
    let want = if let Some(Sheet::Screen(k)) = hud.sheet { Some(k) } else { None };
    if screens.open.as_ref().map(|o| o.k) != want {
        screens.open = None;
        screens.pilot = false;
        regions.keep(&mut commands, Slot::Screen, None, |c, _| c.spawn_empty().id());
        if let Some(k) = want {
            if k as usize == secret::MINITEL {
                set.visits += 1;
                set.save();
            }
            screens.still = 9.0;
            let seed = clock.elapsed_secs().to_bits();
            screens.pointer = window.physical_cursor_position().unwrap_or(window.physical_size().as_vec2() / 2.0);
            let kind = match k as usize {
                secret::CUBE => {
                    screens.toy.get_or_insert_with(|| Box::new(Toy::new(seed)));
                    let plastic = plastics.add(Plastic { look: default() });
                    regions.keep(&mut commands, Slot::Screen, Some("cube".into()), |c, _| {
                        c.spawn((full(), MaterialNode(plastic.clone()), FRONT, Pickable::IGNORE)).id()
                    });
                    Kind::Cube(plastic)
                }
                which => {
                    let screen: Box<dyn Screen> =
                        if which == secret::ARCADE { Box::new(Cab::new(seed)) } else { Box::new(Minitel::default()) };
                    let (w, h) = screen.size();
                    let canvas = Box::new(Canvas::new(w, h));
                    let image = images.add(tube::blank(&canvas));
                    let tube = tubes.add(Tube { glass: default(), image: image.clone() });
                    regions.keep(&mut commands, Slot::Screen, Some("tube".into()), |c, _| {
                        c.spawn((full(), MaterialNode(tube.clone()), FRONT, Pickable::IGNORE)).id()
                    });
                    Kind::Glass { screen, canvas, image, tube }
                }
            };
            let town = gossip(&party, &set, &land, &screens.mail);
            let (at, told) = (hero.walker.at, party.turn);
            screens.open = Some(Open { k, kind, town, told, at, age: 0.0, eager: true, light: Vec3::ZERO });
        }
    }
    let Some(open) = &mut screens.open else {
        // Ce que l'on tape en se promenant n'est pas pour nous.
        hands.letters.clear();
        hands.wheel.clear();
        hands.moves.clear();
        jingle.0 = None;
        return;
    };

    let dt = time.delta_secs().min(0.1);
    open.age += dt;
    if open.told != party.turn || open.town.mail.len() != screens.mail.len() || open.town.guests.len() != set.guests.len() {
        open.told = party.turn;
        open.town = gossip(&party, &set, &land, &screens.mail);
    }
    (open.town.hour, open.town.thumbs) = (oclock(party.phase()), controls.pad);

    let writes = match &open.kind {
        Kind::Glass { screen, .. } => screen.writes(),
        Kind::Cube(_) => true,
    };
    let mut pad = read_pad(&mut hands, writes, &mut screens.pointer, window.scale_factor());
    let before = match &open.kind {
        Kind::Glass { screen, .. } => Some(case(open.k, screen.size())),
        Kind::Cube(_) => None,
    };
    thumbs(&controls, before, &mut screens.points, &mut pad);
    if before == Some(Case::Computer) && controls.gaze != Vec2::ZERO {
        // Le stick droit pousse la vraie flèche : ce que l'on voit est ce que l'on vise.
        let size = window.physical_size().as_vec2();
        let speed = size.y * 0.9 * set.stick as f32 / 100.0;
        screens.pointer = (screens.pointer + controls.gaze * vec2(1.0, -1.0) * speed * dt).clamp(Vec2::ZERO, size - 1.0);
        window.set_physical_cursor_position(Some(screens.pointer.as_dvec2()));
        pad.moved = true;
    }
    screens.still = if pad.moved { 0.0 } else { screens.still + dt };
    open.eager &= controls.down(Deed::Use);
    if open.eager {
        pad.typed.clear();
        (pad.held, pad.hit) = (0, 0);
    }
    // Une touche de fonction, enfoncée du bout du curseur.
    let under = buttons.iter().find(|(_, node, place)| node.contains_point(**place, screens.pointer)).map(|(k, ..)| k.0);
    if let Some(code) = under.filter(|_| pad.click) {
        pad.hit |= code;
        if code == 0 {
            hud.sheet = None;
        }
    }

    let mut out = Out::default();
    let size = window.physical_size().as_vec2().max(Vec2::ONE);
    let now = clock.elapsed_secs();
    match &mut open.kind {
        Kind::Glass { screen, canvas, image, tube } => {
            let place = Place::new(case(open.k, screen.size()), size, screen.size());
            pad.at = place.aim(screens.pointer).filter(|_| under.is_none());
            pad.click &= pad.at.is_some();
            screen.autopilot(screens.pilot);
            screen.step(&pad, dt, &open.town, &mut out);
            jingle.0 = screen.song();
            let (w, h) = screen.size();
            if (canvas.w, canvas.h) != (w, h) {
                **canvas = Canvas::new(w, h);
                *image = images.add(tube::blank(canvas));
            }
            screen.draw(canvas, &open.town);
            if let Some(mut image) = images.get_mut(&*image) {
                let mut data = image.data.take().unwrap_or_default();
                canvas.rgba(&mut data);
                open.light = open.light.lerp(tube::mean(&data), 1.0 - (-9.0 * dt).exp());
                image.data = Some(data);
            }
            if let Some(mut t) = tubes.get_mut(&*tube) {
                let place = Place::new(case(open.k, (w, h)), size, (w, h));
                *t = Tube { glass: place.glass(now, (open.age / 0.55).min(1.0), open.light), image: image.clone() };
            }
        }
        Kind::Cube(plastic) => {
            let Some(toy) = &mut screens.toy else { return };
            // Le cube se vise depuis le milieu, en demi-hauteurs de fenêtre.
            let at = (screens.pointer - size / 2.0) / (size.y / 2.0);
            pad.at = Some((at.x, at.y));
            toy.step(&pad, dt, &open.town, &mut out);
            jingle.0 = None;
            if let Some(mut p) = plastics.get_mut(&*plastic) {
                p.look = cube::look(toy, now, darkness(hour.phase));
            }
        }
    }

    for b in out.bips {
        beeps.write(Beep(b));
    }
    for text in out.mails {
        party.act(Act::Mail(text));
    }
    for k in out.heard {
        party.act(Act::Whisper(k));
    }
    let mut keep = false;
    for s in out.scores {
        let game = s.feat as u8;
        if set.scores.get(&game).is_none_or(|b| s.feat.beats(s.points, *b)) {
            set.scores.insert(game, s.points);
        }
        set.tag = s.tag.clone();
        party.act(Act::Score { game, points: s.points, tag: s.tag });
        keep = true;
    }
    for name in out.signed {
        set.guests.push(name);
        let extra = set.guests.len().saturating_sub(30);
        set.guests.drain(..extra);
        keep = true;
    }
    if keep {
        set.save();
        open.town = gossip(&party, &set, &land, &screens.mail);
    }
}

fn full() -> Node {
    Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }
}

/// Le meuble qui va avec cet écran : le web s'affiche sur un ordinateur, ne demandez pas comment.
fn case(k: u8, size: (i32, i32)) -> Case {
    if k as usize == secret::ARCADE {
        Case::Cabinet
    } else if size.0 == arcade::web::W {
        Case::Computer
    } else {
        Case::Minitel
    }
}

// ------------------------------------------------------------ autour

fn dress(
    mut commands: Commands,
    (screens, fonts, ui, controls): (Res<Screens>, Res<Fonts>, Res<UiScale>, Res<Controls>),
    window: Query<&Window, With<PrimaryWindow>>,
    mut regions: ResMut<Regions>,
    mut watches: Query<&mut Text, With<Watch>>,
    mut keys: Query<(&ComputedNode, &UiGlobalTransform, &mut BorderColor), With<FnKey>>,
) {
    let f = &*fonts;
    let Ok(window) = window.single() else { return };
    let size = window.physical_size().as_vec2();
    let unit = ui.0 * window.scale_factor();
    let place = screens.open.as_ref().and_then(|o| match &o.kind {
        Kind::Glass { canvas, .. } => Some(Place::new(case(o.k, (canvas.w, canvas.h)), size, (canvas.w, canvas.h))),
        Kind::Cube(_) => None,
    });
    let toy = screens.open.as_ref().filter(|o| matches!(o.kind, Kind::Cube(_))).and_then(|o| Some((screens.toy.as_deref()?, &o.town)));
    let above = GlobalZIndex(FRONT.0 + 1);

    let want = place.map(|p| format!("{:?}{size}{unit}", p.case)).or(toy.map(|_| format!("cube{}", controls.pad)));
    regions.keep(&mut commands, Slot::Frame, want, |c, _| {
        c.spawn((full(), above, Pickable::IGNORE))
            .with_children(|p| match place {
                Some(place) => frame::dress(p, f, &place, unit),
                None => cube::help(p, f, controls.pad),
            })
            .id()
    });
    regions.keep(&mut commands, Slot::Dash, toy.map(|(t, town)| cube::state(t, town)), |c, fresh| {
        c.spawn((full(), above, Pickable::IGNORE))
            .with_children(|p| {
                if let Some((t, town)) = toy {
                    cube::dash(p, f, t, town, fresh);
                }
            })
            .id()
    });
    if let (Some((t, _)), Ok(mut text)) = (toy, watches.single_mut()) {
        let now = cube::watch(t);
        if text.0 != now {
            text.0 = now;
        }
    }
    for (node, at, mut edge) in &mut keys {
        let c = hex(if node.contains_point(*at, screens.pointer) { GOLD } else { 0x241a15 });
        if edge.top != c {
            *edge = BorderColor::all(c);
        }
    }
}

/// Le monde continue : ce qui compte passe en haut de l'écran.
fn banner(
    mut commands: Commands,
    time: Res<Time>,
    (party, hud, fonts): (Res<Party>, Res<Hud>, Res<Fonts>),
    mut screens: ResMut<Screens>,
    mut regions: ResMut<Regions>,
) {
    let now = time.elapsed_secs();
    screens.word.take_if(|w| now > w.1);
    let flash = party.state.as_ref().and_then(|s| s.flash.as_ref());
    let soon = party.state.as_ref().and_then(|s| s.herald).map(|h| (h.kind.title(), (-party.since(h.at)).ceil().max(0.0) as i32));
    let news = match (flash, &screens.word) {
        _ if screens.open.is_none() && !hud.plays() => None,
        _ if hud.hunted() => Some(("On vous court après !".to_string(), "Lâchez tout !".to_string(), true)),
        (Some(x), _) => Some(("Défi éclair !".into(), x.title.clone(), true)),
        _ if hud.asked().is_some() => hud.asked().map(|t| (t.to_string(), "Fermez l'écran pour répondre".to_string(), true)),
        _ if soon.is_some() => soon.map(|(title, left)| (format!("Dans {left} s"), title.to_string(), true)),
        (None, Some(w)) => Some((w.0.clone(), String::new(), false)),
        _ => None,
    };
    regions.keep(&mut commands, Slot::Banner, news.as_ref().map(|n| format!("{n:?}")), |c, fresh| {
        // Au-dessus du cube, le chrono a déjà la première place.
        let low = matches!(screens.open.as_ref().map(|o| &o.kind), Some(Kind::Cube(_)));
        let node = Node { top: px(if low { 136.0 } else { 14.0 }), justify_content: JustifyContent::Center, height: auto(), ..full() };
        c.spawn((node, GlobalZIndex(FRONT.0 + 5), Pickable::IGNORE))
            .with_children(|p| {
                if let Some((title, sub, urgent)) = &news {
                    frame::banner(p, &fonts, title, sub, *urgent, fresh);
                }
            })
            .id()
    });
}

/// Sur la borne, la souris ne se montre que si on la bouge : une flèche au milieu du labyrinthe ferait mauvais genre.
fn tidy_cursor(screens: Res<Screens>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>, mut hidden: Local<bool>) {
    let hide = screens.still > 1.5 && screens.open.as_ref().is_some_and(|o| o.k as usize == secret::ARCADE);
    let Ok(mut c) = cursor.single_mut() else { return };
    if hide && c.visible {
        c.visible = false;
    } else if *hidden && !hide {
        // `menu.rs` ne reprend le curseur que s'il le voit : on le lui rend.
        c.visible = true;
    }
    *hidden = hide;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_village_clock_turns_once() {
        assert!((oclock(MORNING) - 8.0).abs() < 0.01 && (oclock(EVENING) - 20.0).abs() < 0.01);
        assert!((oclock(0.88) - 2.0).abs() < 0.1, "{}", oclock(0.88));
        assert!((0..100).all(|k| (0.0..24.0).contains(&oclock(k as f32 / 100.0))));
    }

    #[test]
    fn no_whisper_hides_behind_a_listed_service() {
        for w in &whispers::WHISPERS {
            assert!(arcade::minitel::CODES.iter().all(|c| c.0 != format!("3615 {}", w.word)), "{}", w.word);
        }
    }

    #[test]
    fn no_key_means_two_things() {
        for (k, (code, _)) in KEYS.iter().chain(&LETTERS).enumerate() {
            assert!(!KEYS.iter().chain(&LETTERS).skip(k + 1).any(|(c, _)| c == code), "{code:?}");
        }
        assert!(!KEYS.iter().chain(&LETTERS).any(|(c, _)| *c == KeyCode::Escape), "Échap ferme, toujours");
    }
}
