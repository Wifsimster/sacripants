//! La remise des prix : le maire parle, le podium se dévoile de la troisième à la première place, puis le tableau complet.

use bevy::prelude::*;
use game::{Ceremony, PlayerInfo, Stage, podium};

use crate::caps::cap;
use crate::controls::{Cap, Deed};
use crate::eye::Eye;
use crate::hud::{Regions, Slot, dot, paint, panel, shown, spaced};
use crate::look::Land;
use crate::look::specks::Specks;
use crate::menu::{Menu, playing};
use crate::party::Party;
use crate::sound::{Noise, Play};
use crate::ui::{Fonts, GOLD, Motion, PAPER, PLUM, RED, SHADE, column, hex, row};

/// Ce que montre la caméra.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Scene {
    Mayor,
    /// La place numéro tant, en partant de zéro.
    Rank(usize),
    /// Tout le monde, le tableau et les prix farfelus.
    Board,
}

/// Secondes accordées au maire, à chaque marche, et à la première.
const SPEECH: f32 = 5.0;
const STEP: f32 = 3.6;
const CROWN: f32 = 6.5;
/// Un prix de plus à l'écran toutes les tant de secondes.
const AWARD: f32 = 1.2;

/// Quelle scène à cet instant, et depuis combien de temps.
fn scene(t: f32, players: usize) -> (Scene, f32) {
    if t < SPEECH {
        return (Scene::Mayor, t);
    }
    let mut left = t - SPEECH;
    for k in (0..players.min(3)).rev() {
        let long = if k == 0 { CROWN } else { STEP };
        if left < long {
            return (Scene::Rank(k), left);
        }
        left -= long;
    }
    (Scene::Board, left)
}

#[derive(Resource, Default)]
pub struct Gala {
    scene: Option<Scene>,
}

impl Gala {
    /// Le podium est passé : place à la fête.
    pub fn feast(&self) -> bool {
        self.scene == Some(Scene::Board)
    }
}

pub struct GalaPlugin;

impl Plugin for GalaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gala>().add_systems(Update, (film.run_if(playing), board).chain());
    }
}

/// La caméra va de l'un à l'autre.
fn film(
    (party, land): (Res<Party>, Res<Land>),
    (mut gala, mut eye, mut specks): (ResMut<Gala>, ResMut<Eye>, ResMut<Specks>),
    mut play: MessageWriter<Play>,
) {
    let Some(Stage::Ceremony(c)) = party.stage() else {
        if gala.scene.take().is_some() {
            eye.glide(1.2);
            eye.fixed = None;
        }
        return;
    };
    let (what, _) = scene(party.since(c.since), c.ranking.len());
    if gala.scene == Some(what) {
        return;
    }
    let first = gala.scene.replace(what).is_none();
    let island = &*land.0;
    let stage = island.spot("estrade");
    let (from, to) = match what {
        Scene::Mayor => {
            play.write(Play::new(Noise::Drumroll).after(SPEECH - 4.6));
            (stage.local(5.4, 1.7, 4.8), stage.local(4.0, 1.35, 0.6))
        }
        Scene::Rank(k) => {
            let (at, _) = podium(island, k);
            let side = [0.9, 1.3, -1.3][k];
            let turn = Quat::from_rotation_y(stage.yaw);
            specks.confetti(at + Vec3::Y * 2.0, if k == 0 { 160 } else { 50 });
            play.write(Play::new([Noise::First, Noise::Second, Noise::Third][k]));
            play.write(Play::new(Noise::Cheer).after(0.5).loud(if k == 0 { 1.0 } else { 0.6 }));
            (at + turn * vec3(side, 1.25, if k == 0 { 3.9 } else { 3.3 }), at + Vec3::Y * 0.85)
        }
        Scene::Board => (stage.local(0.0, 3.3, 11.5), stage.local(0.0, 2.6, 0.0)),
    };
    if !first {
        eye.glide(0.8);
    }
    eye.fixed = Some((from, to));
}

