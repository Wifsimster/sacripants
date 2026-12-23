//! Les jeux du Minitel : le linge pendu, dix opérations, et le trésor du vieux phare.

use super::{Ask, Go, Page, Service};
use crate::canvas::Canvas;
use crate::{Dice, Out, Sound, Town, folded};

// ------------------------------------------------------------- le pendu

/// Un mot, et de quoi mettre sur la piste.
const WORDS: [(&str, &str); 36] = [
    ("MOUTON", "Il juge."),
    ("LAMPION", "Le soir, il éclaire. Ou il s'envole."),
    ("CHOUCROUTE", "Personne n'en a commandé."),
    ("ENCLUME", "Meuble de Barnabé."),
    ("GIROUETTE", "Change d'avis avec le vent."),
    ("CITROUILLE", "Tombe bien. De haut."),
    ("MOUSTACHE", "Il en manque une à la statue."),
    ("PONTON", "Le lit de Firmin."),
    ("CANARD", "Un nageur bruyant."),
    ("EPOUVANTAIL", "Bien habillé, peu bavard."),
    ("BIBLIOTHEQUE", "Chut."),
    ("CASSEROLE", "Un casque, selon l'heure."),
    ("BALANCOIRE", "Peut-elle faire le tour complet ?"),
    ("TROTTINETTE", "Va plus vite que Gaston."),
    ("CATAPULTE", "Pour rentrer plus tôt."),
    ("DISCOURS", "Quarante points à peine."),
    ("NENUPHAR", "Un radeau pour grenouille."),
    ("HERISSON", "Ne pas s'asseoir dessus."),
    ("PHARE", "Il cligne, mais ne dort pas."),
    ("SACRIPANT", "Vous."),
    ("KEPI", "Sans lui, plus de loi."),
    ("CULOTTE", "Le vent a bon dos."),
    ("BROUETTE", "Une voiture à une roue."),
    ("BAGUETTE", "Magique, ou bien cuite."),
    ("PARAPLUIE", "Un parachute, dit Pims."),
    ("LIMONADE", "Elle pique le nez."),
    ("PASSOIRE", "Une assiette avec des regrets."),
    ("CLOCHER", "Le plus haut des mal élevés."),
    ("GRENOUILLE", "Verte, et contente de l'être."),
    ("CONFITURE", "Colle fournie."),
    ("PANTOUFLE", "Une chaussure qui a renoncé."),
    ("TONNEAU", "On y roule très bien."),
    ("CAMEMBERT", "On le suit les yeux fermés."),
    ("CHAUSSETTE", "La deuxième est ailleurs."),
    ("BICYCLETTE", "Le facteur ne la freine pas."),
    ("SAUCISSON", "Il se coupe la parole."),
];
/// Combien de chaussettes tient le fil.
const PEGS: usize = 8;

pub struct Hanged {
    dice: Dice,
    word: usize,
    tried: Vec<char>,
    won: u32,
    lost: u32,
}

impl Hanged {
    pub fn new(seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        Self { word: dice.index(WORDS.len()), dice, tried: vec![], won: 0, lost: 0 }
    }
    fn missed(&self) -> usize {
        self.tried.iter().filter(|c| !WORDS[self.word].0.contains(**c)).count()
    }
    fn solved(&self) -> bool {
        WORDS[self.word].0.chars().all(|c| self.tried.contains(&c))
    }
    fn over(&self) -> bool {
        self.solved() || self.missed() >= PEGS
    }
}

