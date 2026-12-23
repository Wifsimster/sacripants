//! La salle : le cylindre et sa bille, les mises sur le tapis, les machines qui tournent et la vitrine.
//!
//! La bille ne voyage pas sur le réseau. L'hôte donne le numéro et l'instant du départ ; sa course est la même formule
//! chez tout le monde, et finit toujours dans la bonne case.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use game::casino::{Bet, SPIN, WHEEL};
use game::{Event, Item, On, PRIZES, Phase, Stake, What, Wheel};
use world::Spot;
use world::noise::{hash, smooth};

use super::{HALTS, Stand, glint};
use crate::hud::paint;
use crate::look::library::{Library, WHITE, piece};
use crate::look::sky::darkness;
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Hour, Land, Paints};
use crate::party::{Heard, Party};
use crate::sound::{Noise, Play};
use crate::sway::{HERO, cloak};
use crate::ui::GOLD;

/// Un trente-septième de tour.
const POCKET: f32 = TAU / 37.0;
/// Quand la bille est posée, en secondes. Le reste du temps, on savoure.
const REST: f32 = 6.6;
/// Au-delà, on ne distingue plus rien de tout cela.
const FAR: f32 = 60.0;

#[derive(Component, Clone, Copy)]
enum Moving {
    Rotor,
    Ball,
    /// La machine, et son rouleau.
    Drum(usize, usize),
    Lever(usize),
    /// Une place de la vitrine.
    Lot(usize),
}

/// Où brille une boule à facettes, s'il y en a une.
#[derive(Resource, Default)]
pub struct Shining(pub Option<Vec3>);

/// Une mise posée sur le tapis.
#[derive(Component)]
struct Laid;

pub fn plug(app: &mut App) {
    app.init_resource::<Shining>().add_systems(Startup, build).add_systems(Update, (lay, stock, turn, shine, disco).after(super::listen));
}

fn facing(s: &Spot) -> Quat {
    Quat::from_rotation_y(s.yaw)
}

fn build(mut commands: Commands, (land, library, paints): (Res<Land>, Res<Library>, Res<Paints>)) {
    let mut put = |model: &str, at: Vec3, turn: Quat, size: f32, what: Moving| {
        let at = Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(size));
        commands.spawn((piece(&library, &paints, model, WHITE, WHITE), at, what, VisibilityRange::abrupt(0.0, FAR)));
    };
    let bowl = land.0.spot("cylindre");
    put("rotor", bowl.at, facing(&bowl), 1.0, Moving::Rotor);
    put("snowball", bowl.at, Quat::IDENTITY, 0.024 / radius(&library, "snowball"), Moving::Ball);
    for k in 0..3 {
        let s = land.0.nth("machine", k as u8);
        for r in 0..3 {
            put("reel", s.local(-0.28 + 0.28 * r as f32, 1.32, 0.03), facing(&s), 1.0, Moving::Drum(k, r));
        }
        put("lever", s.local(0.55, 1.12, 0.02), facing(&s), 1.0, Moving::Lever(k));
    }
}

/// Le plus grand demi-côté d'un modèle, pour le mettre à la taille voulue.
fn radius(library: &Library, model: &str) -> f32 {
    library.get(model).bounds.half_extents.max_element().max(0.01)
}

// ------------------------------------------------------------ la bille

/// L'angle du cylindre à cet instant : il tourne toujours, lentement.
fn spin(clock: f64) -> f32 {
    (clock * 0.42).rem_euclid(std::f64::consts::TAU) as f32
}

/// Où est la bille, `t` secondes après son départ : son avance sur la case où elle finira, sa distance au milieu, sa hauteur.
fn ball(t: f32) -> (f32, f32, f32) {
    let left = 34.0 * (1.0 - t / REST).clamp(0.0, 1.0).powf(2.1);
    // Elle longe le bord, glisse, puis saute de case en case.
    let fall = smooth(3.7, 5.0, t);
    let r = 0.66 - 0.26 * fall;
    let slope = if r > 0.455 { 0.074 + (r - 0.455) * 0.2 } else { 0.036 + 0.038 * smooth(0.40, 0.455, r) };
    let hop = (left / POCKET * std::f32::consts::PI).sin().abs();
    let bounce = smooth(4.3, 4.9, t) * (1.0 - smooth(5.0, REST, t)) * 0.085 * hop;
    (left, r, slope + bounce)
}

