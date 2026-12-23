//! Ce que l'on voit dans les écrans du village : la borne, le Minitel, le web de 1997, et le cube.
//!
//! Rien ici ne connaît la fenêtre, le clavier ni la carte graphique. On donne une manette (`Pad`), le temps qui passe,
//! et l'on reçoit une image, des bruits et des scores : tout s'essaie sans lancer le jeu.

pub mod art;
pub mod cab;
pub mod canvas;
pub mod cube;
pub mod font;
pub mod games;
pub mod minitel;
pub mod toy;
pub mod web;

pub use canvas::Canvas;

/// Le plus long temps que l'on inscrive, en dixièmes de seconde. Au-delà, on a surtout été patient.
pub const HOUR: u32 = 36_000;

/// Un temps en secondes, tel qu'il s'inscrit au tableau.
pub fn tenths(time: f32) -> u32 {
    ((time * 10.0) as u32).min(HOUR)
}

/// Les touches de la manette, un bit chacune.
pub mod key {
    pub const UP: u16 = 1;
    pub const DOWN: u16 = 1 << 1;
    pub const LEFT: u16 = 1 << 2;
    pub const RIGHT: u16 = 1 << 3;
    /// Sauter, tirer, valider.
    pub const A: u16 = 1 << 4;
    pub const B: u16 = 1 << 5;
    /// Commencer, souffler un peu ; « Envoi » sur le Minitel.
    pub const START: u16 = 1 << 6;
    /// Revenir au choix des jeux.
    pub const BACK: u16 = 1 << 7;
    /// Les touches du Minitel.
    pub const HOME: u16 = 1 << 8;
    pub const NEXT: u16 = 1 << 9;
    pub const PREV: u16 = 1 << 10;
    pub const AGAIN: u16 = 1 << 11;
    pub const RUB: u16 = 1 << 12;
    pub const TAB: u16 = 1 << 13;
    pub const SHIFT: u16 = 1 << 14;
    /// La touche se répète toute seule, parce qu'on la tient.
    pub const STILL: u16 = 1 << 15;
}

/// Une lettre tapée. `digit` : le chiffre dessiné sur la même touche, car un clavier français le cache derrière Maj.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Letter {
    pub c: char,
    pub digit: Option<char>,
}

impl From<char> for Letter {
    fn from(c: char) -> Self {
        Self { c, digit: None }
    }
}

/// Tout ce que l'on fait des mains pendant une image. C'est la seule porte d'entrée : clavier, souris ou manette.
#[derive(Clone, Default, Debug)]
pub struct Pad {
    pub held: u16,
    /// Vient d'être enfoncé.
    pub hit: u16,
    pub typed: Vec<Letter>,
    /// La souris, en points de la toile, si elle est sur l'écran.
    pub at: Option<(f32, f32)>,
    pub moved: bool,
    pub down: bool,
    pub click: bool,
    /// Cran de molette, positif vers le haut.
    pub wheel: f32,
}

impl Pad {
    pub fn held(&self, k: u16) -> bool {
        self.held & k != 0
    }
    pub fn hit(&self, k: u16) -> bool {
        self.hit & k != 0
    }
    /// Valider, avec n'importe quel gros bouton.
    pub fn yes(&self) -> bool {
        self.hit(key::A | key::START)
    }
    /// -1, 0 ou 1.
    pub fn dx(&self) -> f32 {
        self.held(key::RIGHT) as i32 as f32 - self.held(key::LEFT) as i32 as f32
    }
    pub fn dy(&self) -> f32 {
        self.held(key::DOWN) as i32 as f32 - self.held(key::UP) as i32 as f32
    }
    /// La même manette pour les pas suivants d'une même image : ce qui vient d'être enfoncé ne l'est plus.
    pub fn after(&self) -> Self {
        Self { hit: 0, typed: vec![], click: false, moved: false, wheel: 0.0, ..*self }
    }
}

macro_rules! listed {
    ($(#[$m:meta])* pub enum $name:ident { $($(#[$v:meta])* $var:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub enum $name { $($(#[$v])* $var),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),*];
        }
    };
}

listed! {
    /// Les bruits : ici on dit seulement lequel, le jeu les fabrique.
    pub enum Sound {
        Coin, Tick, Pick, Back, Ready, Over, Record, Clear, Life, Letter,
        Crumb, Feast, Catch, Lost, Fruit,
        Shot, Boom, Cluck, Splat, Saucer, March, Zap,
        Bounce, Brick, Stone, Bonus, Stick,
        Bleat, Bell, Howl,
        Engine, Skid, Crash, Gate, Beep, Go,
        Step, Jump, Smash, Roll, Climb,
        Hop, Splash, Honk,
        Key, Carrier, Hangup, Modem, Disk, Good, Bad, Mail,
        Turn, Snap, Fanfare, Mix,
    }
}

