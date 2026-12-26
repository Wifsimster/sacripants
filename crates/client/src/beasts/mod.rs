//! La ménagerie : moutons, vache, poules, oie, canards, et de plus sauvages, mouettes et lapin. L'hôte dit où est la bête et vers où elle va ; ce qu'elle fait
//! de ses pattes, de ses ailes et de sa tête se décide ici, chez chacun.
//!
//! `body` range les pièces d'après une posture, `herd` et `fowl` écrivent les postures. D'une occupation à l'autre, on fond la
//! posture que l'on quitte dans celle que l'on prend. Les chats ont leur propre module : l'hôte connaît leur humeur.

mod body;
mod fowl;
mod herd;

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{BodyId, Hat, Item, PlayerId};
use world::noise::{hash, mix, smooth};

use crate::cast::{Body, Crowd};
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::party::Party;
use crate::rig::{Figure, Stance, hat_fit};
use crate::stroll::Hero;
use body::{Frame, Gait, Part, Skeleton, rig, skeleton};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sheep,
    Cow,
    Hen,
    Goose,
    Duck,
    Gull,
    Rabbit,
}

impl Kind {
    fn winged(self) -> bool {
        matches!(self, Self::Hen | Self::Goose | Self::Duck | Self::Gull)
    }
    /// Au-delà, on ne distingue plus une patte d'une autre.
    fn detail(self) -> f32 {
        match self {
            Self::Cow => 75.0,
            Self::Sheep => 55.0,
            Self::Goose => 50.0,
            _ => 38.0,
        }
    }
    /// Jusqu'où l'on voit cette pièce. Une mouette au loin, c'est encore un corps et deux ailes.
    fn sight(self, part: Part) -> f32 {
        let body = matches!(part, Part::Trunk | Part::Neck(_) | Part::Head | Part::Wing(_) | Part::Tip(_) | Part::Tail(_));
        if self == Self::Gull && body { SKY } else { self.detail() }
    }
    /// La ligne de flottaison, au-dessus des pieds.
    fn draught(self) -> f32 {
        match self {
            Self::Goose => 0.34,
            Self::Hen => 0.2,
            Self::Gull => 0.15,
            _ => 0.135,
        }
    }
    /// Ce qu'elle fait quand elle n'a rien à faire, et pendant combien de temps. La suite se tire au sort.
    fn pastimes(self, wet: bool) -> &'static [(Deed, f32)] {
        match (self, wet) {
            (Self::Sheep, _) => &[(Deed::Graze, 5.5), (Deed::Chew, 2.6), (Deed::Graze, 4.0), (Deed::Look, 2.4), (Deed::Shake, 1.4)],
            (Self::Cow, _) => &[(Deed::Chew, 6.0), (Deed::Graze, 6.0), (Deed::Look, 2.8), (Deed::Chew, 4.0)],
            (Self::Hen, _) => {
                &[(Deed::Peck, 3.8), (Deed::Look, 1.6), (Deed::Scratch, 3.0), (Deed::Peck, 1.9), (Deed::Preen, 2.6), (Deed::Flap, 1.5)]
            }
            (Self::Rabbit, _) => &[(Deed::Hop, 2.4), (Deed::Look, 2.2), (Deed::Graze, 3.2), (Deed::Preen, 3.0), (Deed::Hop, 1.6)],
            (Self::Gull, _) => {
                &[(Deed::Look, 2.4), (Deed::Preen, 2.8), (Deed::Look, 1.6), (Deed::Cry, 2.1), (Deed::Flap, 1.5), (Deed::Shake, 1.3)]
            }
            (Self::Duck, true) => &[(Deed::Dabble, 3.2), (Deed::Look, 1.6), (Deed::Preen, 2.6), (Deed::Shake, 1.3), (Deed::Dabble, 3.2)],
            (_, true) => &[(Deed::Look, 2.2), (Deed::Preen, 3.4), (Deed::Flap, 1.5), (Deed::Dabble, 3.2)],
            _ => &[(Deed::Look, 2.0), (Deed::Preen, 2.8), (Deed::Shake, 1.3), (Deed::Peck, 1.9), (Deed::Flap, 1.5)],
        }
    }
}

/// Au-delà, une mouette n'est plus qu'un point.
const SKY: f32 = 240.0;

/// Ce qu'une bête est en train de faire.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    /// Debout, ou en route : l'allure se lit sur le chemin parcouru.
    Go,
    Look,
    Graze,
    Chew,
    Shake,
    Peck,
    Scratch,
    Preen,
    Flap,
    Dabble,
    /// Lancée, tombée, ou un petit saut.
    Fly,
    Held,
    /// Au-dessus de quelqu'un qui plane.
    Glide,
    /// Les ailes ouvertes, portée par le vent.
    Soar,
    /// Appeler tout le port, le bec au ciel.
    Cry,
    Hop,
    /// Pas si inoffensif.
    Pounce,
}

