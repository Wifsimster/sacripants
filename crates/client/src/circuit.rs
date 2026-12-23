//! Le circuit à l'écran : le goudron et ses vibreurs, les feux du départ, et le tableau de bord de qui court.

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use game::{BodyId, FOLK, FlashKind, Item, LAPS, LIGHTS, Lap, PlayerId, Stage};
use world::Island;
use world::track::{GRID, WIDTH};

use crate::hud::{Regions, Slot, dot, paint, panel, pinned, shown, slide};
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::menu::Menu;
use crate::party::{Party, folk};
use crate::rig::CLOTH;
use crate::sound::{Noise, Play};
use crate::ui::{DEEP, Fonts, PAPER, PLUM, RED, column, hex, row};
use crate::wheels::TAR;

/// Lampes du portique : la première s'allume tôt, les autres suivent à pas égaux.
const LAMPS: u8 = 5;
const FIRST: f32 = 0.4;
const BEAT: f32 = 0.7;
/// Le vert reste allumé le temps que tout le monde soit parti.
const GREEN: f32 = 4.0;

#[derive(Component)]
struct Lamp {
    k: u8,
    green: bool,
}

/// Le chrono du tour en cours : quand il a commencé, en pas de l'hôte.
#[derive(Component)]
struct Chrono(u32);

pub struct CircuitPlugin;

impl Plugin for CircuitPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (pave, hang)).add_systems(Update, (blink, board, tick).chain());
    }
}

/// Où en est le départ du Grand Prix : combien de lampes sont rouges, puis `None` une fois le vert donné.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    Red(u8),
    Green,
}

/// Les feux du moment. Rien hors course, ni une fois tout le monde parti.
pub fn start(party: &Party) -> Option<Start> {
    let flash = party.state.as_ref()?.flash.as_ref().filter(|f| f.kind == FlashKind::GrandPrix)?;
    lights(party.since(flash.start))
}

fn lights(t: f32) -> Option<Start> {
    match t {
        _ if t < LIGHTS => Some(Start::Red((((t - FIRST) / BEAT).floor() + 1.0).clamp(0.0, f32::from(LAMPS)) as u8)),
        _ if t < LIGHTS + GREEN => Some(Start::Green),
        _ => None,
    }
}

/// « 24,31 s », ou « 1 min 02,50 s ».
pub fn lap_time(t: f32) -> String {
    let t = t.max(0.0);
    let (min, sec) = ((t / 60.0) as u32, t % 60.0);
    let text = if min > 0 { format!("{min} min {sec:05.2} s") } else { format!("{sec:.2} s") };
    text.replace('.', ",")
}

/// Joueur ou villageois : son prénom, et sa couleur.
pub fn racer(party: &Party, id: BodyId) -> Option<(String, u32)> {
    if id < FOLK {
        let p = party.state.as_ref()?.player(id as PlayerId)?;
        return Some((p.name.clone(), paint(p)));
    }
    let sheet = folk(id)?.sheet();
    Some((sheet.name.split(',').next().unwrap_or("").to_string(), CLOTH[sheet.looks.cloth as usize % CLOTH.len()]))
}

// ------------------------------------------------------------ le goudron

/// Des bandes de couleur posées sur le terrain.
struct Ribbon<'a> {
    island: &'a Island,
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl<'a> Ribbon<'a> {
    fn new(island: &'a Island) -> Self {
        Self { island, pos: vec![], nrm: vec![], col: vec![], idx: vec![] }
    }

    /// Un sommet, à tant de mètres du départ, tant à droite du milieu, et tant au-dessus de la terre.
    fn dot(&mut self, s: f32, side: f32, up: f32, color: u32, shade: f32) -> u32 {
        let at = self.island.track.beside(s, side).at;
        self.pos.push([at.x, self.island.ground(at.x, at.z) + up, at.z]);
        self.nrm.push(self.island.normal(at.x, at.z).to_array());
        let [_, r, g, b] = color.to_be_bytes().map(|v| (f32::from(v) / 255.0 * shade).min(1.0));
        self.col.push([r, g, b, 1.0]);
        self.pos.len() as u32 - 1
    }

    /// Un carreau : de `s.0` à `s.1` le long de la piste, de `side.0` à `side.1` en travers.
    fn tile(&mut self, s: (f32, f32), side: (f32, f32), up: (f32, f32), color: u32) {
        let a = self.dot(s.0, side.0, up.0, color, 1.0);
        let b = self.dot(s.1, side.0, up.0, color, 1.0);
        let c = self.dot(s.0, side.1, up.1, color, 1.0);
        let d = self.dot(s.1, side.1, up.1, color, 1.0);
        self.idx.extend([a, c, b, b, c, d]);
    }

    fn mesh(self) -> (Mesh, Aabb) {
        let of = |k: fn(Vec3, Vec3) -> Vec3, from: Vec3| self.pos.iter().map(|p| Vec3::from(*p)).fold(from, k);
        let bounds = Aabb::from_min_max(of(Vec3::min, Vec3::INFINITY), of(Vec3::max, Vec3::NEG_INFINITY));
        let flat = vec![[0.0_f32; 2]; self.pos.len()];
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, flat.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, flat)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_indices(Indices::U32(self.idx));
        (mesh, bounds)
    }
}

