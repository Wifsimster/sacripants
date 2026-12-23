//! La partie vue d'ici : la liaison, le dernier état reçu, et où est chacun à cet instant.

use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use game::{Act, BodyId, Event, FOLK, Mood, Motion, PlayerId, PlayerInfo, Pose, STEP, ServerMsg, Snap, Stage, Stance, State};
use net::{Code, Down, Link, Mouth, Profile, Reach, Status, Voices};

use crate::look::{Hour, Land};
use crate::settings::Settings;

/// On montre le monde avec ce retard, en pas de l'hôte : de quoi toujours avoir deux positions à relier.
const LATE: f64 = 4.0;

/// Un événement de la partie, pour qui veut réagir.
#[derive(Message, Clone)]
pub struct Heard(pub Event);

/// Un corps, tel qu'il faut le montrer à cet instant.
#[derive(Clone, Copy)]
pub struct Placed {
    pub at: Vec3,
    pub turn: Quat,
    pub stance: Stance,
    /// Ce que fait un chat.
    pub mood: Mood,
    pub pace: f32,
}

impl From<&Pose> for Placed {
    fn from(p: &Pose) -> Self {
        Self { at: p.at(), turn: p.turn(), stance: p.stance(), mood: p.mood(), pace: p.pace() }
    }
}

impl Placed {
    pub fn yaw(&self) -> f32 {
        let f = self.turn * Vec3::Z;
        f.x.atan2(f.z)
    }
}

/// Les dernières positions reçues d'un corps.
#[derive(Default)]
struct Track(VecDeque<(u32, Pose)>);

impl Track {
    fn add(&mut self, tick: u32, pose: Pose) {
        // Un instantané arrivé dans le désordre ne sert plus à rien.
        if self.0.back().is_some_and(|b| b.0 >= tick) {
            return;
        }
        self.0.push_back((tick, pose));
        if self.0.len() > 8 {
            self.0.pop_front();
        }
    }
    fn at(&self, now: f64) -> Option<Placed> {
        let next = self.0.iter().position(|(t, _)| f64::from(*t) > now);
        let k = match next {
            Some(0) => return Some((&self.0[0].1).into()),
            None => return self.0.back().map(|(_, p)| p.into()),
            Some(k) => k,
        };
        let ((ta, a), (tb, b)) = (&self.0[k - 1], &self.0[k]);
        // Au repos, un corps n'envoie presque rien : son départ date d'à peine avant sa première nouvelle.
        let ta = (*ta).max(tb.saturating_sub(4));
        let f = ((now - f64::from(ta)) as f32 / (tb - ta) as f32).clamp(0.0, 1.0);
        let (a, b) = (Placed::from(a), Placed::from(b));
        if a.at.distance(b.at) > 5.0 {
            return Some(if f < 0.5 { a } else { b });
        }
        Some(Placed { at: a.at.lerp(b.at, f), turn: a.turn.slerp(b.turn, f), pace: a.pace + (b.pace - a.pace) * f, ..b })
    }
}

#[derive(Resource, Default)]
pub struct Party {
    link: Option<Link>,
    /// On est chez soi : on peut lancer la journée.
    pub host: bool,
    pub me: PlayerId,
    pub code: String,
    pub status: Option<Status>,
    pub state: Option<State>,
    /// Change à chaque nouvel état : évite de comparer les états entre eux.
    pub turn: u32,
    /// Combien de fois l'hôte nous a accueillis : une de plus à chaque retour de coupure.
    pub greeted: u32,
    /// L'instant montré, en pas de l'hôte. En `f64` : après quelques heures, un `f32` n'avance plus que par à-coups.
    pub now: f64,
    phase: f32,
    tracks: HashMap<BodyId, Track>,
    /// Pourquoi la partie s'est arrêtée, pour le menu.
    pub lost: Option<String>,
}