impl Service for Hanged {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        let (word, hint) = WORDS[self.word];
        let (missed, over) = (self.missed(), self.over());
        p.head("LE PENDU", "Chaque erreur étend une chaussette.");
        p.picture(0, 4, &washing(missed));
        for (k, c) in word.chars().enumerate() {
            let x = 20 - word.len() as i32 * 3 / 2 + k as i32 * 3;
            let seen = self.tried.contains(&c);
            let text = if seen || over { c.to_string() } else { "_".into() };
            p.tall(x, 13, if seen { 7 } else { 4 }, 0, &text);
        }
        p.mid(16, 5, hint);
        let wrong: String = self.tried.iter().filter(|c| !word.contains(**c)).flat_map(|c| [*c, ' ']).collect();
        p.text(1, 18, 3, "Ratées :");
        p.text(10, 18, 5, &wrong);
        p.text(1, 19, 3, &format!("Trouvés : {}   Perdus : {}", self.won, self.lost));
        if self.solved() {
            p.blink(1, 21, 7, "GAGNÉ ! Le linge reste propre.");
        } else if over {
            p.blink(1, 21, 7, "PATATRAS ! Tout est dans la boue.");
        }
        if over {
            p.foot("Suite : un autre mot  Sommaire : partir");
        } else {
            p.text(1, 22, 6, "Une lettre, ou le mot :");
            p.text_field(25, 22, 13);
            p.foot("Envoi : proposer    Sommaire : 3615 ILE");
        }
    }
    fn ask(&mut self, ask: Ask, _town: &Town, out: &mut Out) -> Go {
        match ask {
            Ask::Send(_) | Ask::Next if self.over() => {
                self.word = (self.word + 1 + self.dice.index(WORDS.len() - 1)) % WORDS.len();
                self.tried.clear();
            }
            Ask::Send(t) => {
                let t = folded(&t);
                let (word, _) = WORDS[self.word];
                if t == word {
                    self.tried.extend(word.chars());
                } else if t.chars().count() == 1 {
                    let c = t.chars().next().unwrap_or('A');
                    if c.is_ascii_alphabetic() && !self.tried.contains(&c) {
                        self.tried.push(c);
                        out.bip(if word.contains(c) { Sound::Good } else { Sound::Bad });
                    }
                } else if t.chars().count() > 1 {
                    // Un mot entier raté coûte une chaussette : une lettre qui n'y est pas.
                    if let Some(c) = ('A'..='Z').rev().find(|c| !word.contains(*c) && !self.tried.contains(c)) {
                        self.tried.push(c);
                    }
                    out.bip(Sound::Bad);
                }
                if self.solved() {
                    self.won += 1;
                    out.bip(Sound::Fanfare);
                } else if self.over() {
                    self.lost += 1;
                    out.bip(Sound::Lost);
                }
            }
            Ask::Back => return Go::Home,
            _ => {}
        }
        Go::Show
    }
}

/// Un fil à linge entre deux poteaux, de plus en plus chargé ; à la fin, il lâche.
fn washing(n: usize) -> Canvas {
    let mut c = Canvas::new(80, 24);
    c.clear(0);
    c.rect(0, 22, 80, 2, 2);
    for x in [5, 73] {
        c.rect(x, 2, 2, 20, 5);
        c.rect(x - 2, 3, 6, 1, 5);
    }
    let broken = n >= PEGS;
    for x in 7..73 {
        let f = (x - 7) as f32 / 66.0;
        let sag = f * (1.0 - f) * 4.0 * (1.0 + n as f32 * 0.5);
        c.set(x, if broken { 21 - ((f - 0.5).abs() * 34.0) as i32 } else { 4 + sag as i32 }, 6);
    }
    for k in 0..n {
        let x = 10 + k as i32 * 8;
        let f = (x - 7) as f32 / 66.0;
        let y = if broken { 13 } else { 5 + (f * (1.0 - f) * 4.0 * (1.0 + n as f32 * 0.5)) as i32 };
        let g = if k % 2 == 0 { 7 } else { 4 };
        c.rect(x, y, 3, 6, g);
        c.rect(x, y + 5, 5, 3, g);
        c.rect(x, y + 2, 3, 1, 2);
    }
    c
}

// ------------------------------------------------------------- le calcul

pub struct Sums {
    dice: Dice,
    ask: String,
    answer: i32,
    at: u32,
    good: u32,
    left: f32,
    said: &'static str,
    best: u32,
    points: u32,
}

/// Le temps pour dix opérations.
const CLOCK: f32 = 60.0;

