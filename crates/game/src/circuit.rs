//! Le circuit, vu de l'hôte : les tours que l'on boucle, le Grand Prix, et les villageois qui prennent le volant.

use world::Walker;
use world::glam::{Vec3, vec3};
use world::phys::GRAVITY;
use world::track::{Track, WIDTH};

use crate::flash::Flash;
use crate::folk::Who;
use crate::play::{Game, flat};
use crate::*;

/// Tours à boucler pour le Grand Prix.
pub const LAPS: u8 = 4;
/// Secondes de feux rouges avant le départ.
pub const LIGHTS: f32 = 4.0;
/// Des portes invisibles, à passer toutes et dans l'ordre : couper par le pré ne rapporte rien.
const GATES: u16 = 8;
/// Jusqu'où l'on peut s'écarter du milieu sans manquer une porte.
const ASTRAY: f32 = 13.0;
/// Un tour plus long que ça, c'est une promenade.
const FORGET: f32 = 90.0;
/// Aucun bolide ne boucle un tour à cette allure, même de turbo en turbo.
const ABSURD: f32 = 28.0;
/// À partir d'ici, la fontaine sert de rond-point.
const SQUARE: f32 = 12.0;

/// Les villageois qui savent tenir un volant, leur adresse, et leur bolide préféré. Méfiez-vous des mamies.
const DRIVERS: [(Who, f32, usize); 4] = [(Who::Barnabe, 0.93, 6), (Who::Pims, 0.955, 7), (Who::Lulu, 0.97, 1), (Who::Groseille, 1.0, 4)];
/// Ils complètent la grille jusqu'à ce nombre de bolides.
const FIELD: usize = 6;
/// Pointe d'un villageois, et ce que ses pneus supportent dans les virages.
const FLAT_OUT: f32 = 15.6;
const TYRES: f32 = 17.0;

/// Un tour en cours, tel qu'on le montre.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Lap {
    /// Le `tick` de l'hôte au passage de la ligne.
    pub since: u32,
    /// Tours bouclés d'affilée.
    pub done: u8,
}

/// Ce que l'hôte retient de la course de quelqu'un.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Course {
    /// Sur la grille au départ du Grand Prix : les autres peuvent rouler, ils ne sont pas classés.
    pub entered: bool,
    /// Portes passées depuis le départ. La première est la ligne.
    gates: u16,
    /// Quand la ligne, puis la dernière porte, ont été passées.
    line: f32,
    last: f32,
    /// Mètres parcourus depuis la ligne ; négatifs sur la grille.
    run: f32,
}

impl Course {
    fn over(&self) -> bool {
        self.gates > u16::from(LAPS) * GATES
    }
}

/// Un villageois au volant : il suit la piste comme sur un rail, ou presque.
pub(crate) struct Pilot {
    who: Who,
    kart: BodyId,
    skill: f32,
    run: f32,
    side: f32,
    lane: f32,
    speed: f32,
    boost: f32,
    /// Poussé de côté par un pare-chocs.
    slide: f32,
    rise: f32,
}

/// D'une porte à la suivante, en mètres.
fn gap(track: &Track) -> f32 {
    track.length / f32::from(GATES)
}

impl Game {
    /// Qui en est où de son tour. À pied, on ne tourne pas.
    pub(crate) fn mind_track(&mut self) {
        let now = self.now;
        let race = self.flash.as_ref().filter(|f| f.kind == FlashKind::GrandPrix).map(|f| now >= f.since + LIGHTS);
        let (racing, green) = (race.is_some(), race != Some(false));
        self.hot = racing;
        let square = self.island.spot("fontaine").at;
        for id in self.online() {
            let kart = self.driven(id).is_some_and(|d| d.1 == Item::Kart);
            self.hot |= kart;
            let Some(p) = self.player_mut(id) else { continue };
            if !kart {
                if !racing && p.info.lap.is_some() {
                    (p.course, p.info.lap) = (Course::default(), None);
                }
                continue;
            }
            let (at, pace) = (p.at, flat(p.vel).length());
            if pace > 5.0 && at.distance(square) < SQUARE {
                self.crime(id, Prank::JoyRide, at);
            }
            self.follow(id, at, pace, (racing, green));
        }
        if !racing {
            return;
        }
        // Le temps que l'on passe hors de la piste ne change rien au reste : seul compte le chemin déjà fait.
        let goal = self.island.track.length * f32::from(LAPS);
        for id in self.online() {
            let Some(p) = self.player_mut(id).filter(|p| p.course.entered) else { continue };
            if p.course.over() {
                self.cross_line(id as BodyId);
                self.arrive(id);
            } else {
                p.flash = (p.course.run / goal * 80.0).clamp(0.0, 80.0) as u32;
            }
        }
        self.mind_pilots(now);
        self.rank();
    }

