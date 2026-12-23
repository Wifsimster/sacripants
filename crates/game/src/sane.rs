//! Ce que l'hôte envoie est affiché tel quel chez les autres. Un hôte trafiqué ne doit pas pouvoir y planter le jeu :
//! nombres absurdes, textes sans fin et numéros inventés s'arrêtent ici.

use world::signs::signs;

use crate::*;

fn short(s: &str) -> bool {
    s.len() < 1200
}
fn point(p: &[f32; 3]) -> bool {
    p.iter().all(|v| v.is_finite() && v.abs() < 1000.0)
}
fn within(v: f32, top: f32) -> bool {
    (0.0..=top).contains(&v)
}

impl Snap {
    pub fn sane(&self) -> bool {
        within(self.phase, 1.0) && self.poses.len() < 600
    }
}

impl ServerMsg {
    pub fn sane(&self) -> bool {
        match self {
            ServerMsg::Welcome { you, code } => (*you as usize) < MAX_PLAYERS && code.len() < 16,
            ServerMsg::State(s) => s.sane(),
            ServerMsg::Event(e) => e.sane(),
            ServerMsg::Refused(_) => true,
        }
    }
}

impl State {
    pub(crate) fn sane(&self) -> bool {
        let stage = match &self.stage {
            Stage::Ceremony(c) => {
                c.ranking.len() <= MAX_PLAYERS && c.awards.len() < 40 && c.awards.iter().all(|a| short(&a.title) && short(&a.why))
            }
            _ => true,
        };
        let flash = self.flash.as_ref().is_none_or(|f| {
            let lists = f.scores.len() <= MAX_PLAYERS && f.order.len() <= 2 * MAX_PLAYERS;
            short(&f.title) && short(&f.text) && lists && f.target.as_ref().is_none_or(point)
        });
        let f = &self.fixtures;
        let drawn = |s: &u8| (*s as usize) < signs().len();
        let far = |to: Call| !matches!(to, Call::Ring(3..));
        let ring = match f.ring {
            Ring::Shut => true,
            Ring::Dialing { from, to, signs, .. } => from < 2 && far(to) && signs.iter().all(drawn),
            Ring::Open { from, to, .. } => from < 2 && far(to),
        };
        stage
            && flash
            && ring
            && f.address.iter().chain(&f.far).chain(f.codes.as_flattened()).all(drawn)
            && self.players.len() <= MAX_PLAYERS
            && self.players.iter().all(|p| (p.id as usize) < MAX_PLAYERS && short(&p.name) && p.line.is_none_or(|l| point(&l.at)))
            && self.players.iter().all(|p| p.bag.len() <= BAG && p.trunk <= prizes::ALL)
            && self.folk.len() <= Who::ALL.len()
            && self.props.len() < 500
            // Un chat, c'est trente-sept pièces à dessiner : pas une armée.
            && self.props.iter().filter(|p| p.item.cat()).count() <= cat::MOST
            && self.props.iter().filter_map(|p| p.fish).chain(self.best_fish.map(|b| b.1)).all(Fish::sane)
            && self.players.iter().flat_map(|p| &p.bag).filter_map(|m| m.fish).all(Fish::sane)
            && self.fixtures.wheel.sane()
            && self.fixtures.radio <= radio::OWN
            && self.fixtures.deck.is_some() == (self.fixtures.radio == radio::OWN)
            && self.fixtures.deck.as_ref().is_none_or(|d| (d.who as usize) < MAX_PLAYERS && tidy_title(&d.title) == d.title)
            && (self.fixtures.order as usize) < FISH.len()
            && self.fixtures.scenes.len() <= eggs::Egg::ALL.len()
            && self.fixtures.scenes.iter().all(|s| point(&s.at) && (s.who as usize) < MAX_PLAYERS && s.step < s.egg.steps())
            && self.fixtures.eaten.len() < 1000
            && self.fixtures.castles.len() <= holidays::MOST_CASTLES
            && self.fixtures.castles.iter().all(|c| point(&c.at) && c.yaw.is_finite() && (1..=Castle::DONE).contains(&c.stage))
            && self.race.into_iter().chain(self.lap).all(|r| r.1.is_finite())
            && self.records.len() <= records::TOP * arcade::Feat::ALL.len()
            && self.records.iter().all(Record::sane)
    }
}

