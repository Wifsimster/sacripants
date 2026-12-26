//! Des journées entières jouées par des robots, et chaque grande mécanique jouée à la main.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use game::folk::Who;
use game::robot::{Ground, Robot};
use game::*;
use world::glam::{Vec3, Vec3Swizzles, vec3};
use world::{Island, lift};

fn island() -> Arc<Island> {
    static ONE: OnceLock<Arc<Island>> = OnceLock::new();
    ONE.get_or_init(|| Arc::new(Island::new())).clone()
}

/// Une partie que l'on mène du bout des doigts.
struct Table {
    g: Game,
    heard: Vec<(To, Event)>,
    at: Vec<Vec3>,
}

impl Table {
    fn new(players: usize) -> Self {
        let mut g = Game::new(island(), 7);
        for k in 0..players {
            assert_eq!(g.join(&format!("Test {k}"), Looks::default(), [k as u8; 16]), Ok(k as u8));
        }
        g.act(0, Act::Start(15));
        let mut t = Self { g, heard: vec![], at: vec![Vec3::ZERO; players] };
        t.wait(0.5);
        for k in 0..players {
            t.at[k] = t.g.player(k as u8).unwrap().at;
        }
        t
    }
    fn hear(&mut self) {
        for (to, e) in self.g.drain() {
            // Un client obéit aux téléportations.
            if let Event::Teleport { player, at, .. } = &e {
                self.at[*player as usize] = Vec3::from(*at);
            }
            self.heard.push((to, e));
        }
    }
    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / STEP) as usize {
            self.hear();
            for k in 0..self.at.len() {
                let p = self.g.player(k as u8).unwrap();
                let m = Motion { at: self.at[k].to_array(), yaw: p.yaw, stance: Stance::Stand as u8, ..Default::default() };
                if p.info.by.is_none() {
                    self.g.motion(k as u8, m);
                }
            }
            self.g.step();
        }
        self.hear();
    }
    fn go(&mut self, id: u8, at: Vec3) {
        self.at[id as usize] = at;
        self.wait(0.5);
        self.at[id as usize] = at;
        self.wait(0.05);
    }
    fn place(&mut self, id: u8, place: Place) {
        let (at, _) = Places::new(&island()).at(place, &island(), self.g.fix.phone).unwrap();
        self.go(id, at + vec3(0.9, 0.3, 0.0));
        self.g.act(id, Act::Use(place));
        self.hear();
    }
    fn item(&self, item: Item) -> (BodyId, Vec3) {
        let s = self.g.state();
        let id = s.props.iter().find(|p| p.item == item && s.holder(p.id).is_none()).unwrap_or_else(|| panic!("pas de {item:?}")).id;
        (id, self.g.whereabouts(id).unwrap())
    }
    fn grab(&mut self, id: u8, item: Item) -> BodyId {
        // Sonné par un villageois en colère, on s'y reprend à plusieurs fois.
        for _ in 0..4 {
            let (prop, at) = self.item(item);
            self.go(id, at + vec3(0.6, -0.2, 0.0));
            self.g.act(id, Act::Grab(prop));
            if self.info(id).hold == Some(prop) {
                return prop;
            }
            self.wait(2.0);
        }
        panic!("{item:?} ne se laisse pas prendre : {:?}", self.info(id));
    }
    fn info(&self, id: u8) -> PlayerInfo {
        self.g.player(id).unwrap().info.clone()
    }
    fn did(&self, id: u8, prank: Prank) -> bool {
        self.info(id).pranks & prank.bit() != 0
    }
    fn found(&self, id: u8, k: usize) -> bool {
        self.info(id).secrets & (1 << k) != 0
    }
}

#[test]
fn the_ring_opens_with_six_signs_and_leads_to_the_cave() {
    let mut t = Table::new(1);
    let address = t.g.fix.address;
    let mut sorted = address.to_vec();
    sorted.sort();
    sorted.dedup();
    assert!(sorted.len() == 6 && !sorted.contains(&0));
    // Une mauvaise adresse ne donne rien.
    let desk = island().spot("pupitre0").at + vec3(0.0, 0.0, 1.0);
    t.go(0, desk);
    t.g.act(0, Act::Dial { desk: 0, signs: [1, 2, 3, 4, 5, 6, 7] });
    assert!(matches!(t.g.fix.ring, Ring::Dialing { to: Call::Nobody, .. }));
    t.wait(Ring::DIAL + 0.2);
    assert_eq!(t.g.fix.ring, Ring::Shut);
    for k in 0..6 {
        t.place(0, Place::Sign(k));
    }
    assert_eq!(t.g.fix.signs, 0b11_1111);
    let mut signs = [0; 7];
    signs[..6].copy_from_slice(&address);
    t.go(0, desk);
    let before = t.info(0).score;
    t.g.act(0, Act::Dial { desk: 0, signs });
    t.wait(Ring::DIAL + 0.2);
    assert!(matches!(t.g.fix.ring, Ring::Open { to: Call::Ring(1), .. }));
    assert_eq!(t.g.fix.known, [true, false]);
    assert!(t.info(0).score >= before + 400);
    // L'iris de la grotte est fermé : BONG.
    let ring = island().spot("anneauA");
    t.g.fix.iris[1] = true;
    t.go(0, ring.local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(0));
    assert_eq!(t.info(0).fx, Some(Fx::Afar), "entre deux anneaux, on n'est nulle part");
    t.wait(Ring::TRIP + 0.1);
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Bong { ring: 1, flesh: true })) && t.at[0].y > -10.0);
    t.g.fix.iris[1] = false;
    t.wait(2.0);
    t.go(0, ring.local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(0));
    t.wait(Ring::TRIP + 0.1);
    assert_eq!(t.info(0).fx, Some(Fx::Frost), "il faisait froid");
    assert!(t.at[0].y < -50.0, "on devrait être dans la grotte, pas à {:?}", t.at[0]);
    assert!(t.found(0, secret::RING_A));
    t.wait(0.5);
    let purse = t.info(0).purse;
    t.place(0, Place::Hoard);
    assert_eq!(t.info(0).purse, purse + 5);
    t.place(0, Place::Star(4));
    assert_eq!(t.g.fix.stars, 1 << 4);
    t.place(0, Place::Rope);
    assert!(t.at[0].distance(island().spot("puits").at) < 4.0, "la corde mène au puits");
}

/// L'anneau ouvert de la plage à la grotte, sans attendre.
fn wide_open(t: &mut Table) {
    t.g.fix.ring = Ring::Open { since: t.g.tick, from: 0, to: Call::Ring(1) };
}

/// Une adresse, terminée par le point d'origine.
fn address(six: [u8; 6]) -> [u8; 7] {
    std::array::from_fn(|k| six.get(k).copied().unwrap_or(world::signs::HOME))
}

/// Ce que l'on a entendu crier ou dire, à la suite.
fn lines(t: &Table) -> String {
    let said = t.heard.iter().filter_map(|e| match &e.1 {
        Event::Say { text, .. } | Event::Shout { text, .. } => Some(text.as_str()),
        _ => None,
    });
    said.collect::<Vec<_>>().join("\n")
}

#[test]
fn a_thrown_sheep_goes_through() {
    let mut t = Table::new(1);
    wide_open(&mut t);
    let ring = island().spot("anneauA");
    let sheep = t.grab(0, Item::Sheep);
    // Lancé vers l'anneau, depuis le devant.
    t.go(0, ring.local(0.0, 0.5, 2.5));
    let dir = -ring.ahead();
    t.g.act(0, Act::Throw { dir: [dir.x, 0.12, dir.z], power: 0.6 });
    t.wait(1.2);
    let at = t.g.whereabouts(sheep).unwrap();
    assert!(at.y < -40.0, "le mouton est resté sur la plage, en {at:?}");
}

#[test]
fn what_is_thrown_keeps_its_speed_and_an_iris_stops_it() {
    let mut t = Table::new(1);
    let ring = island().spot("anneauA");
    let dir = -ring.ahead();
    let toss = |t: &mut Table| {
        let gnome = t.grab(0, Item::Gnome);
        t.go(0, ring.local(0.0, 0.5, 4.0));
        t.g.act(0, Act::Throw { dir: [dir.x, 0.2, dir.z], power: 1.0 });
        // Sa plus grande enjambée, avant et après le passage.
        let (mut was, mut fast) = (t.g.whereabouts(gnome).unwrap(), [0.0_f32; 2]);
        for _ in 0..40 {
            t.wait(STEP * 1.5);
            let at = t.g.whereabouts(gnome).unwrap();
            let side = usize::from(at.y < -40.0);
            if at.distance(was) < 3.0 {
                fast[side] = fast[side].max(at.xz().distance(was.xz()) / STEP);
            }
            was = at;
        }
        (was, fast)
    };
    t.g.fix.iris[0] = true;
    wide_open(&mut t);
    t.heard.clear();
    let (at, _) = toss(&mut t);
    assert!((at - ring.at).dot(ring.ahead()) > 0.0 && at.y > -5.0, "l'iris l'a laissé passer : {at}");
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Bong { ring: 0, flesh: false })), "et sans faire toc");
    t.g.fix.iris[0] = false;
    // Et si c'est celui d'en face, cela revient d'où c'était parti.
    t.g.fix.iris[1] = true;
    t.heard.clear();
    let (at, _) = toss(&mut t);
    assert!((at - ring.at).dot(ring.ahead()) > 0.0 && at.y > -5.0 && at.distance(ring.at) < 20.0, "perdu en route : {at}");
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Bong { ring: 1, flesh: false })), "et sans faire toc en face");
    t.g.fix.iris[1] = false;
    wide_open(&mut t);
    t.wait(0.1);
    let (at, [before, after]) = toss(&mut t);
    assert!(at.y < -40.0, "resté en {at}");
    assert!(after > before * 0.5 && before > 5.0, "parti à {before} m/s, ressorti à {after}");
}

#[test]
fn the_second_address_pays_for_itself_and_hides_a_room() {
    let mut t = Table::new(2);
    let desk = island().spot("pupitre0").at + vec3(0.0, 0.0, 1.0);
    // Les bons signes dans le désordre ne mènent nulle part, pas même à une poule.
    let mut mixed = address(t.g.fix.far);
    mixed.swap(0, 5);
    t.go(0, desk);
    t.g.act(0, Act::Dial { desk: 0, signs: mixed });
    assert!(matches!(t.g.fix.ring, Ring::Dialing { to: Call::Nobody, .. }));
    t.g.fix.ring = Ring::Shut;
    let far = address(t.g.fix.far);
    let before = [t.info(0).score, t.info(1).score];
    t.g.act(0, Act::Dial { desk: 0, signs: far });
    t.wait(Ring::DIAL + 0.2);
    assert_eq!(t.g.fix.known, [false, true], "la première adresse, personne ne l'a trouvée");
    assert_eq!([t.info(0).score, t.info(1).score], [before[0] + 400, before[1] + 120]);
    assert!(!t.found(0, secret::RING_A));
    t.go(0, island().spot("anneauA").local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(0));
    t.wait(Ring::TRIP + 0.1);
    assert!(t.at[0].distance(world::island::ROOM) < 6.0, "on devrait être dans la pièce, pas en {}", t.at[0]);
    t.place(0, Place::Ledger);
    let read = t.heard.iter().rev().find_map(|e| if let Event::Read { text, .. } = &e.1 { Some(text.clone()) } else { None });
    assert!(read.unwrap().contains("Test 0"), "le livre d'or oublie quelqu'un");
    let dot = t.grab(0, Item::Dot);
    // L'anneau s'est refermé : il reste une sortie, et le point est du voyage.
    t.g.fix.ring = Ring::Shut;
    t.go(0, island().spot("anneauC").local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(2));
    t.wait(Ring::TRIP + 0.1);
    assert!(t.at[0].distance(island().spot("puits").at) < 4.0, "sorti en {}", t.at[0]);
    assert_eq!(t.info(0).hold, Some(dot));
    // Il a sa vie : on le suit jusqu'à ce qu'il s'arrête.
    let before = t.info(0).score;
    for _ in 0..40 {
        let mayor = t.g.whereabouts(Who::Mayor.body()).unwrap();
        t.go(0, mayor + vec3(1.0, 0.2, 0.0));
        t.g.act(0, Act::Talk(Who::Mayor.body()));
        if t.info(0).hold.is_none() {
            break;
        }
    }
    assert_eq!((t.info(0).score, t.info(0).hold), (before + 250, None), "le maire tient son point final");
}

#[test]
fn a_wrong_number_opens_on_something_else() {
    let mut t = Table::new(1);
    let desk = island().spot("pupitre0").at + vec3(0.0, 0.0, 1.0);
    let hens = |t: &Table| t.g.state().props.iter().filter(|p| p.item == Item::Hen).count();
    let mut met = vec![];
    for k in 1..=20 {
        t.go(0, desk);
        let signs = [k, k + 1, k + 2, k + 3, k + 4, k + 5, 0];
        t.g.act(0, Act::Dial { desk: 0, signs });
        let Ring::Dialing { to, .. } = t.g.fix.ring else { panic!("rien ne se compose") };
        let Call::Wrong(what) = to else {
            t.g.fix.ring = Ring::Shut;
            continue;
        };
        if met.contains(&what) {
            t.g.fix.ring = Ring::Shut;
            continue;
        }
        met.push(what);
        let (flock, from) = (hens(&t), t.heard.len());
        t.wait(Ring::DIAL + 0.5);
        assert_eq!(t.g.fix.scenes.len(), 1, "{what:?}");
        // On peut y entrer. On en ressort, au même endroit.
        t.go(0, island().spot("anneauA").local(0.0, 0.4, 0.2));
        t.g.act(0, Act::Cross(0));
        t.wait(Ring::TRIP + 0.2);
        assert!(t.at[0].distance(island().spot("anneauA").at) < 4.0, "{what:?} : on est en {}", t.at[0]);
        t.wait(9.0);
        assert!(t.g.fix.ring == Ring::Shut && t.g.fix.scenes.is_empty(), "{what:?} ne raccroche pas");
        assert_eq!(hens(&t), flock + usize::from(what == Wrong::Hen));
        assert!(t.heard[from..].iter().any(|e| matches!(e.1, Event::Shout { .. })), "{what:?} n'a rien dit");
    }
    assert_eq!(met.len(), 3, "{met:?}");
    assert_eq!((t.g.fix.known, t.found(0, secret::RING_A)), ([false; 2], false));
}

#[test]
fn an_iris_opens_from_afar_with_its_code() {
    let mut t = Table::new(2);
    let desk = |k: u8| Places::new(&island()).at(Place::Desk(k), &island(), 0).unwrap().0 + vec3(0.6, 0.0, 0.6);
    t.go(1, desk(1));
    t.g.act(1, Act::Use(Place::Iris(1)));
    assert_eq!(t.g.fix.iris, [false, true]);
    let code = t.g.fix.codes[1];
    t.go(0, desk(0));
    // Anneau fermé, le code n'arrive nulle part.
    t.g.act(0, Act::Code { desk: 0, signs: code });
    assert!(t.g.fix.iris[1]);
    wide_open(&mut t);
    let offers = |t: &Table| {
        let state = t.g.state();
        let (island, places) = (island(), Places::new(&island()));
        let bodies = |id| t.g.whereabouts(id);
        let view = View { island: &island, places: &places, state: &state, me: 0, at: t.at[0], yaw: 0.0, now: 0.0, bodies: &bodies };
        offers(&view).into_iter().map(|o| o.label).collect::<Vec<_>>()
    };
    assert!(offers(&t).iter().any(|o| o.contains("le code")), "{:?}", offers(&t));
    t.g.act(0, Act::Code { desk: 0, signs: [code[0], code[1], code[2] % 38 + 1] });
    assert!(t.g.fix.iris[1], "un code faux ne doit rien ouvrir");
    let before = t.info(0).score;
    t.g.act(0, Act::Code { desk: 0, signs: code });
    assert!(!t.g.fix.iris[1] && t.info(0).score == before + 80);
    assert!(!offers(&t).iter().any(|o| o.contains("le code")));
}

