//! Les pages de la toile, telles qu'on les écrivait en 1997 : seul, tard, et en y croyant.

use super::gifs::Gif;
use super::{Back, Doc, Field, Item, What, mines};
use crate::canvas::ink;
use crate::{Feat, Town, folded};

/// Tout ce qui existe : le nom court, l'adresse, le titre, et les mots qui y mènent.
pub const ALL: [(&str, &str, &str, &str); 15] = [
    ("accueil", "http://www.youpla.ile/", "Youpla ! L'annuaire de la toile", "ANNUAIRE YOUPLA ACCUEIL TOILE WEB"),
    ("lulu", "http://perso.ile/~lulu/index.htm", "La page perso de Lulu", "LULU PERSO PAULETTE MUSIQUE ETOILE"),
    ("livre", "http://perso.ile/~lulu/livre.cgi", "Le livre d'or de Lulu", "LIVRE OR SIGNER MESSAGE LULU"),
    ("travaux", "http://perso.ile/~lulu/projets.htm", "Page en travaux", "TRAVAUX PROJET CHANTIER BIENTOT"),
    ("poules", "http://www.cot-cot.ile/", "Fan-club officiel de la poule", "POULE OEUF PLUME COQ CLUB PAULETTE OISEAU"),
    ("anneau", "http://anneau.ile/poules/", "L'anneau des sites de poules", "ANNEAU POULE SITE LIEN RING"),
    ("faq", "http://www.faq.ile/internet.txt", "Foire aux questions", "FAQ QUESTION AIDE INTERNET SOURIS EMAIL AROBASE MODEM"),
    ("mines", "http://jeux.ile/demineur.html", "Le démineur aux œufs", "JEU DEMINEUR MINE OEUF JOUER"),
    ("mairie", "http://www.mairie.ile/", "Site officiel de la mairie", "MAIRIE MAIRE BONCOURAGE DISCOURS OFFICIEL VILLAGE"),
    ("webcam", "http://www.mairie.ile/statue.jpg", "La statue, en direct", "STATUE WEBCAM CAMERA DIRECT PLACE FONDATEUR"),
    ("cube", "http://perso.ile/~celestine/cube.html", "Résoudre le cube", "CUBE RUBIK CASSE-TETE SOLUTION FACE COULEUR"),
    ("boutique", "http://www.firmin-poisson.ile/", "Firmin Poisson en ligne", "POISSON FIRMIN BOUTIQUE ACHETER COMMANDE PECHE"),
    ("forum", "news:ile.loisirs.poules", "Forum : ile.loisirs.poules", "FORUM DISCUSSION POULE OEUF NEWS DEBAT"),
    ("chercher", "http://www.youpla.ile/cherche.cgi", "Youpla ! Résultats", ""),
    ("404", "http://www.youpla.ile/perdu.htm", "Introuvable", "ERREUR 404 PERDU"),
];

/// Les membres de l'anneau, dans l'ordre où l'on tourne.
const RING: [&str; 5] = ["poules", "lulu", "forum", "webcam", "mines"];

const FIRE: &[u8] = &[ink::LEMON, ink::GOLD, ink::ORANGE, ink::RED];
const SEA: &[u8] = &[ink::ICE, ink::SKY, ink::BLUE];
const CANDY: &[u8] = &[ink::WHITE, ink::PINK, ink::PURPLE];
const GRASS: &[u8] = &[ink::LIME, ink::GREEN, ink::PINE];

pub fn address(at: &str) -> String {
    let say = match at {
        "mute" => "javascript:couper_la_musique()",
        "back" => "javascript:history.back()",
        "bye" => "javascript:raccrocher()",
        "redo" => "javascript:nouvelle_grille()",
        "send" => "javascript:envoyer()",
        "ring" => "http://anneau.ile/suivant.cgi?poules",
        _ => ALL.iter().find(|p| p.0 == at).map_or("http://www.youpla.ile/perdu.htm", |p| p.1),
    };
    say.into()
}

