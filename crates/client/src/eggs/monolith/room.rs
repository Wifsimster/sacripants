//! La chambre blanche : un gardien poli et vexé, son nom qui bat, ses quatre mémoires, et soi-même qui déjeune.

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use game::eggs::monolith::{ASLEEP, CONVINCED, ROOM as STEP, SULKS, ajar};
use game::{Event, Looks, Stance};
use world::beyond::{BOARD, CLOCK, DOOR, KEEPER, MEMORY, ROOM, chair, in_room};
use world::noise::{mix, smooth};
use world::whispers::ALIAS;

use super::{show, tale, void};
use crate::cast::Shown;
use crate::eye::Eye;
use crate::look::Paints;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::party::{Heard, Party};
use crate::rig::{Figure, Wears};
use crate::sound::{Cut, Noise, Play};

/// Ce qui bouge dans la chambre.
#[derive(Component, Clone, Copy, PartialEq)]
enum Bit {
    /// Le battant : 1 à gauche de qui entre, -1 à droite.
    Leaf(f32),
    /// Derrière la porte.
    Outside,
    Frame,
    Ball,
    Glow,
    Shine,
    Lid,
    Board,
    /// Un volet du tableau, et ce qu'il montre : son nom, ou la lettre d'après.
    Flap(usize, bool),
    /// Une mémoire en place, et la même par terre.
    Plug(usize),
    Dead(usize),
    Hour,
    Minute,
    Pendulum,
}

/// Soi-même, plus tard.
#[derive(Component)]
struct Older;

/// Où en est le gardien : ce que tout le monde a pu voir et entendre de lui.
#[derive(Resource, Default)]
struct Mind {
    /// Mémoires retirées. S'il s'est laissé convaincre, il garde les autres.
    pulled: usize,
    /// Depuis quand chacune est dehors.
    out: [f32; 4],
    /// Il parle, il boude, et le vieux bavarde, jusqu'à ces instants.
    speaks: f32,
    sulks: f32,
    chats: f32,
    /// Ce qui passe d'une valeur à l'autre en douceur : le regard, la paupière, la braise.
    gaze: Vec3,
    lid: f32,
    ember: f32,
}

/// Il bat d'un cran toutes les tant de secondes, et le montre pendant tant.
const EVERY: f64 = 7.0;
const TELL: f64 = 1.5;

pub fn plug(app: &mut App) {
    app.init_resource::<Mind>().add_systems(Startup, build).add_systems(Update, (follow, furnish, older).chain());
}

fn build(mut commands: Commands, library: Res<Library>, paints: Res<Paints>) {
    let hidden = (Transform::default(), NotShadowCaster, Visibility::Hidden);
    let mut bits = vec![
        (Bit::Leaf(1.0), "whiteDoor"),
        (Bit::Leaf(-1.0), "whiteDoor"),
        (Bit::Frame, "keeperFrame"),
        (Bit::Ball, "keeperBall"),
        (Bit::Glow, "keeperGlow"),
        (Bit::Shine, "keeperShine"),
        (Bit::Lid, "keeperLid"),
        (Bit::Board, "keeperBoard"),
        (Bit::Hour, "clockHour"),
        (Bit::Minute, "clockMinute"),
        (Bit::Pendulum, "pendulum"),
    ];
    bits.extend((0..4).flat_map(|k| [(Bit::Plug(k), "keeperPlug"), (Bit::Dead(k), "keeperDead")]));
    for (bit, model) in bits {
        commands.spawn((bit, piece(&library, &paints, model, WHITE, WHITE), hidden.clone()));
    }
    for (k, next, letter) in letters() {
        commands.spawn((Bit::Flap(k, next), piece(&library, &paints, &format!("flap{letter}"), WHITE, WHITE), hidden.clone()));
    }
    // Le même ciel que dans la pierre, à la taille d'une porte.
    let shape = library.get("monolith");
    commands.spawn((Bit::Outside, Mesh3d(shape.mesh.clone()), MeshMaterial3d(paints.void.clone()), shape.bounds, void(0, 0.0), hidden));
}