#[test]
fn the_postman_knocks_on_a_shut_iris() {
    use game::eggs::{Egg, ring};
    let knock = |t: &Table| t.g.fix.scenes.iter().any(|s| s.egg == Egg::Ring && s.step == ring::KNOCK);
    let long = world::whispers::raps(ring::word()).last().copied().unwrap();
    let mut t = Table::new(1);
    t.go(0, island().spot("anneauA").local(0.0, 0.4, 6.0));
    t.g.fix.iris[0] = true;
    wide_open(&mut t);
    t.wait(2.0);
    assert!(knock(&t), "personne ne frappe");
    // Il frappe jusqu'au bout, puis se lasse.
    t.wait(long);
    assert!(knock(&t), "il s'arrête avant la fin du mot");
    t.wait(3.0);
    assert!(!knock(&t) && lines(&t).contains("avis de passage"));
    // La fois d'après, l'iris ne se ferme qu'au dernier moment : le mot passe quand même en entier. Puis on lui ouvre.
    t.wait(45.0);
    t.g.fix.iris[0] = false;
    wide_open(&mut t);
    t.wait(24.0);
    t.g.fix.iris[0] = true;
    t.wait(2.0 + long);
    assert!(knock(&t), "le passage s'est refermé au milieu du mot");
    t.g.fix.iris[0] = false;
    t.wait(0.2);
    assert!(!knock(&t) && lines(&t).contains("Ah, quand même"));
    // Personne derrière la porte : il ne se dérange pas.
    t.wait(45.0);
    t.g.fix.iris[0] = true;
    t.go(0, vec3(0.0, 1.0, 9.0));
    wide_open(&mut t);
    t.wait(4.0);
    assert!(!knock(&t));
}

#[test]
fn celestine_counts_the_chevrons() {
    let mut t = Table::new(1);
    let desk = island().spot("pupitre0").at + vec3(0.0, 0.0, 1.0);
    t.go(0, desk);
    t.g.act(0, Act::Dial { desk: 0, signs: address(t.g.fix.address) });
    t.heard.clear();
    t.wait(Ring::DIAL - 0.2);
    let hers = t.heard.iter().filter(|e| matches!(e.1, Event::Say { who, .. } if who == Who::Celestine.body())).count();
    assert_eq!(hers, 7, "{}", lines(&t));
    let near = t.g.whereabouts(Who::Celestine.body()).unwrap().distance(island().spot("anneauA").at);
    assert!((4.0..13.0).contains(&near), "elle compte à {near} m de l'anneau");
    t.wait(4.0);
    assert!(lines(&t).contains("Pardon. Chut."));
}

#[test]
fn nobody_stays_between_two_rings() {
    let mut t = Table::new(2);
    let step_in = |t: &mut Table, id: u8| {
        wide_open(t);
        t.go(id, island().spot("anneauA").local(0.0, 0.4, 0.2));
        t.g.act(id, Act::Cross(0));
        t.wait(0.3);
        assert_eq!(t.info(id).fx, Some(Fx::Afar));
    };
    // Parti en route : il ne revient hanter personne.
    step_in(&mut t, 1);
    t.g.leave(1);
    t.wait(4.0);
    t.g.join("Test 1", Looks::default(), [1; 16]).unwrap();
    t.wait(0.2);
    assert_ne!(t.info(1).fx, Some(Fx::Afar));
    // La journée finit pendant le voyage : tout le monde est au rendez-vous, et l'anneau se tait.
    step_in(&mut t, 0);
    t.g.act(0, Act::Skip(1));
    assert_eq!((t.info(0).fx, t.g.fix.ring), (None, Ring::Shut));
    assert!(t.g.fix.scenes.is_empty());
    t.wait(3.0);
    assert!(t.at[0].y > -5.0, "emporté pendant la remise des prix, en {}", t.at[0]);
}

#[test]
fn whoever_is_between_two_rings_is_out_of_reach() {
    let mut t = Table::new(2);
    wide_open(&mut t);
    let ring = island().spot("anneauA");
    t.go(0, ring.local(0.0, 0.4, 0.2));
    t.go(1, ring.local(0.0, 0.4, 1.0));
    let dir = (-ring.ahead()).to_array();
    let touched = |t: &mut Table| {
        t.heard.clear();
        t.g.act(1, Act::Punch { dir });
        t.g.act(1, Act::Snowball { dir });
        t.g.act(1, Act::Grab(0));
        t.wait(0.3);
        t.info(0).by.is_some() || t.heard.iter().any(|e| matches!(e.1, Event::Launch { player: 0, .. }))
    };
    t.g.act(0, Act::Cross(0));
    assert!(!touched(&mut t), "on a touché quelqu'un qui n'est plus là");
    // Sans anneau, les mêmes gestes portent.
    t.wait(Ring::TRIP + 0.5);
    t.go(0, ring.local(0.0, 0.4, 0.2));
    t.go(1, ring.local(0.0, 0.4, 1.0));
    assert!(touched(&mut t));
}

#[test]
fn friends_do_not_land_in_one_another() {
    let mut t = Table::new(4);
    wide_open(&mut t);
    let ring = island().spot("anneauA");
    // Chacun passe, admire, et ne pense pas à laisser la place.
    for k in 0..4_u8 {
        t.go(k, ring.local(0.0, 0.4, 0.2));
        t.g.act(k, Act::Cross(0));
        t.wait(Ring::TRIP + 1.0);
    }
    let there = island().spot("anneauB").at;
    for k in 0..4 {
        assert!(t.at[k].distance(there) < 7.0, "le {k} est sorti en {}", t.at[k]);
        for j in 0..k {
            assert!((t.at[k] - t.at[j]).xz().length() > 0.6, "le {k} est sorti dans le {j}");
        }
    }
}

#[test]
fn a_flash_challenge_takes_travellers_back() {
    let mut t = Table::new(2);
    wide_open(&mut t);
    t.go(0, island().spot("anneauA").local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(0));
    t.wait(0.5);
    assert_eq!(t.info(0).fx, Some(Fx::Afar));
    t.g.begin_flash(FlashKind::Snow);
    t.hear();
    let (at, fx) = (t.at[0], t.info(0).fx);
    assert_eq!(fx, None, "le défi l'attend : il n'est plus entre deux anneaux");
    t.wait(Ring::TRIP + 1.0);
    assert!(t.at[0].distance(at) < 12.0 && t.at[0].y > -5.0, "l'anneau l'a repris au défi : {}", t.at[0]);
    assert!(!t.found(0, secret::RING_A));
}

#[test]
fn friends_are_carried_thrown_and_knocked_out() {
    let mut t = Table::new(2);
    let place = vec3(0.0, island().ground(0.0, 14.0), 14.0);
    t.go(0, place);
    t.go(1, place + vec3(0.0, 0.0, 1.2));
    t.g.act(0, Act::Grab(1));
    assert_eq!((t.info(0).carry, t.info(1).by), (Some(1), Some(0)));
    t.wait(0.2);
    assert!(t.g.player(1).unwrap().at.y > place.y + 1.2, "porté à bout de bras");
    t.g.act(0, Act::Throw { dir: [0.0, 0.3, 1.0], power: 1.0 });
    assert_eq!((t.info(0).carry, t.info(1).by), (None, None));
    assert!(t.did(0, Prank::ThrowFriend));
    // Se débattre libère, et on ne porte pas quelqu'un indéfiniment.
    t.wait(0.5);
    t.go(1, place + vec3(0.0, 0.0, 1.2));
    t.g.act(0, Act::Grab(1));
    for _ in 0..8 {
        t.g.act(1, Act::Wiggle);
    }
    assert_eq!(t.info(1).by, None);
    t.wait(1.2);
    t.go(1, place + vec3(0.0, 0.0, 1.2));
    t.g.act(0, Act::Grab(1));
    assert_eq!(t.info(1).by, Some(0));
    t.wait(9.5);
    assert_eq!(t.info(1).by, None);
    for _ in 0..3 {
        t.go(1, place + vec3(0.0, 0.0, 1.2));
        t.g.act(0, Act::Punch { dir: [0.0, 0.0, 1.0] });
    }
    assert!(t.did(0, Prank::KnockOut));
    assert!(!t.g.player(1).unwrap().free(0.0) || t.heard.iter().any(|e| matches!(e.1, Event::Ko { id: 1 })));
}

#[test]
fn five_snowballs_make_a_snowman() {
    let mut t = Table::new(2);
    let col = island().spot("col").at;
    let on = |x: f32, z: f32| vec3(col.x + x, island().ground(col.x + x, col.z + z), col.z + z);
    // Marcher dans la neige remplit les poches.
    t.at = vec![on(8.0, 4.0), on(8.0, 10.0)];
    t.wait(0.5);
    for _ in 0..6 {
        let p = t.at[0];
        t.g.motion(0, Motion { at: p.to_array(), pace: 0.5, stance: Stance::Walk as u8, ..Default::default() });
        t.g.step();
        if t.info(1).fx == Some(Fx::Snowman) {
            break;
        }
        t.g.act(0, Act::Snowball { dir: [0.0, 0.0, 1.0] });
        t.wait(0.5);
    }
    assert!(t.did(0, Prank::Snowman), "{:?}", t.info(0));
    assert_eq!(t.info(1).fx, Some(Fx::Snowman));
    t.wait(3.5);
    assert_eq!(t.info(1).fx, None);
}

#[test]
fn pranks_done_one_by_one() {
    let mut t = Table::new(1);
    let i = island();
    t.grab(0, Item::Pie);
    assert!(t.did(0, Prank::StealPie));
    t.g.act(0, Act::Eat);
    assert!(t.did(0, Prank::EatPie));
    t.place(0, Place::Bell);
    assert!(t.did(0, Prank::RingBell));
    t.place(0, Place::Statue);
    assert!(t.did(0, Prank::Moustache));
    t.place(0, Place::Boat);
    assert!(t.did(0, Prank::UntieBoat) && !t.g.fix.moored);

    // Des vêtements pour tout le monde.
    t.grab(0, Item::Underpants);
    assert!(t.did(0, Prank::StealUnderpants));
    t.place(0, Place::Statue);
    assert!(t.did(0, Prank::HatOnStatue) && t.g.fix.statue_hat == Some(Hat::Underpants));
    t.grab(0, Item::Bucket);
    t.place(0, Place::Scarecrow);
    assert!(t.did(0, Prank::HatOnScarecrow));
    t.grab(0, Item::Underpants);
    t.g.act(0, Act::Wear);
    assert!(t.did(0, Prank::WearUnderpants));
    t.g.act(0, Act::Wear);
    assert_eq!(t.info(0).hat, None);

    // Un poisson, puis un mouton, dans la fontaine.
    let fountain = i.spot("fontaine").at;
    for (item, prank) in [(Item::Fish, Prank::FishInFountain), (Item::Sheep, Prank::SheepInFountain)] {
        t.grab(0, item);
        t.go(0, fountain + vec3(1.6, 1.4, 0.0));
        t.g.act(0, Act::Drop);
        t.wait(1.5);
        assert!(t.did(0, prank), "{prank:?}");
    }
    let stage = i.spot("estrade").at;
    t.grab(0, Item::Sheep);
    t.go(0, stage);
    t.g.act(0, Act::Drop);
    t.wait(1.0);
    assert!(t.did(0, Prank::SheepOnStage));

    // Le canon, avec puis sans mouton.
    t.grab(0, Item::Sheep);
    t.place(0, Place::Cannon);
    t.wait(1.2);
    assert!(t.did(0, Prank::SheepCannon));
    t.place(0, Place::Cannon);
    t.wait(1.2);
    assert!(t.did(0, Prank::HumanCannon));
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Launch { player: 0, .. })));

    t.grab(0, Item::Bucket);
    t.place(0, Place::Fire);
    assert!(t.did(0, Prank::ColdShower) && !t.g.fix.fire);
    t.grab(0, Item::Apple);
    t.place(0, Place::Well);
    t.wait(2.0);
    assert!(t.did(0, Prank::Well));
    t.grab(0, Item::Rocket);
    t.g.act(0, Act::Eat);
    assert!(t.did(0, Prank::EarlyFireworks));
    t.grab(0, Item::Horn);
    let firmin = t.g.whereabouts(Who::Firmin.body()).unwrap();
    t.go(0, firmin + vec3(0.0, 0.0, 3.0));
    t.g.act(0, Act::Eat);
    assert!(t.did(0, Prank::WakeFirmin));
    t.g.act(0, Act::Drop);

    // Trois portes, et personne derrière.
    for k in 0..3 {
        t.place(0, Place::Door(k));
        t.go(0, vec3(0.0, i.ground(0.0, 9.0), 9.0));
        t.wait(2.2);
    }
    assert!(t.did(0, Prank::KnockKnock));

    // Trois moutons dehors.
    t.place(0, Place::Gate);
    assert!(t.g.fix.gate);
    for k in 0..3 {
        let s = t.g.state();
        let inside = s
            .props
            .iter()
            .filter(|p| p.item == Item::Sheep)
            .find(|p| t.g.whereabouts(p.id).is_some_and(|a| a.x > 73.0 && a.x < 88.0 && a.z > 18.0 && a.z < 32.0));
        if let Some(p) = inside.map(|p| p.id) {
            let at = t.g.whereabouts(p).unwrap();
            t.go(0, at + vec3(0.6, -0.2, 0.0));
            t.g.act(0, Act::Grab(p));
            t.go(0, vec3(62.0 + k as f32 * 2.0, i.ground(62.0, 40.0), 40.0));
            t.g.act(0, Act::Drop);
            t.wait(0.4);
        }
    }
    assert!(t.did(0, Prank::FreeSheep));

    // Trois caisses l'une sur l'autre, là où c'est plat.
    let floor = i.ground(-3.0, 9.0);
    let crates: Vec<_> = t.g.state().props.iter().filter(|p| p.item == Item::Crate).map(|p| p.id).take(3).collect();
    for (k, id) in crates.iter().enumerate() {
        let at = t.g.whereabouts(*id).unwrap();
        t.go(0, at + vec3(0.6, -0.2, 0.0));
        t.g.act(0, Act::Grab(*id));
        assert_eq!(t.info(0).hold, Some(*id));
        t.at[0] = vec3(-3.0, floor + k as f32 * 0.96 + 0.05, 8.0);
        t.wait(0.4);
        t.g.act(0, Act::Drop);
        t.wait(0.9);
    }
    t.wait(1.5);
    assert!(t.did(0, Prank::CrateTower));
    let done = PRANKS.iter().filter(|e| t.did(0, e.prank)).count();
    println!("{done} bêtises, {} points", t.info(0).score);
}

