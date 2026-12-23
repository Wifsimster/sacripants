//! Les services de l'île : l'annuaire, l'horoscope, le temps qu'il fait, et quelqu'un qui en sait trop.

use super::games::{Hanged, Quest, Sums};
use super::{Ask, Canvas, Go, Page, Service};
use crate::{Dice, Out, Sound, Town, folded, seed_of};

/// De quoi écrire aux autres sans clavier.
const PHRASES: [&str; 10] = [
    "Coucou !",
    "Où êtes-vous ?",
    "Rendez-vous sur la place !",
    "Qui vient à la pêche ?",
    "Tous à la montagne !",
    "J'ai trouvé quelque chose…",
    "Au secours, on me court après !",
    "C'est pas moi.",
    "Bien joué !",
    "Je vous tiens.",
];

/// Les codes que l'on peut composer, et ce qu'en dit le sommaire.
pub const CODES: [(&str, &str); 10] = [
    ("3615 ILE", "le sommaire de l'île"),
    ("3611 ANNUAIRE", "qui habite où, au juste"),
    ("3615 HOROSCOPE", "Mme Zorra voit tout"),
    ("3615 METEO", "ciel, mer, et le reste"),
    ("3615 ANNONCES", "à vendre, à rendre"),
    ("3615 INDIC", "bêtises et secrets"),
    ("3615 PENDU", "des mots et du linge"),
    ("3615 AVENTURE", "le trésor du vieux phare"),
    ("3615 CALCUL", "dix opérations, vite"),
    ("3615 AMIS", "écrire aux autres"),
];

pub fn find(code: &str, town: &Town) -> Box<dyn Service> {
    let seed = seed_of(code) ^ (town.hour * 4_000.0) as u32;
    match code {
        "3615 ILE" => Box::new(Home),
        "3611 ANNUAIRE" => Box::new(Directory { ask: String::new(), from: 0 }),
        "3615 HOROSCOPE" => Box::new(Stars { sign: None, day: seed }),
        "3615 METEO" => Box::new(Sky { page: 0 }),
        "3615 ANNONCES" => Box::new(Ads { page: 0 }),
        "3615 INDIC" => Box::new(Tips { page: 0, kind: 0 }),
        "3615 PENDU" => Box::new(Hanged::new(seed)),
        "3615 AVENTURE" => Box::new(Quest::new()),
        "3615 CALCUL" => Box::new(Sums::new(seed)),
        "3615 AMIS" => Box::new(Friends { calm: 0.0, word: "", seen: town.mail.len() }),
        _ if let Some(k) = whisper(code, town) => Box::new(Heard(k)),
        _ => Box::new(Nobody(code.to_string())),
    }
}

/// Ce code répond-il à un murmure ?
pub(super) fn whisper(code: &str, town: &Town) -> Option<usize> {
    let word = code.strip_prefix("3615 ")?;
    town.whispers.iter().position(|w| w.word == word)
}

/// Avance d'un cran, et revient au début.
fn turn(page: &mut usize, by: i32, n: usize) {
    *page = (*page as i32 + by).rem_euclid(n.max(1) as i32) as usize;
}

// ------------------------------------------------------------- le sommaire

struct Home;

impl Service for Home {
    fn page(&mut self, p: &mut Page, town: &Town) {
        p.picture(0, 1, &island(town.hour, false));
        p.big(11, 2, 7, 0, "3615 ILE");
        for (k, (code, about)) in CODES.iter().enumerate().skip(1) {
            let y = 10 + k as i32;
            p.on(1, y, 0, 6, &format!(" {k} "));
            p.text(5, y, 7, code.split(' ').nth(1).unwrap_or(code));
            p.text(15, y, 4, &short(about, 24));
        }
        p.text(1, 22, 6, "Numéro ou code :");
        p.code_field(18, 22, 16);
        p.foot("Envoi : y aller   Sommaire : raccrocher");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        match ask {
            Ask::Send(t) => match t.parse::<usize>().ok().and_then(|k| CODES.get(k)) {
                Some((code, _)) => Go::Code(code),
                None if t.len() >= 4 => Go::Dial(t),
                None => Go::Show,
            },
            Ask::Back => Go::Quit,
            _ => Go::Show,
        }
    }
}