/// Tient à jour ce que le gardien sait, voit et entend. Et ce qu'on entend de lui.
fn follow(
    time: Res<Time>,
    (party, eye, shown): (Res<Party>, Res<Eye>, Res<Shown>),
    mut mind: ResMut<Mind>,
    mut heard: MessageReader<Heard>,
    (mut play, mut cut): (MessageWriter<Play>, MessageWriter<Cut>),
    mut specks: ResMut<Specks>,
    (mut was, mut open, mut beat): (Local<Option<u8>>, Local<f32>, Local<bool>),
) {
    let now = time.elapsed_secs();
    let here = tale(&party).filter(|(s, _)| s.step >= STEP);
    let keeper = ROOM + KEEPER;
    for Heard(e) in heard.read() {
        let Event::Shout { at, text } = e else { continue };
        let (at, long) = (Vec3::from(*at), 0.4 + text.chars().count() as f32 * 0.06);
        if at.distance(keeper) < 1.5 {
            mind.speaks = now + long;
            if SULKS.contains(&text.as_str()) {
                mind.sulks = now + 7.0;
            }
        } else if at.distance(chair(0).at) < 2.0 {
            mind.chats = now + long;
        }
    }
    let Some((s, age)) = here else {
        *was = None;
        *mind = Mind::default();
        return;
    };
    let inside = in_room(eye.target);
    if s.step <= ASLEEP {
        let pulled = usize::from(s.step - STEP);
        for k in mind.pulled..pulled {
            mind.out[k] = now;
        }
        mind.pulled = pulled;
    }
    // Il n'y a de bruit que pour qui voit la mémoire sortir : pas pour qui arrive après.
    let before = was.replace(s.step);
    if inside && before.is_some_and(|b| b != s.step) && (STEP + 1..=ASLEEP).contains(&s.step) {
        let k = mind.pulled - 1;
        const VERSES: [Noise; 4] = [Noise::Verse1, Noise::Verse2, Noise::Verse3, Noise::Verse4];
        play.write(Play::at(Noise::Unplug, ROOM + socket(k)));
        for _ in 0..14 {
            let mut one = |a: f32, b: f32| specks.dice.range(a, b);
            let mut s = Speck::new(Sort::Spark, ROOM + socket(k), one(0.03, 0.06), one(0.3, 0.7), 0xffb04a);
            (s.vel, s.fall) = (vec3(one(-1.2, 1.2), one(0.0, 1.8), one(-2.0, -0.4)), 6.0);
            specks.add(s);
        }
        if k > 0 {
            cut.write(Cut(VERSES[k - 1]));
        }
        play.write(Play::at(VERSES[k], keeper).after(0.35));
        mind.speaks = now + [3.6, 4.4, 5.8, 9.0][k];
    }
    let door = ajar(s.step, age);
    if inside && door > 0.0 && *open == 0.0 && door < 0.5 {
        play.write(Play::at(Noise::Hinge, ROOM + DOOR + Vec3::Y));
    }
    *open = door;
    let tells = telling(&party, s.step);
    if inside && std::mem::replace(&mut *beat, tells) != tells {
        play.write(Play::at(Noise::Flap, ROOM + BOARD).loud(0.6));
    }

    // Il regarde le plus proche, avec un temps de retard. À la porte, il regarde ses pieds.
    let dt = time.delta_secs();
    let ease = |k: f32| 1.0 - (-k * dt).exp();
    let faces = party.state.iter().flat_map(|s| &s.players).filter_map(|p| shown.0.get(&(p.id.into()))).filter(|at| in_room(**at));
    let near = faces.min_by(|a, b| a.distance(keeper).total_cmp(&b.distance(keeper))).copied().unwrap_or(ROOM);
    // Vu de lui, la pièce est devant.
    let to = Quat::from_rotation_y(PI) * (near + Vec3::Y * 1.1 - keeper).normalize();
    let asleep = if s.step == ASLEEP { smooth(2.5, 6.0, age) } else { 0.0 };
    let want = if now < mind.sulks { vec3(0.55, 0.5, 0.7) } else { to.lerp(vec3(0.0, -0.6, 0.8), asleep) };
    mind.gaze = mind.gaze.lerp(want, ease(4.0));
    let tired = mind.pulled as f32;
    let blink = smooth(0.0, 0.08, (now * 0.21).fract()) * (1.0 - smooth(0.02, 0.1, (now * 0.21).fract()));
    let lid = match s.step {
        CONVINCED => -1.3,
        _ if now < mind.sulks => -0.2,
        _ => mix(-1.12 + 0.17 * tired, 0.4, asleep),
    };
    mind.lid += (lid + blink * 0.7 - mind.lid) * ease(9.0);
    // Sa voix fait gonfler la braise ; chaque mémoire en moins la fait pâlir.
    let life = (1.0 - 0.17 * tired) * (1.0 - asleep);
    let voice = if now < mind.speaks { 0.55 + 0.45 * (now * 11.0 / (1.0 + tired * 0.6)).sin() } else { 0.0 };
    let ember = life * (0.9 + 0.05 * (now * 1.7).sin() + 0.55 * voice);
    mind.ember += (ember - mind.ember) * ease(16.0);
    if inside && mind.ember > 0.05 {
        let mut halo = Speck::new(Sort::Halo, keeper - Vec3::Z * 0.55 + turned(mind.gaze) * 0.1, 0.9 + 0.5 * mind.ember, 1.0, 0xff3a22);
        halo.alpha = 0.16 * mind.ember;
        specks.hold(halo, 0.4);
    }
}

