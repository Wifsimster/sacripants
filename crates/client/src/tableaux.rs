//! Des scènes jouées par les vrais personnages, dans la vraie île : l'image du titre, et les photos de présentation.
//! `sacripants --teaser` les photographie toutes ; `--teaser neige` n'en prend qu'une.

use std::f32::consts::PI;

use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use world::{Island, Spot};

use crate::beasts::{self, Deed};
use crate::eye::Eye;
use crate::face::{Face, Mood};
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints};
use crate::menu::Page;
use crate::rig::{Figure, Looks, Stance, Wears};
use crate::stroll::Hero;

/// Un personnage figé en pleine action.
#[derive(Clone)]
struct Actor {
    looks: Looks,
    at: Vec3,
    yaw: f32,
    tilt: Quat,
    stance: Stance,
    pace: f32,
    stride: f32,
    gaze: Vec2,
    hat: Option<&'static str>,
    hold: Option<&'static str>,
    talking: bool,
    scarf: bool,
    cape: bool,
    you: bool,
    round: Option<(f32, f32)>,
    /// Son air, quand la pose ne le dit pas.
    mood: Option<Mood>,
}

struct Prop {
    model: &'static str,
    at: Transform,
    a: u32,
    /// Une bête, prise sur le fait : ce qu'elle fait, et à quelle allure.
    act: Option<(Deed, f32)>,
}

impl Prop {
    fn does(self, deed: Deed) -> Self {
        Self { act: Some((deed, 0.0)), ..self }
    }
    fn runs(self, pace: f32) -> Self {
        Self { act: Some((Deed::Go, pace)), ..self }
    }
}

/// Ce qui vole dans l'image, à refaire sans cesse.
#[derive(Clone, Copy)]
enum Air {
    /// Poussière soulevée par quelqu'un qui court dans cette direction.
    Dust(Vec3, Vec2),
    /// Il neige autour de l'œil.
    Snowfall,
    /// Une traînée de poudre derrière une boule de neige.
    Trail(Vec3, Vec3),
    /// Une boule qui éclate.
    Burst(Vec3),
    /// Le voile de l'anneau rayonne, dans cette direction.
    Glow(Vec3, Vec3),
    Feathers(Vec3),
    /// Le rayon d'une soucoupe, sur cette hauteur.
    Beam(Vec3, f32),
    /// Le sillage d'un coup de canon.
    Smoke(Vec3, Vec3),
    /// Des filets d'air le long d'un vol.
    Wind(Vec3, Vec3),
}

pub struct Tableau {
    name: &'static str,
    phase: f32,
    from: Vec3,
    to: Vec3,
    fov: f32,
    actors: Vec<Actor>,
    props: Vec<Prop>,
    air: Vec<Air>,
    /// L'anneau de la plage est ouvert, et il éclaire.
    ring: bool,
}

impl Actor {
    fn new(looks: Looks, at: Vec3, yaw: f32) -> Self {
        Self {
            looks,
            at,
            yaw,
            tilt: Quat::IDENTITY,
            stance: Stance::Stand,
            pace: 0.0,
            stride: 0.0,
            gaze: Vec2::ZERO,
            hat: None,
            hold: None,
            talking: false,
            scarf: false,
            cape: false,
            you: false,
            round: None,
            mood: None,
        }
    }
    fn run(mut self, stride: f32) -> Self {
        (self.stance, self.pace, self.stride) = (Stance::Walk, 1.15, stride);
        self
    }
    fn does(mut self, stance: Stance) -> Self {
        self.stance = stance;
        self
    }
    fn hat(mut self, hat: &'static str) -> Self {
        self.hat = Some(hat);
        self
    }
    fn hold(mut self, hold: &'static str) -> Self {
        self.hold = Some(hold);
        self
    }
    fn looks_at(mut self, x: f32, y: f32) -> Self {
        self.gaze = vec2(x, y);
        self
    }
    fn tilt(mut self, tilt: Quat) -> Self {
        self.tilt = tilt;
        self
    }
    fn shouts(mut self) -> Self {
        (self.talking, self.mood) = (true, Some(Mood::Angry));
        self
    }
    fn feels(mut self, mood: Mood) -> Self {
        self.mood = Some(mood);
        self
    }
    fn scarf(mut self) -> Self {
        self.scarf = true;
        self
    }
    fn cape(mut self) -> Self {
        self.cape = true;
        self
    }
}