/// Quand la bille est partie, et où elle finit : la case du dernier numéro sorti.
fn course(party: &Party, w: Option<&Wheel>) -> (f32, usize) {
    let (t, n) = match w.map(|w| w.phase) {
        Some(Phase::Rolling { since, n }) => (party.since(since), n),
        Some(Phase::Done { n, .. }) => (99.0, n),
        _ => (99.0, w.and_then(|w| w.past.first().copied()).unwrap_or(0)),
    };
    (t.max(0.0), WHEEL.iter().position(|k| *k == n).unwrap_or(0))
}

// ------------------------------------------------------------ le tapis

/// Le milieu de cette case, dans le repère de la table.
fn cell(on: On) -> Vec2 {
    let even = |k: usize| vec2(-0.36 + 0.4 * k as f32, 0.475);
    match on {
        On::Number(0) => vec2(-0.65, -0.2),
        On::Number(n) => vec2(-0.46 + ((n - 1) / 3) as f32 * 0.2, 0.02 - ((n - 1) % 3) as f32 * 0.22),
        On::Dozen(k) => vec2(-0.16 + 0.8 * k as f32, 0.245),
        On::Low => even(0),
        On::Even => even(1),
        On::Red => even(2),
        On::Black => even(3),
        On::Odd => even(4),
        On::High => even(5),
    }
}

/// Où pose sa mise ce joueur-là : huit places par case, pour ne pas tout empiler.
fn beside(by: u8) -> Vec2 {
    vec2((by % 4) as f32 - 1.5, (by / 4) as f32 - 0.5) * vec2(0.034, 0.07)
}

/// Pose les jetons et les objets misés ; la croupière ramasse les perdants un peu après la bille.
fn lay(
    mut commands: Commands,
    (land, library, paints, party): (Res<Land>, Res<Library>, Res<Paints>, Res<Party>),
    old: Query<Entity, With<Laid>>,
    mut was: Local<(Vec<Bet>, bool)>,
    mut play: MessageWriter<Play>,
) {
    let wheel = party.state.as_ref().map(|s| &s.fixtures.wheel);
    let swept = wheel.and_then(|w| if let Phase::Done { since, n } = w.phase { (party.since(since) > 1.6).then_some(n) } else { None });
    let bets = wheel.map_or(&[][..], |w| &w.bets[..]);
    if was.0 == bets && was.1 == swept.is_some() {
        return;
    }
    let table = land.0.spot("tapis");
    if bets.len() > was.0.len() || (swept.is_some() && !was.1) {
        play.write(Play::at(Noise::Chip, table.at + Vec3::Y));
    }
    *was = (bets.to_vec(), swept.is_some());
    for e in &old {
        commands.entity(e).despawn();
    }
    let mut put = |model: &str, tint: u32, at: Vec3, turn: Quat, size: f32| {
        let at = Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(size));
        commands.spawn((Laid, piece(&library, &paints, model, tint, WHITE), at, VisibilityRange::abrupt(0.0, FAR)));
    };
    for (k, b) in bets.iter().enumerate().filter(|(_, b)| swept.is_none_or(|n| b.on.wins(n))) {
        let at = cell(b.on) + beside(b.by);
        let turn = facing(&table) * Quat::from_rotation_y(hash(k as i32, b.by.into(), 3) * TAU);
        match b.stake {
            Stake::Buttons(n) => {
                let color = party.state.as_ref().and_then(|s| s.player(b.by)).map_or(GOLD, paint);
                let high = [1, 1, 2, 3, 3, 4, 4, 5, 5, 6, 7][n.min(10) as usize];
                for c in 0..high {
                    let (dx, dz) = (hash(c, k as i32, 7) * 0.012, hash(c, k as i32, 8) * 0.012);
                    put("chip", color, table.local(at.x + dx, 0.914 + c as f32 * 0.029, at.y + dz), turn, 1.0);
                }
            }
            Stake::Thing(m) => {
                let model = m.look().0;
                let size = 0.11 / radius(&library, model);
                let foot = library.get(model).bounds;
                let y = 0.915 - (foot.center.y - foot.half_extents.y) * size;
                put(model, WHITE, table.local(at.x, y, at.y), facing(&table), size);
            }
        }
    }
}