impl Party {
    fn open(link: Link, host: bool) -> Self {
        Self { link: Some(link), host, ..default() }
    }
    pub fn host(set: &Settings, land: &Land) -> Self {
        Self::open(net::host(profile(set), reach(set), land.0.clone()), true)
    }
    pub fn join(set: &Settings, code: Code) -> Self {
        Self::open(net::join(profile(set), reach(set), code), false)
    }
    /// Une liaison existe, même si l'on n'est pas encore entré.
    pub fn on(&self) -> bool {
        self.link.is_some()
    }
    pub fn ready(&self) -> bool {
        self.me().is_some()
    }
    pub fn act(&self, act: Act) {
        if let Some(l) = &self.link {
            l.act(act);
        }
    }
    pub fn motion(&self, m: Motion) {
        if let Some(l) = &self.link {
            l.motion(m);
        }
    }
    /// De quoi parler aux autres, et de quoi les entendre.
    pub fn mouth(&self) -> Option<Mouth> {
        self.link.as_ref().map(Link::mouth)
    }
    pub fn voices(&self) -> Option<Voices> {
        self.link.as_ref().map(Link::voices)
    }
    /// La musique que l'on passe à l'autoradio, la nôtre comprise.
    pub fn tunes(&self) -> Option<Voices> {
        self.link.as_ref().map(Link::tunes)
    }
    pub fn me(&self) -> Option<&PlayerInfo> {
        self.state.as_ref()?.player(self.me)
    }
    pub fn at(&self, id: BodyId) -> Option<Placed> {
        self.tracks.get(&id)?.at(self.now)
    }
    /// Secondes écoulées depuis ce pas de l'hôte.
    pub fn since(&self, tick: u32) -> f32 {
        (self.now - f64::from(tick)) as f32 * STEP
    }
    /// Le temps de l'hôte, en secondes : ce qui tourne tout seul est au même point chez tout le monde.
    pub fn clock(&self) -> f64 {
        self.now * f64::from(STEP)
    }
    pub fn stage(&self) -> Option<&Stage> {
        self.state.as_ref().map(|s| &s.stage)
    }
    /// L'heure de la partie, de 0 à 1.
    pub fn phase(&self) -> f32 {
        self.phase
    }
    pub fn name(&self, id: PlayerId) -> &str {
        self.state.as_ref().and_then(|s| s.player(id)).map_or("…", |p| p.name.as_str())
    }

    fn snap(&mut self, s: Snap) {
        let want = f64::from(s.tick) - LATE;
        let gap = want - self.now;
        // Un petit écart se rattrape en douceur, un grand d'un coup.
        self.now = if gap.abs() > 14.0 { want } else { self.now + gap * 0.08 };
        self.phase = s.phase;
        for p in s.poses {
            self.tracks.entry(p.id).or_default().add(s.tick, p);
        }
    }
}

fn profile(set: &Settings) -> Profile {
    Profile { name: set.name.clone(), looks: set.looks, token: set.token }
}

fn reach(set: &Settings) -> Reach {
    Reach::from_relay(&set.relay).unwrap_or_else(|| {
        warn!("relais illisible dans les réglages : {}", set.relay);
        Reach::World
    })
}

pub struct PartyPlugin;

impl Plugin for PartyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Party>().add_message::<Heard>().add_systems(PreUpdate, poll).add_systems(Update, daylight);
    }
}

fn poll(time: Res<Time<Real>>, mut party: ResMut<Party>, mut heard: MessageWriter<Heard>) {
    let party = &mut *party;
    let Some(mut link) = party.link.take() else { return };
    party.now += time.delta_secs_f64() / f64::from(STEP);
    let mut over = None;
    // Un hôte trop bavard ne fige pas l'image : la suite attendra la prochaine.
    for _ in 0..600 {
        let Some(down) = link.poll() else { break };
        match down {
            Down::Status(Status::Lost(why)) => over = Some(why),
            Down::Status(s) => {
                info!("liaison : {}", format!("{s:?}").split([' ', '(', '{']).next().unwrap_or(""));
                party.status = Some(s);
            }
            Down::Msg(ServerMsg::Welcome { you, code }) => (party.me, party.code, party.greeted) = (you, code, party.greeted + 1),
            Down::Msg(ServerMsg::State(s)) => {
                // Ce qui n'existe plus n'est plus nulle part, et ce que l'on porte n'est plus là où on l'a pris.
                // Une nouvelle journée renumérote tous les objets.
                let fresh = party.state.as_ref().is_none_or(|was| std::mem::discriminant(&was.stage) != std::mem::discriminant(&s.stage));
                party.tracks.retain(|id, _| *id < game::PROPS || (!fresh && s.prop(*id).is_some() && s.holder(*id).is_none()));
                party.state = Some(*s);
                party.turn = party.turn.wrapping_add(1);
            }
            Down::Msg(ServerMsg::Event(e)) => {
                if let Event::Teleport { player, .. } = &e {
                    // Pas de glissade d'un endroit à l'autre.
                    party.tracks.remove(&(*player as BodyId));
                }
                debug!("{e:?}");
                if let Some(s) = &mut party.state {
                    foresee(s, &e);
                }
                heard.write(Heard(e));
            }
            Down::Msg(ServerMsg::Refused(r)) => over = Some(r.text().into()),
            Down::Snap(s) => party.snap(s),
        }
    }
    match over {
        None => party.link = Some(link),
        Some(why) => *party = Party { lost: Some(why), ..default() },
    }
}