/// La petite bande, la même d'une image à l'autre.
fn kid(k: usize) -> Looks {
    let (skin, hair, hair_color, cloth, torso) = [(0, 3, 0, 0, 0), (4, 0, 1, 1, 0), (1, 5, 3, 2, 2), (3, 7, 7, 4, 0), (2, 1, 4, 3, 1)][k];
    Looks { skin, hair, hair_color, cloth, torso, ..default() }
}

fn adult(skin: u8, hair: u8, hair_color: u8, cloth: u8, torso: u8, beard: bool) -> Looks {
    Looks { skin, hair, hair_color, cloth, torso, beard, child: false, suit: None, hat: None }
}

fn prop(model: &'static str, at: Vec3, turn: Quat, scale: f32) -> Prop {
    Prop { model, at: Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(scale)), a: WHITE, act: None }
}

fn yaw(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

/// Vol de tarte : tout le village aux trousses.
fn heist(island: &Island) -> Tableau {
    let on = |x: f32, z: f32| vec3(x, island.ground(x, z), z);
    let g = on(0.0, 13.0).y;
    let actors = vec![
        Actor::new(kid(0), on(0.45, 13.5), 0.05).run(1.25).feels(Mood::Joy).hold("pie").looks_at(0.12, 0.0),
        Actor::new(kid(1), on(-2.0, 12.9) + Vec3::Y * 0.12, 0.25).does(Stance::Air).feels(Mood::Laugh),
        Actor::new(kid(2), on(2.7, 12.5), -0.2).run(2.0).feels(Mood::Sly).hat("underpants").hold("trophy"),
        Actor::new(adult(0, 2, 6, 6, 1, false), on(1.85, 10.2), -0.05).does(Stance::Throw).feels(Mood::Angry).hold("hammer"),
        Actor::new(adult(1, 0, 0, 8, 0, true), on(-0.75, 10.9), 0.05).run(1.0).hat("kepi").shouts(),
        Actor::new(adult(0, 4, 5, 9, 1, true), on(-4.4, 9.6), 0.45).hat("topHat").does(Stance::Cheer),
        Actor::new(adult(3, 1, 1, 5, 2, false), on(4.5, 8.0), -0.3).does(Stance::Laugh),
    ];
    let props = vec![
        prop("chicken0", on(-0.6, 13.6) + Vec3::Y * 1.75, yaw(1.0) * Quat::from_rotation_x(-0.5), 2.7).does(Deed::Fly),
        prop("chicken1", on(1.65, 14.2), yaw(-0.5), 2.7).runs(3.0),
        prop(
            "sheep",
            on(-2.0, 12.9) + Vec3::Y * 1.4 + yaw(0.25) * vec3(0.0, 0.0, 0.18),
            yaw(0.25 + PI / 2.0) * Quat::from_rotation_z(0.12),
            2.7,
        )
        .does(Deed::Held),
        prop("goose", on(3.6, 10.9), yaw(-0.25), 1.0).runs(5.0),
    ];
    let mut air: Vec<Air> = actors.iter().take(5).map(|a| Air::Dust(a.at, vec2(a.yaw.sin(), a.yaw.cos()))).collect();
    air.push(Air::Feathers(props[0].at.translation));
    Tableau {
        name: "fuite",
        phase: 0.585,
        from: vec3(0.8, g + 0.48, 17.0),
        to: vec3(0.3, g + 1.42, 11.0),
        fov: 47.0,
        actors,
        props,
        air,
        ring: false,
    }
}

/// Bataille de boules de neige au col.
fn snow_fight(island: &Island) -> Tableau {
    let on = |x: f32, z: f32| vec3(x, island.ground(x, z), z);
    let g = on(-114.0, -98.0).y;
    let actors = vec![
        Actor::new(kid(0), on(-116.0, -95.2), 1.0).does(Stance::Throw).hold("snowball").scarf().looks_at(-0.5, 0.0),
        Actor::new(kid(4), on(-117.9, -96.9), 1.2).does(Stance::Throw).hold("snowball").hat("bucket").looks_at(-0.4, 0.0),
        Actor::new(kid(1), on(-111.9, -95.4), -0.75).does(Stance::Fall).scarf().tilt(Quat::from_rotation_x(-0.5)),
        Actor::new(kid(3), on(-110.2, -97.2), -0.95).does(Stance::Punch).scarf(),
        Actor::new(kid(2), on(-113.9, -98.3), 0.1).does(Stance::Cheer).hat("hat:hood"),
    ];
    let ball = |x: f32, y: f32, z: f32, r: f32| prop("snowball", vec3(x, g + y, z), Quat::IDENTITY, r);
    let props = vec![
        ball(-114.1, 1.75, -94.6, 0.17),
        ball(-113.0, 2.6, -96.2, 0.17),
        ball(-114.2, 0.95, -93.0, 0.19),
        ball(-113.9, 2.45, -98.3, 0.72),
        prop("snowWall", on(-118.0, -94.0), yaw(1.05), 0.8),
        prop("snowWall", on(-109.4, -95.0), yaw(-0.85), 0.8),
        prop("snowball", on(-110.6, -93.7) + Vec3::Y * 0.12, Quat::IDENTITY, 0.17),
        prop("snowball", on(-110.95, -93.5) + Vec3::Y * 0.12, Quat::IDENTITY, 0.17),
        prop("snowball", on(-110.75, -93.6) + Vec3::Y * 0.36, Quat::IDENTITY, 0.17),
        prop("snowman", on(-107.6, -99.5), yaw(-0.5), 1.0),
    ];
    let air = vec![
        Air::Snowfall,
        Air::Trail(props[0].at.translation, vec3(-1.0, 0.1, -0.2)),
        Air::Trail(props[1].at.translation, vec3(1.0, 0.1, -0.2)),
        Air::Trail(props[2].at.translation, vec3(1.0, 0.25, -0.35)),
        Air::Burst(vec3(-112.3, g + 1.35, -95.0)),
        Air::Dust(on(-111.9, -95.4), vec2(-0.8, 0.5)),
    ];
    Tableau {
        name: "neige",
        phase: 0.5,
        from: vec3(-113.6, g + 0.62, -90.3),
        to: vec3(-113.8, g + 1.85, -97.0),
        fov: 50.0,
        actors,
        props,
        air,
        ring: false,
    }
}

/// L'anneau s'ouvre au crépuscule.
fn ring(island: &Island) -> Tableau {
    let gate = island.spot("anneauA");
    let on = |x: f32, z: f32| {
        let p = gate.local(x, 0.0, z);
        vec3(p.x, island.ground(p.x, p.z), p.z)
    };
    let y0 = gate.yaw;
    let middle = gate.at + Vec3::Y * 2.15;
    let mut props = vec![prop("ringPool", middle, yaw(y0), 1.0), prop("ringTrack", middle, yaw(y0) * Quat::from_rotation_z(0.35), 1.0)];
    props.extend((0..9).map(|k| prop("ringJaw", middle, yaw(y0) * Quat::from_rotation_z(k as f32 * PI * 2.0 / 9.0), 1.0)));
    // Sept chevrons allumés sur neuf : les deux du bas restent éteints.
    for k in [0, 1, 2, 3, 6, 7, 8] {
        props.push(prop("ringLight", middle, yaw(y0) * Quat::from_rotation_z(k as f32 * PI * 2.0 / 9.0), 1.0));
    }
    let flying = gate.local(-0.55, 0.0, 1.5) + Vec3::Y * 2.5;
    props.push(prop("sheep", flying, yaw(y0 + 2.7) * Quat::from_rotation_x(-0.5) * Quat::from_rotation_z(0.4), 2.7).does(Deed::Fly));
    let actors = vec![
        Actor::new(kid(0), on(0.95, 2.9), y0 + PI + 0.25).does(Stance::Cheer).looks_at(0.0, -0.1),
        Actor::new(kid(1), on(-1.75, 3.1), y0 + PI - 0.5).does(Stance::Punch),
        Actor::new(kid(3), on(5.05, 2.9), y0 - 1.14).does(Stance::Punch),
        Actor::new(kid(2), on(2.45, 3.6), y0 + 2.2).hold("chicken1").looks_at(-0.3, 0.0),
    ];
    let air = vec![Air::Glow(middle, yaw(y0) * Vec3::Z)];
    let eye = on(-2.6, 9.0);
    Tableau {
        name: "anneau",
        phase: 0.7,
        from: vec3(eye.x, gate.at.y + 0.85, eye.z),
        to: gate.local(1.15, 0.0, 0.0) + Vec3::Y * 2.05,
        fov: 48.0,
        actors,
        props,
        air,
        ring: true,
    }
}

/// Planer accroché à une poule, l'île entière sous les pieds.
fn flight(_: &Island) -> Tableau {
    let at = vec3(24.0, 32.0, 38.0);
    let look = vec3(-0.6, -0.3, -0.8).normalize();
    let right = vec3(0.8, 0.0, -0.6);
    let hen = |p: Vec3, a: f32, m: &'static str| {
        prop(m, p + Vec3::Y * 1.02 + yaw(a) * vec3(0.0, 0.0, 0.32), yaw(a) * Quat::from_rotation_x(-0.15), 3.4).does(Deed::Glide)
    };
    let friend = at + look * 5.5 + right * 4.9 + Vec3::Y * 1.75;
    let shot = at + look * 8.0 - right * 5.6 + Vec3::Y * 0.9;
    let actors = vec![
        Actor::new(kid(1), at, 0.95)
            .does(Stance::Glide)
            .tilt(Quat::from_rotation_x(0.3) * Quat::from_rotation_z(-0.1))
            .cape()
            .looks_at(-0.15, 0.1),
        Actor::new(kid(0), friend, 0.6).does(Stance::Glide).tilt(Quat::from_rotation_x(0.3)),
        Actor::new(kid(4), shot, 1.3).does(Stance::Fall).tilt(Quat::from_rotation_x(1.0)),
    ];
    let mut props = vec![hen(at, 0.95, "chicken0"), hen(friend, 0.6, "chicken2")];
    props.push(prop("balloon", vec3(-32.0, 33.0, -22.0), yaw(0.5), 1.0));
    let air = vec![
        Air::Feathers(at + Vec3::Y * 1.3),
        Air::Feathers(friend + Vec3::Y * 1.3),
        Air::Wind(at, vec3(0.8, 0.0, 0.6)),
        Air::Smoke(shot, vec3(-1.0, -0.55, -0.3)),
    ];
    Tableau {
        name: "vol",
        phase: 0.24,
        from: at - look * 4.3 + right * 1.15 + Vec3::Y * 0.7,
        to: at + look * 4.0 + right * 1.15 + Vec3::Y * 0.35,
        fov: 55.0,
        actors,
        props,
        air,
        ring: false,
    }
}