/// Coupe un texte trop long, avec élégance.
fn short(text: &str, n: usize) -> String {
    if text.chars().count() <= n {
        return text.into();
    }
    let mut s: String = text.chars().take(n - 1).collect();
    s.push('…');
    s
}

/// L'île en mosaïque : le phare, le clocher, la mer, et l'heure qu'il est.
fn island(hour: f32, rain: bool) -> Canvas {
    let mut c = Canvas::new(80, 27);
    let night = !(6.5..20.0).contains(&hour);
    c.clear(if night { 0 } else { 1 });
    if night {
        c.disc(68.0, 6.0, 4.0, 7);
        c.disc(70.0, 5.0, 3.5, 0);
        for (x, y) in [(8, 3), (20, 10), (58, 12), (50, 2), (74, 14), (30, 1)] {
            c.set(x, y, 5);
        }
    } else {
        c.disc(68.0, 7.0, 4.5, 7);
    }
    c.rect(0, 21, 80, 6, 2);
    for (x, y, w) in [(3, 23, 7), (20, 25, 9), (40, 23, 6), (58, 25, 8), (70, 22, 6)] {
        c.rect(x, y, w, 1, 4);
    }
    c.oval(34.0, 21.0, 30.0, 6.0, 4);
    c.oval(24.0, 20.0, 12.0, 8.0, 5);
    c.rect(0, 21, 80, 1, 2);
    c.slab((8.0, 57.0, 60.0), (20.0, 56.0, 61.0), 7);
    c.rect(56, 11, 5, 2, 3);
    c.rect(56, 16, 5, 2, 3);
    c.rect(57, 6, 3, 2, 7);
    c.rect(44, 12, 4, 8, 6);
    c.slab((7.0, 45.5, 46.5), (12.0, 43.0, 49.0), 3);
    for x in [34, 50] {
        c.rect(x, 16, 6, 4, 7);
        c.slab((13.0, x as f32 + 2.5, x as f32 + 3.5), (16.0, x as f32 - 1.0, x as f32 + 7.0), 3);
    }
    if rain {
        for k in 0..16 {
            c.line(k * 5 + 2, (k * 7) % 14, k * 5, (k * 7) % 14 + 4, 6);
        }
    }
    c
}

// ------------------------------------------------------------- l'annuaire

/// Un abonné : son nom, son adresse, son numéro, et ce que l'opératrice en dit.
const PEOPLE: [(&str, &str, &str, &str); 20] = [
    ("ANSELME (le père)", "Au pied de la cloche", "12 00 12", "Ne pas appeler à midi : il sonne."),
    ("BARNABÉ, forgeron", "La forge", "BONG BONG", "Laissez sonner. Il n'entend rien."),
    ("BASILE, crieur", "Le panneau d'affichage", "inutile", "Ouvrez la fenêtre, vous l'entendrez."),
    ("BONCOURAGE Honoré", "La mairie", "00 00 01", "Maire. Son chapeau a sa propre ligne."),
    ("CÉLESTINE", "La bibliothèque", "chut", "Répond en chuchotant. Rappelle aussi."),
    ("CLOCHE (la)", "Le clocher", "12 fois", "Ne décroche jamais. Raccroche fort."),
    ("ERMITE (le vieil)", "Une grotte, à gauche", "néant", "N'a pas le téléphone. N'en veut pas."),
    ("FIRMIN, pêcheur", "Le ponton, couché", "22 22 22", "Rappeler après la sieste. Laquelle ?"),
    ("GASTON", "Partout à la fois", "17", "Garde champêtre. Il sait qui appelle."),
    ("GLOUTON (le vieux)", "Au large", "coulé", "Aime la pâtisserie. Ne pas insister."),
    ("GROSEILLE (Mamie)", "Près de la tarte", "44 18 00", "Il est 18 h ? La tarte refroidit."),
    ("LULU", "Le terrain de jeux", "36 17", "Dit que TOILE est un bon code. Chut !"),
    ("OIE (l')", "Où elle veut", "—", "Elle vous trouvera. Elle a tout noté."),
    ("ODILE, bergère", "L'enclos", "33 moutons", "Compte ses moutons. S'endort en route."),
    ("PIMS", "Le terrain de jeux", "36 18", "Le même que Lulu, en différent."),
    ("ROSALIE, maraîchère", "Le potager", "05 légumes", "Vend des tomates mûres. Très mûres."),
    ("SAGE du fort (le)", "Le vieux fort", "une énigme", "Répondez d'abord, il décroche après."),
    ("TIBOR", "Le phare", "42 42 42", "Gardien. Fait clignoter pour dire oui."),
    ("VACHE (la)", "Le pré", "Il n'y a", "rien à dire sur cette vache."),
    ("ZÉPHYRIN, chapelier", "Le marché", "57 cm", "Ne reçoit que têtes nues."),
];

