//! Ce qui distingue un bolide d'un autre, une fois la carrosserie mise à part : par où il crache, ce qu'il sème, comment il ronronne et
//! comment il s'annonce. Et la dépanneuse, qui vient les chercher tous.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game::KARTS;
use world::drive::Drive;
use world::island::Spot;
use world::phys::{Did, Walker};
use world::track::Track;

use crate::look::specks::{Sort, Speck, Specks};
use crate::sound::Noise;

pub struct Flair {
    /// Le bout du pot de droite, ou de l'unique pot du milieu ; et la taille de la flamme.
    pub pipe: Vec3,
    pub flame: f32,
    /// Ce qu'il sème en roulant : quoi, de quelle couleur, de quelle taille, et si cela tombe ou s'envole.
    trail: (Sort, u32, f32, f32),
    pub horn: Noise,
    pub motor: Noise,
}

const fn flair(pipe: Vec3, flame: f32, trail: (Sort, u32, f32, f32), horn: Noise, motor: Noise) -> Flair {
    Flair { pipe, flame, trail, horn, motor }
}

/// Dans l'ordre de `game::KARTS`. Les pots sont ceux de `tools/models/racers.ts`.
pub const FLAIRS: [Flair; KARTS.len()] = [
    flair(vec3(0.3, 0.54, -1.08), 0.4, (Sort::Smoke, 0xcfc8be, 0.09, -0.6), Noise::Toot, Noise::Putter),
    // Des spores.
    flair(vec3(0.29, 0.6, -1.12), 0.4, (Sort::Flake, 0xffe49a, 0.05, -0.5), Noise::Spores, Noise::Puffer),
    // Des braises.
    flair(vec3(0.29, 0.48, -1.07), 0.46, (Sort::Spark, 0xff8a3a, 0.09, -0.8), Noise::Roar, Noise::Rumble),
    // Du miel.
    flair(vec3(0.0, 0.625, -1.4), 0.5, (Sort::Flake, 0xffb92e, 0.055, 7.0), Noise::Buzz, Noise::Drone),
    // Des bulles.
    flair(vec3(0.28, 0.5, -1.07), 0.4, (Sort::Bubble, 0xdff4ff, 0.1, -1.2), Noise::Squeak, Noise::Bubbles),
    // Il goutte.
    flair(vec3(0.29, 0.47, -1.08), 0.4, (Sort::Flake, 0xd6f2ff, 0.05, 9.0), Noise::Fathom, Noise::Outboard),
    // Des feuilles mortes.
    flair(vec3(0.33, 0.4, -1.07), 0.4, (Sort::Petal, 0xf08a2c, 0.11, 1.6), Noise::Cackle, Noise::Rattle),
    // Des étoiles.
    flair(vec3(0.0, 0.47, -1.2), 0.62, (Sort::Star, 0xfff0b0, 0.1, 0.0), Noise::Siren, Noise::Thruster),
];

impl Flair {
    /// Les côtés où il y a un pot.
    pub fn sides(&self) -> &'static [f32] {
        if self.pipe.x > 0.0 { &[1.0, -1.0] } else { &[1.0] }
    }

    /// Une trace de son passage, de loin en loin.
    pub fn sow(&self, specks: &mut Specks, at: &Transform, pace: f32, dt: f32) {
        if specks.dice.next() > dt * 11.0 * pace {
            return;
        }
        let (sort, color, size, fall) = self.trail;
        let side = specks.dice.range(-0.35, 0.35);
        let from = at.transform_point(vec3(side, specks.dice.range(0.25, 0.6), -1.15));
        let mut s = Speck::new(sort, from, size * specks.dice.range(0.7, 1.3), specks.dice.range(0.7, 1.3), color);
        s.vel = at.rotation * vec3(side * 1.6, specks.dice.range(0.2, 1.1), specks.dice.range(0.0, 1.4));
        (s.fall, s.drag, s.spin) = (fall, 0.8, side * 12.0);
        specks.add(s);
    }
}

/// Secondes à pousser pour rien avant qu'elle n'arrive, puis durée du trajet.
const PATIENCE: f32 = 1.8;
const TRIP: f32 = 1.1;
/// Plus loin de la piste que cela, on n'est plus en train de courir : on s'est perdu, et c'est très bien aussi.
const REACH: f32 = 14.0;

/// La dépanneuse : un bolide coincé dans les pneus, ou tombé à l'eau, revient au milieu de la piste par la voie des airs.
#[derive(Default)]
pub struct Tow {
    stuck: f32,
    /// Le dernier endroit où tout allait bien, en mètres depuis la ligne.
    last: Option<f32>,
    /// D'où l'on décolle, où l'on va, et où l'on en est, de 0 à 1.
    trip: Option<(Spot, Spot, f32)>,
}

impl Tow {
    /// En course, on ne finit pas à la nage : elle sait où ramener celui qui tombe à l'eau.
    pub fn fishes(&self, racing: bool) -> bool {
        racing && self.last.is_some()
    }

