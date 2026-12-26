//! Les bêtes sauvages : les mouettes du port et du phare, le lapin devant sa grotte, les papillons dans les fleurs. L'hôte n'en
//! sait rien : chacun voit les siennes. `beasts` leur prête un squelette, ici se décide où elles vont.

use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game::{BodyId, Event, Item, secret};
use world::noise::{Dice, hash, mix, smooth};
use world::phys::{RUN, WALK};
use world::{Island, Scene};

use crate::beasts::{self, Beast, Deed, Kind};
use crate::eye::Eye;
use crate::look::library::{Library, WHITE, piece};
use crate::look::sky::darkness;
use crate::look::specks::Specks;
use crate::look::{Hour, Land, Paints};
use crate::party::{Heard, Party};
use crate::sound::{Noise, Play};
use crate::stroll::{Hero, Solid};

pub struct FaunaPlugin;

impl Plugin for FaunaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, settle).add_systems(Update, (wheel, guard, flit));
    }
}

/// Où en est une mouette.
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    /// Des ronds dans le ciel.
    Round,
    /// Elle a choisi où se poser.
    Land(Vec3),
    /// Posée ; elle fait quelques pas jusque-là.
    Stand(Vec3),
}

/// Une mouette : les chats la suivent des yeux.
#[derive(Component)]
pub struct Gull {
    center: Vec3,
    radius: f32,
    rate: f32,
    seed: f32,
    /// Le rivage où elle descend parfois.
    shore: Option<usize>,
    plan: Plan,
    until: f32,
    vel: Vec3,
    yaw: f32,
    bank: f32,
}

/// Au-dessus de quoi elles tournent : le large devant le port, et le phare.
const SKIES: [Vec2; 2] = [vec2(8.0, 96.0), vec2(104.0, 86.0)];
/// Là où elles se posent, autour de quel point et jusqu'où : la plage du port, et celle au pied de la falaise du phare.
const SHORES: [(Vec2, f32); 2] = [(vec2(6.0, 70.0), 17.0), (vec2(86.0, 83.0), 12.0)];

#[derive(Component)]
struct Bunny;

/// Un papillon va d'une fleur à l'autre.
#[derive(Component)]
struct Butterfly {
    seed: f32,
    goal: Vec3,
    until: f32,
    vel: Vec3,
}
/// L'aile de quel côté.
#[derive(Component)]
struct Wing(f32);

const BUTTERFLIES: usize = 9;

fn settle(mut commands: Commands, land: Res<Land>, library: Res<Library>, paints: Res<Paints>) {
    for k in 0..15 {
        let h = |s: u32| hash(k, 3, s);
        let shore = (k % 3 != 2).then_some((k % 2) as usize);
        let at = SKIES[(k % 2) as usize] + vec2(h(1) - 0.5, h(2) - 0.5) * 26.0;
        let gull = Gull {
            center: vec3(at.x, 12.0 + h(4) * 12.0, at.y),
            radius: 10.0 + h(3) * 13.0,
            rate: 0.28 + h(5) * 0.16,
            seed: h(6) * TAU,
            shore,
            plan: Plan::Round,
            // Quelques-unes sont déjà posées quand on arrive.
            until: h(7) * 24.0,
            vel: Vec3::ZERO,
            yaw: 0.0,
            bank: 0.0,
        };
        let mut e = commands.spawn((Transform::from_translation(gull.ring(0.0)), Visibility::default()));
        e.insert(gull);
        beasts::assemble(&mut e, &library, &paints, (Kind::Gull, "gull"), None, k as BodyId * 7 + 1);
    }

    let den = land.0.spot(&format!("secret{}", secret::RABBIT));
    let at = Transform::from_translation(den.at).with_rotation(Quat::from_rotation_y(den.yaw)).with_scale(Vec3::splat(1.2));
    let mut e = commands.spawn((Bunny, at, Visibility::default()));
    beasts::assemble(&mut e, &library, &paints, (Kind::Rabbit, "rabbit"), None, 3);

    for k in 0..BUTTERFLIES {
        let color = [0xffb03a, 0xfff2a8, 0x8ec8ff, 0xff8fb8, 0xf4f0ff][k % 5];
        let fly = Butterfly { seed: k as f32 * 1.7, goal: Vec3::ZERO, until: 0.0, vel: Vec3::ZERO };
        commands.spawn((fly, Transform::from_translation(Vec3::NEG_Y * 50.0), Visibility::Hidden)).with_children(|c| {
            for side in [-1.0, 1.0] {
                c.spawn((
                    piece(&library, &paints, "flutter", color, WHITE),
                    Transform::default(),
                    Wing(side),
                    VisibilityRange::abrupt(0.0, 45.0),
                    NotShadowCaster,
                ));
            }
        });
    }
}

