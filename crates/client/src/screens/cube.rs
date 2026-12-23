//! Le cube, vu de près : ce qu'en sait `cube.wesl`, et ce que l'on écrit autour.

use arcade::toy::{Phase, Toy, camera};
use arcade::{Feat, Town};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::caps::cap;
use crate::controls::{Cap, Deed};
use crate::hud::panel;
use crate::ui::{Fonts, GOLD, Motion, PAPER, PLUM, RED, column, plural, row};

#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct Look {
    eye: Vec4,
    right: Vec4,
    up: Vec4,
    ahead: Vec4,
    view: Mat4,
    slice: Vec4,
    more: Vec4,
    paint: [UVec4; 14],
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Plastic {
    #[uniform(0)]
    pub look: Look,
}

impl UiMaterial for Plastic {
    fn fragment_shader() -> ShaderRef {
        "shaders/cube.wesl".into()
    }
}

/// `night` : de 0 en plein jour à 1 la nuit.
pub fn look(toy: &Toy, time: f32, night: f32) -> Look {
    let [eye, right, up, ahead] = camera().map(|v| v.extend(0.0));
    let slice = toy.turning().map_or(Vec4::ZERO, |(axis, layer, angle)| vec4(axis as f32, layer as f32, angle, 1.0));
    let mut paint = [UVec4::ZERO; 14];
    for (k, c) in toy.stickers().iter().enumerate() {
        paint[k / 4][k % 4] = *c as u32;
    }
    let more = vec4(time, toy.hover.filter(|_| toy.party == 0.0).map_or(-1.0, |h| h as f32), toy.party, night);
    Look { eye, right, up, ahead, view: Mat4::from_quat(toy.view), slice, more, paint }
}

/// Le chrono, remis à l'heure à chaque image.
#[derive(Component)]
pub struct Watch;

pub fn watch(toy: &Toy) -> String {
    Feat::Cube.show((toy.time * 10.0) as u32)
}

/// Ce qui est écrit autour change avec ceci ; le chrono, lui, tourne tout seul.
pub fn state(toy: &Toy, town: &Town) -> String {
    let bests: Vec<_> = town.bests.iter().filter(|b| b.feat == Feat::Cube).map(|b| (&b.name, b.points)).collect();
    format!("{:?}{}{:?}{:?}", toy.phase, toy.moves, bests, town.best(Feat::Cube))
}

fn corner(node: Node) -> Node {
    Node { position_type: PositionType::Absolute, ..node }
}

/// Une touche, ou plusieurs, et ce qu'elles font.
pub fn hint(p: &mut ChildSpawnerCommands, f: &Fonts, keys: &[Cap], what: &str) {
    p.spawn(column(4.0)).with_children(|p| {
        p.spawn(row(5.0)).with_children(|p| keys.iter().for_each(|k| cap(p, *k)));
        p.spawn(f.text(what, 20.0, PLUM));
    });
}

/// Ce que fait chaque touche. `pad` : on tient une manette.
pub fn help(p: &mut ChildSpawnerCommands, f: &Fonts, pad: bool) {
    use GamepadButton::*;
    let node = Node { left: px(34), bottom: px(34), width: px(352), padding: UiRect::axes(px(22), px(18)), ..column(11.0) };
    let line = |p: &mut ChildSpawnerCommands, k: Cap, what: &str| {
        p.spawn(row(10.0)).with_children(|p| {
            cap(p, k);
            p.spawn(f.text(what, 20.0, PLUM));
        });
    };
    p.spawn(panel(corner(node), PAPER, 26.0)).with_children(|p| {
        if pad {
            p.spawn(f.label("À la manette", 25.0, RED));
            line(p, Cap::Walk, "tourner tout le cube");
            for (b, what) in [
                (North, "la tranche du haut"),
                (South, "celle du bas"),
                (West, "celle de gauche"),
                (East, "celle de droite"),
                (RightTrigger, "celle de devant"),
                (LeftTrigger, "celle de derrière"),
                (LeftTrigger2, "tenu : à l'envers"),
                (RightTrigger2, "revenir en arrière"),
                (Start, "mélanger"),
                (RightThumb, "remettre droit"),
            ] {
                line(p, Cap::Button(b), what);
            }
            line(p, Cap::Of(Deed::Leave), "reposer le cube");
            return;
        }
        p.spawn(f.label("À la souris", 25.0, RED));
        p.spawn(f.text("Tirez une couleur : sa tranche tourne. Tirez à côté : c'est tout le cube.", 20.0, PLUM));
        p.spawn(f.label("Au clavier", 25.0, RED));
        let six = ["H", "B", "G", "D", "A", "P"].map(Cap::Plain);
        hint(p, f, &six, "haut, bas, gauche, droite, avant, arrière. Avec Maj, à l'envers.");
        for (k, what) in [("Z", "revenir en arrière"), ("M", "mélanger"), ("R", "remettre droit"), ("S", "laisser faire Célestine")] {
            line(p, Cap::Plain(k), what);
        }
        line(p, Cap::Of(Deed::Leave), "reposer le cube");
    });
}

