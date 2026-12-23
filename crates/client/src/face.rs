//! Les visages : ce que chacun ressent, où il regarde, et la bouche qui suit les mots.

use std::collections::HashMap;
use std::f32::consts::PI;

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use game::{BodyId, Emote, Event, FOLK, Find, Fx, Seat, Stage, Stance};
use world::island::Growth;
use world::noise::{Dice, smooth};

use crate::cast::{Body, Shown};
use crate::effects::Dazed;
use crate::eye::Eye;
use crate::labels::Bubbles;
use crate::look::library::{Library, piece, repaint};
use crate::look::{Hour, Land, Paints, sky};
use crate::party::{Heard, Party, folk};
use crate::rig::{Figure, HAIR, SKIN, Wears, tanned};
use crate::stroll::{Hero, Solid};
use crate::voice::Talk;

/// Plus loin, le visage n'est plus qu'une seule image.
const NEAR: f32 = 16.0;

/// Ce que l'on ressent.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    Calm,
    Joy,
    Laugh,
    Proud,
    /// La bêtise vient d'être faite, et l'on n'a rien vu, rien entendu.
    Sly,
    Angry,
    /// On tient quelqu'un à l'œil.
    Wary,
    Wow,
    Fear,
    Pain,
    Effort,
    Focus,
    Puff,
    Yuck,
    Dizzy,
    Sad,
    Sleepy,
    Asleep,
    /// Les yeux fermés, mais au soleil.
    Doze,
    /// Des étoiles plein les yeux. Littéralement.
    Starry,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Eyes {
    Open,
    Joy,
    Tight,
    Dizzy,
    Star,
}

/// Un visage à un instant : ce qui glisse d'une valeur à l'autre, et ce qui change d'un coup.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Mask {
    /// Sourcils : hauteur en centièmes de tête, pente (froncés au-dessus de zéro), et de combien l'un monte seul.
    brow: Vec3,
    /// Paupières : ouvertes à 0, fermées à 1 ; et leur pente.
    lid: Vec2,
    /// La taille des pupilles, le rouge aux joues, l'ouverture de la bouche.
    flesh: Vec3,
    eyes: Eyes,
    mouth: &'static str,
}

impl Mood {
    pub const ALL: [Mood; 20] = [
        Mood::Calm,
        Mood::Joy,
        Mood::Laugh,
        Mood::Proud,
        Mood::Sly,
        Mood::Angry,
        Mood::Wary,
        Mood::Wow,
        Mood::Fear,
        Mood::Pain,
        Mood::Effort,
        Mood::Focus,
        Mood::Puff,
        Mood::Yuck,
        Mood::Dizzy,
        Mood::Sad,
        Mood::Sleepy,
        Mood::Asleep,
        Mood::Doze,
        Mood::Starry,
    ];

    fn mask(self) -> Mask {
        let m = |brow: [f32; 3], lid: [f32; 2], flesh: [f32; 3], eyes, mouth| Mask {
            brow: brow.into(),
            lid: lid.into(),
            flesh: flesh.into(),
            eyes,
            mouth,
        };
        use Eyes::*;
        match self {
            Mood::Calm => m([0.0, 0.0, 0.0], [0.13, 0.0], [1.0, 0.0, 1.0], Open, "mouth:smile"),
            Mood::Joy => m([1.4, -0.1, 0.0], [0.0, 0.0], [1.08, 0.7, 1.0], Open, "mouth:grin"),
            Mood::Laugh => m([2.0, -0.16, 0.0], [0.0, 0.0], [1.0, 1.0, 1.1], Joy, "mouth:grin"),
            Mood::Proud => m([1.8, -0.06, 0.0], [0.0, 0.0], [1.0, 0.9, 1.1], Joy, "mouth:smile"),
            Mood::Sly => m([-0.5, 0.26, 1.7], [0.36, 0.1], [1.0, 0.3, 1.1], Open, "mouth:smirk"),
            Mood::Angry => m([-1.7, 0.52, 0.0], [0.36, 0.34], [0.86, 0.6, 1.1], Open, "mouth:sad"),
            Mood::Wary => m([-0.6, 0.22, 1.5], [0.46, 0.08], [0.9, 0.0, 1.0], Open, "mouth:flat"),
            Mood::Wow => m([3.2, 0.0, 0.0], [0.0, 0.0], [0.74, 0.0, 1.1], Open, "mouth:o"),
            Mood::Fear => m([2.2, -0.46, 0.0], [0.0, 0.0], [0.58, 0.0, 1.0], Open, "mouth:wail"),
            Mood::Pain => m([-1.1, 0.36, 0.0], [0.0, 0.0], [1.0, 0.6, 1.0], Tight, "mouth:grit"),
            Mood::Effort => m([-1.4, 0.42, 0.0], [0.42, 0.2], [0.9, 0.8, 1.0], Open, "mouth:grit"),
            Mood::Focus => m([-0.9, 0.22, 0.0], [0.26, 0.1], [1.0, 0.0, 1.0], Open, "mouth:flat"),
            Mood::Puff => m([1.2, 0.0, 0.0], [0.3, 0.0], [1.0, 1.0, 0.9], Open, "mouth:o"),
            Mood::Yuck => m([-0.8, 0.26, 1.9], [0.5, 0.0], [0.84, 0.0, 1.1], Open, "mouth:yuck"),
            Mood::Dizzy => m([1.0, -0.26, 1.0], [0.0, 0.0], [1.0, 0.3, 1.1], Dizzy, "mouth:yuck"),
            Mood::Sad => m([1.0, -0.5, 0.0], [0.32, -0.26], [1.1, 0.3, 1.0], Open, "mouth:sad"),
            Mood::Sleepy => m([0.4, -0.12, 0.0], [0.55, -0.06], [1.0, 0.0, 1.0], Open, "mouth:flat"),
            Mood::Asleep => m([0.0, -0.16, 0.0], [1.0, 0.0], [1.0, 0.3, 0.6], Open, "mouth:o"),
            Mood::Doze => m([0.8, -0.1, 0.0], [1.0, 0.0], [1.0, 0.7, 1.0], Open, "mouth:smile"),
            Mood::Starry => m([2.6, -0.14, 0.0], [0.0, 0.0], [1.0, 0.8, 0.9], Star, "mouth:grin"),
        }
    }
    /// Le visage entier, vu de loin.
    fn far(self) -> &'static str {
        match self {
            Mood::Joy | Mood::Laugh | Mood::Proud | Mood::Starry => "face:joy",
            Mood::Angry | Mood::Wary | Mood::Effort | Mood::Pain => "face:cross",
            Mood::Fear | Mood::Sad | Mood::Wow => "face:cry",
            Mood::Asleep | Mood::Doze => "face:shut",
            _ => "face:calm",
        }
    }
}