/// Le repère de la place vue vers la montagne : x à droite de l'image, z vers l'œil.
pub const HOME: Spot = Spot { at: vec3(-6.8, 0.0, -3.4), yaw: 0.806 };
/// L'heure à laquelle le titre s'ouvre.
pub const MORNING: f32 = 0.05;

/// L'écran titre : la bande attend devant la fontaine, et prépare quelque chose.
pub fn title(island: &Island, you: Looks) -> Tableau {
    let on = |x: f32, z: f32| {
        let p = HOME.local(x, 0.0, z);
        vec3(p.x, island.ground(p.x, p.z), p.z)
    };
    let turn = |a: f32| yaw(HOME.yaw + a);
    let who = |looks: Looks, x: f32, z: f32, a: f32| Actor::new(looks, on(x, z), HOME.yaw + a);
    let mut me = who(you, 1.5, 14.0, -0.12);
    me.you = true;
    let mut guard = Actor::new(adult(1, 0, 0, 8, 0, true), on(2.27, 7.2), 0.0).hat("kepi");
    guard.round = Some((4.6, 1.25));
    let actors = vec![
        me,
        who(kid(1), -0.8, 11.3, 0.35).does(Stance::Dance),
        who(kid(2), 0.35, 12.6, 0.35).does(Stance::Laugh).hat("chicken1"),
        who(kid(3), 3.05, 14.2, -0.5).does(Stance::Sit).hold("pie"),
        who(kid(4), 2.75, 12.6, -0.35).does(Stance::Dance).hat("bucket"),
        guard,
        who(adult(0, 4, 5, 9, 1, true), -2.6, 5.5, 0.9).hat("topHat").does(Stance::Point),
        who(adult(0, 2, 6, 6, 1, false), -1.6, 6.3, -2.2).shouts(),
    ];
    let props = vec![
        prop("boombox", on(-1.35, 12.2), turn(0.35), 0.6),
        prop("chicken0", on(0.55, 15.1) + Vec3::Y * 0.02, turn(0.9), 2.7),
        prop("chicken2", on(-0.15, 14.4) + Vec3::Y * 0.02, turn(-0.6), 2.5),
        prop("cat", on(1.8, 14.9), turn(-0.2), 0.9),
        prop("minitel", on(-2.6, 11.2) + Vec3::Y * 0.92, turn(0.15), 0.85),
        prop("crate", on(-2.6, 11.2) + Vec3::Y * 0.45, turn(0.1), 0.95),
    ];
    let (from, to, fov) = seat(island, Page::Title);
    Tableau { name: "titre", phase: MORNING, from, to, fov, actors, props, air: vec![], ring: false }
}