impl Deed {
    /// La part de sa tête qu'elle veut bien tourner vers qui passe.
    fn heed(self) -> f32 {
        match self {
            Self::Go => 0.55,
            Self::Look | Self::Chew => 0.9,
            Self::Held => 0.7,
            _ => 0.0,
        }
    }
    /// Le temps de quitter une posture pour celle-ci : on ne prend pas son vol comme on se met à brouter.
    fn fade(self) -> f32 {
        match self {
            Self::Pounce => 0.05,
            Self::Fly | Self::Glide => 0.1,
            Self::Held => 0.16,
            Self::Go => 0.22,
            Self::Graze => 0.7,
            Self::Preen | Self::Chew => 0.45,
            _ => 0.28,
        }
    }
}

/// Ce qu'il faut savoir pour prendre la pose. Mètres et secondes.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub kind: Kind,
    pub t: f32,
    pub since: f32,
    pub pace: f32,
    pub phase: f32,
    /// Vitesse verticale.
    pub rise: f32,
    pub wet: bool,
    pub seed: f32,
}

/// Monte puis redescend entre `a` et `b`, et rien ailleurs.
fn bump(u: f32, a: f32, b: f32) -> f32 {
    (PI * ((u - a) / (b - a)).clamp(0.0, 1.0)).sin().powi(2)
}

/// Un regard qui saute d'un point à un autre et s'y tient, une fois par unité de `t`. Entre `-wide` et `wide`.
fn dart(t: f32, seed: f32, wide: f32) -> f32 {
    let at = |n: f32| (hash(n as i32, (seed * 97.0) as i32, 11) * 2.0 - 1.0) * wide;
    mix(at(t.floor() - 1.0), at(t.floor()), smooth(0.0, 0.16, t.fract()))
}

/// Une plume blanche, comme celles des mouettes.
pub const WHITE_DOWN: u32 = 0xfffaf0;

/// L'espèce et la robe. Un mouton sur six est noir, un canard sur trois est une cane, et chaque poule a son plumage.
pub fn breed(item: Item, id: BodyId) -> Option<(Kind, &'static str)> {
    Some(match item {
        Item::Sheep => (Kind::Sheep, if id % 6 == 4 { "sheep1" } else { "sheep" }),
        Item::Hen => (Kind::Hen, ["chicken0", "chicken1", "chicken2"][id as usize % 3]),
        Item::GoldHen => (Kind::Hen, "chicken3"),
        Item::Goose => (Kind::Goose, "goose"),
        Item::Duck => (Kind::Duck, if id % 3 == 1 { "duck1" } else { "duck" }),
        Item::Cow => (Kind::Cow, "cow"),
        _ => return None,
    })
}

/// Une bête, et ce qu'il faut retenir d'une image à l'autre.
#[derive(Component)]
pub struct Beast {
    kind: Kind,
    bones: &'static Skeleton,
    parts: Vec<Entity>,
    hat: Option<(Entity, Transform)>,
    seed: f32,
    /// Ce qu'elle fait quoi qu'il arrive, et à quelle allure : pour les scènes de l'accueil.
    stage: Option<(Deed, f32)>,
    /// La hauteur de ce qui la porte, quand ce n'est pas le terrain : un ponton, un rocher.
    pub ledge: Option<f32>,
    deed: Deed,
    since: f32,
    lasts: f32,
    turn: i32,
    from: Frame,
    now: Frame,
    was: Option<(Vec3, f32)>,
    pace: f32,
    phase: f32,
    rise: f32,
    swerve: f32,
    /// Depuis quand elle ne monte ni ne descend.
    level: f32,
    /// De combien l'eau la porte, et la pente sous ses pattes.
    float: f32,
    hill: Vec2,
    dip: f32,
    look: Vec2,
    keen: f32,
    blink: f32,
    puff: f32,
}

/// Remonte une bête : une forme lointaine, et de près toutes ses pièces.
pub fn assemble(e: &mut EntityCommands, library: &Library, paints: &Paints, breed: (Kind, &str), hat: Option<Hat>, id: BodyId) {
    let beast = build(e, library, paints, breed, hat, id);
    e.insert(beast);
}

/// Pour une scène : le modèle, et ce que la bête y fait. Sans consigne, elle vit sa vie.
pub fn play(e: &mut EntityCommands, library: &Library, paints: &Paints, model: &str, act: Option<(Deed, f32)>, id: BodyId) -> bool {
    let kind = match model.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "sheep" => Kind::Sheep,
        "chicken" => Kind::Hen,
        "goose" => Kind::Goose,
        _ => return false,
    };
    let beast = build(e, library, paints, (kind, model), None, id);
    e.insert(Beast { stage: act, ..beast });
    true
}

