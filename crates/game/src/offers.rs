//! Ce que l'on peut faire là où l'on est : le client l'affiche, les robots s'en servent, et l'hôte vérifie la distance.

use world::glam::{Vec3, vec2, vec3};
use world::island::DEEP;
use world::models::models;
use world::{Growth, Island, Repose, beyond, lift, secrets};

use crate::eggs::{Egg, monolith};
use crate::folk::Who;
use crate::*;

/// Portée d'un bras, d'un corps à l'autre.
pub const ARM: f32 = 2.3;

/// Les endroits où l'on peut faire quelque chose : lesquels, où, et à quelle distance.
pub struct Places(Vec<(Place, Vec3, f32)>);

impl Places {
    pub fn new(island: &Island) -> Self {
        let s = |n: &str| island.spot(n);
        let on = |x: f32, z: f32| vec3(x, island.ground(x, z).max(0.0), z);
        let mut all = vec![
            (Place::Bell, s("cloche").at - Vec3::Y * 6.6, 2.7),
            (Place::Gate, on(72.0, 24.4), 2.7),
            (Place::Statue, s("statue").at - Vec3::Y * 2.6, 3.6),
            (Place::Scarecrow, s("epouvantail").at - Vec3::Y * 1.4, 2.6),
            (Place::Boat, vec3(8.6, 1.0, 84.0), 3.2),
            (Place::Cannon, s("canon").at - Vec3::Y * 0.8, 3.2),
            (Place::Well, s("puits").at, 3.2),
            (Place::Fire, s("campement").at, 3.2),
            (Place::Sword, s("epee").at - Vec3::Y * 0.2, 2.9),
            (Place::Sphinx, s("ilotSphinx").at, 3.6),
            (Place::Race, on(START.0, START.1), 3.0),
            (Place::Rope, s("corde").at, 2.4),
            (Place::Slate, s("ardoise").at, 2.6),
            (Place::Hoard, s("coffre").at, 2.6),
            (Place::Ruins, s("stele").at, 2.5),
            (Place::Pipe(0), s(&format!("secret{}", secret::PIPE)).at, 2.6),
            (Place::Pipe(1), s("tuyauB").at, 2.6),
            (Place::Table, s("tapis").at, 3.6),
            (Place::Window, s("vitrine").at, 2.6),
            (Place::Beyond(0), beyond::RUSH, 4.0),
            (Place::Beyond(1), beyond::ROOM + beyond::DOOR - Vec3::Z * 0.6, 2.2),
            (Place::Beyond(2), beyond::ROOM + beyond::MEMORY - Vec3::Z * 0.6, 1.6),
            (Place::Beyond(3), beyond::chair(0).at.with_y(beyond::ROOM.y), 1.9),
            (Place::Ledger, s("livre").at, 2.2),
        ];
        for k in 0..MACHINES.len() {
            all.push((Place::Slot(k as u8), s(&format!("machine{k}")).local(0.0, 0.0, 0.9), 1.7));
        }
        for (k, (x, z)) in DIGS.iter().enumerate() {
            all.push((Place::Dig(k as u8), on(*x, *z), 2.2));
        }
        for k in (0..).take_while(|k| island.spots.contains_key(&format!("porte{k}"))) {
            all.push((Place::Door(k as u8), s(&format!("porte{k}")).at, 1.9));
        }
        for k in 0..2 {
            let at = s(&format!("pupitre{k}")).at;
            all.push((Place::Desk(k), at, 2.3));
            all.push((Place::Iris(k), at, 2.3));
        }
        for k in 0..secrets::STONES.len() {
            all.push((Place::Sign(k as u8), s(&format!("signe{k}")).at, 2.5));
        }
        for k in 0..secrets::STARS.len() {
            all.push((Place::Star(k as u8), s(&format!("etoile{k}")).at, 2.0));
        }
        for (k, what) in secrets::SECRETS.iter().enumerate() {
            // Le banc se découvre en s'y asseyant pour de bon.
            if what.verb.is_empty()
                || matches!(
                    k,
                    secret::PHONE_BOX | secret::PIPE | secret::HERMIT | secret::FORT | secret::COW | secret::ZODIAC | secret::BENCH
                )
            {
                continue;
            }
            let (at, wide) = match k {
                secret::WANTED => (s("panneau").at, 0.8),
                secret::CART => (on(48.0, 9.0), 1.0),
                _ => {
                    let wide = if what.model.is_empty() || matches!(what.model, "tracks" | "footprint") {
                        0.6
                    } else {
                        let m = models().get(what.model);
                        (m.hi.x - m.lo.x).max(m.hi.z - m.lo.z) * what.scale / 2.0
                    };
                    (s(&format!("secret{k}")).at, wide)
                }
            };
            all.push((Place::Secret(k as u8), at, 1.5 + wide));
        }
        Self(all)
    }

