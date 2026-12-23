//! Ce qui mord, où, avec quel appât, et comment ça se débat au bout de la ligne.

use serde::{Deserialize, Serialize};
use world::Island;
use world::glam::{Vec2, Vec3, vec2, vec3};
use world::island::{CAVE, DEEP, POND};
use world::noise::Dice;

use crate::Item;

/// Les eaux de l'île : chacune a ses habitants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Water {
    Shore,
    Deep,
    Cold,
    Lake,
    /// Le trou dans la glace de l'étang.
    Ice,
    Fountain,
    Cave,
}

/// Le trou scié dans la glace, et la fontaine : où, et de quel rayon.
pub const HOLE: (f32, f32, f32) = (POND.x - 2.2, POND.y + 1.2, 1.35);
const FOUNTAIN: f32 = 2.5;
/// Plus loin que ça, le fil casse.
pub const REACH: f32 = 26.0;

impl Water {
    /// L'eau à cet endroit, et son niveau.
    pub fn at(island: &Island, at: Vec3) -> Option<(Water, f32)> {
        let p = vec2(at.x, at.z);
        if at.y < DEEP {
            let pool = vec2(CAVE.x + 6.0, CAVE.z + 3.5);
            return (p.distance(pool) < 3.3).then_some((Water::Cave, CAVE.y + 0.14));
        }
        if p.distance(vec2(HOLE.0, HOLE.1)) < HOLE.2 {
            return Some((Water::Ice, island.ground(p.x, p.y) + 0.1));
        }
        if p.length() < FOUNTAIN {
            return Some((Water::Fountain, island.ground(0.0, 0.0) + 0.46));
        }
        let level = island.water(p.x, p.y)?;
        let kind = match () {
            _ if level > 1.0 => Water::Lake,
            _ if p.distance(POND) < 85.0 => Water::Cold,
            _ if island.inland(p.x, p.y) < -30.0 => Water::Deep,
            _ => Water::Shore,
        };
        Some((kind, level))
    }