fn build(e: &mut EntityCommands, library: &Library, paints: &Paints, (kind, name): (Kind, &str), hat: Option<Hat>, id: BodyId) -> Beast {
    let bones = skeleton(name);
    let near = kind.detail();
    let hidden = Transform::from_scale(Vec3::ZERO);
    let mut c = e.commands();
    let far = (kind != Kind::Gull).then(|| {
        let see = VisibilityRange::abrupt(near, 190.0);
        c.spawn((piece(library, paints, &format!("{name}~"), WHITE, WHITE), Transform::IDENTITY, see, NotShadowCaster)).id()
    });
    let parts: Vec<Entity> = bones
        .models
        .iter()
        .zip(&bones.parts)
        .map(|(model, part)| {
            let mut p = c.spawn((piece(library, paints, model, WHITE, WHITE), hidden, VisibilityRange::abrupt(0.0, kind.sight(*part))));
            if matches!(part, Part::Lid(_) | Part::Jaw | Part::Collar) {
                p.insert(NotShadowCaster);
            }
            p.id()
        })
        .collect();
    let hat = hat.map(|h| {
        let on = c.spawn((piece(library, paints, h.model(), WHITE, WHITE), hidden, VisibilityRange::abrupt(0.0, near))).id();
        (on, crest(kind, bones, h))
    });
    let whole: Vec<Entity> = far.into_iter().chain(parts.iter().copied()).chain(hat.map(|h| h.0)).collect();
    e.add_children(&whole);
    Beast::new(kind, bones, parts, hat, (id % 97) as f32 * 0.37 + 0.2)
}

/// Où se pose un chapeau : tous sont faits pour la tête d'un enfant, dont le sommet est à 38 centimètres du cou.
fn crest(kind: Kind, s: &Skeleton, hat: Hat) -> Transform {
    let size = if kind.winged() { 0.62 } else { 1.0 };
    Transform::from_translation(s.crown - Vec3::Y * 0.38 * size).with_scale(Vec3::splat(size)) * hat_fit(hat.model())
}