#[test]
fn pranks_that_need_a_push() {
    let mut t = Table::new(2);
    let i = island();
    let on = |x: f32, z: f32| vec3(x, i.ground(x, z), z);
    let mayor = Who::Mayor.body();

    // Cinq tomates pour le maire.
    for k in 0..12 {
        t.grab(0, Item::Tomato);
        let at = t.g.whereabouts(mayor).unwrap();
        t.at[0] = at + vec3(0.0, 0.0, 2.4);
        t.wait(0.15);
        let at = t.g.whereabouts(mayor).unwrap();
        let dir = (at - t.at[0]).normalize();
        t.g.act(0, Act::Throw { dir: [dir.x, -0.05, dir.z], power: 0.5 });
        t.wait(0.6);
        if t.did(0, Prank::TomatoRain) {
            println!("{} tomates lancées", k + 1);
            break;
        }
    }
    assert!(t.did(0, Prank::TomatoMayor) && t.did(0, Prank::TomatoRain));

    t.grab(0, Item::Bucket);
    let (sheep, at) = t.item(Item::Sheep);
    t.go(0, at + vec3(0.8, 0.0, 0.0));
    t.g.act(0, Act::Dress(sheep));
    assert!(t.did(0, Prank::HatOnSheep));
    let at = t.g.whereabouts(sheep).unwrap();
    t.go(0, at + vec3(0.8, 0.0, 0.0));
    t.g.act(0, Act::Ride(sheep));
    assert_eq!(t.info(0).ride, Some(sheep));
    // Au galop : Odile n'aime pas qu'on monte ses moutons.
    t.at[0] = on(-40.0, 33.0);
    t.wait(5.3);
    assert!(t.did(0, Prank::RideSheep));
    t.g.act(0, Act::Stop);

    // En l'air sous une poule, puis d'un élan de balançoire, puis au bout de la piste de luge.
    let fly = |t: &mut Table, stance: Stance, at: Vec3, seconds: f32| {
        for _ in 0..(seconds / STEP) as usize {
            t.at[0] = at;
            t.g.motion(0, Motion { at: at.to_array(), stance: stance as u8, ..Default::default() });
            t.g.step();
            t.hear();
        }
    };
    t.grab(0, Item::Hen);
    fly(&mut t, Stance::Glide, on(0.0, 20.0) + Vec3::Y * 9.0, 3.2);
    assert!(t.did(0, Prank::HenGlide));
    t.g.act(0, Act::Drop);
    let (seat, at, _) = offers::seats(&i).into_iter().find(|s| matches!(s.0, Seat::Swing(_))).unwrap();
    t.go(0, at);
    t.g.act(0, Act::Sit(Some(seat)));
    t.g.act(0, Act::Sit(None));
    // L'annonce du saut devance les positions en l'air.
    fly(&mut t, Stance::Swing, at, 0.1);
    fly(&mut t, Stance::Air, at + vec3(3.0, 3.0, 3.0), 0.5);
    t.go(0, on(at.x + 5.5, at.z + 5.5));
    assert!(t.did(0, Prank::SwingJump));
    let (seat, at, _) = offers::seats(&i).into_iter().find(|s| s.0 == Seat::Sled).unwrap();
    t.go(0, at);
    t.g.act(0, Act::Sit(Some(seat)));
    t.g.act(0, Act::Sit(None));
    let sea = vec3(6.0, -0.9, 112.0);
    t.go(0, sea);
    assert!(t.did(0, Prank::SledPlunge));

    // Deux copains au bout du ponton : un seul reste sec.
    let pier = i.spot("ponton").at;
    t.go(0, pier);
    t.go(1, pier + vec3(0.0, 0.0, 1.0));
    t.g.act(0, Act::Punch { dir: [0.0, 0.0, 1.0] });
    t.go(1, sea);
    assert!(t.did(0, Prank::PushFriend));
    let firmin = Who::Firmin.body();
    for _ in 0..4 {
        let at = t.g.whereabouts(firmin).unwrap();
        t.at[0] = at - vec3(0.8, 0.0, 0.0);
        t.wait(0.4);
        t.g.act(0, Act::Punch { dir: [1.0, 0.0, 0.0] });
        t.wait(1.2);
    }
    assert!(t.did(0, Prank::PushIntoWater), "Firmin est encore au sec, en {:?}", t.g.whereabouts(firmin));

    // Tout ce qui tombe, roule ou voyage.
    let top = i.spot("phare").at;
    t.grab(0, Item::Pumpkin);
    t.go(0, top + vec3(0.0, 0.4, 0.0));
    t.g.act(0, Act::Throw { dir: [0.0, 0.0, -1.0], power: 1.0 });
    t.wait(4.0);
    assert!(t.did(0, Prank::FlyingPumpkin));
    let summit = i.spot("belvedere");
    t.grab(0, Item::Cheese);
    t.go(0, summit.at);
    let mut rolled = false;
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        t.g.act(0, Act::Throw { dir: [a.sin(), 0.0, a.cos()], power: 1.0 });
        t.wait(8.0);
        rolled = t.did(0, Prank::RollCheese);
        if rolled {
            break;
        }
        t.grab(0, Item::Cheese);
        t.go(0, summit.at);
    }
    assert!(rolled);
    let gnome = t.grab(0, Item::Gnome);
    let home = t.g.whereabouts(gnome).unwrap();
    t.go(0, on(if home.x > 0.0 { -80.0 } else { 80.0 }, 40.0));
    t.g.act(0, Act::Drop);
    t.wait(0.6);
    assert!(t.did(0, Prank::GnomeTravels));

    // L'oie n'aime pas les chapeaux des autres.
    t.grab(0, Item::Underpants);
    t.g.act(0, Act::Wear);
    let (_, goose) = t.item(Item::Goose);
    t.at[0] = goose + vec3(3.0, 0.0, 0.0);
    t.wait(8.0);
    assert!(t.did(0, Prank::GooseHat));

    // Quatre bêtes en vedette.
    let stage = i.spot("estrade");
    let stars: Vec<_> = t.g.state().props.iter().filter(|p| matches!(p.item, Item::Hen | Item::Sheep)).map(|p| p.id).take(4).collect();
    for (k, id) in stars.into_iter().enumerate() {
        t.go(0, t.g.whereabouts(id).unwrap() + vec3(0.6, -0.2, 0.0));
        t.g.act(0, Act::Grab(id));
        assert_eq!(t.info(0).hold, Some(id));
        t.at[0] = stage.local(k as f32 * 1.6 - 2.4, 0.2, 0.0);
        t.wait(0.1);
        t.g.act(0, Act::Drop);
        t.wait(0.15);
    }
    // Elles saluent assez longtemps pour qu'on ait le temps d'aller chercher la suivante.
    t.wait(5.0);
    assert!(t.did(0, Prank::MarketDay));
}

#[test]
fn the_speech_is_interrupted() {
    let mut t = Table::new(1);
    let stage = island().spot("estrade").at;
    while !(folk::SPEECH.0 + 0.03..1.0).contains(&t.g.phase) {
        t.wait(1.0);
    }
    t.grab(0, Item::Horn);
    t.go(0, stage + vec3(0.0, 0.0, 9.0));
    t.g.act(0, Act::Eat);
    assert!(t.did(0, Prank::MayorSpeech));
}

#[test]
fn stolen_hats_start_a_chase() {
    let mut t = Table::new(1);
    let mayor = Who::Mayor.body();
    let at = t.g.whereabouts(mayor).unwrap();
    t.go(0, at + vec3(0.8, 0.0, 0.8));
    t.g.act(0, Act::Snatch(mayor));
    assert!(t.did(0, Prank::MayorHat));
    let s = t.g.state();
    assert!(s.folk[0].hat.is_none() && s.folk[0].angry);
    assert_eq!(s.prop(t.info(0).hold.unwrap()).unwrap().item, Item::TopHat);
    // On reste planté là : il nous attrape, et reprend son bien.
    t.wait(4.0);
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Caught { player: 0, .. })), "le maire n'a pas su attraper quelqu'un d'immobile");
    assert_eq!(t.info(0).hold, None);
}

#[test]
fn hiding_in_a_bush_shakes_them_off() {
    let mut t = Table::new(1);
    let mayor = Who::Mayor.body();
    let at = t.g.whereabouts(mayor).unwrap();
    t.go(0, at + vec3(0.8, 0.0, 0.8));
    t.g.act(0, Act::Snatch(mayor));
    let bush = island()
        .things
        .iter()
        .filter(|b| b.model.starts_with("bush") && b.at.distance(at) > 16.0)
        .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
        .unwrap()
        .at;
    t.go(0, bush);
    t.wait(8.0);
    assert!(t.did(0, Prank::HideAndEscape));
}

#[test]
fn seven_stars_call_the_dragon() {
    let mut t = Table::new(1);
    for k in 0..7 {
        t.place(0, Place::Star(k));
    }
    assert!(t.g.fix.dragon && t.found(0, secret::DRAGON));
    t.wait(5.0);
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Ask(a) if a.options.len() == 4)));
    t.g.act(0, Act::Answer(1));
    assert_eq!(t.info(0).fx, Some(Fx::Giant));
    t.wait(4.5);
    assert!(!t.g.fix.dragon && t.g.fix.stars == 0);
}

#[test]
fn a_summoned_player_does_not_fire_what_lies_at_their_feet() {
    let mut t = Table::new(1);
    let (horn, from) = t.item(Item::Horn);
    for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let at = t.g.whereabouts(horn).unwrap();
        t.go(0, at + side * 0.4 - Vec3::Y * 0.2);
        // Téléporté juste derrière l'objet, très loin.
        t.go(0, at - side * 40.0 + Vec3::Y * 3.0);
        let left = t.g.whereabouts(horn).unwrap();
        assert!(left.distance(from) < 4.0, "parti de {from}, retrouvé en {left}");
    }
}

#[test]
fn every_flash_runs_to_its_end() {
    let mut t = Table::new(2);
    for kind in FlashKind::ALL {
        t.heard.clear();
        // Il est toujours assez tôt.
        t.g.phase = play::MORNING;
        t.g.begin_flash(*kind);
        assert!(t.g.state().flash.is_some_and(|f| f.kind == *kind && !f.title.is_empty() && !f.text.is_empty()));
        // Le plus long est le Grand Prix.
        t.wait(138.0);
        let ended = t.heard.iter().filter(|e| matches!(e.1, Event::FlashOver { .. })).count();
        assert!(ended >= 1, "{kind:?} ne finit jamais");
    }
}

#[test]
fn the_shop_the_gate_and_the_seats() {
    let mut t = Table::new(1);
    let hats = Who::Zephyrin.body();
    let at = t.g.whereabouts(hats).unwrap();
    t.go(0, at + vec3(0.9, 0.0, 0.0));
    t.g.act(0, Act::Talk(hats));
    t.hear();
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Ask(a) if a.options.len() == 9)));
    t.g.act(0, Act::Answer(0));
    assert_eq!(t.info(0).hat, None, "sans bouton doré, pas de chapeau");
    t.hear();
    assert!(t.heard.iter().any(|e| e.1 == Event::Unask), "la vitrine se referme");
    // Deux boutons dorés, et c'est réglé.
    let gold = buttons(&island());
    for b in &gold[..2] {
        t.go(0, *b - Vec3::Y * 0.5);
        t.wait(0.3);
    }
    assert_eq!(t.info(0).purse, 2);
    t.go(0, at + vec3(0.9, 0.0, 0.0));
    t.wait(0.2);
    t.g.act(0, Act::Talk(hats));
    t.g.act(0, Act::Answer(0));
    assert_eq!((t.info(0).hat, t.info(0).purse), (Some(Hat::Straw), 0));
    // Il reste sur la tête, même sous un chapeau chipé.
    t.g.act(0, Act::Wear);
    assert_eq!(t.info(0).hat, Some(Hat::Straw));
    t.grab(0, Item::Bucket);
    t.g.act(0, Act::Wear);
    assert_eq!(t.info(0).hat, Some(Hat::Bucket));
    t.g.act(0, Act::Wear);
    assert_eq!(t.info(0).hat, Some(Hat::Straw));
    let open = t.g.fix.gate;
    t.place(0, Place::Gate);
    assert_ne!(t.g.fix.gate, open);
    // La chambre blanche a les siens, mais on n'y reste pas sans y avoir été invité.
    for (seat, at, _) in offers::seats(&island()).into_iter().filter(|s| !world::beyond::in_room(s.1)) {
        t.go(0, at);
        t.g.act(0, Act::Sit(Some(seat)));
        assert_eq!(t.info(0).seat, Some(seat));
        t.g.act(0, Act::Sit(None));
        assert_eq!(t.info(0).seat, None);
    }
}

/// De quoi s'offrir un chapeau, puis le chapeau.
fn shop_for(t: &mut Table, id: u8, hat: Hat) {
    let (k, price) = Hat::SHOP.iter().enumerate().find(|(_, h)| h.0 == hat).map(|(k, h)| (k, h.2)).unwrap();
    for b in buttons(&island()) {
        if t.info(id).purse >= price.into() {
            break;
        }
        t.go(id, b - Vec3::Y * 0.5);
        t.wait(0.3);
    }
    let seller = Who::Zephyrin.body();
    t.go(id, t.g.whereabouts(seller).unwrap() + vec3(0.9, 0.0, 0.0));
    t.g.act(id, Act::Talk(seller));
    t.g.act(id, Act::Answer(k as u8));
    assert_eq!(t.info(id).hat, Some(hat));
}

#[test]
fn a_hat_is_never_lost_by_accident() {
    let mut t = Table::new(2);
    // Un seau acheté n'est pas un seau chipé : il ne s'enlève pas.
    shop_for(&mut t, 0, Hat::Bucket);
    t.g.act(0, Act::Wear);
    assert_eq!(t.info(0).hat, Some(Hat::Bucket));
    // Entre deux coquets, les chapeaux s'échangent.
    shop_for(&mut t, 1, Hat::Straw);
    t.go(0, vec3(0.0, 0.0, 6.0));
    t.go(1, vec3(0.8, 0.0, 6.0));
    t.g.act(0, Act::Snatch(1));
    assert_eq!((t.info(0).hat, t.info(1).hat), (Some(Hat::Straw), Some(Hat::Bucket)));
    t.g.act(1, Act::Snatch(0));
    assert_eq!((t.info(0).hat, t.info(1).hat), (Some(Hat::Bucket), Some(Hat::Straw)));
    t.g.act(1, Act::Snatch(0));
    assert_eq!((t.info(0).hat, t.info(1).hat), (None, Some(Hat::Bucket)));
    t.g.act(1, Act::Wear);
    assert_eq!(t.info(1).hat, Some(Hat::Straw), "le chapeau acheté attendait dessous");
}

/// Un point d'eau, une ligne, et de la patience : renvoie ce qui a mordu.
fn angle(t: &mut Table, id: u8, from: Vec3, to: Vec3, bait: Option<Item>) -> Fish {
    for _ in 0..12 {
        if let Some(item) = bait {
            t.grab(id, item);
        }
        t.go(id, from);
        t.g.act(id, Act::Rod(true));
        assert!(t.info(id).rod && (bait.is_none() || t.info(id).bait == bait), "{:?}", t.info(id));
        t.g.act(id, Act::Cast { to: to.to_array() });
        assert_eq!(t.info(id).line.map(|l| l.pull), Some(Pull::Fly));
        let mut fish = None;
        for _ in 0..600 {
            t.wait(0.05);
            match t.info(id).line.map(|l| l.pull) {
                Some(Pull::Bite) => {
                    t.g.act(id, Act::Strike);
                    t.hear();
                    fish = t.heard.iter().rev().find_map(|e| if let Event::Hooked { fish, .. } = e.1 { Some(fish) } else { None });
                    break;
                }
                None => break,
                _ => {}
            }
        }
        let Some(fish) = fish else { continue };
        // Trop beau pour être vrai : on ne ramène pas un poisson en un clin d'œil.
        t.wait(Fight::quickest(fish) + 0.1);
        if t.info(id).line.is_none() {
            continue; // une épreuve éclair vient d'emmener tout le monde
        }
        t.g.act(id, Act::Land(true));
        t.hear();
        assert!(t.heard.iter().any(|e| matches!(e.1, Event::Catch { fish: f, .. } if f == fish)));
        assert!(t.info(id).fish & (1 << fish.k) != 0 && !t.info(id).rod);
        let held = t.g.state().prop(t.info(id).hold.expect("en main")).cloned().unwrap();
        assert_eq!(held.fish, Some(fish));
        return fish;
    }
    panic!("rien n'a mordu en {to}");
}

#[test]
fn a_flash_puts_everyone_on_solid_ground() {
    let i = island();
    let scene = world::phys::Scene::new(&i);
    for &kind in FlashKind::ALL {
        let mut t = Table::new(8);
        t.heard.clear();
        t.g.begin_flash(kind);
        t.hear();
        let moved: Vec<_> =
            t.heard.iter().filter_map(|(_, e)| if let Event::Teleport { at, .. } = e { Some(Vec3::from(*at)) } else { None }).collect();
        if kind == FlashKind::Fishing {
            assert_eq!(moved.len(), 8);
        }
        for at in moved {
            // Un seul rayon passerait entre deux planches ; trois, dans une pente, trouvent le sol un peu plus haut.
            let floor = [0.0, -0.3, 0.3].iter().filter_map(|z| scene.floor(at + Vec3::Z * z)).fold(f32::MIN, f32::max);
            assert!((-0.15..0.6).contains(&(at.y - floor)), "{kind:?} : pieds en {at:?}, sol à {floor}");
        }
    }
}

