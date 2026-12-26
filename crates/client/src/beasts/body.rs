//! Le corps d'une bête : ses os, la posture qu'on lui demande, et la place de chaque pièce.
//!
//! Tout se mesure en mètres, dans le repère de la bête au repos. Chaque modèle est dessiné à sa place : au repos, aucune pièce ne
//! bouge, et une posture (`Frame`) ne dit que des écarts. Une posture nulle, c'est la bête du modèle fixe.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;

use bevy::prelude::*;
use world::noise::{mix, smooth};

/// Une pièce, et ce qu'elle suit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Trunk,
    Neck(usize),
    Collar,
    Bell,
    Head,
    Jaw,
    Ear(usize),
    Lid(usize),
    Tail(usize),
    Wing(usize),
    /// Le bout de l'aile, après le poignet.
    Tip(usize),
    /// La patte, de l'avant gauche à l'arrière droite, puis l'os : cuisse, jambe, pied.
    Leg(usize, usize),
}

impl Part {
    fn named(name: &str) -> Option<Self> {
        let digit = |k: usize| name.as_bytes().get(k).map(|b| (b - b'0') as usize);
        let last = name.len() - 1;
        Some(match name.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "trunk" => Self::Trunk,
            "collar" => Self::Collar,
            "bell" => Self::Bell,
            "head" => Self::Head,
            "jaw" => Self::Jaw,
            "neck" => Self::Neck(digit(last)?),
            "ear" => Self::Ear(digit(last)?),
            "lid" => Self::Lid(digit(last)?),
            "tail" => Self::Tail(digit(last)?),
            "wing" => Self::Wing(digit(last)?),
            "tip" => Self::Tip(digit(last)?),
            leg if leg.starts_with("leg") => Self::Leg(digit(3)?, (leg.as_bytes()[4] - b'a') as usize),
            _ => return None,
        })
    }
}

/// Un os, vu de la bête au repos : le point autour duquel il tourne, et l'axe si c'est une paupière.
type Joint = (Vec3, Vec3);

/// Le squelette d'une bête, tel que `tools/models/beasts.ts` l'a dessiné.
pub struct Skeleton {
    pub name: &'static str,
    /// Ce dont le jeu grandit le modèle.
    pub scale: f32,
    pub parts: Vec<Part>,
    /// Le nom du modèle de chaque pièce.
    pub models: Vec<String>,
    pub trunk: Vec3,
    /// De la base au crâne : la tête tourne autour du dernier point.
    pub neck: Vec<Vec3>,
    pub muzzle: Vec3,
    pub crown: Vec3,
    pub legs: Vec<[Vec3; 3]>,
    jaw: Vec3,
    bell: Vec3,
    ears: [Vec3; 2],
    /// Les oreilles sont dressées.
    pricked: bool,
    lids: [Joint; 2],
    tail: Vec<Vec3>,
    wings: [Vec3; 2],
    tips: [Vec3; 2],
}

/// Les points d'articulation, écrits par `node tools/models/export.ts` en même temps que les modèles.
static ALL: LazyLock<Vec<Skeleton>> = LazyLock::new(|| {
    let mut all: Vec<(&str, f32, Vec<(&str, Joint)>)> = vec![];
    for line in include_str!("joints.txt").lines() {
        let mut words = line.split_whitespace();
        let Some(name) = words.next() else { continue };
        let v: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
        if let [scale] = v[..] {
            all.push((name, scale, vec![]));
        } else {
            let axis = if v.len() == 6 { Vec3::from_slice(&v[3..]) } else { Vec3::X };
            all.last_mut().expect("une bête avant ses os").2.push((name, (Vec3::from_slice(&v), axis)));
        }
    }
    all.into_iter().map(|(name, scale, joints)| Skeleton::new(name, scale, &joints)).collect()
});

pub fn skeleton(name: &str) -> &'static Skeleton {
    ALL.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("bête inconnue : {name}"))
}