/// Le site suivant de l'anneau.
pub fn ring(at: &str, clock: f32) -> &'static str {
    let k = RING.iter().position(|r| *r == at).unwrap_or(clock as usize);
    RING[(k + 1) % RING.len()]
}

pub fn find(at: &str, town: &Town, query: &str) -> Doc {
    match at {
        "accueil" => home(town),
        "lulu" => lulu(town),
        "livre" => guests(town),
        "travaux" => works(),
        "poules" => hens(town),
        "anneau" => webring(),
        "faq" => faq(),
        "mines" => sweeper(town),
        "mairie" => hall(town),
        "webcam" => camera(),
        "cube" => solving(),
        "boutique" => shop(),
        "forum" => forum(),
        "chercher" => results(query),
        _ => lost(),
    }
}

impl Doc {
    /// Deux colonnes, chacune à sa hauteur.
    fn halves(&mut self, left: impl FnOnce(&mut Self), right: impl FnOnce(&mut Self)) {
        let (x, w, y) = (self.x, self.w, self.y);
        self.w = w / 2 - 8;
        left(self);
        let low = self.y;
        (self.x, self.y) = (x + w / 2 + 8, y);
        right(self);
        (self.x, self.w, self.y) = (x, w, self.y.max(low));
    }
    /// Un encadré autour de ce que l'on y met.
    fn boxed(&mut self, fill: u8, edge: u8, inside: impl FnOnce(&mut Self)) {
        let (k, y) = (self.items.len(), self.y);
        self.items.push(Item { x: self.x, y, w: self.w, h: 0, what: What::Box { ink: fill, edge } });
        self.x += 10;
        self.w -= 20;
        self.y += 9;
        inside(self);
        self.x -= 10;
        self.w += 20;
        self.y += 3;
        self.items[k].h = self.y - y;
        self.y += 8;
    }
    fn field(&mut self, x: i32, w: i32, what: Field) {
        self.items.push(Item { x, y: self.y, w, h: 17, what: What::Field(what) });
    }
    /// Le pied de page réglementaire.
    fn tail(&mut self, badges: &[u8]) {
        self.rule(0);
        self.gifs(&badges.iter().map(|k| Gif::Badge(*k)).collect::<Vec<_>>());
        self.mid("[accueil|Retour à l'annuaire] - [back|Page précédente] - [bye|Raccrocher avant la facture]");
    }
}

fn search_box(d: &mut Doc) {
    d.field(98, 220, Field::Search);
    let (x, w) = (d.x, d.w);
    d.gap(5);
    (d.x, d.w) = (326, 120);
    d.flow("[send|Chercher !]", false);
    (d.x, d.w) = (x, w);
    d.gap(6);
}

fn home(town: &Town) -> Doc {
    let mut d = Doc::new("Youpla !", Back::Plain(ink::WHITE), ink::BLACK);
    d.title("YOUPLA !", true, FIRE);
    d.mid("*L'annuaire de toute la toile.* Les 13 sites, classés à la main par ordre d'arrivée.");
    d.gap(3);
    search_box(&mut d);
    d.rule(1);
    d.halves(
        |d| {
            d.p("*Animaux et volailles*");
            d.li("[poules|Le fan-club de la poule] (officiel)");
            d.li("[forum|ile.loisirs.poules], on s'y dispute");
            d.li("[anneau|L'anneau des sites de poules]");
            d.gap(4);
            d.p("*Gens*");
            d.li("[lulu|La page perso de Lulu], avec musique");
            d.li("[livre|Son livre d'or], à signer");
            d.li("[mairie|La mairie], sans musique");
        },
        |d| {
            d.p("*Jeux et casse-tête*");
            d.li("[mines|Le démineur aux œufs pourris]");
            d.li("[cube|Résoudre le cube], enfin expliqué");
            d.gap(4);
            d.p("*Sciences et commerce*");
            d.li("[webcam|La statue en direct], jour et nuit");
            d.li("[boutique|Firmin Poisson], on commande de chez soi");
            d.gap(4);
            d.p("*Aide*");
            d.li("[faq|Internet expliqué à ma belle-sœur]");
        },
    );
    d.gap(4);
    d.gifs(&[Gif::New]);
    d.mid("Le site de Lulu a une [travaux|nouvelle rubrique]. Elle est vide, mais elle est nouvelle.");
    d.rule(0);
    d.gifs(&[Gif::Globe]);
    d.counter("Vous êtes le visiteur n°", 40_311 + town.visits, "du siècle.");
    d.mid("Youpla ! est tenu par Célestine, à la bibliothèque, entre deux retours en retard.");
    d.gifs(&[Gif::Badge(0), Gif::Badge(2), Gif::Badge(4)]);
    d
}