// ------------------------------------------------------------ la vitrine

/// Les lots tournent sous leur verre ; un lot vendu laisse sa place au suivant.
fn stock(
    mut commands: Commands,
    (land, library, paints, party): (Res<Land>, Res<Library>, Res<Paints>, Res<Party>),
    old: Query<(Entity, &Moving)>,
    mut was: Local<[u8; 5]>,
) {
    let now = party.state.as_ref().map_or([u8::MAX; 5], |s| s.fixtures.window);
    if *was == now {
        return;
    }
    let shelf = land.0.spot("vitrine");
    for k in 0..5 {
        if std::mem::replace(&mut was[k], now[k]) == now[k] {
            continue;
        }
        for (e, _) in old.iter().filter(|(_, m)| matches!(m, Moving::Lot(n) if *n == k)) {
            commands.entity(e).despawn();
        }
        let Some(lot) = PRIZES.get(now[k] as usize) else { continue };
        // Une tenue se montre sur son cintre : le buste, les deux manches, et la cape s'il y en a une.
        let parts: Vec<(String, Vec3)> = match lot.what {
            What::Hat(h) => vec![(h.model().into(), Vec3::ZERO)],
            What::Item(i) => vec![(i.look().0.into(), Vec3::ZERO)],
            What::Outfit(n) => {
                let sleeve = |x: f32| [(format!("arm{n}"), vec3(x, 0.2, 0.0)), (format!("forearm{n}"), vec3(x, 0.12, 0.0))];
                let cape = cloak().into_iter().filter(|_| n == HERO).map(|(m, at)| (m.to_string(), at));
                [(format!("torso{n}"), Vec3::ZERO)].into_iter().chain(sleeve(0.13)).chain(sleeve(-0.13)).chain(cape).collect()
            }
        };
        let bounds = library.get(&parts[0].0).bounds;
        let size = 0.19 / bounds.half_extents.max_element().max(0.01);
        let middle = Vec3::from(bounds.center);
        let at = Transform::from_translation(shelf.local((k as f32 - 2.0) * 0.62, 1.24, 0.02)).with_scale(Vec3::splat(size));
        commands.spawn((at, Visibility::default(), Moving::Lot(k))).with_children(|p| {
            for (model, off) in &parts {
                let at = Transform::from_translation(*off - middle);
                p.spawn((piece(&library, &paints, model, 0xd8343f, WHITE), at, VisibilityRange::abrupt(0.0, FAR)));
            }
        });
    }
}

// ------------------------------------------------------------ ce qui tourne

fn turn(
    time: Res<Time>,
    (party, land, stand): (Res<Party>, Res<Land>, Res<Stand>),
    mut all: Query<(&Moving, &mut Transform)>,
    mut last: Local<(i32, f32)>,
    mut play: MessageWriter<Play>,
) {
    let now = time.elapsed_secs();
    let wheel = party.state.as_ref().map(|s| &s.fixtures.wheel);
    let bowl = land.0.spot("cylindre");
    let (t, pocket) = course(&party, wheel);
    let base = spin(party.clock());
    let (ahead, r, y) = ball(t);
    for (what, mut at) in &mut all {
        match *what {
            Moving::Rotor => at.rotation = facing(&bowl) * Quat::from_rotation_y(base),
            Moving::Ball => {
                let a = base + pocket as f32 * POCKET + ahead;
                at.translation = bowl.local(a.sin() * r, y, a.cos() * r);
            }
            Moving::Drum(k, r) => {
                let s = land.0.nth("machine", k as u8);
                at.rotation = facing(&s) * Quat::from_rotation_x(drum(&stand, k, r, now));
            }
            Moving::Lever(k) => {
                let u = stand.spins[k].as_ref().map_or(1.0, |s| ((now - s.since) / 0.8).clamp(0.0, 1.0));
                let s = land.0.nth("machine", k as u8);
                at.rotation = facing(&s) * Quat::from_rotation_x(1.25 * (u.powf(0.6) * std::f32::consts::PI).sin());
            }
            Moving::Lot(k) => {
                let s = land.0.spot("vitrine");
                at.rotation = facing(&s) * Quat::from_rotation_y((now * 0.7 + k as f32 * 1.3) % TAU);
            }
        }
    }
    // Elle tinte en passant les clous du bord, puis à chaque case où elle rebondit.
    let (step, loud) = if t < 3.9 { ((ahead * 4.0 / TAU) as i32, 0.3) } else { ((ahead / POCKET) as i32, 0.8) };
    if t < REST + 0.1 && step != last.0 && now - last.1 > 0.085 {
        *last = (step, now);
        play.write(Play::at(Noise::Ball, bowl.at).loud(loud).speed(1.15 - 0.3 * smooth(0.0, REST, t)));
    }
}

