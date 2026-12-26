//! La partie : ce que l'hôte décide, et ce que tout le monde en voit.
//!
//! `Game` tourne chez l'hôte, y compris quand on joue seul. Les autres ne reçoivent que trois choses :
//! les positions (`Snap`, vingt fois par seconde), l'état lent (`State`, entier, à chaque changement)
//! et les événements (`Event`), qui déclenchent bulles, sons et effets.

mod acts;
mod angling;
mod bag;
pub mod casino;
mod cat;
mod ceremony;
pub mod circuit;
pub mod eggs;
pub mod fish;
pub mod flash;
pub mod folk;
mod holidays;
pub mod item;
pub mod offers;
pub mod play;
pub mod pranks;
pub mod prizes;
mod props;
mod quiz;
pub mod radio;
pub mod records;
pub mod roads;
pub mod robot;
mod sane;
pub mod talk;
mod wheels;
mod wonders;

use serde::{Deserialize, Serialize};
use world::glam::{Quat, Vec3, vec3};
use world::signs::ADDRESS;

pub use angling::LURED;
pub use bag::BAG;
pub use casino::{Bet, MACHINES, Machine, On, Phase, Stake, Symbol, Wager, Wheel};
pub use cat::Mood;
pub use circuit::{LAPS, LIGHTS, Lap};
pub use eggs::ring::iris;
pub use fish::{FISH, Fight, Fish, Outcome, Rank, Water};
pub use flash::{Flash, FlashInfo, FlashKind, Herald, REHEARSAL};
pub use folk::Who;
pub use holidays::{Castle, Find, Heat, STASH, sandy};
pub use item::{Item, Make};
pub use offers::{Key, Offer, Places, View, offers};
pub use play::Game;
pub use pranks::{PRANKS, Prank};
pub use prizes::{PRIZES, Prize, Tier, What};
pub use radio::{CASSETTES, Deck, STATIONS, Station, program};
pub use records::Record;
pub use talk::{Aired, Hurried, Voice, tidy_title};
pub use wheels::{KARTS, kart};
pub use wonders::gate;
pub use world::secrets::{self, id as secret};

/// À changer dès qu'un message change : deux versions différentes ne jouent pas ensemble.
pub const VERSION: u16 = 16;

/// Une case par bêtise, ou par clin d'œil.
pub type Marks = u128;
const _: () = assert!(PRANKS.len() <= Marks::BITS as usize && secrets::SECRETS.len() <= Marks::BITS as usize);
pub const MAX_PLAYERS: usize = 8;
/// Pas de simulation chez l'hôte, en secondes.
pub const STEP: f32 = 0.025;
/// Signes du code d'un iris.
pub const CODE: usize = 3;
/// Là où l'on ressort quand aucun anneau ne répond : le puits du village.
pub const WELL: u8 = 3;

/// Dans l'instantané, les joueurs portent les numéros 0 à 7, les villageois à partir de 16, les objets de 64.
pub type BodyId = u16;
pub type PlayerId = u8;
pub const FOLK: BodyId = 16;
pub const PROPS: BodyId = 64;

/// À quoi quelqu'un ressemble : des numéros dans les palettes du client.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Looks {
    pub skin: u8,
    pub hair: u8,
    pub hair_color: u8,
    pub cloth: u8,
    pub torso: u8,
    pub beard: bool,
    pub child: bool,
    /// La tenue et le chapeau gagnés au casino, par-dessus le reste : les ôter rend les siens.
    #[serde(default)]
    pub suit: Option<u8>,
    #[serde(default)]
    pub hat: Option<Hat>,
}

impl Default for Looks {
    fn default() -> Self {
        Self { skin: 0, hair: 3, hair_color: 0, cloth: 0, torso: 0, beard: false, child: true, suit: None, hat: None }
    }
}

macro_rules! numbered {
    ($(#[$m:meta])* pub enum $name:ident { $($(#[$v:meta])* $var:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum $name { $($(#[$v])* $var),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),*];
            pub fn from_u8(n: u8) -> Option<Self> {
                Self::ALL.get(n as usize).copied()
            }
        }
    };
}
pub(crate) use numbered;

numbered! {
    /// L'attitude d'un personnage.
    #[derive(Default)]
    pub enum Stance {
        #[default]
        Stand,
        Walk,
        Sneak,
        Air,
        Fall,
        Climb,
        Swim,
        /// Accroché sous une poule.
        Glide,
        Sit,
        Lie,
        Fish,
        Wave,
        Cheer,
        Dance,
        Laugh,
        Point,
        /// Les quatre fers en l'air.
        Dizzy,
        Swing,
        Ring,
        Ride,
        Whistle,
        /// Le poing en avant.
        Punch,
        /// Le bras armé derrière la tête.
        Throw,
        /// Soulevé par quelqu'un d'autre.
        Held,
        /// Les bras en arrière.
        Ninja,
        /// Les mains rassemblées, une lueur entre les paumes.
        Charge,
        /// Assis sur la balançoire, la luge ou le toboggan.
        Seat,
        /// Debout, à souffler dans une corne.
        Blow,
        /// Arc-bouté sur la canne : ça tire fort.
        Reel,
        /// Assis pour de bon, les mains sur les genoux.
        Rest,
        /// Allongé au soleil, les mains sous la tête.
        Bask,
        /// Un coup de pelle.
        Dig,
        /// En selle, les mains sur le guidon.
        Pedal,
        /// Sur le porte-bagages de quelqu'un.
        Pillion,
        /// Au volant, les jambes devant.
        Drive,
    }
}