    /// La cabine bleue ne tient pas en place : on la cherche là où elle est.
    pub fn at(&self, place: Place, island: &Island, phone: u8) -> Option<(Vec3, f32)> {
        if place == Place::Secret(secret::PHONE_BOX as u8) {
            return Some((island.nth("cabine", phone).at, 2.4));
        }
        if let Place::Wild(k) = place {
            return island.wild.get(k as usize).map(|w| (w.at, WILD));
        }
        self.0.iter().find(|p| p.0 == place).map(|p| (p.1, p.2))
    }
}

/// D'où l'on cueille des baies ou un champignon.
const WILD: f32 = 1.9;
/// Du milieu d'une cabine au quai où l'on peut encore l'attraper.
pub const BOARD: f32 = 2.7;

/// Où l'on s'assied, et à quelle distance on peut le faire. Le toboggan y est deux fois : en haut, et au pied de l'échelle.
pub fn seats(island: &Island) -> Vec<(Seat, Vec3, f32)> {
    let swing = island.spot("balancoire");
    let mut all = vec![
        (Seat::Swing(0), swing.local(-1.1, 0.0, 0.0), 1.9),
        (Seat::Swing(1), swing.local(1.1, 0.0, 0.0), 1.9),
        (Seat::Slide, island.chute[0], 2.0),
        (Seat::Slide, island.stairs[0], 1.8),
        (Seat::Sled, island.spot("luge").at, 3.2),
        (Seat::Roundabout, island.spot("tourniquet").at, 2.7),
    ];
    all.extend(island.rests.iter().enumerate().map(|(k, r)| (Seat::Rest(k as u8), r.at, 1.6)));
    all
}

impl Seat {
    /// Une seule personne à la fois.
    pub fn single(self) -> bool {
        matches!(self, Seat::Swing(_) | Seat::Rest(_) | Seat::Rack(_) | Seat::Cabin(..))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    /// E
    Use,
    /// F
    More,
    /// Clic gauche : ce que l'on fait avec l'outil que l'on tient.
    Tool,
    /// G : la besace.
    Bag,
}

/// Une chose à faire, ici et maintenant.
#[derive(Clone, PartialEq, Debug)]
pub struct Offer {
    pub key: Key,
    pub label: String,
    pub act: Act,
    pub at: Vec3,
    rank: f32,
}

/// Ce que l'on sait de la partie quand on regarde autour de soi.
pub struct View<'a> {
    pub island: &'a Island,
    pub places: &'a Places,
    pub state: &'a State,
    pub me: PlayerId,
    pub at: Vec3,
    pub yaw: f32,
    /// L'heure de l'hôte, en secondes : le téléphérique ne connaît qu'elle.
    pub now: f32,
    /// Où est chaque corps à cet instant.
    pub bodies: &'a dyn Fn(BodyId) -> Option<Vec3>,
}

/// Le bouton de l'autoradio : chez les joueurs, il ouvre le choix ; sinon, il passe au programme d'après, puis s'éteint.
fn knob(radio: BodyId, on: u8) -> (String, Act) {
    let text = if on == 0 { "Mettre de la musique" } else { "Changer de musique" };
    (text.into(), Act::Tune(radio, (on + 1) % (radio::LAST + 1)))
}

