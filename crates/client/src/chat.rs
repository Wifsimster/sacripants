//! Le mot écrit : une ligne qui s'ouvre, une bulle, et les derniers messages dans un coin. À la manette, une roue de phrases.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::text::LineBreak;
use game::talk::MAX_LINE;
use game::{Act, Event};

use crate::controls::{Controls, Deed, read};
use crate::hud::{Regions, Slot, paint, panel, shown};
use crate::menu::Menu;
use crate::party::{Heard, Party};
use crate::stroll::Focus;
use crate::ui::{DEEP, Fonts, GOLD, PAPER, PLUM, column, hex, row};
use crate::voice::Talk;

/// Ce que dit la roue, en partant du haut et dans le sens des aiguilles d'une montre.
const PHRASES: [&str; 8] =
    ["Par ici !", "Regarde ça !", "Bien joué !", "Merci !", "Attends-moi !", "Au secours !", "Pardon !", "On y va ?"];
/// La croix tenue plus longtemps que cela ouvre la roue ; un simple appui reste un geste.
const LONG: f32 = 0.35;
/// Messages gardés, et secondes pendant lesquelles un message reste à l'écran.
const KEPT: usize = 6;
const LASTS: f32 = 11.0;

struct Line {
    /// Celui qui l'a écrit : ses messages s'en vont dès qu'on le met en sourdine.
    tag: u64,
    name: String,
    color: u32,
    text: String,
    since: f32,
}

#[derive(Resource, Default)]
pub struct Chat {
    /// Ce que l'on est en train d'écrire.
    draft: Option<String>,
    /// La touche qui a ouvert la ligne est peut-être encore enfoncée : ses répétitions n'écrivent rien.
    fresh: bool,
    lines: VecDeque<Line>,
    /// Depuis quand la croix est tenue, et la phrase visée une fois la roue ouverte.
    held: f32,
    wheel: Option<Option<usize>>,
}

pub struct ChatPlugin;

impl Plugin for ChatPlugin {
    fn build(&self, app: &mut App) {
        // Juste après les mains : une lettre tapée ne fait ni marcher, ni sauter, ni répondre à une question.
        app.init_resource::<Chat>()
            .add_systems(PreUpdate, (write, turn).chain().after(read).before(crate::hud::answer))
            .add_systems(Update, (hear, draw).chain());
    }
}

/// Ouvre la ligne, et y écrit ce qui arrive du clavier, accents compris.
fn write(
    (party, menu, focus): (Res<Party>, Res<Menu>, Res<Focus>),
    (mut chat, mut controls): (ResMut<Chat>, ResMut<Controls>),
    mut typed: MessageReader<KeyboardInput>,
) {
    let free = shown(&menu, &party) && !focus.busy;
    if chat.draft.is_none() || !free {
        // La lettre qui ouvre la ligne n'en fait pas partie.
        typed.clear();
        chat.draft = (free && controls.hit(Deed::Chat)).then(String::new);
        chat.fresh = true;
        controls.writing = chat.draft.is_some();
        if controls.writing {
            controls.still();
        }
        return;
    }
    for k in typed.read().filter(|k| k.state == ButtonState::Pressed) {
        if k.repeat && chat.fresh {
            continue;
        }
        chat.fresh = false;
        let Some(draft) = &mut chat.draft else { break };
        match k.logical_key {
            Key::Enter => {
                if !draft.trim().is_empty() {
                    party.act(Act::Chat(draft.clone()));
                }
                chat.draft = None;
            }
            Key::Escape => chat.draft = None,
            Key::Backspace => {
                draft.pop();
            }
            _ => {
                let room = MAX_LINE.saturating_sub(draft.chars().count());
                draft.extend(k.text.iter().flat_map(|t| t.chars()).filter(|c| !c.is_control()).take(room));
            }
        }
    }
    // Entrée a servi ici ; à l'image suivante, elle n'est plus « tout juste enfoncée ».
    controls.writing = chat.draft.is_some();
}