numbered! {
    /// Ce que l'on fait d'un geste, touches 1 à 6.
    pub enum Emote {
        Wave,
        Laugh,
        Dance,
        Point,
        Cheer,
        Sit,
    }
}

impl Emote {
    pub fn stance(self) -> Stance {
        match self {
            Emote::Wave => Stance::Wave,
            Emote::Laugh => Stance::Laugh,
            Emote::Dance => Stance::Dance,
            Emote::Point => Stance::Point,
            Emote::Cheer => Stance::Cheer,
            Emote::Sit => Stance::Sit,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Emote::Wave => "Coucou",
            Emote::Laugh => "Rire",
            Emote::Dance => "Danser",
            Emote::Point => "Montrer",
            Emote::Cheer => "Hourra",
            Emote::Sit => "S'asseoir",
        }
    }
}

numbered! {
    /// Les chapeaux que l'on peut porter : ceux du marchand, et ceux qu'on chipe.
    pub enum Hat {
        Straw,
        Cap,
        Felt,
        Wreath,
        Hood,
        Helmet,
        Bucket,
        Pumpkin,
        Hen,
        Crown,
        TopHat,
        Kepi,
        Underpants,
        Pie,
        /// Une caisse retournée : personne ne se doute de rien.
        Crate,
        // Ceux-là se gagnent au casino.
        Visor,
        Party,
        Chef,
        Propeller,
        Bunny,
        Daisy,
        Sombrero,
        Tricorn,
        Viking,
        Wizard,
        Ducky,
        Afro,
        Astro,
        Tv,
        Super,
        Halo,
    }
}

impl Hat {
    pub fn model(self) -> &'static str {
        match self {
            Hat::Straw => "hat:straw",
            Hat::Cap => "hat:cap",
            Hat::Felt => "hat:felt",
            Hat::Wreath => "hat:wreath",
            Hat::Hood => "hat:hood",
            Hat::Helmet => "hat:helmet",
            Hat::Bucket => "bucket",
            Hat::Pumpkin => "pumpkin",
            Hat::Hen => "chicken0",
            Hat::Crown => "crown",
            Hat::TopHat => "topHat",
            Hat::Kepi => "kepi",
            Hat::Underpants => "underpants",
            Hat::Pie => "pie",
            Hat::Crate => "crate",
            Hat::Visor => "hat:visor",
            Hat::Party => "hat:party",
            Hat::Chef => "hat:chef",
            Hat::Propeller => "hat:propeller",
            Hat::Bunny => "hat:bunny",
            Hat::Daisy => "hat:daisy",
            Hat::Sombrero => "hat:sombrero",
            Hat::Tricorn => "hat:tricorn",
            Hat::Viking => "hat:viking",
            Hat::Wizard => "hat:wizard",
            Hat::Ducky => "hat:ducky",
            Hat::Afro => "hat:afro",
            Hat::Astro => "hat:astro",
            Hat::Tv => "hat:tv",
            Hat::Super => "hat:super",
            Hat::Halo => "hat:halo",
        }
    }
    /// Ce que vend Zéphyrin : nom et prix en boutons dorés.
    pub const SHOP: [(Hat, &'static str, u8); 9] = [
        (Hat::Straw, "Chapeau de paille", 2),
        (Hat::Cap, "Bonnet", 2),
        (Hat::Felt, "Feutre à plume", 3),
        (Hat::Wreath, "Couronne de fleurs", 3),
        (Hat::Hood, "Capuche de lutin", 4),
        (Hat::Helmet, "Casque de chantier", 4),
        (Hat::Bucket, "Seau, très chic", 5),
        (Hat::Pumpkin, "Tête de citrouille", 7),
        (Hat::Hen, "Poule apprivoisée", 10),
    ];
}

/// Une position dans l'instantané, serrée en quinze octets environ.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Pose {
    pub id: BodyId,
    at: [i16; 3],
    turn: [i8; 4],
    pub stance: u8,
    pace: u8,
}

impl Pose {
    pub fn new(id: BodyId, at: Vec3, turn: Quat, stance: Stance, pace: f32) -> Self {
        let near = |v: f32| (v * 100.0).round().clamp(-32_000.0, 32_000.0) as i16;
        let q = turn.to_array().map(|v| (v * 127.0).round() as i8);
        Self { id, at: at.to_array().map(near), turn: q, stance: stance as u8, pace: (pace * 100.0).clamp(0.0, 255.0) as u8 }
    }
    pub fn at(&self) -> Vec3 {
        Vec3::from(self.at.map(|v| v as f32 / 100.0))
    }
    pub fn turn(&self) -> Quat {
        let q = Quat::from_array(self.turn.map(|v| v as f32 / 127.0));
        if q.length_squared() > 0.1 { q.normalize() } else { Quat::IDENTITY }
    }
    pub fn yaw(&self) -> f32 {
        let f = self.turn() * Vec3::Z;
        f.x.atan2(f.z)
    }
    pub fn stance(&self) -> Stance {
        Stance::from_u8(self.stance).unwrap_or_default()
    }
    /// Pour un chat, l'attitude est une humeur.
    pub fn mood(&self) -> Mood {
        Mood::from_u8(self.stance).unwrap_or_default()
    }
    pub fn pace(&self) -> f32 {
        self.pace as f32 / 100.0
    }
}