/// De combien a tourné ce rouleau de la salle. Trois dessins alignés quand ça gagne, et pas autrement.
fn drum(stand: &Stand, k: usize, r: usize, now: f32) -> f32 {
    let Some(s) = &stand.spins[k] else { return r as f32 * FRAC_PI_2 / 2.0 };
    let mark = match s.line {
        Some(line) => line % 4,
        None => (s.nth as usize + r * (1 + s.nth as usize % 3)) % 4,
    };
    let left = 1.0 - ((now - s.since) / HALTS[r]).clamp(0.0, 1.0);
    mark as f32 * FRAC_PI_2 / 2.0 - left.powf(1.6) * TAU * (3.0 + r as f32)
}

/// Les machines qui gagnent ou qui boudent, la case qui sort, et les lumières du soir.
fn shine(
    time: Res<Time>,
    (party, land, stand, hour): (Res<Party>, Res<Land>, Res<Stand>, Res<Hour>),
    eye: Query<&GlobalTransform, With<Camera3d>>,
    mut specks: ResMut<Specks>,
    mut fired: Local<[u32; 3]>,
) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    for k in 0..3 {
        let s = land.0.nth("machine", k as u8);
        if let Some(spin) = stand.spins[k].as_ref().filter(|p| p.nth != fired[k] && now > p.since + SPIN) {
            fired[k] = spin.nth;
            if let Some(line) = spin.line {
                let pot = game::MACHINES[k].pays[line].pays == 0;
                specks.sparks(s.local(0.0, 1.0, 0.6), if pot { 90 } else { 22 }, if pot { 7.0 } else { 3.5 }, GOLD);
                specks.confetti(s.local(0.0, 2.2, 0.4), if pot { 160 } else { 18 });
            }
        }
        if stand.tilt[k] > now && specks.dice.next() < dt * 9.0 {
            specks.cloud(s.local(0.0, 1.9, 0.1), 1, 0.3, Vec3::Y * 0.8, 0.3, 0x8a8494);
            if specks.dice.next() < 0.4 {
                specks.sparks(s.local(0.3, 1.4, 0.3), 5, 2.5, 0xffe07a);
            }
        }
    }
    let hall = land.0.spot("casino");
    if eye.iter().next().is_none_or(|e| e.translation().distance(hall.at) > 160.0) {
        return;
    }
    // La case qui vient de sortir s'allume.
    if let Some(Phase::Done { since, n }) = party.state.as_ref().map(|s| s.fixtures.wheel.phase) {
        let table = land.0.spot("tapis");
        let at = cell(On::Number(n));
        let mut s = Speck::new(Sort::Halo, table.local(at.x, 0.98, at.y), 0.2 + 0.04 * (party.since(since) * 7.0).sin(), 1.0, GOLD);
        s.alpha = 0.55;
        specks.hold(s, 0.0);
    }
    // Le soir, l'enseigne et le lustre se voient de loin.
    let dark = darkness(hour.phase);
    if dark > 0.02 {
        let mut glow = |at: Vec3, size: f32, color: u32, alpha: f32| {
            let mut s = Speck::new(Sort::Halo, at, size, 1.0, color);
            s.alpha = alpha * dark;
            specks.hold(s, 0.0);
        };
        for x in [-2.2, 0.0, 2.2] {
            glow(hall.local(x, 5.95, 9.0), 2.6, 0xffb84a, 0.17);
        }
        glow(hall.local(0.0, 4.7, 0.0), 3.2, 0xffd08a, 0.16);
        for (k, color) in [0xff6a5a, 0x5fe0e8, 0x5ad0c0].into_iter().enumerate() {
            glow(land.0.nth("machine", k as u8).local(0.0, 1.8, 0.5), 0.8, color, 0.2);
        }
    }
    // Un lot précieux jette un éclat de temps en temps.
    if let Some(state) = party.state.as_ref()
        && specks.dice.next() < dt * 1.4
    {
        let k = specks.dice.index(5);
        if let Some(lot) = PRIZES.get(state.fixtures.window[k] as usize) {
            let x = (k as f32 - 2.0) * 0.62 + specks.dice.range(-0.15, 0.15);
            let y = specks.dice.range(1.1, 1.45);
            specks.add(Speck::new(Sort::Star, land.0.spot("vitrine").local(x, y, 0.24), 0.06, 0.5, glint(lot.tier)));
        }
    }
}