impl Beast {
    fn new(kind: Kind, bones: &'static Skeleton, parts: Vec<Entity>, hat: Option<(Entity, Transform)>, seed: f32) -> Self {
        Self {
            kind,
            bones,
            parts,
            hat,
            seed,
            stage: None,
            ledge: None,
            deed: Deed::Go,
            since: 9.0,
            lasts: 0.2 + 0.6 * seed.fract(),
            turn: (seed * 31.0) as i32,
            from: Frame::default(),
            now: Frame::default(),
            was: None,
            pace: 0.0,
            phase: seed.fract(),
            rise: 0.0,
            swerve: 0.0,
            level: 1.0,
            float: 0.0,
            hill: Vec2::ZERO,
            dip: 0.0,
            look: Vec2::ZERO,
            keen: 0.0,
            blink: 1.0,
            puff: 0.0,
        }
    }
    fn pose(&self, x: &Now) -> Frame {
        if self.kind.winged() { fowl::pose(self.deed, x, self.bones) } else { herd::pose(self.deed, x, self.bones) }
    }
    /// Elle se met à faire ceci, et pour un temps rien d'autre.
    pub fn begin(&mut self, deed: Deed, lasts: f32) {
        if self.deed == Deed::Fly && deed != Deed::Fly {
            self.dip = (-self.rise * 0.03).clamp(0.05, 0.16);
        }
        (self.from, self.since) = (self.now, 0.0);
        (self.deed, self.lasts) = (deed, lasts);
    }
    /// Vient-elle de s'y mettre ?
    pub fn just(&self, deed: Deed, dt: f32) -> bool {
        self.deed == deed && self.since <= dt
    }
    /// Ce qu'elle fait maintenant : ce que les événements imposent, sinon la suite de ses occupations.
    fn decide(&mut self, must: Option<Deed>, wet: bool, watched: bool) {
        let must = self.stage.map(|s| s.0).or(must);
        match must {
            Some(deed) if deed != self.deed => self.begin(deed, f32::INFINITY),
            Some(_) => self.lasts = f32::INFINITY,
            // Elle vient de s'arrêter : un temps, puis autre chose.
            None if self.lasts == f32::INFINITY => self.begin(Deed::Go, 0.25 + 0.7 * hash(self.turn, self.seed as i32, 3)),
            None if self.since > self.lasts => {
                self.turn += 1;
                let all = self.kind.pastimes(wet);
                let (mut deed, lasts) = all[(hash(self.turn, (self.seed * 53.0) as i32, 7) * all.len() as f32) as usize % all.len()];
                // Quelqu'un est tout près : ce n'est pas le moment de mettre la tête en bas.
                if watched && matches!(deed, Deed::Graze | Deed::Peck | Deed::Dabble) && self.turn % 3 != 0 {
                    deed = if self.kind.winged() { Deed::Look } else { Deed::Chew };
                }
                self.begin(deed, lasts);
            }
            None => {}
        }
    }
    /// La posture de cette image.
    fn advance(&mut self, t: f32, dt: f32, wet: bool) {
        self.since += dt;
        self.phase = (self.phase + self.pace * dt / Gait::new(self.pace, self.bones.stilt()).long).rem_euclid(1.0);
        let x = Now { kind: self.kind, t, since: self.since, pace: self.pace, phase: self.phase, rise: self.rise, wet, seed: self.seed };
        let to = self.pose(&x);
        self.now = self.from.mix(&to, smooth(0.0, self.deed.fade(), self.since));
        self.dip *= (-9.0 * dt).exp();
    }
    /// Ce que le lieu ajoute à la posture : l'eau, la pente, l'élan, et ce qu'il y a à regarder.
    fn settle(&self, blink: f32) -> Frame {
        let mut f = self.now;
        let s = self.bones;
        let h = s.stilt();
        let ground = !matches!(self.deed, Deed::Fly | Deed::Held | Deed::Glide | Deed::Soar);
        let bend = (self.swerve * 0.06).clamp(-0.4, 0.4);
        let heed = self.deed.heed() * self.keen;
        let to = vec2(self.look.x * heed + bend * 0.6, self.look.y * heed);
        // La tête se tourne, et le cou se penche du même côté.
        f.nod.y += to.x;
        f.nod.x -= to.y * 0.8;
        f.head += if self.kind.winged() { vec3(0.12, 0.0, -0.1) } else { vec3(0.3, 0.0, -0.12) } * vec3(to.x.sin(), 0.0, to.x.abs()) * h;
        if ground {
            f.tilt.y += bend * 0.35;
            f.tail[0].y -= bend * 0.5;
            let sunk = self.float - self.dip * h;
            f.shift.y += sunk;
            f.head.y += sunk * 0.8 + self.float * 0.2;
            let lean = if self.kind.winged() { vec2(0.3, 0.1) } else { vec2(0.5, 0.85) };
            f.tilt.x -= self.hill.y.atan() * lean.y;
            f.tilt.z += self.hill.x.atan() * lean.x;
            f.head.y += self.hill.y * s.skull().z * lean.y;
            let under: Vec<f32> = s.legs.iter().map(|l| self.hill.dot(l[2].xz()).clamp(-0.4, 0.4)).collect();
            // Le corps suit la patte la plus basse : aucune ne reste en l'air.
            f.shift.y += under.iter().fold(0.0_f32, |a, b| a.min(*b)) * 0.4;
            for (k, up) in under.into_iter().enumerate() {
                f.feet[k].y += up + self.float;
                f.toes[k] -= self.hill.y.atan();
            }
        }
        f.lid = f.lid.max(blink);
        f
    }
}

/// Une plume qui s'envole.
pub fn plume(specks: &mut Specks, at: Vec3, color: u32) {
    let (a, up) = (specks.dice.range(0.0, TAU), specks.dice.range(0.4, 1.4));
    let size = specks.dice.range(0.022, 0.045);
    let mut s = Speck::new(Sort::Petal, at, size, 2.4, color);
    s.vel = vec3(a.sin() * 0.9, up, a.cos() * 0.9);
    (s.fall, s.drag, s.angle, s.spin) = (1.1, 1.6, a, specks.dice.range(-3.0, 3.0));
    specks.add(s);
}

/// La couleur des plumes qu'elle perd.
fn down(name: &str) -> u32 {
    match name {
        "chicken1" => 0xc9743a,
        "chicken2" => 0x5c524c,
        "chicken3" => 0xffd34a,
        "duck" => 0xa2968c,
        "duck1" => 0xb98a5c,
        _ => WHITE_DOWN,
    }
}