#[test]
fn every_water_has_its_fish() {
    let mut t = Table::new(1);
    let i = island();
    let pier = i.spot("ponton").at;
    let col = i.spot("etang").at;
    for (from, to, water) in [
        (pier, pier + vec3(4.0, -1.0, 1.0), Water::Shore),
        (pier, pier + vec3(0.0, -1.0, 14.0), Water::Deep),
        (vec3(-40.5, i.ground(-40.5, -2.5), -2.5), vec3(-45.0, 2.0, -11.0), Water::Lake),
        (vec3(0.0, i.ground(0.0, 6.0), 6.0), vec3(0.0, i.ground(0.0, 0.0) + 0.46, 1.6), Water::Fountain),
        // En plein sur les vasques : le bouchon finit quand même dans le bassin.
        (vec3(0.0, i.ground(0.0, 6.0), 6.0), vec3(0.0, i.ground(0.0, 0.0) + 0.46, -0.3), Water::Fountain),
        (col + vec3(1.5, 0.3, 1.0), vec3(world::island::POND.x - 2.2, col.y, world::island::POND.y + 1.2), Water::Ice),
        (vec3(-62.0, -60.0, -48.5), vec3(-62.0, -60.0, -54.5), Water::Cave),
    ] {
        let fish = angle(&mut t, 0, from, to, None);
        let at = Water::at(&i, to).unwrap();
        assert_eq!(at.0, water, "{}", fish.kind().name);
        t.g.act(0, Act::Drop);
    }
    let count = t.info(0).fish.count_ones();
    assert!(count >= 4, "{count}");
    // Une prise sert d'appât, et personne ne pêche dans l'herbe.
    let grass = |x: f32, z: f32| vec3(x, i.ground(x, z), z);
    t.go(0, grass(0.0, 20.0));
    t.g.act(0, Act::Rod(true));
    t.g.act(0, Act::Cast { to: grass(6.0, 26.0).to_array() });
    t.wait(3.0);
    assert_eq!(t.info(0).line, None);
    // Et l'on ne garde pas la canne en nageant.
    assert!(t.info(0).rod);
    t.g.act(0, Act::Rod(false));
    assert!(!t.info(0).rod);
}

#[test]
fn a_line_does_not_cheat() {
    let mut t = Table::new(3);
    let i = island();
    let pier = i.spot("ponton").at;
    // Personne ne vit à mille mètres.
    assert!(!Motion { at: [0.0, 999.5, 0.0], ..Default::default() }.sane());
    // Ranger et ressortir la canne ne permet pas de lancer sans arrêt.
    t.go(0, pier);
    let casts = |t: &Table| t.heard.iter().filter(|(_, e)| matches!(e, Event::Shot { shot: Shot::Lure, .. })).count();
    for _ in 0..5 {
        t.g.act(0, Act::Rod(false));
        t.g.act(0, Act::Rod(true));
        t.g.act(0, Act::Cast { to: (pier + vec3(4.0, -1.0, 1.0)).to_array() });
    }
    t.hear();
    assert_eq!(casts(&t), 1);
    // Déplacé pendant le vol : le bouchon est perdu.
    t.g.begin_flash(FlashKind::Lights);
    t.wait(2.5);
    assert_eq!(t.info(0).line, None);
    // Revenir dans la partie range la canne.
    assert!(t.info(0).rod);
    t.g.join("Test 0", Looks::default(), [0; 16]).unwrap();
    assert!(!t.info(0).rod);
    // On ne gifle pas quelqu'un qui n'est plus là.
    let mut fish = angle(&mut t, 0, pier, pier + vec3(4.0, -1.0, 1.0), None);
    while fish.junk() {
        fish = angle(&mut t, 0, pier, pier + vec3(4.0, -1.0, 1.0), None);
    }
    let here = t.g.player(0).unwrap().at;
    t.go(1, here + vec3(0.9, 0.0, 0.0));
    t.g.leave(1);
    t.g.act(0, Act::Slap(1));
    assert!(!t.did(0, Prank::FishSlap));
    // Près de l'eau, poser ce que l'on tient passe avant l'appât ; et l'on ne pêche pas en nageant.
    let places = Places::new(&i);
    let state = t.g.state();
    let bodies = |id: BodyId| t.g.whereabouts(id);
    let see = |at: Vec3, me: u8| {
        let all = offers(&View { island: &i, places: &places, state: &state, me, at, yaw: 0.0, now: 0.0, bodies: &bodies });
        all.into_iter().map(|o| (o.key, o.act)).collect::<Vec<_>>()
    };
    let held = see(here, 0);
    assert_eq!(held.iter().find(|o| o.0 == Key::Use).map(|o| o.1.clone()), Some(Act::Drop), "{held:?}");
    assert!(see(pier, 2).contains(&(Key::Use, Act::Rod(true))));
    assert!(!see(vec3(6.0, -1.0, 112.0), 2).contains(&(Key::Use, Act::Rod(true))));
}

#[test]
fn a_line_catches_more_than_fish() {
    let mut t = Table::new(2);
    let mayor = Who::Mayor.body();
    let cast_at = |t: &mut Table, id: u8, to: Vec3| {
        t.g.act(id, Act::Rod(true));
        t.g.act(id, Act::Cast { to: to.to_array() });
        t.wait(1.6);
    };
    // Le chapeau du maire, à dix pas.
    for _ in 0..6 {
        let at = t.g.whereabouts(mayor).unwrap();
        t.go(0, at + vec3(7.0, 0.2, 2.0));
        let at = t.g.whereabouts(mayor).unwrap();
        cast_at(&mut t, 0, at + Vec3::Y);
        if t.did(0, Prank::HookHat) {
            break;
        }
        t.g.act(0, Act::Drop);
        t.wait(12.0);
    }
    assert!(t.did(0, Prank::HookHat) && t.did(0, Prank::MayorHat), "{:?}", t.info(0));
    // Un copain sans chapeau vient tout entier.
    t.wait(20.0);
    t.go(1, vec3(-3.0, 0.4, 24.0));
    t.go(0, vec3(4.0, 0.4, 26.0));
    t.g.act(0, Act::Drop);
    cast_at(&mut t, 0, vec3(-3.0, 1.2, 24.0));
    assert!(t.did(0, Prank::HookFriend), "{:?}", t.info(0));
    // Une gifle avec un poisson.
    let pier = island().spot("ponton").at;
    let mut fish = angle(&mut t, 0, pier, pier + vec3(4.0, -1.0, 1.0), None);
    while fish.junk() {
        fish = angle(&mut t, 0, pier, pier + vec3(4.0, -1.0, 1.0), None);
    }
    let here = t.g.player(0).unwrap().at;
    t.go(1, here + vec3(0.9, 0.0, 0.0));
    t.g.act(0, Act::Slap(1));
    t.hear();
    assert!(t.did(0, Prank::FishSlap) && t.heard.iter().any(|e| matches!(e.1, Event::Slap { by: 0, .. })));
    // Le record du jour, et l'ardoise de Firmin.
    assert_eq!(t.g.state().best_fish.map(|b| b.0), Some(0));
    t.place(0, Place::Slate);
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Read { text, .. } if text.contains("Record du jour"))));
    t.g.fix.order = fish.k;
    let (score, purse) = (t.info(0).score, t.info(0).purse);
    t.place(0, Place::Slate);
    assert_eq!((t.info(0).score, t.info(0).purse, t.info(0).hold), (score + 150, purse + 3, None));
    assert_ne!(t.g.fix.order, fish.k);
}

#[test]
fn the_old_glutton_likes_pie() {
    let mut t = Table::new(1);
    let i = island();
    let from = vec3(-40.5, i.ground(-40.5, -2.5), -2.5);
    for _ in 0..40 {
        if angle(&mut t, 0, from, vec3(-45.0, 2.0, -11.0), Some(Item::Pie)).is(24) {
            assert!(t.did(0, Prank::Glutton));
            return;
        }
        // La tarte refroidit de nouveau devant chez Groseille.
        t.g.act(0, Act::Drop);
        t.go(0, vec3(60.0, 2.0, 60.0));
        t.wait(50.0);
    }
    panic!("il boude");
}

fn call_the_dragon(players: usize) -> Table {
    let mut t = Table::new(players);
    for k in 0..7 {
        t.place(0, Place::Star(k));
    }
    assert!(t.g.fix.dragon);
    t.wait(5.0);
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Ask(a) if a.title == "Le dragon")));
    t
}

#[test]
fn the_dragon_never_overstays() {
    // La personne qui devait faire un vœu s'en va.
    let mut t = call_the_dragon(2);
    t.g.leave(0);
    t.wait(4.5);
    assert!(!t.g.fix.dragon && t.g.fix.stars == 0);
    // La journée se termine avant le vœu.
    let mut t = call_the_dragon(1);
    t.g.act(0, Act::Skip(1));
    assert!(matches!(t.g.stage, Stage::Ceremony(_)) && !t.g.fix.dragon);
    // Et personne ne descend du podium avant la fin.
    t.wait(0.5);
    let top = t.g.player(0).unwrap().at;
    t.at[0] = Vec3::ZERO;
    t.wait(1.0);
    assert_eq!(t.g.player(0).unwrap().at, top);
    // Une autre question prend la place du vœu : il se change en or.
    let mut t = call_the_dragon(1);
    let purse = t.info(0).purse;
    let who = Who::Celestine.body();
    let at = t.g.whereabouts(who).unwrap();
    t.go(0, at + vec3(0.9, 0.0, 0.0));
    t.g.act(0, Act::Talk(who));
    assert_eq!(t.info(0).purse, purse + 12);
    t.wait(4.5);
    assert!(!t.g.fix.dragon);
}

#[test]
fn riddles_and_pranks_take_a_rest() {
    let mut t = Table::new(1);
    let who = Who::Celestine.body();
    let asked = |t: &Table| t.heard.iter().filter(|e| matches!(&e.1, Event::Ask(_))).count();
    let talk = |t: &mut Table| {
        let at = t.g.whereabouts(who).unwrap();
        t.go(0, at + vec3(0.9, 0.0, 0.0));
        t.g.act(0, Act::Talk(who));
        t.hear();
    };
    talk(&mut t);
    t.g.act(0, Act::Answer(0));
    talk(&mut t);
    assert_eq!(asked(&t), 1);
    t.wait(52.0);
    talk(&mut t);
    assert_eq!(asked(&t), 2);
    // La statue finit toujours par retrouver sa dignité, pour la bêtise suivante.
    t.place(0, Place::Statue);
    assert!(t.g.fix.moustache);
    t.wait(151.0);
    assert!(!t.g.fix.moustache);
}

#[test]
fn a_seat_is_kept_for_a_while() {
    let mut t = Table::new(8);
    t.g.leave(3);
    let come = |g: &mut Game| g.join("Neuf", Looks::default(), [99; 16]);
    assert_eq!(come(&mut t.g), Err(Refusal::Full));
    assert_eq!(t.g.join("Test 3", Looks::default(), [3; 16]), Ok(3));
    t.g.leave(3);
    t.wait(91.0);
    assert_eq!(come(&mut t.g), Ok(3));
}

#[test]
fn eight_robots_play_a_whole_day() {
    let ground = Ground::new(island());
    let mut g = Game::new(island(), 42);
    let mut robots: Vec<Robot> = (0..8).map(|k| Robot::new(k, 100 + k as u32)).collect();
    for k in 0..8 {
        g.join(&format!("Robot {k}"), Looks::default(), [k; 16]).unwrap();
    }
    g.act(0, Act::Start(12));
    let mut state = g.state();
    let (mut worst, mut spent, mut biggest, mut states, mut heaviest) = (Duration::ZERO, Duration::ZERO, 0, 0, 0);
    let (mut events, mut spins, mut won) = (0, 0, 0);
    let steps = (12.0 * 60.0 / STEP) as u32 + 200;
    for n in 0..steps {
        let now = Instant::now();
        g.step();
        let took = now.elapsed();
        (worst, spent) = (worst.max(took), spent + took);
        for (to, e) in g.drain() {
            events += 1;
            spins += usize::from(matches!(e, Event::Reels { .. }));
            won += usize::from(matches!(e, Event::Won { .. }));
            assert_eq!(decode::<Event>(&encode(&e)).as_ref(), Some(&e));
            for r in robots.iter_mut().filter(|r| to == To::All || to == To::One(r.me)) {
                r.hear(&e);
            }
        }
        if n % 4 == 0
            && let Some(s) = g.news()
        {
            states += 1;
            heaviest = heaviest.max(encode(&s).len());
            state = s;
        }
        if n % 2 == 0 {
            for s in g.snaps() {
                biggest = biggest.max(encode(&s).len());
                robots.iter_mut().for_each(|r| r.see(&s));
            }
            for r in &mut robots {
                let (m, acts) = r.step(&ground, &state, STEP * 2.0);
                assert!(m.sane(), "{m:?}");
                g.motion(r.me, m);
                for a in acts {
                    g.act(r.me, a);
                }
            }
        }
    }
    println!("{events} événements, {states} états de {heaviest} octets au plus, instantané de {biggest} octets au plus");
    println!("un pas : {:?} en moyenne, {worst:?} au pire", spent / steps);
    println!("casino : {spins} leviers tirés, {won} lots, numéros sortis {:?}", g.fix.wheel.past);
    assert!(spins > 0 && !g.fix.wheel.past.is_empty(), "personne n'a joué");
    let (mut pranks, mut secrets): (Marks, Marks) = (0, 0);
    for p in &g.players {
        (pranks, secrets) = (pranks | p.info.pranks, secrets | p.info.secrets);
        println!(
            "{} : {} points, {} bêtises, {} clins d'œil, {} boutons",
            p.info.name,
            p.info.score,
            p.info.pranks.count_ones(),
            p.info.secrets.count_ones(),
            p.info.buttons.count_ones()
        );
    }
    let missing: Vec<_> = PRANKS.iter().filter(|e| pranks & e.prank.bit() == 0).map(|e| e.title).collect();
    println!("bêtises jamais faites : {missing:?}");
    let unseen: Vec<_> = secrets::SECRETS.iter().enumerate().filter(|(k, _)| secrets & (1 << k) == 0).map(|(_, s)| s.title).collect();
    println!("clins d'œil jamais vus : {unseen:?}");
    let Stage::Ceremony(c) = &g.stage else { panic!("la journée n'a pas fini : {:?}", g.stage) };
    assert_eq!(c.ranking.len(), 8);
    assert!(c.ranking.windows(2).all(|w| w[0].1 >= w[1].1));
    assert!((0..8).all(|k| c.awards.iter().any(|a| a.player == k)));
    for a in &c.awards {
        println!("  {} : {} — {}", a.player, a.title, a.why);
    }
    assert!(
        pranks.count_ones() >= 15 && secrets.count_ones() >= 15,
        "{} bêtises, {} clins d'œil",
        pranks.count_ones(),
        secrets.count_ones()
    );
    assert!(biggest < 1100 && heaviest < 12_000);
    let champions = g.players.iter().filter(|p| p.info.crowns == 1).count();
    assert!(champions >= 1, "personne n'a gagné la journée");
    // Rien ne recommence tout seul. Quand l'hôte le demande, les couronnes de la veille sont encore là.
    for _ in 0..(120.0 / STEP) as u32 {
        g.step();
        g.drain();
    }
    assert_eq!((&g.stage, g.state().day), (&Stage::Lobby, 1));
    g.act(0, Act::Start(12));
    let s = g.state();
    assert_eq!((&s.stage, s.day), (&Stage::Day { minutes: 12 }, 2));
    assert!(s.players.iter().all(|p| p.score == 0 && p.pranks == 0));
    assert_eq!(s.players.iter().filter(|p| p.crowns == 1).count(), champions);
}

#[test]
fn a_new_day_starts_only_when_the_host_says_so() {
    let mut t = Table::new(2);
    assert_eq!(t.g.state().day, 1);
    t.go(0, buttons(&island())[0]);
    t.g.act(0, Act::Skip(1));
    assert!(matches!(t.g.stage, Stage::Ceremony(_)));
    assert_eq!([0, 1].map(|k| t.info(k).crowns), [1, 0]);
    // La remise des prix finie, on se retrouve sur l'île, et rien ne recommence sans l'hôte. Une coupure au mauvais moment
    // n'efface pas les couronnes.
    t.wait(play::CEREMONY - 2.0);
    t.g.leave(0);
    t.wait(60.0);
    assert_eq!((t.g.stage.clone(), t.g.state().day), (Stage::Lobby, 1));
    t.g.act(0, Act::Skip(1));
    t.g.act(1, Act::Start(15));
    assert_eq!(t.g.stage, Stage::Lobby, "ni un appui de trop, ni un invité ne lancent la journée");
    t.g.act(0, Act::Start(15));
    assert_eq!((t.g.stage.clone(), t.g.state().day), (Stage::Day { minutes: 15 }, 2));
    assert_eq!(t.g.join("Lulu", Looks::default(), [0; 16]), Ok(0));
    assert_eq!((t.info(0).score, t.info(0).crowns), (0, 1));
    // Entrée, tapée deux fois : la seconde ne termine pas la journée qui vient de se lever.
    t.g.act(0, Act::Skip(2));
    t.g.act(0, Act::Skip(2));
    t.g.act(0, Act::Skip(2));
    assert_eq!((t.g.stage.clone(), t.g.state().day), (Stage::Day { minutes: 15 }, 3));
    // Qui ne revient pas finit par être oublié.
    t.g.leave(1);
    t.wait(95.0);
    t.g.act(0, Act::Skip(3));
    t.g.act(0, Act::Skip(3));
    assert_eq!((t.g.state().players.len(), t.g.state().day), (1, 4));
    t.g.act(1, Act::Lobby);
    assert_ne!(t.g.stage, Stage::Lobby, "réservé à l'hôte");
    // On arrête en pleine chasse au trésor : les pelles prêtées et son coffre s'en vont avec elle.
    t.g.begin_flash(FlashKind::Treasure);
    let lent = t.info(0).hold.unwrap();
    t.g.fix.eaten.push(0);
    t.g.act(0, Act::Lobby);
    assert_eq!((t.g.stage.clone(), t.info(0).hold, t.g.fix.eaten.len()), (Stage::Lobby, None, 0));
    assert!(t.g.whereabouts(lent).is_none(), "la pelle prêtée traîne encore");
    // Une nouvelle série repart de zéro.
    t.g.act(0, Act::Start(25));
    assert_eq!((t.g.state().day, t.info(0).crowns), (1, 0));
}

