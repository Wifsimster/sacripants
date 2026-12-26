//! L'île : son relief, ses chemins et tout ce qui y est posé. Le même calcul donne
//! la même île chez tous les joueurs. Unités en mètres, `x` vers l'est, `z` vers le sud.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3, vec2, vec3};

use crate::beyond;
use crate::lift::{self, Lift};
use crate::noise::{Dice, mix, smooth, waves};
use crate::secrets::{BLOCKS, PHONE_SPOTS, SECRETS, STARS, STONES, id};
use crate::track::{self, Track};

/// Demi-largeur de la carte.
pub const HALF: f32 = 200.0;
/// Mailles du relief, d'un mètre.
pub const CELLS: usize = 400;
/// Définition des cartes peintes (rivage, chemins).
pub const MAP: usize = 800;

/// Échelle des bâtiments, puis des objets à la taille des gens.
pub const B: f32 = 5.0;
pub const P: f32 = 3.0;

pub const LAKE: Vec2 = vec2(-46.0, -13.0);
const LAKE_R: f32 = 12.5;
pub const LAKE_Y: f32 = 2.2;
/// Une berge fait le tour du lac : son eau s'arrête toujours avant.
pub const LAKE_EDGE: f32 = 18.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Solid {
    None,
    /// La forme exacte du modèle (allégée).
    Mesh,
    /// Son enveloppe convexe.
    Hull,
    /// Un poteau : rayon, hauteur.
    Post(f32, f32),
    /// Son enveloppe, et on rebondit dessus.
    Bounce,
}

/// La hauteur des planches du ponton au-dessus de la mer (`DECK` dans `tools/models/port.ts`).
const QUAI: f32 = 1.62;

#[derive(Clone, Debug)]
pub struct Thing {
    pub model: String,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// Teintes, en 0xRRGGBB.
    pub a: u32,
    pub b: u32,
    pub solid: Solid,
    /// Au-delà, on ne le dessine plus.
    pub far: f32,
}

/// Une place où souffler un peu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    /// Là où se pose le derrière.
    pub at: Vec3,
    pub yaw: f32,
    pub kind: Repose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repose {
    /// Un banc, une chaise.
    Bench,
    /// À même la nappe.
    Ground,
    /// Un transat : à demi allongé, au soleil.
    Deck,
    /// Une serviette de plage.
    Towel,
    /// Un vrai lit, celui de la chambre blanche.
    Bed,
}

/// Ce qui se mange sur place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Berries,
    /// Le champignon, par son espèce.
    Shroom(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wild {
    pub at: Vec3,
    pub kind: Growth,
    /// Son numéro dans `things`, pour le faire disparaître une fois cueilli.
    pub thing: usize,
}

/// Une terre où la pelle s'enfonce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soil {
    Grass,
    Sand,
    Snow,
}

/// Espèces de champignons.
pub const SHROOMS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub yaw: f32,
}

impl Spot {
    /// Vers où regarde ce qui s'y trouve.
    pub fn ahead(&self) -> Vec3 {
        vec3(self.yaw.sin(), 0.0, self.yaw.cos())
    }
    /// Un point donné dans le repère du lieu.
    pub fn local(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        self.at + vec3(x * c + z * s, y, -x * s + z * c)
    }
}

pub struct Path {
    pub points: Vec<Vec2>,
    pub width: f32,
    pub kind: Way,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Road,
    /// De la neige tassée.
    Sled,
    /// Le circuit : il se referme sur lui-même.
    Race,
}

pub struct Zone {
    pub name: &'static str,
    pub at: Vec2,
    pub radius: f32,
}

pub struct Island {
    height: Vec<f32>,
    /// Mètres vers l'intérieur des terres ; négatif en mer.
    coast: Vec<f32>,
    pub things: Vec<Thing>,
    pub spots: HashMap<String, Spot>,
    pub paths: Vec<Path>,
    pub zones: Vec<Zone>,
    /// Rivage (en m), sable, lac (m dedans), sous-bois.
    pub shape: Vec<[f32; 4]>,
    /// Chemin, usure, roche, pavés.
    pub ways: Vec<[f32; 4]>,
    /// Épaisseur de neige, de 0 à 1.
    pub snow: Vec<f32>,
    /// La piste de luge, du haut en bas.
    pub run: Vec<Vec3>,
    /// L'échelle du toboggan, du pied à la plateforme.
    pub stairs: [Vec3; 2],
    pub rests: Vec<Rest>,
    pub wild: Vec<Wild>,
    /// La gouttière du toboggan.
    pub chute: Vec<Vec3>,
    pub lift: Lift,
    pub track: Track,
}

const BLOBS: [(f32, f32, f32); 16] = [
    // Le col enneigé.
    (-112.0, -98.0, 45.0),
    (-98.0, -76.0, 40.0),
    (0.0, -4.0, 64.0),
    (6.0, 44.0, 31.0),
    (-6.0, -70.0, 50.0),
    (-66.0, -58.0, 48.0),
    (24.0, -86.0, 34.0),
    (60.0, -40.0, 42.0),
    (76.0, 12.0, 42.0),
    (98.0, 80.0, 16.0),
    (76.0, 64.0, 20.0),
    (-48.0, 24.0, 37.0),
    (-92.0, 42.0, 19.0),
    // Les îlots.
    (-72.0, 116.0, 13.0),
    (152.0, 22.0, 12.0),
    (58.0, 136.0, 11.0),
];

pub const MOUNTAIN: Vec2 = vec2(-68.0, -58.0);
/// Le col : un plateau de neige entre trois pics.
pub const PASS: Vec2 = vec2(-114.0, -100.0);
const PEAKS: [(f32, f32, f32, f32); 4] =
    [(-112.0, -131.0, 21.0, 17.0), (-143.0, -104.0, 20.0, 15.0), (-134.0, -124.0, 20.0, 21.0), (-88.0, -112.0, 16.0, 9.0)];
/// Tout ce qui est plus bas est sous terre : ni mer, ni relief.
pub const DEEP: f32 = -20.0;
/// La grotte oubliée, sous la montagne. On n'y vient que par l'anneau.
pub const CAVE: Vec3 = vec3(-68.0, -60.0, -58.0);
/// Une pièce qui n'est sur aucun plan, encore plus loin. Son milieu, au sol.
pub const ROOM: Vec3 = vec3(68.0, -60.0, -58.0);
/// Les trois anneaux : la plage, la grotte, et celui dont personne ne parle.
pub const RINGS: [&str; 3] = ["anneauA", "anneauB", "anneauC"];
/// Ses cristaux : x, z, échelle, couleur. Ils éclairent aussi les parois.
pub const CRYSTALS: [(f32, f32, f32, u32); 8] = [
    (-10.5, -6.0, 1.5, 0x5cd8ff),
    (10.8, -6.5, 1.3, 0xc07cff),
    (-12.5, 4.0, 1.7, 0x7a8cff),
    (12.2, 5.5, 1.5, 0x5cffc8),
    (-5.0, 12.3, 1.3, 0xff7ad0),
    (6.0, 12.0, 1.6, 0x5cd8ff),
    (0.5, -13.2, 1.2, 0xffc05c),
    (3.5, 3.0, 0.7, 0x9affe0),
];
/// Le Bouton d'Or, casino de bord de mer : son milieu, et vers où il s'ouvre. Tout y est à plat, sur un plancher surélevé.
pub const CASINO: Vec2 = vec2(70.0, 52.0);
const CASINO_YAW: f32 = -0.25;
const DECK: f32 = 0.25;
/// Dans son repère, le milieu de la table de roulette ; le cylindre est à son bout, de tant de côté et si haut.
pub const TABLE: Vec2 = vec2(0.0, 0.4);
pub const BOWL: (f32, f32) = (-1.45, 0.9);
/// L'étang gelé, et son rayon.
pub const POND: Vec2 = vec2(-114.0, -105.0);
pub const POND_R: f32 = 6.3;
/// Le parc de jeux.
pub const PARK: Vec2 = vec2(10.0, -57.0);
/// Où attendent les vélos : x, z, lacet. D'abord les quatre de la bande, côte à côte près de la borne d'arcade ; puis le
/// village, le port, la ferme, le phare, le parc, le terrain de ballon, le campement et les ruines, d'où la descente est
/// belle.
pub const BIKES: [(f32, f32, f32); 12] = [
    (-18.0, -2.99, 0.79),
    (-17.33, -3.66, 0.79),
    (-16.67, -4.34, 0.79),
    (-16.0, -5.01, 0.79),
    (12.2, -16.2, 0.9),
    (15.6, 64.0, -0.6),
    (69.6, 12.6, -1.3),
    (98.0, 77.4, -2.2),
    (-1.6, -57.6, 0.4),
    (-55.8, 27.6, 1.9),
    (41.6, -73.4, -2.6),
    (-60.6, -62.4, 1.0),
];
/// La gouttière, dans le repère du toboggan : la même que dans `tools/models/secrets.ts`.
const CHUTE: [(f32, f32); 9] =
    [(3.66, 0.7), (3.45, 1.3), (2.55, 2.5), (2.0, 3.3), (1.8, 3.9), (1.15, 5.0), (0.55, 6.0), (0.38, 6.8), (0.42, 7.3)];

struct Flat {
    at: Vec2,
    r: f32,
    blend: f32,
    y: Option<f32>,
}

/// Le plan de l'île, avant de connaître les hauteurs.
#[derive(Default)]
struct Plan {
    things: Vec<(Thing, f32)>,
    flats: Vec<Flat>,
    paths: Vec<Path>,
    spots: Vec<(String, Vec2, f32, f32)>,
    /// Là où rien ne pousse.
    clear: Vec<(Vec2, f32)>,
    /// Ce que l'on a bâti une fois l'île plantée : on y défriche, sans déplacer un brin d'herbe ailleurs.
    built: Vec<(Vec2, f32)>,
    late: Vec<Path>,
}

const ROOFS: [u32; 5] = [0xd2503a, 0x3f7fb0, 0x3f9a86, 0xe0a13a, 0xb8452f];
const SHUTTERS: [u32; 5] = [0x3f8a7a, 0xd8583c, 0x4a78b0, 0x6a9a48, 0xe0a13a];

// Les feuillages, en été puis roussis par l'automne qui approche.
const OAK: [u32; 3] = [0x68b548, 0x57a645, 0x7cbd4c];
const OAK_RED: [u32; 3] = [0xee9433, 0xdc5a30, 0xf3c240];
const BIRCH: [u32; 3] = [0x8ecb58, 0x82c254, 0x9ed464];
const BIRCH_GOLD: [u32; 3] = [0xf6cd46, 0xf3b43c, 0xf9dc6a];
const PINE: [u32; 3] = [0x4d9668, 0x43895f, 0x5aa06c];
const BUSH: [u32; 3] = [0x64ad4a, 0x589f48, 0x74b850];
const FERN: u32 = 0x5f9c4a;

/// Teintes des cultures.
fn crop(name: &str) -> (u32, u32) {
    match name {
        "wheat" => (0xd9b548, 0xf0cf62),
        "cabbages" => (0x6fae4e, 0xffffff),
        "pumpkins" => (0x5f9a45, 0xf08a2c),
        _ => (0xffffff, 0xffffff),
    }
}

/// Angle pour regarder d'un point vers un autre.
pub fn facing(from: Vec2, to: Vec2) -> f32 {
    (to.x - from.x).atan2(to.y - from.y)
}