/// La boule à facettes promène ses taches de couleur tout autour d'elle, là où on l'a emmenée.
fn disco(
    time: Res<Time>,
    (party, land): (Res<Party>, Res<Land>),
    mut heard: MessageReader<Heard>,
    (mut specks, mut shining): (ResMut<Specks>, ResMut<Shining>),
    mut on: Local<Option<(u16, f32)>>,
) {
    let now = time.elapsed_secs();
    shining.0 = None;
    let Some(state) = party.state.as_ref() else {
        *on = None;
        return;
    };
    for Heard(e) in heard.read() {
        let Event::Honk { at, item: Item::Disco } = e else { continue };
        // Celle que l'on vient d'allumer : la plus proche de l'endroit annoncé.
        let far = |id: u16| party.at(id).map_or(f32::MAX, |p| p.at.distance(Vec3::from(*at)));
        let ball = state.props.iter().filter(|p| p.item == Item::Disco).min_by(|a, b| far(a.id).total_cmp(&far(b.id)));
        *on = ball.map(|p| (p.id, now + 25.0));
    }
    let Some((at, _)) = on.filter(|o| now < o.1).and_then(|o| Some((party.at(o.0)?.at, o.1))) else { return };
    shining.0 = Some(at);
    let (floor, _) = (land.0.ground(at.x, at.z), ());
    for k in 0..22 {
        let a = k as f32 * 2.4 + now * if k % 2 == 0 { 0.5 } else { -0.38 };
        let r = 1.0 + 6.0 * ((k as f32 * 0.618).fract()) + 0.5 * (now * 0.8 + k as f32).sin();
        let p = vec3(at.x + a.sin() * r, 0.0, at.z + a.cos() * r);
        let y = land.0.ground(p.x, p.z).max(floor - 1.0) + 0.3;
        let color = [0xff5a8a, 0x5ad0ff, 0xffd84a, 0x8aea5a, 0xc08aff][k % 5];
        let mut s = Speck::new(Sort::Halo, vec3(p.x, y, p.z), 0.42, 1.0, color);
        s.alpha = 0.55 + 0.3 * (now * 3.0 + k as f32 * 1.7).sin();
        specks.hold(s, 0.0);
    }
    let mut s = Speck::new(Sort::Spark, at + Vec3::Y * 0.15, 0.3 + 0.08 * (now * 9.0).sin(), 1.0, 0xffffff);
    s.angle = now * 1.7;
    specks.hold(s, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La bille finit au milieu de sa case, au fond, et ne traverse jamais le bois.
    #[test]
    fn the_ball_rests_in_its_pocket() {
        let (ahead, r, y) = ball(REST);
        assert!(ahead.abs() < 1e-4 && (r - 0.40).abs() < 1e-4 && (0.03..0.045).contains(&y), "{ahead} {r} {y}");
        let mut last = ball(0.0);
        for k in 1..=700 {
            let now = ball(k as f32 * 0.01);
            assert!(now.0 <= last.0 && now.1 <= last.1 + 1e-6, "elle recule à {k}");
            assert!((0.39..0.67).contains(&now.1) && (0.035..0.21).contains(&now.2), "{k} : {now:?}");
            last = now;
        }
        const { assert!(REST < Wheel::ROLL) };
    }

    #[test]
    fn stakes_lie_on_their_cell() {
        for on in (0..37).map(On::Number).chain((0..3).map(On::Dozen)).chain([On::Red, On::Low, On::High]) {
            let c = cell(on);
            assert!(c.x.abs() < 2.1 && c.y.abs() < 0.6, "{on:?} {c}");
            assert!((0..8).all(|p| beside(p).abs().cmplt(vec2(0.1, 0.11)).all()));
        }
    }
}