/// Les volets : le faux nom du gardien, et derrière sa première lettre, celle qui la suit. C'est tout le secret.
fn letters() -> impl Iterator<Item = (usize, bool, char)> {
    let first = ALIAS.bytes().take(1).map(|c| (0, true, char::from(c + 1)));
    ALIAS.chars().enumerate().map(|(k, c)| (k, false, c)).chain(first)
}
/// La prise de cette mémoire, dans la chambre.
fn socket(k: usize) -> Vec3 {
    MEMORY + vec3(-(k as f32 - 1.5) * 0.3, 1.4, -0.12)
}
/// Du repère du gardien, qui tourne le dos au mur, à celui de la chambre.
fn turned(v: Vec3) -> Vec3 {
    vec3(-v.x, v.y, -v.z)
}
/// Le premier volet montre-t-il la lettre d'après ? Une fois convaincu, il ne s'en cache plus.
fn telling(party: &Party, step: u8) -> bool {
    step == CONVINCED || party.clock().rem_euclid(EVERY) > EVERY - TELL
}

fn furnish(
    time: Res<Time>,
    (party, eye, mind): (Res<Party>, Res<Eye>, Res<Mind>),
    mut bits: Query<(&Bit, &mut Transform, &mut Visibility, &mut MeshTag)>,
) {
    let here = tale(&party).filter(|(s, _)| s.step >= STEP && in_room(eye.target));
    let Some((s, age)) = here else {
        bits.iter_mut().for_each(|(_, _, mut seen, _)| show(&mut seen, false));
        return;
    };
    let (now, clock) = (time.elapsed_secs(), party.clock());
    let wall = |at: Vec3| Transform::from_translation(ROOM + at).with_rotation(Quat::from_rotation_y(PI));
    let door = ajar(s.step, age);
    let tells = telling(&party, s.step);
    // Depuis combien de temps ce volet a tourné.
    let turn = clock.rem_euclid(EVERY) as f32;
    let since = if tells { turn - (EVERY - TELL) as f32 } else { turn };
    let gaze = Quat::from_rotation_arc(
        Vec3::Z,
        vec3(mind.gaze.x.clamp(-0.6, 0.6), mind.gaze.y.clamp(-0.6, 0.5), mind.gaze.z.abs().max(0.5)).normalize(),
    );
    for (bit, mut at, mut seen, mut tag) in &mut bits {
        let (place, on) = match *bit {
            Bit::Leaf(side) => {
                let a = 1.9 * door;
                let turn = if side > 0.0 { a } else { PI - a };
                (Transform::from_translation(ROOM + DOOR + vec3(-0.8 * side, 0.0, -0.05)).with_rotation(Quat::from_rotation_y(turn)), true)
            }
            Bit::Outside => {
                tag.set_if_neq(void(0, 0.25 + 0.75 * door));
                // Un cheveu devant le mur, qui n'a pas de trou, et derrière les battants.
                (Transform::from_translation(ROOM + DOOR + Vec3::Z * 0.012).with_scale(vec3(0.755, 0.545, 0.1)), door > 0.0)
            }
            Bit::Frame => (wall(KEEPER), true),
            Bit::Ball => (wall(KEEPER) * Transform::from_rotation(gaze), true),
            Bit::Glow => {
                let k = mind.ember.max(0.01);
                let turn = Transform::from_rotation(gaze) * Transform::from_xyz(0.0, 0.0, 0.398 * (1.0 - k)).with_scale(Vec3::splat(k));
                (wall(KEEPER) * turn, mind.ember > 0.03)
            }
            // Un reflet ne suit pas le regard : il reste du côté de la lumière.
            Bit::Shine => (wall(KEEPER), true),
            Bit::Lid => (wall(KEEPER) * Transform::from_rotation(Quat::from_rotation_x(mind.lid)), true),
            Bit::Board => (wall(BOARD), true),
            Bit::Flap(k, next) => {
                // Il claque en tournant ; les autres en tremblent.
                let shut = (1.0 - since * 6.0).max(0.0);
                let shake = if k == 0 { shut * PI / 2.0 } else { 0.25 * shut * (since * 90.0 + k as f32).sin() };
                let spot = Transform::from_xyz((k as f32 - 2.0) * 0.24, 0.0, 0.085).with_rotation(Quat::from_rotation_x(-shake));
                (wall(BOARD) * spot, k > 0 || next == tells)
            }
            Bit::Plug(k) => {
                (Transform::from_translation(ROOM + socket(k) + Vec3::Z * 0.02).with_rotation(Quat::from_rotation_y(PI)), k >= mind.pulled)
            }
            Bit::Dead(k) => {
                // Elle saute de sa prise et roule par terre, éteinte.
                let f = ((now - mind.out[k]) / 0.55).clamp(0.0, 1.0);
                let floor = vec3(socket(k).x + 0.15 * (k as f32 * 2.3).sin(), 0.05, DOOR.z - 0.62 - 0.13 * (k % 2) as f32);
                let p = socket(k).lerp(floor, f).with_y(mix(1.4, 0.05, f * f));
                let turn = Quat::from_rotation_y(PI + f * (1.1 + k as f32 * 1.7)) * Quat::from_rotation_x(f * TAU);
                (Transform::from_translation(ROOM + p).with_rotation(turn), k < mind.pulled)
            }
            Bit::Hour | Bit::Minute => {
                // Une minute par seconde, et à reculons.
                let minute = clock.floor() as f32 % 720.0 + smooth(0.0, 0.18, clock.fract() as f32);
                let a = if *bit == Bit::Hour { minute / 720.0 } else { minute / 60.0 };
                let front = if *bit == Bit::Hour { 0.0 } else { 0.008 };
                (wall(CLOCK) * Transform::from_xyz(0.0, 2.06, 0.2 + front).with_rotation(Quat::from_rotation_z(a * TAU)), true)
            }
            Bit::Pendulum => {
                let a = 0.2 * (clock * std::f64::consts::PI).sin() as f32;
                (wall(CLOCK) * Transform::from_xyz(0.0, 1.58, 0.185).with_rotation(Quat::from_rotation_z(a)), true)
            }
        };
        *at = place;
        show(&mut seen, on);
    }
}