/// Ce que dit le corps, quand la tête n'a pas d'avis.
fn posed(stance: Stance, fell: f32) -> Option<Mood> {
    Some(match stance {
        Stance::Dizzy => Mood::Dizzy,
        Stance::Lie => Mood::Asleep,
        Stance::Bask => Mood::Doze,
        Stance::Laugh => Mood::Laugh,
        Stance::Held => Mood::Fear,
        Stance::Fall if fell > 0.5 => Mood::Fear,
        Stance::Fall => Mood::Wow,
        Stance::Cheer | Stance::Dance | Stance::Wave | Stance::Ride | Stance::Glide => Mood::Joy,
        Stance::Sneak => Mood::Sly,
        Stance::Ninja | Stance::Fish | Stance::Charge | Stance::Climb | Stance::Swing => Mood::Focus,
        Stance::Dig | Stance::Reel | Stance::Ring | Stance::Throw | Stance::Punch => Mood::Effort,
        Stance::Blow | Stance::Whistle => Mood::Puff,
        _ => return None,
    })
}

/// Ce qu'inspire la route à qui roule. `climb` : la pente, positive quand on monte ; `clear` : les secondes qui restent
/// avant de percuter quelque chose ; `legs` : c'est lui qui pédale.
fn ridden(speed: f32, haste: f32, climb: f32, clear: f32, legs: bool) -> Option<Mood> {
    Some(match () {
        _ if speed > 4.5 && clear < 0.6 => Mood::Fear,
        _ if speed > 5.0 && climb < -0.05 || speed > 13.5 => Mood::Joy,
        _ if legs && speed > 0.5 && (haste > 0.7 || climb > 0.09 || speed > 10.3) => Mood::Effort,
        _ if !legs && speed > 6.0 => Mood::Joy,
        _ => return None,
    })
}

/// Au volant, on serre les dents. Sauf quand le turbo part tout seul.
fn raced(speed: f32, clear: f32) -> Option<Mood> {
    match () {
        _ if speed > 6.0 && clear < 0.3 => Some(Mood::Fear),
        _ if speed > 17.5 => Some(Mood::Joy),
        _ if speed > 7.0 => Some(Mood::Effort),
        _ => None,
    }
}

/// Ce qui change d'un coup se referme d'abord, puis se rouvre autrement.
#[derive(Clone, Copy, Debug)]
struct Pop<T> {
    shown: T,
    open: f32,
}

impl<T: Copy + PartialEq> Pop<T> {
    fn towards(&mut self, want: T, dt: f32) {
        if self.shown == want {
            self.open += (1.0 - self.open) * (1.0 - (-24.0 * dt).exp());
        } else {
            self.open -= 13.0 * dt;
            if self.open < 0.3 {
                (self.shown, self.open) = (want, 0.3);
            }
        }
    }
}

/// Les paupières, qui battent quand cela leur chante.
#[derive(Clone, Copy, Debug)]
struct Blink {
    next: f32,
    /// Depuis combien de temps elles battent.
    since: Option<f32>,
}

impl Blink {
    const LONG: f32 = 0.17;

    /// De 0, ouvertes, à 1, fermées.
    fn beat(&mut self, dice: &mut Dice, dt: f32) -> f32 {
        self.next -= dt;
        if self.next < 0.0 && self.since.is_none() {
            self.since = Some(0.0);
        }
        let Some(since) = &mut self.since else { return 0.0 };
        *since += dt;
        let u = *since / Self::LONG;
        if u >= 1.0 {
            // Parfois deux fois de suite.
            let again = dice.next() < 0.2;
            *self = Self { next: if again { 0.07 } else { 1.4 + 5.0 * dice.next().powi(2) + dice.next() }, since: None };
            return 0.0;
        }
        smooth(0.0, 0.35, u) * (1.0 - smooth(0.5, 1.0, u))
    }
}