impl Plan {
    fn put(&mut self, model: &str, x: f32, z: f32, yaw: f32, scale: f32) -> &mut Thing {
        self.things.push((
            Thing { model: model.into(), at: vec3(x, 0.0, z), yaw, scale, a: 0xffffff, b: 0xffffff, solid: Solid::Mesh, far: 260.0 },
            0.0,
        ));
        &mut self.things.last_mut().unwrap().0
    }
    /// Décale verticalement ce qui vient d'être posé.
    fn lift(&mut self, by: f32) {
        self.things.last_mut().unwrap().1 = by;
    }
    fn small(&mut self, model: &str, x: f32, z: f32, yaw: f32, scale: f32) -> &mut Thing {
        let t = self.put(model, x, z, yaw, scale);
        t.far = 110.0;
        t
    }
    fn house(&mut self, model: &str, x: f32, z: f32, yaw: f32, k: usize) {
        let t = self.put(model, x, z, yaw, B);
        t.a = ROOFS[k % 5];
        t.b = SHUTTERS[(k * 3 + 1) % 5];
        self.flats.push(Flat { at: vec2(x, z), r: 4.2, blend: 5.0, y: None });
        self.clear.push((vec2(x, z), 6.0));
        let door = match model.as_bytes().last() {
            Some(b'1') => 0.18 * B,
            Some(b'2') => -0.2 * B,
            _ => 0.0,
        };
        let front = if model.ends_with('0') { 0.49 } else { 0.4 } * B + 0.9;
        let (s, c) = yaw.sin_cos();
        let at = vec2(x + door * c + front * s, z - door * s + front * c);
        self.spots.push((format!("porte{}", self.doors()), at, yaw, 0.0));
    }
    fn doors(&self) -> usize {
        self.spots.iter().filter(|s| s.0.starts_with("porte")).count()
    }
    /// Quelque chose dans la grotte, repéré depuis son milieu.
    fn below(&mut self, model: &str, x: f32, up: f32, z: f32, yaw: f32, scale: f32) -> &mut Thing {
        self.put(model, CAVE.x + x, CAVE.z + z, yaw, scale);
        self.lift(CAVE.y + up);
        &mut self.things.last_mut().unwrap().0
    }
    fn spot(&mut self, name: &str, x: f32, z: f32, yaw: f32, up: f32) {
        self.spots.push((name.into(), vec2(x, z), yaw, up));
    }
    fn path(&mut self, width: f32, points: &[(f32, f32)]) {
        // Des courbes douces plutôt que des angles.
        let pts: Vec<Vec2> = points.iter().map(|p| vec2(p.0, p.1)).collect();
        let mut out = vec![];
        for k in 0..pts.len() - 1 {
            let (a, b, c, d) = (pts[k.saturating_sub(1)], pts[k], pts[k + 1], pts[(k + 2).min(pts.len() - 1)]);
            let n = (b.distance(c) / 1.5).ceil() as usize;
            for s in 0..n {
                let t = s as f32 / n as f32;
                let (t2, t3) = (t * t, t * t * t);
                out.push(0.5 * ((2.0 * b) + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3));
            }
        }
        out.push(pts[pts.len() - 1]);
        self.paths.push(Path { points: out, width, kind: Way::Road });
    }
    fn fence(&mut self, from: (f32, f32), to: (f32, f32)) {
        let (a, b) = (vec2(from.0, from.1), vec2(to.0, to.1));
        let n = (a.distance(b) / 2.9).round().max(1.0);
        let yaw = facing(a, b) + PI / 2.0;
        for k in 0..n as usize {
            let p = a.lerp(b, (k as f32 + 0.5) / n);
            self.small("fence", p.x, p.y, yaw, P * a.distance(b) / n / 2.9);
        }
    }
}

