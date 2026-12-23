//! Mode de vérification : rejoue une suite de gestes dans le vrai jeu, et prend des photos en chemin.
//! `sacripants --script "joue; attend 3; va 5.5,-63; regarde 180,20,6; tape E; tiens W 1.5; photo balancoire"`
//!
//! Les touches passent par les mêmes ressources que le clavier : tout le reste du jeu ignore qu'il s'agit d'un test.

use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::input::ButtonState;
use bevy::input::InputSystems;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::ui::UiGlobalTransform;
use bevy::window::{CursorMoved, FileDragAndDrop, PresentMode, PrimaryWindow, WindowEvent};
use game::casino::RIGGED;
use game::eggs::{CUE, Egg};
use game::{Act, FISH, FlashKind, LURED, REHEARSAL, STASH};
use world::island::CAVE;
use world::signs::HOME;

use crate::eye::Eye;
use crate::hud::Hud;
use crate::look::Land;
use crate::pages::Press;
use crate::party::Party;
use crate::rod::Rod;
use crate::screens::Screens;
use crate::stroll::Hero;

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Wait(f32),
    /// Appuie pendant tant de secondes.
    Hold(KeyCode, f32),
    /// Enfonce cette touche ou ce bouton et l'y laisse si c'est vrai, le relâche sinon : de quoi faire autre chose entre-temps.
    Keep(KeyCode, bool),
    Lock(GamepadButton, bool),
    Click(MouseButton, f32),
    /// Branche une manette, puis enfonce un bouton pendant tant de secondes, ou pousse un stick et l'y laisse.
    Plug,
    Press(GamepadButton, f32),
    /// Le stick gauche si vrai, le droit sinon.
    Lean(bool, Vec2),
    /// Met le curseur sur une touche du cadran : `signe1` à `signe7` dans l'ordre de l'adresse, `loin1` à `loin7` de la seconde,
    /// `code1` à `code3` de l'iris fermé, un signe par son numéro, `dome` ou `effacer`.
    Point(String),
    /// Se pose devant le villageois, la bête ou l'objet le plus proche de ce nom, et le regarde.
    Meet(String),
    /// Lance la journée, de tant de minutes.
    Day(u8),
    /// Lance tout de suite ce défi éclair.
    Flash(FlashKind),
    /// Joue tout de suite la scène de ce clin d'œil.
    Cue(Egg),
    /// Pose le personnage là ; la hauteur est celle du sol, sauf si on la donne.
    Go(Vec2, Option<f32>),
    /// Lacet et tangage de la caméra en degrés, et distance.
    Look(f32, f32, f32),
    Photo(String),
    /// Mesure les images par seconde pendant ce temps, sans attendre l'écran.
    Pace(f32),
    /// Attend que ça morde, et ferre.
    Bite,
    /// Ramène ce qui est au bout de la ligne, d'une main légère.
    Reel,
    /// La prochaine touche sera de cette espèce, par son nom de modèle.
    Bait(String),
    /// Se tourne, ou tourne ce que l'on conduit.
    Turn(f32),
    /// Attend que le jeu propose quelque chose dont le nom contient ceci, et le fait.
    Offer(String),
    /// Des boutons plein les poches, le prochain numéro de la roulette, et la prochaine ligne des machines.
    Rig(u16, u8, u8),
    /// Demain matin, un coffre sera enterré là.
    Bury(Vec2),
    /// Attend que la partie soit prête.
    Ready,
    /// Écrit le code de la partie dans ce fichier, ou l'y lit et le tape sur le Minitel.
    Tell(String),
    Type(String),
    /// Écrit ce texte, lettre par lettre.
    Write(String),
    /// Pose la souris là, en centièmes de la fenêtre.
    Mouse(Vec2),
    /// Appuie ici, tire jusque-là en tant de secondes, et lâche.
    Drag(Vec2, Vec2, f32),
    Wheel(f32),
    /// La borne joue toute seule, ou le cube se range.
    Pilot,
    /// Suit la piste du circuit, aux touches, pendant tant de secondes.
    Race(f32),
    /// La taille de la fenêtre, en pixels.
    Size(Vec2),
    /// Lâche ce fichier sur la fenêtre, comme si on l'y avait glissé.
    Drop(String),
}