/// Le visage de quelqu'un.
#[derive(Component)]
pub struct Face {
    /// Joué quoi qu'il arrive : pour les scènes posées.
    pub plays: Option<Mood>,
    mood: Mood,
    /// Une émotion de passage, et les secondes qui lui restent.
    felt: Option<(Mood, f32)>,
    /// Ce qui vient d'attirer l'œil.
    drawn: Option<(Vec3, f32)>,
    mask: Mask,
    eyes: Pop<Eyes>,
    mouth: Pop<&'static str>,
    /// La syllabe en cours, et sa force.
    says: Option<(&'static str, f32)>,
    /// La fin d'une question : un sourcil se lève.
    asks: f32,
    blink: Blink,
    lid: f32,
    /// Où l'on regarde, dans le repère du corps : lacet, puis hauteur.
    aim: Vec2,
    head: Vec2,
    pupils: Vec2,
    /// Un petit coup d'œil ailleurs, et combien de temps encore. Au-dessous de zéro : on fait celui qui n'a rien vu.
    glance: Vec2,
    bored: f32,
    aloof: bool,
    /// On se méfie de quelqu'un.
    wary: bool,
    /// Ce que la route inspire, à vélo.
    road: Option<Mood>,
    /// Secondes de chute, et ce que le soleil a fait des paupières.
    fell: f32,
    tan: u8,
    dice: Dice,
}

impl Default for Face {
    fn default() -> Self {
        let mask = Mood::Calm.mask();
        Self {
            plays: None,
            mood: Mood::Calm,
            felt: None,
            drawn: None,
            mask,
            eyes: Pop { shown: mask.eyes, open: 1.0 },
            mouth: Pop { shown: mask.mouth, open: 1.0 },
            says: None,
            asks: 0.0,
            blink: Blink { next: 1.0, since: None },
            lid: 0.0,
            aim: Vec2::ZERO,
            head: Vec2::ZERO,
            pupils: Vec2::ZERO,
            glance: Vec2::ZERO,
            bored: 0.0,
            aloof: false,
            wary: false,
            road: None,
            fell: 0.0,
            tan: 0,
            dice: Dice::new(0),
        }
    }
}

impl Face {
    pub fn plays(mood: Mood) -> Self {
        Self { plays: Some(mood), ..default() }
    }
    /// Personne ne cligne des yeux sur une photo.
    pub fn blinks(&self) -> bool {
        self.blink.since.is_some()
    }
    fn feels(&mut self, mood: Mood, seconds: f32) {
        // Qui vient de se faire attraper reste penaud : ni la chute, ni les étoiles, ni un secret n'y changent rien.
        if mood == Mood::Sad || !matches!(self.felt, Some((Mood::Sad, _))) {
            self.felt = Some((mood, seconds));
        }
    }
    /// Un pas de temps : les émotions passent, le visage suit.
    fn step(&mut self, mood: Mood, droop: f32, dt: f32) {
        self.mood = mood;
        let mut want = mood.mask();
        want.lid.x = want.lid.x.max(droop);
        want.brow.z += self.asks * 1.6;
        want.brow.x += self.asks * 1.2;
        let f = 1.0 - (-13.0 * dt).exp();
        let m = &mut self.mask;
        m.brow += (want.brow - m.brow) * f;
        m.lid += (want.lid - m.lid) * f;
        m.flesh += (want.flesh - m.flesh) * f;
        self.eyes.towards(want.eyes, dt);
        match self.says {
            // Les syllabes n'attendent pas.
            Some((shape, _)) => self.mouth = Pop { shown: shape, open: 1.0 },
            None => self.mouth.towards(want.mouth, dt),
        }
        let beat = self.blink.beat(&mut self.dice, dt);
        self.lid = m.lid.x + (1.0 - m.lid.x) * beat;
    }
}

/// Le modèle que porte une pièce du visage : on ne le cherche que quand il change.
#[derive(Component, Clone, Copy)]
pub struct Shape(&'static str);

/// Une pièce du visage. Les paires portent leur côté : 1 à droite, -1 à gauche.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Eye(f32),
    Pupil(f32),
    Brow(f32),
    Mouth,
    Cheeks,
    Far,
}

/// Des cheveux aux sourcils, on assombrit : jusqu'au noir s'il le faut, pour qu'ils se détachent de la peau.
fn brows(hair: u32, skin: u32) -> u32 {
    let shade = |c: u32, k: f32| c.to_be_bytes().map(|v| (v as f32 * k) as u8);
    let light = |c: [u8; 4]| c.iter().map(|v| *v as f32).sum::<f32>();
    let soft = shade(hair, 0.6);
    let close = (light(soft) - light(shade(skin, 1.0))).abs() < 110.0;
    u32::from_be_bytes(if close { shade(hair, 0.22) } else { soft })
}

/// Donne un visage à ceux qui viennent d'apparaître ou de changer de tête.
pub fn dress(
    mut commands: Commands,
    (library, paints): (Res<Library>, Res<Paints>),
    mut changed: Query<(Entity, &Wears, &Figure, &mut Face, Option<&Children>), Changed<Wears>>,
    bits: Query<&Bit>,
) {
    for (who, Wears(l), f, mut face, children) in &mut changed {
        for c in children.into_iter().flatten().filter(|c| bits.contains(**c)) {
            commands.entity(*c).despawn();
        }
        (face.tan, face.dice) = (f.tan, Dice::new((f.seed * 9973.0) as u32));
        face.blink.next = 0.5 + 3.0 * face.dice.next();
        let skin = tanned(SKIN[l.skin as usize % SKIN.len()], f.tan);
        let hair = brows(HAIR[l.hair_color as usize % HAIR.len()], skin);
        commands.entity(who).with_children(|c| {
            let mut put = |bit: Bit, model: &'static str, from: f32, to: f32| {
                let range = VisibilityRange::abrupt(from, to);
                c.spawn((bit, Shape(model), piece(&library, &paints, model, hair, skin), Transform::default(), range, NotShadowCaster));
            };
            for s in [1.0, -1.0] {
                put(Bit::Eye(s), "eye1", 0.0, NEAR);
                put(Bit::Pupil(s), "pupil", 0.0, NEAR);
                put(Bit::Brow(s), "brow", 0.0, NEAR);
            }
            put(Bit::Mouth, "mouth:smile", 0.0, NEAR);
            put(Bit::Cheeks, "cheeks", 0.0, NEAR);
            put(Bit::Far, "face:calm", NEAR, 90.0);
        });
    }
}

// ------------------------------------------------------------ ce qu'on ressent

/// Ceux que touche un événement.
#[derive(Clone, Copy, PartialEq, Debug)]
enum To {
    One(BodyId),
    Near(Vec3, f32),
}

/// Qui réagit, comment, combien de temps, et ce qu'il regarde.
type Reaction = (To, Option<Mood>, f32, Option<Vec3>);