fn plan() -> Plan {
    let mut p = Plan::default();
    let o = Vec2::ZERO;

    // ------------------------------------------------------ le village
    p.flats.push(Flat { at: o, r: 44.0, blend: 22.0, y: Some(3.4) });
    p.clear.push((o, 24.0));
    p.put("fountain", 0.0, 0.0, 0.0, 1.0);
    p.spot("fontaine", 0.0, 0.0, 0.0, 0.0);
    p.put("hall", 0.0, -24.0, 0.0, B).a = 0xd2503a;
    p.spot("mairie", 0.0, -16.5, 0.0, 0.0);
    p.put("belfry", -16.0, -19.0, 0.6, 1.0);
    p.spot("cloche", -16.0, -19.0, 0.6, 6.6);
    p.put("library", 18.0, -18.0, facing(vec2(18.0, -18.0), o), B);
    p.spot("bibliotheque", 14.0, -13.6, facing(vec2(18.0, -18.0), o), 0.0);
    p.put("market", -24.0, -3.0, PI / 2.0, B);
    p.spot("marche", -17.5, -3.0, PI / 2.0, 0.0);
    p.put("forge", 25.0, 5.0, -PI / 2.0, B);
    p.spot("forge", 19.0, 5.5, -PI / 2.0, 0.0);
    p.put("statue", 9.5, -8.5, facing(vec2(9.5, -8.5), o), 3.6);
    p.spot("statue", 9.5, -8.5, facing(vec2(9.5, -8.5), o), 3.0);
    let stage = facing(vec2(-14.5, 13.0), o);
    p.put("platform", -14.5, 13.0, stage, 1.0);
    p.spot("estrade", -14.5, 13.0, stage, 0.5);
    p.put("noticeBoard", 6.5, 13.0, facing(vec2(6.5, 13.0), o), 1.15);
    p.spot("panneau", 6.5, 13.0, facing(vec2(6.5, 13.0), o), 0.0);
    for (k, a) in [0.5_f32, 1.35, 2.1, 3.95, 4.7, 5.6].iter().enumerate() {
        p.small("lamp", a.sin() * 13.5, a.cos() * 13.5, a + PI, 4.6).solid = Solid::Post(0.12, 2.5);
        if k % 2 == 0 {
            p.small("bench", (a + 0.28).sin() * 11.0, (a + 0.28).cos() * 11.0, a + 0.28 + PI, 3.4).solid = Solid::Hull;
        }
    }
    // Deux tables à l'ombre des fanions, pour qui a le temps.
    for (x, z, turn) in [(-0.4, -12.6, 0.3), (3.6, -13.4, -0.5)] {
        p.small("cafeTable", x, z, turn, 1.0).solid = Solid::Hull;
        for side in [0.0, PI] {
            let a = turn + side;
            p.small("chair", x + a.sin() * 0.95, z + a.cos() * 0.95, a + PI, 1.0).solid = Solid::Hull;
        }
        p.clear.push((vec2(x, z), 2.0));
    }
    // Des fanions d'un réverbère à l'autre : c'est jour de fête.
    for (a, b) in [(0.5_f32, 1.35_f32), (1.35, 2.1), (3.95, 4.7), (4.7, 5.6), (5.6, 0.5)] {
        let (from, to) = (vec2(a.sin(), a.cos()) * 13.5, vec2(b.sin(), b.cos()) * 13.5);
        let mid = (from + to) / 2.0;
        // Au-dessus de la route, la corde est plus longue mais ne descend pas plus bas.
        let (model, long) = if from.distance(to) > 12.0 { ("buntingLong", 15.0) } else { ("bunting", 10.0) };
        p.put(model, mid.x, mid.y, facing(from, to) - PI / 2.0, from.distance(to) / long).solid = Solid::None;
        p.lift(2.68);
    }
    for (x, z) in [(-5.6, -16.4), (5.6, -16.4), (-4.2, 15.6), (4.6, 15.6), (10.4, -14.6), (-19.0, 1.4)] {
        p.small("planter", x, z, x, 1.0).solid = Solid::Post(0.46, 0.45);
    }
    p.small("marelle", -6.4, 6.4, -0.8, 1.0).solid = Solid::None;
    for (k, (x, z, yaw)) in BIKES.iter().enumerate() {
        p.spot(&format!("velo{k}"), *x, *z, *yaw, 0.0);
        p.clear.push((vec2(*x, *z), 1.6));
    }
    p.spot("banc", (0.78_f32).sin() * 11.0, (0.78_f32).cos() * 11.0, 0.78 + PI, 0.0);
    for (k, (x, z)) in [(-15.0, -9.5), (-17.0, 3.8), (13.5, 11.5)].iter().enumerate() {
        p.small(&format!("stall{k}"), *x, *z, facing(vec2(*x, *z), o), 4.6).a = [0xd8432e, 0x7a4fa0, 0x3f8f5a][k];
        p.spot(&format!("etal{k}"), *x, *z, facing(vec2(*x, *z), o), 0.0);
    }

    // Deux couronnes de maisons autour de la place, sans boucher les routes.
    let ring = [
        (24.0, 34.0, "house1_1"),
        (47.0, 35.0, "house2_0"),
        (69.0, 38.0, "house1_2"),
        (113.0, 38.0, "house2_1"),
        (136.0, 36.0, "house1_0"),
        (158.0, 40.0, "house2_2"),
        (-136.0, 38.0, "house1_1"),
        (-113.0, 37.0, "house2_0"),
        (-70.0, 38.0, "house2_2"),
        (-24.0, 36.0, "house1_0"),
        (34.0, 50.0, "cottage0"),
        (57.0, 52.0, "house1_0"),
        (124.0, 53.0, "house1_2"),
        (147.0, 53.0, "cottage2"),
        (-150.0, 47.0, "cottage0"),
        (-36.0, 51.0, "house1_2"),
    ];
    for (k, (deg, r, model)) in ring.iter().enumerate() {
        let a = f32::to_radians(*deg);
        let at = vec2(a.sin() * r, a.cos() * r);
        p.house(model, at.x, at.y, a + PI, k);
    }
    // Chez Mamie Groseille : la tarte refroidit sur la table, sous la fenêtre.
    let mamie = f32::to_radians(-47.0);
    let at = vec2(mamie.sin() * 36.0, mamie.cos() * 36.0);
    p.house("cottage1", at.x, at.y, mamie + PI, 4);
    let home = Spot { at: vec3(at.x, 0.0, at.y), yaw: mamie + PI };
    let table = home.local(-1.5, 0.0, 3.2);
    p.small("crate", table.x, table.z, mamie + PI, 0.95).solid = Solid::Hull;
    p.lift(0.45);
    p.spot("tarte", table.x, table.z, mamie + PI, 1.1);
    let g = home.local(5.4, 0.0, 0.8);
    p.small("garden", g.x, g.z, mamie + PI, 2.6);

    // Le linge qui sèche, entre deux maisons.
    for (k, (x, z, yaw)) in [(-44.0, 15.0, 0.4), (41.0, -3.5, 1.7), (15.0, 44.0, 2.7)].iter().enumerate() {
        p.small("laundry", *x, *z, *yaw, 4.2).solid = Solid::None;
        p.spot(&format!("linge{k}"), *x, *z, *yaw, 1.6);
    }
    p.put("well", 27.0, -33.0, 0.4, 3.4);
    p.spot("puits", 27.0, -33.0, 0.4, 0.0);

    // ------------------------------------------------------- les routes
    p.path(5.0, &[(0.0, 12.0), (1.0, 30.0), (5.0, 50.0), (6.0, 71.0)]);
    p.path(4.0, &[(13.0, 1.0), (34.0, 0.0), (54.0, 6.0), (74.0, 9.0), (92.0, 8.0)]);
    p.path(4.0, &[(-9.0, -9.0), (-9.0, -30.0), (-11.0, -52.0), (-5.0, -70.0), (6.0, -78.0)]);
    p.path(4.0, &[(-13.0, 4.0), (-36.0, 7.0), (-58.0, 22.0), (-80.0, 36.0), (-93.0, 42.0)]);
    p.path(3.2, &[(5.0, 55.0), (28.0, 57.0), (52.0, 60.0), (76.0, 68.0), (96.0, 79.0)]);
    p.path(3.0, &[(36.0, 0.0), (45.0, -16.0), (55.0, -34.0), (62.0, -44.0)]);
    p.path(2.6, &[(-5.0, -70.0), (-16.0, -86.0), (-32.0, -96.0)]);
    p.path(2.6, &[(-58.0, 22.0), (-50.0, 6.0), (-47.0, 1.0)]);
    // La montée en colimaçon jusqu'aux ruines.
    let mut climb = vec![(-11.0, -50.0), (-22.0, -50.0)];
    for k in 0..=20 {
        let f = k as f32 / 20.0;
        let a = 1.35 - f * TAU * 1.32;
        let r = 41.0 - f.powf(0.9) * 32.5;
        climb.push((MOUNTAIN.x + a.sin() * r, MOUNTAIN.y + a.cos() * r));
    }
    p.path(3.2, &climb);

    // --------------------------------------------------------- le port
    p.flats.push(Flat { at: vec2(6.0, 66.0), r: 9.0, blend: 9.0, y: Some(1.5) });
    p.clear.push((vec2(6.0, 64.0), 13.0));
    // Quatre tronçons de 7,95 m, de la plage au large, posés sur l'eau ; les planches sont à `QUAI`.
    for k in 0..4 {
        p.put(&format!("jetee{k}"), 6.0, 74.575 + k as f32 * 7.95, 0.0, 1.0);
    }
    // Sur les planches, pas dedans : le fond est compté à -0,4.
    p.spot("ponton", 6.0, 101.0, 0.0, QUAI + 0.4);
    p.put("slate", 10.4, 70.6, PI - 0.3, 1.0);
    p.spot("ardoise", 10.4, 70.6, PI - 0.3, 0.0);
    for (k, (x, z, yaw)) in [(-13.0, 57.0, 2.6), (22.0, 63.0, -2.2), (-27.0, 49.0, 2.2)].iter().enumerate() {
        p.house(["cottage0", "house1_1", "house1_0"][k], *x, *z, *yaw, k + 1);
    }
    // Amarrée au ponton, à portée de pneu.
    p.spot("barque", 9.3, 84.0, 0.0, 0.0);
    for (kind, x, z, s) in [(0, -1.0, 63.0, 0.0), (1, 1.6, 61.8, 0.5), (0, 14.0, 60.0, 1.1), (1, 12.6, 67.0, -0.5)] {
        p.small(&format!("caisses{kind}"), x, z, s, 1.0);
    }
    p.put("sechoir", -5.0, 67.0, 0.4, 1.0);
    p.put("buoy", -14.0, 96.0, 0.0, 1.3).solid = Solid::None;
    p.put("buoy", 34.0, 98.0, 0.0, 1.3).solid = Solid::None;
    p.small("signpost", 2.0, 47.0, 0.3, 1.0).solid = Solid::Post(0.12, 3.0);
    // Le requin n'existe pas : le maire l'a écrit sur la pancarte. Au dos, de quoi comprendre la bouée du large.
    for (model, x, z, yaw, solid) in [
        ("interdite", 0.6, 71.4, PI - 0.25, Solid::Post(0.35, 2.6)),
        ("vigie", 17.0, 71.6, 0.15, Solid::Mesh),
        ("affiche", 13.2, 50.0, -PI / 2.0 - 0.45, Solid::Mesh),
    ] {
        p.put(model, x, z, yaw, 1.0).solid = solid;
        p.clear.push((vec2(x, z), 2.8));
        p.flats.push(Flat { at: vec2(x, z), r: 1.8, blend: 2.4, y: None });
    }
    p.small("ardoise:requin", 5.0, 100.1, PI - 0.45, 1.0).solid = Solid::None;
    p.lift(QUAI);
    // La plage : un parasol, une barque au sec, ce que la mer a rendu.
    for (model, x, z, yaw) in [
        ("beachNest", -39.5, 58.6, 0.3),
        ("beachNest", 25.0, 69.2, -0.5),
        ("rowboat", -31.0, 57.2, 1.1),
        ("driftwood", -24.0, 55.2, 0.4),
        ("driftwood", -63.0, 56.6, 2.0),
    ] {
        p.small(model, x, z, yaw, 1.0).solid = if model == "beachNest" { Solid::None } else { Solid::Mesh };
        p.clear.push((vec2(x, z), 2.6));
        // Le sable est en pente : chacun a tassé le sien.
        p.flats.push(Flat { at: vec2(x, z), r: 2.2, blend: 2.6, y: None });
    }
    for (x, z, yaw, stripes) in
        [(-43.4, 58.2, 0.2, 0xe4572e), (-36.0, 57.6, -0.2, 0x3f9fc4), (21.4, 68.8, -0.1, 0xf3c74d), (28.6, 67.4, 0.5, 0x5fae5a)]
    {
        let chair = p.small("deckchair", x, z, yaw, 1.0);
        (chair.solid, chair.a) = (Solid::None, stripes);
        p.clear.push((vec2(x, z), 1.4));
        p.flats.push(Flat { at: vec2(x, z), r: 1.0, blend: 1.6, y: None });
    }

    // ------------------------------------------------------- le phare
    p.flats.push(Flat { at: vec2(100.0, 81.0), r: 8.0, blend: 7.0, y: Some(9.0) });
    p.clear.push((vec2(100.0, 81.0), 10.0));
    p.put("lighthouse", 102.0, 82.0, -0.9, 9.0);
    p.spot("phare", 102.0, 82.0, -0.9, 19.0);
    p.small("diving", 111.0, 86.5, 1.1, 1.0);
    p.lift(0.3);
    p.spot("plongeoir", 114.0, 88.2, 1.1, 1.0);

    // -------------------------------------------------------- la ferme
    p.flats.push(Flat { at: vec2(70.0, 6.0), r: 26.0, blend: 16.0, y: Some(4.2) });
    p.clear.push((vec2(68.0, -8.0), 15.0));
    p.clear.push((vec2(80.0, 25.0), 13.0));
    p.put("granary", 84.5, -2.5, 0.35, B);
    p.house("cottage2", 60.0, 22.0, 2.8, 3);
    for (k, kind) in ["wheat", "cabbages", "wheat", "pumpkins", "wheat", "cabbages", "pumpkins", "wheat"].iter().enumerate() {
        let (x, z) = (57.0 + (k % 4) as f32 * 7.4, -14.5 + (k / 4) as f32 * 8.2);
        p.small("field", x, z, 0.0, 6.4).solid = Solid::None;
        let t = p.small(kind, x, z, 0.0, 6.4);
        t.solid = Solid::None;
        (t.a, t.b) = crop(kind);
    }
    p.spot("potager", 64.4, -6.3, 0.0, 0.0);
    p.small("scarecrow", 68.2, -10.4, 0.2, 3.4).solid = Solid::Post(0.15, 2.0);
    p.spot("epouvantail", 68.2, -10.4, 0.2, 1.7);
    for (x, z) in [(57.6, 30.0), (61.0, 31.6), (66.0, 32.0), (92.5, 14.0)] {
        p.small("haystack", x, z, x, 3.8).solid = Solid::Hull;
    }
    p.small("hives", 86.0, -14.0, -0.6, 3.6);
    // L'enclos des moutons, et son portail à l'ouest.
    p.fence((72.0, 17.0), (72.0, 22.8));
    p.fence((72.0, 26.0), (72.0, 33.0));
    p.fence((72.0, 33.0), (89.0, 33.0));
    p.fence((89.0, 33.0), (89.0, 17.0));
    p.fence((89.0, 17.0), (72.0, 17.0));
    p.spot("portail", 72.0, 22.9, -PI / 2.0, 0.0);
    p.spot("enclos", 80.5, 25.0, 0.0, 0.0);
    p.spot("pre", 92.0, -8.0, 0.0, 0.0);
    p.small("cart", 57.6, 9.6, 0.9, 3.6).solid = Solid::Hull;
    p.small("barrow", 78.0, 1.0, -0.7, 1.0).solid = Solid::Hull;

    // ------------------------------------------------- le circuit de la ferme
    let mut points = track::outline();
    points.push(points[0]);
    p.paths.push(Path { points, width: track::WIDTH, kind: Way::Race });
    for k in 0..track::GRID {
        let (at, yaw) = track::stall(k);
        p.spot(&format!("kart{k}"), at.x, at.y, yaw, 0.0);
    }

    // ------------------------------------------------------- le moulin
    p.flats.push(Flat { at: vec2(64.0, -48.0), r: 7.5, blend: 22.0, y: Some(15.0) });
    p.clear.push((vec2(64.0, -48.0), 10.0));
    p.put("windmill", 64.0, -48.0, -0.75, 1.0);
    p.spot("moulin", 64.0, -48.0, -0.75, 7.35);

    // ------------------------------------------------------- la forêt
    p.flats.push(Flat { at: vec2(10.0, -80.0), r: 9.0, blend: 7.0, y: None });
    p.clear.push((vec2(10.0, -80.0), 10.0));
    for (k, (x, z, s)) in
        [(4.5, -82.0, 1.5), (10.0, -86.5, 2.1), (15.5, -80.5, 1.7), (10.5, -76.0, 1.2), (-34.0, -70.0, 1.6), (38.0, -64.0, 1.8)]
            .iter()
            .enumerate()
    {
        p.put(&format!("bigMushroom{}", k % 3), *x, *z, k as f32, *s).solid = Solid::Bounce;
        p.clear.push((vec2(*x, *z), 3.5));
    }
    p.spot("clairiere", 10.0, -81.0, 0.0, 0.0);
    // Le géant endormi : on ne voit que son visage, au flanc de sa colline.
    p.flats.push(Flat { at: vec2(32.0, -106.0), r: 5.0, blend: 17.0, y: Some(11.5) });
    p.flats.push(Flat { at: vec2(28.0, -89.0), r: 4.0, blend: 5.0, y: Some(4.0) });
    p.clear.push((vec2(29.0, -93.0), 11.0));
    let look = facing(vec2(30.5, -98.5), vec2(27.0, -84.0));
    p.put("giantFace", 30.5, -98.5, look, 1.25).solid = Solid::Mesh;
    p.spot("geant", 30.5, -98.5, look, 0.0);
    p.clear.push((vec2(-34.0, -97.0), 6.0));
    p.put("swordStone", -34.0, -97.0, 0.8, 1.1).solid = Solid::Hull;
    p.spot("epee", -34.0, -97.0, 0.8, 0.7);
    p.put("campfire", 44.0, -78.0, 0.0, 3.4);
    p.spot("campement", 44.0, -78.0, 0.0, 0.0);
    p.clear.push((vec2(44.0, -78.0), 6.0));
    p.put("hut1", 49.0, -82.0, facing(vec2(49.0, -82.0), vec2(44.0, -78.0)), 4.4);
    p.spot("nain", -20.0, -74.0, 0.5, 0.0);

    // ------------------------------------------------- les ruines du sommet
    p.flats.push(Flat { at: MOUNTAIN, r: 8.5, blend: 5.0, y: Some(38.0) });
    p.clear.push((MOUNTAIN, 11.0));
    p.put("shrine2", MOUNTAIN.x, MOUNTAIN.y, 1.0, 4.2);
    p.spot("ruines", MOUNTAIN.x, MOUNTAIN.y, 1.0, 0.0);
    let brink = MOUNTAIN + vec2(6.5, 4.6);
    p.spot("belvedere", brink.x, brink.y, 0.95, 0.0);
    p.small("plaque", MOUNTAIN.x - 5.5, MOUNTAIN.y + 4.0, 0.8, 1.0).solid = Solid::Hull;
    p.spot("stele", MOUNTAIN.x - 5.5, MOUNTAIN.y + 4.0, 0.8, 0.0);

    // --------------------------------------------- le terrain de ballon
    let field = vec2(-40.0, 33.0);
    p.flats.push(Flat { at: field, r: 16.0, blend: 9.0, y: Some(3.8) });
    p.clear.push((field, 16.5));
    p.put("goal", field.x - 13.0, field.y, PI / 2.0, 1.15);
    p.put("goal", field.x + 13.0, field.y, -PI / 2.0, 1.15);
    p.spot("terrain", field.x, field.y, PI / 2.0, 0.0);
    p.spot("butA", field.x - 13.0, field.y, PI / 2.0, 0.0);
    p.spot("butB", field.x + 13.0, field.y, -PI / 2.0, 0.0);

    // -------------------------------------------------- le lac de l'oie
    p.clear.push((LAKE, LAKE_R + 1.0));
    p.spot("lac", LAKE.x, LAKE.y, 0.0, 0.0);
    p.spot("rive", -38.0, 0.5, -2.4, 0.0);
    p.small("picnic", -31.6, -7.4, 0.5, 1.0).solid = Solid::None;
    p.spot("goûter", -31.6, -7.4, 0.5, 0.0);
    p.clear.push((vec2(-31.6, -7.4), 1.8));

    // ------------------------------------------------ le fort et son canon
    p.flats.push(Flat { at: vec2(-96.0, 43.0), r: 10.0, blend: 7.0, y: Some(10.5) });
    p.clear.push((vec2(-96.0, 43.0), 12.0));
    for (x, z) in [(-104.0, 36.0), (-104.0, 50.0)] {
        p.put("wallTower", x, z, 0.0, 4.4);
    }
    for k in 0..2 {
        p.put("wall", -104.0, 40.6 + k as f32 * 4.6, PI / 2.0, 4.6);
    }
    p.put("cannonBase", -94.0, 40.0, PI / 2.0, 1.25).solid = Solid::Hull;
    p.spot("canon", -94.0, 40.0, PI / 2.0, 1.15);
    p.small("keg", -97.0, 37.0, 0.0, 1.0).solid = Solid::Hull;
    p.lift(0.5);

    // --------------------------------------------------------- les îlots
    p.clear.push((vec2(-72.0, 116.0), 5.0));
    p.spot("tresor", -72.0, 116.0, 0.0, 0.0);
    p.spot("ilotSphinx", 152.0, 22.0, -PI / 2.0, 0.0);
    p.put("shrine1", 153.5, 22.0, -PI / 2.0, 4.0);
    p.clear.push((vec2(152.0, 22.0), 8.0));
    p.put("memorial", 58.0, 136.0, PI, 7.0);
    p.spot("souvenir", 58.0, 134.0, PI, 0.0);

    // --------------------------------------------------- le parc de jeux
    p.flats.push(Flat { at: PARK, r: 11.0, blend: 6.0, y: None });
    p.clear.push((PARK, 11.5));
    p.path(2.6, &[(-10.5, -47.0), (-4.0, -51.5), (3.0, -54.0)]);
    p.spot("parc", PARK.x, PARK.y, 0.0, 0.0);
    p.put("swingFrame", 5.5, -63.0, 0.0, 1.0);
    p.spot("balancoire", 5.5, -63.0, 0.0, 0.0);
    p.put("slide", 16.0, -61.0, 0.0, 1.0);
    p.spot("toboggan", 16.0, -61.0, 0.0, 0.0);
    // Il tourne : le client et l'hôte le posent eux-mêmes.
    p.spot("tourniquet", 10.0, -51.0, 0.0, 0.0);
    p.put("sandbox", 4.0, -54.5, 0.3, 1.0);
    p.spot("bac", 4.0, -54.5, 0.3, 0.0);
    for (x, z, yaw) in [(12.5, -68.0, 0.0), (0.5, -59.5, PI / 2.0)] {
        p.small("bench", x, z, yaw, 3.4).solid = Solid::Hull;
    }

    // ---------------------------------------------------- le col enneigé
    p.flats.push(Flat { at: PASS, r: 19.0, blend: 8.0, y: Some(22.0) });
    p.clear.push((PASS, 19.0));
    p.path(3.0, &[(-85.0, -75.0), (-93.0, -81.0), (-99.0, -89.0), (-105.0, -96.0)]);
    p.path(4.4, &[(-120.0, -90.0), (-125.0, -82.0), (-121.0, -73.0), (-128.0, -65.0), (-124.0, -57.0), (-118.0, -51.0), (-116.5, -45.5)]);
    p.paths.last_mut().unwrap().kind = Way::Sled;
    p.spot("col", PASS.x, PASS.y, 0.0, 0.0);
    p.spot("etang", POND.x, POND.y, 0.0, 0.0);
    p.put("icePond", POND.x, POND.y, 0.0, 1.0).solid = Solid::None;
    p.lift(0.02);
    p.put("iceHole", POND.x - 2.2, POND.y + 1.2, 0.6, 1.1).solid = Solid::None;
    let forts = [vec2(-126.0, -106.0), vec2(-101.5, -104.0)];
    for (k, fort) in forts.iter().enumerate() {
        let look = facing(*fort, POND);
        p.spot(["fortA", "fortB"][k], fort.x, fort.y, look, 0.0);
        for side in [-1.0_f32, 0.0, 1.0] {
            let a = look + side * 0.95;
            let at = *fort + vec2(a.sin(), a.cos()) * 3.6;
            p.put("snowWall", at.x, at.y, a, 0.92);
        }
    }
    p.put("igloo", -112.0, -115.5, 0.1, 1.15);
    p.spot("igloo", -112.0, -115.5, 0.1, 0.0);
    for (x, z, yaw, s) in [
        (-104.4, -92.6, 0.6, 1.1),
        (-120.5, -113.0, 0.9, 1.0),
        (-130.0, -97.0, 1.7, 0.9),
        (-103.0, -111.5, -0.9, 1.05),
        (-60.5, -66.5, 0.4, 0.9),
    ] {
        p.put("snowman", x, z, yaw, s).solid = Solid::Post(0.5 * s, 2.0 * s);
    }
    p.small("crossSign", -101.5, -89.5, 0.8, 1.0).solid = Solid::Post(0.1, 2.0);
    p.spot("luge", -119.0, -91.8, facing(vec2(-119.0, -91.8), vec2(-125.0, -82.0)), 0.0);
    for (x, z, yaw) in [(-117.2, -93.4, 0.4), (-115.8, -94.2, 0.7)] {
        p.small("sled", x, z, yaw, 1.0).solid = Solid::None;
    }

    // --------------------------------------------------- le téléphérique
    let [valley, top, pass] = lift::STATIONS;
    p.flats.push(Flat { at: valley, r: 7.0, blend: 5.0, y: None });
    p.flats.push(Flat { at: top, r: 6.2, blend: 2.4, y: Some(38.0) });
    p.flats.push(Flat { at: pass, r: 7.5, blend: 6.0, y: Some(22.0) });
    // Rien ne pousse sous les cabines.
    for (a, b) in [(valley, top), (top, pass)] {
        let steps = (a.distance(b) / 2.5) as usize;
        p.clear.extend((0..=steps).map(|k| (a.lerp(b, k as f32 / steps as f32), 5.0)));
    }
    p.clear.extend(lift::STATIONS.map(|s| (s, 8.0)));

    // ------------------------------------------------ le casino du bord de mer
    p.flats.push(Flat { at: CASINO, r: 10.0, blend: 6.0, y: None });
    p.built.push((CASINO, 11.0));
    let hall = Spot { at: vec3(CASINO.x, 0.0, CASINO.y), yaw: CASINO_YAW };
    let on = |x: f32, z: f32| {
        let q = hall.local(x, 0.0, z);
        vec2(q.x, q.z)
    };
    p.put("casino", CASINO.x, CASINO.y, CASINO_YAW, 1.0);
    p.spot("casino", CASINO.x, CASINO.y, CASINO_YAW, DECK);
    let table = on(TABLE.x, TABLE.y);
    p.put("roulette", table.x, table.y, CASINO_YAW, 1.0);
    p.lift(DECK);
    p.spot("tapis", table.x, table.y, CASINO_YAW, DECK);
    let bowl = on(TABLE.x + BOWL.0, TABLE.y);
    p.spot("cylindre", bowl.x, bowl.y, CASINO_YAW, DECK + BOWL.1);
    let dealer = on(0.5, -1.15);
    p.spot("croupiere", dealer.x, dealer.y, CASINO_YAW, DECK);
    for (k, (x, z)) in [(-2.9, -5.5), (0.0, -6.2), (2.9, -5.5)].into_iter().enumerate() {
        let (at, yaw) = (on(x, z), CASINO_YAW + facing(vec2(x, z), vec2(0.0, 1.5)));
        p.put(&format!("slot{k}"), at.x, at.y, yaw, 1.0).solid = Solid::Hull;
        p.lift(DECK);
        p.spot(&format!("machine{k}"), at.x, at.y, yaw, DECK);
    }
    for (name, spot, x, z) in [("vitrine", "vitrine", -6.1, -1.9), ("casinoBar", "caisse", 6.1, -1.9)] {
        let (at, yaw) = (on(x, z), CASINO_YAW + facing(vec2(x, z), vec2(0.0, 0.5)));
        p.put(name, at.x, at.y, yaw, 1.0).solid = Solid::Hull;
        p.lift(DECK);
        p.spot(spot, at.x, at.y, yaw, DECK);
    }
    // L'allée, depuis le chemin de la côte.
    let (road, door) = (vec2(66.4, 65.0), on(0.0, 8.6));
    let points: Vec<Vec2> = (0..=4).map(|k| road.lerp(door, k as f32 / 4.0)).collect();
    p.built.extend(points.iter().map(|q| (*q, 2.6)));
    p.late.push(Path { points, width: 2.8, kind: Way::Road });
    for x in [-2.2, 2.2] {
        let at = on(x, 11.4);
        p.small("lamp", at.x, at.y, CASINO_YAW + PI, 4.2).solid = Solid::Post(0.12, 2.5);
    }

    // ------------------------------------------------------ les clins d'œil
    for (k, s) in SECRETS.iter().enumerate() {
        if s.x == 0.0 && s.z == 0.0 {
            continue;
        }
        let yaw = s.yaw.to_radians();
        p.spot(&format!("secret{k}"), s.x, s.z, yaw, 0.0);
        p.clear.push((vec2(s.x, s.z), 3.0));
        if s.model.is_empty() {
            continue;
        }
        let flat = s.model == "tracks" || s.model == "footprint";
        if k == id::MONOLITH {
            // Une terrasse au bord du vide, et deux dalles d'où un astre se pose pile sur la pierre.
            p.flats.push(Flat { at: vec2(s.x + 2.0, s.z), r: 7.0, blend: 3.5, y: Some(37.4) });
            p.clear.push((vec2(s.x + 2.0, s.z), 8.0));
            for (model, star) in [("dawnMark", beyond::DUSK), ("moonMark", beyond::MOON)] {
                let at = beyond::under(star, 1.6);
                p.put(model, s.x + at.x, s.z + at.z, star.x.atan2(star.z), 1.0).solid = Solid::None;
            }
        } else if s.model != "tracks" {
            p.flats.push(Flat { at: vec2(s.x, s.z), r: 1.6, blend: 3.0, y: None });
        }
        // La cabine se déplace : elle n'est pas figée dans le décor.
        if s.model != "phoneBox" {
            p.put(s.model, s.x, s.z, yaw, s.scale).solid = if flat { Solid::None } else { Solid::Mesh };
        }
    }
    for (k, (x, z, yaw)) in PHONE_SPOTS.iter().enumerate() {
        p.spot(&format!("cabine{k}"), *x, *z, yaw.to_radians(), 0.0);
        p.clear.push((vec2(*x, *z), 2.2));
    }
    // L'anneau de la plage et celui de la grotte. Leurs pupitres sont devant, à droite, le cadran vers qui compose face à l'anneau.
    let ring = &SECRETS[id::RING_A];
    let (inner, floor) = (vec2(CAVE.x, CAVE.z - 9.0), CAVE.y);
    p.put("cave", CAVE.x, CAVE.z, 0.0, 1.0);
    p.lift(floor);
    p.put("ringGate", inner.x, inner.y, 0.0, 1.0);
    p.lift(floor);
    for (k, (at, yaw, y)) in [(vec2(ring.x, ring.z), ring.yaw.to_radians(), 0.0), (inner, 0.0, floor)].into_iter().enumerate() {
        p.spot(["anneauA", "anneauB"][k], at.x, at.y, yaw, y);
        let desk = Spot { at: vec3(at.x, 0.0, at.y), yaw }.local(4.0, 0.0, 3.4);
        p.put("ringDesk", desk.x, desk.z, yaw, 1.0).solid = Solid::Hull;
        p.lift(y);
        p.spot(&format!("pupitre{k}"), desk.x, desk.z, yaw, y);
        if k == 0 {
            p.clear.push((vec2(desk.x, desk.z), 2.0));
        }
    }
    for (x, z, s, color) in CRYSTALS {
        let t = p.below("crystals", x, 0.0, z, x + z, s);
        (t.a, t.solid) = (color, Solid::Hull);
    }
    for (k, (x, z, s)) in [(-7.5, 8.0, 1.0), (-9.5, 6.0, 0.7), (9.0, 9.5, 0.9)].into_iter().enumerate() {
        p.below(&format!("bigMushroom{k}"), x, 0.0, z, k as f32, s).solid = Solid::Bounce;
    }
    p.below("basin", 6.0, 0.1, 3.5, 0.0, 3.6).solid = Solid::None;
    let art = facing(vec2(-12.6, -1.0), Vec2::ZERO);
    p.below("caveArt", -12.6, 2.0, -1.0, art, 1.0);
    p.below("caveRope", 9.5, 9.0, -1.5, 0.0, 1.0).solid = Solid::None;
    p.below("chestBase", -3.4, 0.0, 11.2, 2.8, 1.0).solid = Solid::Hull;
    let slab = facing(vec2(-4.4, -5.2), vec2(-0.6, 0.0));
    p.below("rapStone", -4.4, 0.0, -5.2, slab, 1.0).solid = Solid::Hull;
    p.spot("dalle", CAVE.x - 4.4, CAVE.z - 5.2, slab, floor);
    // La pièce : l'anneau au fond, le mur des noms en face, un point sur un socle, et le livre d'or.
    for (model, x, z, yaw, solid) in [
        ("secretRoom", 0.0, 0.0, 0.0, Solid::Mesh),
        ("ringGate", 0.0, -4.6, 0.0, Solid::Mesh),
        ("plinth", 0.0, 1.6, 0.0, Solid::Hull),
        ("lectern", 3.3, 3.4, PI + 0.5, Solid::Hull),
    ] {
        p.put(model, ROOM.x + x, ROOM.z + z, yaw, 1.0).solid = solid;
        p.lift(ROOM.y);
    }
    p.spot("anneauC", ROOM.x, ROOM.z - 4.6, 0.0, ROOM.y);
    p.spot("point", ROOM.x, ROOM.z + 1.6, 0.0, ROOM.y);
    p.spot("livre", ROOM.x + 3.3, ROOM.z + 3.4, PI + 0.5, ROOM.y);
    p.spot("peintures", CAVE.x - 11.4, CAVE.z - 0.9, art, floor);
    p.spot("corde", CAVE.x + 9.5, CAVE.z - 1.5, 0.0, floor);
    p.spot("coffre", CAVE.x - 3.4, CAVE.z + 11.2, 2.8, floor);
    for (k, (x, z, yaw)) in STONES.iter().enumerate() {
        p.flats.push(Flat { at: vec2(*x, *z), r: 0.9, blend: 2.0, y: None });
        p.clear.push((vec2(*x, *z), 1.8));
        p.put("signStone", *x, *z, yaw.to_radians(), 1.0).solid = Solid::Hull;
        p.spot(&format!("signe{k}"), *x, *z, yaw.to_radians(), 0.0);
    }
    // Les deux bouts du tuyau.
    p.put("pipe", -101.0, -98.5, 0.0, 1.0);
    p.spot("tuyauB", -101.0, -98.5, -1.2, 0.0);
    let idol = MOUNTAIN + vec2(-3.4, -5.2);
    p.put("pedestal", idol.x, idol.y, 0.0, 1.0);
    p.spot("idole", idol.x, idol.y, 0.0, 1.06);
    for (k, (x, z)) in BLOCKS.iter().enumerate() {
        p.put("questionBlock", *x, *z, 0.0, 0.9).solid = Solid::Hull;
        p.lift(2.95);
        p.spot(&format!("bloc{k}"), *x, *z, 0.0, 2.95);
        p.clear.push((vec2(*x, *z), 1.8));
    }
    for (k, (x, z, up)) in STARS.iter().enumerate() {
        let deep = vec2(*x, *z).distance(vec2(CAVE.x, CAVE.z)) < 16.0;
        p.spot(&format!("etoile{k}"), *x, *z, 0.0, if deep { floor + up } else { *up });
        if !deep {
            p.clear.push((vec2(*x, *z), 1.2));
        }
    }
    p
}