    /// Rend vrai tant qu'elle s'en occupe : le conducteur, lui, n'a plus rien à dire.
    pub fn mind(&mut self, track: &Track, (w, d): (&mut Walker, &mut Drive), gas: f32, racing: bool, dt: f32, did: &mut Vec<Did>) -> bool {
        if let Some((from, to, t)) = &mut self.trip {
            *t = (*t + dt / TRIP).min(1.0);
            let u = *t * *t * (3.0 - 2.0 * *t);
            w.at = from.at.lerp(to.at, u) + Vec3::Y * 2.4 * (1.0 - (2.0 * u - 1.0).powi(2));
            w.yaw = from.yaw + ((to.yaw - from.yaw + PI).rem_euclid(TAU) - PI) * u;
            (w.vel, w.grounded, w.swimming, *d) = (Vec3::ZERO, false, false, Drive::default());
            if *t >= 1.0 {
                w.grounded = true;
                (self.trip, self.stuck) = (None, 0.0);
                did.push(Did::Land(4.0));
            }
            return true;
        }
        if d.speed.abs() > 2.0 && track.on(w.at) {
            self.last = Some(track.find(w.at.xz()).0);
        }
        let near = self.last.map(|s| track.beside(s, 0.0)).filter(|spot| racing || spot.at.distance(w.at) < REACH);
        let pushes = gas.abs() > 0.5 && d.speed.abs() < 0.8 && w.grounded;
        self.stuck = if pushes { self.stuck + dt } else { 0.0 };
        if let Some(to) = near.filter(|_| self.stuck > PATIENCE || racing && w.swimming) {
            self.trip = Some((Spot { at: w.at, yaw: w.yaw }, to, 0.0));
            did.push(Did::Jump);
        }
        self.trip.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kart_stuck_in_the_tyres_is_flown_back_to_the_middle() {
        let track = Track::new(|_, _| 3.0);
        let (mut tow, mut did) = (Tow::default(), vec![]);
        let spot = track.beside(60.0, 1.0);
        let (mut w, mut d) = (Walker::new(spot.at, spot.yaw), Drive::default());
        d.speed = 9.0;
        // Il roule, puis il s'encastre de travers dans le décor.
        assert!(!tow.mind(&track, (&mut w, &mut d), 1.0, false, 0.1, &mut did));
        (w.at, w.yaw, d.speed) = (track.beside(60.0, 7.0).at, spot.yaw + 2.0, 0.0);
        let mut waits = 0.0;
        while !tow.mind(&track, (&mut w, &mut d), 1.0, false, 0.1, &mut did) {
            waits += 0.1;
            assert!(waits < 3.0, "personne ne vient");
        }
        assert!(waits > 1.5, "on doit d'abord pouvoir s'en sortir seul");
        while tow.mind(&track, (&mut w, &mut d), 1.0, false, 0.1, &mut did) {}
        assert!(track.find(w.at.xz()).1.abs() < 0.3, "pas au milieu : {}", w.at);
        assert!((w.yaw - spot.yaw).abs() < 0.1, "de travers");
    }

    #[test]
    fn nobody_ends_a_race_swimming() {
        let track = Track::new(|_, _| 3.0);
        let (mut tow, mut did) = (Tow::default(), vec![]);
        let spot = track.beside(60.0, 0.0);
        let (mut w, mut d) = (Walker::new(spot.at, spot.yaw), Drive::default());
        d.speed = 9.0;
        assert!(!tow.fishes(true), "ramené où ?");
        tow.mind(&track, (&mut w, &mut d), 1.0, true, 0.1, &mut did);
        (w.at, w.swimming) = (vec3(70.0, -0.5, 60.0), true);
        // En promenade, on descend ; en course, elle est déjà là.
        assert!(!tow.fishes(false) && tow.fishes(true));
        assert!(tow.mind(&track, (&mut w, &mut d), 1.0, true, 0.1, &mut did));
        while tow.mind(&track, (&mut w, &mut d), 1.0, true, 0.1, &mut did) {}
        assert!(track.on(w.at) && !w.swimming);
    }

    #[test]
    fn far_from_the_track_nobody_comes() {
        let track = Track::new(|_, _| 3.0);
        let (mut tow, mut did) = (Tow::default(), vec![]);
        let spot = track.beside(60.0, 0.0);
        let (mut w, mut d) = (Walker::new(spot.at, spot.yaw), Drive::default());
        d.speed = 9.0;
        tow.mind(&track, (&mut w, &mut d), 1.0, false, 0.1, &mut did);
        (w.at, d.speed) = (vec3(-40.0, 3.0, -40.0), 0.0);
        assert!(!(0..100).any(|_| tow.mind(&track, (&mut w, &mut d), 1.0, false, 0.1, &mut did)));
    }
}