impl Sums {
    pub fn new(seed: u32) -> Self {
        Self { dice: Dice::new(seed), ask: String::new(), answer: 0, at: 0, good: 0, left: CLOCK, said: "", best: 0, points: 0 }
    }
    fn next(&mut self) {
        self.at += 1;
        let d = &mut self.dice;
        let hard = self.at as i32;
        let (a, b) = (3 + d.index(8 + hard as usize * 4) as i32, 2 + d.index(7 + hard as usize * 2) as i32);
        (self.ask, self.answer) = match d.index(if hard > 3 { 4 } else { 2 }) {
            0 => (format!("{a} + {b}"), a + b),
            1 => (format!("{} - {b}", a + b), a),
            2 => (format!("{} × {}", a % 12 + 2, b % 10 + 2), (a % 12 + 2) * (b % 10 + 2)),
            _ => {
                let m = b % 8 + 2;
                (format!("{} / {m}", m * (a % 12 + 2)), a % 12 + 2)
            }
        };
    }
    fn running(&self) -> bool {
        (1..=10).contains(&self.at) && self.left > 0.0
    }
}

impl Service for Sums {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        p.head("CALCUL", "Dix opérations. Lulu vous chronomètre.");
        if self.at == 0 {
            p.para(4, 7, 32, 6, "Les chiffres se tapent sans Maj. Trompez-vous vite : on ne revient pas en arrière.");
            p.mid(12, 7, "Envoi pour commencer");
            if self.best > 0 {
                p.mid(15, 5, &format!("Votre meilleur : {}", self.best));
            }
            p.foot("Envoi : allons-y    Sommaire : 3615 ILE");
            return;
        }
        if !self.running() {
            p.big(8, 6, 7, 0, "TERMINÉ !");
            p.mid(10, 6, &format!("{} justes sur 10", self.good));
            p.mid(11, 6, &format!("{} points", self.points));
            let say = match self.good {
                0..=2 => "Vous comptez comme Firmin : en dormant.",
                3..=5 => "Honorable. Pour un mouton.",
                6..=8 => "Célestine lève un sourcil. C'est rare.",
                9 => "Presque ! Le maire vous confie le budget.",
                _ => "Dix sur dix. La machine vous soupçonne.",
            };
            p.mid(14, 5, say);
            p.foot("Envoi : encore      Sommaire : 3615 ILE");
            return;
        }
        p.text(1, 5, 5, &format!("Opération {} sur 10", self.at));
        p.text(1, 6, 4, &format!("Justes : {}", self.good));
        p.text(24, 5, 5, &format!("Reste {:>2} s", self.left.ceil() as i32));
        let bar = (self.left / CLOCK * 38.0) as i32;
        for x in 0..38 {
            p.on(1 + x, 8, 7, if x < bar { 6 } else { 1 }, " ");
        }
        p.big((40 - self.ask.chars().count() as i32 * 2) / 2, 12, 7, 0, &self.ask);
        p.mid(16, 5, self.said);
        p.text(12, 19, 6, "Réponse :");
        p.digit_field(22, 19, 4);
        p.foot("Envoi : répondre    Sommaire : 3615 ILE");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, out: &mut Out) -> Go {
        match ask {
            Ask::Back => return Go::Home,
            Ask::Send(_) if self.at == 0 => self.next(),
            Ask::Send(_) if !self.running() => (self.at, self.good, self.left, self.points, self.said) = (0, 0, CLOCK, 0, ""),
            Ask::Send(t) => {
                let Ok(n) = t.parse::<i32>() else { return Go::Stay };
                if n == self.answer {
                    self.good += 1;
                    self.points += 10 + self.left as u32 / 2;
                    self.said = "Juste.";
                    out.bip(Sound::Good);
                } else {
                    self.said = "Non. Mais c'était bien tapé.";
                    out.bip(Sound::Bad);
                }
                self.next();
                if self.at > 10 {
                    self.best = self.best.max(self.points);
                    out.bip(Sound::Fanfare);
                }
            }
            _ => return Go::Stay,
        }
        Go::Show
    }
    fn tick(&mut self, dt: f32, _town: &Town) -> bool {
        if !self.running() {
            return false;
        }
        let before = self.left.ceil();
        self.left -= dt;
        self.left.ceil() != before
    }
}

// ------------------------------------------------------------- l'aventure

/// Le trésor du vieux phare.
pub const TREASURE: &str = "Un papier plié en huit : « Composez le 3617 TOILE. C'est plus grand que l'île. »";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Room {
    Beach,
    Path,
    Square,
    Hall,
    Meadow,
    Gate,
    Stairs,
    Lantern,
}

