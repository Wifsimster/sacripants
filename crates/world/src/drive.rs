//! Tout ce qui a des roues : le vélo et le bolide roulent selon les mêmes règles, seuls les chiffres changent.

use glam::{Vec2, vec2};
use rapier3d::prelude::QueryFilter;

use crate::island::{DEEP, Island};
use crate::phys::{Did, GRAVITY, Scene, Slid, Walker, turn};

/// Un engin, en chiffres.
pub struct Wheels {
    /// Vitesse de pointe, en mètres par seconde, puis ce que l'on gagne à forcer.
    pub top: f32,
    pub rush: f32,
    pub gain: f32,
    pub brake: f32,
    pub back: f32,
    /// Radians par seconde : à petite allure, puis à fond.
    pub turn: [f32; 2],
    /// Combien la route suit le cap : peu, et l'arrière chasse.
    pub grip: f32,
    /// Élan d'un petit saut.
    pub hop: f32,
    /// Garder le saut enfoncé dans un virage fait déraper.
    pub drifts: bool,
    /// Rayon et hauteur de ce qui se cogne.
    pub body: (f32, f32),
}

pub const BIKE: Wheels = Wheels {
    top: 9.8,
    rush: 2.6,
    gain: 7.5,
    brake: 17.0,
    back: 2.2,
    turn: [2.8, 1.8],
    grip: 11.0,
    hop: 6.4,
    drifts: false,
    body: (0.3, 1.3),
};
pub const KART: Wheels = Wheels {
    top: 16.5,
    rush: 0.0,
    gain: 12.0,
    brake: 26.0,
    back: 5.5,
    turn: [2.3, 1.45],
    grip: 7.0,
    hop: 4.4,
    drifts: true,
    body: (0.5, 1.2),
};

/// Ce que demande le conducteur.
#[derive(Clone, Copy, Default)]
pub struct Steer {
    /// 1 pour avancer, -1 pour freiner puis reculer.
    pub gas: f32,
    /// 1 à droite.
    pub turn: f32,
    pub hop: bool,
    pub hold: bool,
    pub rush: bool,
    /// La part de la vitesse de pointe que laisse le terrain.
    pub ground: f32,
    /// La part du poids qui s'est envolée, de 0 à 1.
    pub light: f32,
}

/// Où en est un engin.
#[derive(Clone, Copy, Default, Debug)]
pub struct Drive {
    /// Négative en marche arrière.
    pub speed: f32,
    /// Le guidon, de -1 à gauche jusqu'à 1 à droite.
    pub wheel: f32,
    /// L'écart entre là où l'on regarde et là où l'on va.
    pub slip: f32,
    /// Le côté du dérapage en cours, ou 0.
    pub drift: f32,
    pub charge: f32,
    /// Secondes de turbo encore à venir.
    pub boost: f32,
    /// Bousculé par un autre.
    pub knock: Vec2,
    /// Vitesse à laquelle le sol nous élève : de quoi décoller en haut d'une bosse.
    climb: f32,
}

impl Drive {
    /// 0, puis 1 et 2 quand le dérapage a assez duré pour valoir un turbo, puis un gros.
    pub fn sparks(&self) -> u8 {
        (self.charge > 0.8) as u8 + (self.charge > 1.9) as u8
    }

    fn skid(&mut self, w: &Wheels, steer: &Steer, firm: bool, dt: f32, did: &mut Vec<Did>) {
        if self.drift == 0.0 {
            if firm && steer.hold && self.speed > w.top * 0.45 && steer.turn.abs() > 0.35 {
                (self.drift, self.charge) = (steer.turn.signum(), 0.0);
            }
            return;
        }
        self.charge += dt * (0.7 + 0.45 * (steer.turn * self.drift).max(0.0));
        if steer.hold && self.speed > w.top * 0.3 {
            return;
        }
        if !steer.hold && self.sparks() > 0 {
            self.boost = self.boost.max([0.0, 0.7, 1.4][self.sparks() as usize]);
            did.push(Did::Boost);
        }
        (self.drift, self.charge) = (0.0, 0.0);
    }