fn lulu(town: &Town) -> Doc {
    let mut d = Doc::new("La page perso de Lulu", Back::Stars, ink::WHITE);
    d.song = true;
    d.gifs(&[Gif::Flame, Gif::Globe, Gif::Flame]);
    d.title("CHEZ LULU", true, CANDY);
    d.march("*** SALUT À TOI, SURFEUR DE L'ESPACE !!! *** Mets-toi à l'aise, le chargement est presque fini ***", ink::LEMON);
    d.counter("Tu es le visiteur n°", 1_204 + town.visits, "!!! (dont 1 100 fois moi)");
    d.rule(1);
    d.gifs(&[Gif::Lulu]);
    d.p("*Qui suis-je ?* Lulu, dix ans et demi, l'as du bricolage. J'ai fait cette page toute seule avec le bloc-notes et un livre de la bibliothèque (en retard).");
    d.p("*Mes passions :* ma poule Paulette, les fusées, les cabanes, ma poule Paulette, et le ciel. C'est pour ça, les étoiles.");
    d.p("*Mes projets :* ils ont [travaux|leur page à eux]. Tu peux aussi signer le [livre|LIVRE D'OR], sinon Paulette sera triste.");
    d.gifs(&[Gif::Dance]);
    d.mid("La musique s'appelle « Sonate en bip mineur ». On peut [mute|la couper], mais ce serait dommage.");
    d.rule(1);
    d.boxed(ink::NAVY, ink::SKY, |d| {
        d.mid("Ce site fait partie de [anneau|L'ANNEAU DES POULES]");
        d.mid("[back|Précédent] - [ring|Site suivant] - [poules|Au fan-club]");
    });
    d.blink("Dernière mise à jour : demain", ink::LIME);
    d.gifs(&[Gif::Mail]);
    d.mid("Écris-moi ! Mon adresse est dans la boîte aux lettres, celle en bois.");
    d.tail(&[1, 2, 6]);
    d
}

fn guests(town: &Town) -> Doc {
    let mut d = Doc::new("Le livre d'or de Lulu", Back::Stars, ink::WHITE);
    d.title("LE LIVRE D'OR", true, FIRE);
    d.mid("Laisse un mot gentil. Les mots pas gentils, c'est Paulette qui les lit.");
    d.gap(4);
    d.field(66, 270, Field::Guest);
    let (x, w) = (d.x, d.w);
    d.gap(5);
    (d.x, d.w) = (346, 100);
    d.flow("[send|Signer]", false);
    (d.x, d.w) = (x, w);
    d.gap(6);
    d.rule(1);
    // Le plus récent d'abord : les vraies signatures, puis celles d'avant.
    for text in town.guests.iter().rev().take(20) {
        let clean: String = text.chars().filter(|c| !"[]|*".contains(*c) && crate::font::known(*c)).collect();
        entry(&mut d, "Vous", "à l'instant, ou presque", &clean);
    }
    for (who, when, text) in [
        ("Mamie Groseille", "le 3 mars 1997", "Très joli mon petit. Mais où est-ce qu'on tourne la page ?"),
        ("Le maire", "le 21 février 1997", "La municipalité salue cette initiative dont elle a eu l'idée la première."),
        ("Firmin", "le 20 février 1997", "J'ai cherché « poisson » et je suis arrivé ici. Il n'y en a pas."),
        ("Lulu", "le 14 février 1997", "C'est moi, je teste. Ça marche !!!"),
        ("Lulu", "le 14 février 1997", "Ça marche ?"),
        ("Paulette", "le 14 février 1997", "gggggggfr  5   mlkk,,,, ;"),
    ] {
        entry(&mut d, who, when, text);
    }
    d.mid("[lulu|Retour chez Lulu]");
    d.tail(&[1, 7]);
    d
}

