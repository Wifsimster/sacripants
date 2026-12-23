//! Les chats du village. Un chat ne fait que ce qu'il a décidé, et il a toujours une raison.
//!
//! L'hôte décide où il va et de quelle humeur il est ; chacun chez soi le dessine en train de le faire.

use std::f32::consts::{PI, TAU};

use world::glam::{Quat, Vec2, Vec3, vec2, vec3};
use world::island::DEEP;
use world::phys::GRAVITY;
use world::rapier::prelude::QueryFilter;
use world::track::WIDTH;
use world::turn;

use crate::play::{Game, flat};
use crate::*;

numbered! {
    /// Ce qu'un chat est en train de faire. Voyage à la place de l'attitude, dans sa `Pose`.
    #[derive(Default)]
    pub enum Mood {
        /// Debout, ou en route.
        #[default]
        Up,
        Sit,
        Groom,
        Stretch,
        Nap,
        Knead,
        /// Se frotte aux jambes de quelqu'un.
        Rub,
        Purr,
        /// Dressé sur ses pattes arrière, à réclamer.
        Beg,
        Eat,
        /// Après une luciole.
        Hunt,
        /// Tassé, prêt à bondir.
        Crouch,
        /// En l'air.
        Leap,
        /// Tend la patte vers quelque chose.
        Paw,
        /// Le gros dos.
        Hiss,
        /// S'efface, sourire compris. Le sourire en dernier.
        Grin,
    }
}

/// Un chat noir est passé, et repasse. En deçà de `CUT`, les autres le verraient glisser à reculons au lieu de disparaître :
/// voir `Track::at` dans `party.rs`.
const AGAIN: f32 = 6.0;
const CUT: f32 = 5.3;
/// Marcher, trotter, filer.
const WALK: f32 = 1.3;
const TROT: f32 = 2.7;
const RUN: f32 = 5.2;
/// D'où il sent un poisson, tenu ou posé.
const SCENT: f32 = 11.0;
/// Le plus haut qu'il saute, et le moins qui vaille la peine de monter.
const HOP: (f32, f32) = (0.4, 2.4);
/// Combien de temps il oublie un poisson, une balle ou des jambes qu'il n'a pas pu atteindre.
const SHRUG: f32 = 12.0;
/// Au bout de combien de secondes dans l'eau il vise sa maison, puis s'y retrouve, seul ou devant témoins.
const SOAKED: (f32, f32, f32) = (20.0, 45.0, 90.0);
/// Autant de chats sur une île, au plus. Il y en a trois.
pub(crate) const MOST: usize = 8;
/// Avant de lasser un chat : caresses rapprochées.
const ENOUGH: u8 = 4;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Plan {
    /// Ne rien faire, et le faire bien.
    #[default]
    Rest,
    Walk {
        to: Vec2,
        speed: f32,
    },
    /// Va en `from`, se tasse, bondit en `top`. Et une fois là-haut, pousse peut-être quelque chose.
    Leap {
        from: Vec2,
        top: Vec3,
        ready: Option<f32>,
        toy: Option<BodyId>,
    },
    Flee {
        from: Vec2,
        to: Vec2,
    },
    /// Hors de l'eau, et vite.
    Swim,
    Beg(PlayerId),
    Dine(BodyId),
    Rub(PlayerId),
    Chase(BodyId),
    Hunt,
    /// Une petite patte, puis une autre.
    Nudge(BodyId),
    /// Passe deux fois, exactement pareil.
    Twice {
        from: Vec3,
        to: Vec2,
        lap: u8,
    },
    Fade {
        by: PlayerId,
        said: bool,
    },
}

impl Plan {
    /// Ce qu'il fait pour quelqu'un, ou pour quelque chose qui bouge.
    fn eager(self) -> bool {
        matches!(self, Plan::Beg(_) | Plan::Dine(_) | Plan::Chase(_) | Plan::Rub(_))
    }
}

/// Ce qu'un chat a en tête.
#[derive(Default)]
pub struct Cat {
    pub(crate) mood: Mood,
    /// Depuis quand il a cette humeur, ou qu'il a tourné la tête : de quoi le dire à tout le monde.
    fresh: f32,
    plan: Plan,
    since: f32,
    until: f32,
    /// Qui l'a nourri ou caressé, et jusqu'à quand il s'en souvient.
    friend: Option<(PlayerId, f32)>,
    /// Caresses rapprochées, et la dernière.
    strokes: (u8, f32),
    sulk: f32,
    sated: f32,
    /// Avant de recommencer : à dormir, à se frotter, à jouer, à pousser, à passer deux fois, à miauler.
    nap: f32,
    rub: f32,
    play: f32,
    nudge: f32,
    twice: f32,
    mewed: f32,
    /// La dernière fois qu'il était à portée du poisson qu'il réclame, ou que ce poisson s'en allait.
    near: f32,
    /// Là où il s'est perché.
    perch: Option<Vec3>,
    /// En l'air depuis tant de secondes, dont tant de pas presque sans bouger ; l'élan de son bond, et ce qu'il vise.
    air: f32,
    still: u8,
    push: Vec2,
    aim: Option<Vec3>,
    thrown: bool,
    /// Le dernier endroit sec, et depuis quand il est à l'eau.
    dry: Vec2,
    wet: Option<f32>,
    /// Bloqué depuis, le détour qu'il fait, combien de fois de suite il a renoncé, et où cela a commencé.
    stuck: f32,
    hopped: bool,
    detour: Option<(Vec2, f32)>,
    lost: u8,
    snag: Vec2,
    /// Le point que vise sa chasse.
    from: Vec2,
    /// Son allure, sans ce que le sol en retient.
    gait: Vec2,
}

impl Cat {
    fn feel(&mut self, mood: Mood, now: f32) {
        if self.mood != mood {
            (self.mood, self.fresh) = (mood, now);
        }
    }
    /// Son humeur vient de changer : cela mérite d'être dit, même s'il ne bouge pas.
    pub(crate) fn news(&self, now: f32) -> bool {
        now - self.fresh < 0.5
    }
    fn go(&mut self, plan: Plan, now: f32, seconds: f32) {
        // Renoncer à un poisson, ce n'est pas être perdu.
        if self.plan.eager() && !plan.eager() {
            self.lost = 0;
        }
        (self.plan, self.since, self.until, self.stuck, self.detour) = (plan, now, now + seconds, 0.0, None);
    }
    fn rest(&mut self, mood: Mood, now: f32, seconds: f32) {
        self.go(Plan::Rest, now, seconds);
        self.feel(mood, now);
    }
    /// On vient de le lâcher, ou de le lancer.
    pub(crate) fn let_go(&mut self, now: f32, thrown: bool) {
        self.go(Plan::Rest, now, 0.8);
        (self.perch, self.push, self.gait, self.thrown, self.lost) = (None, Vec2::ZERO, Vec2::ZERO, thrown, 0);
        (self.aim, self.wet) = (None, None);
        self.feel(Mood::Leap, now);
    }
    /// Pas moyen de passer.
    fn balk(&mut self, here: Vec2) {
        if self.lost == 0 {
            self.snag = here;
        }
        self.lost = self.lost.saturating_add(1);
    }
    /// Il laisse tomber, et regarde ailleurs comme si de rien n'était. Il y repensera, mais pas tout de suite.
    fn shrug(&mut self, now: f32, seconds: f32) {
        let later = now + SHRUG;
        match self.plan {
            Plan::Beg(_) | Plan::Dine(_) => self.sated = self.sated.max(later),
            Plan::Chase(_) => self.play = self.play.max(later),
            Plan::Rub(_) => self.rub = self.rub.max(later),
            _ => {}
        }
        self.rest(Mood::Sit, now, seconds);
    }
    fn liked(&self, now: f32) -> Option<PlayerId> {
        self.friend.filter(|f| now < f.1).map(|f| f.0)
    }
}

type Crowd = [(PlayerId, Vec3, Vec3)];

/// Un poisson, un vrai : pas une botte.
fn fishy(p: &props::Prop) -> bool {
    p.item == Item::Fish && p.edible()
}

fn round(a: f32) -> Vec2 {
    vec2(a.sin(), a.cos())
}

impl Game {
    fn cat(&mut self, k: usize) -> &mut Cat {
        &mut self.props[k].brain.cat
    }
    /// La nuit tombe, ou n'est pas finie.
    fn dusk(&self) -> bool {
        !(0.08..0.6).contains(&self.phase)
    }

    /// Un pas dans la vie d'un chat.
    pub(crate) fn prowl(&mut self, k: usize, crowd: &Crowd) {
        let now = self.now;
        let p = &self.props[k];
        let (at, foot, body) = (p.at, p.foot(), p.body);
        let v = self.scene.world.bodies[body].linvel();
        let wet = at.y > DEEP && self.island.water(at.x, at.z).is_some_and(|w| at.y - foot < w - 0.06);
        let filter = QueryFilter::default().exclude_rigid_body(body);
        let mut grounded = wet || self.scene.ray_with(at, Vec3::NEG_Y, foot + 0.16, filter).is_some();
        let c = self.cat(k);
        if !grounded {
            c.air += STEP;
            // En équilibre sur une arête : rien sous son nombril, et pourtant il ne tombe pas. Au sommet d'un lancer aussi il
            // ne bouge presque plus, mais jamais si longtemps.
            c.still = if v.length() < 0.35 { c.still.saturating_add(1) } else { 0 };
            grounded = c.still > 6 && c.air > 0.3;
        }
        if !grounded {
            if c.air > 0.1 {
                c.feel(Mood::Leap, now);
            }
            let push = c.push;
            if push != Vec2::ZERO && c.air < 1.6 {
                self.scene.world.bodies[body].set_linvel(vec3(push.x, v.y, push.y), true);
            }
            return;
        }
        if v.y > 2.0 && c.push != Vec2::ZERO {
            // Il vient de s'élancer : ses pattes n'ont pas encore quitté le sol.
            return;
        }
        if c.air > 0.1 || c.mood == Mood::Leap {
            self.touch_down(k, at - Vec3::Y * foot, wet);
        }
        let c = self.cat(k);
        c.air = 0.0;
        if wet {
            c.wet = c.wet.or(Some(now));
        } else if c.plan != Plan::Swim {
            // Sorti pour de bon, pas seulement soulevé par une vague.
            c.wet = None;
        }
        if c.lost > 0 && c.snag.distance(flat(at)) > 1.0 {
            // Il avance : il n'est plus coincé.
            c.lost = 0;
        }
        if !wet && self.tick % 8 == 0 && self.island.water(at.x, at.z).is_none() {
            self.cat(k).dry = flat(at);
        }
        // Encore emporté par un lancer ou un coup de poing.
        if flat(v).length() > 6.5 {
            return;
        }
        if (self.tick as usize + k) % 5 == 0 {
            self.watch(k, crowd, wet);
        }
        self.pursue(k, crowd);
    }