    /// L'allure, selon le pied, la pente et le terrain.
    fn push(&mut self, w: &Wheels, steer: &Steer, icy: bool, dt: f32) {
        let hold = if icy { 0.35 } else { 1.0 };
        let turbo = self.boost > 0.0;
        self.boost = (self.boost - dt).max(0.0);
        let top = (w.top + if steer.rush { w.rush } else { 0.0 }) * if turbo { 1.4 } else { steer.ground };
        let v = self.speed;
        let slope = (self.climb / v.abs().max(2.0)).clamp(-0.8, 0.8);
        self.speed -= slope * GRAVITY * 0.36 * dt * v.signum();
        if turbo {
            self.speed += (top - v).max(0.0) * 5.0 * dt;
        } else if steer.gas > 0.0 && v > -0.2 {
            // Plus on approche de la pointe, moins on accélère ; au-delà, le vent ramène à la raison.
            self.speed += w.gain * hold * dt * if v < top { steer.gas * (1.0 - (v / top).powi(2)) } else { -((v / top).min(2.0) - 1.0) };
        } else if steer.gas != 0.0 && v.signum() != steer.gas.signum() && v.abs() > 0.3 {
            self.speed -= v.signum() * (w.brake * hold * steer.gas.abs() * dt).min(v.abs());
        } else if steer.gas < 0.0 {
            self.speed = (v + w.gain * 0.6 * steer.gas * dt).max(-w.back);
        } else {
            self.speed -= v.signum() * ((0.7 + v.abs() * 0.35) * dt).min(v.abs());
        }
        self.speed = self.speed.clamp(-w.back * 1.6, (w.top + w.rush) * 1.65);
    }
}