impl Skeleton {
    fn new(name: &'static str, scale: f32, joints: &[(&'static str, Joint)]) -> Self {
        let joint = |n: &str| joints.iter().find(|j| j.0 == n).map_or((Vec3::ZERO, Vec3::X), |j| j.1);
        let at = |n: &str| joint(n).0;
        let row = |n: &str| (0..6).map(|k| format!("{n}{k}")).take_while(|n| joints.iter().any(|j| j.0 == *n)).map(|n| at(&n)).collect();
        let pair = |n: &str| [0, 1].map(|k| at(&format!("{n}{k}")));
        let mut neck: Vec<Vec3> = row("neck");
        neck.push(at("head"));
        let legs = (0..4).filter(|k| joints.iter().any(|j| j.0 == format!("leg{k}a")));
        let (parts, models) = joints.iter().filter_map(|j| Some((Part::named(j.0)?, format!("{name}:{}", j.0)))).unzip();
        Self {
            name,
            scale,
            parts,
            models,
            trunk: at("trunk"),
            neck,
            muzzle: at("muzzle"),
            crown: at("crown"),
            legs: legs.map(|k| ["a", "b", "c"].map(|p| at(&format!("leg{k}{p}")))).collect(),
            jaw: at("jaw"),
            bell: at("bell"),
            ears: pair("ear"),
            pricked: name == "rabbit",
            lids: [0, 1].map(|k| joint(&format!("lid{k}"))),
            tail: row("tail"),
            wings: pair("wing"),
            tips: pair("tip"),
        }
    }
    pub fn skull(&self) -> Vec3 {
        self.neck[self.neck.len() - 1]
    }
    /// De la hanche à la cheville : c'est elle qui fait l'allure.
    pub fn stilt(&self) -> f32 {
        self.legs[0][0].y - self.legs[0][2].y
    }
    /// De combien déplacer la tête, ainsi tournée, pour que le museau touche ce point.
    pub fn touch(&self, spot: Vec3, nod: Vec3) -> Vec3 {
        spot - turn(nod) * (self.muzzle - self.skull()) - self.skull()
    }
}

/// Une posture : de combien chaque os s'écarte du repos. Les angles vont dans l'ordre tangage, lacet, roulis.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub shift: Vec3,
    pub tilt: Vec3,
    /// Où va la tête, sans que le tronc l'entraîne : le cou fait le reste.
    pub head: Vec3,
    pub nod: Vec3,
    /// Le bec ou la bouche : ouverture, et mâchonnement de côté.
    pub jaw: Vec2,
    /// Levée, et couchée vers l'arrière.
    pub ears: [Vec2; 2],
    /// 0 les yeux ouverts, 1 fermés.
    pub lid: f32,
    /// Ouverture, battement, et ce que le bout de l'aile y ajoute.
    pub wings: [Vec3; 2],
    /// Relevée, et de côté.
    pub tail: [Vec2; 3],
    pub bell: Vec2,
    pub feet: [Vec3; 4],
    /// De combien le talon se lève.
    pub toes: [f32; 4],
    /// Le plumage ou la laine qui gonfle.
    pub fluff: f32,
}

impl Frame {
    pub fn mix(&self, to: &Self, f: f32) -> Self {
        let two = |a: Vec2, b: Vec2| a.lerp(b, f);
        let three = |a: Vec3, b: Vec3| a.lerp(b, f);
        Self {
            shift: three(self.shift, to.shift),
            tilt: three(self.tilt, to.tilt),
            head: three(self.head, to.head),
            nod: three(self.nod, to.nod),
            jaw: two(self.jaw, to.jaw),
            ears: [0, 1].map(|k| two(self.ears[k], to.ears[k])),
            lid: mix(self.lid, to.lid, f),
            wings: [0, 1].map(|k| three(self.wings[k], to.wings[k])),
            tail: [0, 1, 2].map(|k| two(self.tail[k], to.tail[k])),
            bell: two(self.bell, to.bell),
            feet: [0, 1, 2, 3].map(|k| three(self.feet[k], to.feet[k])),
            toes: [0, 1, 2, 3].map(|k| mix(self.toes[k], to.toes[k], f)),
            fluff: mix(self.fluff, to.fluff, f),
        }
    }
}

pub fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
pub fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
/// Tangage, lacet, roulis.
pub fn turn(a: Vec3) -> Quat {
    ry(a.y) * rx(a.x) * rz(a.z)
}

/// Tourne une pièce autour d'un de ses points, et porte ce point ailleurs.
fn hinge(at: Vec3, to: Vec3, by: Quat) -> Transform {
    Transform::from_translation(to - by * at).with_rotation(by)
}
/// Sur place.
fn swing(at: Vec3, by: Quat) -> Transform {
    hinge(at, at, by)
}
/// Un os qui allait de `a` vers `b` va maintenant de `p` vers `q`. `with` : ce qui l'entraîne déjà.
fn bone(with: Quat, (a, b): (Vec3, Vec3), (p, q): (Vec3, Vec3)) -> Transform {
    let (was, now) = (with * (b - a).normalize_or(Vec3::Y), (q - p).normalize_or(Vec3::Y));
    hinge(a, p, Quat::from_rotation_arc(was, now) * with)
}

