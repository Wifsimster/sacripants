//! Les clins d'œil : science-fiction, films, jeux vidéo, mangas, années 80 et 90.
//! Certains se lisent, d'autres se jouent. Tous s'ajoutent à la dernière page du carnet.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Kind {
    SciFi,
    Film,
    Game,
    Manga,
    Retro,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::SciFi => "Science-fiction",
            Kind::Film => "Cinéma",
            Kind::Game => "Jeux vidéo",
            Kind::Manga => "Mangas et animés",
            Kind::Retro => "Années 80 et 90",
        }
    }
}

/// Ce que l'on trouve là : un modèle, un endroit, et ce qui se passe quand on y touche.
pub struct Secret {
    pub kind: Kind,
    pub title: &'static str,
    /// Le geste proposé ; vide si on le découvre autrement qu'en appuyant sur la touche.
    pub verb: &'static str,
    /// Un texte est tiré au sort à chaque lecture.
    pub lines: &'static [&'static str],
    /// Modèle, x, z, lacet en degrés, échelle. Un modèle vide s'appuie sur le décor existant.
    pub model: &'static str,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub scale: f32,
}

const fn s(
    kind: Kind,
    title: &'static str,
    verb: &'static str,
    lines: &'static [&'static str],
    model: &'static str,
    x: f32,
    z: f32,
    yaw: f32,
    scale: f32,
) -> Secret {
    Secret { kind, title, verb, lines, model, x, z, yaw, scale }
}

/// Le numéro de ceux qui ont leur propre mécanique.
pub mod id {
    pub const MONOLITH: usize = 0;
    pub const PHONE_BOX: usize = 1;
    pub const RING_A: usize = 2;
    pub const TRACKS: usize = 3;
    pub const POD: usize = 4;
    pub const TOWEL: usize = 5;
    pub const UFO: usize = 6;
    pub const ROBOT: usize = 7;
    pub const ANSWER: usize = 8;
    pub const IDOL: usize = 9;
    pub const FIN: usize = 10;
    pub const STEPS: usize = 11;
    pub const BOW: usize = 12;
    pub const RABBIT: usize = 13;
    pub const TWINS: usize = 14;
    pub const DINO: usize = 15;
    pub const BENCH: usize = 16;
    pub const HENHOUSE: usize = 17;
    pub const BLOCK: usize = 18;
    pub const PIPE: usize = 19;
    pub const HEART_CUBE: usize = 20;
    pub const HEN_REVENGE: usize = 21;
    pub const CRATE_HIDE: usize = 22;
    pub const KONAMI: usize = 23;
    pub const CONSOLE: usize = 24;
    pub const CAKE: usize = 25;
    pub const COW: usize = 26;
    pub const CUBE_TREE: usize = 27;
    pub const SWORD: usize = 28;
    pub const BONFIRE: usize = 29;
    pub const HERMIT: usize = 30;
    pub const GOOSE: usize = 31;
    pub const DRAGON: usize = 32;
    pub const ENERGY: usize = 33;
    pub const ARMS_BACK: usize = 34;
    pub const WANTED: usize = 35;
    pub const SOOT: usize = 36;
    pub const BUS_STOP: usize = 37;
    pub const EAGLE: usize = 38;
    pub const ZODIAC: usize = 39;
    pub const HAMMER: usize = 40;
    pub const NOTEBOOK: usize = 41;
    pub const CART: usize = 42;
    pub const MINITEL: usize = 43;
    pub const TAPE: usize = 44;
    pub const CUBE: usize = 45;
    pub const ARCADE: usize = 46;
    pub const BOOMBOX: usize = 47;
    pub const FORT: usize = 48;
    pub const PET: usize = 49;
    pub const GNOME: usize = 50;
    pub const MOON: usize = 51;
    pub const HOME: usize = 52;
    pub const GANG: usize = 53;
    pub const CHORUS: usize = 54;
    pub const SLIDE: usize = 55;
    pub const GRIN: usize = 58;
    pub const TWICE: usize = 59;
}

use Kind::{Film, Game, Manga, Retro, SciFi};