    /// Une porte de plus, peut-être, et le tour avec.
    fn follow(&mut self, id: PlayerId, at: Vec3, pace: f32, (racing, green): (bool, bool)) {
        let now = self.now;
        let track = &self.island.track;
        let (length, gap) = (track.length, gap(track));
        let (s, side) = track.find(flat(at));
        let Some(p) = self.player_mut(id) else { return };
        let c = &mut p.course;
        if racing && c.over() {
            return;
        }
        let next = c.gates % GATES;
        let into = s - f32::from(next) * gap;
        let whole = c.gates > 0 && next == 0;
        let hasty = !green || whole && now - c.line < length / ABSURD;
        let through = !hasty && side.abs() < ASTRAY && (0.0..gap * 1.5).contains(&into);
        // Hors course, repasser la ligne après un raccourci relance simplement le chrono.
        let again = !racing && next > 1 && side.abs() < WIDTH && s < gap * 0.5;
        if again {
            c.gates = 0;
        }
        if !through && !again {
            let from = f32::from((c.gates + GATES - 1) % GATES) * gap;
            let ahead = (s - from + length / 2.0).rem_euclid(length) - length / 2.0;
            c.run = (f32::from(c.gates) - 1.0) * gap + ahead.clamp(-gap, gap);
            if !racing && c.gates > 0 && now - c.last > FORGET {
                (*c, p.info.lap) = (Course::default(), None);
            }
            return;
        }
        // La position date du passage de la ligne, ou d'un peu après : on compte au plus juste.
        let when = now - (if again { s } else { into } / pace.max(4.0)).min(0.3);
        let time = when - c.line;
        let done = c.gates / GATES;
        if again || next == 0 {
            c.line = when;
            p.info.lap = Some(Lap { since: (when / STEP) as u32, done: done.min(u16::from(u8::MAX)) as u8 });
        }
        (c.gates, c.last) = (c.gates + 1, now);
        if whole {
            self.lap(id, time);
        }
    }

    /// Un tour complet : le chrono tombe.
    fn lap(&mut self, id: PlayerId, time: f32) {
        let old = self.lap_best;
        let record = old.is_none_or(|b| time < b.1);
        let Some(p) = self.player_mut(id) else { return };
        let first = p.lap_best.is_none();
        let best = p.lap_best.is_none_or(|b| time < b);
        if best {
            p.lap_best = Some(time);
        }
        p.tally.laps += 1;
        if record {
            self.lap_best = Some((id, time));
        }
        self.tell(To::All, Event::Lap { player: id, time, best, record });
        if first {
            self.reward(id, 40, "Un tour de circuit");
        }
        if record && old.is_some_and(|b| b.0 != id) {
            self.reward(id, 60, "Le record du circuit change de mains");
        }
    }

    // ------------------------------------------------------- le Grand Prix