fn board(mut commands: Commands, (party, menu, fonts, gala): (Res<Party>, Res<Menu>, Res<Fonts>, Res<Gala>), mut regions: ResMut<Regions>) {
    let live = if let Some(Stage::Ceremony(c)) = party.stage() { Some((c, party.since(c.since))) } else { None };
    let live = live.filter(|_| shown(&menu, &party));
    let f = &*fonts;
    let now = live.map(|(c, spent)| (c, scene(spent, c.ranking.len())));
    let prizes = now.map_or(0, |(_, (_, spent))| 1 + (spent / AWARD) as usize);
    let want = now.map(|(c, (s, _))| match s {
        Scene::Board => format!("tableau{}{}", prizes.min(c.awards.len()), c.ranking.len()),
        s => format!("{s:?}"),
    });
    regions.keep(&mut commands, Slot::Gala, want, |commands, _| {
        let full = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
        let Some((c, (what, _))) = now else { return commands.spawn_empty().id() };
        let who = |id: u8| party.state.as_ref().and_then(|s| s.player(id));
        match what {
            Scene::Mayor => caption(commands, full, |p| {
                p.spawn((f.big("Et maintenant, les résultats…", 58.0, 0xffffff), TextShadow { offset: vec2(0.0, 5.0), color: hex(PLUM) }));
            }),
            Scene::Rank(k) => caption(commands, full, |p| {
                let Some((id, score)) = c.ranking.get(k) else { return };
                let (title, face, size) =
                    [("Sacripant en chef", GOLD, 74.0), ("Deuxième place", 0xe4e8f0, 56.0), ("Troisième place", 0xf0b88a, 56.0)][k];
                let node = Node { padding: UiRect::axes(px(56), px(18)), align_items: AlignItems::Center, ..column(2.0) };
                p.spawn((panel(node, face, 34.0), Motion::new(0, vec2(0.0, 400.0), -1.2), UiTransform::IDENTITY)).with_children(|p| {
                    p.spawn(f.big(title, 34.0, RED));
                    p.spawn(f.big(who(*id).map_or("…", |p| p.name.as_str()), size, PLUM));
                    p.spawn(f.big(&format!("{} points", spaced(*score)), 34.0, PLUM));
                });
            }),
            Scene::Board => {
                let node = Node { justify_content: JustifyContent::SpaceBetween, padding: px(54).all(), ..full };
                commands
                    .spawn((Node { align_items: AlignItems::FlexStart, ..node }, Pickable::IGNORE))
                    .with_children(|p| {
                        ranking(p, f, c, (party.me, party.state.as_ref().map_or(1, |s| s.day)), &who);
                        awards(p, f, c, prizes, &who);
                    })
                    .id()
            }
        }
    });
    // La fête finie, on se promène : une autre journée ne commence que si l'hôte le demande.
    let left = live.filter(|_| gala.feast()).map(|(_, spent)| (game::play::CEREMONY - spent).max(0.0) as u32);
    regions.keep(&mut commands, Slot::Next, left.map(|s| s.to_string()), |commands, _| {
        let foot = Node { position_type: PositionType::Absolute, bottom: px(34), left: px(60), ..row(14.0) };
        let shadow = || TextShadow { offset: vec2(0.0, 3.0), color: hex(PLUM) };
        commands
            .spawn((foot, Pickable::IGNORE))
            .with_children(|p| {
                p.spawn((f.label(&format!("Retour sur l'île dans {} s", left.unwrap_or(0)), 30.0, 0xffffff), shadow()));
                if party.host {
                    cap(p, Cap::Of(Deed::Ok));
                    p.spawn((f.label("Encore une journée !", 30.0, 0xffffff), shadow()));
                }
            })
            .id()
    });
}

/// Un titre, en bas de l'image.
fn caption(commands: &mut Commands, full: Node, fill: impl FnOnce(&mut ChildSpawnerCommands)) -> Entity {
    let node = Node { justify_content: JustifyContent::Center, align_items: AlignItems::FlexEnd, padding: UiRect::bottom(px(80)), ..full };
    commands.spawn((node, Pickable::IGNORE)).with_children(fill).id()
}