/// Où sont les choses. Perdu en route, le suivant le remplace.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Snap {
    pub tick: u32,
    /// L'heure, de 0 à 1.
    pub phase: f32,
    pub poses: Vec<Pose>,
}

/// Ce qu'un joueur dit de lui-même, vingt fois par seconde.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Motion {
    pub at: [f32; 3],
    pub yaw: f32,
    /// Vitesse.
    pub vel: [f32; 3],
    pub stance: u8,
    pub pace: f32,
}

impl Motion {
    /// Rien d'absurde n'entre dans la simulation, même envoyé par un programme trafiqué.
    pub fn sane(&self) -> bool {
        let all = self.at.iter().chain(&self.vel).chain([&self.yaw, &self.pace]);
        all.clone().all(|v| v.is_finite() && v.abs() < 1000.0) && self.at.iter().all(|v| v.abs() < 320.0)
    }
    pub fn at(&self) -> Vec3 {
        Vec3::from(self.at)
    }
    pub fn vel(&self) -> Vec3 {
        Vec3::from(self.vel)
    }
}

/// Là où l'on s'installe : le client mène le mouvement, l'hôte retient qui y est.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Seat {
    Swing(u8),
    Slide,
    Sled,
    Roundabout,
    /// Un banc, une chaise, une serviette : son numéro dans `Island::rests`.
    Rest(u8),
    /// Le porte-bagages de ce vélo, derrière celui qui pédale.
    Rack(BodyId),
    /// Le téléphérique : la cabine, puis la place.
    Cabin(u8, u8),
}

/// Un état passager.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Fx {
    /// Changé en bonhomme de neige.
    Snowman,
    /// Grand comme une maison.
    Giant,
    /// Plus rapide que le vent.
    Fast,
    /// En pleine forme : on court plus vite et on saute plus haut.
    Pep,
    /// Léger comme sur la Lune.
    Moon,
    /// Haut comme trois pommes.
    Tiny,
    /// Le sol tangue. Il n'aurait pas fallu.
    Woozy,
    /// Des étoiles plein les yeux, et si léger que l'on redescend dans une bulle.
    Starry,
    /// Entre deux anneaux : nulle part.
    Afar,
    /// Il fait froid, là-bas. On en rapporte un peu sur les épaules.
    Frost,
}

/// Où mène ce que l'on vient de composer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Call {
    /// Nulle part : le septième chevron refuse.
    Nobody,
    /// Un anneau, par son numéro dans `world::island::RINGS`.
    Ring(u8),
    Wrong(Wrong),
}

/// Un faux numéro : cela s'ouvre, mais pas où l'on croyait.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Wrong {
    /// Quelqu'un décroche.
    Phone,
    /// Il y a du vent, chez eux.
    Storm,
    /// Une poule.
    Hen,
}

/// L'anneau : fermé, en train de composer, ou ouvert. Les instants sont des `tick` de l'hôte ; `from`, l'anneau que l'on a
/// composé.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Ring {
    #[default]
    Shut,
    Dialing {
        since: u32,
        from: u8,
        to: Call,
        signs: [u8; ADDRESS + 1],
    },
    Open {
        since: u32,
        from: u8,
        to: Call,
    },
}

impl Ring {
    /// L'instant où chaque chevron se verrouille, en secondes. Le septième se fait attendre.
    pub const LOCKS: [f32; ADDRESS + 1] = [1.4, 2.6, 3.8, 5.0, 6.2, 7.4, 10.4];
    /// Quand le passage jaillit, ou quand tout retombe.
    pub const DIAL: f32 = 11.0;
    /// Temps passé d'un anneau à l'autre.
    pub const TRIP: f32 = 1.8;

    /// Combien de temps le passage tient : personne ne reste longtemps au bout d'un faux numéro.
    pub fn holds(self) -> f32 {
        if matches!(self, Ring::Open { to: Call::Wrong(_), .. }) { 9.0 } else { 30.0 }
    }
    /// Pour cet anneau-là, depuis quand le passage est ouvert, et combien de temps il tiendra.
    pub fn open(self, k: u8) -> Option<(u32, f32)> {
        match self {
            Ring::Open { since, from, to } if k == from || to == Call::Ring(k) => Some((since, self.holds())),
            _ => None,
        }
    }
}

/// Un endroit du décor avec lequel on fait quelque chose.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Place {
    Bell,
    Gate,
    Statue,
    Scarecrow,
    Boat,
    Cannon,
    Well,
    Door(u8),
    Fire,
    Sword,
    Sphinx,
    Race,
    /// L'ardoise de Firmin : une devinette, et le record du jour.
    Slate,
    Dig(u8),
    /// Un clin d'œil, par son numéro.
    Secret(u8),
    /// Un pupitre de l'anneau. Le client y ouvre le cadran : rien à demander à l'hôte.
    Desk(u8),
    Iris(u8),
    /// Une stèle et son signe.
    Sign(u8),
    Star(u8),
    Pipe(u8),
    /// La corde de la grotte, et son coffre.
    Rope,
    Hoard,
    /// La stèle des ruines, qui lance le jeu des quatre disques.
    Ruins,
    /// Des baies ou un champignon, par leur numéro dans `Island::wild`.
    Wild(u16),
    /// La roulette, une machine à sous, la vitrine des lots. Le client y ouvre leur écran.
    Table,
    Slot(u8),
    Window,
    /// De l'autre côté de la pierre noire : 0, passer le voyage ; 1, l'œil ; 2, ses mémoires ; 3, soi-même en plus vieux.
    Beyond(u8),
    /// Le livre d'or de la pièce qui n'existe pas.
    Ledger,
}