impl Gull {
    /// Où elle serait à cet instant si rien ne la dérangeait.
    fn ring(&self, t: f32) -> Vec3 {
        let a = t * self.rate + self.seed;
        let r = self.radius * (1.0 + 0.25 * (a * 0.7).sin());
        self.center + vec3(a.sin() * r, (a * 1.3).sin() * 2.0, a.cos() * r)
    }
}

/// De combien on peut approcher, à cette allure. Chacune a ses nerfs : elles ne partent pas toutes au même instant.
fn scare(seed: f32, pace: f32) -> f32 {
    mix(1.3, 3.4 + 2.2 * (seed * 5.0).sin().abs(), smooth(WALK + 0.4, RUN * 0.8, pace))
}

/// Où l'on peut se poser sur ce rivage : au sec, et à plat.
fn dry(scene: &Scene, island: &Island, (center, reach): (Vec2, f32)) -> Vec<Vec3> {
    let top = |p: Vec2| scene.floor(vec3(p.x, 2.2, p.y));
    let spot = |k: i32| {
        let (a, r) = (hash(k, 5, 1) * TAU, hash(k, 5, 2).sqrt() * reach);
        let p = center + vec2(a.sin(), a.cos()) * r;
        let y = top(p).filter(|y| (0.2..2.6).contains(y) && island.water(p.x, p.y).is_none_or(|w| *y > w + 0.2))?;
        let flat = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().all(|d| top(p + *d * 0.5).is_some_and(|q| (q - y).abs() < 0.16));
        flat.then_some(vec3(p.x, y, p.y))
    };
    (0..240).filter_map(spot).collect()
}