fn entry(d: &mut Doc, who: &str, when: &str, text: &str) {
    d.boxed(ink::NAVY, ink::PURPLE, |d| {
        d.flow(&format!("*{who}*, {when} :"), false);
        d.p(text);
    });
}

fn works() -> Doc {
    let mut d = Doc::new("Page en travaux", Back::Plain(ink::LEMON), ink::BLACK);
    d.rule(2);
    d.title("EN TRAVAUX", true, &[ink::ORANGE, ink::RED]);
    d.gifs(&[Gif::Panel, Gif::Digger, Gif::Panel]);
    d.mid("*Cette page est en construction depuis le 14 février 1997.*");
    d.mid("Revenez bientôt ! Ou plus tard. Plutôt plus tard.");
    d.gap(4);
    d.p("Ici, il y aura :");
    d.li("les plans de ma *fusée* (Gaston m'a pris le cahier) ;");
    d.li("les plans de la *seconde fusée* (il ne sait pas) ;");
    d.li("une photo de Paulette *de l'autre côté* ;");
    d.li("un moteur de recherche pour retrouver mes chaussettes ;");
    d.li("la suite.");
    d.gap(4);
    d.gifs(&[Gif::Digger, Gif::Digger, Gif::Digger]);
    d.mid("Avancement des travaux : 4 % (3 % hier)");
    d.rule(2);
    d.mid("[lulu|Retour chez Lulu], attention à la marche");
    d.tail(&[1, 3]);
    d
}

fn hens(town: &Town) -> Doc {
    let mut d = Doc::new("Fan-club officiel de la poule", Back::Hens, ink::DEEP);
    d.gifs(&[Gif::Hen, Gif::Hen, Gif::Hen]);
    d.title("LE FAN-CLUB DE LA POULE", false, &[ink::WHITE, ink::LEMON]);
    d.mid("*Elle ne vole presque pas, et alors ?*");
    d.boxed(ink::PAPER, ink::RED, |d| {
        d.p("*Les cinq preuves de sa supériorité*");
        d.li("Elle fait le petit déjeuner. Votre chat, non.");
        d.li("Elle regarde d'un œil à la fois : c'est deux fois plus d'attention.");
        d.li("Lancée du haut du moulin, elle plane. (Ne lancez pas la poule. Tenez-la, et sautez avec.)");
        d.li("Elle descend du dinosaure, et elle s'en souvient.");
        d.li("Elle traverse la route sans avoir à se justifier.");
    });
    d.gifs(&[Gif::Egg, Gif::Dance, Gif::Egg]);
    d.boxed(ink::WHITE, ink::PINK, |d| {
        d.p("*Le sondage du mois :* qui était là en premier ?");
        d.li("La poule : 412 voix");
        d.li("L'œuf : 412 voix");
        d.li("Le renard : 1 voix (enquête en cours)");
        d.p("Le débat continue sur le [forum|forum], dans le calme et la dignité.");
    });
    d.counter("Déjà", 8_640 + town.visits, "œufs de visités.");
    d.boxed(ink::LEMON, ink::ORANGE, |d| {
        d.mid("*Membre fondateur de [anneau|l'anneau des poules]*");
        d.mid("[ring|Site suivant] - [lulu|Site de la présidente]");
    });
    d.tail(&[4, 6, 1]);
    d
}