impl Walker {
    /// Comme `step`, mais assis sur quelque chose qui roule.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(
        &mut self,
        scene: &Scene,
        island: &Island,
        (w, d): (&Wheels, &mut Drive),
        steer: Steer,
        filter: QueryFilter,
        dt: f32,
        did: &mut Vec<Did>,
    ) {
        if dt <= 0.0 {
            return;
        }
        let n = (dt / 0.017).ceil().clamp(1.0, 8.0);
        for k in 0..n as usize {
            self.roll(scene, island, (w, d), Steer { hop: steer.hop && k == 0, ..steer }, filter, (dt / n).min(0.034), did);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn roll(
        &mut self,
        scene: &Scene,
        island: &Island,
        (w, d): (&Wheels, &mut Drive),
        steer: Steer,
        filter: QueryFilter,
        dt: f32,
        did: &mut Vec<Did>,
    ) {
        self.loose = 0.0;
        self.coyote -= dt;
        self.buffer = if steer.hop { 0.13 } else { self.buffer - dt };
        let wet = island.water(self.at.x, self.at.z).is_some_and(|y| self.at.y < y - 0.45) && self.at.y > DEEP;
        if wet {
            // À l'eau : la suite se fait à la nage.
            if !std::mem::replace(&mut self.swimming, true) {
                did.push(Did::Splash(self.vel.length().max(6.0)));
            }
            return;
        }
        self.swimming = false;

        let firm = self.air < 0.1;
        let icy = firm && self.at.y > DEEP && island.icy(self.at.x, self.at.z);
        d.wheel += (steer.turn.clamp(-1.0, 1.0) - d.wheel) * (1.0 - (-9.0 * dt).exp());
        if w.drifts {
            d.skid(w, &steer, firm, dt, did);
        }
        if firm {
            d.push(w, &steer, icy, dt);
        }
        // À l'arrêt, le guidon ne fait tourner personne ; en marche arrière, il fait tourner à l'envers.
        let pace = (d.speed.abs() / w.top).min(1.0);
        let mut spin = if d.drift != 0.0 {
            (d.drift * 0.95 + d.wheel * 0.62) * w.turn[1] * 1.2
        } else {
            d.wheel * (w.turn[0] + (w.turn[1] - w.turn[0]) * pace) * (d.speed / 2.5).clamp(-1.0, 1.0)
        };
        if !firm {
            spin *= 0.45;
        }
        self.yaw -= spin * dt;
        let grip = match () {
            _ if !firm => 0.0,
            _ if icy => 1.3,
            _ if d.drift != 0.0 => 3.4,
            _ => w.grip,
        };
        d.slip = ((d.slip + spin * dt) * (-grip * dt).exp()).clamp(-1.3, 1.3);

        let way = self.yaw + d.slip;
        let dir = vec2(way.sin(), way.cos());
        let flat = dir * d.speed + d.knock;
        d.knock *= (-5.0 * dt).exp();
        (self.vel.x, self.vel.z) = (flat.x, flat.y);
        self.vel.y = (self.vel.y - GRAVITY * (1.0 - steer.light) * dt).max(-32.0);
        if self.buffer > 0.0 && self.coyote > 0.0 {
            self.vel.y = w.hop + d.climb.max(0.0) * 0.6;
            (self.buffer, self.coyote, self.grounded) = (0.0, 0.0, false);
            did.push(Did::Jump);
        }

        let was = self.vel;
        // En haut d'une bosse, on décolle au lieu de coller à la pente d'en face.
        let snap = d.climb < 1.3 && self.grounded;
        let Slid { real, wall, bounce, landed } = self.slide(scene, island, w.body, snap, filter, dt, did);
        let got = vec2(real.x, real.z);
        if wall {
            let lost = d.speed.abs() - got.dot(dir * d.speed.signum()).max(0.0);
            if lost > d.speed.abs() * 0.45 {
                // De plein fouet : on rebondit.
                if lost > 3.0 {
                    did.push(Did::Crash(lost));
                }
                d.knock = -dir * d.speed.signum() * lost.min(14.0) * 0.4;
                (d.speed, d.drift, d.charge, d.boost) = (0.0, 0.0, 0.0, 0.0);
            } else if got.length() > 1.0 {
                // En frottant : le mur redresse la trajectoire.
                let along = got.x.atan2(got.y) + if d.speed < 0.0 { std::f32::consts::PI } else { 0.0 };
                self.yaw = turn(self.yaw, along, 0.16);
                d.slip *= 0.7;
                d.speed *= 1.0 - 1.4 * dt;
            }
        }
        if bounce {
            (self.vel.y, self.grounded, self.air) = (15.5, false, 0.0);
            did.push(Did::Bounce);
            return;
        }
        if landed {
            if !self.grounded && was.y < -4.0 {
                did.push(Did::Land(-was.y));
            }
            // Une marche franchie d'un coup n'est pas une rampe.
            let rise = real.y.clamp(-got.length(), got.length());
            d.climb += (rise - d.climb) * (1.0 - (-22.0 * dt).exp());
            (self.vel.y, self.coyote, self.air) = (-1.0, 0.13, 0.0);
        } else {
            if self.grounded {
                self.vel.y = self.vel.y.max(d.climb);
            }
            d.climb *= (-3.0 * dt).exp();
            self.air += dt;
        }
        self.grounded = landed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::Solid;
    use glam::{Vec3, vec3};

    struct Lab {
        island: Island,
        scene: Scene,
    }

    impl Lab {
        fn ride(&self, w: &Wheels, at: Vec3, yaw: f32, steer: impl Fn(f32) -> Steer, seconds: f32, fps: f32) -> (Walker, Drive, Vec<Did>) {
            let (mut me, mut d, mut did) = (Walker::new(at, yaw), Drive::default(), vec![]);
            for k in 0..(seconds * fps) as usize {
                me.drive(&self.scene, &self.island, (w, &mut d), steer(k as f32 / fps), QueryFilter::default(), 1.0 / fps, &mut did);
            }
            (me, d, did)
        }
        fn on(&self, x: f32, z: f32) -> Vec3 {
            vec3(x, self.island.ground(x, z) + 0.1, z)
        }
    }

    #[test]
    fn a_bicycle_rides() {
        let island = Island::new();
        let lab = Lab { scene: Scene::new(&island), island };
        let gas = Steer { gas: 1.0, ground: 1.0, ..Default::default() };

        // De la place jusqu'au port, plus vite qu'à pied, à toutes les cadences.
        for fps in [30.0, 60.0, 144.0] {
            let (me, d, _) = lab.ride(&BIKE, lab.on(0.0, 8.0), 0.03, |_| gas, 4.0, fps);
            assert!(me.at.z > 36.0 && d.speed > 8.5, "{} {d:?} ({fps} images/s)", me.at);
            assert!((me.at.y - lab.island.ground(me.at.x, me.at.z)).abs() < 0.3, "{}", me.at);
            // On freine, on s'arrête, on recule.
            let stop = |t: f32| if t < 3.0 { gas } else { Steer { gas: -1.0, ..gas } };
            let (_, d, _) = lab.ride(&BIKE, lab.on(0.0, 8.0), 0.03, stop, 5.5, fps);
            assert!(d.speed < -1.0, "{d:?}");
        }

        // Le guidon à droite tourne à droite : la route vire vers les x décroissants quand on regarde le sud.
        let (me, ..) = lab.ride(&BIKE, lab.on(0.0, 8.0), 0.0, |_| Steer { turn: 1.0, ..gas }, 0.9, 60.0);
        assert!(me.at.x < -0.5, "{}", me.at);

        // À l'arrêt, le guidon ne sert à rien.
        let (me, ..) = lab.ride(&BIKE, lab.on(0.0, 8.0), 0.0, |_| Steer { turn: 1.0, ..Default::default() }, 1.0, 60.0);
        assert!(me.yaw.abs() < 0.01, "{}", me.yaw);

        // Un tronc arrête net, et cela se sait.
        let trunk = |t: &&crate::Thing| matches!(t.solid, Solid::Post(r, h) if r > 0.2 && h > 2.0) && t.at.y > 3.0 && t.at.length() < 60.0;
        let tree = lab.island.things.iter().find(trunk).unwrap();
        let from = lab.on(tree.at.x, tree.at.z - 9.0);
        let (me, _, did) = lab.ride(&BIKE, from, 0.0, |_| gas, 2.0, 60.0);
        assert!(did.iter().any(|d| matches!(d, Did::Crash(v) if *v > 3.0)) && me.at.z < tree.at.z, "{} {} {did:?}", me.at, tree.at);
    }

    #[test]
    fn a_long_drift_pays_off() {
        let mut d = Drive { speed: 14.0, ..Default::default() };
        let held = Steer { turn: 1.0, hold: true, gas: 1.0, ground: 1.0, ..Default::default() };
        let mut did = vec![];
        for _ in 0..180 {
            d.skid(&KART, &held, true, 1.0 / 60.0, &mut did);
        }
        assert!(d.sparks() == 2 && did.is_empty());
        d.skid(&KART, &Steer { hold: false, ..held }, true, 1.0 / 60.0, &mut did);
        assert!(did == [Did::Boost] && d.boost > 1.0 && d.drift == 0.0);
        for _ in 0..40 {
            d.push(&KART, &held, false, 1.0 / 60.0);
        }
        assert!(d.speed > KART.top * 1.2, "{d:?}");
        // Trop court, un dérapage ne vaut rien.
        did.clear();
        for _ in 0..20 {
            d.skid(&KART, &held, true, 1.0 / 60.0, &mut did);
        }
        d.boost = 0.0;
        d.skid(&KART, &Steer { hold: false, ..held }, true, 1.0 / 60.0, &mut did);
        assert!(did.is_empty() && d.boost == 0.0);
    }
}
