//! L'anneau : sept chevrons, un passage, deux iris, et ce qui arrive quand on se trompe de numéro.
//!
//! `Ring` dit où il en est et où il mène ; `Fixtures::leads`, où l'on ressort. La scène, elle, ne sert qu'à ce qui n'est pas un
//! voyage : trois faux numéros, et quelqu'un qui frappe derrière un iris fermé.

use std::f32::consts::PI;

use world::glam::{Quat, Vec3, vec3};
use world::island::{DEEP, RINGS};
use world::rapier::prelude::*;
use world::signs::{ADDRESS, HOME, signs};
use world::whispers::{WHISPERS, raps};

use super::{Egg, Scene};
use crate::folk::{Mood, Who};
use crate::play::{Game, Later, Player, flat};
use crate::*;

/// Les temps de la scène.
pub const PHONE: u8 = 0;
pub const STORM: u8 = 1;
pub const HEN: u8 = 2;
pub const KNOCK: u8 = 3;

/// Quand la poule se décide à sortir, puis quand la tempête rend le seau.
pub const ENTRANCE: f32 = 3.4;
const REFUND: f32 = 7.2;

/// Célestine annonce les chevrons tout bas, sauf le dernier. Elle a trois versions ; la fin de chacune vient après.
const ROLL: [([&str; ADDRESS + 1], &str); 3] = [
    (
        [
            "Chevron un… pfff… rangé. J'ai couru.",
            "Chevron deux, à sa place. Chut.",
            "Chevron trois, rendu en bon état.",
            "Chevron quatre. Tout bas. On n'est pas à la foire.",
            "Chevron cinq, sur son étagère.",
            "Plus qu'un. Et maintenant… silence.",
            "LE SEPTIÈME ! IL EST RENDU !!!",
        ],
        "… Pardon. Chut.",
    ),
    (
        [
            "Un. Je connais mon texte, maintenant.",
            "Deux.",
            "Trois. Ne touchez à rien.",
            "Quatre. Il chauffe.",
            "Cinq.",
            "Six. Cette fois, je reste calme.",
            "SEEEEPT !!!",
        ],
        "… J'avais dit calme.",
    ),
    (
        [
            "Premier chevron : emprunté.",
            "Deuxième : emprunté aussi.",
            "Troisième. Astronautique, cote 629 point 4.",
            "Quatrième. Aucun retard à signaler.",
            "Cinquième.",
            "Sixième. Retenez votre souffle, et vos chapeaux.",
            "SEPTIÈME ! ET DERNIER ! LA COLLECTION EST COMPLÈTE !",
        ],
        "… On m'a entendue jusqu'au phare, non ?",
    ),
];
/// Dans la grotte, personne ne compte. Sauf l'écho.
const ECHO: [&str; ADDRESS + 1] = [
    "Un… un… un…",
    "Deux… deux… eux…",
    "Trois… trois… une oie…",
    "Quatre… quatre… âtre…",
    "Cinq… cinq… hein ?",
    "Six… si… si… si…",
    "SEPT ! Sept… sept… c'est bon, on a compris.",
];
/// Quelqu'un décroche : quand, et ce qu'il dit.
const CALLS: [[(f32, &str); 3]; 3] = [
    [(1.4, "Allô ?"), (3.4, "Non, ici c'est la poissonnerie."), (5.8, "Un kilo de QUOI ? … C'est un faux numéro, mon petit.")],
    [(1.4, "Vous êtes bien chez les Martiens."), (3.6, "Nous sommes absents, ou invisibles."), (6.0, "Parlez après le bip. … BIP.")],
    [(1.4, "Allô, maman ?"), (3.4, "… Ah. Vous n'êtes pas maman."), (5.8, "Dites-lui que je rentre tard. Dans trois mille ans.")],
];

/// Quelqu'un entre deux anneaux.
struct Trip {
    id: PlayerId,
    from: u8,
    to: u8,
    due: f32,
    /// Lui et ceux qu'il emmène, avec l'effet qu'ils avaient et sa fin : on ne perd pas sa taille de géant en route.
    crew: Vec<(PlayerId, Option<Fx>, f32)>,
}