fn wheel(
    time: Res<Time>,
    (land, solid, party, hero): (Res<Land>, Option<Res<Solid>>, Res<Party>, Res<Hero>),
    mut gulls: Query<(&mut Gull, &mut Transform, &mut Beast)>,
    mut specks: ResMut<Specks>,
    mut play: MessageWriter<Play>,
    mut shores: Local<Vec<Vec<Vec3>>>,
    mut called: Local<f32>,
) {
    let Some(solid) = solid else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    if shores.is_empty() {
        *shores = SHORES.map(|s| dry(&solid.0, &land.0, s)).into();
    }
    // Qui est là, et de combien il fait peur : sur la pointe des pieds, on s'approche.
    let me = (hero.walker.at, hero.walker.vel.xz().length());
    let people: Vec<(Vec3, f32)> = party.state.as_ref().map_or(vec![me], |s| {
        let online = s.players.iter().filter(|p| p.online);
        online.filter_map(|p| if p.id == party.me { Some(me) } else { party.at(p.id as BodyId).map(|q| (q.at, q.pace * RUN)) }).collect()
    });
    let nearest = |at: Vec3| people.iter().map(|p| p.0).min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
    let startles = |at: Vec3, seed: f32| people.iter().find(|(who, pace)| who.distance(at) < scare(seed, *pace)).map(|p| p.0);
    let taken: Vec<Vec3> =
        gulls.iter().filter_map(|g| if let Plan::Land(p) | Plan::Stand(p) = g.0.plan { Some(p) } else { None }).collect();
    let free = |p: Vec3, room: f32| taken.iter().all(|q| q.distance(p) > 0.9) && nearest(p).is_none_or(|who| who.distance(p) > room);

    for (k, (mut g, mut at, mut beast)) in gulls.iter_mut().enumerate() {
        let g = &mut *g;
        let here = at.translation;
        let draw = |salt: u32| hash((t * 7.0) as i32, k as i32, salt);
        let close = startles(here, g.seed);
        let mut wants = Vec3::ZERO;
        let mut keen = 2.4;
        match g.plan {
            Plan::Round => {
                // Un peu en avance sur sa place dans le rond, pour la rejoindre sans la dépasser.
                wants = ((g.ring(t + 0.7) - here) / 0.7).clamp_length_max(9.0);
                if let (true, Some(shore)) = (t > g.until, g.shore) {
                    g.until = t + 3.0;
                    let spots = &shores[shore];
                    let tries = (0..8).filter_map(|n| spots.get((draw(20 + n) * spots.len() as f32) as usize));
                    if let Some(spot) = tries.copied().find(|p| free(*p, 13.0)) {
                        g.plan = Plan::Land(spot);
                    }
                }
            }
            Plan::Land(spot) => {
                let way = spot - here;
                let flat = way.xz().length();
                // On arrive par le haut, et de moins en moins vite.
                let aim = way + Vec3::Y * (flat * 0.4).min(3.0);
                wants = aim.normalize_or_zero() * (way.length() * 1.15).clamp(0.45, 7.5);
                keen = 3.4;
                if nearest(spot).is_some_and(|who| who.distance(spot) < 8.0) {
                    (g.plan, g.until) = (Plan::Round, t + 9.0);
                } else if way.length() < 0.1 {
                    (g.plan, g.until, g.vel) = (Plan::Stand(spot), t + 14.0 + 40.0 * draw(1), Vec3::ZERO);
                    at.translation = spot;
                    beast.ledge = Some(spot.y);
                }
            }
            Plan::Stand(spot) => {
                let way = (spot - here).with_y(0.0);
                if way.length() > 0.06 {
                    wants = way.normalize() * 0.62;
                } else if draw(2) < 0.12 * dt {
                    // Trois pas plus loin, ce doit être meilleur.
                    let near = shores.iter().flatten().find(|p| (0.6..3.0).contains(&p.distance(here)) && free(**p, 6.0));
                    g.plan = near.map_or(g.plan, |p| Plan::Stand(*p));
                }
                keen = 9.0;
                if close.is_some() || t > g.until {
                    let away = close.map_or(at.rotation * Vec3::Z, |who| (here - who).with_y(0.0).normalize_or(Vec3::Z));
                    g.vel = away * 2.6 + Vec3::Y * 3.4;
                    (g.plan, g.until) = (Plan::Round, t + 18.0 + 30.0 * draw(3));
                    beast.ledge = None;
                    if close.is_some() {
                        for _ in 0..3 {
                            beasts::plume(&mut specks, here + Vec3::Y * 0.3, beasts::WHITE_DOWN);
                        }
                        if t > *called + 0.35 {
                            *called = t;
                            play.write(Play::at(Noise::Gull, here).loud(0.7).speed(1.05 + 0.2 * draw(4)));
                        }
                    }
                }
            }
        }
        // Une falaise devant : on passe par-dessus.
        let ahead = here + g.vel * 0.8;
        let arrives = |spot: Vec3| (spot - here).xz().length() < 3.0;
        let grounded = matches!(g.plan, Plan::Stand(_)) || matches!(g.plan, Plan::Land(spot) if arrives(spot));
        if !grounded && ahead.y < land.0.ground(ahead.x, ahead.z) + 1.6 {
            wants.y = wants.y.max(4.0);
        }
        let vel = g.vel;
        g.vel += (wants - vel) * ease(keen);
        let mut to = at.translation + g.vel * dt;
        if let Plan::Stand(_) = g.plan {
            to.y = solid.0.floor(to).filter(|y| (y - to.y).abs() < 0.4).unwrap_or(to.y);
            beast.ledge = Some(to.y);
        }
        at.translation = to;

        // Le nez dans le sens de la marche, et penchée dans les virages.
        let pace = g.vel.xz().length();
        if pace > 0.12 {
            let off = (g.vel.x.atan2(g.vel.z) - g.yaw + PI).rem_euclid(TAU) - PI;
            let turn = off * ease(if g.plan == Plan::Round { 6.0 } else { 9.0 });
            g.yaw += turn;
            let lean = if matches!(g.plan, Plan::Stand(_)) { 0.0 } else { (-turn / dt * 0.75 * smooth(1.0, 5.0, pace)).clamp(-0.75, 0.75) };
            g.bank += (lean - g.bank) * ease(3.0);
        }
        at.rotation = Quat::from_rotation_y(g.yaw) * Quat::from_rotation_z(g.bank);
        if beast.just(Deed::Cry, dt) {
            play.write(Play::at(Noise::Gull, here).loud(0.55).speed(0.9 + 0.2 * draw(5)).after(0.5));
        }
    }
}

/// Le lapin saute à la gorge de qui le caresse.
fn guard(mut heard: MessageReader<Heard>, hero: Res<Hero>, mut bunny: Query<(&mut Transform, &mut Beast), With<Bunny>>) {
    for Heard(e) in heard.read() {
        let (Event::Honk { at, item: Item::Cat }, Ok((mut place, mut b))) = (e, bunny.single_mut()) else { continue };
        if Vec3::from(*at).distance(place.translation) < 2.0 {
            let to = (hero.walker.at - place.translation).xz();
            if to.length() < 9.0 {
                place.rotation = Quat::from_rotation_y(to.x.atan2(to.y));
            }
            b.begin(Deed::Pounce, 0.8);
        }
    }
}