    /// Sur ses pattes. Toujours.
    fn touch_down(&mut self, k: usize, feet: Vec3, wet: bool) {
        let now = self.now;
        let high = feet.y - self.island.ground(feet.x, feet.z) > HOP.0;
        let c = self.cat(k);
        let thrown = std::mem::take(&mut c.thrown);
        match c.aim.take() {
            // Arrivé où il voulait : il sait donc encore où il va.
            Some(top) if top.distance(feet) < 0.7 => c.lost = 0,
            // Un bond au hasard ne prouve rien.
            _ => c.snag = flat(feet),
        }
        c.still = 0;
        (c.push, c.gait, c.perch) = (Vec2::ZERO, c.gait * 0.4, (high && !wet).then_some(feet));
        c.feel(Mood::Up, now);
        if thrown && !wet {
            // « Je l'ai fait exprès. »
            c.sulk = now + 5.0;
            c.rest(Mood::Groom, now, 3.5);
            self.mew(k);
        }
    }

    /// Il miaule, mais pas sans arrêt.
    fn mew(&mut self, k: usize) {
        let now = self.now;
        let (at, item) = (self.props[k].at, self.props[k].item);
        let c = self.cat(k);
        if now > c.mewed {
            c.mewed = now + 2.5;
            self.tell(To::All, Event::Honk { at: at.to_array(), item });
        }
    }

    // ------------------------------------------------------------ ce qu'il voit

    /// Ce qui se passe autour de lui, et qui vaut mieux que ce qu'il faisait.
    fn watch(&mut self, k: usize, crowd: &Crowd, wet: bool) {
        let now = self.now;
        let at = self.props[k].at;
        let c = &self.props[k].brain.cat;
        let (plan, perched) = (c.plan, c.perch.is_some());
        if wet {
            if plan != Plan::Swim {
                self.cat(k).go(Plan::Swim, now, 25.0);
                self.mew(k);
            }
            return;
        }
        if matches!(plan, Plan::Flee { .. } | Plan::Fade { .. } | Plan::Twice { .. } | Plan::Leap { ready: Some(_), .. }) {
            return;
        }
        // Des bolides en piste : il n'a rien à y faire, il file du côté le plus proche.
        if self.hot && self.island.track.on(at) {
            let track = &self.island.track;
            let (s, side) = track.find(flat(at));
            let to = flat(track.beside(s, (WIDTH / 2.0 + 2.0).copysign(side)).at);
            return self.cat(k).go(Plan::Flee { from: flat(at) * 2.0 - to, to }, now, 2.4);
        }
        // Ce qui roule trop vite, et l'oie, qui garde son lac.
        if let Some(from) = self.menace(at, crowd).filter(|_| !perched) {
            return self.flee(k, from);
        }
        let c = &self.props[k].brain.cat;
        let (hungry, sulks, friend) = (now > c.sated && now > c.sulk, now < c.sulk, c.liked(now));
        let (rub, play) = (now > c.rub, now > c.play);
        // Un poisson, posé ou tenu.
        if hungry && !matches!(plan, Plan::Dine(_)) {
            let well = self.island.spot("fontaine").at;
            let mut meals: Vec<_> = self
                .props
                .iter()
                .filter(|p| {
                    fishy(p)
                        && p.there()
                        && p.holder.is_none()
                        && !p.pinned
                        && (p.last.is_some() || p.fleeting)
                        && p.flying.is_none()
                        && p.at.distance(at) < SCENT * 0.8
                        && (p.at.y - at.y).abs() < 1.6
                        && p.at.distance(well) > 4.0
                        && self.island.water(p.at.x, p.at.z).is_none_or(|w| p.at.y > w + 0.1)
                })
                .collect();
            meals.sort_by(|a, b| a.at.distance_squared(at).total_cmp(&b.at.distance_squared(at)));
            // Derrière un mur, un poisson n'est qu'une odeur.
            let feet = at - Vec3::Y * self.props[k].foot();
            let level = |p: &&&props::Prop| self.path(feet, flat(p.at)).is_some_and(|y| (p.at.y - p.foot() - y).abs() < 0.5);
            if let Some(id) = meals.iter().take(3).find(level).map(|p| p.id) {
                return self.cat(k).go(Plan::Dine(id), now, 14.0);
            }
            let bearer = self.bearer(at, crowd);
            if let Some(who) = bearer
                && !matches!(plan, Plan::Beg(_))
            {
                self.mew(k);
                return self.cat(k).go(Plan::Beg(who), now, 40.0);
            }
        }
        if matches!(plan, Plan::Dine(_) | Plan::Beg(_) | Plan::Chase(_) | Plan::Rub(_) | Plan::Nudge(_)) || sulks || perched {
            return;
        }
        // Des taches de lumière qui courent partout : aucun chat n'y résiste.
        if self.dazzle(at).is_some() && plan != Plan::Hunt {
            let c = self.cat(k);
            c.from = flat(at);
            return c.go(Plan::Hunt, now, 9.0);
        }
        // Le ballon qui roule.
        if play {
            let ball = self.props.iter().find(|p| {
                p.item == Item::Ball && p.there() && p.at.distance(at) < 8.0 && self.scene.world.bodies[p.body].linvel().length() > 1.2
            });
            if let Some(id) = ball.map(|p| p.id) {
                return self.cat(k).go(Plan::Chase(id), now, 9.0);
            }
        }
        // Une paire de jambes amie, et qui ne bouge pas.
        if let Some(f) = friend.filter(|_| rub)
            && crowd.iter().any(|c| c.0 == f && c.1.distance(at) < 9.0 && (c.1.y - at.y).abs() < 1.2 && c.2.length() < 0.6)
        {
            self.cat(k).go(Plan::Rub(f), now, 9.0);
        }
    }

    /// Ce qu'il vaut mieux éviter, et de quel côté cela arrive : un engin lancé, ou l'oie, qui garde son lac.
    fn menace(&self, at: Vec3, crowd: &Crowd) -> Option<Vec2> {
        let rides = |id: PlayerId| self.driven(id).is_some() || self.player(id).is_some_and(|p| p.info.seat == Some(Seat::Sled));
        let players = crowd.iter().filter(|c| rides(c.0)).map(|c| (c.1, c.2));
        let wild = players.chain(self.racers()).find_map(|(q, vel)| {
            let (speed, gap) = (flat(vel).length(), flat(at - q));
            if speed < 5.0 || (q.y - at.y).abs() > 2.5 {
                return None;
            }
            let dir = flat(vel) / speed;
            let ahead = gap.dot(dir);
            let side = gap - dir * ahead;
            // Une seconde d'avance, et de côté : devant un bolide, courir tout droit ne sert à rien.
            let soon = (0.0..speed.max(5.0)).contains(&ahead) && side.length() < 3.0;
            soon.then(|| flat(at) - side.normalize_or(dir.perp()))
        });
        let goose = || self.props.iter().find(|p| p.item == Item::Goose && p.there() && p.at.distance(at) < 4.0);
        wild.or_else(|| goose().map(|g| flat(g.at)))
    }