/// D'où l'on regarde chaque page du menu.
pub fn seat(island: &Island, page: Page) -> (Vec3, Vec3, f32) {
    let g = island.ground(4.0, 7.0);
    let up = |x: f32, y: f32, z: f32| HOME.local(x, 0.0, z).with_y(g + y);
    match page {
        Page::Me => (up(1.0, 1.05, 17.6), up(0.72, 0.85, 14.0), 38.0),
        Page::Join => (up(-3.55, 1.45, 14.2), up(-3.35, 1.2, 11.2), 44.0),
        Page::Book => (up(-0.5, 2.6, 16.5), up(-0.9, 5.0, 4.0), 50.0),
        Page::Settings | Page::Keys | Page::Voices => (up(-3.0, 3.0, 17.0), up(3.0, 2.6, 0.0), 50.0),
        _ => (up(-0.35, 1.2, 18.6), up(0.62, 1.8, 9.0), 45.0),
    }
}

/// La jaquette : toute la bande devant la montagne, et de la place en haut pour le titre.
fn poster(island: &Island) -> Tableau {
    let base = HOME;
    let on = |x: f32, z: f32| {
        let p = base.local(x, 0.0, z);
        vec3(p.x, island.ground(p.x, p.z), p.z)
    };
    let g = on(0.0, 14.0).y;
    let up = |x: f32, y: f32, z: f32| on(x, z).with_y(g + y);
    let turn = |a: f32| yaw(base.yaw + a);
    let who = |looks: Looks, at: Vec3, a: f32| Actor::new(looks, at, base.yaw + a);
    let glider = up(1.9, 2.62, 11.6);
    let saucer = up(-3.3, 9.0, 2.0);
    let actors = vec![
        who(kid(0), up(0.05, 0.12, 14.3), 0.05).run(1.25).feels(Mood::Joy).hold("pie").looks_at(0.05, 0.0),
        who(kid(1), up(-1.24, 0.14, 13.0), 0.3).does(Stance::Air).feels(Mood::Laugh),
        who(kid(2), on(1.28, 13.0), -0.25).run(2.0).feels(Mood::Sly).hold("trophy").hat("crown"),
        who(kid(3), glider, -0.3).does(Stance::Glide).cape().tilt(Quat::from_rotation_x(0.25) * Quat::from_rotation_z(0.12)),
        who(adult(0, 2, 6, 6, 1, false), on(1.1, 11.2), -0.05).does(Stance::Throw).feels(Mood::Angry).hold("hammer"),
        who(adult(1, 0, 0, 8, 0, true), on(-0.6, 11.7), 0.05).run(1.0).hat("kepi").shouts(),
        who(adult(0, 4, 5, 9, 1, true), on(-2.25, 10.0), 0.3).hat("topHat").does(Stance::Cheer),
        who(adult(3, 1, 1, 5, 2, false), on(2.7, 9.8), -0.3).does(Stance::Cheer),
    ];
    let props = vec![
        prop("sheep", up(-1.24, 1.42, 13.0) + turn(0.3) * vec3(0.0, 0.0, 0.18), turn(0.3 + PI / 2.0) * Quat::from_rotation_z(0.12), 2.7)
            .does(Deed::Held),
        prop("chicken0", glider + Vec3::Y * 1.02 + turn(-0.3) * vec3(0.0, 0.0, 0.32), turn(-0.3) * Quat::from_rotation_x(-0.15), 3.4)
            .does(Deed::Glide),
        prop("chicken1", up(0.9, 0.0, 14.9), turn(-0.5), 2.4).runs(3.0),
        prop("chicken2", up(-0.78, 0.3, 14.8), turn(0.6) * Quat::from_rotation_x(-0.35), 2.2).does(Deed::Fly),
        prop("ufo", saucer, Quat::from_rotation_z(0.16) * Quat::from_rotation_x(0.12), 0.6),
        prop("sheep", saucer - vec3(0.0, 2.5, 0.0), turn(0.0) * Quat::from_rotation_z(0.6), 2.7).does(Deed::Fly),
    ];
    let mut air: Vec<Air> =
        [0, 1, 2, 4, 5].iter().map(|k| Air::Dust(actors[*k].at.with_y(g), vec2(actors[*k].yaw.sin(), actors[*k].yaw.cos()))).collect();
    air.extend([Air::Feathers(glider + Vec3::Y * 1.3), Air::Beam(saucer, 4.0)]);
    Tableau { name: "affiche", phase: 0.04, from: up(0.12, 0.5, 17.9), to: up(0.0, 2.75, 11.0), fov: 58.0, actors, props, air, ring: false }
}

