//! D'un anneau à l'autre, vu par qui le traverse : on s'étire, un tunnel de lumière, et recraché de l'autre côté avec du givre
//! sur les épaules.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game::{BodyId, Event, Fixtures, Fx};
use world::Island;
use world::island::RINGS;
use world::noise::smooth;

use super::middle;
use crate::cast::Shown;
use crate::eye::Eye;
use crate::look::specks::{Sort, Speck, Specks};
use crate::look::{Grade, Land};
use crate::party::{Heard, Party};
use crate::sound::{Noise, Play};
use crate::stroll::Hero;

/// Où l'on en est, soi : les autres disparaissent simplement d'ici. Les instants sont ceux du jeu.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum Voyage {
    #[default]
    Here,
    Away(f32),
    Back(f32),
}

impl Voyage {
    /// Nulle part : on ne se voit plus, et l'on ne commande plus rien.
    pub fn away(self) -> bool {
        matches!(self, Voyage::Away(_))
    }
    /// Ce qui vient ensuite. `afar` : l'hôte nous sait entre deux anneaux ; `out` : il vient de nous reposer quelque part.
    fn next(self, now: f32, afar: bool, out: bool) -> Self {
        match self {
            Voyage::Away(_) if out => Voyage::Back(now),
            // Il a dit non, ou l'on n'était que passager ; et l'on ne reste jamais coincé là-dedans.
            Voyage::Away(t) if !afar && now - t > 0.9 || now - t > 4.0 => Voyage::Back(now),
            Voyage::Here if afar => Voyage::Away(now),
            // L'état retarde un peu sur l'événement : il nous croit encore en route.
            Voyage::Back(t) if !afar && now - t > OUT => Voyage::Here,
            same => same,
        }
    }
}

/// Le temps que l'image s'étire, que l'eau se referme, puis que le bout du tunnel s'ouvre.
const PULL: f32 = 0.4;
const SHUT: (f32, f32) = (0.14, 0.52);
const OUT: f32 = 0.75;
/// L'œil attend de l'autre côté, face à l'anneau, puis revient dans le dos.
const WATCH: f32 = 1.1;
const SWING: f32 = 1.5;

pub fn plug(app: &mut App) {
    app.init_resource::<Voyage>().add_systems(Update, (travel, shiver));
}

fn travel(
    time: Res<Time>,
    (party, hero, land): (Res<Party>, Res<Hero>, Res<Land>),
    (mut voyage, mut eye): (ResMut<Voyage>, ResMut<Eye>),
    (mut heard, mut play): (MessageReader<Heard>, MessageWriter<Play>),
    mut lens: Query<&mut Grade>,
    (mut was, mut landed, mut cold): (Local<Voyage>, Local<Option<f32>>, Local<f32>),
) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    let fx = party.me().and_then(|m| m.fx);
    let mut out = None;
    for Heard(e) in heard.read() {
        if let Event::Teleport { player, yaw, at } = e
            && *player == party.me
        {
            let ours = |name: &str| land.0.spot(name).at.distance(Vec3::from(*at)) < 8.0;
            out = Some((*yaw, RINGS.iter().chain(&["puits"]).any(|name| ours(name))));
        }
    }
    let mut next = if party.on() { voyage.next(now, fx == Some(Fx::Afar), out.is_some()) } else { Voyage::Here };
    // Un défi ou la fête nous a repris en route : pas de sortie à montrer, on est déjà ailleurs.
    let elsewhere = out.is_some_and(|(_, ours)| !ours);
    if elsewhere && (next != Voyage::Here || landed.is_some()) {
        next = Voyage::Back(now - OUT);
        (*landed, *cold, eye.orbit) = (None, 0.0, 0.0);
    }
    voyage.set_if_neq(next);
    // C'est `stroll` qui sait que l'on vient d'entrer.
    if std::mem::replace(&mut *was, next) != next {
        match next {
            Voyage::Away(_) => _ = play.write(Play::new(Noise::Tunnel)),
            // On se voit sortir : l'œil est déjà là, en face.
            Voyage::Back(_) if !elsewhere => {
                if let Some((yaw, _)) = out {
                    (eye.yaw, eye.orbit, eye.pitch, eye.now) = (yaw + PI, PI, eye.pitch.min(0.2), 1.6);
                    *landed = Some(now);
                }
                *cold = 1.0;
            }
            _ => {}
        }
    }
    if let Some(at) = *landed {
        // Qui tourne la tête reprend l'œil tout de suite.
        let rush = if eye.still == 0.0 { dt * 3.0 } else { 0.0 };
        let since = now - at + rush;
        *landed = (since < WATCH + SWING).then_some(at - rush);
        eye.orbit = PI * (1.0 - smooth(WATCH, WATCH + SWING, since));
    }
    // Le givre de l'écran fond bien avant celui des épaules.
    let frozen = fx == Some(Fx::Frost) || matches!(*voyage, Voyage::Back(_));
    *cold *= if frozen { (-0.45 * dt).exp() } else { 0.0 };
    let trip = match *voyage {
        Voyage::Here => Vec4::ZERO,
        Voyage::Away(t) => vec4(smooth(0.0, PULL, now - t), smooth(SHUT.0, SHUT.1, now - t).max(0.001), 0.0, 0.0),
        Voyage::Back(t) => vec4(1.0 - smooth(0.0, OUT, now - t), 1.0, smooth(0.0, OUT * 0.85, now - t), 0.0),
    };
    let frost = if voyage.away() { 0.0 } else { smooth(0.12, 0.8, *cold) };
    let trip = trip.with_w(frost);
    for mut g in &mut lens {
        if g.trip != trip {
            g.trip = trip;
        }
    }
    // Rien à voir dehors : autant ne pas laisser l'œil dériver.
    if voyage.away() {
        eye.target = eye.target.lerp(hero.walker.at + Vec3::Y * 1.35, 1.0 - (-3.0 * dt).exp());
    }
}

