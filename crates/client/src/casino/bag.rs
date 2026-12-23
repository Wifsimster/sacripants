//! La besace et ses six cases, et la vitrine des lots avec le vestiaire.

use bevy::prelude::*;
use game::prizes::WORN;
use game::{BAG, PRIZES, PlayerInfo, What};

use super::{Do, View, broke, glint, heading, hint, picture};
use crate::controls::{Cap, Deed};
use crate::hud::panel;
use crate::settings::Settings;
use crate::ui::{Face, GOLD, Motion, PAPER, PLUM, RED, SHADE, button, column, hex, plank, row};

const SOFT: u32 = 0x7a5c80;

pub fn bag(p: &mut ChildSpawnerCommands, v: &View) {
    let (f, me) = (v.f, v.me);
    let node = Node { width: px(1120), padding: px(34).all(), align_self: AlignSelf::Center, ..column(22.0) };
    p.spawn(plank(node, PAPER, 36.0)).with_children(|p| {
        heading(p, f, "La besace", RED, me.purse);
        p.spawn(row(14.0)).with_children(|p| {
            for k in 0..BAG {
                let node = Node { width: px(160), height: px(196), padding: px(6).all(), ..column(2.0) };
                let Some(make) = me.bag.get(k) else {
                    // Une case vide : on voit qu'il reste de la place.
                    let node = Node { border: px(4).all(), border_radius: BorderRadius::all(px(22)), ..node };
                    p.spawn((node, BackgroundColor(hex(SHADE).with_alpha(0.5)), BorderColor::all(hex(SHADE)), Pickable::IGNORE));
                    continue;
                };
                p.spawn(button(node, Face(0xffffff, 0xffe39a), 22.0, k, Motion::settled(0.0), Do::Take(k as u8, *make))).with_children(|p| {
                    p.spawn(f.thing(make.look().0, 138.0, None));
                    let name = make.name();
                    p.spawn(f.middle(&name, if name.chars().count() > 22 { 15.0 } else { 18.0 }, PLUM));
                    if !v.pad {
                        let at = Node { position_type: PositionType::Absolute, left: px(10), top: px(2), ..default() };
                        p.spawn(at).with_children(|p| {
                            p.spawn(f.big(&(k + 1).to_string(), 24.0, 0x9a7aa0));
                        });
                    }
                });
            }
        });
        // Ce que l'on tient, et qui n'y est pas encore.
        let node = Node { padding: UiRect::axes(px(18), px(6)), min_height: px(76), ..row(16.0) };
        p.spawn((Node { border_radius: BorderRadius::all(px(20)), ..node }, BackgroundColor(hex(SHADE).with_alpha(0.55)))).with_children(|p| {
            let full = me.bag.len() >= BAG;
            match v.held {
                Some(m) => {
                    p.spawn(f.thing(m.look().0, 84.0, None));
                    p.spawn(f.text(&format!("En main : {}.", m.name()), 24.0, PLUM));
                    if full {
                        p.spawn(f.text("La besace est pleine : ressortir un objet l'échange.", 22.0, SOFT));
                    } else {
                        let key = Cap::Fixed("Espace", GamepadButton::North);
                        super::plate(p, f, 20, Face(GOLD, 0xffdc6e), Do::Stow, ("Ranger", 26.0), key);
                    }
                }
                None if me.bag.is_empty() => {
                    let text = "Rien là-dedans ! Ramassez quelque chose, puis rangez-le d'une touche : presque tout ce qui se porte d'une main y entre.";
                    p.spawn(Node { max_width: px(960), ..default() }).with_children(|p| {
                        p.spawn(f.text(text, 23.0, PLUM));
                    });
                }
                None => {
                    p.spawn(f.text("Les mains vides. Choisissez ce que vous voulez en ressortir.", 23.0, PLUM));
                }
            }
        });
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(20.0) }).with_children(|p| {
            hint(p, f, Cap::Of(Deed::Bag), "range ce que l'on tient, partout sur l'île", SOFT);
            p.spawn(f.text("Tout cela se mise au casino, entre la ferme et le phare.", 21.0, SOFT));
        });
    });
}

/// Ce lot est-il sur nous ?
fn worn(me: &PlayerInfo, what: What) -> bool {
    match what {
        What::Hat(h) => me.hat == Some(h),
        What::Outfit(n) => me.looks.suit == Some(n),
        What::Item(_) => false,
    }
}