/// Ce que demande un joueur.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Act {
    Grab(BodyId),
    Drop,
    /// Direction du regard ; plus `power` est grand, plus ça part loin (0 à 1).
    Throw {
        dir: [f32; 3],
        power: f32,
    },
    /// Mange ce que l'on tient, le fait sonner, ou l'allume.
    Eat,
    /// Met sur sa tête ce que l'on tient, ou enlève son chapeau.
    Wear,
    Use(Place),
    /// Pose ce que l'on tient sur quelqu'un : mouton, statue, nain.
    Dress(BodyId),
    Talk(BodyId),
    Punch {
        dir: [f32; 3],
    },
    Snowball {
        dir: [f32; 3],
    },
    /// La boule d'énergie, une fois chargée.
    Energy {
        dir: [f32; 3],
    },
    /// Se débat quand quelqu'un le porte.
    Wiggle,
    /// S'installe quelque part, ou se relève.
    Sit(Option<Seat>),
    /// Compose sept signes sur le pupitre.
    Dial {
        desk: u8,
        signs: [u8; ADDRESS + 1],
    },
    /// Envoie un code à travers l'anneau ouvert, pour l'iris d'en face.
    Code {
        desk: u8,
        signs: [u8; CODE],
    },
    /// A franchi l'anneau numéro tant.
    Cross(u8),
    /// S'est cogné la tête sous ce bloc.
    Bump(u8),
    /// Un clin d'œil que seul le client peut constater.
    Found(u8),
    /// Chipe le chapeau de quelqu'un.
    Snatch(BodyId),
    /// Caresse un animal, ou l'enfourche.
    Pet(BodyId),
    Ride(BodyId),
    Emote(Emote),
    Answer(u8),
    /// Lâche la poule, descend du mouton ou du vélo.
    Stop,
    /// Fait sonner ce que l'on conduit.
    Ring,
    /// Sort la canne à pêche, ou la range.
    Rod(bool),
    /// Lance le bouchon vers un endroit.
    Cast {
        to: [f32; 3],
    },
    /// Tire d'un coup sec.
    Strike,
    /// Fin du combat : dans l'épuisette, ou perdu.
    Land(bool),
    /// Une gifle, avec le poisson que l'on tient.
    Slap(BodyId),
    /// Un coup de pelle, juste devant soi.
    Dig,
    /// Bâtit un château de sable, ou continue celui qui est là.
    Sculpt,
    /// Saute à pieds joints sur un château.
    Trample,
    /// Propose un défi aux autres, devant le feu de camp.
    Contest,
    /// Règle l'autoradio, en main ou posé là, sur ce programme.
    Tune(BodyId, u8),
    /// Y passe un morceau à soi : son titre. La musique suit, trame par trame, dès que l'hôte dit oui.
    Spin(BodyId, String),
    /// Le titre du morceau d'après, pour qui tient déjà la platine.
    Track(String),
    Looks(String, Looks),
    /// Range dans la besace ce que l'on tient, ou ressort la case numéro tant.
    Stow,
    /// Avec ce que l'on y a vu : si la case a changé depuis, rien ne bouge.
    Unpack(u8, Make),
    /// Pose une mise sur le tapis, reprend toutes les siennes, ou n'attend plus les autres.
    Bet {
        on: On,
        wager: Wager,
    },
    Unbet,
    Roll,
    /// Tire le levier d'une machine à sous.
    Pull {
        k: u8,
        wager: Wager,
    },
    /// Achète à la vitrine : quelle place, et le lot que l'on y a vu.
    Shop {
        k: u8,
        prize: u8,
    },
    /// Ce que l'on a déjà gagné, un bit par lot ; puis en mettre un, ou l'ôter.
    Trunk(u32),
    PutOn(u8),
    /// Une partie finie à la borne, au démineur ou au cube.
    Score {
        game: u8,
        points: u32,
        tag: String,
    },
    /// Un mot sur la messagerie du Minitel.
    Mail(String),
    /// A tapé le mot de ce murmure sur le Minitel.
    Whisper(u8),
    /// Réservé à l'hôte : commence la journée, de tant de minutes ; 0 pour jouer sans fin.
    Start(u8),
    /// Réservé à l'hôte : passe à la suite de cette journée-là. Demandé deux fois trop vite, n'agit qu'une fois.
    Skip(u16),
    /// Réservé à l'hôte : arrête d'enchaîner les journées et retrouve tout le monde avant le départ.
    Lobby,
    /// Un mot écrit, pour tout le monde.
    Chat(String),
}

/// Ce qu'un invité envoie.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum ClientMsg {
    /// `pass` se calcule à partir du code d'invitation.
    Hello {
        version: u16,
        pass: [u8; 16],
        name: String,
        looks: Looks,
    },
    Act(Act),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Refusal {
    Version,
    Full,
    HostLeft,
}

impl Refusal {
    pub fn text(self) -> &'static str {
        match self {
            Refusal::Version => "Vous n'avez pas la même version du jeu : relancez-le chacun, il se met à jour tout seul.",
            Refusal::Full => "La partie est complète : huit sacripants, c'est déjà beaucoup.",
            Refusal::HostLeft => "L'hôte a quitté la partie.",
        }
    }
}

/// Ce que l'hôte envoie de façon sûre.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome { you: PlayerId, code: String },
    State(Box<State>),
    Event(Event),
    Refused(Refusal),
}