pub fn all(island: &Island) -> Vec<Tableau> {
    vec![heist(island), snow_fight(island), ring(island), flight(island), poster(island)]
}

fn seed(k: usize) -> f32 {
    0.13 + k as f32 * 0.17
}

/// Tout ce qui appartient à la scène en cours.
#[derive(Component)]
pub struct Staged;

/// Le double du joueur, sur l'écran titre.
#[derive(Component)]
pub struct You;

/// Fait sa ronde autour d'un point.
#[derive(Component)]
struct Round {
    at: Vec3,
    r: f32,
    speed: f32,
}

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, idle);
    }
}

/// Donne un peu de vie à ceux qui attendent.
fn idle(time: Res<Time>, land: Res<Land>, mut walkers: Query<(&Round, &mut Transform, &mut Figure)>) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    for (r, mut at, mut f) in &mut walkers {
        let a = t * r.speed / r.r;
        let (x, z) = (r.at.x + a.sin() * r.r, r.at.z + a.cos() * r.r);
        at.translation = vec3(x, land.0.ground(x, z), z);
        at.rotation = yaw(a + PI / 2.0);
        f.walk(r.speed, dt);
    }
}

pub fn stage(commands: &mut Commands, library: &Library, paints: &Paints, t: &Tableau) {
    for (k, a) in t.actors.iter().enumerate() {
        let mut f = Figure::new(a.looks.child, seed(k));
        (f.stance, f.pace, f.stride, f.gaze) = (a.stance, a.pace, a.stride, a.gaze);
        (f.hat, f.hold, f.talking, f.scarf, f.cape) = (a.hat, a.hold, a.talking, a.scarf, a.cape);
        f.pack = a.looks.child;
        let at = Transform::from_translation(a.at).with_rotation(yaw(a.yaw) * a.tilt);
        let mut e = commands.spawn((Staged, Wears(a.looks), f, at, Visibility::default()));
        if let Some(mood) = a.mood {
            e.insert(Face::plays(mood));
        }
        if a.you {
            e.insert(You);
        }
        if let Some((r, speed)) = a.round {
            e.insert(Round { at: a.at, r, speed });
        }
    }
    for (k, p) in t.props.iter().enumerate() {
        let mut e = commands.spawn((Staged, p.at, Visibility::default()));
        if !beasts::play(&mut e, library, paints, p.model, p.act, k as u16 + 1) {
            e.insert(piece(library, paints, p.model, p.a, WHITE));
        }
    }
}