fn inland(x: f32, z: f32) -> f32 {
    let mut sum = 0.0;
    for (bx, bz, r) in BLOBS {
        sum += ((r - vec2(x - bx, z - bz).length()) / 5.0).clamp(-40.0, 40.0).exp();
    }
    let edge = 5.0 * sum.max(1e-12).ln();
    edge + (waves(x / 21.0, z / 21.0, 3, 11) - 0.5) * 13.0
}

fn relief(x: f32, z: f32, d: f32) -> f32 {
    if d < 0.0 {
        return -7.5 * (1.0 - (d * 0.115).exp());
    }
    let mut y = 1.5 * smooth(-1.0, 9.0, d) - 1.5 * smooth(-1.0, 9.0, 0.0) + 1.9 * smooth(9.0, 26.0, d);
    y += (waves(x / 36.0, z / 36.0, 3, 23) - 0.42) * 7.0 * smooth(12.0, 34.0, d);
    let far = vec2(x, z).distance(MOUNTAIN);
    let t = 1.0 - far / 45.0;
    if t > 0.0 {
        let ridge = 1.0 - (waves(x / 13.0, z / 13.0, 3, 41) * 2.0 - 1.0).abs();
        y += (39.0 * smooth(0.0, 1.0, t) + (ridge - 0.55) * 9.0 * smooth(0.12, 0.5, t)) * smooth(2.0, 16.0, d);
    }
    let t = 1.0 - vec2(x, z).distance(PASS) / 50.0;
    if t > 0.0 {
        y += 20.0 * smooth(0.0, 0.66, t) * smooth(2.0, 20.0, d);
        for (px, pz, r, high) in PEAKS {
            let t = 1.0 - vec2(x - px, z - pz).length() / r;
            if t > 0.0 {
                let ridge = 1.0 - (waves(x / 9.0, z / 9.0, 3, 43) * 2.0 - 1.0).abs();
                y += (high * smooth(0.0, 1.0, t) + (ridge - 0.5) * 7.0 * smooth(0.1, 0.5, t)) * smooth(1.0, 9.0, d);
            }
        }
    }
    y
}