/// Ce qu'un événement fait aux visages. Le dernier de la liste a raison : le témoin d'abord, l'intéressé ensuite.
fn reactions(e: &Event, me: BodyId, place: impl Fn(BodyId) -> Option<Vec3>, bad: impl Fn(u16) -> bool) -> Vec<Reaction> {
    let one = |id: u8, mood, s| (To::One(id as BodyId), Some(mood), s, None);
    let near = |at: &[f32; 3], r, mood, s| (To::Near(Vec3::from(*at), r), mood, s, Some(Vec3::from(*at)));
    let around = |id: u8, r, mood, s| place(id as BodyId).map(|at| (To::Near(at, r), mood, s, Some(at + Vec3::Y * 0.9)));
    match e {
        Event::Prank { player, unseen, .. } => {
            let seen = around(*player, 8.0, Some(Mood::Wow), 0.9).filter(|_| !unseen);
            seen.into_iter().chain([one(*player, Mood::Sly, 2.6)]).collect()
        }
        Event::Punch { by, at, hit: true } => {
            vec![near(at, 6.0, Some(Mood::Wow), 0.7), near(at, 1.4, Some(Mood::Pain), 1.1), one(*by, Mood::Effort, 0.5)]
        }
        Event::Slap { by, at } => {
            vec![near(at, 6.0, Some(Mood::Joy), 1.4), near(at, 1.4, Some(Mood::Pain), 1.2), one(*by, Mood::Sly, 1.6)]
        }
        Event::Splat { at, .. } | Event::Burst { at, .. } => {
            vec![near(at, 8.0, None, 1.1), near(at, 3.2, Some(Mood::Wow), 0.7), near(at, 1.1, Some(Mood::Pain), 0.9)]
        }
        Event::Thud { at, force } if *force > 0.5 => vec![near(at, 5.0, None, 0.9)],
        Event::Honk { at, .. } => vec![near(at, 5.0, Some(Mood::Wow), 0.5)],
        Event::Eat { player, .. } => vec![one(*player, Mood::Joy, 1.5)],
        Event::Forage { player, k } => vec![one(*player, if bad(*k) { Mood::Yuck } else { Mood::Joy }, if bad(*k) { 3.0 } else { 1.5 })],
        Event::Dig { player, find, .. } => match find {
            Find::Stone => vec![one(*player, Mood::Pain, 0.6)],
            Find::Worm | Find::Junk(_) => vec![one(*player, Mood::Yuck, 1.3)],
            Find::Button | Find::Chest | Find::Hoard => vec![one(*player, Mood::Joy, 2.5)],
            Find::Nothing => vec![],
        },
        Event::Bite { player } => vec![one(*player, Mood::Wow, 0.6)],
        Event::Catch { player, fish, .. } => {
            let junk = fish.junk();
            let seen = around(*player, 7.0, Some(if junk { Mood::Laugh } else { Mood::Wow }), 1.4);
            seen.into_iter().chain([one(*player, if junk { Mood::Yuck } else { Mood::Joy }, 2.6)]).collect()
        }
        Event::Caught { player, by } => {
            vec![one(*player, Mood::Sad, 5.5), (To::One(by.body()), Some(Mood::Proud), 2.6, None)]
        }
        Event::Chased { player, by, on: true } => {
            vec![one(*player, Mood::Fear, 2.4), (To::One(by.body()), Some(Mood::Angry), 1.5, place(*player as BodyId))]
        }
        Event::Chased { player, on: false, .. } => vec![one(*player, Mood::Sly, 1.6)],
        Event::Launch { player, .. } => vec![one(*player, Mood::Wow, 1.0)],
        Event::Stun { player, seconds } => vec![one(*player, Mood::Pain, seconds.min(1.4))],
        Event::Shot { by, .. } => vec![(To::One(*by), Some(Mood::Effort), 0.5, None)],
        Event::Rocket { at, .. } | Event::Ufo { at } => vec![near(at, 70.0, Some(Mood::Wow), 1.8)],
        Event::Goal { at } => vec![near(at, 14.0, Some(Mood::Joy), 2.4)],
        Event::Pet { at } => vec![near(at, 1.9, Some(Mood::Joy), 1.7)],
        Event::Emote { player, emote: Emote::Laugh } => {
            let near = around(*player, 5.0, Some(Mood::Joy), 1.8);
            near.into_iter().chain([one(*player, Mood::Laugh, 2.0)]).collect()
        }
        Event::Secret { player, .. }
        | Event::Star { player, .. }
        | Event::Button { player, .. }
        | Event::Record { player, .. }
        | Event::Won { player, .. }
        | Event::Points { player, .. } => vec![one(*player, Mood::Joy, 1.8)],
        Event::Told { right, .. } => vec![(To::One(me), Some(if *right { Mood::Joy } else { Mood::Sad }), 2.2, None)],
        Event::FlashOver { ranking, .. } => ranking.first().map(|r| one(r.0, Mood::Proud, 3.0)).into_iter().collect(),
        _ => vec![],
    }
}

type Someone<'a> = (Entity, &'a mut Figure, &'a mut Face, &'a Transform, Option<&'a Body>, &'a Wears);

/// Les émotions naissent des événements et de ce qu'on est en train de vivre, puis s'éteignent.
pub fn feel(
    time: Res<Time>,
    (party, land, hour, hero, dazed, bubbles): (Res<Party>, Res<Land>, Res<Hour>, Res<Hero>, Res<Dazed>, Res<Bubbles>),
    talk: Res<Talk>,
    mut heard: MessageReader<Heard>,
    mut all: Query<Someone>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let me = party.me as BodyId;
    let state = party.state.as_ref();
    let place = |id: BodyId| if id == me { Some(hero.walker.at) } else { party.at(id).map(|p| p.at) };
    let bad = |k: u16| land.0.wild.get(k as usize).is_some_and(|w| w.kind == Growth::Shroom(3));
    let news: Vec<Reaction> = heard.read().flat_map(|Heard(e)| reactions(e, me, place, bad)).collect();
    let dark = sky::darkness(hour.phase) > 0.7;
    for (e, f, mut face, at, body, Wears(looks)) in &mut all {
        let id = if e == hero.body { Some(me) } else { body.map(|b| b.id) }.filter(|_| state.is_some());
        for (to, mood, seconds, look) in &news {
            let hit = match to {
                To::One(who) => id == Some(*who),
                To::Near(spot, r) => id.is_some() && at.translation.distance(*spot) < *r,
            };
            if hit {
                if let Some(mood) = mood {
                    face.feels(*mood, *seconds);
                }
                face.drawn = look.map(|p| (p, *seconds)).or(face.drawn);
            }
        }
        let fade = |left: &mut f32| {
            *left -= dt;
            *left > 0.0
        };
        face.felt = face.felt.and_then(|(m, mut left)| fade(&mut left).then_some((m, left)));
        face.drawn = face.drawn.and_then(|(p, mut left)| fade(&mut left).then_some((p, left)));
        // Une longue chute finit par faire peur, et l'on en sort tout ébouriffé.
        if f.stance == Stance::Fall {
            face.fell += dt;
        } else if std::mem::take(&mut face.fell) > 0.9 {
            face.feels(Mood::Wow, 0.7);
        }
        let mut live = None;
        if let (Some(state), Some(id)) = (state, id) {
            let first = matches!(&state.stage, Stage::Ceremony(c) if c.ranking.first().is_some_and(|r| r.0 as BodyId == id));
            if let Some(p) = state.player(id as u8).filter(|_| id < FOLK) {
                live = match p.seat {
                    _ if first => Some(Mood::Proud),
                    _ if p.fx == Some(Fx::Woozy) => Some(Mood::Yuck),
                    _ if p.fx == Some(Fx::Starry) => Some(Mood::Starry),
                    Some(Seat::Swing(_) | Seat::Slide | Seat::Sled | Seat::Roundabout) => Some(Mood::Joy),
                    _ => None,
                };
            }
            if dazed.0.get(&id).is_some_and(|until| t < *until) {
                live = Some(Mood::Dizzy);
            }
            let speech = bubbles.speech(id);
            face.says = speech.and_then(|(text, since)| syllable(text, looks.child, since)).or_else(|| talk.lips(id, t));
            face.asks = speech.map_or(0.0, |(text, since)| rises(text, looks.child, since));
        } else {
            let line = "Et patati, et patata ! Oh, regardez !";
            face.says = f.talking.then(|| syllable(line, looks.child, t % 2.4)).flatten();
        }
        let sure = matches!(f.stance, Stance::Dizzy | Stance::Lie).then(|| posed(f.stance, 0.0)).flatten();
        let mood = (face.plays.or(sure).or(live.filter(|m| matches!(m, Mood::Proud | Mood::Dizzy | Mood::Starry))))
            .or(face.felt.map(|m| m.0))
            .or(posed(f.stance, face.fell).or(face.road))
            .or(f.sad.then_some(Mood::Angry))
            .or(live)
            .or(face.wary.then_some(Mood::Wary))
            .or((dark && f.pace < 0.1 && !f.talking).then_some(Mood::Sleepy))
            .unwrap_or_default();
        let droop = if looks.child { 0.0 } else { 0.1 + 0.13 * f.seed };
        face.step(mood, droop, dt);
    }
}