use Room::*;

/// D'où, par où, et où cela mène.
const WAYS: [(Room, char, Room); 14] = [
    (Beach, 'N', Path),
    (Path, 'S', Beach),
    (Path, 'N', Square),
    (Path, 'E', Meadow),
    (Path, 'O', Gate),
    (Square, 'S', Path),
    (Square, 'N', Hall),
    (Hall, 'S', Square),
    (Meadow, 'O', Path),
    (Gate, 'E', Path),
    (Gate, 'H', Stairs),
    (Stairs, 'B', Gate),
    (Stairs, 'H', Lantern),
    (Lantern, 'B', Stairs),
];

#[derive(Default)]
pub struct Quest {
    room: Option<Room>,
    bag: Vec<&'static str>,
    /// Ce qui a déjà été fait ou pris.
    done: Vec<&'static str>,
    said: String,
    turns: u32,
}

impl Quest {
    pub fn new() -> Self {
        Self {
            room: Some(Beach),
            said: "On dit que le vieux phare cache un trésor. On dit aussi beaucoup de choses sur l'oie.".into(),
            ..Self::default()
        }
    }
    fn here(&self) -> Room {
        self.room.unwrap_or(Beach)
    }
    fn did(&self, what: &str) -> bool {
        self.done.contains(&what)
    }
    fn has(&self, what: &str) -> bool {
        self.bag.contains(&what)
    }

    /// Ce que l'on voit d'ici : le nom de l'endroit, puis le reste.
    fn sight(&self) -> (&'static str, String) {
        let goose = !self.did("oie");
        match self.here() {
            Beach => ("LA PLAGE", "La mer avance, recule, hésite. Un chemin monte au nord.".into()),
            Path => {
                let more = if self.did("trefle") { "" } else { " Un trèfle à quatre feuilles pousse au milieu, l'air de rien." };
                ("LE CHEMIN", format!("La plage au sud, le village au nord, un pré à l'est, le vieux phare à l'ouest.{more}"))
            }
            Square => {
                let more =
                    if self.did("baguette") { "Le boulanger cherche quelque chose." } else { "Une baguette refroidit sur une fenêtre." };
                ("LA PLACE", format!("{more} La mairie est au nord, le chemin au sud."))
            }
            Hall => {
                let more = if self.did("lampe") { "Il en manque la lampe." } else { "Une lampe à huile brûle sur son bureau." };
                ("LA MAIRIE", format!("Le maire ronfle sur un discours. {more} Le parquet grince. Sortie au sud."))
            }
            Meadow => {
                let more = if self.did("clef") { "Blanquette digère." } else { "Blanquette mâche quelque chose qui tinte." };
                ("LE PRÉ", format!("De l'herbe, et une brebis. {more} Le chemin est à l'ouest."))
            }
            Gate => {
                let door = if self.did("porte") { "La porte est ouverte : on peut monter." } else { "La porte est fermée à clef." };
                let guard = if goose { "L'OIE est devant, et elle a l'air d'avoir faim. " } else { "" };
                ("LE VIEUX PHARE", format!("{guard}{door} Le chemin est à l'est."))
            }
            Stairs => {
                let more = if self.did("lumiere") {
                    "Cent marches, et une araignée polie. Ça monte encore."
                } else {
                    "Il fait noir comme dans un discours. On n'ose pas monter."
                };
                ("L'ESCALIER", format!("{more} On peut redescendre."))
            }
            Lantern => {
                let more = if self.did("coffre") { "Le coffre est ouvert." } else { "Un coffre attend depuis cent ans." };
                ("LA LANTERNE", format!("Toute l'île, en petit. {more} On peut redescendre."))
            }
        }
    }

    fn take(&mut self, what: &'static str, say: &str) -> String {
        self.bag.push(what);
        self.done.push(what);
        say.into()
    }