fn near_segment(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    ((a + ab * t).distance(p), t)
}

impl Default for Island {
    fn default() -> Self {
        Self::new()
    }
}

impl Island {
    pub fn new() -> Self {
        let mut plan = plan();
        let n = CELLS + 1;
        let place = |k: usize| vec2((k % n) as f32 - HALF, (k / n) as f32 - HALF);
        let coast: Vec<f32> = (0..n * n).map(|k| inland(place(k).x, place(k).y)).collect();
        let mut height: Vec<f32> = (0..n * n).map(|k| relief(place(k).x, place(k).y, coast[k])).collect();

        for f in &plan.flats {
            let y = f.y.unwrap_or_else(|| sample(&height, f.at.x, f.at.y));
            around(f.at, f.r + f.blend, |k, p| {
                let w = 1.0 - smooth(f.r, f.r + f.blend, p.distance(f.at));
                height[k] = mix(height[k], y, w * smooth(-2.0, 2.0, coast[k]));
            });
        }
        // Le lac, creusé une fois le terrain aplani. Côté mer, une berge le retient : la plage est plus basse que lui.
        for k in 0..n * n {
            let far = place(k).distance(LAKE);
            let d = LAKE_R - far + (waves(place(k).x / 7.0, place(k).y / 7.0, 2, 5) - 0.5) * 5.0;
            let bank = 1.0 - smooth(2.0, 14.0, -d);
            height[k] = mix(height[k], height[k].min(LAKE_Y + 0.45), bank);
            height[k] = height[k].max(LAKE_Y + 0.55 - 0.5 * (far - LAKE_EDGE - 1.5).max(0.0));
            height[k] = mix(height[k], LAKE_Y - 3.0, smooth(-1.5, 5.0, d));
        }
        // Les chemins suivent une pente douce, et le terrain suit les chemins.
        for path in &plan.paths {
            let mut line: Vec<f32> = path.points.iter().map(|p| sample(&height, p.x, p.y)).collect();
            let last = line.len() - 1;
            // La piste de luge descend d'une pente égale, et le circuit n'a de bosse que la sienne.
            for _ in 0..if path.kind == Way::Road { 14 } else { 220 } {
                let was = line.clone();
                for k in 1..last {
                    line[k] = (was[k - 1] + was[k] * 2.0 + was[k + 1]) / 4.0;
                }
                if path.kind == Way::Race {
                    line[0] = (was[last - 1] + was[0] * 2.0 + was[1]) / 4.0;
                    line[last] = line[0];
                }
            }
            if path.kind == Way::Race {
                let step = path.points[0].distance(path.points[1]);
                line.iter_mut().enumerate().for_each(|(k, y)| *y += track::hump(k as f32 * step));
            }
            let half = path.width / 2.0;
            let mut best: HashMap<usize, (f32, f32)> = HashMap::new();
            for (k, pair) in path.points.windows(2).enumerate() {
                around((pair[0] + pair[1]) / 2.0, half + 6.0, |c, p| {
                    let (d, t) = near_segment(p, pair[0], pair[1]);
                    let y = mix(line[k], line[k + 1], t);
                    let e = best.entry(c).or_insert((f32::MAX, 0.0));
                    if d < e.0 {
                        *e = (d, y);
                    }
                });
            }
            for (c, (d, y)) in best {
                height[c] = mix(height[c], y, 1.0 - smooth(half + 0.4, half + 4.2, d));
            }
        }

        let mut island = Island {
            height,
            coast,
            things: vec![],
            spots: HashMap::new(),
            paths: vec![],
            zones: vec![
                Zone { name: "Le Bouton d'Or", at: CASINO, radius: 12.5 },
                Zone { name: "La Place du village", at: Vec2::ZERO, radius: 22.0 },
                Zone { name: "Le Port", at: vec2(6.0, 74.0), radius: 24.0 },
                Zone { name: "Le Phare", at: vec2(100.0, 81.0), radius: 18.0 },
                Zone { name: "La Ferme d'Odile", at: vec2(72.0, 8.0), radius: 32.0 },
                Zone { name: "Le Moulin", at: vec2(64.0, -48.0), radius: 19.0 },
                Zone { name: "La Clairière aux champignons", at: vec2(10.0, -80.0), radius: 14.0 },
                Zone { name: "La Colline qui ronfle", at: vec2(30.0, -98.0), radius: 16.0 },
                Zone { name: "Le Parc de jeux", at: PARK, radius: 13.0 },
                Zone { name: "Le Col enneigé", at: PASS, radius: 32.0 },
                Zone { name: "Les Ruines du sommet", at: MOUNTAIN, radius: 15.0 },
                Zone { name: "La Montagne", at: MOUNTAIN, radius: 42.0 },
                Zone { name: "Le Lac de l'oie", at: LAKE, radius: 19.0 },
                Zone { name: "Le Terrain de ballon", at: vec2(-40.0, 33.0), radius: 18.0 },
                Zone { name: "Le Vieux Fort", at: vec2(-96.0, 43.0), radius: 17.0 },
                Zone { name: "L'Îlot au trésor", at: vec2(-72.0, 116.0), radius: 20.0 },
                Zone { name: "L'Îlot du Sphinx", at: vec2(152.0, 22.0), radius: 20.0 },
                Zone { name: "L'Îlot du souvenir", at: vec2(58.0, 136.0), radius: 18.0 },
                Zone { name: "Le Bois du nord", at: vec2(-8.0, -84.0), radius: 46.0 },
                Zone { name: "Le Village", at: Vec2::ZERO, radius: 60.0 },
                // Toujours les deux dernières : on n'y est que sous terre.
                Zone { name: "Une pièce qui n'existe pas", at: vec2(ROOM.x, ROOM.z), radius: 12.0 },
                Zone { name: "La Grotte oubliée", at: vec2(CAVE.x, CAVE.z), radius: 17.0 },
            ],
            shape: vec![],
            ways: vec![],
            snow: vec![],
            run: vec![],
            chute: vec![],
            stairs: [Vec3::ZERO; 2],
            rests: vec![],
            wild: vec![],
            lift: Lift::default(),
            track: Track::default(),
        };
        for (name, at, yaw, up) in &plan.spots {
            // Ce qui est sous terre donne sa vraie hauteur.
            let y = if *up < DEEP { 0.0 } else { island.ground(at.x, at.y).max(-0.4) };
            island.spots.insert(name.clone(), Spot { at: vec3(at.x, y + up, at.y), yaw: *yaw });
        }
        for (mut t, lift) in std::mem::take(&mut plan.things) {
            t.at.y = if ["buoy", "ardoise:requin"].contains(&&*t.model) || t.model.starts_with("jetee") || lift < DEEP {
                0.0
            } else {
                island.ground(t.at.x, t.at.z)
            } + lift;
            island.things.push(t);
        }
        island.paths = std::mem::take(&mut plan.paths);
        island.track = Track::new(|x, z| island.ground(x, z));
        if let Some(run) = island.paths.iter().find(|p| p.kind == Way::Sled) {
            island.run = run.points.iter().map(|p| vec3(p.x, island.ground(p.x, p.y), p.y)).collect();
        }
        let slide = island.spot("toboggan");
        island.chute = CHUTE.iter().map(|(y, z)| slide.local(0.0, *y, *z)).collect();
        // Juste au-dessus du nez de chaque marche.
        island.stairs = [slide.local(0.0, 0.0, -4.47), slide.local(0.0, 3.72, -0.86)];
        island.hoist();
        island.race();
        island.seat();
        beyond::furnish(&mut island);
        island.freeze();
        let wood = island.plant(&plan);
        island.paths.append(&mut plan.late);
        island.paint(&wood);
        island
    }