#[derive(Default)]
pub(crate) struct Gate {
    trips: Vec<Trip>,
    /// Adresses composées et faux numéros du jour : à chacun sa version.
    calls: usize,
    wrongs: usize,
    /// Ceux qui ont vu la pièce, dans l'ordre.
    guests: Vec<PlayerId>,
    /// Le facteur : depuis combien de temps il hésite, et sa prochaine tournée.
    waiting: f32,
    round: f32,
    /// Un code a déjà ouvert un iris, le maire a retrouvé son point.
    coded: bool,
    period: bool,
    /// Pas de nouveau refus avant cet instant : chacun se crie dans toute la vallée.
    refused: f32,
}

impl Gate {
    pub fn forget(&mut self, id: PlayerId) {
        self.guests.retain(|g| *g != id);
    }
}

/// L'iris fermé, tel qu'il arrête les enfants et les citrouilles.
pub fn iris(island: &world::Island, k: usize) -> ColliderBuilder {
    let ring = island.spot(RINGS[k]);
    ColliderBuilder::cuboid(2.0, 2.1, 0.1).translation(ring.local(0.0, 2.15, 0.16)).rotation(Vec3::Y * ring.yaw)
}

/// Le mot que le facteur frappe, à force.
pub fn word() -> &'static str {
    WHISPERS.iter().find(|w| w.egg == secret::RING_A).map_or("", |w| w.word)
}

impl Scene {
    /// L'anneau où cela se passe : la plage, ou la grotte.
    pub fn ring(&self) -> usize {
        usize::from(self.at[1] < DEEP)
    }
}

impl Fixtures {
    /// Où l'on ressort quand on entre dans l'anneau `k`, s'il est ouvert.
    pub fn leads(&self, k: u8) -> Option<u8> {
        match self.ring {
            Ring::Open { from, to: Call::Ring(to), .. } if k == from => Some(to),
            Ring::Open { from, to: Call::Ring(to), .. } if k == to => Some(from),
            Ring::Open { from, to: Call::Wrong(_), .. } if k == from => Some(k),
            // De la pièce qui n'existe pas, on sort toujours. Par où, c'est autre chose.
            _ => (k == 2).then_some(WELL),
        }
    }
    pub fn shut(&self, k: u8) -> bool {
        self.iris.get(usize::from(k)) == Some(&true)
    }
    /// L'iris fermé d'en face, quand on est devant ce pupitre et que l'anneau est ouvert.
    pub fn barred(&self, desk: u8) -> Option<u8> {
        self.leads(desk).filter(|to| *to != desk && self.shut(*to))
    }
}

/// Compose la bonne adresse, depuis la plage.
pub(super) fn start(g: &mut Game, id: PlayerId) {
    let mut signs = [HOME; ADDRESS + 1];
    signs[..ADDRESS].copy_from_slice(&g.fix.address);
    g.compose(id, 0, signs);
}

pub(super) fn mind(g: &mut Game) {
    for k in 0..2 {
        if g.fix.iris[k] == g.iris[k].is_some() {
            continue;
        }
        let world = &mut g.scene.world;
        g.iris[k] = match g.iris[k].take() {
            Some(c) => {
                world.remove_collider(c);
                None
            }
            None => Some(world.insert_collider(iris(&g.island, k), None)),
        };
    }
    let now = g.now;
    let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut g.eggs.ring.trips).into_iter().partition(|t| t.due <= now);
    g.eggs.ring.trips = wait;
    for t in due {
        g.come_out(t);
    }
    match g.fix.ring {
        Ring::Dialing { since, from, to, .. } => {
            let ticks = g.tick.saturating_sub(since);
            if let Some(n) = Ring::LOCKS.iter().position(|l| pace(*l) == ticks) {
                g.call_out(n, from, to);
            }
            if ticks >= pace(Ring::DIAL) {
                g.burst(from, to);
            }
        }
        Ring::Open { since, .. } if g.tick.saturating_sub(since) >= pace(g.fix.ring.holds()) => {
            g.fix.ring = Ring::Shut;
            g.fold_egg(Egg::Ring);
        }
        _ => {}
    }
    g.things_through();
    g.wrong_number();
    g.postman();
}

/// Combien de pas de l'hôte font tant de secondes.
fn pace(seconds: f32) -> u32 {
    (seconds / STEP).round() as u32
}