listed! {
    /// Les petits airs qui tournent en boucle.
    pub enum Song { Attract, Maze, Hens, Bricks, Herd, Rally, Mill, Hedgehog, Midi }
}

/// Un bruit à faire entendre, et à quelle vitesse.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bip {
    pub sound: Sound,
    pub speed: f32,
}

/// Ce qui sort d'un écran, hors l'image.
#[derive(Default, Debug)]
pub struct Out {
    pub bips: Vec<Bip>,
    /// Une partie finie : quel jeu, combien, et les trois initiales.
    pub scores: Vec<Score>,
    /// Ce que l'on écrit aux autres joueurs.
    pub mails: Vec<String>,
    /// Une signature dans le livre d'or.
    pub signed: Vec<String>,
    /// Le numéro d'un murmure que l'on vient de lire.
    pub heard: Vec<u8>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Score {
    pub feat: Feat,
    pub points: u32,
    pub tag: String,
}

impl Out {
    pub fn bip(&mut self, sound: Sound) {
        self.at(sound, 1.0);
    }
    pub fn at(&mut self, sound: Sound, speed: f32) {
        self.bips.push(Bip { sound, speed });
    }
}

listed! {
    /// Ce qui a son tableau des records.
    pub enum Feat { Maze, Hens, Bricks, Herd, Rally, Mill, Hedgehog, Mines, Cube }
}

impl Feat {
    pub fn from_u8(n: u8) -> Option<Self> {
        Self::ALL.get(n as usize).copied()
    }
    pub fn name(self) -> &'static str {
        match self {
            Feat::Maze => "MIETTES",
            Feat::Hens => "POULES DE L'ESPACE",
            Feat::Bricks => "LA CROÛTE",
            Feat::Herd => "LE TROUPEAU",
            Feat::Rally => "RALLYE DE L'ÎLE",
            Feat::Mill => "LA MEULE",
            Feat::Hedgehog => "LE HÉRISSON",
            Feat::Mines => "DÉMINEUR",
            Feat::Cube => "LE CUBE",
        }
    }
    /// Comme dans une phrase : « record au Troupeau ».
    pub fn plain(self) -> &'static str {
        match self {
            Feat::Maze => "à Miettes",
            Feat::Hens => "aux Poules de l'espace",
            Feat::Bricks => "à La Croûte",
            Feat::Herd => "au Troupeau",
            Feat::Rally => "au Rallye de l'île",
            Feat::Mill => "à La Meule",
            Feat::Hedgehog => "au Hérisson",
            Feat::Mines => "au démineur",
            Feat::Cube => "au cube",
        }
    }
    /// Ici, le plus petit gagne : c'est un temps, en dixièmes de seconde.
    pub fn timed(self) -> bool {
        matches!(self, Feat::Mines | Feat::Cube)
    }
    pub fn beats(self, new: u32, old: u32) -> bool {
        if self.timed() { new < old } else { new > old }
    }
    /// Personne n'a jamais fait mieux que ça : au-delà, on ne vous croit pas.
    pub fn sane(self, points: u32) -> bool {
        match self {
            Feat::Mines => (20..=HOUR).contains(&points),
            Feat::Cube => (30..=HOUR).contains(&points),
            _ => (1..=9_999_990).contains(&points),
        }
    }
    pub fn show(self, points: u32) -> String {
        if self.timed() {
            let (min, tenths) = (points / 600, points % 600);
            let s = format!("{},{}", tenths / 10, tenths % 10);
            return if min > 0 { format!("{min} min {s:0>4} s") } else { format!("{s} s") };
        }
        spaced(points)
    }
}

/// Un écran du village : on lui donne la manette et le temps, il rend une image.
pub trait Screen: Send + Sync {
    fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out);
    fn draw(&mut self, c: &mut Canvas, town: &Town);
    fn song(&self) -> Option<Song>;
    fn size(&self) -> (i32, i32);
    /// Vrai si les lettres servent à écrire : elles ne valent alors plus des flèches.
    fn writes(&self) -> bool {
        false
    }
    /// Pour les essais : la partie en cours se joue toute seule.
    fn autopilot(&mut self, _on: bool) {}
}

/// Un record de la partie, tel que l'hôte le tient.
#[derive(Clone, PartialEq, Debug)]
pub struct Best {
    pub feat: Feat,
    pub points: u32,
    pub tag: String,
    /// Le nom de qui l'a fait.
    pub name: String,
    pub mine: bool,
}