    /// Tout le monde sur la grille, au volant d'un bolide prêté. Rend les bolides à récupérer ensuite.
    pub(crate) fn line_up(&mut self, ids: &[PlayerId]) -> Vec<BodyId> {
        let island = self.island.clone();
        let track = &island.track;
        let rivals = FIELD.saturating_sub(ids.len()).min(DRIVERS.len());
        // Chacun le sien : d'abord ceux qui ont déjà choisi, puis les villageois, et le reste à qui veut.
        let mut free = [true; KARTS.len()];
        let mut take = |wish: Option<usize>| {
            let k = wish.filter(|k| free[*k])?;
            free[k] = false;
            Some(k)
        };
        let mut mine: Vec<_> = ids.iter().map(|id| take(self.player(*id).and_then(|p| p.kart))).collect();
        let mut theirs: Vec<_> = DRIVERS[DRIVERS.len() - rivals..].iter().map(|d| take(Some(d.2))).collect();
        for k in mine.iter_mut().chain(&mut theirs).filter(|k| k.is_none()) {
            *k = (0..KARTS.len()).find_map(|n| take(Some(n)));
        }
        let mut lent = vec![];
        self.pilots.clear();
        // Les tours d'avant ne comptent plus, pas même pour qui a perdu la liaison et reviendra en pleine course.
        for p in &mut self.players {
            (p.course, p.info.lap) = (Course::default(), None);
        }
        // Les villageois devant, du plus prudent au plus rapide : il faudra les doubler.
        for (k, (who, skill, _)) in DRIVERS[DRIVERS.len() - rivals..].iter().enumerate() {
            let spot = track.grid(k as u8);
            let (s, side) = track.find(flat(spot.at));
            let at = self.on_ground(spot.at.x, spot.at.z);
            self.reserve(theirs[k].unwrap_or(k));
            let kart = self.spawn_fleeting(Item::Kart, at, spot.yaw);
            self.bring(*who, at, spot.yaw);
            self.folk[*who as usize].ride = Some(kart);
            let lane = self.dice.range(-1.5, 1.5);
            self.pilots.push(Pilot {
                who: *who,
                kart,
                skill: *skill,
                run: s - track.length,
                side,
                lane,
                speed: 0.0,
                boost: 0.0,
                slide: 0.0,
                rise: 0.0,
            });
            lent.push(kart);
        }
        let turn = self.tick as usize;
        for k in 0..ids.len() {
            // Pas toujours les mêmes devant.
            let n = (k + turn) % ids.len();
            let id = ids[n];
            let spot = track.grid((rivals + k) as u8);
            let at = self.on_ground(spot.at.x, spot.at.z);
            self.let_go(id);
            self.reserve(mine[n].unwrap_or(k));
            let kart = self.spawn_fleeting(Item::Kart, at, spot.yaw);
            self.teleport(id, at, spot.yaw);
            let now = self.now;
            if let Some(p) = self.player_mut(id) {
                (p.info.ride, p.ride_since, p.course.entered) = (Some(kart), now, true);
            }
            lent.push(kart);
        }
        lent
    }

    /// Les villageois rendent leur volant.
    pub(crate) fn park(&mut self) {
        for p in std::mem::take(&mut self.pilots) {
            let f = &mut self.folk[p.who as usize];
            f.ride = None;
            f.walker = Walker::new(f.walker.at, f.walker.yaw);
        }
    }

    fn cross_line(&mut self, body: BodyId) {
        if let Some(f) = self.flash.as_mut().filter(|f| !f.finish.contains(&body)) {
            f.finish.push(body);
        }
    }

    /// Du premier au dernier : les arrivés dans l'ordre, puis les autres selon le chemin parcouru.
    fn rank(&mut self) {
        // Sans se presser, sauf quand quelqu'un vient de passer la ligne.
        let late = |f: &&Flash| self.tick.is_multiple_of(8) || !f.order.starts_with(&f.finish);
        let Some(finish) = self.flash.as_ref().filter(late).map(|f| f.finish.clone()) else { return };
        let racers = self.players.iter().filter(|p| p.info.online && p.course.entered);
        let players = racers.map(|p| (p.info.id as BodyId, p.course.run));
        let mut rest: Vec<_> =
            players.chain(self.pilots.iter().map(|p| (p.who.body(), p.run))).filter(|(b, _)| !finish.contains(b)).collect();
        rest.sort_by(|a, b| b.1.total_cmp(&a.1));
        if let Some(f) = &mut self.flash {
            f.order = finish.into_iter().chain(rest.into_iter().map(|r| r.0)).collect();
        }
    }

    /// Combien de villageois ont fait mieux que ce joueur.
    pub(crate) fn outdone(f: &Flash, id: PlayerId) -> usize {
        f.order.iter().take_while(|b| **b != id as BodyId).filter(|b| **b >= FOLK).count()
    }