impl Game {
    // ------------------------------------------------------------ composer

    pub(crate) fn dial(&mut self, id: PlayerId, desk: u8, code: [u8; ADDRESS + 1]) {
        let Some((at, reach)) = self.places.at(Place::Desk(desk), &self.island, 0) else { return };
        let known = code.iter().all(|s| usize::from(*s) < signs().len());
        if known && self.fix.ring == Ring::Shut && self.close(id, at, reach + 1.0) {
            self.compose(id, desk, code);
        }
    }

    fn compose(&mut self, id: PlayerId, from: u8, signs: [u8; ADDRESS + 1]) {
        self.fix.ring = Ring::Dialing { since: self.tick, from, to: self.answers(from, &signs), signs };
        self.dialer = Some(id);
        self.eggs.ring.calls += 1;
        if from == 0 {
            self.fetch_clerk();
        }
    }

    /// Qui répond à cette adresse.
    fn answers(&self, from: u8, code: &[u8; ADDRESS + 1]) -> Call {
        let (six, last) = (&code[..ADDRESS], code[ADDRESS]);
        if last != HOME {
            Call::Nobody
        } else if six == self.fix.address {
            Call::Ring(1 - from)
        } else if six == self.fix.far {
            Call::Ring(2)
        } else if [self.fix.address, self.fix.far].iter().any(|a| six.iter().all(|s| a.contains(s))) {
            // Les bons signes dans le désordre : une poule ferait croire que c'était ça.
            Call::Nobody
        } else {
            // Un faux numéro donne toujours la même chose : on peut rappeler.
            match six.iter().zip(1..).map(|(s, k)| u32::from(*s) * k).sum::<u32>() % 5 {
                0 => Call::Wrong(Wrong::Phone),
                1 => Call::Wrong(Wrong::Storm),
                2 => Call::Wrong(Wrong::Hen),
                _ => Call::Nobody,
            }
        }
    }

    /// Célestine accourt. Elle n'a jamais vu ça, mais elle a lu comment on fait.
    fn fetch_clerk(&mut self) {
        let ring = self.island.spot(RINGS[0]);
        let post = ring.local(5.8, 0.0, 5.0);
        let post = self.on_ground(post.x, post.z);
        let clerk = &self.folk[Who::Celestine as usize];
        let (at, busy) = (clerk.walker.at, matches!(clerk.mood, Mood::Chase { .. } | Mood::Dizzy { .. }));
        let far = at.distance(post) > 24.0;
        if busy || far && self.players.iter().any(|p| p.info.online && p.at.distance(at) < 20.0) {
            return;
        }
        if far {
            // Personne ne regardait : elle passait justement par là.
            let from = ring.local(17.0, 0.0, -1.0);
            let from = self.on_ground(from.x, from.z);
            self.bring(Who::Celestine, from, ring.yaw - PI / 2.0);
        }
        self.folk[Who::Celestine as usize].mood = Mood::Duty { at: post, to: ring.at, until: self.now + Ring::DIAL + 9.0 };
    }

    /// Vrai si Célestine est venue, et qu'elle tient encore debout.
    fn clerk(&self) -> bool {
        matches!(self.folk[Who::Celestine as usize].mood, Mood::Duty { .. })
    }

    fn shout(&mut self, at: Vec3, text: &str) {
        self.tell(To::All, Event::Shout { at: at.to_array(), text: text.into() });
    }

    /// Le chevron numéro `n` vient de se verrouiller, ou vient de refuser.
    fn call_out(&mut self, n: usize, from: u8, to: Call) {
        let refused = n == ADDRESS && to == Call::Nobody;
        let who = Who::Celestine.body();
        if from == 0 && self.clerk() {
            let (lines, after) = ROLL[(self.eggs.ring.calls - 1) % ROLL.len()];
            self.say(who, if refused { "Le septième… Non. Il ne veut pas." } else { lines[n] });
            if n == ADDRESS && !refused {
                self.soon(2.6, Later::Say { who, text: after.into() });
            }
        } else if from == 1 {
            let mouth = self.island.spot(RINGS[1]).at + Vec3::Y * 4.6;
            self.shout(mouth, if refused { "Sept… non… non… non…" } else { ECHO[n] });
        }
    }