    /// Où flotte un bouchon tombé là, s'il a trouvé de l'eau. Dans la fontaine, il glisse des vasques jusqu'au bassin.
    pub fn under(island: &Island, end: Vec3) -> Option<(Water, Vec3)> {
        let (water, level) = Water::at(island, end)?;
        let mut p = vec2(end.x, end.z);
        if water == Water::Fountain {
            p = p.normalize_or(Vec2::Y) * p.length().clamp(1.5, FOUNTAIN - 0.5);
        } else if end.y > level + 0.4 {
            return None;
        }
        Some((water, vec3(p.x, level, p.y)))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
pub enum Rank {
    Junk,
    Common,
    Fair,
    Rare,
    Legend,
}

impl Rank {
    pub fn name(self) -> &'static str {
        match self {
            Rank::Junk => "Bric-à-brac",
            Rank::Common => "Courant",
            Rank::Fair => "Peu commun",
            Rank::Rare => "Rare",
            Rank::Legend => "Légendaire",
        }
    }
    pub fn points(self) -> u32 {
        match self {
            Rank::Junk => 5,
            Rank::Common => 15,
            Rank::Fair => 35,
            Rank::Rare => 80,
            Rank::Legend => 250,
        }
    }
    fn weight(self) -> f32 {
        match self {
            Rank::Junk => 2.0,
            Rank::Common => 10.0,
            Rank::Fair => 5.0,
            Rank::Rare => 1.8,
            Rank::Legend => 0.35,
        }
    }
}

/// Une espèce, ou ce qui en tient lieu.
pub struct Kind {
    /// Avec son article.
    pub name: &'static str,
    pub model: &'static str,
    waters: &'static [Water],
    /// Ne mord qu'à l'aube et au crépuscule.
    dusk: bool,
    pub rank: Rank,
    /// La plus petite et la plus grande taille, en centimètres.
    size: (u16, u16),
    /// L'appât qui lui fait tourner la tête.
    pub bait: Option<Item>,
    pub text: &'static str,
    /// Ce qu'on en dit tant qu'on ne l'a pas vu : une devinette, que Firmin recopie sur son ardoise.
    pub clue: &'static str,
}

const SEA: &[Water] = &[Water::Shore, Water::Deep];
const ANY: &[Water] = &[Water::Shore, Water::Deep, Water::Cold, Water::Lake];

const fn k(
    name: &'static str,
    model: &'static str,
    waters: &'static [Water],
    rank: Rank,
    size: (u16, u16),
    text: &'static str,
    clue: &'static str,
) -> Kind {
    Kind { name, model, waters, dusk: false, rank, size, bait: None, text, clue }
}
impl Kind {
    const fn dusk(mut self) -> Self {
        self.dusk = true;
        self
    }
    const fn likes(mut self, bait: Item) -> Self {
        self.bait = Some(bait);
        self
    }
    /// Son nom sans l'article, avec une majuscule.
    pub fn title(&self) -> String {
        let bare = ["Un ", "Une ", "Le "].iter().find_map(|a| self.name.strip_prefix(a)).unwrap_or(self.name);
        let mut c = bare.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
    }
    /// Le même nom, au milieu d'une phrase.
    pub fn plain(&self) -> String {
        let mut c = self.name.chars();
        if self.name.starts_with("Monsieur") {
            return self.name.into();
        }
        c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
    }
}

/// Dans l'ordre des portraits de `ui/poissons.png`.
pub const FISH: [Kind; 38] = [
    k(
        "Une sardine",
        "fish:sardine",
        &[Water::Shore],
        Rank::Common,
        (12, 22),
        "C'est donc elle qui avait bouché l'entrée du port.",
        "On raconte qu'une seule a suffi à boucher tout un port.",
    ),
    k(
        "Un maquereau",
        "fish:maquereau",
        &[Water::Shore],
        Rank::Common,
        (25, 45),
        "Rayé comme un pyjama, et à peu près aussi réveillé.",
        "Il garde son pyjama à rayures toute la journée.",
    ),
    k(
        "Un poisson-clown égaré",
        "fish:clown",
        &[Water::Shore],
        Rank::Fair,
        (8, 14),
        "Son père le cherche. Partout. Vraiment partout.",
        "Son papa traverserait l'océan pour retrouver ce petit orange.",
    ),
    k(
        "Un crabe",
        "fish:crabe",
        &[Water::Shore],
        Rank::Common,
        (15, 30),
        "Il avance dans la vie. Sur le côté.",
        "Même pour aller tout droit, il marche de travers.",
    ),
    k(
        "Un poisson-globe vexé",
        "fish:globe",
        &[Water::Shore],
        Rank::Fair,
        (20, 40),
        "Ne le contrariez pas : il gonfle.",
        "Contrariez-le, et il double de volume.",
    ),
    k(
        "Un poulpe devin",
        "fish:poulpe",
        &[Water::Shore],
        Rank::Rare,
        (60, 140),
        "Il a deviné le score du match. Huit fois.",
        "Il prédit les vainqueurs et peut serrer huit mains à la fois. La tomate le rend bavard.",
    )
    .likes(Item::Tomato),
    k(
        "Un poisson à trois yeux",
        "fish:troisYeux",
        &[Water::Shore],
        Rank::Rare,
        (25, 40),
        "La centrale assure que tout est parfaitement normal.",
        "Il nageait près d'une centrale où tout va très bien. Il cligne trois fois.",
    ),
    k(
        "Un thon pressé",
        "fish:thon",
        &[Water::Deep],
        Rank::Common,
        (90, 180),
        "Il allait quelque part. C'est fichu.",
        "Un grand sportif du large, qui finit trop souvent en boîte.",
    ),
    k(
        "Un espadon escrimeur",
        "fish:espadon",
        &[Water::Deep],
        Rank::Fair,
        (140, 260),
        "En garde ! Touché. Coulé.",
        "Il vit au large, toujours une épée au bout du nez.",
    )
    .likes(Item::Fish),
    k(
        "Une raie manta",
        "fish:raie",
        &[Water::Deep],
        Rank::Fair,
        (80, 200),
        "Elle volait. Personne n'a osé lui dire.",
        "Elle a des ailes, aucune plume, et ne quitte jamais la mer.",
    ),
    k(
        "Un poisson-lune",
        "fish:lune",
        &[Water::Deep],
        Rank::Rare,
        (120, 250),
        "Ce n'est pas une lune. C'est un poisson.",
        "Ce n'est pas une lune, même s'il en porte le nom. Il ne sort qu'à la nuit tombante.",
    )
    .dusk(),
    k(
        "Un requin timide",
        "fish:requin",
        &[Water::Deep],
        Rank::Rare,
        (180, 420),
        "Il a peur des baigneurs. Il paraît que c'est réciproque.",
        "Deux notes de contrebasse, et toute la plage sort de l'eau. Un petit poisson l'attire.",
    )
    .likes(Item::Fish),
    k(
        "Une baudroie de salon",
        "fish:baudroie",
        &[Water::Deep],
        Rank::Rare,
        (40, 100),
        "Éteignez en partant.",
        "Au large, à la nuit tombante, elle garde la lumière allumée pour lire.",
    )
    .dusk(),
    k(
        "Un sous-marin jaune",
        "fish:sousMarin",
        &[Water::Deep],
        Rank::Fair,
        (60, 90),
        "Nous y vivons tous, paraît-il.",
        "Il est jaune, il plonge, et quatre garçons dans le vent y habitent.",
    ),
    k(
        "Un Grand Ancien de poche",
        "fish:ancien",
        &[Water::Deep],
        Rank::Legend,
        (70, 160),
        "Ph'nglui… Ah non, pardon. Il bâillait.",
        "Il dort, et il rêve, dans une cité engloutie. Son nom ne se prononce pas : il s'éternue.",
    )
    .dusk()
    .likes(Item::Fish),
    k(
        "Un hareng",
        "fish:hareng",
        &[Water::Cold],
        Rank::Common,
        (20, 35),
        "Les détectives anglais y voient toujours une fausse piste.",
        "Dans l'eau froide, et dans les romans policiers anglais : une fausse piste.",
    ),
    k(
        "Un saumon",
        "fish:saumon",
        &[Water::Cold],
        Rank::Common,
        (60, 110),
        "Il était presque arrivé.",
        "Dans l'eau froide, toujours à contre-courant. Surtout le lundi.",
    ),
    k(
        "Un narval enchanté",
        "fish:narval",
        &[Water::Cold],
        Rank::Rare,
        (200, 400),
        "La licorne des mers. Elle préfère la carotte.",
        "La licorne des eaux froides. Comme tout ce qui ressemble à un cheval, elle aime les carottes.",
    )
    .likes(Item::Carrot),
    k(
        "Un omble chevalier",
        "fish:omble",
        &[Water::Ice],
        Rank::Common,
        (25, 50),
        "Sans cheval, ni peur, ni reproche.",
        "Un chevalier sans cheval, sous la glace de l'étang.",
    ),
    k(
        "Un contrebandier surgelé",
        "fish:contrebandier",
        &[Water::Ice],
        Rank::Rare,
        (170, 186),
        "« Je sais. »",
        "Un chasseur de primes l'a laissé au congélateur. Il tirait pourtant le premier.",
    ),
    k(
        "Un manchot en smoking",
        "fish:manchot",
        &[Water::Ice],
        Rank::Fair,
        (60, 90),
        "Il prendra un jus de hareng. Au shaker, pas à la cuillère.",
        "Toujours en smoking, toujours en mission, et la glace ne lui fait pas peur.",
    ),
    k(
        "Une carpe sans talent",
        "fish:carpe",
        &[Water::Lake],
        Rank::Common,
        (30, 70),
        "Elle éclabousse. Rien ne se passe.",
        "Elle éclabousse, et rien ne se passe. Il paraît qu'avec de la patience…",
    ),
    k(
        "Un brochet mal luné",
        "fish:brochet",
        &[Water::Lake],
        Rank::Fair,
        (60, 130),
        "Il avait déjà avalé trois hameçons et une montre.",
        "Le grincheux du lac. Il mordrait une cuillère, alors un petit poisson…",
    )
    .likes(Item::Fish),
    k(
        "Une grenouille couronnée",
        "fish:grenouille",
        &[Water::Lake],
        Rank::Fair,
        (12, 25),
        "Un bisou ? Non merci, elle a déjà un royaume.",
        "Un baiser, dit-on, et elle change de métier.",
    ),
    k(
        "Le Vieux Glouton",
        "fish:glouton",
        &[Water::Lake],
        Rank::Legend,
        (150, 240),
        "Quarante ans qu'il se moquait de Firmin.",
        "La terreur du lac. Il ne mord qu'à la tarte aux groseilles.",
    )
    .likes(Item::Pie),
    k(
        "Une carpe devenue dragon",
        "fish:dragon",
        &[Water::Lake],
        Rank::Legend,
        (300, 650),
        "Elle n'était pas nulle. Elle s'entraînait.",
        "Attrapez trois fois la plus nulle du lac. La suivante a de l'ambition.",
    ),
    k(
        "Monsieur Bulle",
        "fish:bulle",
        &[Water::Fountain],
        Rank::Fair,
        (18, 30),
        "Le poisson du maire. Il a un prénom, un coussin et un avocat.",
        "Il tourne en rond au milieu de la place. Le maire l'appelle Monsieur.",
    ),
    k(
        "Une tortue au bandeau",
        "fish:tortue",
        &[Water::Cave],
        Rank::Fair,
        (40, 70),
        "Elle remontait les égouts en quête d'une pizza.",
        "Sous terre, une adepte du nunchaku et de la quatre fromages.",
    ),
    k(
        "Un poisson sans lampe",
        "fish:aveugle",
        &[Water::Cave],
        Rank::Common,
        (10, 25),
        "Il fait noir. Il s'en moque.",
        "Au fond de la grotte, il n'a jamais payé une facture d'électricité.",
    ),
    k(
        "Une carpe de cristal",
        "fish:cristal",
        &[Water::Cave],
        Rank::Rare,
        (40, 80),
        "On voit à travers. Elle n'a rien à cacher.",
        "Au fond de la grotte, elle est si claire qu'on lit à travers.",
    ),
    k(
        "Un poisson traducteur",
        "fish:traducteur",
        SEA,
        Rank::Rare,
        (8, 15),
        "Dans l'oreille, il traduit tout. Surtout, pas de panique.",
        "Glissé dans l'oreille, il comprend toutes les langues de la galaxie. Surtout, pas de panique.",
    ),
    k(
        "Un poisson doré",
        "fish:dore",
        ANY,
        Rank::Rare,
        (20, 40),
        "Il exauce deux boutons. Avant, c'étaient trois vœux.",
        "Autrefois, trois vœux. Aujourd'hui, deux boutons dorés. C'est la crise.",
    ),
    k(
        "Une cartouche de jeu",
        "fish:cartouche",
        SEA,
        Rank::Junk,
        (10, 13),
        "Ça ne marche pas ? Soufflez dedans.",
        "Quand elle ne marchait pas, on soufflait dedans.",
    ),
    k(
        "Une cassette vidéo",
        "fish:cassette",
        ANY,
        Rank::Junk,
        (18, 20),
        "« Mardi 14 mars 1989 ». Rien d'autre sur l'étiquette.",
        "À rembobiner avant de la rendre.",
    ),
    k(
        "Une bouteille à la mer",
        "fish:bouteille",
        SEA,
        Rank::Junk,
        (28, 34),
        "Il y a un message dedans.",
        "Le plus lent des courriers. Il arrive toujours, on ne sait jamais où.",
    ),
    k(
        "Un canard de bain",
        "fish:canard",
        &[Water::Fountain, Water::Lake, Water::Shore],
        Rank::Junk,
        (10, 24),
        "Tombé d'un cargo en 1992. Il a fait le tour du monde.",
        "Tombé d'un cargo en 1992, il flotte encore. Coin.",
    ),
    k(
        "Une pièce à vœu",
        "fish:piece",
        &[Water::Fountain],
        Rank::Junk,
        (4, 6),
        "Quelqu'un attend toujours son poney.",
        "On la jette par-dessus l'épaule en pensant à un poney.",
    ),
    k(
        "Une vieille botte",
        "oldBoot",
        ANY,
        Rank::Junk,
        (30, 42),
        "Pointure 42. Tiens donc.",
        "Il en existe deux. On ne pêche jamais que la gauche.",
    ),
];

/// Ceux qui ont leur propre histoire, par leur place dans `FISH`.
pub mod id {
    pub const CARP: usize = 21;
    pub const GLUTTON: usize = 24;
    pub const DRAGON: usize = 25;
    pub const BULLE: usize = 26;
    pub const GOLD: usize = 31;
    pub const BOTTLE: usize = 34;
    pub const COIN: usize = 36;
    pub const BOOT: usize = 37;
}

/// Une prise : l'espèce, et sa taille en centimètres.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fish {
    pub k: u8,
    pub cm: u16,
}