/// Passe après `rig::animate` : les bras de qui la porte sont déjà en place.
#[allow(clippy::too_many_arguments)]
pub fn roam(
    time: Res<Time>,
    (party, hero, land, eye, crowd): (Res<Party>, Res<Hero>, Res<Land>, Res<Eye>, Res<Crowd>),
    mut specks: ResMut<Specks>,
    mut beasts: Query<(Option<&Body>, &mut Beast, &mut Transform, &mut Visibility)>,
    people: Query<(&Transform, &Figure, &Visibility), Without<Beast>>,
    mut parts: Query<&mut Transform, (Without<Beast>, Without<Figure>)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let near: Vec<(PlayerId, Vec3)> = party.state.as_ref().map_or(vec![], |state| {
        let online = state.players.iter().filter(|p| p.online);
        online.filter_map(|p| Some((p.id, if p.id == party.me { hero.walker.at } else { party.at(p.id as BodyId)?.at }))).collect()
    });
    for (body, mut b, mut root, mut seen) in &mut beasts {
        let b = &mut *b;
        let bearer = body.and_then(|body| party.state.as_ref()?.holder(body.id));
        let arms =
            bearer.and_then(|p| if p == party.me { Some(hero.body) } else { crowd.entity(p as BodyId) }).and_then(|e| people.get(e).ok());
        if let Some((who, f, shown)) = arms {
            *root = *who * f.grip;
            // Quand la caméra est si près que l'on s'efface, elle s'efface aussi.
            seen.set_if_neq(*shown);
        }
        let here = root.translation;
        let nose = root.rotation * Vec3::Z;
        let yaw = nose.x.atan2(nose.z);
        let (from, face) = b.was.replace((here, yaw)).filter(|w| w.0.distance(here) < 2.0).unwrap_or((here, yaw));
        let far = here.distance(eye.seat());
        if far > b.kind.sight(Part::Trunk) + 25.0 {
            continue;
        }

        // L'allure se lit sur le chemin parcouru : les pattes ne glissent pas.
        let vel = (here - from) / dt;
        b.rise += (vel.y - b.rise) * ease(18.0);
        b.swerve += (((yaw - face + PI).rem_euclid(TAU) - PI) / dt - b.swerve) * ease(8.0);
        let size = root.scale.x / b.bones.scale;
        let speed = match b.stage {
            Some((_, pace)) => pace,
            None if arms.is_some() => 0.0,
            None => vel.xz().length() / size.max(0.1),
        };
        b.pace += (speed.min(9.0) - b.pace) * ease(12.0);

        let earth = land.0.ground(here.x, here.z);
        let floor = b.ledge.unwrap_or(earth);
        let pool = land.0.water(here.x, here.z).filter(|w| *w > here.y - 0.08 && *w > floor + 0.1);
        let wet = b.kind.winged() && pool.is_some() && arms.is_none();
        let float = pool.filter(|_| wet).map_or(0.0, |w| ((w - here.y) / size - b.kind.draught()).clamp(-0.5, 0.4));
        b.float += (float - b.float) * ease(6.0);
        // Sur un pont ou un toit, le terrain ne dit rien de ce qu'il y a sous les pattes.
        let up = root.rotation.inverse() * land.0.normal(here.x, here.z);
        let hill = if (earth - here.y).abs() < 0.15 { -up.xz() / up.y.max(0.35) } else { Vec2::ZERO };
        b.hill += (hill - b.hill) * ease(9.0);

        // En l'air dès que ça monte ou que ça tombe pour de bon ; posée quand l'altitude ne change plus.
        b.level = if b.rise.abs() < 0.35 { b.level + dt } else { 0.0 };
        let gap = here.y - pool.unwrap_or(floor).max(floor);
        let flies = gap > 0.12 && (b.deed == Deed::Fly && b.level < 0.12 || gap > 0.22 && b.rise.abs() > 1.0);
        let must = match arms {
            Some((_, f, _)) if f.stance == Stance::Glide => Some(Deed::Glide),
            Some(_) => Some(Deed::Held),
            None if b.kind == Kind::Gull && gap > 0.15 => Some(Deed::Soar),
            None if flies => Some(Deed::Fly),
            None => (b.pace > 0.14).then_some(Deed::Go),
        };
        let skull = root.transform_point((b.bones.skull() + b.now.head) / b.bones.scale);
        let close = near
            .iter()
            .filter(|p| Some(p.0) != bearer && p.1.distance(here) < if b.kind == Kind::Goose { 11.0 } else { 7.0 })
            .min_by(|p, q| p.1.distance_squared(here).total_cmp(&q.1.distance_squared(here)));
        b.decide(must, wet, close.is_some_and(|p| p.1.distance(here) < 3.6));
        b.advance(t, dt, wet);

        // Où va le regard. Dans son dos, elle ne se dévisse pas la tête.
        let wants = close.map(|p| {
            let d = root.rotation.inverse() * (p.1 + Vec3::Y * 1.0 - skull);
            vec2(d.x.atan2(d.z), d.y.atan2(d.xz().length()))
        });
        let widest = if b.kind.winged() { 2.6 } else { 2.0 };
        let wants = wants.filter(|w| w.x.abs() < widest).map(|w| vec2(w.x.clamp(-1.15, 1.15), w.y.clamp(-0.5, 0.6)));
        let look = b.look;
        b.look += (wants.unwrap_or_default() - look) * ease(if b.kind.winged() { 13.0 } else { 5.0 });
        b.keen += (wants.is_some() as u8 as f32 - b.keen) * ease(4.0);

        if t > b.blink + 0.17 {
            b.blink = t + 1.4 + 4.0 * hash((t * 10.0) as i32, (b.seed * 41.0) as i32, 5);
        }
        let (places, head) = rig(&b.settle(bump(t, b.blink, b.blink + 0.17)), b.bones);
        let shrink = 1.0 / b.bones.scale;
        for (e, mut place) in b.parts.iter().copied().zip(places).chain(b.hat.map(|(e, on)| (e, head * on))) {
            if let Ok(mut p) = parts.get_mut(e) {
                place.translation *= shrink;
                // Les modèles sont déjà à cette échelle ; un chapeau, non.
                place.scale *= if b.hat.is_some_and(|h| h.0 == e) { shrink } else { 1.0 };
                *p = place;
            }
        }
        trail(b, &mut specks, here, far, (t, dt), pool);
    }
}

