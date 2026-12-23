//! Les touches dessinées : un clavier ou une manette, selon ce que l'on a en main, et toujours celles que l'on s'est choisies.

use bevy::prelude::*;
use bevy::ui::UiSystems;

use crate::controls::{Cap, Controls, Glyph};
use crate::ui::{DEEP, Fonts, PAPER, PLUM, RED, hex, key, row};

pub struct CapsPlugin;

impl Plugin for CapsPlugin {
    fn build(&self, app: &mut App) {
        // Avant la mise en page : une touche n'est jamais vide, même le temps d'une image.
        app.add_systems(PostUpdate, draw.before(UiSystems::Prepare));
    }
}

/// Une touche à dessiner.
pub fn cap(p: &mut ChildSpawnerCommands, what: Cap) {
    p.spawn((row(5.0), what, Pickable::IGNORE));
}

/// Un texte qui dépend de ce que l'on a en main : au clavier, puis à la manette.
#[derive(Component)]
pub struct Say(pub &'static str, pub &'static str);

/// Dessine les nouvelles venues, et toutes les autres quand un réglage change ou que l'on prend la manette.
fn draw(
    mut commands: Commands,
    (controls, fonts): (Res<Controls>, Res<Fonts>),
    all: Query<(Entity, Ref<Cap>)>,
    mut texts: Query<(Ref<Say>, &mut Text)>,
    mut seen: Local<u32>,
) {
    let turned = std::mem::replace(&mut *seen, controls.looks) != controls.looks;
    for (e, what) in all.iter().filter(|c| turned || c.1.is_added()) {
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            for g in controls.glyph(*what) {
                glyph(p, &fonts, &g);
            }
        });
    }
    for (say, mut text) in texts.iter_mut().filter(|t| turned || t.0.is_added()) {
        text.0 = if controls.pad { say.1 } else { say.0 }.into();
    }
}

const SIDE: f32 = 40.0;
const DARK: u32 = 0x4b4a5c;

/// Le corps d'un bouton : même trait et même tranche que les touches du clavier.
fn body(wide: f32, tall: f32, round: BorderRadius, color: u32) -> impl Bundle {
    (
        Node {
            width: px(wide),
            height: px(tall),
            border: UiRect { left: px(3), right: px(3), top: px(3), bottom: px(5) },
            border_radius: round,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(hex(color)),
        BorderColor::all(hex(PLUM)),
        Pickable::IGNORE,
    )
}

/// Un petit rectangle clair, posé par son coin.
fn bit(p: &mut ChildSpawnerCommands, (x, y): (f32, f32), (w, h): (f32, f32), color: u32) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            width: px(w),
            height: px(h),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(hex(color)),
        Pickable::IGNORE,
    ));
}

fn glyph(p: &mut ChildSpawnerCommands, f: &Fonts, what: &Glyph) {
    use GamepadButton::*;
    let disc = BorderRadius::all(px(SIDE / 2.0));
    let (b, letter) = match what {
        Glyph::Text(t) => return key(p, f, t),
        Glyph::Nothing => return key(p, f, "-"),
        Glyph::Wait => {
            p.spawn(body(64.0, SIDE, BorderRadius::all(px(10)), RED)).with_children(|p| {
                p.spawn(f.big("?", 24.0, 0xffffff));
            });
            return;
        }
        Glyph::Stick(side) => {
            p.spawn(body(SIDE, SIDE, disc, DARK)).with_children(|p| {
                p.spawn((
                    Node {
                        width: px(26),
                        height: px(26),
                        border: px(2).all(),
                        border_radius: BorderRadius::all(px(13)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(hex(0xb9b8cc)),
                ))
                .with_children(|p| {
                    p.spawn(f.big(side, 17.0, 0xffffff));
                });
            });
            return;
        }
        Glyph::Button(b, name) => (*b, *name),
    };
    match b {
        South | East | West | North => {
            let color = match b {
                South => 0x4fae3d,
                East => 0xe0433b,
                West => 0x3a7fdc,
                _ => 0xf0ae16,
            };
            p.spawn(body(SIDE, SIDE, disc, color)).with_children(|p| {
                p.spawn(f.big(letter, 23.0, 0xffffff));
            });
        }
        // Une croix, dont la branche utile est claire.
        DPadUp | DPadDown | DPadLeft | DPadRight => {
            p.spawn(body(SIDE, SIDE, BorderRadius::all(px(12)), DARK)).with_children(|p| {
                let tone = |on: bool| if on { 0xffffff } else { 0x8a899e };
                bit(p, (13.0, 4.0), (8.0, 11.0), tone(b == DPadUp));
                bit(p, (13.0, 17.0), (8.0, 11.0), tone(b == DPadDown));
                bit(p, (4.0, 12.0), (11.0, 8.0), tone(b == DPadLeft));
                bit(p, (19.0, 12.0), (11.0, 8.0), tone(b == DPadRight));
            });
        }
        Start => {
            p.spawn(body(SIDE, SIDE, disc, DARK)).with_children(|p| {
                (0..3).for_each(|k| bit(p, (9.0, 9.0 + k as f32 * 6.0), (16.0, 3.0), 0xffffff));
            });
        }
        // Deux fenêtres l'une sur l'autre.
        Select => {
            p.spawn(body(SIDE, SIDE, disc, DARK)).with_children(|p| {
                bit(p, (8.0, 8.0), (12.0, 10.0), 0xffffff);
                bit(p, (13.0, 13.0), (14.0, 12.0), DARK);
                bit(p, (14.0, 14.0), (12.0, 10.0), 0xffffff);
            });
        }
        LeftThumb | RightThumb => {
            p.spawn(body(SIDE, SIDE, disc, DEEP)).with_children(|p| {
                p.spawn(f.big(letter, 18.0, PAPER));
            });
        }
        // Gâchettes en dôme, boutons de tranche en pastille.
        _ => {
            let high = matches!(b, LeftTrigger2 | RightTrigger2);
            let round = if high { BorderRadius::px(18.0, 18.0, 8.0, 8.0) } else { BorderRadius::all(px(12)) };
            p.spawn(body(54.0, if high { SIDE } else { 34.0 }, round, DARK)).with_children(|p| {
                p.spawn(f.big(letter, 20.0, 0xffffff));
            });
        }
    }
}