#[test]
fn every_contest_is_announced_and_none_comes_back_too_soon() {
    let mut t = Table::new(2);
    let (mut seen, mut warned) = (vec![], None);
    while seen.len() < FlashKind::ALL.len() * 3 {
        t.g.phase = play::MORNING;
        t.wait(0.5);
        let s = t.g.state();
        if s.herald.is_none() && s.flash.is_none() {
            propose(&mut t, 0);
            t.g.act(1, Act::Answer(0));
            continue;
        }
        if let Some(h) = s.herald {
            assert!(s.flash.is_none() && h.at > t.g.tick - 1 && h.at <= t.g.tick + (flash::NOTICE / STEP) as u32 + 1, "{h:?}");
            warned = Some(h.kind);
        }
        if let Some(f) = s.flash {
            assert_eq!(warned.take(), Some(f.kind), "un défi sans préavis");
            seen.push(f.kind);
            while t.g.state().flash.is_some() {
                t.wait(0.5);
            }
        }
    }
    // Trois tours : chacun passe une fois par tour, et jamais deux fois de suite.
    for turn in seen.chunks(FlashKind::ALL.len()) {
        let mut each = turn.to_vec();
        each.sort();
        each.dedup();
        assert_eq!(each.len(), FlashKind::ALL.len(), "{seen:?}");
    }
    assert!(seen.windows(2).all(|w| w[0] != w[1]), "{seen:?}");
}

/// Quelqu'un propose, au feu de camp : `choice` 0 pour un défi, 1 pour une série.
fn propose(t: &mut Table, choice: u8) {
    let fire = Places::new(&island()).at(Place::Fire, &island(), 0).unwrap().0;
    t.go(0, fire + vec3(1.0, 0.3, 0.0));
    t.heard.clear();
    t.g.act(0, Act::Contest);
    t.g.act(0, Act::Answer(choice));
    t.wait(0.2);
}

#[test]
fn no_contest_starts_until_most_players_agree() {
    let mut t = Table::new(4);
    let idle = |t: &Table| t.g.state().herald.is_none() && t.g.state().flash.is_none();
    let asked = |t: &Table, id: u8| t.heard.iter().any(|(to, e)| *to == To::One(id) && matches!(e, Event::Ask(_)));
    // Personne ne demande rien : il ne se passe rien.
    for _ in 0..300 {
        t.wait(1.0);
        assert!(idle(&t), "un défi s'est lancé tout seul");
    }
    // Loin du feu, on ne propose rien.
    t.go(0, vec3(0.0, 0.5, 9.0));
    t.g.act(0, Act::Contest);
    t.g.act(0, Act::Answer(0));
    t.wait(0.2);
    assert!(!asked(&t, 1));
    // Deux sur quatre ne font pas une majorité, et qui se tait n'est pas partant.
    propose(&mut t, 0);
    assert!((1..4).all(|k| asked(&t, k)));
    t.g.act(1, Act::Answer(0));
    t.wait(flash::VOTE + 1.0);
    assert!(idle(&t));
    assert!([2, 3].iter().all(|k| t.heard.contains(&(To::One(*k), Event::Unask))), "les questions restent ouvertes");
    // On ne harcèle pas ceux qui viennent de dire non.
    propose(&mut t, 0);
    assert!(!asked(&t, 1));
    t.wait(25.0);
    // Deux refus suffisent : inutile d'attendre la fin.
    propose(&mut t, 0);
    t.g.act(1, Act::Answer(1));
    t.g.act(2, Act::Answer(1));
    t.wait(0.2);
    assert!(idle(&t) && t.heard.contains(&(To::One(3), Event::Unask)));
    t.wait(25.0);
    // Trois sur quatre : c'est parti, après le compte à rebours.
    propose(&mut t, 0);
    t.g.act(1, Act::Answer(0));
    t.wait(0.2);
    assert!(idle(&t));
    t.g.act(2, Act::Answer(0));
    t.wait(0.2);
    assert!(t.g.state().herald.is_some());
    t.wait(flash::NOTICE);
    assert!(t.g.state().flash.is_some());
    // Un seul défi demandé : un seul joué.
    while t.g.state().flash.is_some() {
        t.wait(0.5);
    }
    for _ in 0..90 {
        t.wait(1.0);
        assert!(idle(&t), "un défi de trop");
    }
}

#[test]
fn alone_a_series_starts_at_once_and_stops_when_nobody_plays() {
    let mut t = Table::new(1);
    propose(&mut t, 1);
    assert!(t.g.state().herald.is_some(), "seul, on n'attend l'avis de personne");
    let mut played = 0;
    for _ in 0..400 {
        t.g.phase = play::MORNING;
        let was = t.g.state().flash.is_some();
        t.wait(1.0);
        played += u8::from(!was && t.g.state().flash.is_some());
    }
    assert!((1..flash::SERIES).contains(&played), "{played} défis pour quelqu'un qui ne joue pas");
    // La journée s'arrête : la série aussi.
    propose(&mut t, 1);
    t.g.act(0, Act::Lobby);
    t.g.act(0, Act::Start(15));
    t.wait(30.0);
    assert!(t.g.state().herald.is_none() && t.g.state().flash.is_none());
}

#[test]
fn a_question_already_asked_is_not_cut_short_by_a_vote() {
    let mut t = Table::new(2);
    let who = Who::Celestine.body();
    let at = t.g.whereabouts(who).unwrap();
    t.go(1, at + vec3(1.0, 0.0, 0.0));
    t.g.act(1, Act::Talk(who));
    t.hear();
    propose(&mut t, 0);
    let asks = |t: &Table| t.heard.iter().filter(|(to, e)| *to == To::One(1) && matches!(e, Event::Ask(_))).count();
    assert_eq!(asks(&t), 0);
    t.g.act(1, Act::Answer(0));
    t.wait(0.2);
    assert_eq!(asks(&t), 1, "l'énigme finie, on lui demande son avis");
}

#[test]
fn running_into_someone_does_not_send_them_flying() {
    let mut t = Table::new(1);
    let who = Who::Basile.body();
    let at = t.g.whereabouts(who).unwrap();
    t.go(0, at + vec3(3.0, 0.0, 0.0));
    let was = t.g.whereabouts(who).unwrap();
    for k in 0..40 {
        let here = was + vec3(2.0 - k as f32 * 0.1, 0.0, 0.0);
        t.g.motion(0, Motion { at: here.to_array(), vel: [-9.0, 0.0, 0.0], stance: Stance::Walk as u8, ..Default::default() });
        t.g.step();
        let now = t.g.whereabouts(who).unwrap();
        assert!(now.distance(was) < 0.4, "Basile a volé jusqu'en {now:?}");
    }
    // Un coup de poing, lui, fait toujours son effet.
    t.go(0, was - vec3(0.9, 0.0, 0.0));
    t.g.act(0, Act::Punch { dir: [1.0, 0.0, 0.0] });
    t.wait(0.4);
    assert!(t.g.whereabouts(who).unwrap().distance(was) > 0.8);
}

#[test]
fn the_slide_starts_from_the_ground() {
    let mut t = Table::new(1);
    let isle = island();
    let foot = isle.stairs[0];
    t.go(0, foot);
    let ground = Ground::new(isle.clone());
    let state = t.g.state();
    let view = View { island: &isle, places: &ground.places, state: &state, me: 0, at: foot, yaw: 0.0, now: 0.0, bodies: &|_| None };
    let first = &offers(&view)[0];
    assert_eq!((first.label.as_str(), &first.act), ("Monter au toboggan", &Act::Sit(Some(Seat::Slide))));
    t.g.act(0, Act::Sit(Some(Seat::Slide)));
    assert_eq!(t.info(0).seat, Some(Seat::Slide));
}

/// Le numéro d'une place de cette sorte.
fn rest(kind: world::Repose) -> (u8, Vec3) {
    let isle = island();
    let k = isle.rests.iter().position(|r| r.kind == kind).unwrap();
    (k as u8, isle.rests[k].at)
}

#[test]
fn lying_in_the_sun_has_its_limits() {
    let mut t = Table::new(2);
    let (k, at) = rest(world::Repose::Towel);
    let seat = Seat::Rest(k);
    t.go(0, at);
    t.g.act(0, Act::Sit(Some(seat)));
    // La serviette est prise.
    t.go(1, at);
    t.g.act(1, Act::Sit(Some(seat)));
    assert_eq!((t.info(0).seat, t.info(1).seat), (Some(seat), None));
    t.go(1, Vec3::new(0.0, 1.0, 9.0));
    let before = t.info(0).score;
    t.wait(33.0);
    assert_eq!(t.info(0).tan, 3);
    assert_eq!(t.info(0).score, before + 60);
    // Se lever à temps donne de l'élan ; s'éterniser donne un coup de soleil.
    t.g.act(0, Act::Sit(None));
    assert_eq!(t.info(0).fx, Some(Fx::Pep));
    t.g.act(0, Act::Sit(Some(seat)));
    t.wait(30.0);
    assert_eq!((t.info(0).tan, t.info(0).score), (4, before + 60));
    t.g.act(0, Act::Sit(None));
    t.wait(180.0);
    assert!(t.info(0).tan < 4, "le coup de soleil finit par passer");
}

#[test]
fn a_bench_is_for_sitting() {
    let mut t = Table::new(1);
    let isle = island();
    let banc = isle.spot("banc").at;
    let k = isle.rests.iter().position(|r| r.kind == world::Repose::Bench && r.at.distance(banc) < 1.2).expect("un banc à cet endroit");
    t.go(0, isle.rests[k].at);
    t.g.act(0, Act::Sit(Some(Seat::Rest(k as u8))));
    assert!(t.found(0, secret::BENCH), "ce banc-là a une histoire");
    t.g.act(0, Act::Sit(None));
    // Un numéro inventé ne mène nulle part.
    t.g.act(0, Act::Sit(Some(Seat::Rest(250))));
    assert_eq!(t.info(0).seat, None);
}

#[test]
fn the_spade_finds_worms_buttons_and_chests() {
    let mut t = Table::new(1);
    let spade = t.grab(0, Item::Shovel);
    t.hear();
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Notice(n) if n.contains("Un coffre dort près"))));
    // Sur les pavés, elle rebondit.
    t.go(0, Vec3::new(0.0, island().ground(0.0, 8.0), 8.0));
    t.g.act(0, Act::Dig);
    t.hear();
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Dig { find: Find::Stone, .. })));
    // Un pré retourné coup par coup finit par livrer de tout, et par mener au coffre.
    let (mut worms, mut best) = (0, Heat::Cold);
    'field: for r in 0..60 {
        for c in 0..60 {
            let (x, z) = (-60.0 + c as f32 * 3.4, -100.0 + r as f32 * 3.4);
            if island().soil(x, z).is_none() {
                continue;
            }
            t.heard.clear();
            t.at[0] = Vec3::new(x, island().ground(x, z), z);
            t.wait(0.6);
            if t.info(0).hold != Some(spade) {
                let at = t.at[0];
                t.g.act(0, Act::Grab(spade));
                t.at[0] = at;
            }
            t.g.act(0, Act::Dig);
            t.hear();
            worms = worms.max(t.info(0).worms);
            for (_, e) in &t.heard {
                if let Event::Dig { heat, find, .. } = e {
                    best = best.max(*heat);
                    if *find == Find::Chest && worms > 0 {
                        break 'field;
                    }
                }
            }
        }
    }
    assert!(worms > 0 && best == Heat::Burning, "{worms} vers, au mieux {best:?}");
    // Un ver en poche sert d'appât, sans y penser.
    let worms = t.info(0).worms;
    t.g.act(0, Act::Drop);
    t.g.act(0, Act::Rod(true));
    assert_eq!((t.info(0).bait, t.info(0).worms), (Some(Item::Worm), worms - 1));
}

#[test]
fn berries_and_mushrooms_do_something() {
    let mut t = Table::new(1);
    let isle = island();
    let mut felt = vec![];
    let kinds = [world::Growth::Berries].into_iter().chain((0..world::island::SHROOMS as u8).map(world::Growth::Shroom));
    for kind in kinds {
        let k = isle.wild.iter().position(|w| w.kind == kind).unwrap();
        t.go(0, isle.wild[k].at);
        t.g.act(0, Act::Use(Place::Wild(k as u16)));
        assert_eq!(t.g.fix.eaten.last(), Some(&(k as u16)), "{kind:?}");
        felt.push(t.info(0).fx.unwrap());
        // Déjà mangé : il faut attendre que ça repousse.
        let eaten = t.g.fix.eaten.len();
        t.g.act(0, Act::Use(Place::Wild(k as u16)));
        assert_eq!(t.g.fix.eaten.len(), eaten);
    }
    assert_eq!(felt, [Fx::Pep, Fx::Giant, Fx::Tiny, Fx::Moon, Fx::Woozy, Fx::Fast]);
    t.wait(112.0);
    assert!(t.g.fix.eaten.is_empty() && t.info(0).fx.is_none());
}

#[test]
fn a_castle_rises_and_falls() {
    let mut t = Table::new(2);
    let bac = island().spot("bac");
    let feet = bac.local(0.0, 0.18, -0.4);
    for id in [0, 1] {
        t.go(id, feet);
    }
    let build = |t: &mut Table, id: u8| {
        t.wait(0.5);
        t.g.act(id, Act::Sculpt);
    };
    for _ in 0..3 {
        build(&mut t, 0);
    }
    let castle = t.g.fix.castles[0];
    assert_eq!((t.g.fix.castles.len(), castle.stage, castle.by), (1, 3, 0));
    assert!(Vec3::from(castle.at).distance(bac.at) < 1.3, "en plein dans le bac");
    // À deux, c'est mieux ; et l'un des deux finit toujours par craquer.
    let before = [0, 1].map(|k| t.info(k).score);
    build(&mut t, 1);
    build(&mut t, 1);
    assert_eq!(t.g.fix.castles[0].stage, Castle::DONE);
    assert_eq!([0, 1].map(|k| t.info(k).score - before[k as usize]), [30, 60]);
    t.g.act(1, Act::Trample);
    t.hear();
    assert!(t.g.fix.castles.is_empty());
    assert!(t.heard.iter().any(|e| matches!(&e, (To::One(0), Event::Notice(n)) if n.contains("a piétiné votre château"))));
    // Bâtir et piétiner à deux ne rapporte pas sans fin, ni à qui finit, ni à qui commence.
    for _ in 0..6 {
        build(&mut t, 0);
        for _ in 0..4 {
            build(&mut t, 1);
        }
        t.g.act(1, Act::Trample);
    }
    assert_eq!([0, 1].map(|k| t.info(k).score - before[k as usize]), [90, 180]);
    // Pas de château sur les pavés.
    t.go(0, Vec3::new(0.0, island().ground(0.0, 8.0), 8.0));
    build(&mut t, 0);
    assert!(t.g.fix.castles.is_empty());
}