/// Ce qu'elle laisse derrière elle : des plumes, un sillage, de la poussière.
fn trail(b: &mut Beast, specks: &mut Specks, here: Vec3, far: f32, (t, dt): (f32, f32), pool: Option<f32>) {
    if far > 30.0 {
        return;
    }
    let often = |specks: &mut Specks, rate: f32| specks.dice.next() < rate * dt;
    if b.kind.winged() {
        let busy = b.now.wings[0].x;
        let rate = match b.deed {
            Deed::Fly => 9.0,
            Deed::Glide => 2.0,
            Deed::Held | Deed::Flap | Deed::Shake => 2.2 * busy.max(0.2),
            Deed::Go => 5.0 * smooth(0.25, 0.5, busy),
            _ => 0.0,
        };
        if often(specks, rate) {
            plume(specks, here + Vec3::Y * 0.35, down(b.bones.name));
        }
    }
    if let (Some(level), true) = (pool, b.kind.winged()) {
        // Un cercle à chaque coup de palme, plus large quand elle se dépêche.
        let every = match b.deed {
            Deed::Dabble => 0.35,
            Deed::Flap => 0.25,
            _ => mix(1.7, 0.32, smooth(0.1, 2.0, b.pace)),
        };
        if t > b.puff {
            b.puff = t + every;
            specks.ripple(vec3(here.x, level, here.z), if b.pace > 0.2 { 0.5 } else { 0.32 });
        }
    } else if b.deed == Deed::Go && b.pace > 3.0 && t > b.puff && matches!(b.kind, Kind::Sheep | Kind::Cow) {
        b.puff = t + 0.16;
        specks.dust(here, 1, 0.4);
    }
}

#[cfg(test)]
mod tests {
    use super::body::every_skeleton;
    use super::*;

    const DEEDS: [Deed; 17] = [
        Deed::Go,
        Deed::Look,
        Deed::Graze,
        Deed::Chew,
        Deed::Shake,
        Deed::Peck,
        Deed::Scratch,
        Deed::Preen,
        Deed::Flap,
        Deed::Dabble,
        Deed::Fly,
        Deed::Held,
        Deed::Glide,
        Deed::Soar,
        Deed::Cry,
        Deed::Hop,
        Deed::Pounce,
    ];