/// Le bord du goudron ; au-delà, le vibreur ou la ligne blanche.
const EDGE: f32 = WIDTH / 2.0 - 0.2;
const ASPHALT: u32 = 0x68646f;
const LANES: usize = 12;

/// La piste tourne-t-elle franchement par ici ? Là, on pose des vibreurs.
fn bends(island: &Island, s: f32) -> bool {
    let (a, b) = (island.track.at(s - 3.0).1, island.track.at(s + 3.0).1);
    a.angle_to(b).abs() > 0.16
}

fn slab(island: &Island, from: usize, to: usize, step: f32) -> (Mesh, Aabb) {
    let mut r = Ribbon::new(island);
    // Le goudron, lustré là où passent les roues.
    for k in from..=to {
        let s = k as f32 * step;
        for i in 0..=LANES {
            let side = (i as f32 / LANES as f32 * 2.0 - 1.0) * EDGE;
            let worn = [-0.75_f32, 0.75].map(|w| (1.0 - ((side - w).abs() / 0.5)).max(0.0)).iter().sum::<f32>();
            r.dot(s, side, TAR, ASPHALT, 1.0 - 0.13 * worn - 0.06 * (s * 0.37).sin().abs());
            if k > from && i > 0 {
                let row = LANES as u32 + 1;
                let v = ((k - from) * (LANES + 1) + i) as u32;
                // Du bord gauche au droit, puis d'un rang au suivant : la face regarde le ciel.
                r.idx.extend([v - 1 - row, v - row, v - 1, v - 1, v - row, v]);
            }
        }
    }
    for k in from..to {
        let s = (k as f32 * step, (k + 1) as f32 * step);
        for way in [1.0, -1.0] {
            let across = |a: f32, b: f32| if way > 0.0 { (a, b) } else { (-b, -a) };
            if bends(island, s.0) {
                let color = if (k / 2).is_multiple_of(2) { 0xe2412e } else { 0xfff1d6 };
                let up = |a: f32, b: f32| if way > 0.0 { (a, b) } else { (b, a) };
                r.tile(s, across(EDGE - 0.12, EDGE + 0.14), up(TAR + 0.012, TAR + 0.07), color);
                r.tile(s, across(EDGE + 0.14, EDGE + 0.42), up(TAR + 0.07, 0.0), color);
            } else {
                r.tile(s, across(EDGE - 0.06, EDGE + 0.12), (TAR + 0.012, TAR + 0.012), 0xfff1d6);
            }
        }
    }
    r.mesh()
}

/// La ligne à damier, et une place marquée par bolide.
fn marks(island: &Island) -> (Mesh, Aabb) {
    let mut r = Ribbon::new(island);
    let (n, up) = (12, TAR + 0.014);
    for j in 0..3 {
        for i in 0..n {
            let (s, w) = (j as f32 * 0.5 - 0.75, 2.0 * (EDGE - 0.1) / n as f32);
            let side = i as f32 * w - EDGE + 0.1;
            r.tile((s, s + 0.5), (side, side + w), (up, up), if (i + j) % 2 == 0 { 0x35323c } else { 0xfffaf0 });
        }
    }
    let track = &island.track;
    for k in 0..GRID {
        let (s, side) = track.find(track.grid(k).at.xz());
        let nose = s + 1.12;
        r.tile((nose, nose + 0.12), (side - 0.75, side + 0.75), (up, up), 0xfffaf0);
        for edge in [side - 0.75, side + 0.65] {
            r.tile((nose - 0.6, nose), (edge, edge + 0.1), (up, up), 0xfffaf0);
        }
    }
    r.mesh()
}

