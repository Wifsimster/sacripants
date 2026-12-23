//! Ce qui flotte au-dessus des têtes : les noms, les bulles, et les repères des défis.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::text::LineBreak;
use bevy::window::PrimaryWindow;
use game::{BodyId, Event, FlashKind, GATES, Stage};

use crate::cast::Shown;
use crate::look::Land;
use crate::menu::{Menu, Page};
use crate::party::{Heard, Party, folk};
use crate::ui::{DEEP, Fonts, GOLD, PAPER, PLUM, RED, hex};
use crate::voice::Talk;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum From {
    Body(BodyId),
    /// Une voix, à un endroit : arrondi au décimètre.
    Spot([i32; 3]),
}

struct Bubble {
    text: String,
    since: f32,
    until: f32,
    entity: Option<Entity>,
}

/// Bulles à la fois. On n'en lit pas tant, et un hôte trafiqué pourrait en souffler sans fin.
const MOST: usize = 48;

#[derive(Resource, Default)]
pub struct Bubbles {
    all: HashMap<From, Bubble>,
    now: f32,
}

impl Bubbles {
    pub fn talks(&self, id: BodyId) -> bool {
        self.all.get(&From::Body(id)).is_some_and(|b| self.now < b.since + (b.until - b.since) * 0.6)
    }
    /// Ce que dit quelqu'un, et depuis combien de secondes.
    pub fn speech(&self, id: BodyId) -> Option<(&str, f32)> {
        self.all.get(&From::Body(id)).map(|b| (b.text.as_str(), self.now - b.since))
    }
    /// Une bulle est affichée au-dessus de cette tête.
    pub fn shows(&self, id: BodyId) -> bool {
        self.all.contains_key(&From::Body(id))
    }
    pub fn say(&mut self, id: BodyId, text: &str) {
        self.put(From::Body(id), text);
    }
    pub fn shout(&mut self, at: Vec3, text: &str) {
        self.put(From::Spot(at.to_array().map(|v| (v * 10.0) as i32)), text);
    }
    fn put(&mut self, from: From, text: &str) {
        let now = self.now;
        let lasts = 1.8 + text.chars().count() as f32 * 0.055;
        if self.all.len() >= MOST && !self.all.contains_key(&from) {
            return;
        }
        let entity = self.all.remove(&from).and_then(|b| b.entity);
        // L'ancienne bulle est refaite avec le nouveau texte.
        self.all.insert(from, Bubble { text: text.into(), since: now, until: now + lasts, entity });
    }
}

/// Une étiquette posée sur l'écran, à la place de quelque chose du monde.
#[derive(Component)]
struct Tag;

/// Le repère du défi en cours ou de la prochaine porte de la course.
#[derive(Component)]
struct Beacon;

#[derive(Component)]
struct BeaconText;

/// La prochaine porte, pour qui fait la course.
#[derive(Resource, Default)]
pub struct Racing(pub Option<u8>);

pub struct LabelsPlugin;

impl Plugin for LabelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bubbles>().init_resource::<Racing>().add_systems(Update, listen).add_systems(
            PostUpdate,
            (bubbles, names, beacon).chain().after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Layout),
        );
    }
}

fn listen(
    time: Res<Time>,
    (party, talk): (Res<Party>, Res<Talk>),
    mut heard: MessageReader<Heard>,
    mut all: ResMut<Bubbles>,
    mut race: ResMut<Racing>,
    mut stage: Local<Option<std::mem::Discriminant<Stage>>>,
) {
    all.now = time.elapsed_secs();
    for Heard(e) in heard.read() {
        match e {
            Event::Say { who, text } => all.say(*who, text),
            Event::Chat { player, text } if !talk.mutes(&party, *player) => all.say(*player as BodyId, text),
            Event::Shout { at, text } => all.shout(Vec3::from(*at), text),
            Event::Snore { at } => all.shout(Vec3::from(*at) + Vec3::Y * 0.9, "Zzzz…"),
            Event::Checkpoint { player, k } if *player == party.me => race.0 = ((*k as usize) < GATES.len()).then_some(*k),
            _ => {}
        }
    }
    // La course s'arrête avec la journée.
    let now = party.stage().map(std::mem::discriminant);
    if std::mem::replace(&mut *stage, now) != now {
        race.0 = None;
    }
    if !party.on() {
        (race.0, all.now) = (None, f32::MAX);
    }
}