#[test]
fn namesakes_get_a_number() {
    let mut g = Game::new(island(), 3);
    let name = |g: &Game, id: u8| g.player(id).unwrap().info.name.clone();
    for (k, n) in ["", "", "Léo", "léo", "Barbe-Rousse !", "Barbe-Rousse !"].into_iter().enumerate() {
        g.join(n, Looks::default(), [k as u8 + 1; 16]).unwrap();
    }
    let all: Vec<String> = (0..6).map(|k| name(&g, k)).collect();
    assert_eq!(all, ["Sacripant", "Sacripant 2", "Léo", "léo 2", "Barbe-Rousse !", "Barbe-Rousse 2"]);
    // Revenir ou changer de tenue garde le même numéro.
    g.join("", Looks::default(), [2; 16]).unwrap();
    g.act(3, Act::Looks("léo".into(), Looks::default()));
    assert_eq!((name(&g, 1), name(&g, 3)), ("Sacripant 2".into(), "léo 2".into()));
    g.act(3, Act::Looks("Lila".into(), Looks::default()));
    assert_eq!(name(&g, 3), "Lila");
}

#[test]
fn the_boombox_plays_flies_and_drowns() {
    let mut t = Table::new(2);
    let (radio, at) = t.item(Item::Boombox);
    // Posé, il s'allume si l'on est à côté, et seulement là.
    t.g.act(0, Act::Tune(radio, 1));
    assert_eq!(t.g.fix.radio, 0);
    t.go(0, at + vec3(1.0, 0.0, 0.0));
    t.g.act(0, Act::Tune(radio, 1));
    assert!(t.g.fix.radio == 1 && t.found(0, secret::BOOMBOX));
    t.hear();
    assert!(t.heard.iter().any(|e| matches!(&e.1, Event::Say { who, text } if *who == radio && text.contains("FIP"))));
    // En main, c'est le porteur qui tourne le bouton, et personne d'autre.
    t.grab(0, Item::Boombox);
    t.go(1, t.at[0] + vec3(1.0, 0.0, 0.0));
    t.g.act(1, Act::Tune(radio, 2));
    assert_eq!(t.g.fix.radio, 1);
    for k in (0..=radio::LAST).chain([1]) {
        t.wait(0.5);
        t.g.act(0, Act::Tune(radio, k));
        assert_eq!((t.g.fix.radio, program(k).is_some()), (k, k > 0));
        // Un doigt trop pressé n'y change rien.
        t.g.act(0, Act::Tune(radio, (k + 1) % radio::LAST));
        assert_eq!(t.g.fix.radio, k);
    }
    t.wait(0.5);
    t.g.act(0, Act::Tune(radio, radio::LAST + 1));
    assert_eq!(t.g.fix.radio, 1, "ce programme n'existe pas");
    // Lancé, il joue toujours, mais le choc change la station.
    t.at[1] = t.at[0] + vec3(-20.0, 0.0, 0.0);
    t.g.act(0, Act::Throw { dir: [0.0, 0.5, -1.0], power: 1.0 });
    assert_eq!(t.info(0).hold, None);
    t.wait(3.0);
    let landed = t.g.whereabouts(radio).unwrap();
    assert!(landed.distance(t.at[0]) > 5.0 && t.g.fix.radio > 1, "{landed} {}", t.g.fix.radio);
    // Au milieu du lac, il se tait.
    t.grab(0, Item::Boombox);
    t.go(0, vec3(world::island::LAKE.x, world::island::LAKE_Y, world::island::LAKE.y));
    t.g.act(0, Act::Drop);
    t.wait(3.0);
    assert_eq!(t.g.fix.radio, 0);
}

/// Passe trente trames, comme une vraie platine, et dit qui les a reçues la dernière fois.
fn spin(t: &mut Table, who: u8) -> Vec<u8> {
    for _ in 0..29 {
        t.g.air(who);
        t.wait(STEP);
    }
    t.g.air(who)
}

#[test]
fn a_song_of_ones_own_goes_to_those_who_can_hear_it() {
    let mut t = Table::new(4);
    let title = |t: &Table| t.g.state().fixtures.deck.map(|d| (d.who, d.title));
    let (radio, at) = t.item(Item::Boombox);
    for (id, far) in [(0, 1.0), (1, 1.5), (2, radio::FAR - 1.0), (3, radio::FAR + 8.0)] {
        t.go(id, at + vec3(far, 0.0, 0.0));
    }
    t.g.act(2, Act::Spin(radio, "De trop loin".into()));
    assert_eq!((t.g.fix.radio, title(&t)), (0, None));
    t.g.act(0, Act::Spin(radio, "  Ma\nchanson\u{202e} ".into()));
    assert_eq!((t.g.fix.radio, title(&t)), (radio::OWN, Some((0, "Ma chanson".into()))));
    assert!(t.found(0, secret::BOOMBOX) && t.g.state().fixtures.radio == radio::OWN);
    // À portée, sauf à celui qui la passe ; et personne d'autre ne peut l'envoyer à sa place.
    assert_eq!(spin(&mut t, 0), [1, 2]);
    assert!(t.g.air(1).is_empty() && t.g.air(9).is_empty());
    // De loin, le titre suivant ; mais pas celui des autres, ni dix par seconde.
    t.go(0, at + vec3(radio::FAR - 2.0, 0.0, 0.0));
    spin(&mut t, 0);
    t.g.act(1, Act::Track("Pas la mienne".into()));
    t.g.act(0, Act::Track("La suivante".into()));
    t.g.act(0, Act::Track("Trop vite".into()));
    assert_eq!(title(&t), Some((0, "La suivante".into())));
    // Un autre prend la place : la première platine n'est plus entendue.
    t.g.act(1, Act::Spin(radio, "é".repeat(400)));
    assert_eq!(title(&t), Some((1, "é".repeat(talk::MAX_TITLE))));
    assert!(t.g.air(0).is_empty() && t.g.air(1) == [0, 2]);
    // Muette, elle attend le temps d'ouvrir un fichier, puis s'arrête toute seule.
    t.wait(15.0);
    assert_eq!(t.g.fix.radio, radio::OWN);
    t.wait(2.0);
    assert_eq!((t.g.fix.radio, title(&t)), (0, None));
}

#[test]
fn a_song_stops_with_the_button_with_a_knock_and_with_its_owner() {
    let mut t = Table::new(2);
    let radio = t.grab(0, Item::Boombox);
    let own = |t: &Table| (t.g.fix.radio == radio::OWN, t.g.fix.deck.is_some());
    let start = |t: &mut Table, id: u8| {
        t.wait(0.5);
        t.g.act(id, Act::Spin(radio, "Ma chanson".into()));
        assert_eq!(own(t), (true, true));
    };
    // Une autre station, puis éteint par celui qui porte l'autoradio.
    start(&mut t, 0);
    t.wait(0.5);
    t.g.act(0, Act::Tune(radio, 2));
    assert_eq!((t.g.fix.radio, own(&t)), (2, (false, false)));
    // Lancé, il s'écrase au sol : on retombe sur la première station.
    start(&mut t, 0);
    t.g.act(0, Act::Throw { dir: [0.0, 0.5, -1.0], power: 1.0 });
    for _ in 0..120 {
        t.g.air(0);
        t.wait(STEP);
    }
    assert!((1..=radio::LAST).contains(&t.g.fix.radio) && !own(&t).1, "{}", t.g.fix.radio);
    // Ramassé par l'autre pendant que l'on joue : on peut encore arrêter sa musique, et rien d'autre.
    t.grab(0, Item::Boombox);
    start(&mut t, 0);
    t.g.act(0, Act::Drop);
    t.grab(1, Item::Boombox);
    t.wait(0.5);
    t.g.act(0, Act::Tune(radio, 4));
    assert_eq!(own(&t), (true, true));
    t.g.act(0, Act::Tune(radio, 0));
    assert_eq!((t.g.fix.radio, own(&t)), (0, (false, false)));
    // Il part, elle s'arrête. Il relance son jeu, elle s'arrête aussi.
    for back in [false, true] {
        start(&mut t, 1);
        if !back {
            t.g.leave(1);
        }
        t.g.join("Test 1", Looks::default(), [1; 16]).unwrap();
        assert_eq!((t.g.fix.radio, own(&t)), (0, (false, false)));
        if !back {
            t.grab(1, Item::Boombox);
        }
    }
    // Au matin, plus rien ne joue.
    start(&mut t, 1);
    t.g.act(0, Act::Lobby);
    t.g.act(0, Act::Start(15));
    assert_eq!((t.g.fix.radio, own(&t)), (0, (false, false)));
}

/// Arrêter sa propre musique ne se refuse jamais : ni parce que l'on vient de toucher au bouton, ni parce que l'on est dans les
/// bras de quelqu'un, ni pendant la remise des prix. Éteindre celle des autres, si.
#[test]
fn ones_own_song_can_always_be_stopped() {
    let mut t = Table::new(2);
    let radio = t.grab(0, Item::Boombox);
    let start = |t: &mut Table| {
        t.wait(0.5);
        t.g.act(0, Act::Spin(radio, "Ma chanson".into()));
        assert_eq!(t.g.fix.radio, radio::OWN);
    };
    let refused = |t: &mut Table| {
        t.g.act(1, Act::Tune(radio, 0));
        assert_eq!(t.g.fix.radio, radio::OWN, "ce n'est pas la sienne");
    };
    let stopped = |t: &mut Table| {
        t.g.act(0, Act::Tune(radio, 0));
        assert_eq!((t.g.fix.radio, t.g.fix.deck.is_none()), (0, true));
    };
    // Dans la foulée.
    start(&mut t);
    refused(&mut t);
    stopped(&mut t);
    // Porté.
    start(&mut t);
    t.go(1, t.at[0] + vec3(0.8, 0.0, 0.0));
    t.g.act(1, Act::Grab(0));
    assert_eq!(t.info(0).by, Some(1));
    stopped(&mut t);
    t.g.act(1, Act::Drop);
    t.wait(2.0);
    // Sur le podium.
    if t.info(0).hold.is_none() {
        t.grab(0, Item::Boombox);
    }
    start(&mut t);
    t.g.act(0, Act::Skip(1));
    assert!(matches!(t.g.stage, Stage::Ceremony(_)));
    refused(&mut t);
    stopped(&mut t);
}

/// Roule tout droit, comme un vrai vélo le raconterait à l'hôte ; `behind` est assis derrière.
fn ride(t: &mut Table, id: u8, behind: Option<u8>, vel: Vec3, stance: Stance, seconds: f32) {
    let yaw = vel.x.atan2(vel.z);
    for _ in 0..(seconds / STEP) as usize {
        t.hear();
        let at = t.at[id as usize] + vel * STEP;
        t.at[id as usize] = at.with_y(island().ground(at.x, at.z));
        for (who, stance) in [(Some(id), stance), (behind, Stance::Pillion)] {
            if let Some(who) = who {
                t.at[who as usize] = t.at[id as usize];
                t.g.motion(who, Motion { at: t.at[id as usize].to_array(), yaw, vel: vel.to_array(), stance: stance as u8, pace: 1.0 });
            }
        }
        t.g.step();
    }
    t.hear();
}

#[test]
fn the_gang_left_four_bicycles() {
    let mut t = Table::new(1);
    for (k, item) in Item::GANG.into_iter().enumerate() {
        assert_eq!(t.info(0).secrets & (1 << secret::GANG), 0, "trop tôt : {k} essayés");
        let (bike, at) = t.item(item);
        t.go(0, at + vec3(0.7, 0.0, 0.0));
        t.g.act(0, Act::Ride(bike));
        assert_eq!(t.info(0).ride, Some(bike), "{}", item.name());
        t.g.act(0, Act::Stop);
    }
    assert_ne!(t.info(0).secrets & (1 << secret::GANG), 0, "les quatre sont essayés");
}

#[test]
fn a_bicycle_follows_through_the_ring_and_never_keeps_anyone() {
    let mut t = Table::new(3);
    let (bike, at) = t.item(Item::Bike);
    for k in 0..3 {
        t.go(k, at + vec3(0.7, 0.0, 0.0));
    }
    // À pied, personne ne s'envole.
    t.g.act(0, Act::Found(secret::HOME as u8));
    assert!(!t.found(0, secret::HOME));
    t.g.act(0, Act::Ride(bike));
    t.g.act(1, Act::Sit(Some(Seat::Rack(bike))));
    t.g.act(0, Act::Found(secret::HOME as u8));
    assert!(t.found(0, secret::HOME) && t.info(1).seat.is_some());

    // L'anneau fait descendre tout le monde chez les joueurs : à chaque passage, l'hôte redit qui conduit.
    for (k, name) in ["anneauA", "anneauB", "anneauA"].into_iter().enumerate() {
        wide_open(&mut t);
        t.go(0, island().spot(name).local(0.0, 0.4, 0.2));
        let from = t.at[0];
        t.g.act(0, Act::Cross(k as u8 % 2));
        assert_eq!(t.info(1).fx, Some(Fx::Afar), "le copain derrière disparaît aussi");
        t.wait(Ring::TRIP - 0.1);
        t.g.news();
        t.wait(0.2);
        assert!(t.at[0].distance(from) > 50.0, "{name}");
        let told = t.g.news().unwrap_or_else(|| panic!("{name} : personne n'est prévenu"));
        assert_eq!(told.player(0).unwrap().ride, Some(bike));
    }
    assert_eq!(t.info(1).seat, Some(Seat::Rack(bike)), "le copain derrière est du voyage");

    // Son propre jeu a vu l'anneau passer avant celui du conducteur : cela ne compte pas.
    t.go(1, island().spot("anneauB").local(0.0, 0.4, 0.2));
    t.g.act(1, Act::Cross(1));
    assert!(t.info(1).fx != Some(Fx::Afar) && t.info(1).seat.is_some());
    // De la pièce qui n'existe pas, on ressort par le puits, avec armes et bagages, même si la plage a fermé son iris.
    t.g.fix.ring = Ring::Open { since: t.g.tick, from: 0, to: Call::Ring(2) };
    t.g.fix.iris[0] = true;
    t.go(0, island().spot("anneauC").local(0.0, 0.4, 0.2));
    t.g.act(0, Act::Cross(2));
    t.wait(Ring::TRIP + 0.1);
    assert!(t.at[0].y > 0.0 && t.info(0).ride == Some(bike), "sorti en {} sans le vélo", t.at[0]);
    // Un vélo ne s'envole pas : il attend à côté du puits, les roues au sol, et pas dans le trou.
    let (at, well) = (t.at[0], island().spot("puits").at);
    let gap = (at - well).with_y(0.0).length();
    assert!((3.4..4.6).contains(&gap) && (at.y - island().ground(at.x, at.z)).abs() < 0.3, "à {gap} m du puits, en {at}");

    // Celui qui s'en va laisse le vélo, et le copain à pied.
    let at = t.at[0];
    t.go(1, at);
    t.go(2, at);
    t.g.leave(0);
    t.g.step();
    assert_eq!((t.info(0).ride, t.info(1).seat), (None, None));
    t.g.act(2, Act::Ride(bike));
    assert_eq!(t.info(2).ride, Some(bike));
    // Attrapé au vol, on lâche le guidon.
    t.g.act(1, Act::Grab(2));
    assert_eq!((t.info(2).ride, t.info(2).by), (None, Some(1)));
}