    fn kind(name: &str) -> Kind {
        match name.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "sheep" => Kind::Sheep,
            "cow" => Kind::Cow,
            "chicken" => Kind::Hen,
            "goose" => Kind::Goose,
            "duck" => Kind::Duck,
            "gull" => Kind::Gull,
            _ => Kind::Rabbit,
        }
    }
    fn beast(s: &'static Skeleton) -> Beast {
        Beast::new(kind(s.name), s, vec![], None, 0.4)
    }
    fn posed(kind: Kind, s: &Skeleton, deed: Deed, x: &Now) -> Frame {
        if kind.winged() { fowl::pose(deed, x, s) } else { herd::pose(deed, x, s) }
    }
    fn now(kind: Kind) -> Now {
        Now { kind, t: 0.0, since: 0.0, pace: 0.0, phase: 0.0, rise: 0.0, wet: false, seed: 0.4 }
    }
    fn every(mut check: impl FnMut(Kind, &Skeleton, Deed, &Now, &Frame, &[Transform])) {
        for s in every_skeleton() {
            let kind = kind(s.name);
            for deed in DEEDS {
                for n in 0..120 {
                    let n = n as f32;
                    let x = Now {
                        t: n * 0.137,
                        since: n * 0.041,
                        pace: if deed == Deed::Go { (n * 0.31) % 6.0 } else { 0.0 },
                        phase: (n * 0.173) % 1.0,
                        rise: (n * 0.7).sin() * 6.0,
                        wet: kind != Kind::Hen && kind.winged() && n % 2.0 == 0.0,
                        seed: n * 0.37,
                        ..now(kind)
                    };
                    let f = posed(kind, s, deed, &x);
                    check(kind, s, deed, &x, &f, &rig(&f, s).0);
                }
            }
        }
    }

    /// Le modèle fixe et la bête en pièces sont le même dessin : au repos, rien ne bouge.
    #[test]
    fn a_beast_at_rest_is_its_still_model() {
        let all = world::models::models();
        for s in every_skeleton() {
            assert!(s.parts.len() > 14 && s.stilt() > 0.05, "{}", s.name);
            for (place, name) in rig(&Frame::default(), s).0.iter().zip(&s.models) {
                assert!(!all.get(name).pos.is_empty());
                assert!(place.translation.length() < 1e-3 && place.rotation.angle_between(Quat::IDENTITY) < 2e-3, "{name} : {place:?}");
            }
            assert!(!all.get(&format!("{}~", s.name)).pos.is_empty());
        }
    }

    /// Le jeu agrandit le modèle, les os le savent. La poule dorée est un rien plus grosse que ses sœurs, pas davantage.
    #[test]
    fn the_bones_are_at_the_scale_of_the_game() {
        for item in [Item::Sheep, Item::Hen, Item::GoldHen, Item::Goose, Item::Duck, Item::Cow] {
            for id in 0..12 {
                let (kind, name) = breed(item, id).expect("une bête");
                let size = item.look().1 / skeleton(name).scale;
                assert!(size == 1.0 || item == Item::GoldHen && (1.0..1.2).contains(&size), "{item:?} : {name} à {size}");
                assert_eq!(kind.winged(), skeleton(name).legs.len() == 2);
            }
        }
        assert!(breed(Item::Pie, 0).is_none() && breed(Item::Cat, 0).is_none());
    }

    #[test]
    fn a_beast_stays_in_one_piece_whatever_it_does() {
        every(|_, s, deed, x, _, all| {
            let what = || format!("{} {deed:?} t {} allure {} pas {}", s.name, x.t, x.pace, x.phase);
            assert!(all.iter().all(|t| t.translation.is_finite() && t.rotation.is_finite() && t.scale.is_finite()), "{}", what());
            let place = |p: Part| all[s.parts.iter().position(|q| *q == p).expect("cette pièce existe")];
            for (k, leg) in s.legs.iter().enumerate() {
                let [thigh, shin, foot] = [0, 1, 2].map(|b| place(Part::Leg(k, b)));
                assert!((thigh * leg[1]).distance(shin * leg[1]) < 2e-3, "genou {k} : {}", what());
                assert!((shin * leg[2]).distance(foot * leg[2]) < 2e-3, "cheville {k} : {}", what());
                let gap = (thigh * leg[0]).distance(place(Part::Trunk) * leg[0]);
                assert!(gap < 0.12, "hanche {k} à {gap} : {}", what());
            }
            let n = s.neck.len() - 1;
            for k in 0..n {
                let next = if k + 1 < n { Part::Neck(k + 1) } else { Part::Head };
                let gap = (place(Part::Neck(k)) * s.neck[k + 1]).distance(place(next) * s.neck[k + 1]);
                assert!(gap < 2e-3, "cou {k} à {gap} : {}", what());
            }
        });
    }

    #[test]
    fn feet_find_the_ground() {
        every(|kind, s, deed, x, f, all| {
            if x.wet || matches!(deed, Deed::Fly | Deed::Held | Deed::Glide | Deed::Soar | Deed::Hop | Deed::Pounce | Deed::Dabble) {
                return;
            }
            for (k, leg) in s.legs.iter().enumerate() {
                let at = all[s.parts.iter().position(|p| *p == Part::Leg(k, 2)).unwrap()] * leg[2];
                let gap = at.distance(leg[2] + f.feet[k]);
                // En l'air, une patte tendue peut manquer son but d'un rien ; à terre, non.
                let slack = if f.feet[k].y > 0.0 { 0.16 } else { 0.08 };
                assert!(gap < slack * s.stilt() + 0.004, "{kind:?} {deed:?} : patte {k} à {gap}, allure {} pas {}", x.pace, x.phase);
                assert!(at.y > leg[2].y - 0.004, "{kind:?} {deed:?} : patte {k} sous terre");
            }
        });
    }

    #[test]
    fn a_foot_on_the_ground_does_not_slide() {
        for s in every_skeleton() {
            for v in [0.5, 1.0, 1.6, 2.4, 3.6, 4.6] {
                let (g, dt) = (Gait::new(v, s.stilt()), 1.0 / 240.0);
                let (mut worst, mut down) = (0.0_f32, 0);
                let x = |phase: f32| Now { pace: v, phase: phase.fract(), ..now(kind(s.name)) };
                for n in 0..400 {
                    let phase = n as f32 * v * dt / g.long;
                    let [a, b] = [phase, phase + v * dt / g.long].map(|p| posed(kind(s.name), s, Deed::Go, &x(p)));
                    for (p, q) in a.feet.iter().zip(&b.feet).take(s.legs.len()) {
                        if p.y == 0.0 && q.y == 0.0 {
                            // Le corps avance de v dt : la patte doit reculer d'autant.
                            worst = worst.max((p.z - q.z - v * dt).abs() / dt);
                            down += 1;
                        }
                    }
                }
                assert!(down > 60 && worst < 0.1 * v + 0.02, "{} à {v} : glisse de {worst} sur {down}", s.name);
            }
        }
    }

    /// Brouter et picorer dans le vide ne trompe personne.
    #[test]
    fn hungry_mouths_reach_the_grass() {
        for s in every_skeleton() {
            let (kind, deed) = (kind(s.name), if kind(s.name).winged() { Deed::Peck } else { Deed::Graze });
            let lowest = (0..200).map(|n| {
                let n = n as f32 * 0.02;
                let f = posed(kind, s, deed, &Now { t: n, since: n, ..now(kind) });
                (rig(&f, s).1 * s.muzzle).y
            });
            let lowest = lowest.fold(f32::INFINITY, f32::min);
            assert!((-0.02..0.06).contains(&lowest), "{} : le museau s'arrête à {lowest}", s.name);
        }
    }

    /// La même histoire à 30, 60 et 240 images par seconde finit dans la même posture.
    #[test]
    fn the_frame_rate_changes_nothing() {
        for name in ["sheep", "chicken0"] {
            let play = |fps: u32| {
                let mut b = Beast { pace: 1.4, ..beast(skeleton(name)) };
                let dt = 1.0 / fps as f32;
                for n in 0..fps * 3 {
                    b.decide([Some(Deed::Go), Some(Deed::Fly), None][(n / fps) as usize], false, false);
                    if n >= fps {
                        b.pace = 0.0;
                    }
                    b.advance((n + 1) as f32 * dt, dt, false);
                }
                b.now
            };
            let sure = play(240);
            for fps in [30, 60, 144] {
                let f = play(fps);
                for (a, b) in [(f.shift, sure.shift), (f.head, sure.head), (f.feet[0], sure.feet[0]), (f.feet[1], sure.feet[1])] {
                    assert!(a.distance(b) < 0.03, "{name} à {fps} images par seconde : {a} au lieu de {b}");
                }
            }
        }
    }

    /// Une bête qu'on laisse tranquille passe d'une chose à l'autre.
    #[test]
    fn nobody_stands_still_for_long() {
        for s in every_skeleton() {
            let mut b = beast(s);
            let mut seen = vec![];
            for n in 0..60 * 60 {
                b.decide(None, false, false);
                b.advance(n as f32 / 60.0, 1.0 / 60.0, false);
                if !seen.contains(&b.deed) {
                    seen.push(b.deed);
                }
            }
            assert!(seen.len() > 2, "{} : {seen:?}", s.name);
        }
    }

    #[test]
    #[ignore = "pour regarder les postures sans lancer le jeu"]
    fn dump() {
        let mut out = String::new();
        for line in std::env::var("POSES").unwrap().split(';') {
            let v: Vec<&str> = line.trim().split(' ').collect();
            let s = skeleton(v[0]);
            let deed = DEEDS.into_iter().find(|d| format!("{d:?}") == v[1]).unwrap();
            let n = |k: usize| v.get(k).map_or(0.0, |w| w.parse::<f32>().unwrap());
            let x = Now { t: n(2), since: n(3), pace: n(4), phase: n(5), rise: n(6), wet: n(7) > 0.0, ..now(kind(s.name)) };
            let f = posed(kind(s.name), s, deed, &x);
            for (p, name) in rig(&f, s).0.iter().zip(&s.models) {
                let m = p.to_matrix().to_cols_array().map(|v| v.to_string()).join(",");
                out += &format!("{name} {} {m}\n", s.scale);
            }
            out += "---\n";
        }
        std::fs::write(std::env::var("SORTIE").unwrap(), out).unwrap();
    }
}