    /// Tout est verrouillé : cela jaillit, ou tout retombe.
    fn burst(&mut self, from: u8, to: Call) {
        let who = self.dialer.filter(|id| self.player(*id).is_some_and(|p| p.info.online)).or(self.online().first().copied());
        let Some(id) = who.filter(|_| to != Call::Nobody) else {
            self.fix.ring = Ring::Shut;
            if let Some(id) = who {
                let text = "Le septième chevron a dit non. Mauvaise adresse, ou mauvais ordre.";
                self.tell(To::One(id), Event::Notice(text.into()));
            }
            return;
        };
        self.fix.ring = Ring::Open { since: self.tick, from, to };
        self.eggs.ring.waiting = 0.0;
        for k in (0..2).filter(|k| *k == from || to == Call::Ring(*k)) {
            self.tell(To::All, Event::Vortex { ring: k });
            self.blow(k, 5.5, 7.0, 1.0);
        }
        match to {
            Call::Nobody => {}
            Call::Wrong(what) => {
                let step = match what {
                    Wrong::Phone => PHONE,
                    Wrong::Storm => STORM,
                    Wrong::Hen => HEN,
                };
                self.eggs.ring.wrongs += 1;
                self.stage_egg(Egg::Ring, step, id, self.island.spot(RINGS[usize::from(from)]).at);
            }
            Call::Ring(k) => {
                let far = usize::from(k == 2);
                if std::mem::replace(&mut self.fix.known[far], true) {
                    return;
                }
                let (why, text) = [
                    ("L'anneau est ouvert", "Le septième a dit oui ! L'anneau est ouvert."),
                    ("Une adresse murmurée", "L'anneau est ouvert. Cette adresse-là n'est dans aucun livre."),
                ][far];
                self.reward(id, 400, why);
                for p in self.online().into_iter().filter(|p| *p != id) {
                    self.reward(p, 120, why);
                }
                self.tell(To::All, Event::Notice(text.into()));
            }
        }
    }

    /// Personne ne reste planté devant un anneau qui jaillit ou qui souffle. Rien non plus.
    fn blow(&mut self, k: u8, far: f32, force: f32, loose: f32) {
        if self.fix.shut(k) {
            return;
        }
        let ring = self.island.spot(RINGS[usize::from(k)]);
        let out = ring.ahead();
        let caught = |at: Vec3| {
            let gap = at - ring.at;
            let along = gap.dot(out);
            (-0.6..far).contains(&along) && (gap - out * along).with_y(0.0).length() < 2.2 && gap.y.abs() < 4.0
        };
        let vel = out * force + Vec3::Y * force * 0.5;
        let who: Vec<_> = self.players.iter().filter(|p| p.there() && caught(p.at)).map(|p| p.info.id).collect();
        for id in who {
            self.fling(id, vel, loose, None);
        }
        for p in self.props.iter().filter(|p| p.there() && p.holder.is_none() && !p.pinned && !p.ridden && caught(p.at)) {
            self.scene.world.bodies[p.body].set_linvel(vel * 0.8, true);
        }
    }

    // ----------------------------------------------------------- traverser

    pub(crate) fn cross(&mut self, id: PlayerId, k: u8) {
        let Some(to) = self.fix.leads(k).filter(|_| !self.fix.shut(k)) else { return };
        // De la pièce qui n'existe pas, on sort vraiment toujours : l'iris d'en face s'est refermé, reste le puits.
        let to = if k == 2 && self.fix.shut(to) { WELL } else { to };
        let here = self.island.spot(RINGS[usize::from(k)]);
        if !self.close(id, here.at, 3.6) {
            return;
        }
        // Le passager d'un vélo passe avec son conducteur, jamais avant lui.
        let Some(p) = self.player(id).filter(|p| !matches!(p.info.seat, Some(Seat::Rack(_)))) else { return };
        let rack = p.info.ride.map(Seat::Rack);
        let with = |q: &&Player| q.info.id == id || p.info.carry == Some(q.info.id) || rack.is_some() && q.info.seat == rack;
        let crew: Vec<_> = self.players.iter().filter(with).map(|q| (q.info.id, q.info.fx, q.fx_until)).collect();
        let (due, at) = (self.now + Ring::TRIP, p.at + Vec3::Y);
        for (who, ..) in &crew {
            if let Some(q) = self.player_mut(*who) {
                // Passé cet instant, il réapparaît de toute façon.
                (q.info.fx, q.fx_until, q.mute, q.vel) = (Some(Fx::Afar), due + 1.0, due, Vec3::ZERO);
            }
        }
        self.eggs.ring.trips.push(Trip { id, from: k, to, due, crew });
        self.tell(To::All, Event::Cross { at: at.to_array() });
    }