/// Mène une chaîne d'os jusqu'à un point sans changer leur longueur. Trop loin, elle se tend vers lui.
fn chain(p: &mut [Vec3; 5], n: usize, to: Vec3) {
    let long: [f32; 4] = std::array::from_fn(|k| if k < n { p[k].distance(p[k + 1]) } else { 0.0 });
    let base = p[0];
    let all: f32 = long.iter().sum();
    let to = base + (to - base).clamp_length_max(all * 0.995);
    for _ in 0..12 {
        p[n] = to;
        for k in (0..n).rev() {
            p[k] = p[k + 1] + (p[k] - p[k + 1]).normalize_or(Vec3::NEG_Y) * long[k];
        }
        p[0] = base;
        for k in 0..n {
            p[k + 1] = p[k] + (p[k + 1] - p[k]).normalize_or(Vec3::Y) * long[k];
        }
    }
}

/// L'aile repliée a la main vers l'arrière et le dos des plumes en haut. Ouverte, la main part de côté et les plumes vers l'arrière.
fn spread(side: f32, open: f32) -> Quat {
    let wide = Quat::from_mat3(&Mat3::from_cols(Vec3::Y * side, Vec3::NEG_Z, Vec3::NEG_X * side));
    Quat::IDENTITY.slerp(wide, open.clamp(0.0, 1.0))
}

/// La place de chaque pièce, dans l'ordre du squelette ; celle de la tête, pour ce qu'on pose dessus.
pub fn rig(f: &Frame, s: &Skeleton) -> (Vec<Transform>, Transform) {
    let plump = Vec3::splat(1.0 + f.fluff);
    let trunk = hinge(s.trunk, s.trunk + f.shift, turn(f.tilt));

    // Le cou : une chaîne souple chez l'oiseau. Chez les autres, un seul os, qui sort du corps quand il faut s'allonger.
    let n = s.neck.len() - 1;
    let goal = s.skull() + f.head;
    let mut line = [Vec3::ZERO; 5];
    for (p, rest) in line.iter_mut().zip(&s.neck) {
        *p = trunk * *rest;
    }
    if n > 1 {
        chain(&mut line, n, goal);
    } else {
        let long = s.neck[0].distance(s.neck[1]);
        let way = goal - line[0];
        line[1] = line[0] + way.clamp_length(long * 0.7, long * 2.1);
        line[0] = line[1] - way.normalize_or(Vec3::Z) * long;
    }
    let neck: [Transform; 4] =
        std::array::from_fn(|k| if k < n { bone(trunk.rotation, (s.neck[k], s.neck[k + 1]), (line[k], line[k + 1])) } else { trunk });
    let head = hinge(s.skull(), line[n], turn(f.nod));

    let mut tail = [trunk; 3];
    for (k, at) in s.tail.iter().enumerate() {
        let on = if k == 0 { trunk } else { tail[k - 1] };
        tail[k] = on * swing(*at, ry(f.tail[k].y) * rx(f.tail[k].x));
    }
    let side = |k: usize| k as f32 * 2.0 - 1.0;
    let wings = [0, 1].map(|k| {
        let w = f.wings[k];
        // Déployée, elle paraît plus longue : les plumes glissent les unes sur les autres.
        // Et l'épaule recule un peu : la poule pend sous le milieu de ses ailes, pas sous son cou.
        let back = (s.wings[k].z - s.trunk.z) * w.x;
        let arm = Transform::from_translation(s.wings[k] + vec3(0.0, 0.35, -0.6) * back)
            .with_rotation(rz(side(k) * w.y) * spread(side(k), w.x))
            .with_scale(Vec3::splat(1.0 + 0.28 * w.x));
        let arm = trunk * arm * Transform::from_translation(-s.wings[k]);
        [arm, arm * swing(s.tips[k], Quat::from_rotation_y(-side(k) * w.z))]
    });
    let legs: [[Transform; 3]; 4] = std::array::from_fn(|k| {
        let Some(&[hip, knee, foot]) = s.legs.get(k) else { return [trunk; 3] };
        // L'épaule glisse avec la patte : le pas y gagne un quart.
        let root = trunk * (hip + Vec3::Z * (f.feet[k].z * 0.25).clamp(-0.1, 0.1));
        let (a, b) = (hip.distance(knee), knee.distance(foot));
        let way = foot + f.feet[k] - root;
        let far = way.length().clamp((a - b).abs() + 0.002, (a + b) * 0.999);
        let way = way.normalize_or(Vec3::NEG_Y);
        let end = root + way * far;
        // Le genou plie du même côté qu'au repos.
        let rest = (foot - hip).normalize_or(Vec3::NEG_Y);
        let fold = trunk.rotation * (knee - hip).reject_from(rest);
        let fold = fold.reject_from(way).normalize_or(Vec3::Z);
        let along = (a * a - b * b + far * far) / (2.0 * far);
        let middle = root + way * along + fold * (a * a - along * along).max(0.0).sqrt();
        let yaw = f.tilt.y;
        [
            bone(trunk.rotation, (hip, knee), (root, middle)),
            bone(trunk.rotation, (knee, foot), (middle, end)),
            hinge(foot, end, ry(yaw) * rx(f.toes[k])),
        ]
    });

    let place = |p: &Part| match *p {
        Part::Trunk => trunk * Transform::from_translation(s.trunk).with_scale(plump) * Transform::from_translation(-s.trunk),
        Part::Neck(k) => neck[k],
        Part::Collar => neck[0],
        // La cloche pend, quoi que fasse le cou.
        Part::Bell => hinge(s.bell, neck[0] * s.bell, rx(f.bell.y) * rz(f.bell.x)),
        Part::Head => head,
        Part::Jaw => head * swing(s.jaw, ry(f.jaw.y) * rx(f.jaw.x)),
        Part::Ear(k) => {
            // Couchée vers l'arrière : une oreille dressée bascule, une oreille de côté pivote.
            let back = if s.pricked { rx(-f.ears[k].y) } else { ry(side(k) * f.ears[k].y) };
            head * swing(s.ears[k], back * rz(side(k) * f.ears[k].x))
        }
        Part::Lid(k) => head * swing(s.lids[k].0, Quat::from_axis_angle(s.lids[k].1.normalize_or(Vec3::X), 1.7 * f.lid.clamp(0.0, 1.0))),
        Part::Tail(k) => tail[k],
        Part::Wing(k) => wings[k][0],
        Part::Tip(k) => wings[k][1],
        Part::Leg(k, b) => legs[k][b],
    };
    (s.parts.iter().map(place).collect(), head)
}

