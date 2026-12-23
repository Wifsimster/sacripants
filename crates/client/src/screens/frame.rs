//! Ce qui est écrit et collé sur les meubles, par-dessus ce que dessine `tube.wesl`.

use arcade::key as pad;
use bevy::prelude::*;

use super::cube::hint;
use super::tube::{Case, Place};
use crate::caps::{Say, cap};
use crate::controls::{Cap, Deed};
use crate::hud::panel;
use crate::ui::{DEEP, Fonts, GOLD, Motion, PAPER, PLUM, RED, column, hex, row};

/// Une touche du Minitel que l'on enfonce à la souris. Zéro : raccrocher.
#[derive(Component, Clone, Copy)]
pub struct FnKey(pub u16);

const PLASTIC: u32 = 0x4b3a30;

/// Pose un nœud à cet endroit du meuble : `h` est la hauteur de la fenêtre dans l'unité de l'interface.
struct Desk {
    h: f32,
    aspect: f32,
}

impl Desk {
    /// Le coin en haut à gauche en (x, y), aussi large que `wide` ; le tout en hauteurs de fenêtre.
    fn at(&self, x: f32, y: f32, wide: f32, node: Node) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: px((x + self.aspect / 2.0) * self.h),
            top: px((y + 0.5) * self.h),
            width: px(wide * self.h),
            ..node
        }
    }
}

/// Tout ce qui entoure ce tube. `unit` : pixels de la fenêtre par unité de l'interface.
pub fn dress(p: &mut ChildSpawnerCommands, f: &Fonts, place: &Place, unit: f32) {
    let desk = Desk { h: place.window.y / unit, aspect: place.window.x / place.window.y };
    match place.case {
        Case::Cabinet => cabinet(p, f, place, &desk),
        Case::Minitel => minitel(p, f, place, &desk),
        Case::Computer => computer(p, f, place, &desk),
    }
}

fn cabinet(p: &mut ChildSpawnerCommands, f: &Fonts, place: &Place, desk: &Desk) {
    let half = place.half.x + 0.215;
    let node = Node { height: px(0.057 * desk.h), justify_content: JustifyContent::Center, ..row(0.0) };
    p.spawn(desk.at(-half, -0.499, half * 2.0, node)).with_children(|p| {
        let shadow = TextShadow { offset: vec2(0.0, 3.0), color: hex(0xffe9a0).with_alpha(0.7) };
        p.spawn((f.big("SALLE DE JEUX DES SACRIPANTS", 0.036 * desk.h, 0x5a1038), shadow));
    });
    // Les gros boutons du pupitre, et la boule du manche.
    for (x, color) in [(-0.40, 0xe8262e_u32), (0.24, 0xffc22e), (0.32, 0x36c8ff), (0.40, 0xff5fa8)] {
        let size = if x < 0.0 { 0.058 } else { 0.044 } * desk.h;
        let node = Node { height: px(size), border: px(size * 0.09).all(), border_radius: BorderRadius::all(px(size / 2.0)), ..default() };
        p.spawn((
            desk.at(x, 0.5 - 0.034, size / desk.h, node),
            BackgroundColor(hex(color)),
            BorderColor::all(hex(DEEP)),
            BoxShadow::new(hex(color).with_alpha(0.35), px(0), px(0), px(4), px(14)),
        ))
        .with_children(|p| {
            let glint = size * 0.24;
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(size * 0.17),
                    top: px(size * 0.11),
                    width: px(glint),
                    height: px(glint * 0.7),
                    border_radius: BorderRadius::all(px(glint)),
                    ..default()
                },
                BackgroundColor(Color::WHITE.with_alpha(0.55)),
            ));
        });
    }
    if place.half.x + 0.19 > desk.aspect / 2.0 {
        return;
    }
    // Le mode d'emploi, collé de travers.
    let wide = 0.172;
    let left = -place.half.x - 0.034 - wide;
    let node = Node { padding: UiRect::axes(px(14), px(13)), ..column(11.0) };
    p.spawn((panel(desk.at(left, -0.27, wide, node), PAPER, 18.0), Motion::settled(-1.6), UiTransform::IDENTITY)).with_children(|p| {
        p.spawn(f.label("Mode d'emploi", 23.0, RED));
        hint(p, f, &[Cap::Arrows, Cap::Letters], "bouger");
        hint(p, f, &[Cap::Fixed("Espace", GamepadButton::South)], "sauter, tirer, valider");
        hint(p, f, &[Cap::Fixed("Entrée", GamepadButton::Start)], "commencer, souffler");
        hint(p, f, &[Cap::Fixed("Retour arr.", GamepadButton::LeftTrigger)], "changer de jeu");
        hint(p, f, &[Cap::Of(Deed::Leave)], "rendre la borne");
    });
    // Le monnayeur.
    let node = Node { padding: UiRect::axes(px(12), px(16)), align_items: AlignItems::Center, ..column(10.0) };
    p.spawn(panel(desk.at(place.half.x + 0.040, 0.05, 0.158, node), 0x2c2838, 16.0)).with_children(|p| {
        p.spawn(f.big("1 BOUTON", 25.0, GOLD));
        p.spawn((
            Node { width: px(20), height: px(76), border: px(4).all(), border_radius: BorderRadius::all(px(9)), ..default() },
            BackgroundColor(hex(0x0a0610)),
            BorderColor::all(hex(0xb8b2c8)),
            BoxShadow::new(hex(RED).with_alpha(0.8), px(0), px(0), px(3), px(16)),
        ));
        p.spawn(f.big("1 PARTIE", 25.0, GOLD));
        p.spawn(f.middle("Les boutons de culotte sont acceptés.", 17.0, 0xcfc6e0));
    });
}