    /// Les gares et les pylônes : leur hauteur dépend du terrain.
    fn hoist(&mut self) {
        self.lift = Lift::new(|p| self.ground(p.x, p.y), |p| self.path_distance(p));
        let mut put = |model: &str, at: Vec3, yaw: f32, scale: f32, solid: Solid| {
            self.things.push(Thing { model: model.into(), at, yaw, scale, a: 0xffffff, b: 0xffffff, solid, far: 420.0 });
        };
        for (k, s) in lift::STATIONS.into_iter().enumerate() {
            let (at, yaw) = (vec3(s.x, sample(&self.height, s.x, s.y), s.y), Lift::heading(k));
            put("liftStation", at, yaw, 1.0, Solid::Mesh);
            if k != 1 {
                let hub = Spot { at, yaw }.local(0.0, lift::DECK, -lift::WHEEL);
                put("liftDrive", hub, yaw, 1.0, Solid::Hull);
            }
        }
        for p in &self.lift.pylons {
            put("liftMast", p.at, p.yaw, p.tall / lift::MAST, Solid::Mesh);
            put("liftHead", p.at + Vec3::Y * p.tall, p.yaw, 1.0, Solid::None);
        }
    }

    /// Ce qui borde le circuit : le portique, le paddock, la tribune, les pneus et les plaques de turbo.
    fn race(&mut self) {
        let track = &self.track;
        let mut put = |model: &str, spot: Spot, up: f32, solid: Solid| {
            let at = vec3(spot.at.x, sample(&self.height, spot.at.x, spot.at.z) + up, spot.at.z);
            self.things.push(Thing { model: model.into(), at, yaw: spot.yaw, scale: 1.0, a: 0xffffff, b: 0xffffff, solid, far: 260.0 });
        };
        put("gantry", track.at_line(), 0.0, Solid::Mesh);
        put("paddock", track::paddock(), 0.0, Solid::Mesh);
        put("bleachers", Spot { at: vec3(55.9, 0.0, -0.1), yaw: -PI / 2.0 }, 0.0, Solid::Mesh);
        for (s, side) in track::PADS {
            put("turboPad", track.beside(s, side), 0.03, Solid::None);
        }
        // À l'extérieur des quatre grands virages, pour ceux qui freinent trop tard.
        let edge = track::WIDTH / 2.0;
        for bend in track::CORNERS {
            for k in [-1.0, 0.0, 1.0] {
                put("tyreWall", track.beside(bend + k * 3.6, -edge - 1.1), 0.0, Solid::Hull);
            }
            let sign = track.beside(bend, -edge - 2.6);
            put("chevrons", Spot { yaw: sign.yaw - PI / 2.0, ..sign }, 0.0, Solid::Hull);
        }
    }

    /// Tout ce sur quoi on peut s'asseoir ou s'allonger.
    fn seat(&mut self) {
        for t in &self.things {
            let spot = Spot { at: t.at, yaw: t.yaw };
            let mut rest = |x: f32, y: f32, z: f32, turn: f32, kind: Repose| {
                self.rests.push(Rest { at: spot.local(x, y, z), yaw: t.yaw + turn, kind });
            };
            match t.model.as_str() {
                "bench" => [-0.32, 0.32].into_iter().for_each(|x| rest(x, 0.13 * t.scale, 0.02, 0.0, Repose::Bench)),
                "chair" => rest(0.0, 0.45, 0.02, 0.0, Repose::Bench),
                "deckchair" => rest(0.0, 0.42, 0.1, 0.0, Repose::Deck),
                "beachNest" => {
                    rest(1.25, 0.04, 0.35, 0.2, Repose::Towel);
                    rest(-1.3, 0.04, 0.5, -0.14, Repose::Towel);
                }
                "picnic" => {
                    rest(-0.55, 0.05, 0.75, PI * 0.8, Repose::Ground);
                    rest(0.75, 0.05, -0.65, -0.6, Repose::Ground);
                }
                _ => {}
            }
        }
    }