/// De la scène à l'écran, dans les unités de l'interface.
pub struct Lens<'a> {
    cam: &'a Camera,
    pub at: &'a GlobalTransform,
    k: f32,
    pub size: Vec2,
}

impl Lens<'_> {
    pub fn see(&self, p: Vec3) -> Option<Vec2> {
        self.cam.world_to_viewport(self.at, p).ok().map(|v| v / self.k)
    }
}

pub fn lens<'a>(
    cam: &'a Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    ui: &UiScale,
    window: &Query<&Window, With<PrimaryWindow>>,
) -> Option<Lens<'a>> {
    let (cam, at) = cam.single().ok()?;
    let w = window.single().ok()?;
    Some(Lens { cam, at, k: ui.0, size: vec2(w.width(), w.height()) / ui.0 })
}

fn bubbles(
    mut commands: Commands,
    (fonts, shown, ui): (Res<Fonts>, Res<Shown>, Res<UiScale>),
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut all: ResMut<Bubbles>,
    mut tags: Query<(&mut Node, &mut Visibility), With<Tag>>,
) {
    let Some(lens) = lens(&cam, &ui, &window) else { return };
    let now = all.now;
    all.all.retain(|from, b| {
        let gone = now > b.until || matches!(from, From::Body(id) if !shown.0.contains_key(id));
        if gone && let Some(e) = b.entity {
            commands.entity(e).despawn();
        }
        !gone
    });
    for (from, b) in &mut all.all {
        if b.since == now
            && let Some(e) = b.entity.take()
        {
            commands.entity(e).despawn();
        }
        let at = match from {
            From::Body(id) => {
                let tall = folk(*id).map_or(1.62, |w| if w.sheet().looks.child { 1.62 } else { 2.15 });
                shown.0[id] + Vec3::Y * tall
            }
            From::Spot(p) => Vec3::from(p.map(|v| v as f32 / 10.0)),
        };
        let e = *b.entity.get_or_insert_with(|| {
            commands
                .spawn((
                    Tag,
                    Node { position_type: PositionType::Absolute, width: px(380), justify_content: JustifyContent::Center, ..default() },
                    BEHIND,
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            padding: UiRect::axes(px(18), px(9)),
                            border: px(4).all(),
                            border_radius: BorderRadius::all(px(22)),
                            ..default()
                        },
                        BackgroundColor(hex(PAPER)),
                        BorderColor::all(hex(PLUM)),
                    ))
                    .with_children(|p| {
                        // Un mot sans fin se coupe au bord de la bulle.
                        p.spawn(fonts.text(&b.text, 23.0, PLUM)).insert(TextLayout::new(Justify::Left, LineBreak::WordOrCharacter));
                    });
                })
                .id()
        });
        let Ok((mut node, mut seen)) = tags.get_mut(e) else { continue };
        let near = lens.at.translation().distance(at) < 34.0;
        match lens.see(at).filter(|_| near) {
            Some(p) => {
                (node.left, node.bottom) = (px(p.x - 190.0), px(lens.size.y - p.y));
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// Les noms et les bulles passent derrière les fiches et les pages.
pub const BEHIND: GlobalZIndex = GlobalZIndex(-1);

/// Le nom d'un copain, au-dessus de sa tête.
#[derive(Component)]
struct Name(BodyId, String);

fn names(
    mut commands: Commands,
    (fonts, shown, party, all, ui): (Res<Fonts>, Res<Shown>, Res<Party>, Res<Bubbles>, Res<UiScale>),
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut tags: Query<(Entity, &Name, &mut Node, &mut Visibility)>,
) {
    let Some(lens) = lens(&cam, &ui, &window) else { return };
    let friends: Vec<_> = party.state.iter().flat_map(|s| &s.players).filter(|p| p.online && p.id != party.me).collect();
    let mut seen_ids = vec![];
    for (e, name, mut node, mut seen) in &mut tags {
        let id = name.0;
        if !friends.iter().any(|p| p.id as BodyId == id && p.name == name.1) {
            commands.entity(e).despawn();
            continue;
        }
        seen_ids.push(id);
        let at = shown.0.get(&id).map(|p| *p + Vec3::Y * 1.62);
        let spot =
            at.filter(|a| lens.at.translation().distance(*a) < 60.0 && !all.all.contains_key(&From::Body(id))).and_then(|a| lens.see(a));
        match spot {
            Some(p) => {
                (node.left, node.bottom) = (px(p.x - 150.0), px(lens.size.y - p.y));
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for p in friends.iter().filter(|p| !seen_ids.contains(&(p.id as BodyId))) {
        commands
            .spawn((
                Name(p.id as BodyId, p.name.clone()),
                Node { position_type: PositionType::Absolute, width: px(300), justify_content: JustifyContent::Center, ..default() },
                BEHIND,
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn((fonts.big(&p.name, 26.0, 0xffffff), TextShadow { offset: vec2(0.0, 3.0), color: hex(DEEP) }));
            });
    }
}

/// Montre où aller, même quand c'est derrière soi.
fn beacon(
    mut commands: Commands,
    (fonts, party, race, land, menu, ui): (Res<Fonts>, Res<Party>, Res<Racing>, Res<Land>, Res<Menu>, Res<UiScale>),
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut tag: Query<(&mut Node, &mut Visibility, &mut BackgroundColor), With<Beacon>>,
    mut text: Query<&mut Text, With<BeaconText>>,
) {
    let Some(lens) = lens(&cam, &ui, &window) else { return };
    let Ok((mut node, mut seen, mut paint)) = tag.single_mut() else {
        commands
            .spawn((
                Beacon,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(120),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: px(4).all(),
                    border_radius: BorderRadius::all(px(24)),
                    ..default()
                },
                BackgroundColor(hex(GOLD)),
                BorderColor::all(hex(PLUM)),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((fonts.big("", 25.0, PLUM), BeaconText));
            });
        return;
    };
    let flash = party.state.as_ref().and_then(|s| s.flash.as_ref()).filter(|_| !world::beyond::away(lens.at.translation()));
    let goal = race
        .0
        .map(|k| {
            let (x, z) = GATES[k as usize];
            (vec3(x, land.0.ground(x, z) + 3.9, z), GOLD)
        })
        .or_else(|| flash.filter(|f| f.kind != FlashKind::Quiz)?.target.map(|t| (Vec3::from(t) + Vec3::Y * 2.6, RED)));
    let Some((goal, color)) = goal.filter(|_| menu.page == Page::Play) else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    let eye = lens.at.translation();
    // Ni sous le panneau du défi, en haut, ni sous les bulles, en bas.
    let (half, mid) = (lens.size / 2.0 - vec2(110.0, 236.0), lens.size / 2.0);
    let local = lens.at.affine().inverse().transform_point3(goal);
    let spot = lens.see(goal).filter(|_| local.z < -0.5).map(|p| p - mid);
    let p = match spot {
        Some(p) if p.x.abs() < half.x && p.y.abs() < half.y => p,
        _ => {
            // Hors champ : au bord de l'écran, du bon côté.
            let d = vec2(local.x, -local.y).normalize_or(Vec2::Y);
            d * (half.x / d.x.abs().max(1e-3)).min(half.y / d.y.abs().max(1e-3))
        }
    } + mid;
    (node.left, node.top) = (px(p.x - 60.0), px(p.y - 24.0));
    paint.set_if_neq(BackgroundColor(hex(color)));
    seen.set_if_neq(Visibility::Inherited);
    if let Ok(mut t) = text.single_mut() {
        let now = format!("{} m", eye.distance(goal) as u32);
        if t.0 != now {
            t.0 = now;
        }
    }
}
