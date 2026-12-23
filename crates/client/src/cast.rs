//! Tous les autres : copains, villageois, bêtes et objets, à la place que l'hôte leur donne.

use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::{BodyId, Fish, Fx, Hat, Item, Make, PlayerId, PlayerInfo, PropInfo, Pull, Seat, Stage, State, kart};
use world::Island;
use world::phys::RUN;
use world::rapier::prelude::{ColliderHandle, Pose as Place};

use crate::cat;
use crate::effects::Dazed;
use crate::eggs::ring::Voyage;
use crate::eye::Eye;
use crate::labels::Bubbles;
use crate::lift;
use crate::look::library::{Library, WHITE, piece};
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Land, Paints};
use crate::party::{Party, folk};
use crate::rig::{Figure, Stance, Wears, hat_fit};
use crate::stroll::{Hero, Solid, Toys, lounging, swing_angle};
use crate::sway;
use crate::wheels;

/// Un corps de l'instantané, et son double dans la scène.
#[derive(Component)]
pub struct Body {
    pub id: BodyId,
    /// Ce qu'est cet objet, et ce qu'il a sur la tête : quand cela change, on le refait.
    form: Option<Form>,
}

/// L'objet, son chapeau, et son espèce s'il vient de l'eau.
type Form = (Item, Option<Hat>, Option<Fish>);

fn form(p: &PropInfo) -> Form {
    (p.item, p.hat, p.fish)
}

/// Ce qui accompagne un joueur : sa luge, ou le bonhomme de neige qu'il est devenu.
#[derive(Component)]
struct Extra(PlayerId, &'static str);

#[derive(Resource, Default)]
pub struct Crowd {
    turn: u32,
    all: HashMap<BodyId, Entity>,
    extras: HashMap<(PlayerId, &'static str), Entity>,
    /// Les gros objets arrêtent celui qu'on dirige, et se laissent escalader.
    walls: HashMap<BodyId, (ColliderHandle, Vec3)>,
}

impl Crowd {
    /// Le double de ce corps dans la scène. Celui qu'on dirige n'est pas ici, mais dans `Hero`.
    pub fn entity(&self, id: BodyId) -> Option<Entity> {
        self.all.get(&id).copied()
    }
}

/// Où est affiché chaque corps, une fois tout calculé. Pour les étiquettes et les bulles.
#[derive(Resource, Default)]
pub struct Shown(pub HashMap<BodyId, Vec3>);

/// Qui est dans le ventre du requin : on ne le voit plus.
#[derive(Resource, Default)]
pub struct Gobbled(pub Option<PlayerId>);

/// Chacun est à sa place pour cette image. Les corps s'animent ensuite.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Placed;

pub struct CastPlugin;

impl Plugin for CastPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Crowd>()
            .init_resource::<Shown>()
            .init_resource::<Gobbled>()
            .init_resource::<wheels::Motors>()
            .init_resource::<cat::Purring>()
            .add_systems(
                PostUpdate,
                (
                    (muster, show, wheels::roll, lift::glide, walls).chain().in_set(Placed).before(TransformSystems::Propagate),
                    // Les bras de qui porte un chat sont déjà en place.
                    cat::prowl.after(sway::swing).before(TransformSystems::Propagate),
                ),
            );
    }
}

fn see(d: f32) -> VisibilityRange {
    VisibilityRange::abrupt(0.0, d)
}