struct Directory {
    ask: String,
    from: usize,
}

impl Directory {
    fn found(&self, town: &Town) -> Vec<(String, String, String, String)> {
        let near = town.friends.iter().chain([&town.name]).map(|n| {
            let me = *n == town.name;
            let say = if me { "Bonjour. C'est vous." } else { "En ligne. Et peut-être derrière vous." };
            (short(&n.to_uppercase(), 24), "Sur l'île, en ce moment".to_string(), "3615 AMIS".to_string(), say.to_string())
        });
        let all = near.chain(PEOPLE.iter().map(|p| (p.0.into(), p.1.into(), p.2.into(), p.3.into())));
        all.filter(|p| folded(&p.0).contains(&self.ask)).collect()
    }
}

impl Service for Directory {
    fn page(&mut self, p: &mut Page, town: &Town) {
        p.head("ANNUAIRE", "Trois minutes gratuites, dit-on.");
        let all = self.found(town);
        if all.is_empty() {
            p.mid(10, 7, "Aucun abonné à ce nom.");
            p.mid(12, 4, "Il s'est peut-être caché.");
        }
        self.from = if self.from < all.len() { self.from } else { 0 };
        for (k, (name, place, number, say)) in all.iter().skip(self.from).take(4).enumerate() {
            let y = 5 + k as i32 * 4;
            p.text(1, y, 7, name);
            p.text(39 - number.chars().count() as i32, y, 6, number);
            p.text(3, y + 1, 5, place);
            p.text(3, y + 2, 3, say);
        }
        p.rule(21, 3);
        let more = all.len() > 4;
        p.text(1, 22, 6, "Nom :");
        p.text_field(7, 22, 20);
        p.text(29, 22, 4, &format!("{:>2} abonnés", all.len()));
        p.foot(if more { "Suite : les autres   Envoi : chercher" } else { "Envoi : chercher   Sommaire : 3615 ILE" });
    }
    fn ask(&mut self, ask: Ask, town: &Town, _out: &mut Out) -> Go {
        match ask {
            Ask::Send(t) => (self.ask, self.from) = (folded(&t), 0),
            Ask::Next => self.from = if self.from + 4 < self.found(town).len() { self.from + 4 } else { 0 },
            Ask::Back if self.from == 0 && self.ask.is_empty() => return Go::Home,
            Ask::Back => (self.ask, self.from) = (String::new(), self.from.saturating_sub(4)),
            Ask::Again => {}
        }
        Go::Show
    }
}

// ------------------------------------------------------------- l'horoscope

const SIGNS: [&str; 12] =
    ["Mouton", "Poule", "Oie", "Tarte", "Poteau", "Phare", "Hérisson", "Nénuphar", "Baguette", "Bouton", "Moustache", "Enclume"];
const WORK: [&str; 8] = [
    "Une affaire de chapeau vous rapportera gros. Ne le gardez pas sur la tête.",
    "On vous confiera un secret. Il sera faux, mais bien raconté.",
    "Vos efforts seront remarqués. Par Gaston. Courez.",
    "Évitez les discours de midi : ils durent.",
    "Un collègue vous doit un service, ou un mouton.",
    "Bonne journée pour grimper. Mauvaise pour redescendre.",
    "Signez tout, surtout d'un autre nom.",
    "Votre supérieur est un hérisson. Approchez avec tact.",
];
const LOVE: [&str; 8] = [
    "Quelqu'un vous regarde. C'est l'oie.",
    "Un regard, une tarte partagée, puis la fuite.",
    "Offrez une fleur. Pas celle du maire.",
    "Vénus passe derrière le phare : elle ne voit rien.",
    "On pense à vous très fort. Avec un marteau.",
    "Dites « bêê » avec sincérité : ça marche.",
    "Le grand amour habite au nord. Il fait froid.",
    "Votre moitié mange l'autre moitié.",
];
const HEALTH: [&str; 8] = [
    "Buvez de l'eau. Pas celle de la fontaine, elle est moussue.",
    "Bobo au genou droit, vers seize heures.",
    "Vous êtes en pleine forme. Laquelle, on ne sait pas.",
    "Évitez les chutes de plus d'un clocher.",
    "Dormez comme Firmin : partout.",
    "Un éternuement vous trahira dans un buisson.",
    "Mangez cinq tartes et légumes par jour.",
    "Vos chaussettes ne sont pas une paire. Mars l'a vu.",
];