    /// Un défi, une fête ou un lit l'a repris en route : il garde ce qu'il avait, et l'anneau l'oublie.
    pub(crate) fn recall(&mut self, id: PlayerId) {
        let gone = self.eggs.ring.trips.iter_mut().find_map(|t| Some(t.crew.remove(t.crew.iter().position(|c| c.0 == id)?)));
        let now = self.now;
        if let Some((q, (_, fx, until))) = self.player_mut(id).zip(gone) {
            (q.info.fx, q.fx_until) = (fx.filter(|_| until > now), until);
        }
    }

    /// Recraché.
    fn come_out(&mut self, trip: Trip) {
        let (id, now) = (trip.id, self.now);
        // Le conducteur repris en route, ses passagers restent où ils étaient.
        let led = trip.crew.iter().any(|c| c.0 == id);
        for (who, fx, until) in &trip.crew {
            if let Some(q) = self.player_mut(*who).filter(|q| q.info.fx == Some(Fx::Afar)) {
                let kept = fx.is_some() && *until > now;
                (q.info.fx, q.fx_until) = if kept { (*fx, *until) } else { (led.then_some(Fx::Frost), now + 16.0) };
            }
        }
        let Some(ride) = self.player(id).filter(|p| led && p.info.online).map(|p| p.info.ride) else { return };
        if trip.to == WELL {
            self.out_of_the_well(id, ride.is_none());
            self.remount(id, ride);
            return self.tell(To::One(id), Event::Notice("La sortie, c'était le puits. On n'a pas trouvé mieux.".into()));
        }
        // En face, l'iris est fermé. Toc.
        let toc = self.fix.shut(trip.to);
        let there = self.island.spot(RINGS[usize::from(if toc { trip.from } else { trip.to })]);
        let back = toc || trip.to == trip.from;
        // Quelqu'un admire encore la vue sur le pas de la porte : on sort à côté de lui, pas dedans.
        let out = there.ahead();
        let taken = |x: f32| {
            self.players.iter().filter(|q| q.info.id != id && q.there()).any(|q| {
                let gap = q.at - there.local(x, 0.0, 0.0);
                let along = gap.dot(out);
                (0.0..5.0).contains(&along) && (gap - out * along).with_y(0.0).length() < 0.7 && gap.y.abs() < 3.0
            })
        };
        let aside = [0.0, 0.9, -0.9, 1.7, -1.7].into_iter().find(|x| !taken(*x)).unwrap_or(0.0);
        self.teleport(id, there.local(aside, 0.35, 1.5), there.yaw);
        self.fling(id, out * if back { 9.0 } else { 5.0 } + Vec3::Y * if back { 5.0 } else { 2.0 }, if back { 0.9 } else { 0.1 }, None);
        self.tell(To::All, Event::Cross { at: (there.at + Vec3::Y * 1.4).to_array() });
        if toc {
            let ring = self.island.spot(RINGS[usize::from(trip.to)]);
            self.tell(To::All, Event::Bong { ring: trip.to, flesh: true });
            self.shout(ring.at + ring.ahead() * 0.6 + Vec3::Y * 2.6, "Toc !");
            self.stun(id, 1.6);
            return self.tell(To::One(id), Event::Notice("Un iris fermé, vu de très près.".into()));
        }
        self.remount(id, ride);
        if back {
            return self.tell(To::One(id), Event::Notice("Retour à l'envoyeur.".into()));
        }
        for (who, ..) in trip.crew {
            self.wink(who, secret::RING_A);
            if trip.to == 2 && !self.eggs.ring.guests.contains(&who) {
                self.eggs.ring.guests.push(who);
                self.reward(who, 150, "Une pièce qui n'existe pas");
            }
        }
    }