/// Ce que le village raconte aux écrans.
#[derive(Clone, Default, Debug)]
pub struct Town {
    /// Notre nom, et les initiales de la dernière fois.
    pub name: String,
    pub tag: String,
    pub bests: Vec<Best>,
    /// Nos meilleurs scores à nous, toutes parties confondues.
    pub mine: Vec<(Feat, u32)>,
    /// Les joueurs présents, sauf nous.
    pub friends: Vec<String>,
    /// La messagerie : qui, et quoi.
    pub mail: Vec<(String, String)>,
    /// Une bêtise pas encore faite, avec ce qu'elle rapporte : titre, indice, points.
    pub pranks: Vec<(String, String, u32)>,
    /// Un clin d'œil pas encore vu : son rayon, et où chercher.
    pub winks: Vec<(String, String)>,
    /// Bêtises faites, et sur combien ; clins d'œil, et sur combien.
    pub done: [u32; 4],
    /// L'heure du village, de 0 (minuit passé) à 24.
    pub hour: f32,
    /// Il tonne, il neige, un dragon : ce que dit le ciel, si quelque chose s'y passe.
    pub sky: Option<String>,
    /// Les codes que personne ne donne, et ce qu'ils répondent.
    pub whispers: Vec<Murmur>,
    /// Le livre d'or, du plus ancien au plus récent.
    pub guests: Vec<String>,
    pub visits: u32,
    /// Une manette dans les mains, plutôt qu'un clavier : les modes d'emploi en parlent.
    pub thumbs: bool,
}

impl Town {
    /// Le nom d'une touche, ou celui du bouton qui fait pareil.
    pub fn hands<'a>(&self, key: &'a str, button: &'a str) -> &'a str {
        if self.thumbs { button } else { key }
    }
    pub fn best(&self, feat: Feat) -> Option<u32> {
        self.mine.iter().find(|m| m.0 == feat).map(|m| m.1)
    }
}

/// Un signe de l'anneau : son nom, et ses lignes brisées, de -1 à 1, `y` vers le haut.
pub type Glyph = (String, Vec<Vec<(f32, f32)>>);

/// Un service qui ne figure dans aucun annuaire.
#[derive(Clone, Default, Debug)]
pub struct Murmur {
    pub word: String,
    pub answer: String,
    pub signs: Vec<Glyph>,
}

/// 12345 devient « 12 345 ».
pub fn spaced(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Trois lettres pour la postérité, tirées d'un nom.
pub fn tag_of(name: &str) -> String {
    let mut t: String = name.chars().filter_map(plain_letter).take(3).collect();
    while t.len() < 3 {
        t.push('A');
    }
    t
}

/// La capitale sans accent d'une lettre.
pub fn plain_letter(c: char) -> Option<char> {
    let c = match c.to_lowercase().next()? {
        'à' | 'â' | 'ä' | 'á' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        c => c,
    };
    c.is_ascii_alphabetic().then(|| c.to_ascii_uppercase())
}

/// Sans accents et en capitales, pour comparer ce que l'on tape.
pub fn folded(text: &str) -> String {
    text.trim().chars().map(|c| plain_letter(c).unwrap_or(c)).collect()
}

/// Un petit dé à graine.
#[derive(Clone, Debug)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761) ^ 0x9e37_79b9)
    }
    fn roll(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }
    /// De 0 à 1.
    pub fn unit(&mut self) -> f32 {
        (self.roll() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
    pub fn index(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.index(from.len())]
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    pub fn shuffle<T>(&mut self, list: &mut [T]) {
        for k in (1..list.len()).rev() {
            list.swap(k, self.index(k + 1));
        }
    }
}

/// Un nombre stable tiré d'un texte.
pub fn seed_of(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261, |h, b| (h ^ b as u32).wrapping_mul(16_777_619))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_read_well() {
        assert_eq!(Feat::Maze.show(12345), "12 345");
        assert_eq!(Feat::Cube.show(345), "34,5 s");
        assert_eq!(Feat::Cube.show(1234), "2 min 03,4 s");
        assert!(Feat::Cube.beats(10, 20) && Feat::Maze.beats(20, 10));
        assert!(!Feat::Hens.sane(0) && !Feat::Cube.sane(3) && !Feat::Maze.sane(u32::MAX));
    }

    #[test]
    fn names_become_initials() {
        assert_eq!(tag_of("Élodie"), "ELO");
        assert_eq!(tag_of("Jo 2"), "JOA");
        assert_eq!(tag_of(""), "AAA");
        assert_eq!(folded(" Météo "), "METEO");
    }
}