pub fn window(p: &mut ChildSpawnerCommands, v: &View, set: &Settings) {
    let (f, me) = (v.f, v.me);
    let Some(state) = v.party.state.as_ref() else { return };
    let node = Node { width: px(1400), padding: px(30).all(), align_self: AlignSelf::Center, ..column(16.0) };
    p.spawn(plank(node, PAPER, 36.0)).with_children(|p| {
        heading(p, f, "La vitrine", RED, me.purse);
        p.spawn(row(14.0)).with_children(|p| {
            for (k, lot) in state.fixtures.window.iter().enumerate() {
                let node = Node { width: px(256), height: px(330), padding: px(10).all(), ..column(4.0) };
                let Some(prize) = PRIZES.get(*lot as usize) else {
                    p.spawn(panel(Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..node }, SHADE, 24.0))
                        .with_children(|p| {
                            p.spawn(f.middle("Vendu ! La maison se réapprovisionne.", 22.0, SOFT));
                        });
                    continue;
                };
                let price = prize.tier.price();
                // Ce qui se porte ne s'achète qu'une fois.
                let have = (*lot as usize) < WORN && set.has(*lot);
                let rich = me.purse >= price && !have;
                let node = Node { justify_content: JustifyContent::FlexStart, ..node };
                p.spawn(button(node, Face(0xffffff, 0xffe39a), 24.0, k, Motion::settled(0.0), Do::Buy(k as u8, *lot))).with_children(|p| {
                    tier(p, v, prize.tier);
                    p.spawn(f.thing(&picture(prize.what), 176.0, None));
                    p.spawn(f.big(prize.name, if prize.name.chars().count() > 20 { 20.0 } else { 23.0 }, PLUM));
                    p.spawn(f.middle(prize.note, 16.5, SOFT));
                    let at = Node { position_type: PositionType::Absolute, bottom: px(-16), ..default() };
                    p.spawn(at).with_children(|p| {
                        let node = Node { padding: UiRect::axes(px(14), px(0)), ..row(4.0) };
                        p.spawn(panel(node, if rich { GOLD } else { 0xcfc3b0 }, 16.0)).with_children(|p| {
                            if have {
                                p.spawn(f.big("Déjà à vous", 22.0, PLUM));
                                return;
                            }
                            p.spawn(f.big(&price.to_string(), 28.0, PLUM));
                            p.spawn(f.thing("bigButton", 40.0, None));
                        });
                    });
                });
            }
        });
        p.spawn(Node { margin: UiRect::top(px(18)), ..row(0.0) }).with_children(|p| {
            p.spawn(f.label("Mon vestiaire", 32.0, PLUM));
        });
        let mine: Vec<u8> = (0..WORN as u8).filter(|k| set.has(*k)).collect();
        if mine.is_empty() {
            p.spawn(f.text("Un chapeau ou une tenue gagnés ici restent à vous pour toujours, d'une journée à l'autre.", 22.0, SOFT));
        } else {
            p.spawn(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(14), ..row(8.0) }).with_children(|p| {
                for (n, k) in mine.iter().enumerate() {
                    let on = worn(me, PRIZES[*k as usize].what);
                    let node = Node { width: px(112), height: px(84), ..default() };
                    let face = if on { Face(GOLD, 0xffdc6e) } else { Face(0xffffff, 0xffe39a) };
                    p.spawn(button(node, face, 18.0, 10 + n, Motion::settled(0.0), Do::Wear(*k))).with_children(|p| {
                        p.spawn(f.thing(&picture(PRIZES[*k as usize].what), 96.0, None));
                    });
                }
            });
        }
        p.spawn(row(26.0)).with_children(|p| {
            hint(p, f, Cap::Fixed("1 à 5", GamepadButton::South), "acheter", SOFT);
            if !mine.is_empty() {
                p.spawn(f.text("Au vestiaire, un appui met, un autre enlève.", 21.0, SOFT));
            }
            if me.purse == 0 {
                p.spawn(Node { max_width: px(760), ..default() }).with_children(|p| broke(p, f, SOFT));
            }
        });
    });
}

/// L'étiquette d'une rareté.
fn tier(p: &mut ChildSpawnerCommands, v: &View, tier: game::Tier) {
    let node = Node { padding: UiRect::axes(px(12), px(1)), border_radius: BorderRadius::all(px(12)), ..default() };
    p.spawn((node, BackgroundColor(hex(glint(tier))), Pickable::IGNORE)).with_children(|p| {
        p.spawn(v.f.big(tier.name(), 17.0, if tier == game::Tier::Legend { PLUM } else { 0xffffff }));
    });
}