/// Des papillons autour de nous, le jour, là où il y a des fleurs.
fn flit(
    time: Res<Time>,
    (land, hour, eye): (Res<Land>, Res<Hour>, Res<Eye>),
    mut all: Query<(&mut Butterfly, &mut Transform, &mut Visibility, &Children)>,
    mut wings: Query<(&Wing, &mut Transform), Without<Butterfly>>,
    mut flowers: Local<Option<Vec<Vec3>>>,
    mut dice: Local<Option<Dice>>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(1e-4, 0.1));
    let dice = dice.get_or_insert_with(|| Dice::new(4));
    let flowers = flowers.get_or_insert_with(|| {
        let all = land.0.things.iter().filter(|f| f.model.starts_with("flowers") && land.0.snow_at(f.at.x, f.at.z) < 0.2);
        all.map(|f| f.at).collect()
    });
    let night = darkness(hour.phase) > 0.35;
    let here = eye.fixed.map_or(eye.target, |f| f.1);
    for (mut b, mut at, mut seen, halves) in &mut all {
        let away = at.translation.distance(here);
        if night || away > 34.0 {
            seen.set_if_neq(Visibility::Hidden);
            if night || t < b.until {
                continue;
            }
            // Un autre apparaît ailleurs, là où l'on ne regarde pas encore.
            b.until = t + dice.range(0.4, 2.0);
            let ring = 9.0..26.0;
            let near: Vec<&Vec3> = flowers.iter().filter(|f| ring.contains(&f.distance(here))).collect();
            if near.is_empty() {
                continue;
            }
            b.goal = **dice.pick(&near) + Vec3::Y * 0.7;
            at.translation = b.goal + vec3(dice.range(-1.0, 1.0), dice.range(0.5, 1.5), dice.range(-1.0, 1.0));
            seen.set_if_neq(Visibility::Inherited);
        }
        if t > b.until {
            b.until = t + dice.range(2.5, 7.0);
            let near: Vec<&Vec3> = flowers.iter().filter(|f| (0.5..9.0).contains(&f.distance(b.goal))).collect();
            if !near.is_empty() {
                b.goal = **dice.pick(&near) + Vec3::Y * dice.range(0.45, 1.3);
            }
        }
        // Un papillon ne va jamais droit.
        let s = b.seed;
        let drift = vec3((t * 2.1 + s).sin() + (t * 5.3 + s).cos(), (t * 6.7 + s * 2.0).sin() * 1.3, (t * 2.6 + s * 3.0).cos()) * 0.55;
        let wants = (b.goal - at.translation).clamp_length_max(1.3) + drift;
        let vel = b.vel;
        b.vel += (wants - vel) * (1.0 - (-4.0 * dt).exp());
        at.translation += b.vel * dt;
        let yaw = Quat::from_rotation_y(b.vel.x.atan2(b.vel.z));
        at.rotation = at.rotation.slerp(yaw * Quat::from_rotation_x(-0.5), 1.0 - (-5.0 * dt).exp());
        at.scale = Vec3::splat(2.0);
        // Des battements par rafales : entre deux, il se laisse porter.
        let beat = (t * 21.0 + s).sin() * (0.35 + 0.65 * smooth(-0.5, 0.3, (t * 1.9 + s * 2.0).sin()));
        for half in halves.iter() {
            if let Ok((side, mut wing)) = wings.get_mut(half) {
                // L'autre aile est la même, sur le dos : une échelle négative montrerait l'envers de ses faces.
                let raise = 0.45 + 0.85 * beat;
                wing.rotation = Quat::from_rotation_z(if side.0 > 0.0 { raise } else { PI - raise });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_room_to_land_on_every_shore() {
        let island = std::sync::Arc::new(Island::new());
        let scene = Scene::new(&island);
        for (k, shore) in SHORES.into_iter().enumerate() {
            let spots = dry(&scene, &island, shore);
            assert!(spots.len() > 25, "rivage {k} : {} places", spots.len());
            for p in spots {
                let under = scene.floor(p + Vec3::Y * 0.2).unwrap();
                assert!((under - p.y).abs() < 0.02, "rivage {k} : on se pose dans le vide en {p}");
                assert!(island.water(p.x, p.z).is_none_or(|w| p.y > w), "rivage {k} : on se pose dans l'eau en {p}");
            }
        }
    }

    /// On peut s'approcher sur la pointe des pieds, jamais en courant.
    #[test]
    fn gulls_fear_runners_only() {
        for k in 0..40 {
            let seed = k as f32 * 0.37;
            assert!(scare(seed, 0.0) < 1.5 && scare(seed, WALK) < 1.5, "graine {seed}");
            assert!(scare(seed, RUN) > 3.3, "graine {seed}");
        }
    }
}