/// Dans quelles conditions on trempe son bouchon.
pub struct Luck {
    pub water: Water,
    pub dusk: bool,
    /// Au milieu d'un banc de poissons.
    pub shoal: bool,
    pub bait: Option<Item>,
    /// Carpes déjà prises par cette personne.
    pub carps: u32,
}

impl Fish {
    /// Le numéro vient parfois du réseau : il ne mène jamais nulle part.
    pub fn kind(self) -> &'static Kind {
        &FISH[self.k as usize % FISH.len()]
    }
    /// D'une espèce connue, et d'une taille qu'elle peut avoir.
    pub(crate) fn sane(self) -> bool {
        FISH.get(self.k as usize).is_some_and(|kind| (kind.size.0..=kind.size.1).contains(&self.cm))
    }
    pub fn is(self, k: usize) -> bool {
        self.k as usize == k
    }
    pub fn junk(self) -> bool {
        self.kind().rank == Rank::Junk
    }
    pub fn long(self) -> f32 {
        f32::from(self.cm) / 100.0
    }
    /// Il faut les deux bras.
    pub fn heavy(self) -> bool {
        self.cm > 95
    }
    /// « 1,42 m » ou « 23 cm ».
    pub fn size(self) -> String {
        if self.cm >= 100 { format!("{},{:02} m", self.cm / 100, self.cm % 100) } else { format!("{} cm", self.cm) }
    }

    pub fn draw(luck: &Luck, dice: &mut Dice) -> Fish {
        let weigh = |(n, kind): (usize, &Kind)| {
            if !kind.waters.contains(&luck.water)
                || (kind.dusk && !luck.dusk)
                || (n == id::DRAGON && luck.carps < 3)
                || (n == id::GLUTTON && luck.bait != kind.bait)
            {
                return 0.0;
            }
            let mut w = kind.rank.weight();
            if luck.shoal {
                w *= if kind.rank == Rank::Junk {
                    0.2
                } else if kind.rank >= Rank::Rare {
                    2.0
                } else {
                    1.0
                };
            }
            if luck.bait.is_some() {
                w *= if kind.rank == Rank::Junk { 0.3 } else { 1.0 };
                if kind.bait == luck.bait {
                    w *= if kind.rank == Rank::Legend { 24.0 } else { 7.0 };
                }
            }
            w * if n == id::DRAGON { 24.0 } else { 1.0 }
        };
        let weights: Vec<f32> = FISH.iter().enumerate().map(weigh).collect();
        let mut left = dice.next() * weights.iter().sum::<f32>();
        let mut pick = weights.iter().position(|w| *w > 0.0).unwrap_or(id::BOOT);
        for (n, w) in weights.iter().enumerate().filter(|(_, w)| **w > 0.0) {
            pick = n;
            left -= w;
            if left < 0.0 {
                break;
            }
        }
        // Les géants sont rares, un peu moins dans un banc.
        Fish::sized(pick as u8, dice.next().powf(if luck.shoal { 1.1 } else { 1.7 }))
    }

    /// De la plus petite taille de l'espèce à la plus grande, de 0 à 1.
    pub(crate) fn sized(k: u8, t: f32) -> Fish {
        let (lo, hi) = FISH[k as usize % FISH.len()].size;
        Fish { k, cm: lo + (f32::from(hi - lo) * t).round() as u16 }
    }

    /// Une devinette pour l'ardoise : quelque chose que l'on peut vraiment attraper dans la journée.
    pub fn order(dice: &mut Dice, last: u8) -> u8 {
        let fits = |n: &usize| {
            let kind = &FISH[*n];
            *n != last as usize
                && (Rank::Common..=Rank::Rare).contains(&kind.rank)
                && !kind.dusk
                && !matches!(kind.waters, [Water::Cave] | [Water::Fountain])
        };
        let all: Vec<usize> = (0..FISH.len()).filter(fits).collect();
        *dice.pick(&all) as u8
    }
}