/// La phrase visée : la roue commence en haut.
fn aimed(stick: Vec2) -> Option<usize> {
    let n = PHRASES.len() as f32;
    (stick.length() > 0.25).then(|| (stick.x.atan2(stick.y) / TAU * n).round().rem_euclid(n) as usize)
}

/// La croix tenue ouvre la roue, un stick vise, et l'on lâche.
fn turn(
    time: Res<Time>,
    (party, menu, focus): (Res<Party>, Res<Menu>, Res<Focus>),
    (mut chat, mut controls): (ResMut<Chat>, ResMut<Controls>),
) {
    let free = shown(&menu, &party) && !focus.busy && !focus.asked && !controls.writing;
    // La branche qui ouvre la besace ne parle pas : la tenir un peu longtemps n'est pas une phrase.
    let held = free && controls.crossed();
    chat.held = if held { chat.held + time.delta_secs() } else { 0.0 };
    if chat.held > LONG && chat.wheel.is_none() {
        chat.wheel = Some(None);
    }
    let Some(now) = chat.wheel else { return };
    if !held {
        // Tout a pu changer pendant que l'on choisissait : une question posée, une page ouverte.
        if let Some(k) = now.filter(|_| free) {
            party.act(Act::Chat(PHRASES[k].into()));
        }
        chat.wheel = None;
        return;
    }
    // Les deux sticks visent, et ne font donc rien d'autre.
    let stick = if controls.gaze != Vec2::ZERO { controls.gaze } else { controls.walk };
    chat.wheel = Some(aimed(stick).or(now));
    controls.still();
}

fn hear(time: Res<Time>, (party, talk): (Res<Party>, Res<Talk>), mut heard: MessageReader<Heard>, mut chat: ResMut<Chat>) {
    let now = time.elapsed_secs();
    for Heard(e) in heard.read() {
        // Qui n'est pas dans l'état de la partie n'a pas de nom : l'hôte l'annonce toujours avant son premier mot.
        if let Event::Chat { player, text } = e
            && let Some(p) = party.state.as_ref().and_then(|s| s.player(*player))
        {
            chat.lines.push_back(Line { tag: p.tag, name: p.name.clone(), color: paint(p), text: text.clone(), since: now });
        }
    }
    // Avant de compter : quelqu'un en sourdine ne chasse pas les messages des autres.
    if chat.lines.iter().any(|l| talk.hushes(l.tag)) {
        chat.lines.retain(|l| !talk.hushes(l.tag));
    }
    while chat.lines.len() > KEPT {
        chat.lines.pop_front();
    }
    if party.state.is_none() && !chat.lines.is_empty() {
        chat.lines.clear();
    }
}