fn webring() -> Doc {
    let mut d = Doc::new("L'anneau des sites de poules", Back::Clouds, ink::DEEP);
    d.title("L'ANNEAU DES POULES", true, SEA);
    d.mid("Cinq sites qui se tiennent par l'aile. On clique, on clique, et on revient au début.");
    d.gap(4);
    for (k, (at, about)) in [
        ("poules", "Le siège. On y vote, on y danse."),
        ("lulu", "La présidente, sa poule, ses étoiles."),
        ("forum", "Les penseurs. Attention, ça picore."),
        ("webcam", "Une poule y passe parfois. Patience."),
        ("mines", "Des œufs, techniquement."),
    ]
    .iter()
    .enumerate()
    {
        let title = ALL.iter().find(|p| p.0 == *at).map_or("", |p| p.2);
        d.boxed(ink::WHITE, ink::SKY, |d| d.flow(&format!("{}.  [{at}|{title}] - {about}", k + 1), false));
    }
    d.gifs(&[Gif::Hen]);
    d.mid("[ring|Un site au hasard, mais toujours le même]");
    d.p("*Pour rejoindre l'anneau :* avoir un site, avoir une poule, et recopier ce bouton sans l'abîmer. Les canards peuvent déposer un dossier.");
    d.tail(&[6, 4]);
    d
}

fn faq() -> Doc {
    let mut d = Doc::new("Foire aux questions", Back::Plain(ink::PAPER), ink::BLACK);
    d.title("INTERNET, C'EST QUOI ?", false, SEA);
    d.mid("Les questions que l'on nous pose, et les réponses que nous avons trouvées.");
    d.rule(0);
    for (q, a) in [
        ("Où est Internet ?", "Dans la prise du téléphone, à gauche du buffet. Il ne faut pas le laisser dehors la nuit."),
        ("Pourquoi ça fait ce bruit ?", "Ce sont deux ordinateurs qui se disent bonjour. Ils sont du Sud."),
        ("Mamie veut téléphoner.", "Alors Internet est fini pour aujourd'hui."),
        ("Combien de temps pour une photo ?", "Trois minutes. Pour une photo en couleurs, prévoyez le goûter."),
        ("Comment se lit « @ » ?", "On dit « escargot ». Le facteur dit « a commercial », mais il est tout seul."),
        ("J'ai cliqué, rien ne se passe.", "Cliquez encore, plus fort, puis éteignez tout. C'est la méthode officielle."),
        ("Ma souris arrive au bord du tapis.", "Soulevez-la. Reposez-la. Voilà : vous êtes informaticien."),
        ("Est-ce que ça va durer ?", "Le Minitel existe depuis quinze ans et il marche très bien. Franchement, non."),
    ] {
        d.flow(&format!("*Q : {q}*"), false);
        d.p(&format!("R : {a}"));
    }
    d.rule(0);
    d.p("Une question qui n'est pas là ? Posez-la au [forum|forum des poules]. Elles ont un avis sur tout.");
    d.tail(&[3, 5]);
    d
}

fn sweeper(town: &Town) -> Doc {
    let mut d = Doc::new("Le démineur aux œufs", Back::Bricks, ink::WHITE);
    d.title("LE DÉMINEUR AUX ŒUFS", false, GRASS);
    let (x, w) = (d.x, d.w);
    let top = d.y;
    d.items.push(Item { x: 16, y: top, w: mines::W, h: mines::H, what: What::Mines });
    (d.x, d.w) = (16 + mines::W + 14, w - mines::W - 14);
    d.p("*Dix-huit œufs pourris* sont cachés dans la paille.");
    d.p("Un chiffre dit combien d'œufs touchent sa case.");
    d.p(town.hands(
        "*Clic :* fouiller. *Clic droit :* un drapeau. Au clavier : flèches, Espace, et B.",
        "*A :* fouiller. *X :* un drapeau. Le stick droit promène la flèche.",
    ));
    d.p("Un clic sur un chiffre servi ouvre ses voisines.");
    d.flow("[redo|Nouvelle grille]", false);
    d.gap(5);
    let best = town.bests.iter().filter(|b| b.feat == Feat::Mines).min_by_key(|b| b.points);
    match best {
        Some(b) => d.p(&format!("*Record :* {} en {}.", b.tag, Feat::Mines.show(b.points))),
        None => d.p("*Record :* à prendre."),
    }
    (d.x, d.w) = (x, w);
    d.y = d.y.max(top + mines::H + 8);
    d.mid("[ring|Anneau des poules : suivant] - [accueil|Retour à l'annuaire]");
    d.gifs(&[Gif::Badge(7), Gif::Badge(5)]);
    d
}