/// Un événement devance l'état suivant : qui vient d'être lancé n'est déjà plus dans les bras de personne.
/// Sans cela, on resterait un instant accroché au porteur, et l'élan serait perdu.
fn foresee(state: &mut State, e: &Event) {
    if let Event::Launch { player, .. } | Event::Teleport { player, .. } = e {
        for p in &mut state.players {
            if p.id == *player {
                (p.by, p.seat, p.ride) = (None, None, None);
            } else if p.carry == Some(*player) {
                p.carry = None;
            }
        }
    }
}

/// Le soleil suit l'heure de la partie, sans jamais sauter. Une scène qui lui impose la sienne passe avant, à chaque image.
pub fn daylight(time: Res<Time>, party: Res<Party>, mut hour: ResMut<Hour>) {
    if let Some(phase) = hour.staged.take() {
        hour.phase = phase;
        return;
    }
    let Some(state) = party.state.as_ref() else { return };
    // L'arrivée du dragon plonge l'île dans la nuit.
    let want = if state.fixtures.dragon { 0.8 } else { party.phase };
    let gap = want - hour.phase;
    if gap.abs() > 0.5 {
        hour.phase = want;
    } else if gap != 0.0 {
        hour.phase += gap * (1.0 - (-1.6 * time.delta_secs()).exp());
    }
}

/// Les numéros des villageois dans les instantanés.
pub fn folk(id: BodyId) -> Option<game::Who> {
    (FOLK..game::PROPS).contains(&id).then(|| game::Who::from_u8((id - FOLK) as u8)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(list: &[(u32, f32)]) -> Track {
        let mut t = Track::default();
        for (tick, x) in list {
            t.add(*tick, Pose::new(1, vec3(*x, 0.0, 0.0), Quat::IDENTITY, Stance::Walk, 1.0));
        }
        t
    }

    #[test]
    fn positions_glide_from_one_to_the_next() {
        let t = track(&[(10, 0.0), (12, 1.0), (14, 2.0)]);
        assert!((t.at(11.0).unwrap().at.x - 0.5).abs() < 0.01);
        assert_eq!(t.at(99.0).unwrap().at.x, 2.0, "faute de nouvelles, on reste sur place");
        assert_eq!(t.at(1.0).unwrap().at.x, 0.0);
    }

    #[test]
    fn a_rested_body_does_not_crawl_and_a_teleport_does_not_slide() {
        let t = track(&[(10, 0.0), (90, 1.0)]);
        assert_eq!(t.at(80.0).unwrap().at.x, 0.0);
        assert!(t.at(88.0).unwrap().at.x > 0.2);
        let t = track(&[(10, 0.0), (12, 60.0)]);
        assert!([0.0, 60.0].contains(&t.at(11.2).unwrap().at.x));
    }

    #[test]
    fn the_thrown_leave_the_arms_at_once() {
        let mut game = game::Game::new(std::sync::Arc::new(world::Island::new()), 1);
        for id in 0..2 {
            game.join("Lila", default(), [id; 16]).unwrap();
        }
        let mut state = game.state();
        (state.players[0].carry, state.players[1].by) = (Some(1), Some(0));
        foresee(&mut state, &Event::Launch { player: 1, vel: [3.0, 5.0, 0.0], loose: 0.5 });
        assert_eq!((state.players[0].carry, state.players[1].by), (None, None));
    }

    #[test]
    fn late_news_is_ignored() {
        let mut t = track(&[(10, 0.0), (14, 1.0)]);
        t.add(12, Pose::new(1, vec3(9.0, 0.0, 0.0), Quat::IDENTITY, Stance::Walk, 1.0));
        assert_eq!(t.0.len(), 2);
    }
}