struct Stars {
    sign: Option<usize>,
    day: u32,
}

impl Service for Stars {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        p.head("Mme ZORRA", "Voyante. Diplômée de la fête foraine.");
        let Some(k) = self.sign else {
            for (k, s) in SIGNS.iter().enumerate() {
                let (x, y) = (3 + k as i32 / 6 * 18, 7 + k as i32 % 6 * 2);
                p.on(x, y, 0, 6, &format!("{:>2} ", k + 1));
                p.text(x + 4, y, 7, s);
            }
            p.text(1, 20, 4, "Vous ne savez pas ? Prenez Poteau.");
            p.text(1, 22, 6, "Votre signe, puis Envoi :");
            p.digit_field(27, 22, 2);
            p.foot("Envoi : savoir     Sommaire : 3615 ILE");
            return;
        };
        let mut d = Dice::new(self.day / 700 + k as u32 * 977);
        p.big(2, 5, 7, 0, &SIGNS[k].to_uppercase());
        let mut y = 8;
        for (title, list) in [("TRAVAIL", WORK), ("AMOUR", LOVE), ("SANTÉ", HEALTH)] {
            p.on(1, y, 0, 5, &format!(" {title} "));
            y = p.para(3, y + 1, 36, 6, d.pick(&list)) + 1;
        }
        p.text(1, 21, 4, "Chance du jour :");
        for k in 0..5 {
            p.text(18 + k * 2, 21, if k <= d.index(5) as i32 { 7 } else { 2 }, "★");
        }
        p.text(30, 21, 4, &format!("N° {:>2}", 1 + d.index(49)));
        p.foot("Suite : signe suivant  Retour : liste");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, out: &mut Out) -> Go {
        match ask {
            Ask::Send(t) => {
                self.sign = t.parse::<usize>().ok().filter(|k| (1..=12).contains(k)).map(|k| k - 1);
                if self.sign.is_some() {
                    out.bip(Sound::Good);
                }
            }
            Ask::Next => self.sign = Some(self.sign.map_or(0, |k| (k + 1) % 12)),
            Ask::Back if self.sign.is_none() => return Go::Home,
            Ask::Back => self.sign = None,
            Ask::Again => {}
        }
        Go::Show
    }
}

// ------------------------------------------------------------- la météo

struct Sky {
    page: usize,
}