    /// La hauteur du sol.
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        sample(&self.height, x, z)
    }
    /// Mètres vers l'intérieur des terres.
    pub fn inland(&self, x: f32, z: f32) -> f32 {
        sample(&self.coast, x, z)
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = 0.6;
        let (dx, dz) = (self.ground(x + e, z) - self.ground(x - e, z), self.ground(x, z + e) - self.ground(x, z - e));
        vec3(-dx, 2.0 * e, -dz).normalize()
    }
    /// Le niveau de l'eau à cet endroit, s'il y en a.
    pub fn water(&self, x: f32, z: f32) -> Option<f32> {
        let y = self.ground(x, z);
        if vec2(x, z).distance(LAKE) < LAKE_EDGE {
            return (y < LAKE_Y).then_some(LAKE_Y);
        }
        (y < 0.0).then_some(0.0)
    }
    /// Ni pente, ni neige, ni eau : quelque chose peut y pousser.
    fn soil_like(&self, p: Vec2) -> bool {
        self.normal(p.x, p.y).y > 0.86 && self.snow_at(p.x, p.y) < 0.2 && self.water(p.x, p.y).is_none()
    }
    /// Ce que l'on retourne en creusant ici ; rien sur un chemin, dans l'eau ou dans la roche.
    pub fn soil(&self, x: f32, z: f32) -> Option<Soil> {
        if x.abs().max(z.abs()) > HALF - 2.0 || self.water(x, z).is_some() || self.normal(x, z).y < 0.8 {
            return None;
        }
        let k = map_index(vec2(x, z));
        let ([road, _, rock, cobbles], [_, sand, ..]) = (self.ways[k], self.shape[k]);
        match () {
            _ if road > 0.45 || cobbles > 0.45 || rock > 0.5 => None,
            _ if self.snow[k] > 0.35 => Some(Soil::Snow),
            _ if sand > 0.5 => Some(Soil::Sand),
            _ => Some(Soil::Grass),
        }
    }
    pub fn heights(&self) -> &[f32] {
        &self.height
    }
    /// L'épaisseur de neige, de 0 à 1.
    pub fn snow_at(&self, x: f32, z: f32) -> f32 {
        sample_map(&self.snow, vec2(x, z))
    }
    /// On glisse sur l'étang gelé.
    pub fn icy(&self, x: f32, z: f32) -> bool {
        vec2(x, z).distance(POND) < POND_R - 0.4
    }
    pub fn spot(&self, name: &str) -> Spot {
        *self.spots.get(name).unwrap_or_else(|| panic!("lieu inconnu : {name}"))
    }
    /// Un lieu numéroté. Le numéro vient souvent du réseau : s'il ne veut rien dire, on se rabat sur le centre de l'île
    /// plutôt que d'arrêter le jeu.
    pub fn nth(&self, name: &str, k: u8) -> Spot {
        self.spots.get(&format!("{name}{k}")).copied().unwrap_or(Spot { at: Vec3::ZERO, yaw: 0.0 })
    }
    pub fn zone(&self, at: Vec3) -> Option<&Zone> {
        if beyond::in_rush(at) {
            return None;
        }
        if beyond::in_room(at) {
            return Some(&beyond::LATER);
        }
        let (above, below) = self.zones.split_at(self.zones.len() - 2);
        if at.y < DEEP { below } else { above }.iter().find(|z| z.at.distance(vec2(at.x, at.z)) < z.radius)
    }
    /// Distance au bord du chemin le plus proche ; négative dessus.
    pub fn path_distance(&self, p: Vec2) -> f32 {
        self.paths
            .iter()
            .map(|path| path.points.windows(2).map(|s| near_segment(p, s[0], s[1]).0).fold(f32::MAX, f32::min) - path.width / 2.0)
            .fold(f32::MAX, f32::min)
    }

    /// La neige : au col, sur les hauteurs et le long de la piste de luge.
    fn freeze(&mut self) {
        self.snow = (0..MAP * MAP)
            .map(|k| {
                let p = map_point(k);
                let y = self.ground(p.x, p.y);
                if y < 0.6 {
                    return 0.0;
                }
                let edge = (waves(p.x / 9.0, p.y / 9.0, 3, 87) - 0.5) * 9.0;
                let pass = (1.0 - smooth(28.0, 40.0, p.distance(PASS) + edge)) * smooth(9.0, 16.0, y + edge * 0.5);
                // Autour de la pierre noire, la neige n'ose pas tenir.
                let stone = &SECRETS[id::MONOLITH];
                let bare = smooth(4.2, 6.6, p.distance(vec2(stone.x, stone.z)) + edge * 0.15);
                pass.max(smooth(26.0, 33.0, y + edge * 0.6)) * bare
            })
            .collect();
        for path in self.paths.iter().filter(|p| p.kind == Way::Sled) {
            for s in &path.points {
                splat(&mut self.snow, *s, 6.0, 0.9);
            }
        }
    }

    /// Arbres, buissons, fleurs et rochers. Rend la densité du sous-bois.
    fn plant(&mut self, plan: &Plan) -> Vec<f32> {
        let mut dice = Dice::new(7);
        let mut wood = vec![0.0_f32; MAP * MAP];
        // Une grille des chemins évite de tout reparcourir pour chaque plante.
        let near_path = |s: &Self, p: Vec2| s.path_distance(p);
        let free = |p: Vec2, r: f32| plan.clear.iter().all(|(c, k)| c.distance(p) > k + r);
        let built = |p: Vec2| plan.built.iter().any(|(c, k)| c.distance(p) < *k);

        let step = 4.7;
        let n = (2.0 * HALF / step) as i32;
        for j in 0..n {
            for i in 0..n {
                let p = vec2(-HALF + (i as f32 + dice.next()) * step, -HALF + (j as f32 + dice.next()) * step);
                // Tous les dés d'un coup : ce que l'on bâtit ici ne déplace pas la forêt de là-bas.
                let (roll, kind, size, turn, gold) = (dice.next(), dice.next(), dice.next(), dice.next() * TAU, dice.next());
                let d = self.inland(p.x, p.y);
                if d < 7.0 || self.water(p.x, p.y).is_some() {
                    continue;
                }
                let y = self.ground(p.x, p.y);
                let grove = waves(p.x / 27.0, p.y / 27.0, 2, 61);
                let north = smooth(-46.0, -62.0, p.y);
                let town = 1.0 - smooth(46.0, 60.0, p.length());
                let farm = 1.0 - smooth(24.0, 40.0, p.distance(vec2(72.0, 8.0)));
                let mut dens = 0.05 + 0.55 * smooth(0.54, 0.7, grove) + 0.66 * north;
                dens *= (1.0 - town * 0.9) * (1.0 - farm * 0.92);
                if y > 14.0 {
                    dens *= 1.0 - smooth(20.0, 33.0, y) * 0.75;
                }
                if roll > dens || self.normal(p.x, p.y).y < 0.74 || !free(p, 1.2) || near_path(self, p) < 1.7 {
                    continue;
                }
                let s = 4.0 + size * 1.5;
                let pine = y > 11.0 || (north > 0.3 && kind < 0.5) || kind < 0.16;
                let red = gold < 0.07 + 0.3 * smooth(0.55, 0.75, waves(p.x / 40.0, p.y / 40.0, 2, 77));
                let (kin, shapes, tones) = match (pine, kind > 0.78, red) {
                    (true, ..) => ("pine", 2, PINE),
                    (_, true, false) => ("birch", 2, BIRCH),
                    (_, true, true) => ("birch", 2, BIRCH_GOLD),
                    (_, false, false) => ("oak", 3, OAK),
                    (_, false, true) => ("oak", 3, OAK_RED),
                };
                let v = (kind * 97.0) as usize % shapes;
                let (trunk, crown) = (format!("{kin}Trunk{v}"), format!("{kin}{v}"));
                let at = vec3(p.x, y - 0.12, p.y);
                let tone = tones[(size * 2.99) as usize];
                // Rien ne pousse en équilibre sur une crête.
                if [(5.0, 0.0), (-5.0, 0.0), (0.0, 5.0), (0.0, -5.0)].iter().map(|(x, z)| y - self.ground(p.x + x, p.y + z)).sum::<f32>()
                    > 8.0
                    || built(p)
                {
                    continue;
                }
                self.things.push(Thing {
                    model: trunk,
                    at,
                    yaw: turn,
                    scale: s,
                    a: 0xffffff,
                    b: 0xffffff,
                    solid: Solid::Post(0.085 * s, 1.2 * s),
                    far: 240.0,
                });
                self.things.push(Thing { model: crown, at, yaw: turn, scale: s, a: tone, b: 0xffffff, solid: Solid::None, far: 420.0 });
                splat(&mut wood, p, 4.5, 0.8);
            }
        }

        let step = 3.6;
        let n = (2.0 * HALF / step) as i32;
        for j in 0..n {
            for i in 0..n {
                let p = vec2(-HALF + (i as f32 + dice.next()) * step, -HALF + (j as f32 + dice.next()) * step);
                let (roll, kind, size, turn) = (dice.next(), dice.next(), dice.next(), dice.next() * TAU);
                let d = self.inland(p.x, p.y);
                if !(-9.0..).contains(&d) || self.water(p.x, p.y).is_some_and(|w| w > 1.0) {
                    continue;
                }
                let y = self.ground(p.x, p.y);
                let put = |model: String, scale: f32, solid: Solid, far: f32, sink: f32| Thing {
                    model,
                    at: vec3(p.x, y - sink, p.y),
                    yaw: turn,
                    scale,
                    a: 0xffffff,
                    b: 0xffffff,
                    solid,
                    far,
                };
                if d < 5.0 {
                    let thing = match () {
                        _ if d < -2.0 && roll < 0.05 => {
                            put(format!("seaRock{}", (kind * 2.0) as usize), 3.0 + size * 4.0, Solid::Hull, 260.0, 0.3)
                        }
                        _ if d > 0.5 && roll < 0.05 => put("shells".into(), 3.0 + size * 2.0, Solid::None, 50.0, 0.0),
                        _ if d > 0.5 && roll < 0.075 => {
                            put(format!("rock{}", (kind * 3.0) as usize), 2.0 + size * 3.0, Solid::Hull, 160.0, 0.15)
                        }
                        _ => continue,
                    };
                    if near_path(self, p) > 2.5 && free(p, 0.5) && !built(p) {
                        self.things.push(thing);
                    }
                    continue;
                }
                let snowy = self.snow_at(p.x, p.y) > 0.3;
                let steep = self.normal(p.x, p.y).y < 0.8;
                let shade = sample_map(&wood, p);
                let thing = if steep {
                    if self.normal(p.x, p.y).y < 0.62 {
                        continue;
                    }
                    if roll < 0.13 {
                        put(format!("rock{}", (kind * 3.0) as usize), 3.0 + size * 4.5, Solid::Hull, 260.0, 0.5)
                    } else {
                        continue;
                    }
                } else if snowy {
                    match (kind * 100.0) as u32 {
                        _ if roll > 0.07 => continue,
                        0..40 => put(format!("bush{}", (size * 2.0) as usize), 2.6 + size, Solid::None, 160.0, 0.1),
                        _ => put(format!("rock{}", (size * 3.0) as usize), 1.8 + size * 2.4, Solid::Hull, 160.0, 0.25),
                    }
                } else if shade > 0.35 {
                    match (kind * 100.0) as u32 {
                        _ if roll > 0.34 => continue,
                        0..38 => put("fern".into(), 3.4 + size * 1.6, Solid::None, 60.0, 0.0),
                        38..52 => put(format!("shroom{}", (size * SHROOMS as f32) as usize), 1.0 + roll, Solid::None, 70.0, 0.0),
                        52..68 => put(format!("bush{}", (size * 2.0) as usize), 3.0 + size, Solid::None, 160.0, 0.1),
                        68..76 => put("stump".into(), 3.4, Solid::Hull, 80.0, 0.0),
                        76..88 => put(format!("rock{}", (size * 3.0) as usize), 1.8 + size * 2.4, Solid::Hull, 160.0, 0.2),
                        _ => put(format!("flowers{}", (size * 6.0) as usize), 3.4, Solid::None, 60.0, 0.0),
                    }
                } else {
                    match (kind * 100.0) as u32 {
                        _ if roll > 0.17 => continue,
                        0..58 => put(format!("flowers{}", (size * 6.0) as usize), 3.0 + size, Solid::None, 70.0, 0.0),
                        58..86 => put(format!("bush{}", (size * 2.0) as usize), 2.8 + size, Solid::None, 160.0, 0.1),
                        _ => put(format!("rock{}", (size * 3.0) as usize), 1.6 + size * 2.0, Solid::Hull, 160.0, 0.2),
                    }
                };
                let mut thing = thing;
                if thing.model.starts_with("bush") {
                    thing.a = BUSH[(size * 2.99) as usize];
                } else if thing.model == "fern" {
                    thing.a = FERN;
                }
                // Un gros rocher déborde de son point : il se tient d'autant plus loin des chemins.
                let room = if thing.solid == Solid::None { 0.4 } else { (thing.scale * 0.55).max(1.4) };
                if near_path(self, p) < room || !free(p, 0.4) || built(p) {
                    continue;
                }
                if thing.model.starts_with("bush") {
                    self.wild.push(Wild { at: thing.at, kind: Growth::Berries, thing: self.things.len() });
                    self.things.push(Thing { model: format!("berries{}", (size * 4.0) as usize), a: 0xffffff, ..thing.clone() });
                } else if let Some(k) = thing.model.strip_prefix("shroom").and_then(|k| k.parse().ok()) {
                    self.wild.push(Wild { at: thing.at, kind: Growth::Shroom(k), thing: self.things.len() });
                }
                self.things.push(thing);
            }
        }
        // Le hasard est chiche en champignons : chaque espèce a ses coins, plutôt à l'ombre.
        let mut dice = Dice::new(71);
        let mut left = [9_u32; SHROOMS];
        for _ in 0..6000 {
            let p = vec2(dice.range(-HALF, HALF), dice.range(-HALF, HALF));
            let (k, turn, size) = (dice.index(SHROOMS), dice.next() * TAU, dice.range(1.0, 1.35));
            let dry = self.inland(p.x, p.y) > 7.0 && self.soil_like(p);
            if left[k] == 0 || !dry || sample_map(&wood, p) < 0.12 || near_path(self, p) < 0.8 || !free(p, 0.5) || built(p) {
                continue;
            }
            left[k] -= 1;
            let at = vec3(p.x, self.ground(p.x, p.y), p.y);
            self.wild.push(Wild { at, kind: Growth::Shroom(k as u8), thing: self.things.len() });
            let model = format!("shroom{k}");
            self.things.push(Thing { model, at, yaw: turn, scale: size, a: 0xffffff, b: 0xffffff, solid: Solid::None, far: 70.0 });
        }
        // Les roseaux et les nénuphars du lac.
        for k in 0..26 {
            let a = k as f32 / 26.0 * TAU + dice.next() * 0.2;
            let r = LAKE_R - 1.0 + dice.next() * 1.5;
            let p = LAKE + vec2(a.sin(), a.cos()) * r;
            let y = self.ground(p.x, p.y);
            if (LAKE_Y - 0.9..LAKE_Y + 0.3).contains(&y) {
                self.things.push(Thing {
                    model: "reeds".into(),
                    at: vec3(p.x, y, p.y),
                    yaw: a,
                    scale: 2.8,
                    a: 0xffffff,
                    b: 0xffffff,
                    solid: Solid::None,
                    far: 120.0,
                });
            }
            if k % 4 == 0 {
                let q = LAKE + vec2(a.cos(), a.sin()) * (3.0 + dice.next() * 6.0);
                self.things.push(Thing {
                    model: "lilypads".into(),
                    at: vec3(q.x, LAKE_Y - 0.12, q.y),
                    yaw: a,
                    scale: 3.2,
                    a: 0xffffff,
                    b: 0xffffff,
                    solid: Solid::None,
                    far: 120.0,
                });
            }
        }
        wood
    }

    /// Les cartes que lit la carte graphique pour peindre le sol.
    fn paint(&mut self, wood: &[f32]) {
        self.shape = (0..MAP * MAP)
            .map(|k| {
                let p = map_point(k);
                let d = self.inland(p.x, p.y);
                let y = self.ground(p.x, p.y);
                // Le lac : combien de mètres d'eau devant la rive, à peu près.
                let lake = if p.distance(LAKE) < LAKE_EDGE { (LAKE_Y - y) * 1.6 } else { -9.0 };
                let sand = (1.0 - smooth(4.0, 10.0, d)) * (1.0 - smooth(4.0, 7.0, y));
                [d, sand.max(smooth(-0.9, 0.4, lake)), lake, wood[k].min(1.0)]
            })
            .collect();
        let mut ways = vec![[0.0_f32; 4]; MAP * MAP];
        let scale = MAP as f32 / (2.0 * HALF);
        let mut brush = |at: Vec2, reach: f32, f: &mut dyn FnMut(&mut [f32; 4], Vec2)| {
            let lo = ((at - reach + HALF) * scale).floor().max(Vec2::ZERO);
            let hi = ((at + reach + HALF) * scale).ceil().min(Vec2::splat(MAP as f32 - 1.0));
            for j in lo.y as usize..=hi.y as usize {
                for i in lo.x as usize..=hi.x as usize {
                    f(&mut ways[j * MAP + i], map_point(j * MAP + i));
                }
            }
        };
        for path in self.paths.iter().filter(|p| p.kind != Way::Sled) {
            let half = path.width / 2.0;
            for s in path.points.windows(2) {
                brush((s[0] + s[1]) / 2.0, half + 4.0, &mut |w, p| {
                    let d = near_segment(p, s[0], s[1]).0;
                    w[0] = w[0].max(1.0 - smooth(half - 1.0, half + 1.0, d));
                    // Pavé près du village, en terre battue ailleurs.
                    w[3] = w[3].max((1.0 - smooth(half, half + 2.0, d)) * (1.0 - smooth(38.0, 46.0, p.length())));
                });
            }
        }
        brush(Vec2::ZERO, 18.0, &mut |w, p| {
            w[0] = w[0].max(1.0 - smooth(13.5, 15.5, p.length()));
            w[3] = w[3].max(1.0 - smooth(15.0, 17.0, p.length()));
        });
        // Rien ne pousse à travers le plancher du casino.
        brush(CASINO, 10.0, &mut |w, p| w[1] = w[1].max(1.0 - smooth(8.7, 9.6, p.distance(CASINO))));
        for (name, spot) in &self.spots {
            let (r, k) = match name.as_str() {
                n if n.starts_with("porte") => (2.6, 0.8),
                // Au paddock, l'herbe a renoncé.
                n if n.starts_with("kart") => (3.4, 1.0),
                "bac" | "toboggan" | "balancoire" | "tourniquet" => (4.6, 0.9),
                "goûter" => (3.0, 0.9),
                "tarte" | "campement" | "epee" | "canon" | "clairiere" | "mairie" | "marche" | "forge" | "bibliotheque" | "estrade" => {
                    (5.0, 0.7)
                }
                "ruines" | "phare" | "moulin" => (8.0, 0.55),
                "enclos" => (9.0, 0.35),
                _ => continue,
            };
            let at = vec2(spot.at.x, spot.at.z);
            brush(at, r + 1.0, &mut |w, p| w[1] = w[1].max((1.0 - smooth(r * 0.3, r, p.distance(at))) * k));
        }
        for (k, w) in ways.iter_mut().enumerate() {
            let p = map_point(k);
            let steep = 1.0 - self.normal(p.x, p.y).y;
            w[2] = smooth(0.2, 0.34, steep + (waves(p.x / 5.0, p.y / 5.0, 2, 3) - 0.5) * 0.1) * smooth(-1.0, 2.0, self.inland(p.x, p.y));
        }
        self.ways = ways;
    }
}