    /// La monture suit. Chez les joueurs, la téléportation l'a fait descendre : il faut leur redire, même si rien n'a changé ici.
    fn remount(&mut self, id: PlayerId, ride: Option<BodyId>) {
        if let Some(p) = self.player_mut(id) {
            p.info.ride = ride;
        }
        self.sent = None;
    }

    /// Les moutons, citrouilles et autres voyageurs sans bagages : ils ressortent comme ils sont entrés, élan compris.
    fn things_through(&mut self) {
        for k in 0..RINGS.len() as u8 {
            let Some(to) = self.fix.leads(k).filter(|_| !self.fix.shut(k)) else { continue };
            let here = self.island.spot(RINGS[usize::from(k)]);
            let ahead = here.ahead();
            let through: Vec<_> = self
                .props
                .iter()
                .filter(|p| p.there() && p.holder.is_none() && !p.pinned && !p.ridden)
                .filter(|p| !self.players.iter().any(|q| q.info.ride == Some(p.id)))
                .filter(|p| {
                    let (a, b) = ((p.was - here.at).dot(ahead), (p.at - here.at).dot(ahead));
                    let side = (p.at - here.at - ahead * b).with_y(0.0).length();
                    a * b <= 0.0 && a != b && side < 1.9 && (p.at.y - here.at.y - 2.15).abs() < 2.3 && p.was.distance(p.at) < 3.0
                })
                .map(|p| (p.id, p.body, p.at - here.at, p.last.map(|l| l.0)))
                .collect();
            for (id, body, off, by) in through {
                self.tell(To::All, Event::Cross { at: (here.at + off).to_array() });
                if self.fix.shut(to) {
                    // Toc, comme pour les joueurs : cela revient d'où c'était parti.
                    self.tell(To::All, Event::Bong { ring: to, flesh: false });
                    let at = here.at + (off - ahead * off.dot(ahead)).with_y(off.y.max(0.6)) + ahead * 0.9;
                    self.release_at(id, at, ahead * 6.0 + Vec3::Y * 3.0, here.yaw, by);
                    continue;
                }
                let Some(name) = RINGS.get(usize::from(to)) else {
                    let well = self.island.spot("puits").at;
                    self.release_at(id, well + Vec3::Y * 3.0, vec3(2.0, 7.0, 3.0), 0.0, by);
                    continue;
                };
                let there = self.island.spot(name);
                let turn = Quat::from_rotation_y(there.yaw - here.yaw + PI);
                let out = there.ahead();
                let vel = turn * self.scene.world.bodies[body].linvel();
                // Même mollement poussé, il faut bien finir de sortir.
                let vel = vel + out * (3.0 - vel.dot(out)).max(0.0);
                let side = turn * (off - ahead * off.dot(ahead));
                let at = there.at + side.with_y(off.y.max(0.6)) + out * 0.9;
                self.release_at(id, at, vel, there.yaw, by);
                self.tell(To::All, Event::Cross { at: at.to_array() });
            }
        }
    }

    // --------------------------------------------------------------- l'iris

    pub(crate) fn turn_iris(&mut self, k: usize) {
        let shut = !self.fix.iris[k];
        self.fix.iris[k] = shut;
        if !shut {
            return;
        }
        // Trois signes différents : sur le cadran, un signe ne sert qu'une fois.
        for n in 0..CODE {
            self.fix.codes[k][n] = 0;
            while self.fix.codes[k][n] == 0 {
                let sign = 1 + self.dice.index(signs().len() - 1) as u8;
                self.fix.codes[k][n] = if self.fix.codes[k][..n].contains(&sign) { 0 } else { sign };
            }
        }
        // Qui traînait dans le passage est poussé dehors, avec égards.
        let ring = self.island.spot(RINGS[k]);
        let stuck = |p: &&Player| {
            let gap = p.at - ring.at;
            p.info.online && p.info.fx != Some(Fx::Afar) && gap.dot(ring.ahead()).abs() < 0.8 && gap.length() < 2.6
        };
        let stuck: Vec<_> = self.players.iter().filter(stuck).map(|p| p.info.id).collect();
        for id in stuck {
            self.fling(id, ring.ahead() * 5.0 + Vec3::Y * 3.0, 0.3, None);
            self.shout(ring.at + ring.ahead() + Vec3::Y * 2.4, "Hé ! Mes doigts !");
        }
    }