/// La vitesse qu'il faut pour aller d'un point à un autre en cloche, en tant de secondes.
pub fn lob(from: Vec3, to: Vec3, fall: f32, time: f32) -> Vec3 {
    (to - from) / time + Vec3::Y * (fall * time / 2.0)
}

/// Combien de temps vole un bouchon lancé à cette distance.
pub fn flight(far: f32) -> f32 {
    0.45 + far * 0.03
}

/// D'où part la ligne quand on lance : le bout de la canne, à peu près.
pub fn tip(at: Vec3, yaw: f32) -> Vec3 {
    at + Vec3::new(yaw.sin() * 0.95, 1.75, yaw.cos() * 0.95)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Landed,
    /// La ligne a cassé.
    Snapped,
    /// Trop de mou : il s'est décroché.
    Slipped,
}

/// Le bras de fer entre une personne et un poisson. On tire quand il se calme, on relâche quand il s'énerve.
#[derive(Clone, Debug)]
pub struct Fight {
    pub fish: Fish,
    /// De 1, au bout de la ligne, à 0, dans l'épuisette.
    pub far: f32,
    /// La tension du fil : à 1, il casse.
    pub strain: f32,
    /// Le poisson se débat.
    pub wild: bool,
    turn: f32,
    slack: f32,
    snap: f32,
    dice: Dice,
}