/// L'eau de l'anneau n'arrête personne, mais l'œil ne passe pas derrière : à quelle distance doit-il rester ?
pub fn short_of_a_veil(island: &Island, fix: Option<&Fixtures>, eye: &Eye, far: f32) -> f32 {
    let back = eye.back();
    let open = |r: usize| fix.is_some_and(|f| r == 2 || f.ring.open(r as u8).is_some());
    // À la sortie, l'œil fait le tour de nous : il ne passe pas non plus à côté du bord, il se retrouverait derrière.
    let wide = if eye.orbit == 0.0 { 2.4 } else { 12.0 };
    let all = (0..RINGS.len()).filter(|r| open(*r)).filter_map(|r| {
        let (at, _, ahead) = middle(island, r);
        let (from, slope) = ((eye.target - at).dot(ahead), back.dot(ahead));
        let gap = -from / slope;
        (gap > 0.0 && (eye.target + back * gap).distance(at) < wide).then_some((gap - 0.3 / slope.abs()).max(0.5))
    });
    all.fold(far, f32::min)
}

/// Qui en revient garde un peu de l'hiver de là-bas : des flocons, et de la buée.
fn shiver(time: Res<Time>, (party, shown): (Res<Party>, Res<Shown>), mut specks: ResMut<Specks>) {
    let Some(state) = party.state.as_ref() else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs());
    for p in state.players.iter().filter(|p| p.fx == Some(Fx::Frost)) {
        let Some(at) = shown.0.get(&(p.id as BodyId)).copied() else { continue };
        if specks.dice.next() < dt * 9.0 {
            let (a, r) = (specks.dice.range(0.0, TAU), specks.dice.range(0.1, 0.35));
            let mut s = Speck::new(Sort::Flake, at + vec3(a.sin() * r, specks.dice.range(0.7, 1.3), a.cos() * r), 0.035, 1.3, 0xffffff);
            (s.vel, s.fall, s.drag) = (vec3(a.sin() * 0.3, 0.1, a.cos() * 0.3), 0.9, 1.2);
            specks.add(s);
        }
        // Une bouffée toutes les deux secondes.
        if (t * 0.5 + f32::from(p.id) * 0.37).fract() < 0.18 && specks.dice.next() < dt * 14.0 {
            let ahead = party.at(p.id as BodyId).map_or(Vec3::Z, |q| q.turn * Vec3::Z);
            let mut s = Speck::new(Sort::Smoke, at + Vec3::Y * 0.78 + ahead * 0.4, 0.04, 0.9, 0xffffff);
            (s.vel, s.grow, s.alpha, s.drag) = (ahead * 0.7 + Vec3::Y * 0.12, 0.2, 0.15, 1.6);
            s.angle = specks.dice.range(0.0, TAU);
            specks.add(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_gets_stuck_in_the_tunnel() {
        let gone = Voyage::Away(10.0);
        assert_eq!(Voyage::Here.next(10.0, true, false), gone, "le passager part aussi");
        assert_eq!(gone.next(10.3, false, false), gone, "la réponse de l'hôte est en chemin");
        assert_eq!(gone.next(11.0, false, false), Voyage::Back(11.0), "il a refusé");
        assert_eq!(gone.next(11.8, true, true), Voyage::Back(11.8));
        assert_eq!(gone.next(14.5, true, false), Voyage::Back(14.5), "il ne répond plus");
        // L'état d'il y a un instant ne nous renvoie pas d'où l'on vient.
        assert_eq!(Voyage::Back(11.8).next(12.0, true, false), Voyage::Back(11.8));
        assert_eq!(Voyage::Back(11.8).next(12.8, false, false), Voyage::Here);
    }

    #[test]
    fn the_eye_stays_on_our_side_of_the_water() {
        let island = Island::new();
        let (at, _, ahead) = middle(&island, 2);
        let fix = Fixtures::default();
        let room = |yaw: f32| {
            let mut eye = Eye::default();
            (eye.target, eye.yaw, eye.pitch) = (at + ahead * 1.5, yaw, 0.0);
            short_of_a_veil(&island, Some(&fix), &eye, 6.0)
        };
        // On vient de sortir, dos à l'anneau ; puis on se retourne vers lui.
        let out = ahead.x.atan2(ahead.z);
        assert!(room(out + PI) < 1.5);
        assert_eq!(room(out), 6.0);
        // À la sortie, l'œil fait le tour sans jamais passer derrière l'eau, même loin du bord.
        for k in 0..60 {
            let mut eye = Eye::default();
            (eye.target, eye.yaw, eye.pitch, eye.orbit) = (at + ahead * 1.5, out + PI, 0.1, PI * (1.0 - k as f32 / 60.0));
            let far = short_of_a_veil(&island, Some(&fix), &eye, 6.0);
            let side = (eye.target + eye.back() * far - at).dot(ahead);
            assert!(side > 0.0, "au pas {k}, l'œil est derrière le voile : {side}");
        }
    }
}