    /// Un code envoyé à travers le passage : en face, l'iris s'ouvre, ou ricane.
    pub(crate) fn send_code(&mut self, id: PlayerId, desk: u8, signs: [u8; CODE]) {
        let Some((at, reach)) = self.places.at(Place::Desk(desk), &self.island, 0) else { return };
        let Some(to) = self.fix.barred(desk).map(usize::from).filter(|_| self.close(id, at, reach + 1.0)) else { return };
        if signs != self.fix.codes[to] {
            if self.now < self.eggs.ring.refused {
                return;
            }
            self.eggs.ring.refused = self.now + 1.0;
            self.shout(self.island.spot(RINGS[to]).local(0.0, 4.6, 0.6), "Qui est là ?");
            return self.tell(To::One(id), Event::Notice("Code refusé. En face, quelqu'un a ri.".into()));
        }
        self.fix.iris[to] = false;
        self.tell(To::One(id), Event::Notice("Code accepté. En face, l'iris s'ouvre.".into()));
        if !std::mem::replace(&mut self.eggs.ring.coded, true) {
            self.reward(id, 80, "Sésame, ouvre-toi");
        }
    }

    /// Lancé contre un iris fermé : toc.
    pub(crate) fn knock_on_iris(&mut self, at: Vec3) {
        for k in 0..2 {
            let ring = self.island.spot(RINGS[usize::from(k)]);
            let gap = at - ring.at - Vec3::Y * 2.15;
            if self.fix.shut(k) && gap.dot(ring.ahead()).abs() < 0.9 && gap.length() < 2.4 {
                self.tell(To::All, Event::Bong { ring: k, flesh: false });
            }
        }
    }

    // ------------------------------------------------ ce qui n'est pas un voyage

    fn wrong_number(&mut self) {
        let Some((s, age)) = self.scene(Egg::Ring) else { return };
        let ring = self.island.spot(RINGS[s.ring()]);
        let (out, mouth) = (ring.ahead(), ring.local(0.0, 3.4, 0.8));
        let ticks = self.tick - s.since;
        let at = |t: f32| pace(t) == ticks;
        let after = |g: &mut Self, t: f32, line: &str| {
            if at(t) && s.ring() == 0 && g.clerk() {
                g.say(Who::Celestine.body(), line);
            }
        };
        match s.step {
            PHONE => {
                let call = CALLS[(self.eggs.ring.wrongs + CALLS.len() - 1) % CALLS.len()];
                if let Some((_, line)) = call.iter().find(|c| at(c.0)) {
                    self.shout(mouth, line);
                }
                after(self, 8.0, "C'était pour vous ?");
            }
            STORM => {
                if (1.0..6.6).contains(&age) && ticks.is_multiple_of(pace(0.5)) {
                    self.blow(s.ring() as u8, 9.0, 7.0, 0.2);
                }
                if at(1.6) {
                    self.shout(mouth, "FERMEZ LA PORTE ! ON A DU SABLE PARTOUT !");
                }
                if at(REFUND) {
                    self.shout(mouth, "Et ça, c'est à vous ?");
                    let bucket = self.spawn_fleeting(Item::Bucket, mouth, ring.yaw);
                    self.release_at(bucket, mouth, out * 8.0 + Vec3::Y * 3.0, ring.yaw, None);
                }
                after(self, 8.4, "J'ai du sable dans l'index. Et dans le sommaire.");
            }
            HEN => {
                after(self, 1.6, "Quelque chose… approche.");
                if at(ENTRANCE) {
                    let hen = self.spawn_fleeting(Item::Hen, ring.local(0.0, 0.2, 0.7), ring.yaw);
                    let goal = ring.local(0.0, 0.0, 6.5);
                    let now = self.now;
                    if let Some(p) = self.prop_mut(hen) {
                        (p.brain.goal, p.brain.wait, p.brain.yaw) = (flat(goal), now, ring.yaw);
                    }
                }
                if at(ENTRANCE + 0.9) {
                    self.shout(mouth - Vec3::Y * 1.6, "Cot.");
                }
                after(self, 6.2, "C'est… une poule.");
                if at(7.8) {
                    self.shout(mouth, "… Cot ?");
                }
            }
            _ => {}
        }
    }