fn minitel(p: &mut ChildSpawnerCommands, f: &Fonts, place: &Place, desk: &Desk) {
    // Les touches de fonction, à droite de l'écran, à l'endroit où un doigt les trouverait.
    let left = place.mid.x + place.half.x + 0.066;
    let wide = (place.half.x + 0.255 - 0.030 - left).min(desk.aspect / 2.0 - left - 0.01);
    let keys = [
        ("Sommaire", "Début", pad::HOME, PLASTIC, GamepadButton::North),
        ("Suite", "flèche droite", pad::NEXT, PLASTIC, GamepadButton::RightTrigger),
        ("Retour", "flèche gauche", pad::PREV, PLASTIC, GamepadButton::LeftTrigger),
        ("Répétition", "Fin", pad::AGAIN, PLASTIC, GamepadButton::RightThumb),
        ("Correction", "Retour arr.", pad::RUB, PLASTIC, GamepadButton::West),
        ("Envoi", "Entrée", pad::START, 0x2f8f4e, GamepadButton::South),
        ("Raccrocher", "Échap", 0, 0xa8392f, GamepadButton::Select),
    ];
    let tall = 0.069;
    for (k, (name, short, code, face, button)) in keys.into_iter().enumerate() {
        // Raccrocher se tient un peu à l'écart : on ne coupe pas une communication par mégarde.
        let y = -0.452 + k as f32 * (tall + 0.0135) + if code == 0 { 0.030 } else { 0.0 };
        let node = Node {
            height: px(tall * desk.h),
            padding: UiRect::axes(px(16), px(0)),
            justify_content: JustifyContent::SpaceBetween,
            border: px(3).all(),
            border_radius: BorderRadius::all(px(12)),
            ..row(8.0)
        };
        p.spawn((
            FnKey(code),
            desk.at(left, y, wide, node),
            BackgroundColor(hex(face)),
            BorderColor::all(hex(0x241a15)),
            BoxShadow::new(hex(0x241a15), px(0), px(6), px(0), px(0)),
        ))
        .with_children(|p| {
            p.spawn(f.label(name, 0.0265 * desk.h, PAPER));
            p.spawn((f.text("", 0.0158 * desk.h, 0xe8d8bc), Say(short, "")));
            cap(p, Cap::Only(button));
        });
    }
    // Un pense-bête de Célestine.
    let node = Node { padding: UiRect::axes(px(14), px(9)), ..column(2.0) };
    p.spawn((
        desk.at(left + 0.012, 0.196, wide - 0.024, node),
        BackgroundColor(hex(0xffe873)),
        BoxShadow::new(Color::BLACK.with_alpha(0.35), px(2), px(5), px(0), px(7)),
        Motion::settled(1.8),
        UiTransform::IDENTITY,
    ))
    .with_children(|p| {
        p.spawn(f.label("3615 ILE", 0.026 * desk.h, 0x274a9a));
        p.spawn(f.text("Tout le reste part de là.\nEt l'autre code, ne le dis à personne. C.", 0.0165 * desk.h, 0x274a9a));
    });
}

fn computer(p: &mut ChildSpawnerCommands, f: &Fonts, place: &Place, desk: &Desk) {
    // La largeur libre à gauche de l'écran, si elle vaut la peine.
    let free = desk.aspect / 2.0 + place.mid.x - place.half.x - 0.064;
    if free < 0.19 {
        return;
    }
    let wide = (free - 0.05).min(0.23);
    let node = Node { padding: px(18).all(), ..column(12.0) };
    p.spawn((
        desk.at(-desk.aspect / 2.0 + 0.022, -0.30, wide, node),
        BackgroundColor(hex(0xffe873)),
        BoxShadow::new(Color::BLACK.with_alpha(0.45), px(3), px(8), px(0), px(10)),
        Motion::settled(-2.2),
        UiTransform::IDENTITY,
    ))
    .with_children(|p| {
        p.spawn(f.label("Pour surfer", 26.0, RED));
        let how = Say("La souris clique, la molette déroule.", "Le stick droit mène la flèche, le gauche déroule la page.");
        p.spawn((f.text("", 20.0, PLUM), how));
        hint(p, f, &[Cap::Fixed("Tab", GamepadButton::RightTrigger), Cap::Fixed("Entrée", GamepadButton::South)], "passer de lien en lien");
        hint(p, f, &[Cap::Fixed("Retour arrière", GamepadButton::East)], "la page d'avant");
        p.spawn(row(8.0)).with_children(|p| {
            cap(p, Cap::Of(Deed::Leave));
            p.spawn(f.text("éteindre", 20.0, PLUM));
        });
        p.spawn(f.text("Personne ne téléphone pendant ce temps !!!", 18.0, 0x7a5c80));
    });
}

/// Ce qui se passe dehors, en haut de l'écran : un défi qui commence, quelqu'un qui arrive en courant.
pub fn banner(p: &mut ChildSpawnerCommands, f: &Fonts, title: &str, sub: &str, urgent: bool, fresh: bool) {
    let node = Node { padding: UiRect::axes(px(24), px(7)), ..row(18.0) };
    let face = if urgent { RED } else { GOLD };
    // Un compte à rebours change chaque seconde : il n'entre en scène qu'une fois.
    let motion = if fresh { Motion::new(0, vec2(0.0, -140.0), 0.0) } else { Motion::settled(0.0) };
    p.spawn((panel(node, face, 20.0), motion, UiTransform::IDENTITY)).with_children(|p| {
        let ink = if urgent { 0xffffff } else { PLUM };
        p.spawn(f.label(title, 26.0, ink));
        if !sub.is_empty() {
            p.spawn(f.text(sub, 21.0, ink));
        }
        if urgent {
            cap(p, Cap::Of(Deed::Leave));
        }
    });
}