    /// Le plus proche qui tient un poisson.
    fn bearer(&self, at: Vec3, crowd: &Crowd) -> Option<PlayerId> {
        let holds = |id: PlayerId| self.player(id).and_then(|p| p.info.hold).and_then(|h| self.prop(h)).is_some_and(fishy);
        crowd
            .iter()
            .filter(|c| c.1.distance(at) < SCENT && holds(c.0))
            .min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at)))
            .map(|c| c.0)
    }

    // ------------------------------------------------------------ où il peut aller

    /// Le sol sous ce point, s'il est sec et pas trop bas.
    fn footing(&self, p: Vec2, y: f32, drop: f32) -> Option<f32> {
        let up = 0.8;
        let h = self.scene.ray_with(vec3(p.x, y + up, p.y), Vec3::NEG_Y, up + drop, QueryFilter::only_fixed())?;
        let floor = y + up - h.far;
        // Quand les bolides tournent, la piste ne vaut pas mieux que de l'eau.
        let dry = self.island.water(p.x, p.y).is_none_or(|w| floor > w + 0.05) && !(self.hot && self.island.track.on(vec3(p.x, 0.0, p.y)));
        (h.far > 0.02 && dry).then_some(floor)
    }
    /// Peut-il y aller tout droit, à pied, sans se mouiller ?
    fn way(&self, feet: Vec3, to: Vec2) -> bool {
        self.path(feet, to).is_some()
    }
    /// De même, et à quelle hauteur il arrive.
    fn path(&self, feet: Vec3, to: Vec2) -> Option<f32> {
        let gap = to - flat(feet);
        let n = (gap.length() / 0.7).ceil().max(1.0) as usize;
        let mut y = feet.y;
        let mut last = feet + Vec3::Y * 0.42;
        for i in 1..=n {
            let p = flat(feet) + gap * (i as f32 / n as f32);
            y = self.footing(p, y, 2.0).filter(|f| (f - y).abs() < 0.62)?;
            let next = vec3(p.x, y + 0.42, p.y);
            let d = next - last;
            if self.scene.sweep(last, d.normalize_or(Vec3::Z), 0.16, d.length()) < d.length() * 0.98 {
                return None;
            }
            last = next;
        }
        Some(y)
    }
    /// L'élan qu'il faut pour bondir de là à là, si rien n'est sur le chemin.
    fn arc(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let high = to.y - from.y;
        let rise = high.max(0.0) + 0.34;
        let up = (2.0 * GRAVITY * rise).sqrt();
        let time = up / GRAVITY + (2.0 * (rise - high) / GRAVITY).sqrt();
        let v = flat(to - from) / time;
        let start = from + Vec3::Y * 0.27;
        let mut last = start;
        for i in 1..=6 {
            let t = time * i as f32 / 6.0;
            let p = start + vec3(v.x * t, up * t - 0.5 * GRAVITY * t * t, v.y * t);
            let d = p - last;
            if self.scene.sweep(last, d.normalize_or(Vec3::Y), 0.19, d.length()) < d.length() * 0.97 {
                return None;
            }
            last = p;
        }
        Some(vec3(v.x, up, v.y))
    }
    /// Assez large et assez plat pour s'y asseoir.
    fn ledge(&self, top: Vec3) -> bool {
        (0..5).all(|i| {
            let p = flat(top) + if i == 4 { Vec2::ZERO } else { round(i as f32 * PI / 2.0) * 0.17 };
            let hit = self.scene.ray_with(vec3(p.x, top.y + 0.3, p.y), Vec3::NEG_Y, 0.5, QueryFilter::only_fixed());
            hit.is_some_and(|h| (h.far - 0.3).abs() < 0.08 && h.normal.y > 0.9)
        }) && self.scene.sweep(top + Vec3::Y * 0.3, Vec3::Y, 0.2, 0.35) > 0.3
    }
    /// D'où bondir pour arriver là-haut.
    fn runway(&self, feet: Vec3, top: Vec3) -> Option<Vec2> {
        let fits = |spot: Vec2| {
            let y = self.footing(spot, feet.y, 2.0)?;
            let high = top.y - y;
            let from = vec3(spot.x, y, spot.y);
            ((HOP.0 - 0.1..HOP.1).contains(&high) && self.arc(from, top).is_some()).then_some(spot)
        };
        let gap = flat(feet - top);
        if gap.length() < 2.4
            && let Some(here) = fits(flat(feet))
        {
            return Some(here);
        }
        let toward = gap.x.atan2(gap.y);
        [0.0, 0.7, -0.7, 1.5, -1.5]
            .into_iter()
            .flat_map(|a| [1.0, 1.6].map(|d| flat(top) + round(toward + a) * d))
            .find(|spot| fits(*spot).is_some() && self.way(feet, *spot))
    }
    /// Un endroit où se percher, pas trop loin.
    fn nook(&mut self, feet: Vec3) -> Option<(Vec2, Vec3)> {
        // Sur quelque chose que l'on voit d'ici : un banc, un étal, une caisse, un bord de toit.
        let island = self.island.clone();
        let near = |t: &&world::island::Thing| t.solid != world::island::Solid::None && flat(t.at).distance(flat(feet)) < 9.0;
        let things: Vec<_> = island.things.iter().filter(near).collect();
        for _ in 0..if things.is_empty() { 0 } else { 12 } {
            let t = things[self.whim.index(things.len())];
            let m = world::models::models().get(&t.model);
            let spot = vec3(self.whim.range(m.lo.x, m.hi.x), 0.0, self.whim.range(m.lo.z, m.hi.z)) * t.scale * 0.92;
            let (p, up) = (flat(t.at + Quat::from_rotation_y(t.yaw) * spot), self.whim.range(0.9, 2.7));
            let Some(h) = self.scene.ray_with(vec3(p.x, feet.y + up, p.y), Vec3::NEG_Y, up, QueryFilter::only_fixed()) else { continue };
            let top = vec3(p.x, feet.y + up - h.far, p.y);
            let over = top.y - self.island.ground(p.x, p.y);
            if h.far < 0.05 || top.y - feet.y < HOP.0 || !(HOP.0..7.0).contains(&over) || !self.ledge(top) {
                continue;
            }
            if let Some(from) = self.runway(feet, top) {
                return Some((from, top));
            }
        }
        None
    }
    /// Par où redescendre d'un bond.
    fn descent(&mut self, feet: Vec3, toward: Vec2) -> Option<Vec3> {
        let gap = toward - flat(feet);
        let a = gap.x.atan2(gap.y);
        for i in 0..12 {
            let turn = (i as f32 * 0.5).ceil() * if i % 2 == 0 { 0.55 } else { -0.55 };
            for d in [1.3, 2.1, 0.8] {
                let p = flat(feet) + round(a + turn) * d;
                let Some(y) = self.footing(p, feet.y, 9.0).filter(|y| feet.y - y > 0.3) else { continue };
                let to = vec3(p.x, y, p.y);
                if self.arc(feet, to).is_some() {
                    return Some(to);
                }
            }
        }
        None
    }

    // ------------------------------------------------------------ ce qu'il fait

    /// Il file, à l'opposé de ce point.
    pub(crate) fn flee(&mut self, k: usize, from: Vec2) {
        let now = self.now;
        let p = &self.props[k];
        let feet = p.at - Vec3::Y * p.foot();
        let away = (flat(feet) - from).normalize_or(Vec2::Y);
        let a = away.x.atan2(away.y);
        let to = [6.0, 3.0]
            .into_iter()
            .flat_map(|d| [0.0, 0.6, -0.6, 1.2, -1.2, 1.9, -1.9].map(|b| flat(feet) + round(a + b) * d))
            .find(|to| self.way(feet, *to))
            .unwrap_or(flat(feet) + away * 1.5);
        let c = self.cat(k);
        c.perch = None;
        c.go(Plan::Flee { from, to }, now, 2.4);
    }

    /// Un grand bruit, ou un coup : tous ceux qui l'entendent détalent.
    pub(crate) fn spook(&mut self, at: Vec3, far: f32) {
        for k in 0..self.props.len() {
            let p = &self.props[k];
            if p.item.cat() && p.there() && p.holder.is_none() && p.at.distance(at) < far && !matches!(p.brain.cat.plan, Plan::Fade { .. })
            {
                self.flee(k, flat(at));
            }
        }
    }

    /// On ne roule pas sur un chat : au dernier moment, un grand bond de côté, et un regard noir pour qui conduit.
    pub(crate) fn dodge(&mut self, k: usize, nose: Vec2, dir: Vec2) {
        let now = self.now;
        if self.cat(k).mood == Mood::Leap {
            return;
        }
        let (at, body) = (self.props[k].at, self.props[k].body);
        let gap = flat(at) - nose;
        let out = (gap - dir * gap.dot(dir)).normalize_or(dir.perp()) * 3.4;
        self.scene.world.bodies[body].set_linvel(vec3(out.x, 8.0, out.y), true);
        let c = self.cat(k);
        c.go(Plan::Flee { from: nose, to: flat(at) + out }, now, 2.4);
        (c.push, c.perch, c.sulk) = (out, None, now + 5.0);
        c.feel(Mood::Leap, now);
        self.mew(k);
    }

    /// La flûte du berger : toutes les bêtes suivent. Lui a très bien entendu.
    pub(crate) fn snub(&mut self, at: Vec3) {
        let now = self.now;
        for k in 0..self.props.len() {
            let p = &self.props[k];
            let c = &p.brain.cat;
            let idle = matches!(c.plan, Plan::Rest | Plan::Walk { .. } | Plan::Rub(_) | Plan::Hunt) && c.air == 0.0;
            if !p.item.cat() || !p.there() || p.holder.is_some() || p.at.distance(at) > 22.0 || !idle {
                continue;
            }
            let (id, fresh) = (p.id, now > c.mewed);
            self.cat(k).rest(Mood::Groom, now, 5.0);
            if fresh {
                self.mew(k);
                self.say(id, "Non.");
            }
        }
    }

    /// Une caresse. Il aime beaucoup, puis d'un coup il n'aime plus.
    pub(crate) fn stroke(&mut self, by: PlayerId, body: BodyId) {
        let (now, dusk) = (self.now, self.dusk());
        let Some(k) = self.props.iter().position(|p| p.id == body && p.there()) else { return };
        let (at, item) = (self.props[k].at, self.props[k].item);
        let c = self.cat(k);
        if matches!(c.plan, Plan::Fade { .. }) {
            return;
        }
        if now < c.sulk {
            return c.rest(Mood::Hiss, now, 1.1);
        }
        let n = if now - c.strokes.1 < 7.0 { c.strokes.0 + 1 } else { 1 };
        c.strokes = (n, now);
        if n >= ENOUGH {
            // Assez.
            (c.strokes.0, c.sulk, c.friend) = (0, now + 14.0, None);
            c.feel(Mood::Hiss, now);
            let from = self.player(by).map_or(flat(at), |p| flat(p.at));
            self.stun(by, 0.45);
            self.tell(To::One(by), Event::Notice(format!("{} vous mordille. Message reçu : assez de caresses.", item.name())));
            self.flee(k, from);
            return;
        }
        // Il ronronne d'abord ; les jambes, ce sera pour après.
        (c.friend, c.rub) = (Some((by, now + 150.0)), c.rub.max(now + 3.5));
        if item == Item::BlackCat && n >= 2 && dusk {
            c.go(Plan::Fade { by, said: false }, now, 6.5);
            return c.feel(Mood::Grin, now);
        }
        c.rest(Mood::Purr, now, 3.0);
    }

    /// Le plan en cours, un pas plus loin.
    fn pursue(&mut self, k: usize, crowd: &Crowd) {
        let now = self.now;
        let p = &self.props[k];
        let (at, feet, id) = (p.at, p.at - Vec3::Y * p.foot(), p.id);
        let here = flat(at);
        let (plan, since, over, perched) = (p.brain.cat.plan, p.brain.cat.since, now >= p.brain.cat.until, p.brain.cat.perch.is_some());
        let to = |goal: Vec2, speed: f32| (goal - here).normalize_or_zero() * speed;
        match plan {
            Plan::Rest => {
                let face = matches!(self.cat(k).mood, Mood::Purr | Mood::Hiss | Mood::Sit).then(|| self.closest(at, crowd, 5.0)).flatten();
                if over {
                    return self.fancy(k, crowd);
                }
                self.stride(k, Vec2::ZERO, face, None);
            }
            Plan::Walk { to: goal, speed } => {
                if over || goal.distance(here) < 0.35 {
                    let pause = self.whim.range(1.5, 4.0);
                    return self.cat(k).rest(Mood::Up, now, pause);
                }
                self.stride(k, to(goal, speed), None, Some(Mood::Up));
            }
            Plan::Leap { from, top, ready, toy } => {
                let Some(when) = ready else {
                    if over {
                        return self.cat(k).rest(Mood::Sit, now, 2.0);
                    }
                    if from.distance(here) < 0.28 {
                        self.cat(k).go(Plan::Leap { from, top, ready: Some(now + 0.55), toy }, now, 9.0);
                        return;
                    }
                    return self.stride(k, to(from, WALK), None, Some(Mood::Up));
                };
                if now < when {
                    return self.stride(k, Vec2::ZERO, Some(flat(top)), Some(Mood::Crouch));
                }
                let Some(v) = self.arc(feet, top) else { return self.cat(k).rest(Mood::Sit, now, 2.0) };
                let body = self.props[k].body;
                self.scene.world.bodies[body].set_linvel(v, true);
                let c = self.cat(k);
                (c.push, c.aim, c.perch) = (flat(v), Some(top), None);
                c.feel(Mood::Leap, now);
                match toy {
                    Some(t) => c.go(Plan::Nudge(t), now + 0.7, 3.4),
                    None => c.go(Plan::Rest, now, 1.6),
                }
            }
            Plan::Flee { from, to: goal } => {
                if over || goal.distance(here) < 0.5 {
                    // De loin, et de dos, on est beaucoup plus courageux.
                    let c = self.cat(k);
                    c.rest(Mood::Hiss, now, 1.3);
                    let away = from - here;
                    self.props[k].brain.yaw = away.x.atan2(away.y);
                    return;
                }
                self.stride(k, to(goal, RUN), None, Some(Mood::Up));
            }
            Plan::Swim => {
                let wet = self.island.water(at.x, at.z).is_some_and(|w| feet.y < w);
                let c = self.cat(k);
                if !wet {
                    // Trempé, vexé : tout est à refaire.
                    c.sulk = now + 6.0;
                    return c.rest(Mood::Groom, now, 6.0);
                }
                let (dry, long) = (c.dry, now - c.wet.unwrap_or(now));
                let alone = !crowd.iter().any(|c| c.1.distance(at) < 12.0);
                if long > if alone { SOAKED.1 } else { SOAKED.2 } {
                    // Contre un quai, on ne sort pas. Il a son chemin à lui, et n'en dira rien.
                    return self.send_home(k);
                }
                let goal = if long > SOAKED.0 || dry.distance(here) < 0.6 { flat(self.props[k].home) } else { dry };
                self.stride(k, to(goal, TROT), None, Some(Mood::Up));
            }
            Plan::Beg(who) => {
                let prey = crowd.iter().find(|c| c.0 == who).filter(|_| self.bearer(at, crowd) == Some(who));
                let Some((_, q, v)) = prey.copied() else { return self.cat(k).rest(Mood::Sit, now, 3.0) };
                let gap = flat(q).distance(here);
                let c = self.cat(k);
                c.near = if gap < 1.5 || v.length() > 1.0 { now } else { c.near.max(since) };
                // Personne ne bouge, et il n'arrive pas : il y a un mur, ou de l'eau.
                if over || now - c.near > 8.0 {
                    return c.shrug(now, 3.0);
                }
                if gap > 1.35 {
                    let speed = if gap > 5.0 {
                        RUN
                    } else if gap > 2.6 {
                        TROT
                    } else {
                        WALK
                    };
                    return self.stride(k, to(flat(q), speed), None, Some(Mood::Up));
                }
                // Trois secondes debout à réclamer, trois secondes assis à attendre. Avec le regard.
                let up = (now - since) % 6.0 < 3.0;
                self.stride(k, Vec2::ZERO, Some(flat(q)), Some(if up { Mood::Beg } else { Mood::Sit }));
                if (now - since) % 6.0 < STEP {
                    self.mew(k);
                }
            }
            Plan::Dine(fish) => {
                let Some((meal, last)) = self.prop(fish).filter(|p| p.holder.is_none()).map(|p| (p.at, p.last)) else {
                    return self.cat(k).rest(Mood::Sit, now, 1.5);
                };
                let gap = flat(meal).distance(here);
                if self.cat(k).mood == Mood::Eat && gap < 1.0 {
                    if now - self.cat(k).fresh > 3.4 {
                        self.vanish(fish, 60.0);
                        let c = self.cat(k);
                        c.sated = now + 45.0;
                        if let Some((who, _)) = last {
                            c.friend = Some((who, now + 240.0));
                            c.rub = now + 4.0;
                        }
                        return c.rest(Mood::Groom, now, 4.0);
                    }
                    return self.stride(k, Vec2::ZERO, Some(flat(meal)), None);
                }
                if gap < 0.5 {
                    return self.stride(k, Vec2::ZERO, Some(flat(meal)), Some(Mood::Eat));
                }
                if over {
                    return self.cat(k).shrug(now, 2.0);
                }
                self.stride(k, to(flat(meal), if gap > 2.0 { TROT } else { WALK }), None, Some(Mood::Up));
            }
            Plan::Rub(who) => {
                let legs = crowd.iter().find(|c| c.0 == who).filter(|c| c.2.length() < 1.0).map(|c| flat(c.1));
                let Some(legs) = legs.filter(|_| !over) else {
                    let c = self.cat(k);
                    c.rub = now + 16.0;
                    return c.rest(Mood::Sit, now, 5.0);
                };
                let out = here - legs;
                if out.length() > 1.3 {
                    return self.stride(k, to(legs, if out.length() > 3.0 { TROT } else { WALK }), None, Some(Mood::Up));
                }
                // Il tourne autour, au plus près.
                let a = out.x.atan2(out.y) + 0.8;
                self.stride(k, to(legs + round(a) * 0.62, 0.9), None, Some(Mood::Rub));
            }
            Plan::Chase(ball) => {
                let Some(b) = self.prop(ball).filter(|b| !over && b.at.distance(at) < 14.0).map(|b| (b.at, b.body)) else {
                    self.cat(k).play = now + 20.0;
                    return self.cat(k).rest(Mood::Sit, now, 3.0);
                };
                let gap = flat(b.0) - here;
                if gap.length() < 0.95 {
                    if self.cat(k).mood != Mood::Paw {
                        let v = gap.normalize_or(Vec2::Y) * self.whim.range(2.4, 4.2);
                        self.scene.world.bodies[b.1].set_linvel(vec3(v.x, 1.6, v.y), true);
                    }
                    return self.stride(k, Vec2::ZERO, Some(flat(b.0)), Some(Mood::Paw));
                }
                self.stride(k, gap.normalize_or_zero() * if gap.length() > 1.8 { RUN } else { TROT }, None, Some(Mood::Up));
            }
            Plan::Hunt => {
                if over {
                    // Attrapée ? Il ne le dira pas.
                    self.cat(k).play = now + 25.0;
                    return self.cat(k).rest(Mood::Sit, now, 4.0);
                }
                let goal = self.cat(k).from;
                if goal.distance(here) < 0.4 || self.cat(k).stuck > 0.3 {
                    // Elle repart ailleurs. Une fois sur trois, il bondit dessus.
                    let hub = self.dazzle(at).unwrap_or(here);
                    let to = hub + round(self.whim.next() * TAU) * self.whim.range(1.0, if hub == here { 2.6 } else { 4.5 });
                    if self.way(feet, to) {
                        self.cat(k).from = to;
                        if self.whim.next() < 0.35 {
                            let (body, v) = (self.props[k].body, (to - here).normalize_or_zero() * 2.4);
                            self.scene.world.bodies[body].set_linvel(vec3(v.x, 5.2, v.y), true);
                            self.cat(k).push = v;
                            return;
                        }
                    }
                }
                let pounce = (now * 0.7 + id as f32).fract() > 0.45;
                self.stride(k, if pounce { to(goal, RUN * 0.75) } else { Vec2::ZERO }, Some(goal), Some(Mood::Hunt));
            }
            Plan::Nudge(toy) => self.tease(k, toy, crowd),
            Plan::Twice { from, to: goal, lap } => {
                if goal.distance(here) > 0.3 && !over {
                    return self.stride(k, to(goal, WALK * 1.15), None, Some(Mood::Up));
                }
                if lap == 1 && !over {
                    return self.stride(k, Vec2::ZERO, None, None);
                }
                if from.distance(at) < CUT {
                    // Dérangé en route : trop près, on le verrait revenir en glissant.
                    let c = self.cat(k);
                    c.twice = now + 30.0;
                    return c.rest(Mood::Sit, now, 3.0);
                }
                match lap {
                    0 => {
                        // Il s'arrête, secoue une patte, miaule. Puis…
                        self.cat(k).mewed = 0.0;
                        self.mew(k);
                        self.cat(k).go(Plan::Twice { from, to: here, lap: 1 }, now, 0.9);
                    }
                    1 => {
                        let p = &mut self.props[k];
                        (p.at, p.was) = (from, from);
                        let body = p.body;
                        self.scene.world.bodies[body].set_translation(from, true);
                        self.cat(k).go(Plan::Twice { from, to: here, lap: 2 }, now, 6.0);
                    }
                    _ => {
                        self.cat(k).mewed = 0.0;
                        self.mew(k);
                        let c = self.cat(k);
                        c.twice = now + 90.0;
                        c.rest(Mood::Sit, now, 4.0);
                        for who in crowd.iter().filter(|c| c.1.distance(at) < 11.0).map(|c| c.0) {
                            self.once(who, secret::TWICE);
                        }
                    }
                }
            }
            Plan::Fade { by, said } => {
                self.stride(k, Vec2::ZERO, self.closest(at, crowd, 6.0), Some(Mood::Grin));
                if !said && now - since >= 2.2 {
                    self.cat(k).plan = Plan::Fade { by, said: true };
                    self.say(id, "On est tous fous, ici. Moi, par exemple, je ne suis déjà plus là.");
                    self.once(by, secret::GRIN);
                }
                if over {
                    self.vanish(id, 18.0);
                    self.cat(k).rest(Mood::Up, now, 1.0);
                }
            }
        }
        // Tombé de son perchoir, ou parti se promener sur le toit.
        if perched && self.cat(k).perch.is_some_and(|top| feet.y < top.y - 0.3) {
            self.cat(k).perch = None;
        }
    }

    /// La boule à facettes, si elle brille près de lui.
    fn dazzle(&self, at: Vec3) -> Option<Vec2> {
        self.disco().filter(|d| d.0.distance(at) < 13.0).map(|d| flat(d.0))
    }

    /// Un texte à lire, la première fois seulement.
    fn once(&mut self, id: PlayerId, k: usize) {
        if self.player(id).is_some_and(|p| p.info.secrets & (1 << k) == 0) {
            self.read(id, k);
        }
    }

    fn closest(&self, at: Vec3, crowd: &Crowd, far: f32) -> Option<Vec2> {
        let near = crowd.iter().filter(|c| c.1.distance(at) < far);
        near.min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at))).map(|c| flat(c.1))
    }

    /// Au bord de l'étal, une patte sur la tomate, les yeux dans les vôtres.
    fn tease(&mut self, k: usize, toy: BodyId, crowd: &Crowd) {
        let now = self.now;
        let (at, c) = (self.props[k].at, &self.props[k].brain.cat);
        let (since, over, friend) = (c.since, now >= c.until, c.liked(now));
        let Some((toy_at, body)) =
            self.prop(toy).filter(|p| p.holder.is_none() && !p.pinned && p.at.distance(at) < 1.1).map(|p| (p.at, p.body))
        else {
            return self.cat(k).rest(Mood::Sit, now, 4.0);
        };
        if now < since || !over {
            return self.stride(k, Vec2::ZERO, Some(flat(toy_at)), Some(if now < since { Mood::Sit } else { Mood::Paw }));
        }
        let off = (flat(toy_at) - flat(at)).normalize_or(Vec2::Y) * 2.3;
        self.scene.world.bodies[body].set_linvel(vec3(off.x, 1.1, off.y), true);
        let c = self.cat(k);
        c.nudge = now + 40.0;
        c.rest(Mood::Sit, now, 5.0);
        // Ramasser ce qu'il a fait tomber n'est pas voler. Remis en place, cela le redevient.
        if let Some(p) = self.prop_mut(toy) {
            p.stolen = true;
        }
        // Il l'a fait pour quelqu'un, et devant quelqu'un.
        if let Some(who) = friend.filter(|f| crowd.iter().any(|c| c.0 == *f && c.1.distance(at) < 14.0)) {
            if let Some(p) = self.prop_mut(toy) {
                (p.last, p.flying) = (Some((who, now)), Some((who, now)));
            }
            self.crime(who, Prank::CatDidIt, at);
        }
    }

    /// Une petite chose posée au bord de quelque chose, à portée de patte ; et où se mettre pour la pousser.
    fn trinket(&self, feet: Vec3) -> Option<(BodyId, Vec2, Vec3)> {
        let light = |p: &&props::Prop| {
            p.there() && p.holder.is_none() && !p.pinned && !p.item.alive() && !p.heavy() && p.reach() < 0.45 && p.at.distance(feet) < 9.0
        };
        self.props.iter().filter(light).find_map(|p| {
            let base = p.at.y - p.foot();
            if base - self.island.ground(p.at.x, p.at.z) < 0.5 || self.scene.world.bodies[p.body].linvel().length() > 0.3 {
                return None;
            }
            (0..8).find_map(|i| {
                let out = round(i as f32 * TAU / 8.0);
                let falls = |d: f32| self.footing(flat(p.at) + out * d, base, 0.35).is_none();
                if !falls(0.55) && !falls(0.8) {
                    return None;
                }
                let spot = flat(p.at) - out * (p.reach().min(0.2) + 0.34);
                let top = vec3(spot.x, base, spot.y);
                (self.ledge(top)).then(|| self.runway(feet, top).map(|from| (p.id, from, top))).flatten()
            })
        })
    }

    /// Rien ne presse : que faire ?
    fn fancy(&mut self, k: usize, crowd: &Crowd) {
        let now = self.now;
        let p = &self.props[k];
        let (at, home, item) = (p.at, flat(p.home), p.item);
        let feet = at - Vec3::Y * p.foot();
        let here = flat(at);
        let c = &p.brain.cat;
        let (mood, perched, friend) = (c.mood, c.perch.is_some(), c.liked(now));
        let (tired, play, nudge, twice, lost) = (now > c.nap, now > c.play, now > c.nudge, now > c.twice, c.lost);
        let dusk = self.dusk();
        // Une chose en amène une autre.
        match mood {
            Mood::Nap => return self.cat(k).rest(Mood::Stretch, now, 2.4),
            Mood::Knead => {
                let long = self.whim.range(14.0, 26.0);
                self.cat(k).nap = now + long + 45.0;
                return self.cat(k).rest(Mood::Nap, now, long);
            }
            _ => {}
        }
        // Coincé quelque part : on saute n'importe où, puis on rentre par la peau du cou.
        if lost >= 3 {
            if lost >= if crowd.iter().any(|c| c.1.distance(at) < 12.0) { 14 } else { 6 } {
                return self.send_home(k);
            }
            let to = self.nook(feet).or_else(|| self.descent(feet, home).map(|top| (here, top)));
            if let Some((from, top)) = to {
                return self.cat(k).go(Plan::Leap { from, top, ready: None, toy: None }, now, 7.0);
            }
            let (a, body) = (self.whim.next() * TAU, self.props[k].body);
            let v = round(a) * 3.0;
            self.scene.world.bodies[body].set_linvel(vec3(v.x, 8.6, v.y), true);
            let c = self.cat(k);
            c.balk(here);
            c.push = v;
            // Le temps de retomber, et de faire semblant de l'avoir voulu.
            return c.go(Plan::Rest, now, 2.6);
        }
        let witness = self.closest(at, crowd, 9.0);
        if nudge && witness.is_some() && self.whim.next() < if friend.is_some() { 0.7 } else { 0.4 } {
            self.cat(k).nudge = now + 12.0;
            if let Some((toy, from, top)) = self.trinket(feet) {
                return self.cat(k).go(Plan::Leap { from, top, ready: None, toy: Some(toy) }, now, 12.0);
            }
        }
        if item == Item::BlackCat && twice && !perched && witness.is_some() && self.whim.next() < 0.3 {
            let a = self.whim.next() * TAU;
            let ends = (0..12).map(|i| here + round(a + i as f32 * TAU / 12.0) * AGAIN).find(|to| self.way(feet, *to));
            if let Some(to) = ends {
                return self.cat(k).go(Plan::Twice { from: at, to, lap: 0 }, now, 7.0);
            }
        }
        // Des lucioles le soir, un papillon de temps en temps dans la journée.
        if play && !perched && self.whim.next() < if dusk { 0.45 } else { 0.1 } {
            let c = self.cat(k);
            c.from = here;
            return c.go(Plan::Hunt, now, 9.0);
        }
        let sun = !dusk && self.scene.ray_with(at, vec3(0.3, 1.0, 0.2).normalize(), 30.0, QueryFilter::only_fixed()).is_none();
        let r = self.whim.next();
        let (nap, groom, sit) =
            if perched { (if sun { 0.45 } else { 0.25 }, 0.18, 0.12) } else { (if sun { 0.22 } else { 0.06 }, 0.13, 0.15) };
        let nap = if tired { nap } else { 0.0 };
        if r < nap {
            return self.cat(k).rest(Mood::Knead, now, 3.0);
        }
        if r < nap + groom {
            return self.cat(k).rest(Mood::Groom, now, 5.0);
        }
        if r < nap + groom + sit {
            return self.cat(k).rest(Mood::Sit, now, 5.0);
        }
        // Loin de chez lui, il en reprend le chemin ; ami, il ne s'éloigne pas trop.
        let anchor =
            friend.and_then(|f| crowd.iter().find(|c| c.0 == f)).map(|c| flat(c.1)).filter(|f| f.distance(here) < 25.0).unwrap_or(home);
        if perched {
            let climb = self.whim.next() < 0.3;
            let next = climb.then(|| self.nook(feet)).flatten().or_else(|| self.descent(feet, anchor).map(|top| (here, top)));
            return match next {
                Some((from, top)) => self.cat(k).go(Plan::Leap { from, top, ready: None, toy: None }, now, 7.0),
                // Pas de descente propre : il finira par se laisser tomber.
                None => {
                    self.cat(k).balk(here);
                    self.cat(k).go(Plan::Walk { to: anchor, speed: WALK }, now, 4.0);
                }
            };
        }
        if self.whim.next() < 0.3
            && let Some((from, top)) = self.nook(feet)
        {
            return self.cat(k).go(Plan::Leap { from, top, ready: None, toy: None }, now, 12.0);
        }
        let range = props::habits(item).1;
        for _ in 0..5 {
            let r = self.whim.next().sqrt();
            let mut goal = anchor + round(self.whim.next() * TAU) * r * range;
            let gap = goal - here;
            if gap.length() > 12.0 {
                goal = here + gap.normalize() * 12.0 * r;
            }
            if gap.length() > 1.0 && self.way(feet, goal) {
                let speed = if self.whim.next() < 0.2 { TROT } else { WALK };
                self.cat(k).lost = 0;
                return self.cat(k).go(Plan::Walk { to: goal, speed }, now, 14.0);
            }
        }
        self.cat(k).balk(here);
        self.cat(k).rest(Mood::Sit, now, 1.5);
    }

    // ------------------------------------------------------------ ses pattes

    /// Avance de tant, ou reste là, tourné vers quelque chose ; et contourne ce qui gêne.
    fn stride(&mut self, k: usize, want: Vec2, face: Option<Vec2>, mood: Option<Mood>) {
        let now = self.now;
        let p = &self.props[k];
        let (here, body, feet) = (flat(p.at), p.body, p.at.y - p.foot());
        let v = self.scene.world.bodies[body].linvel();
        let c = &p.brain.cat;
        let (plan, perched) = (c.plan, c.perch.is_some());
        let mut want = want;
        if let Some((d, until)) = c.detour
            && now < until
            && want != Vec2::ZERO
        {
            want = d * want.length();
        }
        let moving = want.length() > 0.2;
        let mut hop = false;
        // De l'eau devant, ou le vide : il s'arrête au bord, même pour un poisson.
        if moving && plan != Plan::Swim && (self.tick as usize + k) % 3 == 0 {
            let ahead = here + want.normalize() * 0.55;
            if self.footing(ahead, feet, if perched { 9.0 } else { 3.6 }).is_none() && self.footing(here, feet, 3.6).is_some() {
                self.scene.world.bodies[body].set_linvel(vec3(0.0, v.y, 0.0), true);
                let c = self.cat(k);
                c.balk(here);
                return c.shrug(now, 2.5);
            }
        }
        let c = self.cat(k);
        if moving && flat(v).length() < want.length() * 0.3 {
            c.stuck += STEP;
            if c.stuck > 0.35 && !c.hopped {
                // Un petit obstacle se saute.
                (c.hopped, hop) = (true, true);
            } else if c.stuck > 1.0 {
                let side = want.normalize().perp() * if (now * 10.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                (c.stuck, c.hopped) = (0.0, false);
                c.balk(here);
                c.detour = Some(((side - want.normalize() * 0.35).normalize(), now + 0.7));
                if c.lost % 4 == 3 && plan != Plan::Swim {
                    return c.shrug(now, 1.0);
                }
            }
        } else if moving {
            c.stuck = (c.stuck - STEP * 0.5).max(0.0);
            c.hopped &= c.stuck > 0.0;
        }
        if let Some(m) = mood {
            c.feel(m, now);
        }
        let look = if moving { Some(want) } else { face.map(|f| f - here) }.filter(|d| d.length() > 0.05);
        let b = &mut self.props[k].brain;
        if let Some(d) = look {
            let yaw = turn(b.yaw, d.x.atan2(d.y), 1.0 - (-if moving { 9.0 } else { 6.0 } * STEP).exp());
            if (yaw - b.yaw).abs() > 0.004 {
                b.cat.fresh = b.cat.fresh.max(now - 0.4);
            }
            b.yaw = yaw;
        }
        let p = &mut self.props[k];
        p.turn = Quat::from_rotation_y(p.brain.yaw);
        p.pace = want.length() / 5.0;
        let c = &mut p.brain.cat;
        c.gait = c.gait.lerp(want, 1.0 - (-10.0 * STEP).exp());
        // Ce que le frottement du sol reprend à chaque pas.
        let nv = c.gait + if moving { want.normalize() * 0.24 } else { Vec2::ZERO };
        self.scene.world.bodies[body].set_linvel(vec3(nv.x, if hop { 5.0 } else { v.y }, nv.y), true);
        if hop {
            self.cat(k).push = want * 0.8;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use world::island::LAKE;

    use super::*;
    use crate::play::EVENING;

    fn game() -> Game {
        static ONE: OnceLock<Arc<world::Island>> = OnceLock::new();
        let mut g = Game::new(ONE.get_or_init(|| Arc::new(world::Island::new())).clone(), 11);
        assert_eq!(g.join("Testeuse", Looks::default(), [1; 16]), Ok(0));
        g.act(0, Act::Start(60));
        g.calm = true;
        g
    }
    /// Une personne qui se tient là, et ne bouge pas.
    fn stay(g: &mut Game, at: Vec3, seconds: f32) {
        for _ in 0..(seconds / STEP) as usize {
            g.motion(0, Motion { at: at.to_array(), stance: Stance::Stand as u8, ..Default::default() });
            g.step();
            g.drain();
        }
    }
    fn mind(g: &Game, k: usize) -> &Cat {
        &g.props[k].brain.cat
    }
    fn index(g: &Game, item: Item) -> usize {
        g.props.iter().position(|p| p.item == item).expect("il manque un chat")
    }
    fn put(g: &mut Game, k: usize, at: Vec3) {
        let id = g.props[k].id;
        g.release_at(id, at, Vec3::ZERO, 0.0, None);
    }
    fn fish(g: &mut Game, at: Vec3) -> BodyId {
        g.spawn_fish(Fish { k: 3, cm: 30 }, at, 0.0)
    }
    /// Un coin dégagé de la place, et le sol à cet endroit.
    fn square(g: &Game, x: f32, z: f32) -> Vec3 {
        g.on_ground(x, z)
    }
    /// Un mur : de part et d'autre de la maison de la ferme, à deux pas l'un de l'autre.
    fn wall(g: &Game) -> (Vec3, Vec3) {
        let door = g.island.spot("porte20");
        [2.0, -7.0].map(|z| door.local(0.0, 0.0, z)).map(|p| g.on_ground(p.x, p.z)).into()
    }
    /// Combien de fois il s'élance en tant de secondes, et jusqu'où il va.
    fn hops(g: &mut Game, k: usize, me: Vec3, seconds: f32) -> (usize, f32) {
        let (from, mut n, mut far, mut up) = (g.props[k].at, 0, 0.0f32, false);
        for _ in 0..(seconds / STEP) as usize {
            stay(g, me, STEP * 1.01);
            let now = mind(g, k).mood == Mood::Leap;
            n += usize::from(now && !std::mem::replace(&mut up, now));
            up = now;
            far = far.max(g.props[k].at.distance(from));
        }
        (n, far)
    }
    fn feet(g: &Game, k: usize) -> Vec3 {
        g.props[k].at - Vec3::Y * g.props[k].foot()
    }

    #[test]
    fn a_cat_follows_the_fish_and_eats_it_once_laid_down() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let start = square(&g, -4.0, 11.0);
        put(&mut g, k, start + Vec3::Y * 0.3);
        let me = square(&g, 1.5, 14.0);
        stay(&mut g, me, 1.0);
        let id = fish(&mut g, me + Vec3::Y * 0.4);
        g.act(0, Act::Grab(id));
        assert_eq!(g.player(0).unwrap().info.hold, Some(id));
        stay(&mut g, me, 6.0);
        assert!(flat(g.props[k].at).distance(flat(me)) < 2.0, "il n'est pas venu : {} pour {me}", g.props[k].at);
        // On s'éloigne : il suit.
        let on = square(&g, -6.0, 17.0);
        for i in 0..40 {
            stay(&mut g, me.lerp(on, i as f32 / 40.0), 0.1);
        }
        stay(&mut g, on, 4.0);
        assert!(flat(g.props[k].at).distance(flat(on)) < 2.0, "il n'a pas suivi : {} pour {on}", g.props[k].at);
        assert!(matches!(mind(&g, k).mood, Mood::Beg | Mood::Sit));
        g.act(0, Act::Drop);
        let mut ate = false;
        for _ in 0..12 {
            stay(&mut g, on, 1.0);
            ate |= mind(&g, k).mood == Mood::Eat;
        }
        assert!(ate && g.prop(id).is_none(), "le poisson est toujours là");
        assert_eq!(mind(&g, k).liked(g.now), Some(0));
    }

    #[test]
    fn a_cat_always_lands_on_its_feet() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let id = g.props[k].id;
        let me = square(&g, 1.5, 14.0);
        stay(&mut g, me, 0.5);
        for (i, up) in [3.0, 8.0, 14.0, 22.0].into_iter().enumerate() {
            let vel = round(i as f32 * 1.7) * 6.0;
            g.release_at(id, me + Vec3::Y * up, vec3(vel.x, 5.0, vel.y), i as f32, Some(0));
            g.scene.world.bodies[g.props[k].body].set_angvel(vec3(9.0, 3.0, -7.0), true);
            let mut fell = false;
            for _ in 0..(6.0 / STEP) as usize {
                g.motion(0, Motion { at: me.to_array(), stance: Stance::Stand as u8, ..Default::default() });
                g.step();
                fell |= mind(&g, k).mood == Mood::Leap;
                assert!((g.props[k].turn * Vec3::Y).y > 0.999, "la tête en bas");
                let at = g.props[k].at;
                let loud = g.drain().into_iter().any(|e| matches!(e.1, Event::Thud { at: q, .. } if Vec3::from(q).distance(at) < 1.0));
                assert!(!loud, "un chat ne fait pas « boum »");
            }
            let f = feet(&g, k);
            assert!(fell && g.footing(flat(f), f.y, 1.0).is_some_and(|y| (f.y - y).abs() < 0.12), "il n'est pas retombé : {f}");
        }
    }

    #[test]
    fn a_cat_leaves_the_water_by_itself() {
        let mut g = game();
        let k = index(&g, Item::BlackCat);
        let away = square(&g, 40.0, 40.0);
        for (x, z) in [(LAKE.x, LAKE.y), (0.0, 84.0), (-16.0, 78.0)] {
            // Il a encore l'idée du rivage d'où on l'a lancé, comme en vrai.
            let y = g.island.water(x, z).expect("ce n'est pas de l'eau");
            put(&mut g, k, vec3(x, y + 0.4, z));
            stay(&mut g, away, 75.0);
            let f = feet(&g, k);
            // Six centimètres, c'est du sable mouillé : il s'y promène sans se croire à l'eau.
            let ashore = g.island.water(f.x, f.z).is_none_or(|w| f.y > w - 0.07);
            assert!(ashore && mind(&g, k).plan != Plan::Swim, "toujours à l'eau, en {f}, lâché en {x} {z}");
        }
    }

    #[test]
    fn cats_live_their_day_without_ever_getting_lost() {
        let mut g = game();
        let cats: Vec<usize> = (0..g.props.len()).filter(|k| g.props[*k].item.cat()).collect();
        assert_eq!(cats.len(), 3);
        // La personne se promène ailleurs : les chats sont laissés à eux-mêmes.
        let away = square(&g, 40.0, 40.0);
        let mut seen = std::collections::HashSet::new();
        let (mut best, mut last): (Vec<f32>, Vec<(Vec3, f32)>) = (vec![0.0; 3], cats.iter().map(|k| (g.props[*k].at, 0.0)).collect());
        for t in 0..(20 * 60) {
            stay(&mut g, away, 1.0);
            // Du matin à la nuit tombée, sans finir la journée.
            g.phase = 0.1 + (EVENING - 0.11) * (t as f32 / 1200.0);
            assert!(matches!(g.stage, Stage::Day { .. }), "la journée s'est arrêtée à {t} s");
            for (n, k) in cats.iter().copied().enumerate() {
                let f = feet(&g, k);
                assert!(f.is_finite() && f.x.abs().max(f.z.abs()) < world::island::HALF && f.y > -2.0, "hors du monde : {f}");
                seen.insert(mind(&g, k).mood);
                best[n] = best[n].max(f.y - g.island.ground(f.x, f.z));
                if g.props[k].at.distance(last[n].0) > 0.8 {
                    last[n] = (g.props[k].at, t as f32);
                }
                assert!(
                    t as f32 - last[n].1 < 170.0,
                    "{:?} coincé en {f} : {:?} {:?}",
                    g.props[k].item,
                    mind(&g, k).mood,
                    mind(&g, k).plan
                );
            }
        }
        for m in [Mood::Up, Mood::Sit, Mood::Groom, Mood::Stretch, Mood::Nap, Mood::Knead, Mood::Crouch, Mood::Leap, Mood::Hunt] {
            assert!(seen.contains(&m), "jamais vu : {m:?}");
        }
        assert!(best.iter().any(|h| *h > 0.6), "aucun ne s'est perché : {best:?}");
    }

    #[test]
    fn a_cat_runs_from_trouble() {
        for trouble in ["luge", "vélo", "oie", "vacarme", "promenade"] {
            let mut g = game();
            let k = index(&g, Item::Cat);
            let start = square(&g, -4.0, 14.0);
            let away = square(&g, 40.0, 40.0);
            stay(&mut g, away, 0.5);
            put(&mut g, k, start + Vec3::Y * 0.2);
            stay(&mut g, away, 1.0);
            let from = feet(&g, k);
            match trouble {
                "luge" => g.player_mut(0).unwrap().info.seat = Some(Seat::Sled),
                "vélo" => {
                    let bike = g.props.iter().find(|p| p.item == Item::Bike).unwrap().id;
                    g.player_mut(0).unwrap().info.ride = Some(bike);
                }
                "oie" => {
                    let goose = index(&g, Item::Goose);
                    put(&mut g, goose, from + vec3(2.5, 0.6, 0.0));
                }
                "vacarme" => g.racket(0, from + vec3(3.0, 0.0, 0.0)),
                _ => {}
            }
            // Droit sur lui, à fond sur un engin, d'un pas tranquille à pied.
            let speed = match trouble {
                "luge" | "vélo" => 9.0,
                "promenade" => 1.5,
                _ => 0.0,
            };
            let mut fled = false;
            for i in 0..(0.9 / STEP) as usize {
                let at = if speed > 0.0 { from + vec3(8.0 - speed * i as f32 * STEP, 0.0, 1.0) } else { away };
                g.motion(0, Motion { at: at.to_array(), vel: [-speed, 0.0, 0.0], ..Default::default() });
                g.step();
                fled |= matches!(mind(&g, k).plan, Plan::Flee { .. });
            }
            assert_eq!(fled, trouble != "promenade", "{trouble}");
            if fled {
                g.player_mut(0).unwrap().info.seat = None;
                stay(&mut g, away, 1.6);
                assert!(flat(feet(&g, k)).distance(flat(from)) > 1.5, "{trouble} : il n'a pas détalé");
            }
        }
    }

    #[test]
    fn enough_is_enough() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let id = g.props[k].id;
        let me = square(&g, 1.5, 14.0);
        stay(&mut g, me, 0.5);
        put(&mut g, k, me + vec3(0.8, 0.3, 0.0));
        stay(&mut g, me, 0.6);
        for n in 1..=ENOUGH {
            g.act(0, Act::Pet(id));
            assert_eq!(mind(&g, k).mood == Mood::Purr, n < ENOUGH, "caresse {n}");
            if n == 1 {
                // Il ronronne pour de bon, avant d'aller se frotter.
                stay(&mut g, me, 2.7);
                assert_eq!(mind(&g, k).mood, Mood::Purr, "déjà fini");
                stay(&mut g, me, 1.5);
                assert_eq!(mind(&g, k).plan, Plan::Rub(0));
                g.cat(k).rub = f32::MAX;
                g.cat(k).rest(Mood::Sit, 0.0, 0.0);
            } else if n < ENOUGH {
                stay(&mut g, me, 0.5);
            }
        }
        assert!(mind(&g, k).liked(g.now).is_none() && matches!(mind(&g, k).plan, Plan::Flee { .. }));
    }

    #[test]
    fn it_was_the_cat() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let stall = g.island.spot("etal0");
        let me = g.on_ground(stall.local(0.0, 0.0, 3.0).x, stall.local(0.0, 0.0, 3.0).z);
        put(&mut g, k, me + vec3(0.0, 0.3, 0.0) + (stall.at - me).normalize() * 0.6);
        let mut did = false;
        for _ in 0..240 {
            let now = g.now;
            (g.cat(k).friend, g.cat(k).rub, g.cat(k).nudge) = (Some((0, now + 99.0)), now + 99.0, 0.0);
            stay(&mut g, me, 1.0);
            did |= g.player(0).unwrap().info.pranks & Prank::CatDidIt.bit() != 0;
            if did {
                break;
            }
        }
        assert!(did, "rien n'est tombé de l'étal");
        // Ramasser ce qui est tombé n'est pas voler ; mais une fois remis sur l'étal, si.
        let toy = g.props.iter().position(|p| p.stall && p.stolen).expect("quelque chose est tombé");
        let id = g.props[toy].id;
        g.pinch(0, id, g.props[toy].at);
        assert_eq!(g.player(0).unwrap().stalls, 0);
        g.send_home(toy);
        g.pinch(0, id, g.props[toy].home);
        assert_eq!(g.player(0).unwrap().stalls, 1, "plus personne ne surveille cet étal");
    }

    #[test]
    fn a_black_cat_passes_twice_and_leaves_its_grin() {
        let mut g = game();
        let k = index(&g, Item::BlackCat);
        let id = g.props[k].id;
        let me = square(&g, 1.5, 14.0);
        let found = |g: &Game, k: usize| g.player(0).unwrap().info.secrets & (1 << k) != 0;
        // Il rentre au port dès qu'on le laisse faire : on le ramène de temps en temps.
        let mut leaps = vec![];
        for _ in 0..20 {
            put(&mut g, k, me + vec3(2.0, 0.3, 0.0));
            for _ in 0..(20.0 / STEP) as usize {
                let was = g.props[k].at;
                stay(&mut g, me, STEP * 1.01);
                if matches!(mind(&g, k).plan, Plan::Twice { lap: 2, .. }) && g.props[k].at.distance(was) > 1.0 {
                    leaps.push(g.props[k].at.distance(was));
                }
            }
            if found(&g, secret::TWICE) {
                break;
            }
        }
        assert!(found(&g, secret::TWICE), "aucune impression de déjà-vu");
        assert!(leaps.iter().all(|d| *d > 5.0) && !leaps.is_empty(), "on le verrait revenir en glissant : {leaps:?}");
        g.phase = 0.65;
        put(&mut g, k, me + vec3(0.8, 0.3, 0.0));
        stay(&mut g, me, 0.4);
        for _ in 0..2 {
            g.act(0, Act::Pet(id));
            stay(&mut g, me, 0.3);
        }
        assert_eq!(mind(&g, k).mood, Mood::Grin);
        stay(&mut g, me, 7.5);
        assert!(found(&g, secret::GRIN) && g.prop(id).is_none());
    }

    /// À toute heure, quel que soit l'arrondi : une fois, et une seule.
    #[test]
    fn the_grin_is_never_missed_nor_told_twice() {
        let mut g = game();
        let k = index(&g, Item::BlackCat);
        let (id, me) = (g.props[k].id, square(&g, 1.5, 14.0));
        for n in 0..60 {
            stay(&mut g, me, 0.1 + n as f32 * 0.025);
            put(&mut g, k, me + vec3(1.0, 0.3, 0.0));
            stay(&mut g, me, 0.5);
            g.player_mut(0).unwrap().info.secrets = 0;
            let now = g.now;
            g.cat(k).go(Plan::Fade { by: 0, said: false }, now, 6.5);
            let mut said = 0;
            for _ in 0..(4.0 / STEP) as usize {
                g.motion(0, Motion { at: me.to_array(), ..Default::default() });
                g.step();
                said += g.drain().iter().filter(|e| matches!(&e.1, Event::Say { who, .. } if *who == id)).count();
            }
            assert_eq!((said, g.player(0).unwrap().info.secrets), (1, 1 << secret::GRIN), "départ à {now}");
        }
    }

    /// Du poisson plein les mains de l'autre côté du mur : il fait le tour ou il renonce, et n'en devient pas fou.
    #[test]
    fn a_fish_behind_a_wall_does_not_drive_a_cat_mad() {
        // Un caprice de plus ou de moins change tout son trajet, et les sinus n'ont pas le même dernier chiffre partout : on
        // regarde ce qu'il fait d'ordinaire, pas une fois.
        let mut runs = [0; 7].map(|_| (0, 0));
        for (seed, run) in runs.iter_mut().enumerate() {
            let mut g = game();
            g.whim = world::noise::Dice::new(seed as u32);
            let k = index(&g, Item::GreyCat);
            let (here, there) = wall(&g);
            assert!(!g.way(here, flat(there)), "il n'y a pas de mur");
            // Posé d'abord : une odeur, rien de plus.
            put(&mut g, k, here + Vec3::Y * 0.3);
            let away = square(&g, 40.0, 40.0);
            let id = fish(&mut g, there + Vec3::Y * 0.4);
            g.prop_mut(id).unwrap().last = Some((0, 0.0));
            for _ in 0..30 {
                stay(&mut g, away, 0.1);
                assert!(!matches!(mind(&g, k).plan, Plan::Dine(_)), "il fonce dans le mur");
            }
            // Tenu ensuite, puis rangé.
            g.vanish(id, 0.0);
            put(&mut g, k, here + Vec3::Y * 0.3);
            stay(&mut g, there, 0.5);
            let id = fish(&mut g, there + Vec3::Y * 0.4);
            g.act(0, Act::Grab(id));
            for _ in 0..60 {
                stay(&mut g, there, 1.0);
                let gap = flat(there).distance(flat(g.props[k].at));
                run.0 += usize::from(gap < 1.5 || !matches!(mind(&g, k).plan, Plan::Beg(_)));
            }
            g.act(0, Act::Drop);
            g.vanish(id, 0.0);
            run.1 = hops(&mut g, k, there, 40.0).0;
        }
        let usual = |mut all: [usize; 7]| {
            all.sort_unstable();
            all[3]
        };
        let (other, hops) = (usual(runs.map(|r| r.0)), usual(runs.map(|r| r.1)));
        assert!(other > 20, "ce poisson l'obsède : {other} s servi ou à faire autre chose sur 60, {runs:?}");
        assert!(hops < 9, "{hops} bonds en 40 s, {runs:?}");
    }

    /// Perdu, puis de nouveau au large : il s'en rend compte.
    #[test]
    fn a_lost_cat_calms_down_in_the_open() {
        for lost in [3, 5, 255] {
            let mut g = game();
            let k = index(&g, Item::Cat);
            let at = square(&g, -4.0, 14.0);
            put(&mut g, k, at + Vec3::Y * 0.3);
            stay(&mut g, at + Vec3::X * 6.0, 1.0);
            let c = g.cat(k);
            c.snag = flat(at);
            c.lost = lost;
            c.balk(flat(at));
            let (n, _) = hops(&mut g, k, at + Vec3::X * 6.0, 45.0);
            assert!(mind(&g, k).lost < 3 && n < 9, "encore perdu : {} fois, {n} bonds", mind(&g, k).lost);
        }
    }

    #[test]
    fn a_cat_does_not_soak_against_the_quay() {
        let mut g = game();
        let k = index(&g, Item::BlackCat);
        // Le long du port, tout ce qui est de l'eau au pied d'un mur.
        let mut walls = vec![];
        for (x, z) in (-24..34).step_by(2).flat_map(|x| (56..92).step_by(2).map(move |z| (x as f32, z as f32))) {
            let Some(w) = g.island.water(x, z) else { continue };
            let wall = (0..8)
                .map(|i| round(i as f32 * TAU / 8.0))
                .find(|d| g.scene.sweep(vec3(x, w + 0.15, z), vec3(d.x, 0.0, d.y), 0.2, 0.9) < 0.8);
            if let Some(d) = wall {
                walls.push((vec3(x, w + 0.2, z), d));
            }
        }
        assert!(walls.len() > 6, "{} murs", walls.len());
        for (at, d) in walls.iter().step_by(walls.len() / 6) {
            // La terre ferme qu'il a en tête est derrière le mur.
            put(&mut g, k, *at);
            let me = *at + Vec3::Y * 3.0;
            stay(&mut g, me, 0.3);
            g.cat(k).dry = flat(*at) + *d * 6.0;
            let mut out = false;
            for _ in 0..100 {
                stay(&mut g, me, 1.0);
                g.cat(k).dry = flat(*at) + *d * 6.0;
                out |= mind(&g, k).plan != Plan::Swim && mind(&g, k).air == 0.0;
            }
            assert!(out, "toujours contre le quai en {at}");
        }
    }

    /// Au sommet d'un lancer tout droit, il ne bouge presque plus : ce n'est pas le sol pour autant.
    #[test]
    fn the_top_of_a_throw_is_not_the_floor() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let (id, me) = (g.props[k].id, square(&g, -4.0, 14.0));
        for n in 0..12 {
            g.release_at(id, me + Vec3::Y * 0.5, Vec3::Y * (9.0 + n as f32 * 0.37), 0.0, Some(0));
            for _ in 0..(3.0 / STEP) as usize {
                stay(&mut g, me + Vec3::X * 4.0, STEP * 1.01);
                assert!(feet(&g, k).y < me.y + 0.4 || mind(&g, k).mood == Mood::Leap, "posé dans le vide, à {}", feet(&g, k).y - me.y);
            }
        }
    }

    /// Suivi partout par quelqu'un, donc sans jamais pouvoir rentrer en douce.
    #[test]
    fn a_watched_cat_is_never_stuck() {
        let mut g = game();
        for item in [Item::Cat, Item::BlackCat, Item::GreyCat] {
            let k = index(&g, item);
            let (mut last, mut since) = (g.props[k].at, 0);
            for t in 0..420 {
                let at = g.props[k].at;
                let me = square(&g, at.x + 3.5, at.z);
                stay(&mut g, me, 1.0);
                if g.props[k].at.distance(last) > 0.8 {
                    (last, since) = (g.props[k].at, t);
                }
                assert!(t - since < 170, "{item:?} coincé en {} : {:?}", g.props[k].at, mind(&g, k).plan);
            }
        }
    }

    #[test]
    fn cats_keep_off_the_track() {
        let mut g = game();
        let cats: Vec<usize> = (0..g.props.len()).filter(|k| g.props[*k].item.cat()).collect();
        // Trois chats en plein sur la piste, et le départ est donné.
        for (n, k) in cats.iter().enumerate() {
            let p = g.island.track.beside(4.0 + 60.0 * n as f32, n as f32 - 1.0).at;
            let at = square(&g, p.x, p.z);
            put(&mut g, *k, at + Vec3::Y * 0.3);
        }
        g.begin_flash(FlashKind::GrandPrix);
        for t in 0..(60.0 / STEP) as usize {
            g.step();
            g.drain();
            for k in &cats {
                let at = g.props[*k].at;
                assert!(t as f32 * STEP < 3.0 || !g.island.track.on(at), "{:?} sur la piste, à {} s", g.props[*k].item, t as f32 * STEP);
            }
        }
        assert!(g.flash.is_some(), "la course est déjà finie");
        // Et un poisson de l'autre côté de la piste ne vaut pas une traversée.
        let (near, far) = (g.island.track.beside(50.0, 5.0).at, g.island.track.beside(50.0, -5.0).at);
        assert!(!g.way(g.on_ground(near.x, near.z), flat(far)));
    }

    #[test]
    fn nobody_drives_over_a_cat() {
        // De loin, il a le temps de s'écarter ; surgi de derrière un mur, il ne reste qu'à bondir.
        for (side, near) in [(-0.6, 12.0), (0.0, 12.0), (0.3, 12.0), (-0.4, 3.0), (0.0, 3.0), (0.2, 2.6)] {
            let mut g = game();
            let k = index(&g, Item::Cat);
            let (at, away) = (square(&g, -4.0, 14.0), square(&g, 40.0, 40.0));
            put(&mut g, k, at + Vec3::Y * 0.3);
            stay(&mut g, away, 1.0);
            let from = feet(&g, k);
            let kart = g.props.iter().find(|p| p.item == Item::Kart).unwrap().id;
            g.player_mut(0).unwrap().info.ride = Some(kart);
            for i in 0..(1.6 / STEP) as usize {
                let at = from + vec3(near - 15.0 * i as f32 * STEP, 0.0, side);
                g.motion(0, Motion { at: at.to_array(), vel: [-15.0, 0.0, 0.0], ..Default::default() });
                g.step();
                g.drain();
                let gap = feet(&g, k) - at;
                assert!(flat(gap).length() > 0.75 || gap.y > 0.45, "écrasé, à {gap}");
            }
            g.player_mut(0).unwrap().info.ride = None;
            stay(&mut g, away, 1.5);
            let f = feet(&g, k);
            assert!(g.footing(flat(f), f.y, 1.0).is_some_and(|y| (f.y - y).abs() < 0.12), "pas retombé sur ses pattes");
        }
    }

    #[test]
    fn a_cat_is_neither_luggage_nor_a_stake() {
        for item in [Item::Cat, Item::BlackCat, Item::GreyCat] {
            assert!(item.portable() && !Make { item, fish: None }.stows(), "{item:?}");
        }
        let mut g = game();
        let k = index(&g, Item::Cat);
        let (id, me) = (g.props[k].id, square(&g, 1.5, 14.0));
        stay(&mut g, me, 0.5);
        put(&mut g, k, me + vec3(0.8, 0.3, 0.0));
        stay(&mut g, me, 0.5);
        g.act(0, Act::Grab(id));
        g.act(0, Act::Stow);
        let info = &g.player(0).unwrap().info;
        assert!(info.bag.is_empty() && info.hold == Some(id));
    }

    /// La flûte appelle toutes les bêtes. Le chat répond ; la boule à facettes, elle, le rend fou.
    #[test]
    fn no_to_the_flute_yes_to_the_disco() {
        let mut g = game();
        let k = index(&g, Item::Cat);
        let (cat, me) = (g.props[k].id, square(&g, 1.5, 14.0));
        let play = |g: &mut Game, item: Item| {
            put(g, k, me + vec3(4.0, 0.3, 0.0));
            stay(g, me, 1.0);
            g.cat(k).rest(Mood::Sit, 0.0, 0.0);
            let id = g.spawn(item, me + Vec3::Y * 0.5, 0.0);
            g.take(0, id);
            g.play_with(0, id, item);
            g.drain().into_iter().filter(|e| matches!(&e.1, Event::Say { who, .. } if *who == cat)).count()
        };
        assert_eq!(play(&mut g, Item::Flute), 1);
        assert_eq!(mind(&g, k).mood, Mood::Groom);
        stay(&mut g, me, 3.0);
        assert!(g.props[k].brain.after.is_none() && mind(&g, k).mood == Mood::Groom);
        assert_eq!(play(&mut g, Item::Disco), 0);
        let mut hunts = 0;
        for _ in 0..20 {
            stay(&mut g, me, 1.0);
            hunts += usize::from(matches!(mind(&g, k).mood, Mood::Hunt | Mood::Leap));
            assert!(g.props[k].at.distance(me) < 9.0);
        }
        assert!(hunts > 12, "{hunts} s de chasse sur 20");
    }

    /// Le casino : des tables où s'installer, et rien où rester coincé.
    #[test]
    fn a_cat_at_the_casino_is_at_home() {
        let mut g = game();
        let cats: Vec<usize> = (0..g.props.len()).filter(|k| g.props[*k].item.cat()).collect();
        let hall = g.island.spot("casino");
        let me = hall.local(0.0, 0.3, 4.5);
        let (mut best, mut last) = (0.0f32, vec![(Vec3::ZERO, 0); 3]);
        for t in 0..400 {
            for (n, k) in cats.iter().enumerate() {
                if t == 0 || g.props[*k].at.distance(hall.at) > 9.0 {
                    let spot = hall.local(n as f32 * 3.4 - 3.4, 0.6, 3.0);
                    put(&mut g, *k, spot);
                }
            }
            stay(&mut g, me, 1.0);
            for (n, k) in cats.iter().enumerate() {
                let f = feet(&g, *k);
                best = best.max(f.y - hall.at.y);
                if f.distance(last[n].0) > 0.8 {
                    last[n] = (f, t);
                }
                assert!(f.is_finite() && t - last[n].1 < 170, "coincé en {f}");
            }
        }
        assert!(best > 0.6, "aucun ne s'est installé nulle part : {best}");
    }

    #[test]
    fn a_cat_dropped_anywhere_finds_its_way_out() {
        let mut g = game();
        let away = square(&g, 40.0, 40.0);
        let mut dice = world::noise::Dice::new(5);
        let cats: Vec<usize> = (0..g.props.len()).filter(|k| g.props[*k].item.cat()).collect();
        for _ in 0..14 {
            // Trois chats à la fois : sur les toits, entre les caisses, au fond du puits s'il le faut.
            let from: Vec<Vec3> = cats
                .iter()
                .map(|_| {
                    loop {
                        let (x, z) = (dice.range(-110.0, 110.0), dice.range(-110.0, 110.0));
                        if g.island.ground(x, z) > 0.3 && vec2(x, z).distance(flat(away)) > 30.0 {
                            let y = g.scene.ray(vec3(x, 90.0, z), Vec3::NEG_Y, 100.0).map_or(0.0, |h| 90.0 - h.far);
                            break vec3(x, y + 0.4, z);
                        }
                    }
                })
                .collect();
            for (k, at) in cats.iter().zip(&from) {
                put(&mut g, *k, *at);
            }
            let mut far = [0.0f32; 3];
            for _ in 0..90 {
                stay(&mut g, away, 1.0);
                for (n, k) in cats.iter().enumerate() {
                    far[n] = far[n].max(g.props[*k].at.distance(from[n]));
                }
            }
            assert!(far.iter().all(|d| *d > 1.5), "resté là où on l'a lâché : {from:?} {far:?}");
        }
    }
}