    /// Anneau ouvert, iris fermé, quelqu'un à la maison : c'est toujours là que passe le facteur.
    fn postman(&mut self) {
        let last = raps(word()).last().copied().unwrap_or(0.0);
        if let Some((s, age)) = self.scene(Egg::Ring) {
            let mouth = self.island.spot(RINGS[s.ring()]).local(0.0, 3.4, 0.8);
            let line = match () {
                _ if s.step != KNOCK => return,
                _ if !self.fix.iris[s.ring()] => "Ah, quand même ! Un recommandé pour… Ah. Non. C'est pour l'anneau d'en face.",
                _ if age > last + 1.6 => "Toujours personne. Je laisse un avis de passage.",
                _ => return,
            };
            self.fold_egg(Egg::Ring);
            return self.shout(mouth, line);
        }
        // Un défi annoncé lui couperait la parole en commençant : il frappera après.
        if self.now < self.eggs.ring.round || self.herald.is_some() {
            return;
        }
        let door = (0..2).filter(|k| self.fix.leads(*k).is_some_and(|to| to != *k) && self.fix.shut(*k)).find_map(|k| {
            let at = self.island.spot(RINGS[usize::from(k)]).at;
            Some((self.players.iter().find(|p| p.info.online && p.at.distance(at) < 14.0)?.info.id, at))
        });
        let Some((who, at)) = door else {
            self.eggs.ring.waiting = 0.0;
            return;
        };
        self.eggs.ring.waiting += STEP;
        if self.eggs.ring.waiting > 1.6 {
            (self.eggs.ring.waiting, self.eggs.ring.round) = (0.0, self.now + 40.0);
            self.stage_egg(Egg::Ring, KNOCK, who, at);
            // Le passage l'attend, si tard qu'il arrive : un mot coupé en deux ne se devine pas.
            let (tick, enough) = (self.tick, pace(self.fix.ring.holds() - last - 4.0));
            if let Ring::Open { since, .. } = &mut self.fix.ring {
                *since = (*since).max(tick.saturating_sub(enough));
            }
        }
    }

    // ------------------------------------------------ la pièce qui n'existe pas

    pub(crate) fn guest_book(&mut self, id: PlayerId) {
        let names: Vec<_> = self.eggs.ring.guests.iter().filter_map(|g| self.player(*g)).map(|p| p.info.name.clone()).collect();
        let text = format!(
            "« Cette pièce n'existe pas. Je n'avais pas le droit de signer mon travail, alors j'ai construit une pièce autour de ma \
             signature. »\n\nDessous, d'une autre main : « Moi aussi. »\n\nPuis, d'une encre encore fraîche : {}.\n\nEt tout en bas, en \
             très petit : « Qui a pris le point ? »",
            names.join(", ")
        );
        self.tell(To::One(id), Event::Read { title: "Le livre d'or".into(), text });
    }

    /// Le petit point gris, montré à quelqu'un du village. Vrai s'il y a de quoi en parler.
    pub(crate) fn show_dot(&mut self, id: PlayerId, who: Who) -> bool {
        const HUH: [&str; 4] = [
            "Un point ? Où ça ? … Ah. LÀ.",
            "C'est tout petit, et c'est gris. J'en veux un.",
            "Rangez-moi ça, ça fait tache.",
            "Il manque à quelqu'un, ce point. Quelqu'un qui parle beaucoup.",
        ];
        let Some(dot) = self.player(id).and_then(|p| p.info.hold).filter(|h| self.prop(*h).is_some_and(|p| p.item == Item::Dot)) else {
            return false;
        };
        if who != Who::Mayor {
            self.say(who.body(), HUH[who as usize % HUH.len()]);
        } else if std::mem::replace(&mut self.eggs.ring.period, true) {
            self.say(who.body(), "Un deuxième point ? Non, non. Un discours ne finit qu'une fois. Hélas.");
        } else {
            self.vanish(dot, 200.0);
            self.say(who.body(), "Mais… c'est mon POINT FINAL ! Trente ans que je cherche comment finir ce discours !");
            self.reward(id, 250, "Le point final");
        }
        true
    }
}