pub fn dash(p: &mut ChildSpawnerCommands, f: &Fonts, toy: &Toy, town: &Town, fresh: bool) {
    let across = Node { left: px(0), width: percent(100), justify_content: JustifyContent::Center, ..default() };
    // Le chrono et les coups, en haut.
    p.spawn(corner(Node { top: px(26), ..across.clone() })).with_children(|p| {
        let node = Node { padding: UiRect::axes(px(34), px(8)), min_width: px(420), justify_content: JustifyContent::Center, ..row(34.0) };
        p.spawn(panel(node, if toy.phase == Phase::Done { GOLD } else { PAPER }, 28.0)).with_children(|p| {
            p.spawn((f.big(&watch(toy), 54.0, RED), Watch));
            p.spawn(f.big(&format!("{} coup{}", toy.moves, plural(toy.moves)), 30.0, PLUM));
        });
    });
    // Les plus rapides, à droite.
    let node = Node { right: px(34), bottom: px(34), width: px(352), padding: UiRect::axes(px(22), px(18)), ..column(8.0) };
    p.spawn(panel(corner(node), PAPER, 26.0)).with_children(|p| {
        p.spawn(f.label("Les plus rapides", 25.0, RED));
        let bests: Vec<_> = town.bests.iter().filter(|b| b.feat == Feat::Cube).collect();
        if bests.is_empty() {
            p.spawn(f.text("Personne n'a encore réussi, dans cette partie.", 20.0, PLUM));
        }
        for (k, b) in bests.iter().take(5).enumerate() {
            let line = Node { justify_content: JustifyContent::SpaceBetween, ..row(10.0) };
            p.spawn(line).with_children(|p| {
                p.spawn(f.label(&format!("{}. {}", k + 1, b.name), 22.0, if b.mine { RED } else { PLUM }));
                p.spawn(f.label(&Feat::Cube.show(b.points), 22.0, if b.mine { RED } else { PLUM }));
            });
        }
        let mine = town.best(Feat::Cube).map_or("Votre record : à faire".into(), |b| format!("Votre record : {}", Feat::Cube.show(b)));
        p.spawn(f.text(&mine, 20.0, 0x7a5c80));
    });
    // Un mot, en bas.
    let word = match toy.phase {
        Phase::Mixing => "Célestine mélange…".to_string(),
        Phase::Ready => "À vous. Le chrono part au premier geste.".into(),
        Phase::Running => return,
        Phase::Done => format!("Rangé en {}, {} coups !", watch(toy), toy.moves),
        Phase::Free => "Célestine s'en mêle : ça ne compte plus.".into(),
    };
    p.spawn(corner(Node {
        bottom: px(40),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(14),
        ..across
    }))
    .with_children(|p| {
        let done = toy.phase == Phase::Done;
        let motion = if fresh || done { Motion::new(0, vec2(0.0, 240.0), if done { -1.5 } else { 0.0 }) } else { Motion::settled(0.0) };
        let node = Node { padding: UiRect::axes(px(30), px(if done { 16.0 } else { 10.0 })), ..default() };
        p.spawn((panel(node, if done { GOLD } else { PAPER }, 24.0), motion, UiTransform::IDENTITY)).with_children(|p| {
            p.spawn(f.big(&word, if done { 46.0 } else { 27.0 }, PLUM));
        });
        if matches!(toy.phase, Phase::Done | Phase::Free) {
            p.spawn(panel(Node { padding: UiRect::axes(px(18), px(8)), ..row(12.0) }, PAPER, 20.0)).with_children(|p| {
                cap(p, Cap::Fixed("Entrée", GamepadButton::Start));
                p.spawn(f.text("mélanger à nouveau", 22.0, PLUM));
            });
        }
    });
}