/// Où en est une ligne.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Pull {
    /// Le bouchon vole encore.
    Fly,
    Wait,
    /// Il est dessous !
    Bite,
    Fight,
}

/// La ligne de quelqu'un : où est le bouchon, et ce qu'il lui arrive.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Line {
    pub at: [f32; 3],
    pub pull: Pull,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: PlayerId,
    /// Le même à chaque retour, sous n'importe quel nom et à n'importe quelle place, et différent d'une partie à l'autre.
    /// L'hôte le tire du jeton, qui ne s'y lit pas : cela sert à reconnaître quelqu'un, pas à se faire passer pour lui.
    pub tag: u64,
    pub name: String,
    pub looks: Looks,
    pub online: bool,
    pub score: u32,
    /// Un bit par bêtise du carnet.
    pub pranks: Marks,
    /// Un bit par clin d'œil découvert.
    pub secrets: Marks,
    /// Un bit par bouton doré ramassé.
    pub buttons: u64,
    /// Boutons encore dans la poche.
    pub purse: u16,
    /// Ce que l'on a rangé dans sa besace, six choses au plus.
    pub bag: Vec<Make>,
    /// Les lots déjà gagnés, un bit chacun. L'état le répète : une coupure ne fait rien perdre.
    pub trunk: u32,
    pub hat: Option<Hat>,
    /// L'objet porté.
    pub hold: Option<BodyId>,
    /// L'animal monté.
    pub ride: Option<BodyId>,
    /// Le joueur porté, et celui qui nous porte.
    pub carry: Option<PlayerId>,
    pub by: Option<PlayerId>,
    pub seat: Option<Seat>,
    /// Boules de neige en poche.
    pub snow: u8,
    pub fx: Option<Fx>,
    /// La canne est sortie, la ligne est quelque part, et voilà ce qui pend au bout.
    pub rod: bool,
    pub line: Option<Line>,
    pub bait: Option<Item>,
    /// Un bit par espèce pêchée aujourd'hui.
    pub fish: u64,
    /// Vers de terre en poche : autant d'appâts.
    pub worms: u8,
    /// De 0, tout pâle, à 3, doré à point. 4 : une écrevisse.
    pub tan: u8,
    /// Journées gagnées depuis le départ.
    pub crowns: u8,
    /// Le tour de circuit en cours.
    pub lap: Option<Lap>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct FolkInfo {
    pub who: Who,
    pub hat: Option<Hat>,
    pub angry: bool,
    /// Ce qu'il conduit.
    pub ride: Option<BodyId>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct PropInfo {
    pub id: BodyId,
    pub item: Item,
    /// Sorti de l'eau : l'espèce, et la taille.
    pub fish: Option<Fish>,
    pub hat: Option<Hat>,
}

impl PropInfo {
    pub fn make(&self) -> Make {
        Make { item: self.item, fish: self.fish }
    }
}

/// Le décor que l'on dérange.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Fixtures {
    pub gate: bool,
    pub fire: bool,
    pub moustache: bool,
    pub giant_awake: bool,
    pub sword: bool,
    pub statue_hat: Option<Hat>,
    pub scarecrow_hat: Option<Hat>,
    /// La barque est attachée.
    pub moored: bool,
    /// Trous creusés.
    pub dug: u8,
    /// Le disque de pierre qui s'allume.
    pub pad: Option<u8>,
    /// Boules à étoiles déjà réunies, un bit chacune.
    pub stars: u8,
    /// Blocs déjà cognés.
    pub blocks: u8,
    /// Où est la cabine bleue.
    pub phone: u8,
    /// Le dragon est là.
    pub dragon: bool,
    /// Les six premiers signes de l'adresse, dans l'ordre, et ceux que l'on a relevés.
    pub address: [u8; 6],
    pub signs: u8,
    /// La première adresse a déjà servi, puis la seconde : on peut les recomposer d'une touche.
    pub known: [bool; 2],
    /// La seconde adresse, que seuls les murmures livrent, et ceux que l'on a déchiffrés : voir `world::whispers`.
    pub far: [u8; ADDRESS],
    pub whispers: u8,
    /// Les clins d'œil en train de se jouer.
    pub scenes: Vec<eggs::Scene>,
    pub ring: Ring,
    /// L'iris de la plage, puis celui de la grotte. Vrai : fermé. Et de quoi l'ouvrir d'en face, retiré à chaque fermeture.
    pub iris: [bool; 2],
    pub codes: [[u8; CODE]; 2],
    /// Là où l'eau frétille, en mètres.
    pub shoals: [[i16; 2]; 4],
    /// Ce que Firmin a écrit sur son ardoise.
    pub order: u8,
    /// Baies et champignons déjà mangés, par leur numéro dans `Island::wild`.
    pub eaten: Vec<u16>,
    pub castles: Vec<Castle>,
    /// Le programme de l'autoradio, à partir de 1 ; 0 s'il est éteint.
    pub radio: u8,
    /// Qui passe sa musique, quand le programme est la platine.
    pub deck: Option<Deck>,
    /// La roulette, la cagnotte des machines à sous, et les cinq lots de la vitrine.
    pub wheel: Wheel,
    pub pot: u16,
    pub window: prizes::Window,
}