type Lookup<'a> = &'a dyn Fn(u8) -> Option<&'a PlayerInfo>;

fn ranking(p: &mut ChildSpawnerCommands, f: &Fonts, c: &Ceremony, (me, day): (u8, u16), who: Lookup) {
    let node = Node { width: px(560), padding: px(26).all(), ..column(8.0) };
    p.spawn((panel(node, PAPER, 32.0), Motion::settled(-0.6), UiTransform::IDENTITY)).with_children(|p| {
        p.spawn(f.label(&if day > 1 { format!("Journée {day}") } else { "Le tableau".into() }, 42.0, RED));
        for (k, (id, score)) in c.ranking.iter().enumerate() {
            let Some(i) = who(*id) else { continue };
            let node = Node {
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(px(14), px(5)),
                border_radius: BorderRadius::all(px(14)),
                ..row(14.0)
            };
            p.spawn((node, BackgroundColor(if *id == me { hex(0xffdf8a) } else { Color::NONE }))).with_children(|p| {
                p.spawn(row(14.0)).with_children(|p| {
                    p.spawn(f.big(&(k + 1).to_string(), 32.0, RED));
                    dot(p, paint(i), 26.0);
                    p.spawn(f.label(&i.name, 30.0, PLUM));
                });
                p.spawn(f.big(&spaced(*score), 34.0, PLUM));
            });
            let many = |n: u32, one: &str, more: &str| format!("{n} {}", if n > 1 { more } else { one });
            let (pranks, winks) = (i.pranks.count_ones(), i.secrets.count_ones());
            let mut line = format!("{}, {}", many(pranks, "bêtise", "bêtises"), many(winks, "clin d'œil", "clins d'œil"));
            if i.crowns > 0 {
                line += &format!(", {}", many(i.crowns.into(), "journée gagnée", "journées gagnées"));
            }
            p.spawn(Node { padding: UiRect::left(px(76)), ..default() }).with_children(|p| {
                p.spawn(f.text(&line, 19.0, 0x7a5c80));
            });
        }
    });
}

/// Les prix que personne n'a demandés, l'un après l'autre.
fn awards(p: &mut ChildSpawnerCommands, f: &Fonts, c: &Ceremony, most: usize, who: Lookup) {
    p.spawn(Node { width: px(620), ..column(12.0) }).with_children(|p| {
        // Au-delà de huit, les premiers laissent la place aux suivants.
        let skip = most.min(c.awards.len()).saturating_sub(8);
        for (k, a) in c.awards.iter().enumerate().take(most).skip(skip) {
            let node = Node { padding: UiRect::axes(px(20), px(9)), ..column(1.0) };
            let motion = if k + 1 == most { Motion::new(0, vec2(800.0, 0.0), 0.5) } else { Motion::settled(0.5) };
            p.spawn((panel(node, SHADE, 20.0), motion, UiTransform::IDENTITY)).with_children(|p| {
                p.spawn(row(12.0)).with_children(|p| {
                    p.spawn(f.label(&a.title, 26.0, RED));
                    p.spawn(f.label(who(a.player).map_or("…", |p| p.name.as_str()), 24.0, PLUM));
                });
                p.spawn(f.text(&a.why, 21.0, PLUM));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_winner_comes_last() {
        let mut seen = vec![];
        for k in 0..(game::play::CEREMONY * 10.0) as usize {
            let s = scene(k as f32 / 10.0, 5).0;
            if seen.last() != Some(&s) {
                seen.push(s);
            }
        }
        assert_eq!(seen, [Scene::Mayor, Scene::Rank(2), Scene::Rank(1), Scene::Rank(0), Scene::Board]);
        assert_eq!(scene(SPEECH + 0.1, 1).0, Scene::Rank(0), "seul, on monte quand même sur la première marche");
        // Le tableau reste assez longtemps pour lire tous les prix, deux par personne au plus.
        let spent = SPEECH + 2.0 * STEP + CROWN;
        assert!(game::play::CEREMONY - spent > 2.0 * game::MAX_PLAYERS as f32 * AWARD + 3.0);
    }
}