fn pave(mut commands: Commands, land: Res<Land>, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    let island = &land.0;
    let n = island.track.line.len();
    let step = island.track.length / n as f32;
    let mut lay = |(mesh, bounds): (Mesh, Aabb), see: f32| {
        let look = (Mesh3d(meshes.add(mesh)), MeshMaterial3d(paints.thing.clone()), bounds);
        commands.spawn((look, NotShadowCaster, VisibilityRange::abrupt(0.0, see)));
    };
    const SLABS: usize = 8;
    for k in 0..SLABS {
        lay(slab(island, k * n / SLABS, (k + 1) * n / SLABS, step), 420.0);
    }
    lay(marks(island), 140.0);
}

// ------------------------------------------------------------ les feux

fn hang(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    let line = land.0.track.beside(0.0, 0.0);
    let turn = Quat::from_rotation_y(line.yaw);
    for green in [false, true] {
        for k in 0..LAMPS {
            // De gauche à droite pour ceux qui attendent.
            let at = line.at + turn * vec3(1.28 - f32::from(k) * 0.64, 4.05, 0.0);
            let model = if green { "gantryGreen" } else { "gantryRed" };
            let place = Transform::from_translation(at).with_rotation(turn);
            let see = VisibilityRange::abrupt(0.0, 200.0);
            commands.spawn((piece(&library, &paints, model, WHITE, WHITE), place, Lamp { k, green }, see, Visibility::Hidden));
        }
    }
}

fn blink(
    (party, hero, specks): (Res<Party>, Res<crate::stroll::Hero>, Option<ResMut<Specks>>),
    mut play: MessageWriter<Play>,
    mut all: Query<(&Lamp, &Transform, &mut Visibility)>,
    mut was: Local<Option<Start>>,
) {
    let now = start(&party);
    let Some(mut specks) = specks else { return };
    for (lamp, at, mut seen) in &mut all {
        let on = match now {
            Some(Start::Red(n)) => !lamp.green && lamp.k < n,
            Some(Start::Green) => lamp.green,
            None => false,
        };
        seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if on {
            let mut halo = Speck::new(Sort::Halo, at.translation, 1.1, 1.0, if lamp.green { 0x4cff6a } else { 0xff3b2a });
            halo.alpha = 0.3;
            specks.hold(halo, 0.0);
        }
    }
    let old = std::mem::replace(&mut *was, now);
    // On entend les feux de la ligne de départ, pas de l'autre bout de l'île.
    let far = hero.walker.at.distance(all.iter().next().map_or(Vec3::ZERO, |l| l.1.translation));
    if old != now && far < 60.0 {
        match now {
            Some(Start::Red(n)) if n > 0 => _ = play.write(Play::new(Noise::Countdown).speed(0.75)),
            Some(Start::Green) => _ = play.write(Play::new(Noise::Countdown).speed(1.5).loud(1.2)),
            _ => {}
        }
    }
}

/// Les mêmes feux, en grand, pour qui ne voit pas le portique.
pub fn lamps(p: &mut ChildSpawnerCommands, f: &Fonts, start: Start) {
    p.spawn(Node { align_items: AlignItems::Center, ..row(16.0) }).with_children(|p| {
        for k in 0..LAMPS {
            let color = match start {
                Start::Red(n) if k < n => 0xff6a5a,
                Start::Red(_) => DEEP,
                Start::Green => 0x5cff7a,
            };
            dot(p, color, 46.0);
        }
        if start == Start::Green {
            p.spawn(f.big("PARTEZ !", 46.0, 0xffffff));
        }
    });
}

// ------------------------------------------------------------ le tableau de bord

/// Ce qu'affiche le tableau de bord.
#[derive(Default, PartialEq, Debug)]
struct Dash {
    /// Place, et sur combien.
    place: Option<(usize, usize)>,
    order: Vec<BodyId>,
    lap: Option<Lap>,
    /// Le meilleur tour du jour.
    best: Option<(PlayerId, f32)>,
}

fn dash(party: &Party) -> Option<Dash> {
    let (state, me) = (party.state.as_ref()?, party.me()?);
    let race = state.flash.as_ref().filter(|f| f.kind == FlashKind::GrandPrix);
    let drives = me.ride.and_then(|r| state.prop(r)).is_some_and(|p| p.item == Item::Kart);
    let order = race.map_or(vec![], |f| f.order.clone());
    let place = order.iter().position(|b| *b == me.id as BodyId).map(|k| (k + 1, order.len()));
    (drives || place.is_some()).then_some(Dash { place, order, lap: me.lap, best: state.lap })
}