impl Default for Fixtures {
    fn default() -> Self {
        Self {
            gate: false,
            fire: true,
            moustache: false,
            giant_awake: false,
            sword: true,
            statue_hat: None,
            scarecrow_hat: None,
            moored: true,
            dug: 0,
            pad: None,
            stars: 0,
            blocks: 0,
            phone: 0,
            dragon: false,
            address: [1, 2, 3, 4, 5, 6],
            signs: 0,
            known: [false; 2],
            far: [7, 8, 9, 10, 11, 12],
            whispers: 0,
            scenes: vec![],
            ring: Ring::Shut,
            iris: [false; 2],
            codes: [[1, 2, 3]; 2],
            shoals: [[0; 2]; 4],
            order: 0,
            eaten: vec![],
            castles: vec![],
            radio: 0,
            deck: None,
            wheel: Wheel::default(),
            pot: casino::POT,
            window: [u8::MAX; 5],
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Stage {
    /// On se retrouve sur l'île en attendant le départ.
    Lobby,
    /// La journée ; `minutes` à 0 pour une partie sans fin.
    Day { minutes: u8 },
    /// La remise des prix.
    Ceremony(Ceremony),
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Ceremony {
    /// Du premier au dernier.
    pub ranking: Vec<(PlayerId, u32)>,
    pub awards: Vec<Award>,
    /// Le `tick` de l'hôte où elle a commencé : tout le monde voit la même chose, même arrivé en retard.
    pub since: u32,
}

/// Un prix farfelu.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Award {
    pub player: PlayerId,
    pub title: String,
    pub why: String,
}

/// Tout ce qui change lentement. Envoyé en entier : rien ne peut se désaccorder.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct State {
    pub stage: Stage,
    pub players: Vec<PlayerInfo>,
    pub folk: Vec<FolkInfo>,
    pub props: Vec<PropInfo>,
    pub fixtures: Fixtures,
    /// Le numéro de la journée, depuis le départ.
    pub day: u16,
    /// Le défi qui arrive, et le `tick` de l'hôte où il commence.
    pub herald: Option<Herald>,
    pub flash: Option<FlashInfo>,
    /// Meilleur temps de la course du jour, puis meilleur tour de circuit.
    pub race: Option<(PlayerId, f32)>,
    pub lap: Option<(PlayerId, f32)>,
    /// Plus grosse prise du jour.
    pub best_fish: Option<(PlayerId, Fish)>,
    /// Les records des écrans : par jeu, puis du meilleur au moins bon.
    pub records: Vec<Record>,
}

impl State {
    pub fn player(&self, id: PlayerId) -> Option<&PlayerInfo> {
        self.players.iter().find(|p| p.id == id)
    }
    pub fn prop(&self, id: BodyId) -> Option<&PropInfo> {
        self.props.iter().find(|p| p.id == id)
    }
    /// Celui ou celle qui porte cet objet.
    pub fn holder(&self, prop: BodyId) -> Option<PlayerId> {
        self.players.iter().find(|p| p.hold == Some(prop)).map(|p| p.id)
    }
}

/// Une question à choix, posée à une personne.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Ask {
    pub title: String,
    pub text: String,
    /// Un mot ou un nombre montré en très grand.
    pub big: Option<String>,
    pub options: Vec<String>,
    pub seconds: f32,
}

/// Ce qui vole tout droit : le client refait la trajectoire de son côté.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Shot {
    Snow,
    Energy,
    /// Un bouchon, au bout de sa ligne.
    Lure,
}

impl Shot {
    pub fn fall(self) -> f32 {
        match self {
            Shot::Snow => 15.0,
            Shot::Energy => 0.0,
            Shot::Lure => 18.0,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Shot::Snow => 24.0,
            Shot::Energy => 21.0,
            Shot::Lure => 20.0,
        }
    }
    /// Durée de vie, en secondes.
    pub fn life(self) -> f32 {
        match self {
            Shot::Snow | Shot::Lure => 3.0,
            Shot::Energy => 2.2,
        }
    }
}