impl Service for Sky {
    fn page(&mut self, p: &mut Page, town: &Town) {
        let mut d = Dice::new((town.hour / 3.0) as u32 + 5 + self.page as u32 * 31);
        p.head("MÉTÉO", "Relevé à la fenêtre par nos services.");
        if self.page == 1 {
            p.text(1, 5, 7, "LA MER");
            let y = p.para(1, 6, 38, 5, "Humide sur toute sa surface. Firmin annonce une houle « comme ci, comme ça ».");
            p.text(1, y + 1, 7, "LES MARÉES");
            for k in 0..4 {
                let h = (town.hour as i32 + 1 + k * 6) % 24;
                p.text(3, y + 2 + k, 5, if k % 2 == 0 { "haute" } else { "basse" });
                p.text(12, y + 2 + k, 7, &format!("{h:02} h {:02}", d.index(60)));
                p.text(22, y + 2 + k, 3, d.pick(&["mouillée", "un peu tôt", "sans prévenir", "très bleue", "si elle veut"]));
            }
            p.text(1, y + 7, 7, "LE PROVERBE");
            let say = *d.pick(&[
                "Oie sur le toit, ne reste pas là.",
                "Mouton qui saute, lampions qui flottent.",
                "Au col il neige : prends une luge, pas un siège.",
                "Ciel de tarte à midi, ciel de miettes à seize heures.",
            ]);
            p.para(3, y + 8, 36, 5, say);
            p.foot("Suite : le ciel    Sommaire : 3615 ILE");
            return;
        }
        let wet = town.sky.is_some();
        p.picture(0, 4, &island(town.hour, wet));
        p.on(1, 5, 0, 7, &format!(" {:02} h {:02} ", town.hour as i32 % 24, (town.hour.fract() * 60.0) as i32));
        let now = town.sky.as_deref().unwrap_or("Beau temps. Rien ne tombe, sauf parfois une citrouille.");
        let y = p.para(1, 14, 38, 7, now);
        let y = y.max(17);
        for (k, place) in ["Village", "Phare", "Col", "Vieux fort"].iter().enumerate() {
            let (x, y) = (1 + k as i32 % 2 * 20, y + k as i32 / 2 * 2);
            let t = if *place == "Col" { -(d.index(6) as i32) } else { 14 + d.index(12) as i32 };
            p.text(x, y, 5, place);
            p.text(x + 11, y, 7, &format!("{t:>3}°"));
            p.text(
                x,
                y + 1,
                3,
                if *place == "Col" {
                    "neige, même en été"
                } else {
                    d.pick(&["soleil", "brise légère", "nuage unique", "moutons au ciel"])
                },
            );
        }
        p.foot("Suite : la mer     Sommaire : 3615 ILE");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        match ask {
            Ask::Back if self.page == 0 => return Go::Home,
            Ask::Again => {}
            _ => self.page = 1 - self.page,
        }
        Go::Show
    }
}

// ------------------------------------------------------------- les annonces

/// Une rubrique, puis ses annonces : l'objet, le détail, et qui appeler.
const ADS: [(&str, [(&str, &str, &str); 4]); 4] = [
    (
        "À VENDRE",
        [
            ("ENCLUME, peu servie", "Très bon état. À venir chercher. Bon courage.", "La forge"),
            ("MOUSTACHE postiche", "A déjà orné une statue. Colle fournie.", "Boîte 12"),
            ("CHAPEAU haut-de-forme", "Trouvé au bout d'une ligne. Séché.", "Le ponton"),
            ("CANON, révisé", "Tire un peu à gauche. Cause voisinage.", "Le fort"),
        ],
    ),
    (
        "ÉCHANGES",
        [
            ("OIE contre N'IMPORTE QUOI", "Urgent. Vraiment n'importe quoi.", "Rosalie"),
            ("MODEM 1997, bruyant", "Ne marche qu'avec le 3617 TOILE. Contre billes.", "Lulu"),
            ("41 BOUTONS DORÉS", "Cherche le quarante-deuxième.", "Zéphyrin"),
            ("SIESTE de midi", "Contre sieste de seize heures.", "Firmin"),
        ],
    ),
    (
        "PERDU, TROUVÉ",
        [
            ("PERDU : CULOTTE à pois", "Partie avec le vent. Forte valeur sentimentale.", "Mamie G."),
            ("TROUVÉ : UN DISCOURS", "Quarante points. À qui le rendre ? Personne.", "Basile"),
            ("PERDU : LE FIL", "De ma pensée. Il était là il y a un…", "Le sage"),
            ("TROUVÉ : UNE BOTTE", "Au bout d'un hameçon. L'autre aussi.", "Firmin"),
        ],
    ),
    (
        "RENCONTRES",
        [
            ("LANTERNE cherche PAPILLON", "Soirées calmes, belle vue sur la mer.", "Le phare"),
            ("ÉPOUVANTAIL, bien mis", "Cherche corbeau pour discuter. Suis patient.", "Le potager"),
            ("GARDE, 45 ans, œil vif", "Cherche individus de petite taille, en fuite.", "Gaston"),
            ("ÉPÉE cherche BRAS", "Dans mon rocher depuis 1 000 ans. Sérieux.", "Le rocher"),
        ],
    ),
];

struct Ads {
    page: usize,
}