/// Fait entrer et sortir du monde.
fn muster(
    mut commands: Commands,
    (party, library, paints): (Res<Party>, Res<Library>, Res<Paints>),
    (mut crowd, mut shown, mut solid, hero): (ResMut<Crowd>, ResMut<Shown>, ResMut<Solid>, Res<Hero>),
    (bodies, mut worn): (Query<&Body>, Query<&mut Wears>),
) {
    let crowd = &mut *crowd;
    let Some(state) = party.state.as_ref() else {
        if !crowd.all.is_empty() || !crowd.extras.is_empty() {
            for e in crowd.all.drain().map(|b| b.1).chain(crowd.extras.drain().map(|b| b.1)) {
                commands.entity(e).despawn();
            }
            for (h, _) in crowd.walls.drain().map(|w| w.1) {
                solid.0.world.remove_collider(h);
            }
            shown.0.clear();
        }
        crowd.turn = 0;
        return;
    };
    if crowd.turn == party.turn {
        return;
    }
    crowd.turn = party.turn;
    let held: HashSet<BodyId> = state.players.iter().filter_map(|p| p.hold).collect();
    crowd.all.retain(|id, e| {
        let same = state.prop(*id).is_none_or(|p| bodies.get(*e).is_ok_and(|b| b.form == Some(form(p))));
        if !same {
            commands.entity(*e).despawn();
        }
        same
    });
    let mut here: HashSet<BodyId> = HashSet::new();
    let hidden = (Transform::from_xyz(0.0, -500.0, 0.0), Visibility::Hidden);
    let mut enter = |id: BodyId, form: Option<Form>, commands: &mut Commands| {
        here.insert(id);
        crowd.all.entry(id).or_insert_with(|| {
            let mut e = commands.spawn((Body { id, form }, hidden));
            match form {
                Some((item, ..)) if item.cat() => {
                    e.insert(hidden.0.with_scale(Vec3::splat(item.look().1)));
                    cat::assemble(&mut e, &library, &paints, item);
                }
                Some((item, hat, fish)) => {
                    let (model, scale, _) = Make { item, fish }.look();
                    let color = tint(item, id);
                    let model = if item == Item::Kart { &*format!("kart{}", kart(id)) } else { model };
                    e.insert((piece(&library, &paints, model, color, WHITE), hidden.0.with_scale(Vec3::splat(scale)), see(190.0)));
                    if item.wheels().is_some() {
                        wheels::assemble(&mut e, &library, &paints, (item, id), color);
                    }
                    if let Some(hat) = hat {
                        e.with_children(|c| {
                            c.spawn((piece(&library, &paints, hat.model(), WHITE, WHITE), crest(item, hat, scale)));
                        });
                    }
                }
                None => {
                    e.insert(Figure::new(true, (id as f32 * 0.37).fract()));
                }
            }
            e.id()
        });
    };
    for p in state.players.iter().filter(|p| p.online && p.id != party.me) {
        enter(p.id as BodyId, None, &mut commands);
    }
    for f in &state.folk {
        enter(f.who.body(), None, &mut commands);
    }
    // Un chat reste un chat, même dans les bras.
    for p in state.props.iter().filter(|p| p.item.cat() || !held.contains(&p.id)) {
        enter(p.id, Some(form(p)), &mut commands);
    }
    crowd.all.retain(|id, e| {
        let stays = here.contains(id);
        if !stays {
            commands.entity(*e).despawn();
            shown.0.remove(id);
        }
        stays
    });
    // Les tenues.
    for p in &state.players {
        let e = if p.id == party.me { Some(hero.body) } else { crowd.all.get(&(p.id as BodyId)).copied() };
        if let Some(e) = e {
            wear(&mut commands, &mut worn, e, p.looks);
        }
    }
    for f in &state.folk {
        if let Some(e) = crowd.all.get(&f.who.body()) {
            wear(&mut commands, &mut worn, *e, f.who.sheet().looks);
        }
    }
    // Luges et bonshommes de neige.
    let want: HashSet<(PlayerId, &'static str)> = state
        .players
        .iter()
        .filter(|p| p.online)
        .flat_map(|p| [(p.seat == Some(Seat::Sled)).then_some((p.id, "sled")), (p.fx == Some(Fx::Snowman)).then_some((p.id, "snowman"))])
        .flatten()
        .collect();
    crowd.extras.retain(|k, e| {
        let stays = want.contains(k);
        if !stays {
            commands.entity(*e).despawn();
        }
        stays
    });
    for k in want {
        crowd.extras.entry(k).or_insert_with(|| {
            commands.spawn((Extra(k.0, k.1), piece(&library, &paints, k.1, WHITE, WHITE), Transform::from_xyz(0.0, -500.0, 0.0))).id()
        });
    }
}

fn wear(commands: &mut Commands, worn: &mut Query<&mut Wears>, e: Entity, looks: game::Looks) {
    match worn.get_mut(e) {
        Ok(mut w) => {
            w.set_if_neq(Wears(looks));
        }
        _ => {
            commands.entity(e).insert(Wears(looks));
        }
    }
}

/// Les modèles à teinter ; les autres ignorent la teinte.
fn tint(item: Item, id: BodyId) -> u32 {
    match item {
        Item::Ball => 0xfff4dc,
        i if i.wheels().is_some() => wheels::paint(i, id),
        _ => WHITE,
    }
}

/// Où se pose le chapeau d'un mouton ou d'un nain, dans le repère du modèle.
fn crest(item: Item, hat: Hat, scale: f32) -> Transform {
    let (skull, size) = if item == Item::Sheep { (vec3(0.0, 0.17, 0.15), 1.05) } else { (vec3(0.0, 0.62, 0.0), 0.95) };
    Transform::from_translation(skull).with_scale(Vec3::splat(size / scale)) * hat_fit(hat.model())
}

/// Chapeau, objet, taille : ce que tout le monde voit d'un joueur.
fn attire(f: &mut Figure, p: &PlayerInfo, state: &State, island: &Island, at: Vec3, toys: &Toys, dt: f32) {
    f.hat = p.hat.map(Hat::model);
    let held = p.hold.and_then(|h| state.prop(h)).map(|p| p.make().look());
    let best = matches!(&state.stage, Stage::Ceremony(c) if c.ranking.first().is_some_and(|r| r.0 == p.id));
    let bent = p.line.is_some_and(|l| matches!(l.pull, Pull::Bite | Pull::Fight));
    let rod = p.rod.then_some(if bent { "rodBent" } else { "rod" });
    f.hold = held.map(|h| h.0).or(rod).or(best.then_some("trophy"));
    f.hold_size = held.map_or(1.0, |h| h.1);
    f.lifts = p.carry.is_some();
    f.cape = p.fx == Some(Fx::Fast);
    // Dans un baquet, pas de place pour le sac.
    f.pack = f.stance != Stance::Drive;
    f.frost = p.fx == Some(Fx::Frost);
    f.scarf = at.y > 0.0 && island.snow_at(at.x, at.z) > 0.35;
    let bed = lounging(island, p.seat);
    (f.shades, f.recline, f.tan) = (bed.is_some(), bed.unwrap_or(f.recline), p.tan);
    let size = match p.fx {
        Some(Fx::Giant) => 3.2,
        Some(Fx::Tiny) => 0.6,
        _ => 1.25,
    };
    f.size += (size - f.size) * (1.0 - (-5.0 * dt).exp());
    f.big_head = if toys.big_heads { 1.9 } else { 1.0 };
}

fn show(
    time: Res<Time>,
    (party, land, hero, eye, voyage): (Res<Party>, Res<Land>, Res<Hero>, Res<Eye>, Res<Voyage>),
    (toys, bubbles, dazed, gobbled): (Res<Toys>, Res<Bubbles>, Res<Dazed>, Res<Gobbled>),
    (mut shown, mut specks): (ResMut<Shown>, ResMut<Specks>),
    mut bodies: Query<(&Body, &mut Transform, &mut Visibility, Option<&mut Figure>), Without<Extra>>,
    mut mine: Query<(&Transform, &mut Figure, &mut Visibility), (Without<Body>, Without<Extra>)>,
    mut extras: Query<(&Extra, &mut Transform), Without<Body>>,
) {
    let Some(state) = party.state.as_ref() else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    let island = &*land.0;
    let me = party.me as BodyId;
    // Celui qu'on dirige est ici et maintenant ; les autres, un dixième de seconde plus tôt.
    let place = |id: BodyId| {
        if id == me { Some((hero.walker.at, hero.walker.yaw)) } else { party.at(id).map(|p| (p.at, p.yaw())) }
    };
    let rider = |id: BodyId| wheels::driver(state, id);
    // Entre deux anneaux, on n'est nulle part.
    let afar = |id: BodyId| {
        let on_the_way = state.player(id as PlayerId).filter(|_| id < game::FOLK).is_some_and(|p| p.fx == Some(Fx::Afar));
        on_the_way || id == me && voyage.away()
    };
    for (b, mut at, mut seen, figure) in &mut bodies {
        // Ce que quelqu'un conduit est, à défaut de nouvelles, là où est son conducteur.
        let Some(p) = party.at(b.id).or_else(|| party.at(rider(b.id)?)) else { continue };
        let mut show = true;
        if let Some(mut f) = figure {
            (at.translation, at.rotation) = (p.at, Quat::from_rotation_y(p.yaw()));
            f.stance = p.stance;
            f.talking = bubbles.talks(b.id);
            if let Some(info) = state.player(b.id as PlayerId).filter(|_| b.id < game::FOLK) {
                if let Some((q, yaw)) = info.by.and_then(|c| place(c as BodyId)) {
                    (at.translation, at.rotation) = (q + Vec3::Y * 1.45, Quat::from_rotation_y(yaw + PI / 2.0));
                }
                if let Some(Seat::Swing(k)) = info.seat {
                    at.rotation *= Quat::from_rotation_x(-swing_angle(island, k, p.at));
                }
                if p.stance == Stance::Ride {
                    at.translation.y += 0.62;
                }
                attire(&mut f, info, state, island, p.at, &toys, dt);
                show = info.fx != Some(Fx::Snowman) && gobbled.0 != Some(info.id) && !afar(b.id);
                if p.stance == Stance::Charge {
                    glow(&mut specks, at.translation, p.yaw(), t);
                }
            } else if let Some(k) = folk(b.id) {
                let sheet = k.sheet();
                // Au volant, les adultes se tassent : ces baquets sont à la taille des enfants.
                f.size = match sheet.looks.child {
                    true => 1.25,
                    false if p.stance == Stance::Drive => 1.42,
                    false => 1.7,
                };
                let info = state.folk.iter().find(|f| f.who == k);
                f.hat = info.and_then(|i| i.hat).map(Hat::model);
                f.hold = match p.stance {
                    Stance::Fish => Some("rod"),
                    Stance::Swing => Some("tool:hammer"),
                    _ => None,
                };
                f.sad = info.is_some_and(|i| i.angry);
                f.scarf = sheet.looks.child && island.snow_at(p.at.x, p.at.z) > 0.35;
                f.big_head = if toys.big_heads { 1.7 } else { 1.0 };
            }
            f.walk(p.pace * RUN, dt);
        } else if let Some(prop) = state.prop(b.id) {
            let (item, scale) = (prop.item, at.scale.x);
            let mut to = p.at;
            let mut turn = p.turn;
            if let Some((q, yaw)) = rider(b.id).and_then(place) {
                (to, turn) = (q + Vec3::Y * item.foot(), Quat::from_rotation_y(yaw));
            }
            if item.alive() && !item.cat() {
                // De petits bonds, d'autant plus vifs que la bête se presse.
                let k = t * (7.0 + 5.0 * p.pace) + b.id as f32;
                to.y += k.sin().abs() * (0.09 * p.pace).min(0.14);
                turn *= Quat::from_rotation_z(k.sin() * 0.09 * p.pace.min(1.2));
            }
            at.translation = to - turn * Vec3::Y * prop.make().look().2;
            at.rotation = turn;
            at.scale = Vec3::splat(scale);
            show = !rider(b.id).is_some_and(afar);
        }
        // Ni étiquette ni bulle pour qui n'est pas là.
        if b.id < game::FOLK && afar(b.id) {
            shown.0.remove(&b.id);
        } else {
            shown.0.insert(b.id, at.translation);
        }
        seen.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Ok((at, mut f, mut seen)) = mine.get_mut(hero.body)
        && let Some(info) = party.me()
    {
        attire(&mut f, info, state, island, hero.walker.at, &toys, dt);
        shown.0.insert(me, at.translation);
        // De trop près, on ne verrait que sa propre nuque.
        let cold = info.fx == Some(Fx::Snowman);
        let gone = cold || gobbled.0 == Some(info.id) || afar(me) || (eye.fixed.is_none() && eye.now < 1.25);
        seen.set_if_neq(if gone { Visibility::Hidden } else { Visibility::Inherited });
    }
    for (e, mut at) in &mut extras {
        let id = e.0 as BodyId;
        let Some((p, yaw)) = place(id) else { continue };
        *at = Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw));
        if e.1 == "sled" {
            let n = island.normal(p.x, p.z);
            at.rotation = Quat::from_rotation_arc(Vec3::Y, n) * at.rotation;
            at.translation.y -= 0.3;
        } else {
            at.scale = Vec3::splat(0.85) * (1.0 + 0.03 * (t * 17.0).sin());
        }
    }
    // Trente-six chandelles.
    for (id, until) in &dazed.0 {
        if t < *until
            && let Some(at) = shown.0.get(id)
        {
            for k in 0..4 {
                let a = t * 5.0 + k as f32 * PI / 2.0;
                let mut s = Speck::new(Sort::Star, *at + vec3(a.sin() * 0.45, 0.75, a.cos() * 0.45), 0.13, 1.0, 0xffd84a);
                s.angle = a;
                specks.hold(s, k as f32 * 0.2);
            }
        }
    }
}