/// Ce qui vient de se passer. Sert aux bulles, aux sons et aux effets.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Event {
    /// Quelqu'un parle.
    Say {
        who: BodyId,
        text: String,
    },
    /// Une bêtise de plus dans le carnet.
    Prank {
        player: PlayerId,
        prank: Prank,
        points: u32,
        first: bool,
        unseen: bool,
    },
    /// Des points pour autre chose.
    Points {
        player: PlayerId,
        points: u32,
        why: String,
    },
    /// Un mot du jeu, en haut de l'écran.
    Notice(String),
    /// Le bruit et l'effet d'un objet qui s'écrase.
    Splat {
        at: [f32; 3],
        item: Item,
    },
    Thud {
        at: [f32; 3],
        force: f32,
    },
    Splash {
        at: [f32; 3],
        force: f32,
    },
    Grab {
        player: PlayerId,
        item: Item,
    },
    Throw {
        player: PlayerId,
    },
    Eat {
        player: PlayerId,
        item: Item,
    },
    Bell {
        by: PlayerId,
    },
    Bleat {
        id: BodyId,
    },
    Honk {
        at: [f32; 3],
        item: Item,
    },
    /// Chaque bolide a son klaxon.
    Toot {
        at: [f32; 3],
        kart: u8,
    },
    Snore {
        at: [f32; 3],
    },
    /// Une voix, derrière une porte ou dans la montagne.
    Shout {
        at: [f32; 3],
        text: String,
    },
    /// La cabine bleue s'en va, ou arrive.
    Vworp {
        at: [f32; 3],
    },
    Goal {
        at: [f32; 3],
    },
    Punch {
        by: PlayerId,
        at: [f32; 3],
        hit: bool,
    },
    /// Hors de combat, des étoiles autour de la tête.
    Ko {
        id: BodyId,
    },
    Shot {
        id: u16,
        by: BodyId,
        shot: Shot,
        from: [f32; 3],
        vel: [f32; 3],
    },
    Burst {
        id: u16,
        shot: Shot,
        at: [f32; 3],
    },
    /// Un clin d'œil de plus.
    Secret {
        player: PlayerId,
        k: u8,
        points: u32,
    },
    /// Un texte à lire, pour soi seul.
    Read {
        title: String,
        text: String,
    },
    Star {
        player: PlayerId,
        k: u8,
    },
    Block {
        k: u8,
    },
    /// Un signe relevé pour tout le monde.
    Sign {
        player: PlayerId,
        k: u8,
    },
    /// Quelque chose s'écrase sur l'iris fermé de cet anneau, ou, si `flesh`, quelqu'un.
    Bong {
        ring: u8,
        flesh: bool,
    },
    /// Le vortex qui jaillit de cet anneau.
    Vortex {
        ring: u8,
    },
    Cross {
        at: [f32; 3],
    },
    Ufo {
        at: [f32; 3],
    },
    Dragon {
        on: bool,
    },

    Wish {
        player: PlayerId,
        k: u8,
    },
    /// Projette un joueur.
    Launch {
        player: PlayerId,
        vel: [f32; 3],
        loose: f32,
    },
    /// Cloue un joueur sur place.
    Stun {
        player: PlayerId,
        seconds: f32,
    },
    Teleport {
        player: PlayerId,
        at: [f32; 3],
        yaw: f32,
    },
    /// Quelqu'un poursuit ce joueur, ou l'a perdu de vue.
    Chased {
        player: PlayerId,
        by: Who,
        on: bool,
    },
    Caught {
        player: PlayerId,
        by: Who,
    },
    Cannon,
    Sneeze {
        at: [f32; 3],
    },
    Knock {
        door: u8,
        open: bool,
    },
    Rocket {
        at: [f32; 3],
        color: u8,
    },
    Emote {
        player: PlayerId,
        emote: Emote,
    },
    /// Le bouchon touche l'eau.
    Plop {
        at: [f32; 3],
    },
    /// Une petite touche, qui n'est rien.
    Nibble {
        player: PlayerId,
    },
    Bite {
        player: PlayerId,
    },
    /// Ferré ! Le combat se joue chez celui qui tient la canne.
    Hooked {
        fish: Fish,
        seed: u32,
    },
    Catch {
        player: PlayerId,
        fish: Fish,
        points: u32,
        /// Première fois aujourd'hui, et plus grosse prise du jour.
        new: bool,
        record: bool,
    },
    /// Un poisson en travers de la figure.
    Slap {
        by: PlayerId,
        at: [f32; 3],
    },
    Button {
        player: PlayerId,
        k: u8,
    },
    Checkpoint {
        player: PlayerId,
        k: u8,
    },
    /// Un tour de circuit bouclé : son meilleur, et peut-être le meilleur de tous.
    Lap {
        player: PlayerId,
        time: f32,
        best: bool,
        record: bool,
    },
    Pad {
        k: u8,
        good: bool,
    },
    Ask(Ask),
    /// La réponse : la bonne, et pourquoi.
    Told {
        right: bool,
        answer: String,
        why: String,
    },
    Unask,
    /// Un défi s'achève. `order` : au Grand Prix, l'arrivée dans l'ordre, villageois compris.
    FlashOver {
        kind: FlashKind,
        ranking: Vec<(PlayerId, u32)>,
        order: Vec<BodyId>,
        text: String,
    },
    Pet {
        at: [f32; 3],
    },
    /// Un coup de pelle, ce qu'il a sorti de terre, et si un coffre est loin.
    Dig {
        player: PlayerId,
        at: [f32; 3],
        find: Find,
        heat: Heat,
    },
    /// Quelqu'un a mangé des baies ou un champignon.
    Forage {
        player: PlayerId,
        k: u16,
    },
    /// Une poignée de sable de plus sur un château, ou plus de château du tout.
    Sand {
        player: PlayerId,
        at: [f32; 3],
        crushed: bool,
    },
    /// Un record de la borne, du démineur ou du cube vient de tomber.
    Record {
        player: PlayerId,
        game: u8,
        points: u32,
    },
    /// Un message sur la messagerie du Minitel.
    Mail {
        player: PlayerId,
        text: String,
    },
    /// Quelqu'un range quelque chose dans sa besace, ou l'en sort.
    Bag {
        player: PlayerId,
        out: bool,
    },
    /// Les rouleaux de la machine `k` tournent, et s'arrêteront là-dessus.
    Reels {
        player: PlayerId,
        k: u8,
        stops: [Symbol; 3],
        /// La ligne gagnante de la machine, s'il y en a une.
        line: Option<u8>,
        stake: Stake,
    },
    /// Un lot de `PRIZES`, gagné ou acheté.
    Won {
        player: PlayerId,
        prize: u8,
    },
    /// La machine `k` a pris un coup de trop.
    Tilt {
        player: PlayerId,
        k: u8,
    },
    Joined(PlayerId),
    Left(PlayerId),
    /// Un joueur écrit à tout le monde.
    Chat {
        player: PlayerId,
        text: String,
    },
}

/// À qui s'adresse un message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum To {
    All,
    One(PlayerId),
}