fn draw(
    mut commands: Commands,
    time: Res<Time>,
    (party, menu, fonts, chat): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Chat>),
    mut regions: ResMut<Regions>,
) {
    let now = time.elapsed_secs();
    let on = shown(&menu, &party);
    // Un mot sans fin se coupe au bord, au lieu de sortir de l'écran.
    let anywhere = || TextLayout::new(Justify::Left, LineBreak::WordOrCharacter);
    // Pendant que l'on écrit, les anciens messages reviennent : c'est souvent à eux que l'on répond.
    let lines: Vec<&Line> = chat.lines.iter().filter(|l| on && (chat.draft.is_some() || now < l.since + LASTS)).collect();
    let caret = if now.fract() < 0.55 { "|" } else { " " };
    let draft = chat.draft.as_ref().filter(|_| on);
    let want = (!lines.is_empty() || draft.is_some()).then(|| {
        let all: String = lines.iter().map(|l| format!("{}{}{}", l.since, l.name, l.text)).collect();
        format!("{all}{:?}", draft.map(|d| (d, caret)))
    });
    regions.keep(&mut commands, Slot::Chat, want, |commands, _| {
        let corner = Node { position_type: PositionType::Absolute, left: px(34), bottom: px(30), width: px(500), ..column(6.0) };
        commands
            .spawn((Node { align_items: AlignItems::FlexStart, ..corner }, Pickable::IGNORE))
            .with_children(|p| {
                for l in lines {
                    let round = BorderRadius::all(px(12));
                    let node = Node { padding: UiRect::axes(px(12), px(4)), border_radius: round, column_gap: px(9), ..default() };
                    p.spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.62)), Pickable::IGNORE)).with_children(|p| {
                        p.spawn(Node { flex_shrink: 0.0, align_self: AlignSelf::FlexStart, ..row(7.0) }).with_children(|p| {
                            let dot = Node { width: px(12), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() };
                            p.spawn((dot, BackgroundColor(hex(l.color)), Pickable::IGNORE));
                            p.spawn(fonts.label(&l.name, 21.0, GOLD));
                        });
                        p.spawn(fonts.text(&l.text, 21.0, 0xffffff)).insert(anywhere());
                    });
                }
                let Some(draft) = draft else { return };
                p.spawn(panel(Node { width: percent(100), padding: UiRect::axes(px(16), px(9)), ..default() }, PAPER, 18.0)).with_children(
                    |p| {
                        p.spawn(fonts.text(&format!("{draft}{caret}"), 25.0, PLUM)).insert(anywhere());
                    },
                );
                let help = match MAX_LINE - draft.chars().count() {
                    0 => "C'est tout ce qui tient.".to_string(),
                    left @ 1..=20 => format!("Entrée pour envoyer, Échap pour renoncer. Encore {left}."),
                    _ => "Entrée pour envoyer, Échap pour renoncer.".into(),
                };
                let node = Node { padding: UiRect::axes(px(12), px(3)), border_radius: BorderRadius::all(px(12)), ..default() };
                p.spawn((node, BackgroundColor(hex(DEEP).with_alpha(0.62)), Pickable::IGNORE)).with_children(|p| {
                    p.spawn(fonts.text(&help, 19.0, 0xffffff));
                });
            })
            .id()
    });

    regions.keep(&mut commands, Slot::Wheel, chat.wheel.filter(|_| on).map(|k| format!("{k:?}")), |commands, _| {
        const WIDE: f32 = 210.0;
        let middle = Node { position_type: PositionType::Absolute, left: percent(50), top: percent(50), ..default() };
        commands
            .spawn((middle, Pickable::IGNORE))
            .with_children(|p| {
                for (k, phrase) in PHRASES.iter().enumerate() {
                    let a = k as f32 / PHRASES.len() as f32 * TAU;
                    let at = vec2(a.sin() * 285.0, -a.cos() * 190.0);
                    let aim = chat.wheel == Some(Some(k));
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - WIDE / 2.0),
                        top: px(at.y - 26.0),
                        width: px(WIDE),
                        height: px(52),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    p.spawn(panel(node, if aim { GOLD } else { PAPER }, 20.0)).with_children(|p| {
                        p.spawn(fonts.big(phrase, if aim { 29.0 } else { 25.0 }, PLUM));
                    });
                }
            })
            .id()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::wires::Desk;
    use crate::menu::Page;

    /// Un joueur dans sa partie, un clavier et une manette au bout des doigts.
    fn desk() -> Desk {
        let mut d = Desk::new();
        let mut g = game::Game::new(std::sync::Arc::new(world::Island::new()), 1);
        g.join("Lila", default(), [1; 16]).unwrap();
        let mut party = Party::default();
        party.state = Some(g.state());
        d.app.insert_resource(party);
        let mut menu = Menu::default();
        menu.page = Page::Play;
        d.app.insert_resource(menu).init_resource::<Focus>().init_resource::<Chat>();
        d.app.add_systems(PreUpdate, (write, turn).chain().after(read));
        d
    }

    fn draft(d: &Desk) -> Option<String> {
        d.app.world().resource::<Chat>().draft.clone()
    }

    fn wheel(d: &Desk) -> Option<Option<usize>> {
        d.app.world().resource::<Chat>().wheel
    }

    /// Une touche, ce qu'elle veut dire, et ce qu'elle écrit.
    fn tap(d: &mut Desk, code: KeyCode, key: Key, text: Option<&str>, repeat: bool) {
        let window = d.window();
        let (state, text) = (ButtonState::Pressed, text.map(Into::into));
        d.app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: key, state, text, repeat, window });
        d.app.update();
        d.app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Released,
            text: None,
            repeat: false,
            window,
        });
        d.app.update();
    }

    fn letter(d: &mut Desk, code: KeyCode, sign: &str) {
        tap(d, code, Key::Character(sign.into()), Some(sign), false);
    }

    #[test]
    fn writing_does_not_walk() {
        let mut d = desk();
        d.key(KeyCode::KeyW, Key::Character("z".into()), true);
        assert!(d.now().walk.y > 0.5, "on court");
        letter(&mut d, KeyCode::KeyT, "t");
        assert_eq!(draft(&d).as_deref(), Some(""), "le T qui ouvre la ligne n'en fait pas partie");
        assert!(d.now().writing && d.now().walk == Vec2::ZERO, "et l'on s'arrête aussitôt");
        tap(&mut d, KeyCode::KeyT, Key::Character("t".into()), Some("t"), true);
        assert_eq!(draft(&d).as_deref(), Some(""), "ni ses répétitions");
        for (code, sign) in
            [(KeyCode::KeyS, "s"), (KeyCode::KeyA, "q"), (KeyCode::Space, " "), (KeyCode::KeyE, "é"), (KeyCode::Digit1, "1")]
        {
            d.key(code, Key::Character(sign.into()), true);
            let c = d.now();
            assert!(c.walk == Vec2::ZERO && !c.down(Deed::Back) && !c.hit(Deed::Jump) && !c.hit(Deed::Use) && c.number.is_none(), "{sign}");
            d.key(code, Key::Character(sign.into()), false);
            letter(&mut d, code, sign);
        }
        // L'accent circonflexe attend sa lettre, puis elle arrive toute faite.
        tap(&mut d, KeyCode::BracketLeft, Key::Dead(Some('^')), None, false);
        letter(&mut d, KeyCode::KeyE, "ê");
        letter(&mut d, KeyCode::KeyX, "x");
        tap(&mut d, KeyCode::Backspace, Key::Backspace, Some("\u{8}"), false);
        assert_eq!(draft(&d).as_deref(), Some("sq é1ê"));
        d.key(KeyCode::Escape, Key::Escape, true);
        assert!(draft(&d).is_none() && !d.now().hit(Deed::Pause), "Échap referme la ligne, pas la partie");
        d.wait(1);
        assert!(!d.now().writing && !d.now().hit(Deed::Pause) && !d.now().hit(Deed::Close));
        assert!(d.now().walk.y > 0.5, "la touche toujours tenue fait de nouveau courir");
    }

    #[test]
    fn a_line_has_an_end_and_enter_sends_it() {
        let mut d = desk();
        letter(&mut d, KeyCode::KeyT, "t");
        (0..30).for_each(|_| letter(&mut d, KeyCode::KeyA, "ça va\u{7}"));
        let line = draft(&d).unwrap();
        assert!(line.chars().count() == MAX_LINE && !line.contains('\u{7}'));
        d.key(KeyCode::Enter, Key::Enter, true);
        assert!(draft(&d).is_none() && !d.now().hit(Deed::Ok) && !d.now().hit(Deed::Begin));
        d.wait(1);
        assert!(!d.now().hit(Deed::Ok) && !d.now().hit(Deed::Begin), "Entrée ne lance pas la journée");
        // Sur un PC à la peine, l'appui et le relâchement arrivent dans la même image.
        d.key(KeyCode::Enter, Key::Enter, false);
        for (code, sign, deed) in [(KeyCode::Enter, Key::Enter, Deed::Begin), (KeyCode::Escape, Key::Escape, Deed::Pause)] {
            letter(&mut d, KeyCode::KeyT, "t");
            letter(&mut d, KeyCode::KeyA, "a");
            let window = d.window();
            for state in [ButtonState::Pressed, ButtonState::Released] {
                let both = KeyboardInput { key_code: code, logical_key: sign.clone(), state, text: None, repeat: false, window };
                d.app.world_mut().write_message(both);
            }
            for _ in 0..3 {
                d.app.update();
                assert!(draft(&d).is_none() && !d.now().hit(deed), "{code:?}");
            }
        }
        // Une page ouverte pendant que l'on écrit rend les mains.
        letter(&mut d, KeyCode::KeyT, "t");
        assert!(d.now().writing);
        d.app.world_mut().resource_mut::<Menu>().page = Page::Title;
        d.wait(2);
        assert!(draft(&d).is_none() && !d.now().writing);
    }

    /// En sourdine, on ne lit plus ses messages : ni les prochains, ni ceux qui étaient à l'écran, ni après un changement de nom.
    #[test]
    fn whom_one_hushes_is_not_read_either() {
        let mut d = desk();
        d.app.add_message::<Heard>().init_resource::<Talk>().add_systems(Update, hear);
        let mut g = game::Game::new(std::sync::Arc::new(world::Island::new()), 1);
        for (k, name) in ["Lila", "Milo", "Zoé"].iter().enumerate() {
            g.join(name, default(), [k as u8 + 1; 16]).unwrap();
        }
        let tell = |d: &mut Desk, g: &game::Game, player, text: &str| {
            d.app.world_mut().resource_mut::<Party>().state = Some(g.state());
            d.app.world_mut().write_message(Heard(Event::Chat { player, text: text.into() }));
            d.app.update();
            let chat = d.app.world().resource::<Chat>();
            chat.lines.iter().map(|l| format!("{} : {}", l.name, l.text)).collect::<Vec<_>>()
        };
        tell(&mut d, &g, 1, "Coucou");
        assert_eq!(tell(&mut d, &g, 2, "Salut"), ["Milo : Coucou", "Zoé : Salut"]);
        let milo = g.state().player(1).unwrap().tag;
        d.app.world_mut().resource_mut::<Talk>().hush(milo);
        // Il insiste, puis revient sous un autre nom et à une autre place : les messages des autres restent.
        (0..20).for_each(|_| assert_eq!(tell(&mut d, &g, 1, "Hé"), ["Zoé : Salut"]));
        g.leave(1);
        g.join("Max", default(), [9; 16]).unwrap();
        let back = g.join("Personne", default(), [2; 16]).unwrap();
        assert_eq!(tell(&mut d, &g, back, "Hé ho"), ["Zoé : Salut"]);
        assert_eq!(tell(&mut d, &g, 1, "Je suis nouveau"), ["Zoé : Salut", "Max : Je suis nouveau"]);
        assert_eq!(tell(&mut d, &g, 200, "Je n'existe pas").len(), 2);
    }

    /// La branche du bas ouvre la besace. La tenir n'ouvre pas la roue, sauf si la besace a changé de bouton.
    #[test]
    fn the_branch_of_the_satchel_does_not_speak() {
        let mut d = desk();
        let pad = d.pad;
        d.button(pad, GamepadButton::DPadDown, true);
        assert!(d.now().hit(Deed::Bag));
        d.wait(60);
        assert_eq!(wheel(&d), None);
        d.button(pad, GamepadButton::DPadLeft, true);
        d.wait(30);
        assert_eq!(wheel(&d), Some(None));
    }

    #[test]
    fn the_wheel_needs_a_long_press() {
        let mut d = desk();
        let pad = d.pad;
        d.button(pad, GamepadButton::DPadUp, true);
        assert!(d.now().mood.is_some(), "un appui bref reste un geste");
        d.wait(5);
        assert_eq!(wheel(&d), None);
        d.wait(25);
        d.push(-1.0);
        assert_eq!(wheel(&d), Some(Some(4)), "vers le bas");
        assert_eq!(d.now().walk, Vec2::ZERO, "et l'on ne recule pas");
        d.button(pad, GamepadButton::DPadUp, false);
        assert_eq!(wheel(&d), None);
        let ways = [Vec2::Y, Vec2::X, Vec2::NEG_X, vec2(-0.7, 0.7), Vec2::ZERO];
        assert_eq!(ways.map(aimed), [Some(0), Some(2), Some(6), Some(7), None]);
        assert!(PHRASES.iter().all(|p| game::talk::tidy_line(p) == **p));
    }
}