fn hall(town: &Town) -> Doc {
    let mut d = Doc::new("Site officiel de la mairie", Back::Plain(ink::ICE), ink::DEEP);
    d.title("MAIRIE DE L'ÎLE", true, &[ink::WHITE, ink::GOLD]);
    d.mid("*Site officiel et inauguré* (voir la photo du ruban, 3 minutes)");
    d.rule(1);
    d.halves(
        |d| {
            let (w, h) = Gif::Mayor.size();
            d.items.push(Item { x: d.x + 66, y: d.y, w, h, what: What::Gif(Gif::Mayor) });
            d.gap(h + 6);
            d.p("*Honoré Boncourage*, votre maire. Vous pouvez applaudir, le site a prévu un bouton pour cela. Il est en panne.");
        },
        |d| {
            d.p("*Le mot du maire*");
            d.p("Mes chers administrés, mes chers internautes, l'an 2000 commence ici. Enfin, là-bas, à droite, après la page 2.");
            d.p("*Services en ligne*");
            d.li("Demander un formulaire : passer au guichet.");
            d.li("Demander où est le guichet : [404|cliquer ici].");
            d.li("Voir [webcam|la statue en direct].");
        },
    );
    d.boxed(ink::PAPER, ink::BLUE, |d| {
        d.p("*Registre des bêtises*, tenu par Gaston, garde champêtre :");
        let [done, all, ..] = town.done;
        let word = if done > 1 { "constatées" } else { "constatée" };
        d.p(&format!("{done} sur {all} connues, {word} à ce jour. Les coupables courent, et plutôt vite."));
    });
    d.mid("Discours intégral du maire : 14 disquettes, à retirer au guichet.");
    d.tail(&[3, 2, 5]);
    d
}

fn camera() -> Doc {
    let mut d = Doc::new("La statue, en direct", Back::Plain(ink::NAVY), ink::ICE);
    d.link = ink::LEMON;
    d.title("LA STATUE, EN DIRECT", false, SEA);
    d.mid("Une image toutes les huit secondes. Elle bouge peu, mais si elle bouge, vous le saurez.");
    d.gifs(&[Gif::Webcam]);
    d.mid("*Déjà vu ici :* une poule, une autre poule, le pouce de Gaston, un enfant de dos (non identifié).");
    d.gap(4);
    d.p("*Fiche technique :* caméra de la gendarmerie, prêtée. Couleur : en option. Son : la statue ne dit rien d'intéressant.");
    d.mid("[mairie|Retour à la mairie] - [ring|Anneau des poules : suivant]");
    d.tail(&[2, 5]);
    d
}

/// Les formules sont vérifiées par les tests du cube : si on les suit, ça marche.
pub const RECIPES: [(&str, &str); 6] = [
    ("coin", "D' B' D B"),
    ("milieu", "H D H' D' H' A' H A"),
    ("croix", "A D H D' H' A'"),
    ("tour", "D H D' H D H H D'"),
    ("place", "H D H' G' H D' H' G"),
    ("tourne", "D' B' D B"),
];

fn recipe(name: &str) -> &'static str {
    RECIPES.iter().find(|r| r.0 == name).map_or("", |r| r.1)
}