/// Celui qui a touché la pierre, soixante ans plus tard. Il n'a pas fini son bol.
fn older(
    mut commands: Commands,
    time: Res<Time>,
    (party, eye, mind, shown): (Res<Party>, Res<Eye>, Res<Mind>, Res<Shown>),
    mut old: Query<(Entity, &mut Figure, &mut Wears), With<Older>>,
) {
    let who = tale(&party).filter(|(s, _)| s.step >= STEP && in_room(eye.target)).map(|(s, _)| s.who);
    let Some(who) = who else {
        old.iter().for_each(|(e, ..)| commands.entity(e).despawn());
        return;
    };
    let mine = party.state.as_ref().and_then(|s| s.player(who)).map(|p| p.looks);
    // Les cheveux ont blanchi, et l'on ne met plus de chapeau par-dessus son bonnet.
    let looks = Looks { child: false, hair_color: 6, hat: None, ..mine.unwrap_or_default() };
    let seat = chair(0);
    let Ok((_, mut f, mut wears)) = old.single_mut() else {
        let mut f = Figure::new(false, 0.62);
        (f.stance, f.hat, f.hold) = (Stance::Rest, Some("nightcap"), Some("spoon"));
        let at = Transform::from_translation(seat.at).with_rotation(Quat::from_rotation_y(seat.yaw));
        commands.spawn((Older, Wears(looks), f, at, Visibility::default()));
        return;
    };
    wears.set_if_neq(Wears(looks));
    let t = time.elapsed_secs();
    f.talking = t < mind.chats;
    // Il vous regarde en vous parlant, et de temps en temps par-dessus sa cuillère.
    let you = shown.0.values().filter(|at| in_room(**at)).min_by(|a, b| a.distance(seat.at).total_cmp(&b.distance(seat.at)));
    let looks_up = f.talking || (t * 0.09).fract() < 0.3;
    let want = you.filter(|_| looks_up).map_or(vec2(0.0, 0.22), |at| {
        let l = Quat::from_rotation_y(-seat.yaw) * (*at + Vec3::Y * 1.0 - (seat.at + Vec3::Y * 0.7));
        vec2(l.x.atan2(l.z).clamp(-1.25, 1.25), (-l.y).atan2(l.xz().length()).clamp(-0.4, 0.4))
    });
    let ease = 1.0 - (-5.0 * time.delta_secs()).exp();
    f.gaze = f.gaze.lerp(want, ease);
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::beyond::SIZE;
    use world::whispers::WHISPERS;

    /// Le mot se trouve pour de vrai : ce que montrent les volets suffit à le lire.
    #[test]
    fn the_flaps_give_the_word_away() {
        let at = |k: usize, next: bool| letters().find(|l| (l.0, l.1) == (k, next)).map(|l| l.2);
        // De combien le premier volet avance quand il bat.
        let step = at(0, true).unwrap() as u8 - at(0, false).unwrap() as u8;
        let word: String = (0..ALIAS.len()).map(|k| char::from(at(k, false).unwrap() as u8 + step)).collect();
        assert!(WHISPERS.iter().any(|w| w.egg == game::secret::MONOLITH && w.word == word), "{word}");
        let models = world::models::models();
        assert!(letters().all(|l| models.names().any(|n| n == format!("flap{}", l.2))));
        // On le voit battre plusieurs fois avant que le gardien ne se lasse.
        const { assert!(EVERY < 15.0 && TELL > 1.0 && TELL < EVERY / 2.0) };
    }

    #[test]
    fn everything_hangs_on_the_right_wall() {
        for k in 0..4 {
            let at = socket(k);
            assert!(at.x.abs() < SIZE.x - 0.3 && (at.x.abs() - 0.8) > 0.3, "la prise {k} est derrière la porte");
        }
        assert!(turned(turned(KEEPER)) == KEEPER);
    }
}