/// Entretient ce qui vole.
fn blow(specks: &mut Specks, t: &Tableau, dt: f32) {
    let often = |specks: &mut Specks, rate: f32| specks.dice.next() < rate * dt;
    for air in &t.air {
        match *air {
            Air::Dust(at, dir) => {
                if often(specks, 16.0) {
                    let side = specks.dice.range(-0.25, 0.25);
                    let mut s = Speck::new(Sort::Smoke, at + vec3(side, 0.12, side) - vec3(dir.x, 0.0, dir.y) * 0.3, 0.17, 0.75, 0xf1e6d0);
                    s.vel = vec3(-dir.x * 2.2, specks.dice.range(0.3, 0.9), -dir.y * 2.2);
                    (s.drag, s.grow, s.alpha, s.angle) = (2.4, 0.5, 0.55, side * 20.0);
                    specks.add(s);
                }
            }
            Air::Snowfall => {
                for _ in 0..(dt * 420.0).ceil() as usize {
                    let ahead = (t.to - t.from).normalize();
                    let d = specks.dice.range(1.4, 16.0);
                    let at = t.from + ahead * d + vec3(specks.dice.range(-1.0, 1.0), specks.dice.range(-0.3, 1.0), 0.0) * d * 0.9;
                    let mut s = Speck::new(Sort::Flake, at, specks.dice.range(0.016, 0.04), 2.4, 0xffffff);
                    s.vel = vec3(specks.dice.range(0.2, 0.7), -0.7, specks.dice.range(-0.2, 0.2));
                    s.alpha = 0.95;
                    specks.add(s);
                }
            }
            Air::Trail(at, back) => {
                if often(specks, 50.0) {
                    let far = specks.dice.range(0.1, 1.5);
                    let mut s = Speck::new(Sort::Smoke, at + back.normalize() * far, 0.17 * (1.2 - far * 0.5), 0.4, 0xffffff);
                    s.vel = back * 1.2 + Vec3::NEG_Y * 0.3;
                    (s.alpha, s.angle) = (0.75 - far * 0.35, far * 9.0);
                    specks.add(s);
                }
            }
            Air::Burst(at) => {
                if often(specks, 70.0) {
                    let d = vec3(specks.dice.range(-1.0, 1.0), specks.dice.range(-0.5, 1.0), specks.dice.range(-1.0, 1.0));
                    let mut s = Speck::new(Sort::Flake, at, specks.dice.range(0.04, 0.12), 0.5, 0xffffff);
                    s.vel = d * 3.0;
                    (s.fall, s.drag) = (7.0, 1.0);
                    specks.add(s);
                }
            }
            Air::Glow(at, out) => {
                let mut halo = Speck::new(Sort::Halo, at + out * 1.8, 5.2, 1.0, 0x4fb8ff);
                halo.alpha = 0.3;
                specks.hold(halo, 0.0);
                if often(specks, 60.0) {
                    let a = specks.dice.range(0.0, PI * 2.0);
                    let r = specks.dice.next().sqrt() * 1.9;
                    let side = Vec3::Y.cross(out);
                    let mut s = Speck::new(
                        Sort::Spark,
                        at + side * a.sin() * r + Vec3::Y * a.cos() * r + out * 0.1,
                        specks.dice.range(0.05, 0.13),
                        1.6,
                        0x9fe0ff,
                    );
                    s.vel = out * specks.dice.range(0.6, 3.0) + Vec3::Y * specks.dice.range(-0.2, 0.7);
                    s.drag = 0.9;
                    specks.add(s);
                }
            }
            Air::Feathers(at) => {
                if often(specks, 5.0) {
                    let d = vec3(specks.dice.range(-1.0, 1.0), specks.dice.range(-0.2, 0.8), specks.dice.range(-1.0, 1.0));
                    let mut s = Speck::new(Sort::Petal, at + d * 0.25, 0.085, 1.8, 0xfffaf0);
                    s.vel = d * 1.3;
                    (s.fall, s.drag, s.spin, s.angle) = (0.8, 1.2, d.x * 3.0, d.z * 3.0);
                    specks.add(s);
                }
            }
            Air::Beam(at, tall) => {
                for k in 0..14 {
                    let f = k as f32 / 13.0;
                    let mut halo = Speck::new(Sort::Halo, at + Vec3::NEG_Y * (0.3 + tall * f), 0.75 + f * 0.95, 1.0, 0x8dffc8);
                    halo.alpha = 0.2 * (1.0 - f * 0.55);
                    specks.hold(halo, 0.0);
                }
            }
            Air::Smoke(at, back) => {
                if often(specks, 45.0) {
                    let far = specks.dice.range(0.3, 9.0);
                    let sag = Vec3::NEG_Y * far * far * 0.035;
                    let mut s = Speck::new(Sort::Smoke, at + back.normalize() * far + sag, 0.16 + far * 0.055, 1.0, 0xfffaf2);
                    (s.alpha, s.angle, s.grow) = (0.6 - far * 0.045, far * 7.0, 0.1);
                    specks.add(s);
                }
            }
            Air::Wind(at, dir) => {
                if often(specks, 9.0) {
                    let p = at + vec3(specks.dice.range(-2.5, 2.5), specks.dice.range(-1.5, 2.0), specks.dice.range(-2.5, 2.5)) + dir * 2.0;
                    let mut s = Speck::new(Sort::Flake, p, 0.018, 0.6, 0xffffff);
                    s.vel = -dir * 9.0;
                    s.alpha = 0.7;
                    specks.add(s);
                }
            }
        }
    }
}