    fn walk(&mut self, way: char) -> String {
        let from = self.here();
        let Some((_, _, to)) = WAYS.iter().find(|w| w.0 == from && w.1 == way).copied() else {
            return match way {
                'S' if from == Beach => "Vous avez de l'eau jusqu'aux genoux. Puis jusqu'aux idées. Demi-tour.".into(),
                _ => "Par là, il n'y a rien. Même pas de l'herbe.".into(),
            };
        };
        if to == Stairs && from == Gate {
            if !self.did("oie") {
                return "L'oie siffle. Vous reculez, avec dignité.".into();
            }
            if !self.did("porte") {
                return "La porte est fermée à clef.".into();
            }
        }
        if to == Lantern && !self.did("lumiere") {
            return "Dans le noir ? L'araignée vous le déconseille.".into();
        }
        self.room = Some(to);
        if to == Hall && !self.did("chaussures") && self.did("reveil") {
            return "Le maire ouvre un œil. Marchez doucement.".into();
        }
        String::new()
    }

    /// Un verbe, un nom, et l'on fait ce que l'on peut.
    fn act(&mut self, text: &str) -> (String, Option<Sound>) {
        let said = folded(text);
        let mut words =
            said.split_whitespace().filter(|w| !["LE", "LA", "LES", "L", "UN", "UNE", "AU", "A", "DU", "MES", "SES", "VERS"].contains(w));
        let (verb, noun) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let noun = noun.trim_start_matches("L'");
        let is = |list: &[&str]| list.contains(&verb);
        let here = self.here();
        let way = match if is(&["ALLER", "VA", "MARCHER", "COURIR"]) { noun } else { verb } {
            "N" | "NORD" => Some('N'),
            "S" | "SUD" => Some('S'),
            "E" | "EST" => Some('E'),
            "O" | "OUEST" | "W" => Some('O'),
            "H" | "HAUT" | "MONTER" | "GRIMPER" => Some('H'),
            "B" | "BAS" | "DESCENDRE" | "REDESCENDRE" => Some('B'),
            "ENTRER" => Some(if here == Square { 'N' } else { 'H' }),
            "SORTIR" => Some(if here == Hall { 'S' } else { 'B' }),
            _ => None,
        };
        if let Some(w) = way {
            return (self.walk(w), Some(Sound::Step));
        }
        if is(&["PRENDRE", "VOLER", "RAMASSER", "CUEILLIR", "ATTRAPER", "PRENDS"]) {
            let say = match (here, noun) {
                (Path, "TREFLE") if !self.did("trefle") => self.take("trefle", "Cueilli. Il porte chance, surtout à qui le mange."),
                (Square, "BAGUETTE" | "PAIN") if !self.did("baguette") => {
                    self.take("baguette", "Chaude. Vous n'en mangez que le bout. Bon, deux bouts.")
                }
                (Hall, "LAMPE") if !self.did("lampe") && !self.did("chaussures") => {
                    self.done.push("reveil");
                    self.room = Some(Square);
                    return (
                        "CRIIIC, fait le parquet. « QUI VA LÀ ? » Vous voilà dehors. Vos chaussures font trop de bruit.".into(),
                        Some(Sound::Bad),
                    );
                }
                (Hall, "LAMPE") if !self.did("lampe") => {
                    self.take("lampe", "Vous l'emportez sur la pointe des chaussettes. Le maire rêve qu'on l'applaudit.")
                }
                (Hall, "DISCOURS") => "Vingt-sept pages. Vous le reposez, par pitié pour vos bras.".into(),
                (Hall, "CHAPEAU") => "Il dort avec. Il a l'habitude.".into(),
                (Meadow, "CLEF" | "CLE") => "Dans la bouche d'une brebis ? Il faudrait lui proposer mieux.".into(),
                (Gate, "OIE") => "Elle vous prend d'abord. Par la culotte.".into(),
                _ => "Vous prenez surtout votre temps.".into(),
            };
            return (say, None);
        }
        if is(&["DONNER", "OFFRIR", "TENDRE", "LANCER", "NOURRIR"]) {
            if noun == "TREFLE" && here == Meadow && self.has("trefle") {
                self.bag.retain(|b| *b != "trefle");
                let say = self.take("clef", "Elle avale le trèfle, et recrache une CLEF. Tout le monde y gagne.");
                return (say, Some(Sound::Bleat));
            }
            if noun == "BAGUETTE" && here == Gate && self.has("baguette") {
                self.bag.retain(|b| *b != "baguette");
                self.done.push("oie");
                return ("L'oie emporte la baguette comme une médaille. La voie est libre.".into(), Some(Sound::Honk));
            }
            return ("Personne n'en veut. Ou alors vous ne l'avez pas.".into(), None);
        }
        if is(&["OUVRIR", "DEVERROUILLER"]) {
            if here == Gate && noun != "OIE" {
                return if !self.did("oie") {
                    ("L'oie n'est pas d'accord.".into(), Some(Sound::Honk))
                } else if self.has("clef") {
                    self.done.push("porte");
                    ("La clef tourne. La porte grogne, et s'ouvre.".into(), Some(Sound::Gate))
                } else {
                    ("Il faudrait la clef.".into(), None)
                };
            }
            if here == Lantern && !self.did("coffre") {
                self.done.push("coffre");
                return (TREASURE.into(), Some(Sound::Fanfare));
            }
            return ("Rien ne s'ouvre ici, à part votre bouche.".into(), None);
        }
        if is(&["ALLUMER"]) && self.has("lampe") {
            if here == Stairs {
                self.done.push("lumiere");
                return ("La flamme tremble, vous aussi. On y voit !".into(), Some(Sound::Good));
            }
            return ("Il fait assez clair. Gardez-la pour le noir.".into(), None);
        }
        if is(&["ENLEVER", "OTER", "RETIRER", "QUITTER"]) && noun.starts_with("CHAUSSURE") {
            self.done.push("chaussures");
            return ("Voilà. L'une de vos chaussettes a un trou. On ne dira rien.".into(), None);
        }
        let say = match verb {
            "" => "Il faut dire quelque chose.".into(),
            "REGARDER" | "R" | "VOIR" => String::new(),
            "AIDE" | "HELP" => "Essayez : nord, prendre, donner, ouvrir, allumer, enlever, regarder, sac.".into(),
            "SAC" | "INVENTAIRE" | "I" if self.bag.is_empty() => "Vos poches contiennent des trous.".into(),
            "SAC" | "INVENTAIRE" | "I" => format!("Vous portez : {}.", self.bag.join(", ")),
            "EMBRASSER" => "Ça ne se fait pas sans prévenir.".into(),
            "CRIER" => "L'écho répond, vexé.".into(),
            "MANGER" => "Vous avez déjà mangé. Tout le monde l'a vu.".into(),
            "DORMIR" => "Vous dormez un peu. Firmin serait fier.".into(),
            "PARLER" => "La conversation s'engage. Elle se dégage aussitôt.".into(),
            "NAGER" => "Vous faites trois brasses. La quatrième vous ramène.".into(),
            "CREUSER" => "Avec quoi ? Vos ongles sont propres pour une fois.".into(),
            _ => "La machine cligne. Elle n'a pas compris. (AIDE)".into(),
        };
        (say, None)
    }
}