fn code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    Some(match name {
        "W" => KeyW,
        "A" => KeyA,
        "S" => KeyS,
        "D" => KeyD,
        "E" => KeyE,
        "F" => KeyF,
        "G" => KeyG,
        "C" => KeyC,
        "L" => KeyL,
        "B" => KeyB,
        "Q" => KeyQ,
        "R" => KeyR,
        "T" => KeyT,
        "V" => KeyV,
        "X" => KeyX,
        "1" => Digit1,
        "2" => Digit2,
        "3" => Digit3,
        "4" => Digit4,
        "5" => Digit5,
        "6" => Digit6,
        "Espace" => Space,
        "Maj" => ShiftLeft,
        "Ctrl" => ControlLeft,
        "Tab" => Tab,
        "Entree" => Enter,
        "Echap" => Escape,
        "Haut" => ArrowUp,
        "Bas" => ArrowDown,
        "Gauche" => ArrowLeft,
        "Droite" => ArrowRight,
        "Retour" => Backspace,
        "Debut" => Home,
        "Fin" => End,
        "PageBas" => PageDown,
        "PageHaut" => PageUp,
        _ => return None,
    })
}

/// Un bouton de manette, sous son nom Xbox. Les flèches sont celles de la croix.
fn button(name: &str) -> Option<GamepadButton> {
    use GamepadButton::*;
    Some(match name {
        "A" => South,
        "B" => East,
        "X" => West,
        "Y" => North,
        "LB" => LeftTrigger,
        "RB" => RightTrigger,
        "LT" => LeftTrigger2,
        "RT" => RightTrigger2,
        "L3" => LeftThumb,
        "R3" => RightThumb,
        "Vue" => Select,
        "Menu" => Start,
        "Haut" => DPadUp,
        "Bas" => DPadDown,
        "Gauche" => DPadLeft,
        "Droite" => DPadRight,
        _ => return None,
    })
}

fn parse(text: &str) -> Result<VecDeque<Step>, String> {
    let numbers = |s: &str| -> Vec<f32> { s.split(',').filter_map(|v| v.trim().parse().ok()).collect() };
    let one = |s: &str| {
        let (what, rest) = s.split_once(' ').unwrap_or((s, ""));
        let (first, long) = rest.split_once(' ').unwrap_or((rest, ""));
        Some(match what {
            "attend" => Step::Wait(rest.parse().ok()?),
            "tape" => Step::Hold(code(rest)?, 0.07),
            "tiens" => Step::Hold(code(first)?, long.parse().ok()?),
            "enfonce" | "garde" | "lache" => match rest.strip_prefix("bouton ") {
                Some(b) => Step::Lock(button(b)?, what != "lache"),
                None => Step::Keep(code(rest)?, what != "lache"),
            },
            "clic" => Step::Click(MouseButton::Left, long.parse().or(first.parse()).unwrap_or(0.07)),
            "clicdroit" => Step::Click(MouseButton::Right, long.parse().or(first.parse()).unwrap_or(0.07)),
            "manette" => Step::Plug,
            "bouton" => Step::Press(button(first)?, if long.is_empty() { 0.1 } else { long.parse().ok()? }),
            "stick" => match (first, &numbers(long)[..]) {
                ("gauche" | "droit", [x, y]) => Step::Lean(first == "gauche", vec2(*x, *y)),
                _ => return None,
            },
            "va" => match numbers(rest)[..] {
                [x, z] => Step::Go(vec2(x, z), None),
                [x, z, y] => Step::Go(vec2(x, z), Some(y)),
                _ => return None,
            },
            "regarde" => match numbers(rest)[..] {
                [yaw, pitch, far] => Step::Look(yaw, pitch, far),
                _ => return None,
            },
            "vise" => Step::Point(rest.into()),
            "rejoins" => Step::Meet(rest.into()),
            "clin" => Step::Cue(*Egg::ALL.iter().find(|e| e.name() == rest)?),
            "defi" => Step::Flash(*FlashKind::ALL.iter().find(|k| format!("{k:?}") == rest)?),
            "journee" => Step::Day(rest.parse().ok()?),
            "photo" => Step::Photo(rest.into()),
            "cadence" => Step::Pace(rest.parse().ok()?),
            "mord" => Step::Bite,
            "ramene" => Step::Reel,
            "appate" => Step::Bait(rest.into()),
            "choisis" => Step::Offer(rest.into()),
            "cap" => Step::Turn(rest.parse().ok()?),
            "truque" => match numbers(rest)[..] {
                [gold, n, line] => Step::Rig(gold as u16, n as u8, line as u8),
                _ => return None,
            },
            "coffre" => match numbers(rest)[..] {
                [x, z] => Step::Bury(vec2(x, z)),
                _ => return None,
            },
            "pret" => Step::Ready,
            "dit-le-code" => Step::Tell(rest.into()),
            "tape-le-code" => Step::Type(rest.into()),
            "ecris" => Step::Write(rest.into()),
            "souris" => match numbers(rest)[..] {
                [x, y] => Step::Mouse(vec2(x, y)),
                _ => return None,
            },
            "glisse" => match numbers(rest)[..] {
                [x, y, to_x, to_y, long] => Step::Drag(vec2(x, y), vec2(to_x, to_y), long),
                _ => return None,
            },
            "molette" => Step::Wheel(rest.parse().ok()?),
            "pilote" => Step::Pilot,
            "course" => Step::Race(rest.parse().ok()?),
            "fenetre" => match numbers(rest)[..] {
                [w, h] => Step::Size(vec2(w, h)),
                _ => return None,
            },
            "depose" => Step::Drop(rest.into()),
            _ => return None,
        })
    };
    text.split(';').map(str::trim).filter(|s| !s.is_empty()).map(|s| one(s).ok_or_else(|| format!("geste inconnu : « {s} »"))).collect()
}