fn glow(specks: &mut Specks, at: Vec3, yaw: f32, t: f32) {
    let palms = at + Quat::from_rotation_y(yaw) * vec3(-0.35, 0.75, 0.2);
    let mut halo = Speck::new(Sort::Halo, palms, 0.6 + (t * 40.0).sin() * 0.04, 1.0, 0x6fd0ff);
    halo.alpha = 0.7;
    specks.hold(halo, 0.0);
}

/// Les gros objets sont solides aussi pour celui qu'on dirige.
fn walls(party: Res<Party>, mut crowd: ResMut<Crowd>, mut solid: ResMut<Solid>) {
    let Some(state) = party.state.as_ref() else { return };
    let crowd = &mut *crowd;
    let world = &mut solid.0.world;
    let mut moved = false;
    let big = |i: Item| matches!(i, Item::Crate | Item::Keg | Item::HeartCube | Item::Treasure | Item::Cow | Item::Cheese);
    crowd.walls.retain(|id, (h, _)| {
        let stays = crowd.all.contains_key(id);
        if !stays {
            world.remove_collider(*h);
            moved = true;
        }
        stays
    });
    for p in state.props.iter().filter(|p| big(p.item) && crowd.all.contains_key(&p.id)) {
        let Some(to) = party.at(p.id) else { continue };
        let pose = Place::from_parts(to.at, to.turn);
        match crowd.walls.get_mut(&p.id) {
            Some((_, was)) if was.distance_squared(to.at) < 1e-4 => {}
            Some((h, was)) => {
                world.colliders[*h].set_position(pose);
                (*was, moved) = (to.at, true);
            }
            None => {
                let h = world.insert_collider(p.item.collider().position(pose), None);
                crowd.walls.insert(p.id, (h, to.at));
                moved = true;
            }
        }
    }
    if moved {
        // Range les nouvelles places dans l'arbre de recherche.
        world.step();
    }
}