fn map_point(k: usize) -> Vec2 {
    let s = 2.0 * HALF / MAP as f32;
    vec2(((k % MAP) as f32 + 0.5) * s - HALF, ((k / MAP) as f32 + 0.5) * s - HALF)
}

fn map_index(p: Vec2) -> usize {
    let q = (p + HALF) * MAP as f32 / (2.0 * HALF);
    let (i, j) = ((q.x as usize).min(MAP - 1), (q.y as usize).min(MAP - 1));
    j * MAP + i
}

fn sample_map(map: &[f32], p: Vec2) -> f32 {
    map[map_index(p)]
}

fn splat(map: &mut [f32], p: Vec2, r: f32, k: f32) {
    let scale = MAP as f32 / (2.0 * HALF);
    let lo = ((p - r + HALF) * scale).max(Vec2::ZERO);
    let hi = ((p + r + HALF) * scale).min(Vec2::splat(MAP as f32 - 1.0));
    for j in lo.y as usize..=hi.y as usize {
        for i in lo.x as usize..=hi.x as usize {
            let d = map_point(j * MAP + i).distance(p);
            map[j * MAP + i] = (map[j * MAP + i] + k * (1.0 - smooth(r * 0.2, r, d))).min(1.0);
        }
    }
}

/// Visite les mailles du relief autour d'un point.
fn around(at: Vec2, r: f32, mut f: impl FnMut(usize, Vec2)) {
    let lo = (at - r + HALF).floor().max(Vec2::ZERO);
    let hi = (at + r + HALF).ceil().min(Vec2::splat(CELLS as f32));
    for j in lo.y as usize..=hi.y as usize {
        for i in lo.x as usize..=hi.x as usize {
            f(j * (CELLS + 1) + i, vec2(i as f32 - HALF, j as f32 - HALF));
        }
    }
}

/// Lecture d'une grille d'un mètre, sur les mêmes triangles que la physique et l'image.
fn sample(grid: &[f32], x: f32, z: f32) -> f32 {
    let u = (x + HALF).clamp(0.0, CELLS as f32 - 0.001);
    let v = (z + HALF).clamp(0.0, CELLS as f32 - 0.001);
    let (i, j) = (u as usize, v as usize);
    let (fu, fv) = (u - i as f32, v - j as f32);
    let at = |a: usize, b: usize| grid[b * (CELLS + 1) + a];
    if fu + fv <= 1.0 {
        let o = at(i, j);
        o + (at(i + 1, j) - o) * fu + (at(i, j + 1) - o) * fv
    } else {
        let o = at(i + 1, j + 1);
        o + (at(i, j + 1) - o) * (1.0 - fu) + (at(i + 1, j) - o) * (1.0 - fv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_island_is_livable() {
        let island = Island::new();
        assert!((island.ground(0.0, 0.0) - 3.4).abs() < 0.2);
        assert!(island.ground(190.0, 190.0) < -5.0);
        // On peut poser le pied partout où il se passe quelque chose.
        let mut bad = vec![];
        for (name, s) in &island.spots {
            if ["ponton", "barque", "plongeoir", "lac", "etoile6"].contains(&name.as_str()) || s.at.y < DEEP {
                continue;
            }
            if island.water(s.at.x, s.at.z).is_some() {
                bad.push(format!("{name} est dans l'eau ({})", island.inland(s.at.x, s.at.z)));
            }
            // Rien de solide ne recouvre un clin d'œil, une étoile ou un bloc.
            if ["secret", "etoile", "bloc", "cabine", "anneau", "tuyau", "signe", "pupitre"].iter().any(|p| name.starts_with(p)) {
                if island.normal(s.at.x, s.at.z).y < 0.85 {
                    bad.push(format!("{name} est en pente"));
                }
                for t in island.things.iter().filter(|t| t.solid != Solid::None && t.at.y > DEEP) {
                    let d = vec2(t.at.x - s.at.x, t.at.z - s.at.z).length();
                    let m = crate::models::models().get(&t.model);
                    let r = (m.hi.x - m.lo.x).min(m.hi.z - m.lo.z) * 0.5 * t.scale;
                    if d > 0.2 && d < r + 0.7 {
                        bad.push(format!("{name} touche {} (à {d:.1} m)", t.model));
                    }
                }
            }
        }
        for path in &island.paths {
            for p in &path.points {
                if island.normal(p.x, p.y).y < 0.72 {
                    bad.push(format!("chemin trop raide en {p}"));
                }
            }
        }
        bad.sort();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(island.water(LAKE.x, LAKE.y).is_some());
    }

    #[test]
    fn the_lake_stays_in_its_bed() {
        let island = Island::new();
        for k in 0..360 {
            let a = (k as f32).to_radians();
            for r in [LAKE_EDGE - 1.0, LAKE_EDGE, LAKE_EDGE + 1.0] {
                let p = LAKE + vec2(a.sin(), a.cos()) * r;
                assert!(island.ground(p.x, p.y) > LAKE_Y + 0.1, "le lac déborde en {p} : {}", island.ground(p.x, p.y));
            }
        }
    }

    #[test]
    fn there_is_somewhere_to_sit_and_something_to_nibble() {
        let island = Island::new();
        for kind in [Repose::Bench, Repose::Ground, Repose::Deck, Repose::Towel] {
            assert!(island.rests.iter().any(|r| r.kind == kind), "{kind:?}");
        }
        assert!(island.rests.len() < 256);
        for r in &island.rests {
            assert!(island.water(r.at.x, r.at.z).is_none(), "{r:?} est dans l'eau");
        }
        let count = |kind| island.wild.iter().filter(|w| w.kind == kind).count();
        assert!(count(Growth::Berries) > 40, "{} buissons à baies", count(Growth::Berries));
        for k in 0..SHROOMS as u8 {
            assert!(count(Growth::Shroom(k)) > 4, "champignon {k} : {}", count(Growth::Shroom(k)));
        }
        assert!(island.wild.len() < 1000);
        for w in &island.wild {
            let model = &island.things[w.thing].model;
            assert!(model.starts_with("berries") || model.starts_with("shroom"), "{model}");
        }
    }

    #[test]
    fn every_bicycle_has_room() {
        let island = Island::new();
        let scene = crate::Scene::new(&island);
        let mut bad = vec![];
        for (k, (x, z, yaw)) in BIKES.into_iter().enumerate() {
            if island.normal(x, z).y < 0.93 || island.water(x, z).is_some() {
                bad.push(format!("le vélo {k} est en pente ou dans l'eau : {}", island.normal(x, z)));
            }
            for f in [-0.6, 0.0, 0.6] {
                let (x, z) = (x + yaw.sin() * f, z + yaw.cos() * f);
                let p = vec3(x, island.ground(x, z), z);
                if !scene.free(p, Default::default()) || (scene.floor(p).unwrap() - p.y).abs() > 0.1 {
                    bad.push(format!("le vélo {k} touche quelque chose en {p}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_spade_knows_soft_ground() {
        let island = Island::new();
        assert_eq!(island.soil(0.0, 8.0), None, "on ne creuse pas la place");
        assert_eq!(island.soil(LAKE.x, LAKE.y), None);
        assert_eq!(island.soil(-25.0, 25.0), Some(Soil::Grass));
        assert_eq!(island.soil(-41.0, 60.0), Some(Soil::Sand));
        assert_eq!(island.soil(PASS.x + 8.0, PASS.y), Some(Soil::Snow));
    }

    #[test]
    fn every_model_exists() {
        let all = crate::models::models();
        for t in Island::new().things {
            assert!(all.has(&t.model), "{}", t.model);
        }
    }
}