pub fn encode<T: Serialize>(v: &T) -> Vec<u8> {
    postcard::to_stdvec(v).expect("ces types se sérialisent toujours")
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

/// La longueur d'un nom, en lettres.
pub const MAX_NAME: usize = 14;

/// Un nom présentable : court, sans caractères de contrôle.
pub fn tidy(name: &str) -> String {
    let clean: String = name.chars().filter(|c| c.is_alphanumeric() || " '-_.!?".contains(*c)).take(MAX_NAME).collect();
    let clean = clean.trim();
    if clean.is_empty() { "Sacripant".into() } else { clean.into() }
}

/// Les portes de la course, dans l'ordre ; la dernière est la ligne d'arrivée.
pub const GATES: [(f32, f32); 9] =
    [(28.0, 57.0), (58.0, 60.0), (76.0, 68.0), (96.0, 78.0), (76.0, 42.0), (74.0, 9.0), (45.0, -13.0), (34.0, 0.0), (0.0, 11.0)];
/// D'où part la course.
pub const START: (f32, f32) = (5.0, 50.0);
/// Où creuser : une croix de cailloux blancs marque la place.
pub const DIGS: [(f32, f32); 3] = [(-72.0, 113.0), (-52.0, -90.0), (90.0, 62.0)];

/// Les quatre disques de pierre autour du temple.
pub fn pads(island: &world::Island) -> [Vec3; 4] {
    let ruins = island.spot("ruines");
    [0.0_f32, 1.0, 2.0, 3.0].map(|k| {
        let a = ruins.yaw + 0.78 + k * std::f32::consts::FRAC_PI_2;
        let (x, z) = (ruins.at.x + a.sin() * 6.6, ruins.at.z + a.cos() * 6.6);
        vec3(x, island.ground(x, z), z)
    })
}

/// Où pointe le canon à cet instant : il tourne lentement. Lacet et hauteur.
pub fn cannon(island: &world::Island, now: f32) -> (f32, f32) {
    (island.spot("canon").yaw + 0.8 * (now * 0.5).sin(), 0.75)
}

/// La place de chacun à la remise des prix : pieds et regard. Les trois premiers montent sur le podium.
pub fn podium(island: &world::Island, rank: usize) -> (Vec3, f32) {
    let stage = island.spot("estrade");
    let on = |x: f32, y: f32, z: f32| stage.local(x, y, z);
    match rank {
        0 => (on(0.0, 1.45, -0.2), stage.yaw),
        1 => (on(-2.0, 1.0, -0.2), stage.yaw),
        2 => (on(2.0, 0.7, -0.2), stage.yaw),
        k => {
            let p = on((k as f32 - 5.0) * 1.5, 0.0, 4.2);
            (vec3(p.x, island.ground(p.x, p.z), p.z), stage.yaw + std::f32::consts::PI)
        }
    }
}

/// Les boutons dorés cachés sur l'île, aux mêmes endroits chez tout le monde.
pub fn buttons(island: &world::Island) -> Vec<Vec3> {
    let on = |x: f32, z: f32, up: f32| vec3(x, island.ground(x, z).max(0.0) + up, z);
    let s = |n: &str| island.spot(n).at;
    let mut all = vec![
        // Bien en vue, pour comprendre le principe.
        on(4.0, 24.0, 0.8),
        on(-8.0, 5.5, 0.8),
        s("ponton") + vec3(0.0, 0.8, -1.0),
        s("belvedere") + Vec3::Y * 0.8,
        s("phare") + vec3(2.6, 0.8, 0.0),
        s("plongeoir") + vec3(3.0, 0.8, 1.6),
        s("moulin") + vec3(0.0, 4.9, 0.0),
        s("cloche") + vec3(1.3, -5.0, 1.3),
        s("statue") + vec3(0.0, 1.9, 0.0),
        s("fontaine") + vec3(0.0, 4.4, 0.0),
        s("ilotSphinx") + vec3(-4.0, 0.8, 3.0),
        s("souvenir") + vec3(3.0, 0.8, 1.0),
        s("tresor") + vec3(-4.0, 0.8, 2.0),
        s("geant") + vec3(0.0, 10.4, 0.0),
        s("epee") + vec3(3.0, 0.8, 1.0),
        s("ruines") + vec3(0.0, 5.9, 0.0),
        s("canon") + vec3(-7.0, 0.8, 3.0),
        s("lac") + vec3(1.0, 0.7, 2.0),
        s("clairiere") + vec3(0.0, 9.0, -5.2),
        s("butA") + vec3(-1.0, 3.6, 0.0),
        s("campement") + vec3(5.0, 5.8, -4.0),
        s("epouvantail") + vec3(0.0, 1.2, 0.0),
        s("rive") + vec3(0.0, 0.8, 0.0),
        s("puits") + vec3(0.0, 4.4, 0.0),
    ];
    // Des toits : chaque maison sur trois en cache un.
    let roofs = island.things.iter().filter(|t| t.model.starts_with("house") || t.model.starts_with("cottage")).step_by(3);
    all.extend(roofs.map(|t| t.at + Vec3::Y * (if t.model.starts_with("house2") { 8.9 } else { 6.4 })));
    for (x, z) in [(20.0, 52.0), (-28.0, 62.0), (86.0, -24.0), (-60.0, 30.0), (30.0, -60.0), (-20.0, -62.0), (-84.0, -30.0), (64.0, 40.0)] {
        all.push(on(x, z, 0.8));
    }
    all.truncate(40);
    all
}