/// Tout ce que l'on peut faire, le plus évident d'abord.
pub fn offers(v: &View) -> Vec<Offer> {
    let Some(me) = v.state.player(v.me) else { return vec![] };
    let mut all: Vec<Offer> = vec![];
    let ahead = vec2(v.yaw.sin(), v.yaw.cos());
    // Près, et de préférence devant soi. `None` : hors de portée.
    let near = |at: Vec3, reach: f32| {
        let gap = at - v.at;
        let flat = vec2(gap.x, gap.z);
        let d = flat.length();
        let up = gap.y.abs();
        (d < reach && up < reach.max(2.2) && (v.at.y < DEEP) == (at.y < DEEP))
            .then(|| d + if d > 0.5 { 0.8 - 0.8 * (flat / d).dot(ahead) } else { 0.0 } + up * 0.3)
    };
    let mut add = |key: Key, rank: f32, label: String, act: Act, at: Vec3| all.push(Offer { key, label, act, at, rank });
    let use_ = Key::Use;
    let more = Key::More;

    // Occupé : une seule chose à faire.
    if me.by.is_some() || matches!(me.fx, Some(Fx::Snowman | Fx::Afar)) {
        return vec![];
    }
    if me.rod {
        match me.line.map(|l| l.pull) {
            None => {
                let to = v.at + vec3(ahead.x, 0.0, ahead.y) * 11.0;
                add(use_, 0.0, "Lancer la ligne".into(), Act::Cast { to: to.to_array() }, v.at);
            }
            Some(Pull::Wait) => add(use_, 0.0, "Ramener la ligne".into(), Act::Strike, v.at),
            Some(Pull::Bite) => add(use_, 0.0, "Ferrer !".into(), Act::Strike, v.at),
            Some(Pull::Fly | Pull::Fight) => return all,
        }
        add(more, 0.0, "Ranger la canne".into(), Act::Rod(false), v.at);
        return all;
    }
    if let Some(c) = me.carry {
        let name = v.state.player(c).map_or("…", |p| p.name.as_str());
        add(use_, 0.0, format!("Poser {name}"), Act::Drop, v.at);
        return all;
    }
    if let Some(seat) = me.seat {
        let label = match seat {
            Seat::Rest(_) => "Se relever",
            Seat::Cabin(k, _) if !v.island.lift.cabin(k, v.now).docked() => "Sauter dans le vide",
            _ => "Descendre",
        };
        add(use_, 0.0, label.into(), Act::Sit(None), v.at);
        return all;
    }
    if let Some(ride) = me.ride {
        add(use_, 0.0, "Descendre".into(), Act::Stop, v.at);
        if v.state.prop(ride).is_some_and(|p| p.item.wheels().is_some()) {
            let kart = v.state.prop(ride).is_some_and(|p| p.item == Item::Kart);
            add(more, 0.0, if kart { "Klaxonner" } else { "Sonner" }.into(), Act::Ring, v.at);
        }
        return all;
    }

    let fix = &v.state.fixtures;
    let stone = fix.scenes.iter().find(|s| s.egg == Egg::Monolith).map(|s| s.step);
    let made = me.hold.and_then(|h| v.state.prop(h)).map(|p| p.make());
    let held = made.map(|m| m.item);
    let slap = made.filter(Make::slaps).map(|m| format!("Gifler avec {}", m.name()));
    let free = held.is_none();
    let tall_hat = held.and_then(|i| i.as_hat());

    // Au casino, devant la pierre ouverte ou de l'autre côté, on est coude à coude : cela passe avant d'attraper son voisin.
    let mut packed = false;
    for (place, at, reach) in &v.places.0 {
        let Some(d) = near(*at, *reach) else { continue };
        let (place, at) = (*place, *at);
        let label: Option<String> = match place {
            Place::Bell => Some("Tirer la corde".into()),
            Place::Gate => Some(if fix.gate { "Fermer le portail" } else { "Ouvrir le portail" }.into()),
            Place::Statue => match (tall_hat, free) {
                (Some(_), _) if fix.statue_hat.is_none() => Some("Coiffer la statue".into()),
                (_, true) if !fix.moustache => Some("Dessiner une moustache".into()),
                _ => None,
            },
            Place::Scarecrow => (tall_hat.is_some() && fix.scarecrow_hat.is_none()).then(|| "Coiffer l'épouvantail".into()),
            Place::Boat => fix.moored.then(|| "Détacher la barque".into()),
            Place::Cannon => match held {
                Some(Item::Sheep) => Some("Charger le mouton".into()),
                None => Some("Se glisser dans le canon".into()),
                _ => None,
            },
            Place::Well => made.filter(|m| !m.item.cat()).map(|m| format!("Jeter {} au fond du puits", m.name())),
            Place::Door(_) => Some("Toquer, et filer".into()),
            Place::Fire => match held {
                Some(Item::Bucket) if fix.fire => Some("Éteindre le feu".into()),
                Some(Item::Fish) if fix.fire => made.filter(|m| m.edible()).map(|m| format!("Faire griller {}", m.name())),
                None if fix.fire => Some("Se reposer près du feu".into()),
                _ => None,
            },
            Place::Sword => (free && fix.sword).then(|| "Tirer l'épée".into()),
            Place::Sphinx => Some("Défier le Sphinx".into()),
            Place::Race => Some("Courir le tour de l'île".into()),
            Place::Slate => {
                let found = made.and_then(|m| m.fish).is_some_and(|f| f.k == fix.order);
                Some(if found { "Livrer la commande" } else { "Lire l'ardoise" }.into())
            }
            Place::Dig(k) => (held == Some(Item::Shovel) && fix.dug & (1 << k) == 0).then(|| "Creuser ici".into()),
            Place::Secret(k) if usize::from(k) == secret::MONOLITH => match stone {
                Some(monolith::DAWN | monolith::MIDNIGHT) => None,
                Some(monolith::OPEN | monolith::TRIP) => Some("Entrer dans la pierre".into()),
                _ => Some(secrets::SECRETS[usize::from(k)].verb.into()),
            },
            Place::Beyond(k) => match (k, stone) {
                (0, Some(monolith::TRIP)) => Some("Passer le voyage".into()),
                (1, Some(monolith::ROOM..monolith::ASLEEP)) => Some("Discuter avec l'œil".into()),
                (2, Some(monolith::ROOM..monolith::ASLEEP)) => Some("Retirer une mémoire".into()),
                (3, Some(monolith::ROOM..)) => Some("Se parler à soi-même".into()),
                _ => None,
            },
            Place::Secret(k) => Some(secrets::SECRETS[k as usize].verb.into()),
            Place::Desk(k) if fix.barred(k).is_some() => Some("Envoyer le code de l'iris".into()),
            Place::Desk(_) => (fix.ring == Ring::Shut).then(|| "Composer une adresse".into()),
            Place::Iris(k) => Some(if fix.iris[k as usize % 2] { "Ouvrir l'iris" } else { "Fermer l'iris" }.into()),
            Place::Sign(k) => (fix.signs & (1 << k) == 0).then(|| "Relever le signe".into()),
            Place::Star(k) => (fix.stars & (1 << k) == 0 && !fix.dragon).then(|| "Ramasser la boule à étoiles".into()),
            Place::Pipe(_) => Some("Descendre dans le tuyau".into()),
            Place::Rope => Some("Grimper à la corde".into()),
            Place::Hoard => Some("Fouiller le coffre".into()),
            Place::Ruins => {
                Some(if me.secrets & (1 << secret::ZODIAC) == 0 { "Lire l'inscription du temple" } else { "Réveiller les disques" }.into())
            }
            Place::Table => Some("Jouer à la roulette".into()),
            Place::Slot(k) => MACHINES.get(k as usize).map(|m| format!("Jouer à « {} »", m.name)),
            Place::Window => Some("Regarder les lots".into()),
            Place::Ledger => Some("Ouvrir le livre d'or".into()),
            Place::Wild(_) => None,
        };
        let Some(label) = label else { continue };
        packed |= match place {
            Place::Table | Place::Slot(_) | Place::Window | Place::Beyond(_) => true,
            Place::Secret(k) => usize::from(k) == secret::MONOLITH && matches!(stone, Some(monolith::OPEN | monolith::TRIP)),
            _ => false,
        };
        let key = if matches!(place, Place::Iris(_)) { more } else { use_ };
        // Une porte se fait oublier devant tout le reste. Un écran, lui, passe avant le villageois qui traîne devant.
        let rank = d + match place {
            Place::Door(_) => 1.5,
            Place::Secret(k) if records::is_screen(k as usize) => -1.0,
            _ => 0.0,
        };
        add(key, rank, label, Act::Use(place), at);
    }
    // Autour du feu, on se met d'accord.
    if matches!(v.state.stage, Stage::Day { .. })
        && v.state.herald.is_none()
        && v.state.flash.is_none()
        && let Some((at, reach)) = v.places.at(Place::Fire, v.island, 0)
        && let Some(d) = near(at, reach)
    {
        add(more, d - 1.0, "Proposer un défi".into(), Act::Contest, at);
    }
    let phone = Place::Secret(secret::PHONE_BOX as u8);
    if let Some((at, reach)) = v.places.at(phone, v.island, fix.phone)
        && let Some(d) = near(at, reach)
    {
        add(use_, d, secrets::SECRETS[secret::PHONE_BOX].verb.into(), Act::Use(phone), at);
    }
    for (seat, at, reach) in seats(v.island) {
        let Some(d) = near(at, reach).filter(|_| free) else { continue };
        let taken = seat.single() && v.state.players.iter().any(|p| p.seat == Some(seat));
        let (label, rank) = match seat {
            Seat::Swing(_) => ("Faire de la balançoire", d - 0.4),
            Seat::Slide if at.y < v.island.chute[0].y - 1.5 => ("Monter au toboggan", d - 0.4),
            Seat::Slide => ("Glisser !", d - 0.4),
            Seat::Sled => ("Prendre la luge", d - 0.4),
            Seat::Roundabout => ("Monter sur le tourniquet", d - 0.4),
            Seat::Rest(k) => match v.island.rests[k as usize].kind {
                Repose::Bench | Repose::Ground => ("S'asseoir", d + 0.3),
                Repose::Deck | Repose::Towel => ("S'allonger au soleil", d),
                Repose::Bed => ("Défaire le lit au carré", d + 0.3),
            },
            Seat::Rack(_) | Seat::Cabin(..) => continue,
        };
        if !taken {
            add(use_, rank, label.into(), Act::Sit(Some(seat)), at);
        }
    }
    // Une cabine passe au ralenti : c'est le moment, même entouré de copains qui attendent la même.
    for k in 0..lift::CABINS {
        let cabin = v.island.lift.cabin(k, v.now);
        let Some(d) = near(cabin.at, BOARD).filter(|_| cabin.docked()) else { continue };
        let aboard = |s: &u8| v.state.players.iter().find(|p| p.seat == Some(Seat::Cabin(k, *s)));
        let Some(place) = (0..lift::PLACES).find(|s| aboard(s).is_none()) else { continue };
        let label = match (0..lift::PLACES).find_map(|s| aboard(&s)) {
            Some(p) => format!("Rejoindre {} dans la cabine", p.name),
            None => "Monter dans la cabine".into(),
        };
        add(use_, d * 0.1 - 2.0, label, Act::Sit(Some(Seat::Cabin(k, place))), cabin.at);
    }
    // Ce qui pousse, et se mange sur place, même les mains prises.
    let nearest = v.island.wild.iter().enumerate().filter_map(|(k, w)| Some((near(w.at, WILD)?, k as u16, w)));
    if let Some((d, k, w)) = nearest.filter(|w| !fix.eaten.contains(&w.1)).min_by(|a, b| a.0.total_cmp(&b.0)) {
        let label = match w.kind {
            Growth::Berries => "Manger des baies",
            Growth::Shroom(0) => "Croquer le champignon rouge à pois",
            Growth::Shroom(1) => "Croquer le champignon bleu",
            Growth::Shroom(2) => "Croquer la girolle dorée",
            Growth::Shroom(3) => "Croquer le champignon violet",
            Growth::Shroom(_) => "Croquer le cèpe",
        };
        add(use_, d + 0.6, label.into(), Act::Use(Place::Wild(k)), w.at);
    }
    // Du sable sous les pieds, et les mains libres : on bâtit.
    if free || held == Some(Item::Bucket) {
        match holidays::castle_near(&fix.castles, holidays::reach(v.at, v.yaw)).map(|c| (c.stage, c.at)) {
            Some((Castle::DONE, at)) => add(more, 3.0, "Piétiner le château".into(), Act::Trample, at.into()),
            Some((_, at)) => add(more, 2.0, "Continuer le château".into(), Act::Sculpt, at.into()),
            None if holidays::room_for_castle(v.island, &fix.castles, v.at, v.yaw) => {
                add(more, 5.0, "Faire un château de sable".into(), Act::Sculpt, v.at);
            }
            None => {}
        }
    }

    for f in &v.state.folk {
        let Some((at, d)) = (v.bodies)(f.who.body()).and_then(|at| Some((at, near(at, ARM + 0.2)?))) else { continue };
        let short = match f.who {
            Who::Mayor => "au maire",
            Who::Groseille => "à Mamie Groseille",
            Who::Gaston => "à Gaston",
            Who::Odile => "à Odile",
            Who::Firmin => "à Firmin",
            Who::Celestine => "à Célestine",
            Who::Barnabe => "à Barnabé",
            Who::Rosalie => "à Rosalie",
            Who::Anselme => "au père Anselme",
            Who::Tibor => "à Tibor",
            Who::Lulu => "à Lulu",
            Who::Pims => "à Pims",
            Who::Zephyrin => "à Zéphyrin",
            Who::Basile => "à Basile",
            Who::Hermit => "au vieil ermite",
            Who::Sage => "au vieux sage",
            Who::Fortunee => "à Fortunée",
        };
        add(use_, d, format!("Parler {short}"), Act::Talk(f.who.body()), at);
        if f.hat.is_some_and(|h| h.as_item().is_some()) && free {
            let what = if f.who == Who::Gaston { "Chiper le képi" } else { "Chiper le chapeau" };
            add(more, d - 1.0, what.into(), Act::Snatch(f.who.body()), at);
        }
        if let Some(slap) = &slap {
            add(more, d, slap.clone(), Act::Slap(f.who.body()), at);
        }
    }
    for p in v.state.players.iter().filter(|p| p.id != v.me && p.online && p.by.is_none() && p.fx != Some(Fx::Afar)) {
        let Some((at, d)) = (v.bodies)(p.id as BodyId).and_then(|at| Some((at, near(at, ARM - 0.3)?))) else { continue };
        if free {
            let last = if packed { 4.0 } else { 0.2 };
            add(use_, d + last, format!("Attraper {}", p.name), Act::Grab(p.id as BodyId), at);
        }
        if let Some(slap) = &slap {
            add(more, d - 0.5, slap.clone(), Act::Slap(p.id as BodyId), at);
        } else if p.hat.is_some() {
            add(more, d, format!("Chiper le chapeau de {}", p.name), Act::Snatch(p.id as BodyId), at);
        }
    }
    for p in &v.state.props {
        if v.state.holder(p.id).is_some() {
            continue;
        }
        let Some((at, d)) = (v.bodies)(p.id).and_then(|at| Some((at, near(at, ARM + p.make().reach() * 0.5)?))) else { continue };
        if matches!(p.item, Item::Sheep | Item::Gnome) && p.hat.is_none() && tall_hat.is_some() {
            let who = if p.item == Item::Sheep { "le mouton" } else { "le nain" };
            add(use_, d - 0.5, format!("Coiffer {who}"), Act::Dress(p.id), at);
        }
        if free && p.item.portable() {
            // Un chat se caresse d'abord ; on le prend seulement si l'on insiste.
            let (key, what) = if p.item.cat() { (more, " dans ses bras") } else { (use_, "") };
            add(key, d, format!("Prendre {}{what}", p.make().name()), Act::Grab(p.id), at);
        }
        if free && (p.item.cat() || matches!(p.item, Item::Cow | Item::Duck)) {
            let verb = if p.item == Item::Cow { "Interroger" } else { "Caresser" };
            add(use_, d, format!("{verb} {}", p.item.name()), Act::Pet(p.id), at);
        }
        if free && p.item == Item::Sheep {
            add(more, d, "Monter sur le mouton".into(), Act::Ride(p.id), at);
        }
        if free && p.item.wheels().is_some() && !v.state.folk.iter().any(|f| f.ride == Some(p.id)) {
            let rack = Seat::Rack(p.id);
            match v.state.players.iter().find(|q| q.ride == Some(p.id)) {
                None if p.item == Item::Kart => add(use_, d - 0.2, format!("Conduire {}", KARTS[kart(p.id)]), Act::Ride(p.id), at),
                None => add(use_, d - 0.2, format!("Enfourcher {}", p.item.name()), Act::Ride(p.id), at),
                Some(q) if p.item.bike() && !v.state.players.iter().any(|q| q.seat == Some(rack)) => {
                    add(use_, d - 0.6, format!("Monter derrière {}", q.name), Act::Sit(Some(rack)), at);
                }
                Some(_) => {}
            }
        }
        if p.item == Item::Boombox {
            let (text, act) = knob(p.id, fix.radio);
            add(more, d, text, act, at);
        }
    }

    // Ce que l'on fait de ce qu'on a en main, faute de mieux.
    if let Some((item, make)) = held.zip(made) {
        add(use_, 9.0, format!("Poser {}", make.name()), Act::Drop, v.at);
        if make.stows() && me.bag.len() < BAG {
            add(Key::Bag, 9.0, "Ranger dans la besace".into(), Act::Stow, v.at);
        }
        if item == Item::Shovel {
            add(Key::Tool, 9.0, "Creuser".into(), Act::Dig, v.at);
        } else if make.edible() {
            add(more, 9.0, format!("Manger {}", make.name()), Act::Eat, v.at);
        } else if let Some(label) = item.tool() {
            add(Key::Tool, 9.0, label.into(), Act::Eat, v.at);
            add(more, 9.0, label.into(), Act::Eat, v.at);
        } else if item.as_hat().is_some() {
            add(more, 9.0, "Mettre sur sa tête".into(), Act::Wear, v.at);
        } else if let (Item::Boombox, Some(radio)) = (item, me.hold) {
            let (text, act) = knob(radio, fix.radio);
            add(more, 9.0, text, act, v.at);
        }
    } else if me.hat.is_some_and(|h| h.as_item().is_some()) {
        add(more, 9.5, "Enlever son chapeau".into(), Act::Wear, v.at);
    }
    // De l'eau à portée de ligne : ce que l'on tient peut servir d'appât.
    let bait = made.filter(|m| m.edible() && !m.heavy());
    let swims = v.island.water(v.at.x, v.at.z).is_some_and(|y| v.at.y < y - 0.6 && v.at.y > DEEP);
    if (free || bait.is_some()) && !swims {
        let wet = |far: f32, side: f32| {
            let dir = vec2(ahead.x * side.cos() + ahead.y * side.sin(), ahead.y * side.cos() - ahead.x * side.sin());
            let p = v.at + vec3(dir.x, 0.0, dir.y) * far;
            Water::at(v.island, p).is_some_and(|(_, y)| y < v.at.y + 1.0 && v.at.y - y < 6.0)
        };
        if [2.0, 3.6].into_iter().any(|r| [-0.5, 0.0, 0.5].into_iter().any(|a| wet(r, a))) {
            // Poser reste le geste naturel de qui tient quelque chose.
            let (key, label) = bait.map_or((use_, "Pêcher".into()), |m| (more, format!("Pêcher avec {}", m.name())));
            add(key, 4.0, label, Act::Rod(true), v.at);
        }
    }
    all.sort_by(|a, b| a.rank.total_cmp(&b.rank));
    all
}