/// Force du poisson, et longueur de ligne ramenée par seconde.
fn power(fish: Fish) -> (f32, f32) {
    let (force, pace) = match fish.kind().rank {
        Rank::Junk => (0.25, 0.75),
        Rank::Common => (0.6, 0.42),
        Rank::Fair => (0.85, 0.3),
        Rank::Rare => (1.1, 0.22),
        Rank::Legend => (1.35, 0.155),
    };
    // Un gros se défend mieux qu'un petit de la même espèce.
    let (lo, hi) = fish.kind().size;
    let big = f32::from(fish.cm.saturating_sub(lo)) / f32::from((hi - lo).max(1));
    (force * (0.9 + 0.2 * big.min(1.0)), pace)
}

impl Fight {
    pub fn new(fish: Fish, seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let turn = 0.9 + dice.next() * 0.8;
        Self { fish, far: 1.0, strain: 0.25, wild: false, turn, slack: 0.0, snap: 0.0, dice }
    }

    /// `pull` : on mouline. `helpers` : combien de copains tirent avec nous.
    pub fn step(&mut self, pull: bool, helpers: usize, dt: f32) -> Option<Outcome> {
        let (force, pace) = power(self.fish);
        let force = force * [1.0, 0.72, 0.55][helpers.min(2)];
        self.turn -= dt;
        if self.turn < 0.0 {
            // Ce qui ne vit pas ne se débat pas.
            self.wild = !self.wild && !self.fish.junk();
            let t = self.dice.next();
            self.turn = if self.wild { 0.6 + t * (0.5 + force * 0.5) } else { 1.1 + t * 1.5 };
        }
        if pull {
            self.far -= pace * dt * if self.wild { 0.25 } else { 1.0 };
            self.strain += force * dt * if self.wild { 1.25 } else { 0.3 };
        } else {
            self.far += pace * dt * if self.wild { 0.55 } else { 0.08 };
            self.strain -= dt * if self.wild { 0.55 } else { 0.95 };
        }
        (self.far, self.strain) = (self.far.min(1.0), self.strain.clamp(0.0, 1.0));
        self.slack = if self.strain <= 0.0 && !self.fish.junk() { self.slack + dt } else { 0.0 };
        self.snap = if self.strain >= 1.0 { self.snap + dt } else { 0.0 };
        match () {
            _ if self.far <= 0.0 => Some(Outcome::Landed),
            _ if self.snap > 0.22 => Some(Outcome::Snapped),
            _ if self.slack > 2.6 => Some(Outcome::Slipped),
            _ => None,
        }
    }