impl Service for Quest {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        let (name, sight) = self.sight();
        p.head("AVENTURE", "Le trésor du vieux phare");
        p.text(1, 5, 7, name);
        p.text(29, 5, 3, &format!("tour {:>4}", self.turns.min(9_999)));
        let y = p.para(1, 7, 38, 5, &sight);
        p.para(1, y.max(11) + 1, 38, 7, &self.said);
        if self.did("coffre") {
            p.rule(18, 4);
            p.mid(19, 6, &format!("TRÉSOR TROUVÉ en {} tours", self.turns));
        }
        p.text(1, 21, 4, "Que faites-vous ?");
        p.text(1, 22, 7, "►");
        p.text_field(3, 22, 34);
        p.foot("Envoi : agir   Suite : aide   « sac »");
    }
    /// Les chemins, puis ce qu'il y a à faire ici, mêlé à ce qui ne sert à rien : il faut bien chercher un peu.
    fn phrases(&self) -> Vec<&'static str> {
        let here = self.here();
        let way = |c: char| match c {
            'N' => "nord",
            'S' => "sud",
            'E' => "est",
            'O' => "ouest",
            'H' => "monter",
            _ => "descendre",
        };
        let mut all: Vec<_> = WAYS.iter().filter(|w| w.0 == here).map(|w| way(w.1)).collect();
        all.extend(match here {
            Beach => ["nager", "creuser"],
            Path => ["prendre le trèfle", "manger"],
            Square => ["prendre la baguette", "crier"],
            Hall => ["prendre la lampe", "prendre le discours"],
            Meadow => ["prendre la clef", "donner le trèfle"],
            Gate => ["ouvrir la porte", "donner la baguette"],
            Stairs => ["allumer la lampe", "crier"],
            Lantern => ["ouvrir le coffre", "dormir"],
        });
        all.extend(["enlever mes chaussures", "regarder", "sac", "aide"]);
        all
    }
    fn ask(&mut self, ask: Ask, _town: &Town, out: &mut Out) -> Go {
        match ask {
            Ask::Back => return Go::Home,
            Ask::Next => self.said = self.act("AIDE").0,
            Ask::Again => {}
            Ask::Send(t) => {
                self.turns += 1;
                let (said, sound) = self.act(&t);
                self.said = said;
                if let Some(s) = sound {
                    out.bip(s);
                }
            }
        }
        Go::Show
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_treasure_can_be_found() {
        let mut q = Quest::new();
        let moves = [
            "nord",
            "prendre le trèfle",
            "nord",
            "prendre la baguette",
            "entrer",
            "prendre lampe",
            "enlever chaussures",
            "nord",
            "voler la lampe",
            "sud",
            "sud",
            "est",
            "donner trèfle",
            "ouest",
            "ouest",
            "monter",
            "donner la baguette",
            "ouvrir porte",
            "monter",
            "monter",
            "allumer lampe",
            "monter",
            "ouvrir le coffre",
        ];
        for m in moves {
            q.act(m);
        }
        assert_eq!(q.here(), Lantern);
        assert!(q.did("coffre"), "{:?}", q.done);
    }

    /// Tout ce qu'il faut dire se trouve dans les phrases toutes prêtes : l'aventure se finit sans clavier.
    #[test]
    fn it_can_be_finished_without_a_keyboard() {
        let mut q = Quest::new();
        let moves = [
            "nord",
            "prendre le trèfle",
            "nord",
            "prendre la baguette",
            "enlever mes chaussures",
            "nord",
            "prendre la lampe",
            "sud",
            "sud",
            "est",
            "donner le trèfle",
            "ouest",
            "ouest",
            "donner la baguette",
            "ouvrir la porte",
            "monter",
            "allumer la lampe",
            "monter",
            "ouvrir le coffre",
        ];
        for m in moves {
            assert!(q.phrases().contains(&m) && m.chars().count() <= 34, "« {m} » manque dans {:?}", q.here());
            q.act(m);
        }
        assert!(q.did("coffre"), "{:?}", q.done);
    }

    #[test]
    fn nothing_works_in_the_wrong_order() {
        let mut q = Quest::new();
        for m in ["nord", "ouest", "monter", "ouvrir la porte", "donner baguette"] {
            q.act(m);
        }
        assert_eq!(q.here(), Gate);
        q.done.push("oie");
        q.act("monter");
        assert_eq!(q.here(), Gate, "la porte est fermée");
    }

    #[test]
    fn hanged_words_can_be_typed_and_won() {
        for (w, _) in WORDS {
            assert!(w.chars().all(|c| c.is_ascii_uppercase()) && w.len() <= 12, "{w}");
        }
        let (mut h, town, mut out) = (Hanged::new(1), Town::default(), Out::default());
        let word = WORDS[h.word].0;
        for c in word.chars() {
            h.ask(Ask::Send(c.to_string()), &town, &mut out);
        }
        assert!(h.solved() && h.won == 1 && h.missed() == 0);
        h.ask(Ask::Next, &town, &mut out);
        for _ in 0..PEGS {
            h.ask(Ask::Send("faux mot".into()), &town, &mut out);
        }
        assert_eq!(h.lost, 1);
    }

    #[test]
    fn sums_are_fair() {
        let (mut s, town, mut out) = (Sums::new(4), Town::default(), Out::default());
        s.ask(Ask::Send(String::new()), &town, &mut out);
        for _ in 0..10 {
            assert!(s.answer >= 0 && s.answer < 10_000);
            let a = s.answer.to_string();
            s.ask(Ask::Send(a), &town, &mut out);
        }
        assert!(!s.running() && s.good == 10 && s.best > 0);
    }
}