// ------------------------------------------------------------ ce qu'on dit

/// La forme que donne une lettre à la bouche.
fn vowel(c: char) -> Option<&'static str> {
    Some(match c {
        'a' | 'à' | 'â' | 'A' | 'À' | 'Â' => "mouth:a",
        'o' | 'ô' | 'u' | 'ù' | 'û' | 'œ' | 'O' | 'Ô' | 'U' => "mouth:o",
        'e' | 'é' | 'è' | 'ê' | 'i' | 'î' | 'ï' | 'y' | 'E' | 'É' | 'È' | 'Ê' | 'I' | 'Î' | 'Y' => "mouth:i",
        _ => return None,
    })
}

/// La syllabe en cours, `since` secondes après le début de la phrase : la même cadence que `babble`.
fn syllable(text: &str, child: bool, since: f32) -> Option<(&'static str, f32)> {
    let mut letters = text.chars().peekable();
    let blip = if child { 0.07 } else { 0.085 };
    let loud = if text.contains('!') { 1.25 } else { 1.0 };
    let mut at = 0.01;
    while letters.peek().is_some() {
        let four: [_; 4] = std::array::from_fn(|_| letters.next());
        let long = blip * if four[3] == Some(' ') { 1.8 } else { 1.2 };
        let u = (since - at) / blip;
        if since < at + long {
            let shape = four.into_iter().flatten().find_map(vowel).unwrap_or("mouth:flat");
            // Entre deux mots, on reprend son souffle.
            let open = smooth(-0.1, 0.25, u) * (1.0 - smooth(0.85, 1.3, u));
            return Some(if open < 0.2 { ("mouth:flat", 1.0) } else { (shape, (0.45 + 0.6 * open) * loud) });
        }
        at += long;
    }
    None
}

/// Le sourcil qui monte à la fin d'une question.
fn rises(text: &str, child: bool, since: f32) -> f32 {
    if !text.trim_end().ends_with('?') {
        return 0.0;
    }
    let long = text.chars().count() as f32 / 4.0 * if child { 0.09 } else { 0.11 };
    smooth(long * 0.4, long * 0.9, since) * (1.0 - smooth(long + 0.9, long + 1.5, since))
}

// ------------------------------------------------------------ où l'on regarde

/// Quelqu'un à regarder.
struct Sight {
    id: BodyId,
    at: Vec3,
    talks: bool,
    shady: bool,
}

/// La part de la tête dans un regard. Les yeux partent d'abord, et font seuls les petits écarts.
fn turn(aim: Vec2, pace: f32) -> Vec2 {
    let most = vec2(0.95 - 0.4 * pace.min(1.0), 0.42);
    let past = |a: f32, still: f32| (a.abs() - still).max(0.0).copysign(a) * 0.85;
    vec2(past(aim.x, 0.14), past(aim.y, 0.1)).clamp(-most, most)
}

/// L'écart de la pupille sur le blanc de l'œil, sans jamais en sortir. `eye` : ce qu'il reste à couvrir, en radians.
fn roam(eye: Vec2, size: f32) -> Vec2 {
    let room = vec2(0.037 - 0.0245 * size, 0.047 - 0.032 * size);
    (eye * vec2(0.026, 0.03) / room).clamp_length_max(1.0) * room
}

/// Où sont les yeux de quelqu'un, au-dessus de ses pieds.
fn tall(size: f32) -> Vec3 {
    Vec3::Y * size * 0.7
}