fn solving() -> Doc {
    let mut d = Doc::new("Résoudre le cube", Back::Plain(ink::WHITE), ink::BLACK);
    d.gifs(&[Gif::Cube]);
    d.title("RÉSOUDRE LE CUBE", true, &[ink::GOLD, ink::ORANGE, ink::RED]);
    d.mid("La méthode de Célestine, bibliothécaire. Sept étapes, zéro tournevis.");
    d.p("*Les lettres :* H haut, B bas, G gauche, D droite, A avant, P postérieur (l'arrière, mais poli). Un quart de tour dans le sens des aiguilles d'une montre ; avec une apostrophe, dans l'autre sens.");
    d.rule(0);
    let steps: [(&str, String); 7] = [
        (
            "1. La croix.",
            "En haut, quatre arêtes autour du centre, chacune accordée au centre de son côté. Celle-ci se fait à l'instinct.".into(),
        ),
        (
            "2. Les coins.",
            format!("Amener le coin sous sa place, à droite devant, puis répéter *{}* jusqu'à ce qu'il soit rangé.", recipe("coin")),
        ),
        (
            "3. Le milieu.",
            format!(
                "Retourner le cube. Une arête du haut à descendre à droite devant : *{}*. La face du haut n'a rien à y faire.",
                recipe("milieu")
            ),
        ),
        (
            "4. La croix d'en face.",
            format!("Répéter *{}*, une à trois fois, avec la barre couchée ou le coude au fond à gauche.", recipe("croix")),
        ),
        ("5. Les bras.", format!("*{}* fait tourner trois arêtes. Jusqu'à ce que les bras tombent juste.", recipe("tour"))),
        ("6. Les coins, en place.", format!("*{}* fait tourner trois coins. Le bien placé reste à droite devant.", recipe("place"))),
        (
            "7. Les coins, à l'endroit.",
            format!(
                "*{}*, deux ou quatre fois par coin, en tournant H entre deux coins. Tout semble cassé jusqu'au dernier. Respirez.",
                recipe("tourne")
            ),
        ),
    ];
    for (name, text) in steps {
        d.flow(&format!("*{name}*"), false);
        d.p(&text);
    }
    d.rule(0);
    d.p("Un vrai cube attend dehors, posé dans l'herbe. Il est déjà mélangé, ce n'est pas nous.");
    d.tail(&[1, 5]);
    d
}

fn shop() -> Doc {
    let mut d = Doc::new("Firmin Poisson en ligne", Back::Plain(ink::NAVY), ink::ICE);
    d.link = ink::LEMON;
    d.gifs(&[Gif::Fish, Gif::Fish, Gif::Fish]);
    d.title("FIRMIN POISSON .ILE", true, SEA);
    d.march("PROMO !!! Une arête achetée, le poisson autour offert !!! PROMO !!!", ink::GOLD);
    d.blink("Le poisson du futur, livré par le passé", ink::LIME);
    d.rule(1);
    for (what, price, about) in [
        ("Sardine à l'unité", "4 F", "Se sent seule. Prenez-en deux."),
        ("Bar de ligne", "62 F", "En ligne. Vous saisissez ? Moi non, on m'a dit de l'écrire."),
        ("Vieille botte", "10 F", "Pêchée ce matin. Pointure 43. La sœur est attendue."),
        ("Poisson-surprise", "25 F", "C'est une sardine."),
    ] {
        d.boxed(ink::DEEP, ink::SKY, |d| {
            d.flow(&format!("*{what}* - {price}"), false);
            d.p(about);
        });
    }
    d.p("*Pour commander :* imprimez cette page, cochez votre poisson, pliez en quatre, et criez depuis le ponton. *Paiement sécurisé :* j'ai un tiroir.");
    d.mid("Service client ouvert de midi à la sieste.");
    d.tail(&[4, 7, 0]);
    d
}