    /// Personne ne peut faire mieux que ça : l'hôte s'en sert pour écarter les tricheurs.
    pub fn quickest(fish: Fish) -> f32 {
        1.0 / power(fish).1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_a_home_a_portrait_and_a_clue() {
        for (n, kind) in FISH.iter().enumerate() {
            assert!(!kind.waters.is_empty() && kind.size.0 <= kind.size.1 && !kind.clue.is_empty(), "{n} {}", kind.name);
            world::models::models().get(kind.model);
        }
        for (n, model) in [
            (id::CARP, "fish:carpe"),
            (id::GLUTTON, "fish:glouton"),
            (id::DRAGON, "fish:dragon"),
            (id::BULLE, "fish:bulle"),
            (id::GOLD, "fish:dore"),
            (id::BOTTLE, "fish:bouteille"),
            (id::COIN, "fish:piece"),
            (id::BOOT, "oldBoot"),
        ] {
            assert_eq!(FISH[n].model, model);
        }
        assert_eq!((FISH[4].title().as_str(), FISH[4].plain().as_str()), ("Poisson-globe vexé", "un poisson-globe vexé"));
        assert_eq!((Fish { k: 11, cm: 305 }).size(), "3,05 m");
    }

    #[test]
    fn the_right_water_the_right_bait() {
        let mut dice = Dice::new(9);
        let mut count = |luck: Luck, k: usize| (0..2000).filter(|_| Fish::draw(&luck, &mut dice).is(k)).count();
        let lake = |bait, carps| Luck { water: Water::Lake, dusk: false, shoal: false, bait, carps };
        assert_eq!(count(lake(None, 0), id::GLUTTON), 0);
        assert!(count(lake(Some(Item::Pie), 0), id::GLUTTON) > 300);
        assert_eq!(count(lake(None, 2), id::DRAGON), 0);
        assert!(count(lake(None, 3), id::DRAGON) > 300);
        assert_eq!(count(Luck { water: Water::Shore, dusk: true, shoal: true, bait: None, carps: 9 }, id::CARP), 0);
        for water in [Water::Shore, Water::Deep, Water::Cold, Water::Lake, Water::Ice, Water::Fountain, Water::Cave] {
            let f = Fish::draw(&Luck { water, dusk: false, shoal: false, bait: None, carps: 0 }, &mut dice);
            assert!(f.kind().waters.contains(&water));
        }
    }

    /// Joue un combat : on tire tant que `pull` le veut.
    fn play(fish: Fish, seed: u32, helpers: usize, pull: impl Fn(&Fight) -> bool) -> (Outcome, f32) {
        let mut f = Fight::new(fish, seed);
        for n in 0..8000 {
            let p = pull(&f);
            if let Some(o) = f.step(p, helpers, 0.0166) {
                return (o, n as f32 * 0.0166);
            }
        }
        panic!("un combat sans fin : {f:?}");
    }

    #[test]
    fn a_fight_rewards_a_light_hand() {
        for (k, kind) in FISH.iter().enumerate() {
            let fish = Fish { k: k as u8, cm: kind.size.1 };
            for seed in 0..12 {
                // Doucement : on relâche dès qu'il s'énerve.
                let (end, time) = play(fish, seed, 0, |f| !f.wild && f.strain < 0.8 || f.strain < 0.12);
                assert_eq!(end, Outcome::Landed, "{} {seed}", kind.name);
                assert!(time >= Fight::quickest(fish) * 0.99 && time < 32.0, "{} : {time} s", kind.name);
                // Comme une brute : ce qui est gros casse la ligne, ce qui ne se rend pas finit par partir.
                if kind.rank >= Rank::Rare {
                    assert_eq!(play(fish, seed, 0, |_| true).0, Outcome::Snapped, "{} {seed}", kind.name);
                }
                if kind.rank != Rank::Junk {
                    assert_eq!(play(fish, seed, 0, |_| false).0, Outcome::Slipped, "{} {seed}", kind.name);
                }
            }
        }
    }
}