impl Service for Ads {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        let (title, list) = ADS[self.page];
        p.head("ANNONCES", "Gratuit à lire, cher à croire.");
        p.on(1, 5, 0, 6, &format!(" {title} "));
        p.text(33, 5, 4, &format!("{} / {}", self.page + 1, ADS.len()));
        for (k, (what, more, who)) in list.iter().enumerate() {
            let y = 7 + k as i32 * 4;
            p.text(1, y, 7, &format!("■ {what}"));
            let y = p.para(3, y + 1, 36, 5, more);
            p.text(3, y, 3, &format!("Voir : {who}"));
        }
        p.foot("Suite : page suivante    Retour : avant");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        match ask {
            Ask::Send(_) | Ask::Next => turn(&mut self.page, 1, ADS.len()),
            Ask::Back if self.page == 0 => return Go::Home,
            Ask::Back => turn(&mut self.page, -1, ADS.len()),
            Ask::Again => {}
        }
        Go::Show
    }
}

// ------------------------------------------------------------- l'indicateur

struct Tips {
    page: usize,
    /// Les bêtises, ou les clins d'œil.
    kind: usize,
}

impl Service for Tips {
    fn page(&mut self, p: &mut Page, town: &Town) {
        p.head("L'INDIC", "Je n'ai rien dit. Vous n'avez rien lu.");
        let [a, of_a, b, of_b] = town.done;
        p.text(1, 5, 5, &format!("Bêtises faites : {a} sur {of_a}"));
        p.text(1, 6, 5, &format!("Clins d'œil vus : {b} sur {of_b}"));
        p.rule(7, 3);
        let mut y = 8;
        if self.kind == 0 {
            let n = town.pranks.len().div_ceil(3).max(1);
            self.page %= n;
            for (title, hint, points) in town.pranks.iter().skip(self.page * 3).take(3) {
                p.text(1, y, 7, &short(title, 32));
                p.text(35, y, 6, &format!("{points:>4}"));
                y = p.para(3, y + 1, 36, 4, &short(hint, 106)) + 1;
            }
            if town.pranks.is_empty() {
                p.para(3, 11, 34, 6, "Vous avez tout fait. Je démissionne. Bravo, et ne le répétez pas.");
            }
        } else {
            let n = town.winks.len().div_ceil(3).max(1);
            self.page %= n;
            for (kind, place) in town.winks.iter().skip(self.page * 3).take(3) {
                p.on(1, y, 0, 5, &format!(" {} ", short(kind, 30)));
                y = p.para(3, y + 1, 36, 6, &short(place, 106)) + 1;
            }
            if town.winks.is_empty() {
                p.para(3, 11, 34, 6, "Tous trouvés. Vous avez de bons yeux, et peu d'occupations.");
            }
        }
        p.text(1, 22, 6, "1 = bêtises  2 = clins d'œil :");
        p.digit_field(32, 22, 1);
        p.foot("Suite : d'autres    Sommaire : 3615 ILE");
    }
    fn ask(&mut self, ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        match ask {
            Ask::Send(t) if t == "1" || t == "2" => (self.kind, self.page) = ((t == "2") as usize, 0),
            Ask::Send(_) | Ask::Next => self.page += 1,
            Ask::Back if self.page == 0 => return Go::Home,
            Ask::Back => self.page -= 1,
            Ask::Again => {}
        }
        Go::Show
    }
}

// ------------------------------------------------------------- la messagerie

/// La longueur d'un message, une ligne et demie.
pub const MAIL: usize = 60;

struct Friends {
    /// Le temps avant de pouvoir écrire de nouveau.
    calm: f32,
    word: &'static str,
    seen: usize,
}