pub fn look(
    time: Res<Time>,
    (party, hero, eye, shown, bubbles, solid): (Res<Party>, Res<Hero>, Res<Eye>, Res<Shown>, Res<Bubbles>, Res<Solid>),
    mut all: Query<Someone>,
    mut were: Local<HashMap<BodyId, Vec3>>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let me = party.me as BodyId;
    let mine = all.get(hero.body).ok().map(|h| h.1.stance);
    let mut sights = vec![];
    let mut thrown = vec![];
    if let Some(state) = &party.state {
        for p in state.players.iter().filter(|p| p.online) {
            let id = p.id as BodyId;
            let Some(at) = shown.0.get(&id) else { continue };
            let stance = if id == me { mine } else { party.at(id).map(|p| p.stance) };
            let shady = p.hold.is_some() || matches!(stance, Some(Stance::Sneak | Stance::Ninja));
            sights.push(Sight { id, at: *at + tall(1.25), talks: bubbles.speech(id).is_some(), shady });
        }
        for f in &state.folk {
            let id = f.who.body();
            let Some(at) = shown.0.get(&id) else { continue };
            let size = if f.who.sheet().looks.child { 1.25 } else { 1.7 };
            sights.push(Sight { id, at: *at + tall(size), talks: bubbles.speech(id).is_some(), shady: false });
        }
        // Ce qui vole attire l'œil, sauf ce que quelqu'un chevauche.
        for p in state.props.iter().filter(|p| state.players.iter().all(|q| q.ride != Some(p.id))) {
            let Some(at) = shown.0.get(&p.id) else { continue };
            let speed = were.insert(p.id, *at).map_or(0.0, |was| was.distance(*at) / dt);
            if (4.0..60.0).contains(&speed) {
                thrown.push(*at);
            }
        }
        were.retain(|id, _| shown.0.contains_key(id));
    }
    for (e, mut f, mut face, at, body, _) in &mut all {
        let face = &mut *face;
        let id = if e == hero.body { Some(me) } else { body.map(|b| b.id) }.filter(|_| party.on());
        // De petits coups d'œil, au hasard ; et parfois, on ignore son voisin.
        face.bored -= dt;
        if face.bored < 0.0 {
            let d = &mut face.dice;
            face.bored = d.range(0.7, 3.4);
            face.aloof = d.next() < 0.35;
            face.glance = if d.next() < 0.45 { Vec2::ZERO } else { vec2(d.range(-0.6, 0.6), d.range(-0.16, 0.2)) };
        }
        let Some(id) = id else {
            // Une scène posée : la tête est déjà tournée, les yeux finissent le geste.
            face.aim = vec2(f.gaze.x, -f.gaze.y) * 1.3 + face.glance * 0.35;
            continue;
        };
        // Là où est vraiment la tête, assis ou debout.
        let eyes = at.transform_point(f.head.translation + tall(f.size * 0.3));
        let back = at.rotation.inverse();
        let way = |p: Vec3| {
            let d = back * (p - eyes);
            vec2(d.x.atan2(d.z), d.y.atan2(d.xz().length()))
        };
        let seen = |p: &Vec3, far: f32| p.distance(eyes) < far && way(*p).x.abs() < 1.85;
        let closest = |far: f32, which: &dyn Fn(&Sight) -> bool| {
            let there = sights.iter().filter(|s| s.id != id && which(s) && seen(&s.at, far));
            there.map(|s| s.at).min_by(|a, b| a.distance_squared(eyes).total_cmp(&b.distance_squared(eyes)))
        };
        face.road = None;
        if matches!(f.stance, Stance::Pedal | Stance::Pillion | Stance::Drive) {
            let (m, nose) = (&f.memory, at.rotation * Vec3::Z);
            let (speed, reach) = (m.speed(), (m.speed() * 0.6).max(0.1));
            // Un mur, ou quelqu'un, droit devant. Celui avec qui l'on partage le vélo ne compte pas.
            let wall = solid.0.sweep(at.translation + Vec3::Y * 0.15, nose, 0.25, reach);
            let someone = closest(reach + 0.5, &|s| way(s.at).x.abs() < 0.3 && s.at.distance(eyes) > 1.1);
            let gap = someone.map_or(wall, |p| wall.min(p.distance(eyes)));
            let clear = if gap < reach { gap / speed.max(0.1) } else { f32::MAX };
            face.road = match f.stance {
                Stance::Drive => raced(speed, clear),
                s => ridden(speed, m.haste(), nose.y, clear, s == Stance::Pedal),
            };
            if face.road == Some(Mood::Fear) {
                face.feels(Mood::Fear, 0.5);
            }
        }
        let villager = folk(id).is_some();
        let shady = if villager { closest(9.0, &|s| s.shady) } else { None };
        face.wary = shady.is_some();
        let bobber = party.state.as_ref().and_then(|s| s.player(id as u8)).filter(|_| id < FOLK).and_then(|p| p.line);
        // Celui qu'on dirige regarde là où pointe la caméra, tant que son cou le permet.
        let ahead = (id == me).then(|| eyes + Quat::from_rotation_y(eye.yaw) * vec3(0.0, -eye.pitch * 3.0 + 0.6, -10.0));
        let busy =
            matches!(f.stance, Stance::Dizzy | Stance::Lie | Stance::Bask | Stance::Held | Stance::Swim | Stance::Climb | Stance::Laugh);
        let to = (face.drawn.map(|d| d.0).filter(|p| seen(p, 120.0)))
            .or(thrown.iter().copied().find(|p| seen(p, 9.0) && p.distance(eyes) > 0.9))
            .or(bobber.map(|l| Vec3::from(l.at)).filter(|p| seen(p, 40.0)))
            .or(closest(7.0, &|s| s.talks))
            .or(ahead.filter(|p| seen(p, 99.0)))
            .or(shady)
            .or(closest(if villager { 5.5 } else { 3.5 }, &|_| true).filter(|_| !face.aloof || f.talking))
            .filter(|_| !busy);
        let aim = to.map_or(face.glance, |p| way(p) + face.glance * 0.12);
        // Un grand coup d'œil fait souvent battre les paupières.
        if aim.distance(face.aim) > 0.7 && face.blink.since.is_none() && face.dice.next() < 0.4 {
            face.blink.next = 0.0;
        }
        face.aim = aim;
        let want = if busy { Vec2::ZERO } else { turn(aim, f.pace) };
        face.head += (want - face.head) * (1.0 - (-7.0 * dt).exp());
        f.gaze = vec2(face.head.x, -face.head.y);
    }
}

// ------------------------------------------------------------ ce qu'on voit

/// Un point du devant de la tête, comme `onFace` dans `tools/models`.
fn on_face(x: f32, y: f32) -> Vec3 {
    let (u, v) = (x / 0.225, (y - 0.205) / 0.208);
    vec3(x, y, 0.004 + (1.0 - u * u - v * v).max(0.0).sqrt() * 0.21)
}