fn board(mut commands: Commands, (party, menu, fonts): (Res<Party>, Res<Menu>, Res<Fonts>), mut regions: ResMut<Regions>) {
    let on = shown(&menu, &party) && !matches!(party.stage(), Some(Stage::Ceremony(_)));
    let want = dash(&party).filter(|_| on);
    let f = &*fonts;
    regions.keep(&mut commands, Slot::Race, want.as_ref().map(|d| format!("{d:?}")), |commands, fresh| {
        let Some(d) = want.as_ref() else { return commands.spawn_empty().id() };
        let done = d.lap.map_or(0, |l| l.done);
        let node = Node { right: px(34), bottom: px(118), padding: UiRect::axes(px(20), px(14)), min_width: px(270), ..column(8.0) };
        commands
            .spawn((panel(pinned(node), PAPER, 26.0), slide(fresh, vec2(420.0, 0.0), 1.0)))
            .with_children(|p| {
                if let Some((k, n)) = d.place {
                    p.spawn(Node { align_items: AlignItems::Center, ..row(16.0) }).with_children(|p| {
                        p.spawn(f.big(&if k == 1 { "1er".into() } else { format!("{k}e") }, 74.0, RED));
                        p.spawn(column(0.0)).with_children(|p| {
                            p.spawn(f.text(&format!("sur {n}"), 24.0, PLUM));
                            let lap = if done >= LAPS { "Arrivée !".into() } else { format!("Tour {} sur {LAPS}", done + 1) };
                            p.spawn(f.label(&lap, 28.0, PLUM));
                        });
                    });
                }
                if let Some(l) = d.lap.filter(|l| d.place.is_none() || l.done < LAPS) {
                    p.spawn((f.big("", 40.0, PLUM), Chrono(l.since)));
                } else if d.place.is_none() {
                    p.spawn(f.label("Passe la ligne à damier", 24.0, PLUM));
                    p.spawn(f.text("pour lancer le chrono.", 22.0, PLUM));
                }
                if d.place.is_none()
                    && let Some((who, time)) = d.best
                {
                    p.spawn(f.text(&format!("Record : {}, {}", party.name(who), lap_time(time)), 21.0, 0x7a5c80));
                }
                for (k, id) in d.order.iter().enumerate() {
                    let Some((name, color)) = racer(&party, *id) else { continue };
                    let mine = *id == party.me as BodyId;
                    let line = Node { padding: UiRect::axes(px(10), px(1)), border_radius: BorderRadius::all(px(10)), ..row(10.0) };
                    p.spawn((line, BackgroundColor(if mine { hex(0xffdf8a) } else { Color::NONE }))).with_children(|p| {
                        p.spawn(Node { width: px(22), ..default() })
                            .with_children(|p| _ = p.spawn(f.big(&(k + 1).to_string(), 21.0, PLUM)));
                        dot(p, color, 18.0);
                        p.spawn(f.label(&name, 22.0, PLUM));
                    });
                }
            })
            .id()
    });
}

fn tick(party: Res<Party>, mut all: Query<(&Chrono, &mut Text)>) {
    for (c, mut text) in &mut all {
        let now = lap_time(party.since(c.0));
        if text.0 != now {
            text.0 = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lamps_light_one_by_one_then_turn_green() {
        assert_eq!(lights(0.0), Some(Start::Red(0)));
        assert_eq!(lights(FIRST + 0.01), Some(Start::Red(1)));
        assert_eq!(lights(LIGHTS - 0.05), Some(Start::Red(LAMPS)), "la dernière s'allume avant le vert");
        assert_eq!(lights(LIGHTS), Some(Start::Green));
        assert_eq!(lights(LIGHTS + GREEN), None);
    }

    #[test]
    fn a_time_reads_like_on_the_board() {
        assert_eq!(lap_time(24.312), "24,31 s");
        assert_eq!(lap_time(62.5), "1 min 02,50 s");
    }

    #[test]
    fn the_tar_lies_flat_and_faces_the_sky() {
        let island = Island::new();
        let n = island.track.line.len();
        let step = island.track.length / n as f32;
        for part in [slab(&island, 0, n / 2, step).0, slab(&island, n / 2, n, step).0, marks(&island).0] {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = part.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            let Some(Indices::U32(idx)) = part.indices() else { panic!() };
            let p = |k: u32| Vec3::from(pos[k as usize]);
            for t in idx.chunks_exact(3) {
                let up = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                assert!(up.y > 0.0, "un carreau à l'envers en {}", p(t[0]));
                // Ni enfoui, ni en l'air.
                let mid = (p(t[0]) + p(t[1]) + p(t[2])) / 3.0;
                let off = mid.y - island.ground(mid.x, mid.z);
                assert!((-0.01..0.14).contains(&off), "{off} en {mid}");
            }
        }
    }
}