impl Service for Friends {
    fn page(&mut self, p: &mut Page, town: &Town) {
        p.head("AMIS", "La messagerie. Entre nous, poliment.");
        let here =
            if town.friends.is_empty() { "Personne d'autre sur l'île.".into() } else { format!("En ligne : {}", town.friends.join(", ")) };
        p.text(1, 5, 5, &short(&here, 38));
        p.rule(6, 3);
        // Les derniers messages, du bas vers le haut, tant qu'il y a de la place.
        let mut y = 19;
        for (who, text) in town.mail.iter().rev() {
            let lines = super::wrap(text, 34);
            y -= lines.len() as i32 + 1;
            if y < 7 {
                break;
            }
            p.text(1, y, 7, &short(who, 30));
            for (k, l) in lines.iter().enumerate() {
                p.text(4, y + 1 + k as i32, 5, &short(l, 34));
            }
        }
        if town.mail.is_empty() {
            p.mid(11, 4, "Rien pour l'instant.");
            p.mid(12, 4, "Commencez : quelqu'un finira par lire.");
        }
        p.rule(19, 3);
        if !self.word.is_empty() {
            p.blink(1, 20, 6, self.word);
        }
        p.text(1, 21, 6, "Votre message :");
        p.text_field(1, 22, 38);
        p.foot("Envoi : poster      Sommaire : 3615 ILE");
    }
    fn phrases(&self) -> Vec<&'static str> {
        PHRASES.to_vec()
    }
    fn ask(&mut self, ask: Ask, _town: &Town, out: &mut Out) -> Go {
        match ask {
            Ask::Send(t) if t.is_empty() => {}
            Ask::Send(_) if self.calm > 0.0 => self.word = "Doucement : un message à la fois.",
            Ask::Send(t) => {
                out.mails.push(t.chars().take(MAIL).collect());
                out.bip(Sound::Mail);
                (self.calm, self.word) = (1.0, "Posté.");
            }
            Ask::Back => return Go::Home,
            _ => {}
        }
        Go::Show
    }
    fn tick(&mut self, dt: f32, town: &Town) -> bool {
        self.calm -= dt;
        std::mem::replace(&mut self.seen, town.mail.len()) != town.mail.len()
    }
}

// ------------------------------------------------------------- et sinon

struct Nobody(String);

/// Un murmure déchiffré : la réponse, et les signes de l'anneau, en mosaïque.
struct Heard(usize);

impl Service for Heard {
    fn page(&mut self, p: &mut Page, town: &Town) {
        let Some(w) = town.whispers.get(self.0) else { return };
        p.head(&w.word, "Ce service n'existe pas. Bonsoir.");
        p.para(2, 5, 36, 6, &w.answer);
        // Trois tiennent côte à côte ; le carnet, lui, les garde tous.
        let step = 40 / w.signs.len().clamp(1, 3) as i32;
        for (n, (name, lines)) in w.signs.iter().take(3).enumerate() {
            let x = step * n as i32 + (step - 12) / 2;
            let mut c = Canvas::new(24, 24);
            c.clear(1);
            let at = |q: (f32, f32)| ((11.5 + q.0 * 9.5).round() as i32, (11.5 - q.1 * 9.5).round() as i32);
            for l in lines {
                for pair in l.windows(2) {
                    let (a, b) = (at(pair[0]), at(pair[1]));
                    c.line(a.0, a.1, b.0, b.1, 7);
                }
            }
            p.picture(x, 13, &c);
            let name = short(name, 12);
            p.text(x + (12 - name.chars().count() as i32) / 2, 21, 7, &name);
        }
        p.text(2, 23, 3, "Notez. Puis oubliez ce numéro.");
        p.foot("Sommaire : 3615 ILE");
    }
    fn ask(&mut self, _ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        Go::Home
    }
}

impl Service for Nobody {
    fn page(&mut self, p: &mut Page, _town: &Town) {
        p.band(4, 5, 1);
        p.big(2, 5, 7, 1, "PAS D'ABONNÉ");
        p.on(2, 7, 5, 1, "au numéro que vous avez demandé");
        p.text(2, 11, 6, &short(&self.0, 34));
        let mut d = Dice::new(seed_of(&self.0));
        let say = *d.pick(&[
            "Ce code n'existe pas. Il a peut-être existé. Il existera peut-être. Rappelez hier.",
            "Quelqu'un a décroché, a respiré très fort, puis a raccroché. C'était sans doute l'oie.",
            "Ce service est fermé pour cause de sieste. Il l'était déjà hier.",
        ]);
        p.para(2, 13, 36, 5, say);
        p.text(2, 20, 4, "Essayez le 3615 ILE : tout y est.");
        p.text(2, 21, 3, "Ou presque.");
        p.foot("Envoi : 3615 ILE    Sommaire : 3615 ILE");
    }
    fn ask(&mut self, _ask: Ask, _town: &Town, _out: &mut Out) -> Go {
        Go::Home
    }
}

/// Tout ce que les services racontent, bout à bout : pour les essais.
#[cfg(test)]
pub fn everything() -> String {
    let ads: Vec<String> = ADS.iter().flat_map(|a| a.1.iter().map(|b| b.1.to_string())).collect();
    ads.join(" ") + super::games::TREASURE
}