#[test]
fn a_bicycle_takes_two_and_mows_down_the_rest() {
    let mut t = Table::new(3);
    let isle = island();
    let ground = Ground::new(isle.clone());
    let label = |t: &Table, me: u8, act: &Act| {
        let state = t.g.state();
        let view = View {
            island: &isle,
            places: &ground.places,
            state: &state,
            me,
            at: t.at[me as usize],
            yaw: 0.0,
            now: 0.0,
            bodies: &|id| t.g.whereabouts(id),
        };
        offers(&view).into_iter().find(|o| o.act == *act).map(|o| o.label)
    };
    let (bike, at) = t.item(Item::Bike);
    for k in 0..3 {
        t.go(k, at + vec3(0.7, 0.0, 0.0));
    }
    // Personne devant : personne derrière.
    t.g.act(1, Act::Sit(Some(Seat::Rack(bike))));
    assert_eq!(t.info(1).seat, None);
    assert_eq!(label(&t, 0, &Act::Ride(bike)).as_deref(), Some("Enfourcher le vélo"));
    t.g.act(0, Act::Ride(bike));
    t.g.act(1, Act::Ride(bike));
    assert_eq!((t.info(0).ride, t.info(1).ride), (Some(bike), None));
    assert_eq!(label(&t, 1, &Act::Sit(Some(Seat::Rack(bike)))).as_deref(), Some("Monter derrière Test 0"));
    t.g.act(1, Act::Sit(Some(Seat::Rack(bike))));
    t.g.act(2, Act::Sit(Some(Seat::Rack(bike))));
    assert_eq!((t.info(1).seat, t.info(2).seat), (Some(Seat::Rack(bike)), None), "il n'y a qu'un porte-bagages");
    // Dring, mais pas trop vite.
    t.heard.clear();
    t.g.act(0, Act::Ring);
    t.g.act(0, Act::Ring);
    t.g.act(1, Act::Ring);
    t.hear();
    assert_eq!(t.heard.iter().filter(|e| matches!(e.1, Event::Honk { item: Item::Bike, .. })).count(), 1);

    // À deux, un moment : ça compte pour les deux.
    let north = vec3(0.0, 0.0, 6.0);
    t.at[0] = vec3(0.0, 0.0, 10.0);
    for _ in 0..3 {
        ride(&mut t, 0, Some(1), north, Stance::Pedal, 1.0);
        ride(&mut t, 0, Some(1), -north, Stance::Pedal, 1.0);
    }
    assert!(t.did(0, Prank::Tandem) && t.did(1, Prank::Tandem));
    assert!(t.g.whereabouts(bike).unwrap().distance(t.at[0]) < 1.0);

    // Quelqu'un regarde ailleurs.
    let who = t.g.whereabouts(Who::Barnabe.body()).unwrap();
    t.at[0] = who - vec3(0.0, 0.0, 5.0);
    ride(&mut t, 0, Some(1), vec3(0.0, 0.0, 8.0), Stance::Pedal, 0.8);
    assert!(t.did(0, Prank::HitAndRun));
    // Le passager, lui, n'est pas renversé ; un autre joueur, si.
    assert!(!t.heard.iter().any(|e| matches!(e.1, Event::Launch { player: 1, .. })));
    t.at[2] = vec3(0.0, isle.ground(0.0, 16.0), 16.0);
    t.go(2, t.at[2]);
    t.at[0] = vec3(0.0, 0.0, 11.0);
    ride(&mut t, 0, Some(1), vec3(0.0, 0.0, 8.0), Stance::Pedal, 0.8);
    assert!(t.heard.iter().any(|e| matches!(e.1, Event::Launch { player: 2, .. })));

    // On descend : le vélo reste là, et le passager se retrouve à pied.
    t.g.act(0, Act::Stop);
    t.wait(1.0);
    assert_eq!((t.info(0).ride, t.info(1).seat), (None, None));
    assert!(t.g.whereabouts(bike).unwrap().distance(t.at[0]) < 1.5);

    // Au fond du lac, il rentre chez lui tout seul.
    t.g.act(0, Act::Ride(bike));
    assert_eq!(t.info(0).ride, Some(bike));
    let lake = world::island::LAKE;
    t.at[0] = vec3(lake.x, 0.0, lake.y);
    ride(&mut t, 0, None, vec3(0.0, 0.0, 0.1), Stance::Pedal, 0.2);
    ride(&mut t, 0, None, vec3(0.0, 0.0, 0.1), Stance::Swim, 0.2);
    assert_eq!(t.info(0).ride, None);
    t.wait(6.0);
    assert!(t.g.whereabouts(bike).unwrap().distance(at) < 1.0, "{:?}", t.g.whereabouts(bike));
}

/// Ressort ce que montre la case `k`, une fois la main libre de fouiller.
fn unpack(t: &mut Table, k: u8) {
    t.wait(0.3);
    let make = t.info(0).bag.get(k as usize).copied().unwrap_or(Make { item: Item::Pie, fish: None });
    t.g.act(0, Act::Unpack(k, make));
}
/// De quoi jouer : des boutons ramassés sur l'île, puis un tour au casino.
fn rich(t: &mut Table, id: u8, coins: u16) {
    for b in buttons(&island()) {
        if t.info(id).purse >= coins {
            break;
        }
        t.go(id, b - Vec3::Y * 0.5);
        t.wait(0.3);
    }
    assert!(t.info(id).purse >= coins);
}
fn at(place: Place) -> Vec3 {
    Places::new(&island()).at(place, &island(), 0).unwrap().0 + Vec3::Y * 0.3
}

#[test]
fn a_bag_holds_six_small_things() {
    let mut t = Table::new(2);
    // Rien en main, rien à ranger.
    t.g.act(0, Act::Stow);
    unpack(&mut t, 0);
    assert!(t.info(0).bag.is_empty() && t.info(0).hold.is_none());
    let pie = t.grab(0, Item::Pie);
    t.g.act(0, Act::Stow);
    assert_eq!((t.info(0).hold, t.info(0).bag.len()), (None, 1));
    assert!(t.g.whereabouts(pie).is_none_or(|p| p.y < -50.0) || t.g.state().props.iter().all(|p| p.id != pie), "la tarte a quitté l'étal");
    // Ce qui est trop gros reste dehors.
    t.grab(0, Item::Sheep);
    t.g.act(0, Act::Stow);
    assert_eq!(t.info(0).bag.len(), 1);
    unpack(&mut t, 0);
    assert_eq!(t.info(0).bag.len(), 1, "les mains sont prises par le mouton");
    t.g.act(0, Act::Drop);
    // On échange ce que l'on tient contre ce que l'on range.
    t.grab(0, Item::Bucket);
    unpack(&mut t, 0);
    let held = |t: &Table| t.info(0).hold.and_then(|h| t.g.state().props.iter().find(|p| p.id == h).map(|p| p.item));
    assert_eq!((held(&t), t.info(0).bag[0].item), (Some(Item::Pie), Item::Bucket));
    unpack(&mut t, 9);
    assert_eq!(held(&t), Some(Item::Pie));
    // Six, et pas sept : les tomates du marché y passent.
    for n in 2..=game::BAG {
        t.g.act(0, Act::Stow);
        assert_eq!(t.info(0).bag.len(), n);
        t.grab(0, [Item::Tomato, Item::Apple, Item::Carrot][n % 3]);
    }
    t.g.act(0, Act::Stow);
    assert!(t.info(0).bag.len() == game::BAG && t.info(0).hold.is_some());
    // L'état passe le fil, besace comprise.
    let s = t.g.state();
    assert_eq!(decode::<State>(&encode(&s)), Some(s));
}

#[test]
fn elbow_to_elbow_the_games_come_first() {
    let mut t = Table::new(2);
    let i = island();
    let places = Places::new(&i);
    let first = |t: &mut Table, spot: Vec3| {
        t.go(0, spot);
        t.go(1, spot + vec3(0.9, 0.0, 0.0));
        let state = t.g.state();
        let bodies = |id: BodyId| t.g.whereabouts(id);
        let all = offers(&View {
            island: &i,
            places: &places,
            state: &state,
            me: 0,
            at: spot,
            yaw: 1.57,
            now: t.g.tick as f32 * STEP,
            bodies: &bodies,
        });
        let mine = all.into_iter().filter(|o| o.key == Key::Use).map(|o| o.act).collect::<Vec<_>>();
        assert!(mine.contains(&Act::Grab(1)), "le voisin reste à portée : {mine:?}");
        mine[0].clone()
    };
    for place in [Place::Table, Place::Slot(1), Place::Window] {
        let spot = at(place) + if place == Place::Table { vec3(0.0, 0.0, 2.4) } else { Vec3::ZERO };
        assert_eq!(first(&mut t, spot), Act::Use(place));
    }
    // Ailleurs, le voisin s'attrape comme avant.
    assert_eq!(first(&mut t, vec3(-3.0, 0.4, 24.0)), Act::Grab(1));
}

#[test]
fn the_house_refuses_impossible_bets() {
    let mut t = Table::new(2);
    let bet = |t: &mut Table, on: On, wager: Wager| {
        t.g.act(0, Act::Bet { on, wager });
        t.g.fix.wheel.bets.len()
    };
    rich(&mut t, 0, 8);
    let purse = t.info(0).purse;
    // De loin, on ne mise pas.
    assert_eq!(bet(&mut t, On::Red, Wager::Buttons(1)), 0);
    t.go(0, at(Place::Table));
    for (on, wager) in [
        (On::Red, Wager::Buttons(0)),
        (On::Red, Wager::Buttons(11)),
        (On::Number(37), Wager::Buttons(1)),
        (On::Dozen(3), Wager::Buttons(1)),
        (On::Red, Wager::Bag(0, Make { item: Item::Pie, fish: None })),
        (On::Red, Wager::Bag(200, Make { item: Item::Pie, fish: None })),
        (On::Red, Wager::Hand),
    ] {
        assert_eq!(bet(&mut t, on, wager), 0, "{on:?} {wager:?}");
    }
    assert_eq!(t.info(0).purse, purse);
    // Une vraie mise, que l'on reprend.
    assert_eq!(bet(&mut t, On::Red, Wager::Buttons(2)), 1);
    assert_eq!((bet(&mut t, On::Red, Wager::Buttons(1)), t.g.fix.wheel.bets[0].stake), (1, Stake::Buttons(3)), "la pile monte");
    assert_eq!(t.info(0).purse, purse - 3);
    t.g.act(1, Act::Unbet);
    assert_eq!(t.g.fix.wheel.bets.len(), 1, "on ne reprend que les siennes");
    t.g.act(0, Act::Unbet);
    assert_eq!((t.info(0).purse, t.g.fix.wheel.phase), (purse, Phase::Idle));
    // Six cases, pas sept.
    for n in 1..=8 {
        bet(&mut t, On::Number(n), Wager::Buttons(1));
    }
    assert_eq!((t.g.fix.wheel.bets.len(), t.info(0).purse), (6, purse - 6));
    // La bille roule : les jeux sont faits. Elle dit la même chose à la fin qu'au début.
    t.g.act(0, Act::Roll);
    t.wait(0.2);
    let Phase::Rolling { n, .. } = t.g.fix.wheel.phase else { panic!("{:?}", t.g.fix.wheel.phase) };
    assert_eq!(bet(&mut t, On::Red, Wager::Buttons(1)), 6);
    t.wait(Wheel::ROLL + 0.2);
    assert!(matches!(t.g.fix.wheel.phase, Phase::Done { n: m, .. } if m == n));
    assert_eq!(t.info(0).purse, purse - 6 + if (1..=6).contains(&n) { 36 } else { 0 });
    // Aux machines : la bonne pièce, dans la bonne machine, et de près.
    let purse = t.info(0).purse;
    t.g.act(0, Act::Pull { k: 0, wager: Wager::Buttons(1) });
    t.go(0, at(Place::Slot(2)));
    for (k, n) in [(2, 1), (2, 4), (3, 1), (200, 1), (0, 1)] {
        t.g.act(0, Act::Pull { k, wager: Wager::Buttons(n) });
        assert_eq!(t.info(0).purse, purse, "machine {k}, {n} boutons");
    }
    // La vitrine ne fait pas crédit, et l'on ne porte pas ce que l'on n'a pas gagné.
    t.go(0, at(Place::Window));
    let prize = t.g.fix.window[4];
    t.g.act(0, Act::Shop { k: 4, prize });
    t.g.act(0, Act::Shop { k: 9, prize });
    t.g.act(0, Act::PutOn(14));
    assert_eq!((t.info(0).purse, t.info(0).trunk, t.info(0).looks.suit, t.info(0).hat), (purse, 0, None, None));
    // Le score, lui, n'a bougé que des bêtises.
    let (score, before) = (t.info(0).score, t.info(0).pranks);
    t.go(0, at(Place::Table));
    bet(&mut t, On::Odd, Wager::Buttons(1));
    t.g.act(0, Act::Roll);
    t.wait(Wheel::ROLL + 0.4);
    assert!(t.info(0).score == score || t.info(0).pranks != before);
}

#[test]
fn someone_leaves_while_the_ball_rolls() {
    let mut t = Table::new(3);
    for id in 0..3 {
        rich(&mut t, id, 3 + 3 * u16::from(id));
        t.go(id, at(Place::Table) + vec3(0.6 * f32::from(id), 0.0, 0.0));
        t.g.act(id, Act::Bet { on: On::Black, wager: Wager::Buttons(1) });
    }
    assert_eq!(t.g.fix.wheel.bets.len(), 3);
    // Deux sont prêts, le troisième s'en va : on ne l'attend plus.
    t.g.act(0, Act::Roll);
    t.g.act(1, Act::Roll);
    t.wait(0.5);
    assert!(matches!(t.g.fix.wheel.phase, Phase::Open { .. }));
    t.g.leave(2);
    for _ in 0..20 {
        t.g.step();
    }
    assert!(matches!(t.g.fix.wheel.phase, Phase::Rolling { .. }), "{:?}", t.g.fix.wheel.phase);
    // Un autre part pendant que la bille roule ; le tour se finit sans lui.
    t.g.leave(1);
    t.at.truncate(1);
    t.wait(Wheel::ROLL + Wheel::REST + 1.0);
    assert!(t.g.fix.wheel.phase == Phase::Idle && t.g.fix.wheel.past.len() == 1 && t.g.fix.wheel.bets.is_empty());
    // Personne ne dit qu'il est prêt : au bout du compte à rebours, la bille part quand même.
    t.g.act(0, Act::Bet { on: On::Red, wager: Wager::Buttons(1) });
    t.wait(Wheel::OPEN - 1.0);
    assert!(matches!(t.g.fix.wheel.phase, Phase::Open { .. }));
    t.wait(1.5);
    assert!(matches!(t.g.fix.wheel.phase, Phase::Rolling { .. }));
}

#[test]
fn what_is_won_is_worn_and_kept() {
    let mut t = Table::new(2);
    // La malle d'hier suit son propriétaire ; on n'y met pas n'importe quoi.
    t.g.act(0, Act::Trunk(1 | 1 << 18 | 1 << 31));
    t.g.act(0, Act::PutOn(18));
    t.g.act(0, Act::PutOn(0));
    t.g.act(0, Act::PutOn(5));
    assert_eq!((t.info(0).looks.outfit(), t.info(0).hat, t.info(0).trunk), (5, Some(Hat::Visor), 1 | 1 << 18));
    t.g.act(0, Act::PutOn(18));
    assert_eq!(t.info(0).looks.outfit(), 0);
    // Un inconnu ne prétend pas porter une couronne.
    t.g.act(1, Act::Looks("Test".into(), Looks { torso: 99, hat: Some(Hat::Crown), ..Looks::default() }));
    assert!(t.info(1).looks.outfit() < 3 && t.info(1).looks.hat.is_none());
    // La croupière accueille une fois par jour, et la vitrine vend.
    t.go(0, at(Place::Table));
    let purse = t.info(0).purse;
    t.wait(1.0);
    t.g.act(0, Act::Talk(Who::Fortunee.body()));
    t.g.act(0, Act::Talk(Who::Fortunee.body()));
    assert_eq!(t.info(0).purse, purse + 5);
    t.go(0, at(Place::Window));
    let k = t.g.fix.window[0] as usize;
    t.g.act(0, Act::Shop { k: 0, prize: k as u8 });
    t.hear();
    if k == 0 {
        assert_eq!(t.info(0).purse, purse + 5, "déjà dans la malle");
    } else {
        assert_eq!(t.info(0).purse, purse + 1);
        assert!(t.heard.iter().any(|e| e.1 == Event::Won { player: 0, prize: k as u8 }));
        assert_ne!(t.g.fix.window[0] as usize, k, "la place est regarnie");
    }
}

#[test]
fn three_punches_and_the_machine_sulks() {
    let mut t = Table::new(1);
    rich(&mut t, 0, 2);
    let spot = island().spot("machine1");
    t.go(0, spot.local(0.0, 0.3, 1.0));
    for _ in 0..3 {
        t.g.act(0, Act::Punch { dir: [-spot.yaw.sin(), 0.0, -spot.yaw.cos()] });
        t.wait(0.8);
    }
    assert!(t.did(0, Prank::Tilt) && t.heard.iter().any(|e| e.1 == Event::Tilt { player: 0, k: 1 }));
    let purse = t.info(0).purse;
    t.g.act(0, Act::Pull { k: 1, wager: Wager::Buttons(2) });
    assert_eq!(t.info(0).purse, purse, "elle boude");
    t.wait(8.0);
    t.g.act(0, Act::Pull { k: 1, wager: Wager::Buttons(2) });
    assert_eq!(t.info(0).purse, purse - 2);
}