pub fn asked() -> Option<ScriptPlugin> {
    let args: Vec<String> = std::env::args().collect();
    let list = args.get(args.iter().position(|a| a == "--script")? + 1)?;
    match parse(list) {
        Ok(steps) => Some(ScriptPlugin(steps)),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}

pub struct ScriptPlugin(VecDeque<Step>);

#[derive(Resource)]
pub struct Script {
    left: VecDeque<Step>,
    /// Secondes passées sur le geste en cours.
    spent: f32,
    begun: bool,
    /// Durées des images, pour la mesure en cours.
    frames: Vec<f32>,
    /// La manette que l'on fait semblant de tenir.
    pad: Option<Entity>,
}

/// Le moment de l'image où les gestes sont rejoués : ce qui lit les touches passe après.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Played;

/// Vrai quand plus aucun shader ne se compile : avant, l'image est noire ou incomplète.
#[derive(Resource, Clone, Default)]
struct Lit(Arc<AtomicBool>);

fn watch(cache: Res<PipelineCache>, lit: Res<Lit>) {
    lit.0.store(cache.waiting_pipelines().next().is_none(), Ordering::Relaxed);
}

impl Plugin for ScriptPlugin {
    fn build(&self, app: &mut App) {
        let lit = Lit::default();
        app.insert_resource(lit.clone());
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            // En fin d'image : plus tôt, les shaders tout juste demandés ne sont pas encore comptés.
            render.insert_resource(lit).add_systems(Render, watch.in_set(RenderSystems::Cleanup));
        }
        app.insert_resource(Script { left: self.0.clone(), spent: 0.0, begun: false, frames: vec![], pad: None })
            .add_systems(PreUpdate, play.after(InputSystems).in_set(Played));
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut script: ResMut<Script>,
    (mut keys, mut mouse, mut typed, mut pointer, mut moves, mut wheel, mut plug, mut raw, mut drops): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
        MessageWriter<KeyboardInput>,
        MessageWriter<WindowEvent>,
        MessageWriter<CursorMoved>,
        MessageWriter<MouseWheel>,
        MessageWriter<GamepadConnectionEvent>,
        MessageWriter<RawGamepadEvent>,
        MessageWriter<FileDragAndDrop>,
    ),
    (mut hero, mut eye): (ResMut<Hero>, ResMut<Eye>),
    (land, party, rod, hud): (Res<Land>, Res<Party>, Res<Rod>, Res<Hud>),
    mut window: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    buttons: Query<(&Press, &UiGlobalTransform)>,
    (lit, photos): (Res<Lit>, Query<(), With<Screenshot>>),
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs();
    let script = &mut *script;
    let Ok((screen, mut window)) = window.single_mut() else { return };
    let scale = window.scale_factor();
    let begun = std::mem::replace(&mut script.begun, true);
    script.spent += dt;
    let Some(step) = script.left.front().cloned() else {
        // Une photo disparaît une fois écrite : sans carte graphique, elle peut prendre une minute.
        if script.spent > 1.5 && photos.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    let over = match step {
        Step::Wait(s) => script.spent >= s,
        Step::Ready => party.ready() || script.spent > 40.0,
        Step::Hold(k, s) => {
            keys.press(k);
            // Deux images au moins : relâchée dans la même, elle serait relue comme neuve à la suivante.
            let over = begun && script.spent >= s;
            if over {
                keys.release(k);
            }
            // Celles qui servent aussi quand on écrit.
            let sign = match k {
                KeyCode::Enter => Some(Key::Enter),
                KeyCode::Escape => Some(Key::Escape),
                KeyCode::Backspace => Some(Key::Backspace),
                _ => None,
            };
            for state in [(!begun).then_some(ButtonState::Pressed), over.then_some(ButtonState::Released)].into_iter().flatten() {
                if let Some(logical_key) = sign.clone() {
                    typed.write(KeyboardInput { key_code: k, logical_key, state, text: None, repeat: false, window: screen });
                }
            }
            over
        }
        Step::Keep(k, down) => {
            if down {
                keys.press(k)
            } else {
                keys.release(k)
            }
            true
        }
        Step::Lock(b, down) => {
            if let Some(pad) = script.pad {
                raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, b, down as u8 as f32)));
            }
            true
        }
        Step::Race(s) => {
            let (track, w) = (&land.0.track, &hero.walker);
            let ahead = track.beside(track.find(w.at.xz()).0 + 3.0 + w.vel.xz().length() * 0.42, 0.6).at - w.at;
            let gap = (ahead.x.atan2(ahead.z) - w.yaw + PI).rem_euclid(TAU) - PI;
            let over = script.spent >= s;
            // On lève le pied quand le virage serre.
            let gas = gap.abs() < 0.3 || w.vel.length() < 9.0;
            for (k, on) in [(KeyCode::KeyW, gas), (KeyCode::KeyA, gap > 0.05), (KeyCode::KeyD, gap < -0.05)] {
                if on && !over {
                    keys.press(k);
                } else {
                    keys.release(k);
                }
            }
            over
        }
        Step::Click(b, s) => {
            mouse.press(b);
            let over = script.spent >= s;
            if over {
                mouse.release(b);
            }
            for state in [(!begun).then_some(ButtonState::Pressed), over.then_some(ButtonState::Released)].into_iter().flatten() {
                pointer.write(WindowEvent::MouseButtonInput(MouseButtonInput { button: b, state, window: screen }));
            }
            over
        }
        Step::Plug => {
            if !begun {
                let gamepad = commands.spawn_empty().id();
                let connection = GamepadConnection::Connected { name: "Manette d'essai".into(), vendor_id: None, product_id: None };
                plug.write(GamepadConnectionEvent { gamepad, connection });
                script.pad = Some(gamepad);
            }
            script.spent > 0.2
        }
        Step::Press(b, s) => {
            let over = script.spent >= s;
            let mut push = |value: f32| {
                if let Some(pad) = script.pad {
                    raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, b, value)));
                }
            };
            if !begun {
                push(1.0);
            } else if over {
                push(0.0);
            }
            begun && over
        }
        Step::Lean(left, to) => {
            let axes = if left {
                [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY]
            } else {
                [GamepadAxis::RightStickX, GamepadAxis::RightStickY]
            };
            if let Some(pad) = script.pad {
                for (axis, value) in axes.into_iter().zip(to.to_array()) {
                    raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, axis, value)));
                }
            }
            true
        }
        Step::Point(what) => {
            let fix = party.state.as_ref().map(|s| &s.fixtures);
            let nth = |name: &str, list: &[u8]| {
                let n = what.strip_prefix(name)?.parse::<usize>().ok()?;
                Some(*list.get(n.wrapping_sub(1)).unwrap_or(&HOME))
            };
            let sign = what.parse().ok().or_else(|| {
                let fix = fix?;
                let code = fix.codes[usize::from(!fix.iris[0])];
                nth("signe", &fix.address).or_else(|| nth("loin", &fix.far)).or_else(|| nth("code", &code))
            });
            let button = buttons.iter().find(|(p, _)| match p {
                Press::Sign(k) => Some(*k) == sign,
                Press::Dome => what == "dome",
                Press::Rub => what == "effacer",
                Press::Known(_) => false,
            });
            if let Some((_, place)) = button.filter(|_| !begun) {
                let position = place.translation / scale;
                pointer.write(WindowEvent::CursorMoved(CursorMoved { window: screen, position, delta: None }));
            }
            script.spent > 0.15
        }
        Step::Meet(name) => {
            if let Some(state) = &party.state {
                let folk = state.folk.iter().map(|f| (format!("{:?}", f.who), f.who.body()));
                let props = state.props.iter().filter(|p| state.holder(p.id).is_none()).map(|p| (format!("{:?}", p.item), p.id));
                let kids = state.players.iter().filter(|p| p.id != party.me).map(|p| (p.name.clone(), p.id as game::BodyId));
                let all = folk.chain(props).chain(kids).filter(|(n, _)| *n == name).filter_map(|(_, id)| Some(party.at(id)?.at));
                let near = all.min_by(|a, b| a.distance(hero.walker.at).total_cmp(&b.distance(hero.walker.at)));
                if let Some(to) = near {
                    let away = (vec3(hero.walker.at.x - to.x, 0.0, hero.walker.at.z - to.z)).normalize_or(Vec3::Z);
                    hero.walker.at = to + away * 1.1 + Vec3::Y * 0.1;
                    (hero.walker.vel, hero.walker.yaw) = (Vec3::ZERO, (-away.x).atan2(-away.z));
                    eye.yaw = away.x.atan2(away.z);
                } else {
                    warn!("personne ne s'appelle {name} ici");
                }
            }
            true
        }
        Step::Pace(s) => {
            if !begun {
                window.present_mode = PresentMode::AutoNoVsync;
            }
            // Le temps que l'écran change de régime.
            if script.spent > 0.5 {
                script.frames.push(dt);
            }
            let over = script.spent >= s + 0.5;
            if over {
                window.present_mode = PresentMode::AutoVsync;
                let mut all = std::mem::take(&mut script.frames);
                all.sort_by(f32::total_cmp);
                let mean = all.iter().sum::<f32>() / all.len() as f32;
                let slow = all[all.len() * 99 / 100];
                info!("cadence : {:.0} images par seconde, {:.0} dans le pire centième", 1.0 / mean, 1.0 / slow);
            }
            over
        }
        Step::Bite => {
            let bites = rod.bites(party.me);
            if bites {
                party.act(Act::Strike);
            }
            bites || script.spent > 40.0
        }
        Step::Reel => {
            let pull = rod.fight.as_ref().map(|f| (!f.wild && f.strain < 0.8) || f.strain < 0.12);
            if pull == Some(true) {
                mouse.press(MouseButton::Left);
            } else {
                mouse.release(MouseButton::Left);
            }
            script.spent > 0.4 && pull.is_none()
        }
        Step::Bury(at) => {
            if let Ok(mut next) = STASH.lock() {
                *next = Some(at);
            }
            true
        }
        Step::Bait(name) => {
            if let Ok(mut next) = LURED.lock() {
                *next = FISH.iter().position(|k| k.model.ends_with(&name)).map(|k| k as u8);
            }
            true
        }
        Step::Turn(yaw) => {
            hero.walker.yaw = yaw;
            true
        }
        Step::Offer(word) => {
            let found = hud.offers.iter().flatten().find(|o| o.label.contains(&word));
            if let Some(offer) = found {
                party.act(offer.act.clone());
            }
            found.is_some() || script.spent > 30.0
        }
        Step::Rig(gold, n, line) => {
            if let Ok(mut next) = RIGGED.lock() {
                *next = Some((gold, n, line));
            }
            true
        }
        Step::Cue(egg) => {
            if let Ok(mut next) = CUE.lock() {
                *next = Some(egg);
            }
            true
        }
        Step::Flash(kind) => {
            if let Ok(mut next) = REHEARSAL.lock() {
                *next = Some(kind);
            }
            true
        }
        Step::Day(minutes) => {
            party.act(Act::Start(minutes));
            true
        }
        Step::Go(at, y) => {
            let ground = land.0.ground(at.x, at.y).max(land.0.water(at.x, at.y).map_or(-99.0, |w| w - 0.8));
            let y = y.unwrap_or(ground);
            hero.walker.at = vec3(at.x, y.max(CAVE.y - 3.0) + 0.05, at.y);
            hero.walker.vel = Vec3::ZERO;
            true
        }
        Step::Look(yaw, pitch, far) => {
            (eye.yaw, eye.pitch, eye.far) = (yaw.to_radians(), pitch.to_radians(), far);
            true
        }
        // Sur la machine de GitHub, sans carte graphique, les premières secondes sont noires.
        Step::Photo(_) if !begun && !lit.0.load(Ordering::Relaxed) => {
            (script.begun, script.spent) = (false, 0.0);
            false
        }
        Step::Photo(name) => {
            if !begun {
                std::fs::create_dir_all("captures").ok();
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("captures/{name}.png")));
            }
            script.spent > 0.25
        }
        Step::Tell(file) => {
            let ready = matches!(party.status, Some(net::Status::Open { .. })) && !party.code.is_empty();
            if ready && let Err(e) = std::fs::write(&file, &party.code) {
                error!("code non écrit : {e}");
            }
            ready || script.spent > 40.0
        }
        Step::Type(file) => {
            let code = std::fs::read_to_string(&file).unwrap_or_default();
            if code.len() >= 6 {
                code.trim().chars().for_each(|c| {
                    typed.write(letter(c, screen));
                });
            }
            code.len() >= 6 || script.spent > 40.0
        }
        Step::Write(text) => {
            // Une lettre toutes les quatre centièmes de seconde : une bonne dactylo.
            let n = (script.spent / 0.04) as usize;
            for c in text.chars().take(n).skip(((script.spent - dt).max(0.0) / 0.04) as usize) {
                typed.write(letter(c, screen));
            }
            n > text.chars().count()
        }
        Step::Mouse(at) => {
            moves.write(CursorMoved { window: screen, position: at / 100.0 * window.size(), delta: None });
            true
        }
        Step::Drag(from, to, long) => {
            let f = (script.spent / long).min(1.0);
            let at = if begun { from.lerp(to, f) } else { from };
            moves.write(CursorMoved { window: screen, position: at / 100.0 * window.size(), delta: None });
            // On se pose d'abord, on appuie ensuite.
            if begun {
                mouse.press(MouseButton::Left);
            }
            if f >= 1.0 {
                mouse.release(MouseButton::Left);
            }
            f >= 1.0
        }
        Step::Wheel(y) => {
            wheel.write(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y, window: screen, phase: TouchPhase::Moved });
            true
        }
        Step::Size(size) => {
            window.resolution.set_scale_factor_override(Some(1.0));
            window.resolution.set(size.x, size.y);
            script.spent > 0.5
        }
        Step::Drop(file) => {
            drops.write(FileDragAndDrop::DroppedFile { window: screen, path_buf: file.into() });
            true
        }
        Step::Pilot => {
            commands.queue(|w: &mut World| w.resource_mut::<Screens>().pilot());
            true
        }
    };
    if over {
        script.left.pop_front();
        (script.spent, script.begun) = (0.0, false);
    }
}