pub const SECRETS: [Secret; 60] = [
    // ------------------------------------------------ science-fiction
    s(
        SciFi,
        "Un, quatre, neuf",
        "Toucher la pierre noire",
        &[
            "Ooooh… ooOOOOH… (le chœur vient d'où ?)",
            "Un de profondeur, quatre de large, neuf de haut. Un quoi ? La pierre ne le dit pas.",
            "Elle se repose. Elle a beaucoup de lever de soleil derrière elle.",
        ],
        "monolith",
        -82.0,
        -61.0,
        90.0,
        1.0,
    ),
    s(
        SciFi,
        "Plus grande à l'intérieur",
        "Ouvrir la cabine bleue",
        &["Vwoorp… vwoorp… vwoorp…", "Ne cligne pas des yeux. Surtout pas."],
        "phoneBox",
        34.0,
        -26.0,
        210.0,
        1.0,
    ),
    s(
        SciFi,
        "Septième chevron",
        "",
        &["Chevron sept… enclenché ! Personne n'était descendu là depuis des siècles."],
        "ringGate",
        -53.0,
        60.0,
        20.0,
        1.0,
    ),
    s(
        SciFi,
        "88 à l'heure",
        "Examiner les traces",
        &[
            "Deux traînées de feu, et plus personne. Là où il allait, il n'avait pas besoin de route.",
            "2,21 gigowatts ! Et la foudre tombe toujours sur les clochers…",
        ],
        "tracks",
        43.0,
        2.6,
        82.0,
        1.0,
    ),
    s(
        SciFi,
        "Très loin d'ici",
        "Ouvrir la capsule",
        &[
            "Il y a bien longtemps, dans une galaxie lointaine… quelqu'un a raté son atterrissage.",
            "Un message enregistré : « Aidez-moi, vous êtes mon seul espoir. » La suite est effacée.",
        ],
        "pod",
        -66.0,
        120.0,
        130.0,
        1.0,
    ),
    s(
        SciFi,
        "Pas de panique",
        "Lire l'étiquette",
        &["PAS DE PANIQUE. Et surtout, n'oubliez pas votre serviette."],
        "",
        -43.0,
        17.5,
        0.0,
        1.0,
    ),
    s(
        SciFi,
        "La vérité est ailleurs",
        "",
        &["Une soucoupe, un mouton, une lumière verte. Personne ne vous croira."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        SciFi,
        "Le gardien du jardin",
        "Saluer le robot",
        &[
            "Le vieux robot vous tend une fleur. Il attend depuis très longtemps.",
            "Il n'est pas rouillé : il est décoré.",
            "Dans son ventre, une plaque : « Tu es qui tu choisis d'être. »",
        ],
        "robot",
        -48.0,
        -92.0,
        60.0,
        1.0,
    ),
    s(
        SciFi,
        "La grande réponse",
        "Lire la borne",
        &["Kilomètre 42. La réponse, donc. Mais quelle était la question ?"],
        "milestone",
        80.0,
        72.5,
        300.0,
        1.0,
    ),
    // --------------------------------------------------------- cinéma
    s(
        Film,
        "Sa place est dans un musée",
        "",
        &["Ça a l'air simple. Un petit sac de sable, et… ce grondement, c'est quoi ?"],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(Film, "Baignade presque interdite", "", &["Ta-dam. Ta-dam. Ta-dam ta-dam ta-dam…"], "", 0.0, 0.0, 0.0, 1.0),
    s(Film, "L'œil du tigre", "", &["Toutes les marches, les bras levés. ADRIENNE !"], "", 0.0, 0.0, 0.0, 1.0),
    s(Film, "Roi du monde", "", &["Le vent, l'horizon, les bras écartés. Pourvu qu'il n'y ait pas de glaçon."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Film,
        "Lapin de garde",
        "Caresser le petit lapin",
        &["Ce n'est pas un lapin ordinaire ! Fuyez ! FUYEZ !", "Il a des dents… GRANDES COMME ÇA !"],
        "",
        -18.0,
        -98.0,
        0.0,
        1.0,
    ),
    s(Film, "Viens jouer avec nous", "", &["« Viens jouer avec nous. Pour toujours… et à jamais. »"], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Film,
        "Sacrée empreinte",
        "Mesurer l'empreinte",
        &[
            "L'eau tremble dans l'empreinte. Boum. Boum. Ne bougez plus : il ne voit que ce qui bouge.",
            "Ils étaient si pressés de savoir s'ils pouvaient le faire qu'ils ne se sont pas demandé s'ils le devaient.",
        ],
        "footprint",
        62.0,
        -76.0,
        25.0,
        1.0,
    ),
    s(
        Film,
        "Boîte de chocolats",
        "Lire la plaque du banc",
        &["« La vie, c'est comme une boîte de chocolats. » Et ce banc est déjà pris par Forrest."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Film,
        "Jamais après minuit",
        "Lire le règlement du poulailler",
        &["1. Pas de lumière vive. 2. Pas d'eau. 3. JAMAIS de grain après minuit."],
        "henHouse",
        54.0,
        14.5,
        160.0,
        1.0,
    ),
    // ----------------------------------------------------- jeux vidéo
    s(Game, "La tête la première", "", &["Bing ! Il y avait donc quelque chose dedans."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Game,
        "Plomberie express",
        "Descendre dans le tuyau",
        &["Tou-lou-lou-lou-lou ! La princesse n'est pas de ce côté."],
        "pipe",
        -19.0,
        45.0,
        0.0,
        1.0,
    ),
    s(
        Game,
        "Le cube de compagnie",
        "",
        &["Le cube lesté ne vous menacera jamais et, de fait, ne sait pas parler."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(Game, "La vengeance des poules", "", &["Un héros en vert aussi, un jour, a frappé une poule de trop."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Game,
        "Ce n'était qu'une caisse",
        "",
        &["« Hein ? C'était quoi, ce bruit ? » … Le serpent attend toujours sous son carton."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(Game, "Haut haut bas bas", "", &["Gauche, droite, gauche, droite, B, A. Et trente vies de plus."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Game,
        "Il faut souffler dedans",
        "Souffler dans la cartouche",
        &["Pfff ! Pfff ! … Ça remarche. Personne ne sait pourquoi.", "Quatre piles, et l'été entier devant soi."],
        "console",
        21.0,
        70.0,
        20.0,
        1.0,
    ),
    s(
        Game,
        "Le gâteau est un mensonge",
        "Lire le panneau",
        &["« Après le test, il y aura du gâteau. » Quelqu'un a gravé dessous : LE GÂTEAU EST UN MENSONGE."],
        "smallSign",
        11.0,
        -90.5,
        0.0,
        1.0,
    ),
    s(
        Game,
        "Pas de niveau secret",
        "Interroger la vache",
        &["Meuh. (Il n'y a pas de niveau des vaches.)", "Meuh meuh meuh. (Vraiment aucun. N'insistez pas.)"],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Game,
        "Un arbre au carré",
        "Taper le tronc",
        &["Toc. Toc. Toc. Le bloc du milieu disparaît, le reste flotte. Normal.", "Ça siffle, derrière vous. Tssssss…"],
        "cubeTree",
        -30.0,
        -56.0,
        0.0,
        1.0,
    ),
    s(Game, "L'épée de légende", "", &["TA-DA-DA-DAAA !"], "", 0.0, 0.0, 0.0, 1.0),
    s(Game, "Feu de camp allumé", "", &["Un feu, une épée plantée, un silence. Reposez-vous, cher mort-vivant."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Game,
        "C'est dangereux tout seul",
        "Parler au vieil ermite",
        &["C'est dangereux d'y aller seul ! Prends ceci."],
        "",
        47.8,
        -76.8,
        230.0,
        1.0,
    ),
    s(Game, "Une OIE sauvage", "", &["Une OIE sauvage apparaît ! OIE utilise Pince-Mollet. C'est super efficace."], "", 0.0, 0.0, 0.0, 1.0),
    // ----------------------------------------------- mangas et animés
    s(
        Manga,
        "Le dragon aux sept étoiles",
        "",
        &["« Vous avez réuni les sept boules. Je n'exaucerai qu'un seul vœu. »"],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(Manga, "Boule d'énergie", "", &["Bas, avant, POUSSER ! Avec le cri qui va avec, c'est mieux."], "", 0.0, 0.0, 0.0, 1.0),
    s(Manga, "Course de ninja", "", &["Les bras en arrière, on va plus vite. C'est prouvé. Croyez-le !"], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Manga,
        "Mort ou vif",
        "Lire les avis de recherche",
        &["Votre prime a encore augmenté. Votre grand-père serait fier.", "Le futur roi des pirates porte toujours un chapeau de paille."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(Manga, "Les noiraudes", "", &["De petites boules de suie filent se cacher sous le plancher."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Manga,
        "Sous la pluie",
        "Attendre le bus",
        &[
            "Le prochain bus a douze pattes et des yeux de chat. Il est en retard.",
            "Quelqu'un de très grand attend à côté de vous. Il tient une feuille en guise de parapluie.",
        ],
        "busStop",
        -4.0,
        -58.5,
        95.0,
        1.0,
    ),
    s(Manga, "Tir de l'aigle", "", &["Ce terrain fait dix-huit kilomètres et le ballon est devenu ovale. BUT !"], "", 0.0, 0.0, 0.0, 1.0),
    s(
        Manga,
        "Le cosmos en toi",
        "Lire l'inscription du temple",
        &["Douze maisons, douze heures, une déesse à sauver. As-tu déjà senti brûler le cosmos en toi ?"],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Manga,
        "Massue de cent tonnes",
        "",
        &["BONK ! D'où sort-elle ce marteau ? On ne sait jamais d'où elle le sort."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Manga,
        "Le carnet noir",
        "Feuilleter le carnet noir",
        &["« L'humain dont le nom est écrit dans ce carnet… devra faire la vaisselle. » Ouf."],
        "blackBook",
        15.2,
        -11.0,
        200.0,
        1.0,
    ),
    // -------------------------------------------------- années 80 et 90
    s(
        Retro,
        "La charrette qui parle",
        "Parler à la charrette",
        &[
            "« Bonjour. Je détecte un individu de petite taille, et une grosse bêtise en préparation. »",
            "« Le turbo est hors service : on a mangé la carotte. »",
            "Une lueur rouge va et vient. Vouvou… vouvou…",
        ],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Retro,
        "3615 SACRIPANT",
        "Allumer le terminal",
        &["3615 SACRIPANT. Connexion… 0,34 F la minute. Raccrochez vite, papa attend un appel."],
        "minitel",
        20.0,
        6.8,
        270.0,
        1.0,
    ),
    s(
        Retro,
        "Merci de rembobiner",
        "Ramasser la cassette",
        &["« Soyez sympa, rembobinez. » Avec un crayon, ça va plus vite.", "Quelqu'un a enregistré un match par-dessus le mariage."],
        "tape",
        -20.5,
        5.6,
        30.0,
        1.0,
    ),
    s(
        Retro,
        "Six faces",
        "Tourner le cube",
        &["Une face finie ! Les cinq autres sont pires qu'avant.", "Astuce de grand frère : on décolle les autocollants."],
        "rubik",
        -11.5,
        66.0,
        25.0,
        1.0,
    ),
    s(
        Retro,
        "Insérez une pièce",
        "Jouer à la borne",
        &[
            "MEILLEUR SCORE : AAA. Deuxième : AAA. Troisième : ZOB, onze ans.",
            "CONTINUER ? 9… 8… 7… Il ne reste qu'une pièce de dix francs.",
        ],
        "arcade",
        -20.5,
        -9.2,
        80.0,
        1.0,
    ),
    s(
        Retro,
        "Volume à fond",
        // Un vrai objet, que la partie pose là : on l'allume, on l'emporte, on le lance.
        "",
        &["Boum tchak, boum-boum tchak ! Tapez dans vos mains.", "Face B. Il manque la bande : elle est autour de l'arbre."],
        "",
        9.0,
        57.5,
        250.0,
        1.0,
    ),
    s(
        Retro,
        "Le vieux sage du fort",
        "Interroger le vieux sage",
        &["« Le Père la Trouille, on m'appelle. Écoute bien mon énigme… »"],
        "",
        -101.0,
        43.0,
        90.0,
        1.0,
    ),
    s(
        Retro,
        "Œuf de poche",
        "Appuyer sur les trois boutons",
        &["Bip ! Il a faim. Bip ! Il s'ennuie. Bip ! … Il est parti au ciel. Vous ne l'aviez pas nourri."],
        "eggPet",
        67.0,
        26.2,
        200.0,
        1.0,
    ),
    s(Retro, "Le nain bouge", "", &["Il était plus loin tout à l'heure, non ? Non. Sûrement pas."], "", 0.0, 0.0, 0.0, 1.0),
    s(Retro, "La lune à l'œil", "", &["Elle vous a fait un clin d'œil. Avec la fusée, ça ira mieux demain."], "", 0.0, 0.0, 0.0, 1.0),
    s(
        SciFi,
        "Téléphone maison",
        "",
        &["Le vélo ne touche plus terre. Dans le panier, sous la couverture, un doigt s'allume."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        SciFi,
        "La bande des quatre vélos",
        "",
        &["Les quatre sont essayés. Les petites lampes du dernier clignotent, et pourtant rien n'est branché."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Film,
        "Coincés entre deux pylônes",
        "",
        &["En cas de panne : gardez votre calme, partagez le fromage, et chantez quelque chose de triste."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Manga,
        "Le dérapage rouge",
        "",
        &["La gomme fume, les phares s'étirent en longs rubans rouges. Très loin, quelqu'un hurle le prénom de son ami."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        Film,
        "Choqué, choqué !",
        "Lire l'avis placardé",
        &[
            "« Je suis choqué, CHOQUÉ de découvrir que l'on joue dans cet établissement ! Signé : Gaston. » Et dessous, au crayon : « Merci de garder mes gains au chaud. »",
            "« Fermé jusqu'à nouvel ordre. » L'ordre a dû arriver très vite : la peinture n'est pas sèche.",
        ],
        "casinoNotice",
        63.36,
        61.04,
        -14.0,
        1.0,
    ),
    s(
        Game,
        "Derrière l'affiche",
        "Soulever le coin de l'affiche",
        &[
            "Il y a un bouton, derrière. CLIC ! Un escalier s'ouvre sur un repaire secret… dans un autre jeu, une autre année.",
            "Un petit mot : « La fusée ne dort jamais. Nos jetons non plus. — Équipe R. »",
        ],
        "casinoPoster",
        76.3,
        60.3,
        38.0,
        1.0,
    ),
    s(
        Film,
        "Un sourire sans chat",
        "",
        &["Un chat sans sourire, on en croise tous les jours. Un sourire sans chat, c'est autre chose."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
    s(
        SciFi,
        "Le chat passe deux fois",
        "",
        &["Un chat noir est passé. Puis un chat noir est passé, tout pareil. Quelqu'un, quelque part, vient de changer un détail."],
        "",
        0.0,
        0.0,
        0.0,
        1.0,
    ),
];

/// Les sept boules à étoiles, à réunir pour appeler le dragon.
pub const STARS: [(f32, f32, f32); 7] = [
    // x, z, hauteur au-dessus du sol
    (-83.0, 25.0, 0.45),
    (70.0, -57.0, 0.45),
    (-21.0, -88.0, 0.45),
    (92.0, 30.0, 0.45),
    // Celle-ci attend dans la grotte.
    (-60.0, -51.0, 0.6),
    (24.0, 50.0, 0.45),
    (2.0, 88.0, 1.35),
];

/// La cabine bleue change de place dès que personne ne la regarde : x, z, lacet en degrés.
pub const PHONE_SPOTS: [(f32, f32, f32); 6] =
    [(34.0, -26.0, 210.0), (-31.0, -12.0, 80.0), (22.0, 30.0, 200.0), (86.0, 3.0, 270.0), (-4.5, -57.0, 300.0), (-54.0, 44.0, 140.0)];

/// Les six stèles qui portent l'adresse de l'anneau : x, z, lacet en degrés.
pub const STONES: [(f32, f32, f32); 6] =
    [(-76.5, 119.0, 60.0), (95.0, 87.5, 210.0), (17.5, -87.0, 330.0), (-108.5, -118.5, 20.0), (-99.5, 48.5, 120.0), (70.0, -52.0, 40.0)];

/// Les blocs à cogner par en dessous.
pub const BLOCKS: [(f32, f32); 4] = [(-6.0, 34.0), (30.0, 20.0), (-62.0, 13.0), (58.0, 47.0)];

/// Les vœux que le dragon peut exaucer.
pub const WISHES: [&str; 4] =
    ["Des boutons dorés plein les poches", "Être grand comme une maison", "Courir plus vite que le vent", "Qu'il pleuve des tomates"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_match_the_list() {
        let at = |k: usize, t: &str| assert_eq!(SECRETS[k].title, t);
        at(id::MONOLITH, "Un, quatre, neuf");
        at(id::ANSWER, "La grande réponse");
        at(id::IDOL, "Sa place est dans un musée");
        at(id::HENHOUSE, "Jamais après minuit");
        at(id::BLOCK, "La tête la première");
        at(id::GOOSE, "Une OIE sauvage");
        at(id::DRAGON, "Le dragon aux sept étoiles");
        at(id::NOTEBOOK, "Le carnet noir");
        at(id::CART, "La charrette qui parle");
        at(id::MOON, "La lune à l'œil");
        at(id::HOME, "Téléphone maison");
        at(id::GANG, "La bande des quatre vélos");
        at(id::CHORUS, "Coincés entre deux pylônes");
        at(id::SLIDE, "Le dérapage rouge");
        at(id::GRIN, "Un sourire sans chat");
        at(id::TWICE, "Le chat passe deux fois");
    }
}