fn forum() -> Doc {
    let mut d = Doc::new("Forum : ile.loisirs.poules", Back::Plain(ink::SILVER), ink::BLACK);
    d.title("ILE.LOISIRS.POULES", false, GRASS);
    d.mid("Sujet : *Re: Re: Re: Re: Qui était là en premier ?* (412 réponses)");
    d.rule(0);
    for (who, re, text) in [
        (
            "Barnabé",
            "",
            "Bonjour à tous. Question simple : de l'œuf ou de la poule, lequel était là en premier ? Merci d'avance, c'est pour ce soir.",
        ),
        ("Mamie Groseille", "> Question simple", "La tarte."),
        ("Le maire", "> La tarte", "La municipalité était là en premier. C'est écrit sur la plaque."),
        ("Firmin", "> C'est écrit sur la plaque", "Je dormais."),
        (
            "Lulu",
            "> Je dormais",
            "J'ai demandé à Paulette. Elle a pondu, puis elle m'a regardée. Je crois qu'elle ne veut pas prendre parti.",
        ),
        ("Gaston", "> Paulette", "Qui a mis cette poule dans la mairie ? Je répète : QUI."),
        ("Barnabé", "> QUI", "Donc, pour ce soir, je note quoi ?"),
        ("Mamie Groseille", "> je note quoi ?", "La tarte."),
    ] {
        d.boxed(ink::WHITE, ink::GREY, |d| {
            d.flow(&format!("*{who}* a écrit :"), false);
            if !re.is_empty() {
                d.ink = ink::PINE;
                d.flow(re, false);
                d.ink = ink::BLACK;
            }
            d.p(text);
        });
    }
    d.p("*Rappel de la charte :* on ne crie pas, on ne picore pas les nouveaux, et on lit la [faq|FAQ] avant de demander où est Internet.");
    d.mid("[poules|Fan-club] - [ring|Anneau des poules : suivant]");
    d.tail(&[6, 3]);
    d
}

fn results(query: &str) -> Doc {
    let mut d = Doc::new("Youpla ! Résultats", Back::Plain(ink::WHITE), ink::BLACK);
    d.title("YOUPLA !", false, FIRE);
    search_box(&mut d);
    d.rule(0);
    let clean: String = query.chars().filter(|c| !"[]|*".contains(*c) && crate::font::known(*c)).take(40).collect();
    let words: Vec<String> =
        folded(&clean).split_whitespace().map(|w| w.trim_end_matches(['S', 'X']).to_string()).filter(|w| w.len() > 1).collect();
    let found: Vec<_> = ALL.iter().filter(|p| words.iter().any(|w| p.3.split(' ').any(|k| k.starts_with(w.as_str())))).collect();
    if found.is_empty() {
        d.p(&format!("Rien pour « *{clean}* ». La toile n'est pas encore finie, repassez en l'an 2000."));
        d.p("*Essayez plutôt :* poule, cube, statue, poisson, ou poule.");
        d.gifs(&[Gif::Sheep]);
        d.p("En attendant, voici un mouton. Et [accueil|l'annuaire], classé à la main.");
    } else {
        let n = found.len();
        d.p(&format!(
            "*{n} site{}* pour « *{clean}* », trouvé{} en 11 secondes, un record.",
            if n > 1 { "s" } else { "" },
            if n > 1 { "s" } else { "" }
        ));
        for (k, p) in found.iter().enumerate() {
            d.flow(&format!("{}.  [{}|{}]", k + 1, p.0, p.2), false);
            d.ink = ink::PINE;
            d.p(p.1);
            d.ink = ink::BLACK;
        }
        d.p("Pas ce que vous cherchiez ? Il y a toujours [accueil|l'annuaire].");
    }
    d.tail(&[0, 5]);
    d
}

fn lost() -> Doc {
    let mut d = Doc::new("Introuvable", Back::Plain(ink::WHITE), ink::BLACK);
    d.gap(6);
    d.title("404", true, FIRE);
    d.mid("*Cette page est partie sans laisser d'adresse.*");
    d.gifs(&[Gif::Sheep]);
    d.p("Trois explications possibles :");
    d.li("elle n'a jamais existé ;");
    d.li("elle a existé, mais Blanquette l'a mangée ;");
    d.li("vous êtes au guichet. Le guichet est fermé.");
    d.gap(4);
    d.mid("[accueil|Retour à l'annuaire] - [back|Page précédente]");
    d
}