    fn mind_pilots(&mut self, now: f32) {
        let go = self.flash.as_ref().is_some_and(|f| now >= f.since + LIGHTS);
        let island = self.island.clone();
        let track = &island.track;
        let goal = track.length * f32::from(LAPS);
        let crowd: Vec<_> = self.players.iter().filter(|p| p.info.online && p.info.by.is_none()).collect();
        let lead = crowd.iter().map(|p| p.course.run).fold(f32::MIN, f32::max);
        // Tout ce qui roule, et qu'il vaut mieux contourner : où sur la piste, et de quel côté.
        let mut cars: Vec<(BodyId, f32, f32)> = self.pilots.iter().map(|p| (p.who.body(), p.run, p.side)).collect();
        let drivers = crowd.iter().filter(|p| p.info.ride.is_some());
        cars.extend(drivers.map(|p| {
            let (s, side) = track.find(flat(p.at));
            (p.info.id as BodyId, s, side)
        }));
        let crowd: Vec<_> = crowd.iter().map(|p| (p.info.id, p.at, p.info.ride.is_some(), now > p.struck)).collect();
        let (mut home, mut struck) = (vec![], vec![]);
        for p in &mut self.pilots {
            let over = p.run >= goal;
            let bend = track.bend(p.run + p.speed * 0.25);
            // Loin devant, on lève le pied ; loin derrière, on se penche en avant.
            let zeal = 1.0 + ((lead - p.run) / 90.0).clamp(-0.1, 0.1);
            let mut aim = if over { 7.0 } else { (TYRES / bend.max(0.01)).sqrt().min(FLAT_OUT * zeal) * p.skill };
            p.boost -= STEP;
            if p.boost > 0.0 && !over {
                aim = (aim * 1.25).min(FLAT_OUT * 1.3);
            }
            if go {
                p.speed += (aim - p.speed).clamp(-14.0 * STEP, 8.0 * STEP);
            }
            p.run += p.speed * STEP;
            if p.run >= goal && !over {
                home.push(p.who.body());
            }
            // À la corde dans les virages, qui tournent tous à droite, et à côté de ceux qui traînent.
            let mut want = p.lane + (bend * 13.0).min(1.4);
            for (body, s, side) in &cars {
                let ahead = (s - p.run + track.length / 2.0).rem_euclid(track.length) - track.length / 2.0;
                if *body != p.who.body() && (0.3..5.0).contains(&ahead) && (side - p.side).abs() < 1.25 {
                    want = side + if *side > 0.0 { -1.6 } else { 1.6 };
                }
            }
            let room = WIDTH / 2.0 - 0.65;
            let was = p.side;
            if p.speed > 1.0 {
                p.side += (want.clamp(-room, room) - p.side).clamp(-2.4 * STEP, 2.4 * STEP);
            }
            p.side = (p.side + p.slide * STEP).clamp(-room, room);
            p.slide *= (-5.0 * STEP).exp();
            let spot = track.beside(p.run, p.side);
            let f = &mut self.folk[p.who as usize];
            let from = f.walker.at;
            // Sur la bosse, on s'envole un peu.
            let ground = island.ground(spot.at.x, spot.at.z);
            p.rise -= GRAVITY * STEP;
            let mut y = from.y + p.rise * STEP;
            if y <= ground {
                p.rise = ((ground - from.y) / STEP).clamp(-6.0, 6.0);
                y = ground;
            }
            let at = vec3(spot.at.x, y, spot.at.z);
            f.walker.vel = (at - from) / STEP;
            f.walker.at = at;
            f.walker.yaw = spot.yaw - ((p.side - was) / STEP).atan2(p.speed.max(3.0));
            f.walker.grounded = true;
            if track.pad(at).is_some() && p.speed > 5.0 {
                p.boost = 0.9;
            }
            // Pare-chocs contre pare-chocs, ou pare-chocs contre fond de culotte.
            let right = vec3(-spot.yaw.cos(), 0.0, spot.yaw.sin());
            for (id, q, rides, up) in &crowd {
                let d = *q - at;
                if d.y.abs() > 1.0 || flat(d).length() > 1.35 {
                    continue;
                }
                if *rides {
                    p.slide = (p.slide - right.dot(d).signum() * 26.0 * STEP).clamp(-4.0, 4.0);
                    p.speed *= 1.0 - 0.4 * STEP;
                } else if *up && p.speed > 4.0 {
                    struck.push((*id, *q, f.walker.vel * 0.75 + Vec3::Y * (3.4 + p.speed * 0.16)));
                }
            }
        }
        for body in home {
            self.cross_line(body);
        }
        for (id, at, vel) in struck {
            self.fling(id, vel, 0.5, None);
            if let Some(p) = self.player_mut(id) {
                p.struck = now + 1.5;
            }
            self.tell(To::All, Event::Thud { at: at.to_array(), force: 0.8 });
        }
    }

    /// Les villageois au volant : où ils sont, et à quelle allure.
    pub(crate) fn racers(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.pilots.iter().map(|p| &self.folk[p.who as usize].walker).map(|w| (w.at, w.vel))
    }

    /// Le villageois qui conduit cet engin : où il est, et vers où il va.
    pub(crate) fn chauffeur(&self, body: BodyId) -> Option<(Vec3, f32)> {
        let who = self.pilots.iter().find(|p| p.kart == body)?.who;
        let w = &self.folk[who as usize].walker;
        Some((w.at, w.yaw))
    }
}