/// Une allure : ce que le corps parcourt en un tour de pattes, la part du tour que chaque pied passe à terre, et le reste.
#[derive(Clone, Copy)]
pub struct Gait {
    pub long: f32,
    pub down: f32,
    /// La vitesse ressentie : une poule court là où une vache se promène.
    pub brisk: f32,
    /// 0 à l'arrêt, 1 en route.
    pub go: f32,
}

impl Gait {
    pub fn new(pace: f32, stilt: f32) -> Self {
        let brisk = pace / (9.8 * stilt).sqrt();
        // Au-delà de sept tours par seconde, l'œil ne suit plus : la foulée s'allonge.
        let long = (stilt * (0.9 + 1.15 * brisk)).max(pace / 7.0);
        Self { long, down: (0.8 * stilt / long).min(0.62), brisk, go: smooth(0.02, 0.14, brisk) }
    }
    /// Le pied à cet instant du tour : 0 il se pose, `down` il quitte le sol. À terre, il recule d'autant que le corps avance.
    pub fn step(&self, at: f32, lift: f32) -> (Vec3, f32) {
        let at = at.rem_euclid(1.0);
        let stay = self.long * self.down;
        if at < self.down {
            return (Vec3::Z * (stay * 0.5 - self.long * at) * self.go, 0.45 * smooth(0.6, 1.0, at / self.down) * self.go);
        }
        let u = (at - self.down) / (1.0 - self.down);
        let z = stay * (smooth(0.0, 1.0, u) - 0.5);
        (vec3(0.0, lift * (PI * u.powf(0.8)).sin(), z) * self.go, mix(1.1, -0.12, smooth(0.0, 0.85, u)) * self.go)
    }
}

/// Un battement d'ailes : `k` va de 0 à 1 par battement. Le bout traîne : il retombe quand l'aile monte, et se relève quand elle descend.
pub fn beat(open: f32, wide: f32, k: f32) -> Vec3 {
    let a = k * PI * 2.0;
    vec3(open, wide * a.sin(), -0.75 * wide * (a + FRAC_PI_2 * 0.8).sin())
}

#[cfg(test)]
pub fn every_skeleton() -> &'static [Skeleton] {
    &ALL
}