/// Pose chaque pièce sur la tête, une fois celle-ci en place.
pub fn show(
    time: Res<Time>,
    library: Res<Library>,
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut all: Query<(&Figure, &mut Face, &Children, &Wears, &GlobalTransform)>,
    mut bits: Query<(&Bit, &mut Shape, &mut Transform, &mut Visibility, &mut Mesh3d, &mut MeshTag)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let eye = eye.iter().next().map_or(Vec3::ZERO, |e| e.translation());
    for (f, mut face, children, Wears(looks), at) in &mut all {
        // Où l'œil doit encore aller, une fois la tête tournée.
        let (yaw, up) = (face.aim.x, face.aim.y);
        let d = f.head.rotation.inverse() * vec3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
        let left = vec2(d.x.atan2(d.z.max(0.05)), d.y.clamp(-1.0, 1.0).asin());
        let left = if face.mood == Mood::Yuck { left + Vec2::from_angle(t * 4.0) * 0.18 } else { left };
        let mut pupils = face.pupils;
        pupils += (left - pupils) * (1.0 - (-34.0 * dt).exp());
        face.pupils = pupils;

        // À sa première image, on ne sait pas encore où il est : on place tout.
        let close = face.is_added() || at.translation().distance(eye) < NEAR + 4.0;
        let paint = (face.tan != f.tan).then(|| tanned(SKIN[looks.skin as usize % SKIN.len()], f.tan));
        face.tan = f.tan;
        let m = face.mask;
        let size = m.flesh.x;
        // Quand l'œil descend, la paupière l'accompagne.
        let lid = (face.lid + (-pupils.y - 0.1).max(0.0) * 0.35).min(1.0);
        let level = (lid * 6.0).round() as usize;
        let open = face.eyes.shown == Eyes::Open;
        let (shape, gape) = match face.says {
            Some((shape, k)) => (shape, k),
            None => (face.mouth.shown, face.mouth.open * m.flesh.z),
        };
        // On rit à gorge déployée, et l'on respire en dormant.
        let gape = match face.mood {
            Mood::Laugh if face.says.is_none() => gape * (0.92 + 0.2 * (t * 17.0 + f.seed * 9.0).sin()),
            Mood::Asleep => gape * (0.85 + 0.3 * (t * 1.7 + f.seed * 20.0).sin()),
            _ => gape,
        };
        for c in children {
            let Ok((bit, mut was, mut at, mut seen, mut mesh, mut tag)) = bits.get_mut(*c) else { continue };
            if !close && paint.is_none() && *bit != Bit::Far {
                continue;
            }
            if let Some(skin) = paint {
                repaint(&mut tag, skin);
            }
            let socket = |s: f32| {
                Transform::from_translation(on_face(0.077 * s, 0.198) - Vec3::Z * 0.005).with_rotation(Quat::from_rotation_y(0.36 * s))
            };
            let (model, place, there) = match bit {
                Bit::Eye(s) => {
                    let model = match face.eyes.shown {
                        Eyes::Open => ["eye0", "eye1", "eye2", "eye3", "eye4", "eye5", "eye6"][level],
                        Eyes::Joy => "eye:joy",
                        Eyes::Tight => "eye:tight",
                        Eyes::Dizzy => "eye:dizzy",
                        Eyes::Star => "eye:star",
                    };
                    let roll = match face.eyes.shown {
                        Eyes::Open => m.lid.y * s,
                        Eyes::Dizzy => -t * 7.0 * s,
                        Eyes::Star => (t * 2.2 + s).sin() * 0.3,
                        Eyes::Tight if *s < 0.0 => PI,
                        _ => 0.0,
                    };
                    let squash = vec3(1.0, face.eyes.open.max(0.12), 1.0);
                    (model, socket(*s) * Transform::from_scale(squash) * Transform::from_rotation(Quat::from_rotation_z(roll)), true)
                }
                Bit::Pupil(s) => {
                    let o = roam(pupils, size);
                    let bulge = 0.013 * (1.0 - (o.x / 0.037).powi(2) - (o.y / 0.047).powi(2)).max(0.0).sqrt();
                    let lean = Quat::from_rotation_y(o.x * 8.0) * Quat::from_rotation_x(-o.y * 6.0);
                    let on = Transform { translation: vec3(o.x, o.y, bulge - 0.0008), rotation: lean, scale: vec3(size, size, 1.0) };
                    ("pupil", socket(*s) * on, open && level < 6)
                }
                Bit::Brow(s) => {
                    let alone = if *s > 0.0 { m.brow.z } else { -0.25 * m.brow.z };
                    let up = 0.26 + 0.01 * (m.brow.x + alone);
                    // Froncés, ils se rapprochent aussi.
                    let x = 0.082 - 0.012 * m.brow.y.max(0.0);
                    let turn = Quat::from_rotation_y(0.36 * s)
                        * Quat::from_rotation_x(-0.28 - (up - 0.26) * 5.0)
                        * Quat::from_rotation_z(m.brow.y * s);
                    let thick = if looks.child { 1.0 } else { 1.25 };
                    ("brow", Transform { translation: on_face(x * s, up), rotation: turn, scale: vec3(1.05, thick, 1.0) }, true)
                }
                Bit::Mouth => {
                    // Une barbe pousse les lèvres vers l'avant.
                    let lips = on_face(0.0, 0.115) + if looks.beard { vec3(0.0, -0.003, 0.02) } else { Vec3::ZERO };
                    let wide = 1.0 + (1.0 - gape) * 0.18;
                    (shape, Transform::from_translation(lips).with_scale(vec3(wide, gape.max(0.2), 1.0)), true)
                }
                Bit::Cheeks => {
                    // Elles sortent de la peau en rougissant.
                    let k = 0.93 + 0.07 * m.flesh.y;
                    let mid = vec3(0.0, 0.205, 0.004);
                    let lift = Vec3::Y * 0.006 * m.flesh.y;
                    ("cheeks", Transform::from_translation(mid * (1.0 - k) + lift).with_scale(Vec3::splat(k)), m.flesh.y > 0.05)
                }
                Bit::Far => (face.mood.far(), Transform::IDENTITY, true),
            };
            *at = f.head * place;
            if was.0 != model {
                (was.0, mesh.0) = (model, library.get(model).mesh.clone());
            }
            seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pupils_never_leave_the_eye() {
        for size in [0.55, 0.8, 1.0, 1.1] {
            for k in 0..64 {
                let far = Vec2::from_angle(k as f32 * 0.1) * 9.0;
                let o = roam(far, size);
                assert!(o.x.abs() + 0.0245 * size < 0.0371 && o.y.abs() + 0.032 * size < 0.0471, "{size} {o}");
            }
        }
        assert_eq!(roam(Vec2::ZERO, 1.0), Vec2::ZERO);
    }

    #[test]
    fn necks_have_limits_and_eyes_lead() {
        for k in -40..=40 {
            let a = k as f32 * 0.08;
            for pace in [0.0, 0.5, 1.3] {
                let h = turn(vec2(a, a), pace);
                assert!(h.x.abs() <= 0.95 && h.y.abs() <= 0.42 && h.x.abs() <= a.abs());
            }
        }
        // Un petit écart ne bouge que les yeux.
        assert_eq!(turn(vec2(0.1, -0.05), 0.0), Vec2::ZERO);
    }

    #[test]
    fn every_mood_settles_then_fades() {
        for mood in Mood::ALL {
            for dt in [0.05, 1.0 / 60.0, 1.0 / 240.0] {
                let mut face = Face::default();
                let calm = Mood::Calm.mask();
                let run = |face: &mut Face, mood: Mood, seconds: f32| {
                    for _ in 0..(seconds / dt) as usize {
                        face.step(mood, 0.0, dt);
                        let m = face.mask;
                        assert!(m.brow.is_finite() && m.lid.is_finite() && m.flesh.is_finite());
                        assert!((0.0..=1.0).contains(&face.lid) && (0.0..=1.0).contains(&face.mouth.open));
                    }
                };
                run(&mut face, mood, 1.0);
                assert_eq!((face.eyes.shown, face.mouth.shown), (mood.mask().eyes, mood.mask().mouth), "{mood:?}");
                assert!(face.mask.brow.distance(mood.mask().brow) < 0.02);
                run(&mut face, Mood::Calm, 1.0);
                assert_eq!((face.eyes.shown, face.mouth.shown), (calm.eyes, calm.mouth), "{mood:?}");
                assert!(face.mask.brow.length() < 0.02 && face.mask.flesh.distance(calm.flesh) < 0.02, "{mood:?}");
            }
        }
    }

    #[test]
    fn eyelids_beat_now_and_then() {
        let (mut blink, mut dice) = (Blink { next: 1.0, since: None }, Dice::new(4));
        let (mut beats, mut shut, mut was) = (0, 0.0_f32, false);
        for _ in 0..60 * 60 {
            let k = blink.beat(&mut dice, 1.0 / 60.0);
            assert!((0.0..=1.0).contains(&k));
            (beats, shut) = (beats + (blink.since.is_some() && !was) as u32, shut.max(k));
            was = blink.since.is_some();
        }
        assert!((12..45).contains(&beats) && shut > 0.95, "{beats} battements en une minute, fermés à {shut}");
    }

    #[test]
    fn lips_follow_the_words() {
        let shapes = |text: &str| -> Vec<&'static str> {
            let all = (0..400).map_while(|k| syllable(text, true, k as f32 * 0.01)).map(|s| s.0);
            let mut all: Vec<_> = all.filter(|s| *s != "mouth:flat").collect();
            all.dedup();
            all
        };
        assert_eq!(shapes("Oh ! La ! Oh !"), ["mouth:o", "mouth:a", "mouth:o"]);
        assert_eq!(shapes("Hiii"), ["mouth:i"]);
        assert!(syllable("Hé !", true, 5.0).is_none() && syllable("", false, 0.0).is_none());
        let loud = |text| (0..99).filter_map(|k| syllable(text, false, k as f32 * 0.01)).fold(0.0_f32, |a, s| a.max(s.1));
        assert!(loud("Pas ma tarte !") > loud("Pas ma tarte."));
        assert!(rises("Ah bon ?", true, 0.3) > 0.5 && rises("Ah bon.", true, 0.3) == 0.0 && rises("Ah bon ?", true, 9.0) == 0.0);
    }

    #[test]
    fn the_road_shows_on_the_face() {
        let calm = f32::MAX;
        assert_eq!(ridden(6.0, 0.0, 0.0, calm, true), None);
        assert_eq!(ridden(3.0, 1.2, 0.0, calm, true), Some(Mood::Effort));
        assert_eq!(ridden(4.0, 0.0, 0.2, calm, true), Some(Mood::Effort));
        assert_eq!(ridden(9.0, 0.3, -0.15, calm, true), Some(Mood::Joy));
        assert_eq!(ridden(9.0, 0.3, -0.15, 0.3, true), Some(Mood::Fear));
        // Derrière, on profite.
        assert_eq!(ridden(8.0, 1.0, 0.2, calm, false), Some(Mood::Joy));
        // À l'arrêt devant un mur, il n'y a rien à craindre.
        assert_eq!(ridden(0.2, 0.0, 0.0, 0.1, true), None);
    }

    #[test]
    fn a_blow_hurts_who_takes_it_not_who_gives_it() {
        let e = Event::Punch { by: 2, at: [0.0; 3], hit: true };
        let all = reactions(&e, 0, |_| None, |_| false);
        assert_eq!(all.last().map(|r| (r.0, r.1)), Some((To::One(2), Some(Mood::Effort))));
        assert!(all.iter().any(|r| r.1 == Some(Mood::Pain) && matches!(r.0, To::Near(_, r) if r < 2.0)));
        // Attrapé, puis sonné, puis lancé en l'air avec un secret à la clef : on reste penaud.
        let mut face = Face::default();
        let who = game::Who::Groseille;
        let after = [
            Event::Caught { player: 1, by: who },
            Event::Stun { player: 1, seconds: 2.0 },
            Event::Launch { player: 1, vel: [0.0; 3], loose: 1.0 },
            Event::Secret { player: 1, k: 0, points: 40 },
        ];
        for (to, mood, seconds, _) in after.iter().flat_map(|e| reactions(e, 0, |_| None, |_| false)) {
            if let (To::One(1), Some(mood)) = (to, mood) {
                face.feels(mood, seconds);
            }
        }
        assert_eq!(face.felt.map(|f| f.0), Some(Mood::Sad));
        let boot = Event::Forage { player: 1, k: 7 };
        assert_eq!(reactions(&boot, 0, |_| None, |k| k == 7)[0].1, Some(Mood::Yuck));
    }
}