impl Event {
    pub(crate) fn sane(&self) -> bool {
        match self {
            Event::Splat { at, .. }
            | Event::Honk { at, .. }
            | Event::Toot { at, .. }
            | Event::Snore { at }
            | Event::Vworp { at }
            | Event::Goal { at }
            | Event::Punch { at, .. }
            | Event::Burst { at, .. }
            | Event::Cross { at }
            | Event::Ufo { at }
            | Event::Sneeze { at }
            | Event::Rocket { at, .. }
            | Event::Pet { at }
            | Event::Dig { at, .. }
            | Event::Sand { at, .. }
            | Event::Plop { at }
            | Event::Slap { at, .. } => point(at),
            Event::Thud { at, force } | Event::Splash { at, force } => point(at) && within(*force, 4.0),
            Event::Shout { at, text } => point(at) && short(text),
            Event::Shot { from, vel, .. } => point(from) && point(vel),
            Event::Launch { vel, loose, .. } => point(vel) && within(*loose, 60.0),
            Event::Stun { seconds, .. } => within(*seconds, 60.0),
            Event::Lap { time, .. } => within(*time, 600.0),
            Event::Bong { ring, .. } | Event::Vortex { ring } => *ring < 3,
            Event::Teleport { at, yaw, .. } => point(at) && yaw.is_finite() && yaw.abs() < 100.0,
            Event::Say { text, .. } | Event::Notice(text) | Event::Points { why: text, .. } => short(text),
            Event::Record { game, points, .. } => arcade::Feat::from_u8(*game).is_some_and(|f| f.sane(*points)),
            Event::Mail { text, .. } => text.chars().count() <= records::MAIL,
            Event::Chat { player, text } => (*player as usize) < MAX_PLAYERS && short(text) && talk::tidy_line(text) == *text,
            Event::Read { title, text } => short(title) && short(text),
            Event::Told { answer, why, .. } => short(answer) && short(why),
            Event::Catch { fish, .. } | Event::Hooked { fish, .. } => fish.sane(),
            Event::Secret { k, .. } => (*k as usize) < secrets::SECRETS.len(),
            Event::Reels { k, line, stake, .. } => {
                MACHINES.get(*k as usize).is_some_and(|m| line.is_none_or(|l| (l as usize) < m.pays.len())) && stake.sane()
            }
            Event::Won { prize, .. } => (*prize as usize) < PRIZES.len(),
            Event::Tilt { k, .. } => (*k as usize) < MACHINES.len(),
            Event::FlashOver { ranking, order, text, .. } => ranking.len() <= MAX_PLAYERS && order.len() <= 2 * MAX_PLAYERS && short(text),
            Event::Ask(a) => {
                let big = a.big.as_deref().is_none_or(short);
                let options = a.options.len() <= 12 && a.options.iter().all(|o| short(o));
                short(&a.title) && short(&a.text) && big && options && within(a.seconds, 600.0)
            }
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rigged_host_is_not_believed() {
        let event = |e: Event| ServerMsg::Event(e).sane();
        assert!(event(Event::Thud { at: [1.0, 2.0, 3.0], force: 1.0 }));
        assert!(!event(Event::Thud { at: [1.0, 2.0, 3.0], force: 1e30 }));
        assert!(!event(Event::Splash { at: [f32::NAN, 2.0, 3.0], force: 0.5 }));
        assert!(!event(Event::Teleport { player: 0, at: [0.0, f32::INFINITY, 0.0], yaw: 0.0 }));
        assert!(!event(Event::Notice("a".repeat(5000))));
        assert!(!event(Event::Secret { player: 0, k: 250, points: 0 }));
        for (k, cm) in [(250, 20), (3, 65535)] {
            assert!(!event(Event::Hooked { fish: Fish { k, cm }, seed: 0 }));
        }
        assert!(!Snap { phase: f32::NAN, ..Snap::default() }.sane());
        assert!(!ServerMsg::Welcome { you: 200, code: "ABC234".into() }.sane());
        let mut state = Game::new(std::sync::Arc::new(world::Island::new()), 1).state();
        assert!(state.sane());
        let mut rigged = state.clone();
        rigged.best_fish = Some((0, Fish { k: 3, cm: 65535 }));
        assert!(!rigged.sane());
        let mut rigged = state.clone();
        let cat = rigged.props.iter().find(|p| p.item.cat()).unwrap().clone();
        rigged.props.extend(std::iter::repeat_n(cat, 40));
        assert!(!rigged.sane());
        let mut rigged = state.clone();
        rigged.records.push(Record { game: 0, points: 10, tag: "PAS TROIS".into(), name: "Moi".into() });
        assert!(!rigged.sane());
        assert!(!event(Event::Record { player: 0, game: 200, points: 10 }));
        assert!(!event(Event::Mail { player: 0, text: "a".repeat(200) }));
        assert!(!event(Event::Bong { ring: 7, flesh: true }));
        for ring in [
            Ring::Open { since: 0, from: 0, to: Call::Ring(9) },
            Ring::Open { since: 0, from: 2, to: Call::Nobody },
            Ring::Dialing { since: 0, from: 0, to: Call::Nobody, signs: [99; 7] },
        ] {
            let mut rigged = state.clone();
            rigged.fixtures.ring = ring;
            assert!(!rigged.sane(), "{ring:?}");
        }
        for (radio, deck) in [(250, None), (radio::OWN, None), (1, Some((0, "Ma chanson"))), (radio::OWN, Some((0, "a\nb")))] {
            let mut rigged = state.clone();
            (rigged.fixtures.radio, rigged.fixtures.deck) = (radio, deck.map(|(who, title)| Deck { who, title: title.into() }));
            assert!(!rigged.sane(), "{radio}");
            rigged.fixtures = Fixtures { radio: radio::OWN, deck: Some(Deck { who: 7, title: "Ma chanson".into() }), ..rigged.fixtures };
            assert!(rigged.sane());
        }
        state.fixtures.address[0] = 200;
        assert!(!state.sane());
    }
}