#[test]
fn the_village_cannot_resist_a_tune() {
    let mut t = Table::new(1);
    let radio = t.grab(0, Item::Boombox);
    t.go(0, vec3(0.0, 3.5, 9.0));
    let posts: Vec<Option<Vec3>> = (0..16).map(|k| t.g.whereabouts(FOLK + k)).collect();
    t.g.act(0, Act::Tune(radio, radio::LAST));
    t.wait(20.0);
    assert!(t.did(0, Prank::BlockParty));
    let dancing = |t: &Table| t.g.snaps().iter().flat_map(|s| s.poses.clone()).filter(|p| p.stance() == Stance::Dance).count();
    assert!(dancing(&t) >= 3, "{}", dancing(&t));
    // Éteint, chacun retourne à ses affaires.
    t.g.act(0, Act::Tune(radio, 0));
    t.wait(25.0);
    assert_eq!((t.g.fix.radio, dancing(&t)), (0, 0));
    let back = (0..16).filter(|k| posts[*k as usize].zip(t.g.whereabouts(FOLK + k)).is_some_and(|(a, b)| a.distance(b) < 2.0)).count();
    assert!(back >= 10, "{back}");
}

/// Suit la piste d'un point à l'autre, à cette allure, comme le jeu de quelqu'un le raconterait à l'hôte.
fn race(t: &mut Table, id: u8, (from, to): (f32, f32), pace: f32) {
    let island = island();
    let mut s = from;
    while (to - from).signum() * (to - s) > 0.0 {
        t.hear();
        s += pace * STEP;
        let spot = island.track.beside(s, 0.4);
        let vel = (spot.at - t.at[id as usize]) / STEP;
        t.at[id as usize] = spot.at;
        t.g.motion(id, Motion { at: spot.at.to_array(), yaw: spot.yaw, vel: vel.to_array(), stance: Stance::Drive as u8, pace: 1.0 });
        t.g.step();
    }
    t.hear();
}

fn laps(t: &mut Table) -> Vec<(u8, f32, bool, bool)> {
    let laps = t.heard.iter().filter_map(|(_, e)| match e {
        Event::Lap { player, time, best, record } => Some((*player, *time, *best, *record)),
        _ => None,
    });
    let all = laps.collect();
    t.heard.clear();
    all
}

#[test]
fn only_a_whole_lap_counts() {
    let mut t = Table::new(2);
    let length = island().track.length;
    let karts = |t: &Table| t.g.state().props.iter().filter(|p| p.item == Item::Kart).count();
    assert_eq!(karts(&t), 8);
    // À pied, même au pas de course, le circuit n'intéresse personne.
    race(&mut t, 1, (length - 20.0, 2.0 * length + 5.0), 12.0);
    assert!(laps(&mut t).is_empty() && t.info(1).lap.is_none());
    for id in 0..2 {
        let state = t.g.state();
        let free = |p: &&PropInfo| p.item == Item::Kart && !state.players.iter().any(|q| q.ride == Some(p.id));
        let kart = state.props.iter().find(free).unwrap().id;
        t.go(id, t.g.whereabouts(kart).unwrap() + vec3(-0.9, 0.0, 0.0));
        t.g.act(id, Act::Ride(kart));
        assert_eq!(t.info(id).ride, Some(kart));
    }
    race(&mut t, 0, (length - 10.0, length + 5.0), 14.0);
    assert_eq!(t.info(0).lap.map(|l| l.done), Some(0));
    race(&mut t, 0, (5.0, length + 2.0), 14.0);
    let done = laps(&mut t);
    assert!(matches!(done[..], [(0, time, true, true)] if (time - length / 14.0).abs() < 0.06), "{done:?}");
    assert_eq!(t.info(0).lap.map(|l| l.done), Some(1));
    // Le deuxième tour, moins bon, ne bat rien ; un autre plus rapide, si.
    race(&mut t, 0, (2.0, length + 2.0), 12.0);
    assert!(matches!(laps(&mut t)[..], [(0, _, false, false)]));
    race(&mut t, 1, (length - 10.0, 2.0 * length + 2.0), 15.0);
    assert!(matches!(laps(&mut t)[..], [(1, _, true, true)]));
    assert_eq!(t.g.state().lap.map(|l| l.0), Some(1));
    // Ni par le raccourci, ni à l'envers.
    race(&mut t, 0, (2.0, 40.0), 14.0);
    race(&mut t, 0, (length - 40.0, length + 2.0), 14.0);
    race(&mut t, 0, (length, -length * 1.2), -14.0);
    assert!(laps(&mut t).is_empty());
    // Descendu du bolide, on ne tourne plus.
    t.g.act(0, Act::Stop);
    t.wait(0.2);
    assert!(t.info(0).lap.is_none());
    // Un petit détour par la fontaine.
    assert!(!t.did(1, Prank::JoyRide));
    t.at[1] = vec3(-9.0, 0.0, 7.0);
    ride(&mut t, 1, None, vec3(8.0, 0.0, 0.0), Stance::Drive, 0.6);
    assert!(t.did(1, Prank::JoyRide));
}

#[test]
fn everyone_races_in_a_kart_of_their_own() {
    let mut t = Table::new(3);
    let parked = |t: &Table, k: usize| t.g.state().props.iter().find(|p| p.item == Item::Kart && kart(p.id) == k).unwrap().id;
    let look = |t: &Table, id: u8| kart(t.info(id).ride.expect("au volant"));
    // Deux joueurs essaient le Requin, l'un après l'autre ; le troisième ne choisit rien.
    for id in [1, 2] {
        let shark = parked(&t, 5);
        t.go(id, t.g.whereabouts(shark).unwrap() + vec3(-0.9, 0.0, 0.0));
        t.g.act(id, Act::Ride(shark));
        assert_eq!(look(&t, id), 5);
        t.g.act(id, Act::Stop);
        t.wait(0.3);
    }
    t.g.begin_flash(FlashKind::GrandPrix);
    t.wait(0.5);
    let state = t.g.state();
    let rides = state.players.iter().map(|p| p.ride).chain(state.folk.iter().filter(|f| f.ride.is_some()).map(|f| f.ride));
    let mut looks: Vec<_> = rides.map(|r| kart(r.expect("personne à pied"))).collect();
    assert!(look(&t, 1) == 5 && look(&t, 2) != 5, "{looks:?}");
    looks.sort_unstable();
    looks.dedup();
    assert_eq!(looks.len(), 6, "deux bolides pareils sur la grille : {looks:?}");
}

#[test]
fn the_grand_prix_is_won_on_the_track() {
    let length = island().track.length;
    let whole = (length - 10.0, f32::from(LAPS + 1) * length + 1.0);
    let parked = |t: &Table| t.g.state().props.iter().find(|p| p.item == Item::Kart).unwrap().id;
    let mut t = Table::new(2);
    // Quatre tours pour rien, puis la liaison tombe juste avant le départ.
    let kart = parked(&t);
    t.go(1, t.g.whereabouts(kart).unwrap() + vec3(-0.9, 0.0, 0.0));
    t.g.act(1, Act::Ride(kart));
    race(&mut t, 1, whole, 15.0);
    assert_eq!(laps(&mut t).len(), usize::from(LAPS));
    t.g.leave(1);
    t.g.begin_flash(FlashKind::GrandPrix);
    t.g.join("Test 1", Looks::default(), [1; 16]).unwrap();
    // Celui qui revient ne court pas, et personne ne l'attend. Au rouge, rien ne compte.
    race(&mut t, 0, (length - 10.0, 2.0 * length), 70.0);
    t.wait(circuit::LIGHTS);
    let flash = t.g.state().flash.expect("la course commence à peine");
    assert!(laps(&mut t).is_empty() && !flash.order.contains(&1) && flash.scores.iter().all(|s| s.1 < 80), "{flash:?}");
    // Le bolide de Mamie Groseille est à Mamie Groseille.
    let hers = t.g.state().folk.iter().find_map(|f| f.ride).unwrap();
    t.go(1, t.g.whereabouts(hers).unwrap());
    t.at[1] = t.g.whereabouts(hers).unwrap();
    t.g.motion(1, Motion { at: t.at[1].to_array(), ..Default::default() });
    t.g.act(1, Act::Ride(hers));
    assert_eq!(t.info(1).ride, None);
    // Même de porte en porte, un tour prend le temps d'un tour.
    race(&mut t, 0, whole, 200.0);
    race(&mut t, 0, whole, 20.0);
    let done = laps(&mut t);
    assert!(done.len() == usize::from(LAPS) && done.iter().all(|l| l.1 > 7.0), "{done:?}");
    t.wait(0.1);
    assert!(t.g.state().flash.is_none(), "on attend quelqu'un qui ne court pas");
}

#[test]
fn a_silent_driver_runs_nobody_over() {
    let mut t = Table::new(1);
    let vel = vec3(9.0, 0.0, 0.0);
    t.g.motion(0, Motion { at: t.at[0].to_array(), vel: vel.to_array(), stance: Stance::Drive as u8, pace: 1.0, yaw: 0.0 });
    t.g.step();
    assert_eq!(t.g.player(0).unwrap().vel, vel);
    // Le menu s'ouvre : plus un mot.
    (0..30).for_each(|_| t.g.step());
    let p = t.g.player(0).unwrap();
    assert_eq!((p.vel, p.pace), (Vec3::ZERO, 0.0));
}

#[test]
fn the_grand_prix_starts_on_green_and_gives_the_karts_back() {
    let length = island().track.length;
    let karts = |t: &Table| t.g.state().props.iter().filter(|p| p.item == Item::Kart).count();
    let rivals = |t: &Table| t.g.state().folk.iter().filter(|f| f.ride.is_some()).count();
    let mut t = Table::new(2);
    t.g.begin_flash(FlashKind::GrandPrix);
    t.wait(0.5);
    assert_eq!((karts(&t), rivals(&t)), (8 + 6, 4));
    assert!(t.info(0).ride.is_some() && t.info(1).ride.is_some());
    // Rouge : personne ne bouge, et Mamie Groseille ronge son frein.
    let granny = |t: &Table| t.g.whereabouts(Who::Groseille.body()).unwrap();
    let from = granny(&t);
    t.wait(circuit::LIGHTS - 1.0);
    assert!(granny(&t).distance(from) < 0.1);
    t.wait(3.0);
    assert!(granny(&t).distance(from) > 4.0, "Mamie Groseille n'a pas vu le vert");
    // Le premier joueur fait la course de sa vie ; le second cueille des pâquerettes.
    race(&mut t, 0, (-4.0, f32::from(LAPS) * length + 1.0), 21.0);
    assert_eq!(laps(&mut t).len(), usize::from(LAPS));
    let flash = t.g.state().flash.expect("les autres courent encore");
    assert_eq!(flash.order.len(), 6);
    assert_eq!((flash.order[0], flash.order[5]), (0, 1), "{:?}", flash.order);
    assert!(flash.scores[0] == (0, 100));
    t.wait(24.0);
    let over = t
        .heard
        .iter()
        .find_map(|(_, e)| if let Event::FlashOver { order, text, .. } = e { Some((order.clone(), text.clone())) } else { None });
    let (order, text) = over.expect("le Grand Prix finit");
    assert!(order.len() == 6 && order[0] == 0 && text.starts_with("Test 0"), "{order:?} {text}");
    assert_eq!((karts(&t), rivals(&t), t.info(0).ride, t.info(1).ride), (8, 0, None, None));

    // Sans adversaire à leur taille, les villageois bouclent leurs quatre tours, et ne laissent que des miettes.
    let mut t = Table::new(1);
    t.g.begin_flash(FlashKind::GrandPrix);
    let before = t.info(0).score;
    let mut seconds = 0.0;
    while t.g.state().flash.is_some_and(|f| f.order.first() != Some(&Who::Groseille.body()) || seconds < 40.0) && seconds < 80.0 {
        t.wait(1.0);
        seconds += 1.0;
    }
    t.wait(20.0);
    let order = t.g.state().flash.expect("un joueur traîne encore").order;
    assert_eq!(order[4], 0, "{order:?}");
    // Tout le monde reste sur la piste, et sur ses roues.
    let isle = island();
    for who in [Who::Groseille, Who::Lulu, Who::Pims, Who::Barnabe] {
        let at = t.g.whereabouts(who.body()).unwrap();
        assert!(isle.track.on(at) && at.y - isle.ground(at.x, at.z) < 1.5, "{who:?} en {at}");
    }
    t.wait(75.0);
    assert!(t.g.state().flash.is_none() && t.info(0).score - before < 100, "{} points pour rien", t.info(0).score - before);
}

#[test]
fn the_cable_car_takes_four_and_does_not_wait() {
    let mut t = Table::new(6);
    let isle = island();
    let ground = Ground::new(isle.clone());
    let now = |t: &Table| t.g.tick as f32 * STEP;
    let label = |t: &Table, me: u8, act: &Act| {
        let state = t.g.state();
        let bodies = |id| t.g.whereabouts(id);
        let at = t.at[me as usize];
        let view = View { island: &isle, places: &ground.places, state: &state, me, at, yaw: 0.0, now: now(t), bodies: &bodies };
        // Le premier choix seulement : c'est lui que montre la bulle.
        offers(&view).into_iter().find(|o| o.key == Key::Use).filter(|o| o.act == *act).map(|o| o.label)
    };
    let seat = |k: u8, place: u8| Act::Sit(Some(Seat::Cabin(k, place)));
    // Une cabine passe au ralenti dans la gare du village.
    let halt = |t: &Table| {
        let near = |c: &lift::Cabin| c.docked() && lift::STATIONS[0].distance(c.at.xz()) < 2.4;
        (0..lift::CABINS).map(|k| (k, isle.lift.cabin(k, now(t)))).find(|(_, c)| near(c))
    };
    let gather = |t: &mut Table, at: Vec3| t.at.iter_mut().for_each(|p| *p = at + vec3(0.6, 0.0, 0.6));
    gather(&mut t, vec3(lift::STATIONS[0].x, 4.0, lift::STATIONS[0].y));
    t.wait(1.0);
    while halt(&t).is_none() {
        t.wait(0.1);
    }
    let (k, cabin) = halt(&t).unwrap();
    gather(&mut t, cabin.at);
    t.wait(0.1);
    assert_eq!(label(&t, 0, &seat(k, 0)).as_deref(), Some("Monter dans la cabine"));
    for id in 0..4 {
        t.g.act(id, seat(k, id));
        assert_eq!(t.info(id).seat, Some(Seat::Cabin(k, id)));
    }
    assert_eq!(label(&t, 4, &seat(k, 0)), None, "elle est pleine");
    for wrong in [seat(k, 0), seat(k, 4), seat(200, 0), seat((k + 4) % lift::CABINS, 0)] {
        t.g.act(4, wrong.clone());
        assert_eq!(t.info(4).seat, None, "{wrong:?}");
    }
    // Une fois assis, c'est la cabine qui dit où l'on est, quoi qu'en dise le passager.
    t.go(3, cabin.at + Vec3::Y * 14.0);
    let there = isle.lift.cabin(k, now(&t)).place(3).0;
    assert!(t.g.whereabouts(3).unwrap().distance(there) < 0.1, "{:?} au lieu de {there}", t.g.whereabouts(3));
    // Au quai, on descend comme on veut, et la place est libre pour le suivant.
    assert_eq!(label(&t, 3, &Act::Sit(None)).as_deref(), Some("Descendre"));
    t.g.act(3, Act::Sit(None));
    assert!(!t.did(3, Prank::Plunge));
    assert_eq!(label(&t, 4, &seat(k, 3)).as_deref(), Some("Rejoindre Test 0 dans la cabine"));
    t.g.act(4, seat(k, 3));
    assert_eq!(t.info(4).seat, Some(Seat::Cabin(k, 3)));
    // On chante, faute de mieux.
    t.g.act(1, Act::Emote(Emote::Dance));
    t.hear();
    assert!(t.found(1, secret::CHORUS) && !t.found(5, secret::CHORUS));
    // En pleine ligne, on ne monte plus, mais on peut toujours sauter.
    while isle.lift.cabin(k, now(&t)).at.y < cabin.at.y + 15.0 {
        t.g.step();
    }
    let up = isle.lift.cabin(k, now(&t));
    t.go(5, up.at);
    assert_eq!(label(&t, 0, &Act::Sit(None)).as_deref(), Some("Sauter dans le vide"));
    t.g.act(0, Act::Sit(None));
    t.hear();
    assert!(t.did(0, Prank::Plunge) && t.info(0).seat.is_none());
    t.g.act(5, seat(k, 0));
    assert_eq!(t.info(5).seat, None);
}