/// `Some(None)` : toutes les photos ; `Some(Some(nom))` : une seule.
pub fn asked() -> Option<Option<String>> {
    let args: Vec<String> = std::env::args().collect();
    let k = args.iter().position(|a| a == "--teaser")?;
    Some(args.get(k + 1).cloned())
}

/// La jaquette est en hauteur, le reste en largeur.
pub fn size(only: &Option<String>) -> (u32, u32) {
    if only.as_deref() == Some("affiche") { (2400, 3600) } else { (3840, 2160) }
}

pub struct TeaserPlugin(pub Option<String>);

#[derive(Resource)]
struct Reel {
    only: Option<String>,
    list: Vec<Tableau>,
    k: usize,
    wait: f32,
    up: bool,
}

impl Plugin for TeaserPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Reel { only: self.0.clone(), list: vec![], k: 0, wait: 0.0, up: false }).add_systems(Update, shoot);
    }
}

fn shoot(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut reel: ResMut<Reel>,
    (land, library, paints): (Res<Land>, Res<Library>, Res<Paints>),
    (mut eye, mut hour, mut specks): (ResMut<Eye>, ResMut<Hour>, ResMut<Specks>),
    mut hero: ResMut<Hero>,
    staged: Query<(Entity, Option<&Face>), With<Staged>>,
    mut exit: MessageWriter<AppExit>,
) {
    if reel.list.is_empty() {
        let only = reel.only.clone();
        reel.list = all(&land.0).into_iter().filter(|t| only.as_ref().map_or(t.name != "affiche", |o| o == t.name)).collect();
        // L'enfant qu'on dirige attend loin du champ.
        hero.walker.at = vec3(150.0, 2.0, -150.0);
        commands.entity(hero.body).insert(Visibility::Hidden);
    }
    reel.wait += time.delta_secs();
    let reel = &mut *reel;
    let Some(t) = reel.list.get(reel.k) else {
        if reel.wait > 2.5 {
            exit.write(AppExit::Success);
        }
        return;
    };
    if !reel.up {
        for (e, _) in &staged {
            commands.entity(e).despawn();
        }
        stage(&mut commands, &library, &paints, t);
        eye.fixed = Some((t.from, t.to));
        hour.phase = t.phase;
        hour.ring = if t.ring { (land.0.spot("anneauA").at + Vec3::Y * 2.15).extend(1.0) } else { Vec4::ZERO };
        eye.fov = t.fov;
        (reel.up, reel.wait) = (true, 0.0);
        return;
    }
    blow(&mut specks, t, time.delta_secs().min(0.05));
    // Les premières images compilent les matières ; et personne ne cligne des yeux sur la photo.
    let blink = staged.iter().any(|(_, face)| face.is_some_and(Face::blinks));
    if !blink && reel.wait > if reel.k == 0 { 7.0 } else { 3.5 } {
        std::fs::create_dir_all("captures").ok();
        info!("photo {}", t.name);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("captures/teaser-{}.png", t.name)));
        // La scène reste en place le temps que la photo soit prise.
        (reel.k, reel.up, reel.wait) = (reel.k + 1, false, 0.0);
    }
}