/// Une lettre qui arrive, comme si on l'avait tapée.
fn letter(c: char, window: Entity) -> KeyboardInput {
    KeyboardInput {
        key_code: KeyCode::F24,
        logical_key: Key::Character(c.to_string().into()),
        state: ButtonState::Pressed,
        text: Some(c.to_string().into()),
        repeat: false,
        window,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_read_well() {
        let s = parse("pret; attend 2; tiens W 1.5; tape E; clic 0.4; va 5.5,-63; regarde 180,20,6; photo parc").unwrap();
        assert_eq!(s.len(), 8);
        assert_eq!(s[2], Step::Hold(KeyCode::KeyW, 1.5));
        assert_eq!(s[4], Step::Click(MouseButton::Left, 0.4));
        assert_eq!(s[5], Step::Go(vec2(5.5, -63.0), None));
        assert_eq!(parse("ecris 3615 ILE").unwrap()[0], Step::Write("3615 ILE".into()));
        assert_eq!(parse(r"depose C:\Mes sons\la.mp3").unwrap()[0], Step::Drop(r"C:\Mes sons\la.mp3".into()));
        let s = parse("manette; bouton RT 0.8; bouton Haut; stick gauche 0,-1").unwrap();
        assert_eq!((&s[1], &s[2]), (&Step::Press(GamepadButton::RightTrigger2, 0.8), &Step::Press(GamepadButton::DPadUp, 0.1)));
        assert_eq!(s[3], Step::Lean(true, vec2(0.0, -1.0)));
        let s = parse("garde V; lache V; garde bouton RB").unwrap();
        assert_eq!((&s[0], &s[1]), (&Step::Keep(KeyCode::KeyV, true), &Step::Keep(KeyCode::KeyV, false)));
        assert_eq!(s[2], Step::Lock(GamepadButton::RightTrigger, true));
        assert!(parse("danse").unwrap_err().contains("danse") && parse("bouton Z").is_err());
    }
}
