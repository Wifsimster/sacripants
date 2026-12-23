//! Les villageois : où ils vont, ce qu'ils voient, ce qu'ils disent, et comment ils courent après les enfants.

use std::f32::consts::PI;

use world::glam::{Vec2, Vec3, vec3};
use world::phys::{self, RUN};
use world::rapier::prelude::*;
use world::{Intent, Walker, facing, turn};

use crate::eggs::Egg;
use crate::play::{Flying, Game, Later, Player, body_groups, flat};
use crate::quiz::Topic;
use crate::*;

numbered! {
    pub enum Who {
        Mayor,
        Groseille,
        Gaston,
        Odile,
        Firmin,
        Celestine,
        Barnabe,
        Rosalie,
        Anselme,
        Tibor,
        Lulu,
        Pims,
        Zephyrin,
        Basile,
        Hermit,
        Sage,
        Fortunee,
    }
}

/// Un lieu et un décalage dans son repère : à droite, devant, puis l'angle ajouté.
type Stop = (&'static str, f32, f32, f32);

pub struct Sheet {
    pub name: &'static str,
    pub looks: Looks,
    pub hat: Option<Hat>,
    /// À partir de telle heure, à tel endroit, dans telle attitude.
    routine: &'static [(f32, Stop, Stance)],
    pub(crate) idle: &'static [&'static str],
    angry: &'static [&'static str],
    /// Touché par quelque chose.
    hurt: &'static [&'static str],
}

const fn adult(skin: u8, hair: u8, hair_color: u8, cloth: u8, torso: u8, beard: bool) -> Looks {
    Looks { skin, hair, hair_color, cloth, torso, beard, child: false, suit: None, hat: None }
}
const fn child(skin: u8, hair: u8, hair_color: u8, cloth: u8, torso: u8) -> Looks {
    Looks { skin, hair, hair_color, cloth, torso, beard: false, child: true, suit: None, hat: None }
}

/// Début et fin du discours du maire.
pub const SPEECH: (f32, f32) = (0.30, 0.42);

const TALK: [&str; 9] = [
    "Mes chers administrés, mes chères administrées !",
    "Cette fête sera la plus belle depuis… la dernière.",
    "Je remercie la fontaine. Elle se reconnaîtra.",
    "Certains réclament un pont. D'autres, une rivière. Commençons par la rivière.",
    "J'en viens au point douze : les moutons.",
    "Le budget des lampions a été multiplié par lui-même.",
    "Et je le dis haut et fort : je le dis.",
    "Quant aux enfants, ils ont promis d'être sages.",
    "Point vingt-sept. Il y en a quarante.",
];

const SHEETS: [Sheet; 17] = [
    Sheet {
        name: "Honoré Boncourage, le maire",
        looks: adult(0, 4, 5, 9, 1, true),
        hat: Some(Hat::TopHat),
        routine: &[
            (0.0, ("mairie", 0.0, 2.0, 0.0), Stance::Stand),
            (0.14, ("fontaine", 3.0, -6.6, 0.4), Stance::Point),
            (0.27, ("estrade", 0.0, 0.6, 0.0), Stance::Point),
            (0.43, ("marche", 0.0, 2.5, 2.0), Stance::Stand),
            (0.55, ("mairie", 1.5, 3.0, 0.3), Stance::Stand),
            // À côté du podium, pas devant.
            (0.64, ("estrade", 4.0, 0.6, -0.25), Stance::Stand),
        ],
        idle: &[
            "Honoré Boncourage, votre maire. Vous pouvez applaudir.",
            "Mon chapeau ? Il appartenait à mon grand-père. Personne n'y touche.",
            "Ce soir, la fête ! Tout doit être parfait. PARFAIT.",
            "La statue ? Ce sont les fondateurs. Regardez cette dignité. Aucune moustache.",
            "À midi, je ferai un petit discours. Quarante points à peine.",
            "Un requin ? Allons ! Une bouée. Avec des dents. La plage reste ouverte.",
        ],
        angry: &["MON CHAPEAU ! Rendez-moi ça !", "Je vais convoquer vos parents !", "Au nom de la commune, ARRÊTEZ !"],
        hurt: &["Une chose pareille ! Sur MOI !", "Je porterai cette affaire au conseil !", "Mon costume du dimanche !"],
    },
    Sheet {
        name: "Mamie Groseille",
        looks: adult(0, 2, 6, 6, 1, false),
        hat: None,
        routine: &[
            (0.0, ("tarte", 1.7, 1.2, 0.0), Stance::Stand),
            (0.13, ("puits", 2.2, 1.0, 1.8), Stance::Stand),
            (0.2, ("tarte", 1.7, 1.2, 0.3), Stance::Stand),
            (0.28, ("estrade", -2.4, 5.0, PI), Stance::Stand),
            (0.43, ("etal0", 1.4, 1.9, 2.6), Stance::Stand),
            (0.52, ("tarte", 1.7, 1.2, 0.0), Stance::Stand),
            (0.63, ("estrade", -2.4, 5.0, PI), Stance::Stand),
        ],
        idle: &[
            "La tarte refroidit. Je dis ça, je ne dis rien. Pas touche.",
            "À mon âge, on court moins vite. Mais on frappe plus fort.",
            "Si tu vois une main près de ma tarte, dis-lui que je sais où elle habite.",
            "Une culotte s'est envolée, ce matin. Le vent a bon dos.",
        ],
        angry: &["MA TARTE ! Attends que je t'attrape !", "J'ai un marteau, et je sais m'en servir !", "Petit chenapan ! Reviens ici !"],
        hurt: &["Oh ! À mon âge !", "Ça, mon petit, ça se paie.", "De mon temps, on visait mieux."],
    },
    Sheet {
        name: "Gaston, garde champêtre",
        looks: adult(1, 0, 0, 8, 0, true),
        hat: Some(Hat::Kepi),
        routine: &[
            (0.0, ("mairie", -4.0, 1.5, 0.0), Stance::Stand),
            (0.1, ("panneau", 1.6, 2.0, 0.0), Stance::Stand),
            (0.16, ("marche", 1.0, 3.0, 1.5), Stance::Stand),
            (0.22, ("ponton", 0.0, -30.0, 0.0), Stance::Stand),
            (0.29, ("estrade", 4.4, 4.4, PI), Stance::Stand),
            (0.43, ("puits", -2.4, 1.0, 0.0), Stance::Stand),
            (0.49, ("statue", 1.6, 2.6, 0.0), Stance::Stand),
            (0.54, ("etal2", 1.4, 2.2, 1.0), Stance::Stand),
            (0.6, ("tarte", 3.4, 3.0, 0.0), Stance::Stand),
            (0.64, ("estrade", 4.4, 4.4, PI), Stance::Stand),
        ],
        idle: &[
            "Circulez. Il n'y a rien à voir. Et je l'ai très bien vu.",
            "J'ai l'œil. L'autre aussi.",
            "Un enfant dans un buisson, ça ne se voit pas. Enfin, moi, je le vois. Enfin… bref.",
            "Mon képi, c'est la loi. Sans képi, plus de loi.",
            "J'ai interdit la baignade. Le maire a barré la pancarte. Personne n'écoute le garde champêtre.",
        ],
        angry: &["HALTE ! Au nom de la loi !", "Je t'ai VU ! Reviens !", "Force doit rester au képi !"],
        hurt: &["Outrage à agent !", "Ça, c'est une contravention.", "Ouille ! Je note : ouille."],
    },
    Sheet {
        name: "Odile, la bergère",
        looks: adult(2, 5, 4, 2, 2, false),
        hat: Some(Hat::Straw),
        routine: &[
            (0.0, ("enclos", 1.0, 1.5, 0.0), Stance::Stand),
            (0.16, ("pre", -4.0, 2.0, 0.6), Stance::Sit),
            (0.29, ("estrade", 0.6, 5.6, PI), Stance::Stand),
            (0.43, ("potager", -8.0, 11.0, 0.0), Stance::Stand),
            (0.5, ("enclos", -2.0, 0.0, 1.0), Stance::Stand),
            (0.63, ("estrade", 0.6, 5.6, PI), Stance::Stand),
        ],
        idle: &[
            "Mes moutons ne mordent pas. Ils jugent.",
            "Le portail grince. Tant qu'il grince fermé, tout va bien.",
            "Un mouton, ça pèse lourd quand ça ne veut pas. Mais ça se porte.",
            "La vache ? N'insiste pas. Il n'y a rien à dire sur cette vache.",
        ],
        angry: &["MES MOUTONS !", "Lâche cette laine !", "Le portail ! LE PORTAIL !"],
        hurt: &["Hé ! J'ai connu des béliers plus polis.", "Même les chèvres visent mieux."],
    },
    Sheet {
        name: "Firmin, le pêcheur",
        looks: adult(3, 0, 5, 1, 0, true),
        hat: Some(Hat::Cap),
        routine: &[
            (0.0, ("ponton", 0.0, -4.0, 0.0), Stance::Lie),
            (0.55, ("ponton", 0.3, -0.6, 0.0), Stance::Fish),
            (0.64, ("estrade", 3.0, 6.4, PI), Stance::Stand),
        ],
        idle: &[
            "Ça mord, ça mord… Non, c'était une botte.",
            "J'ai rêvé qu'une barque partait toute seule.",
            "Au large, il y a un aileron. Moi, je reste assis.",
            "L'eau qui frétille, c'est un banc. Lance dedans, et tais-toi.",
            "Tout s'accroche à un hameçon. Un poisson, un chapeau, un cousin…",
            "Quand il s'énerve, on lâche. Quand il se calme, on tire. C'est pareil avec le maire.",
            "Le Vieux Glouton ? Quarante ans que je l'attends. Il n'aime que la pâtisserie.",
            "Mon ardoise est au bout du chemin. Si tu trouves, tu me rapportes.",
            "Ce requin avale tout. Une fusée dans les mains, et c'est lui qui s'envole.",
        ],
        angry: &["MA BARQUE !", "On ne peut plus dormir tranquille !"],
        hurt: &["Hein ? Quoi ? C'est l'heure ?", "Qui a jeté ça à la mer ? La mer, c'est moi !"],
    },
    Sheet {
        name: "Célestine, la bibliothécaire",
        looks: adult(4, 7, 1, 4, 1, false),
        hat: None,
        routine: &[
            (0.0, ("bibliotheque", 1.4, 1.4, 0.0), Stance::Stand),
            (0.29, ("estrade", -0.9, 6.8, PI), Stance::Stand),
            (0.43, ("bibliotheque", 1.4, 1.4, 0.2), Stance::Stand),
            (0.63, ("estrade", -0.9, 6.8, PI), Stance::Stand),
        ],
        idle: &["Chut.", "J'ai une énigme pour toi. J'en ai même un bon million."],
        angry: &["CHUUUT ! Et reviens ici !", "Cent lignes ! Non, deux cents !"],
        hurt: &["Ceci n'est pas un marque-page !", "Mes lunettes ! Ah, je n'en ai pas."],
    },
    Sheet {
        name: "Barnabé, le forgeron",
        looks: adult(3, 0, 1, 7, 2, true),
        hat: None,
        routine: &[
            (0.0, ("forge", 0.4, 0.0, 0.0), Stance::Swing),
            (0.29, ("estrade", 2.2, 5.2, PI), Stance::Stand),
            (0.43, ("forge", 0.4, 0.0, 0.0), Stance::Swing),
            (0.63, ("estrade", 2.2, 5.2, PI), Stance::Stand),
        ],
        idle: &[
            "BONG ! … Pardon ? BONG ! … Quoi ?",
            "Le vieux canon du fort ? Je l'ai réparé. Je n'aurais peut-être pas dû.",
            "Sur la plage de l'ouest, il y a un anneau de métal, avec des signes tout autour. Personne ne sait le forger.",
            "L'épée dans son rocher ? J'ai tiré trois jours. Il faut avoir l'âme légère, paraît-il.",
        ],
        angry: &["Je vais te mettre au bout de mon enclume !", "Pose ça ! C'est chaud !"],
        hurt: &["Hm ? Il pleut ?", "J'ai pris des marteaux plus lourds que ça."],
    },
    Sheet {
        name: "Rosalie, la maraîchère",
        looks: adult(2, 6, 2, 3, 1, false),
        hat: Some(Hat::Wreath),
        routine: &[
            (0.0, ("potager", 0.0, 3.0, 0.0), Stance::Stand),
            (0.17, ("etal0", 0.0, 1.9, 0.0), Stance::Stand),
            (0.29, ("estrade", -3.8, 6.2, PI), Stance::Stand),
            (0.43, ("potager", 5.0, -2.0, 1.0), Stance::Stand),
            (0.63, ("estrade", -3.8, 6.2, PI), Stance::Stand),
        ],
        idle: &[
            "Les tomates sont mûres. Trop mûres. Elles s'écrasent rien qu'à les regarder.",
            "Mon épouvantail manque d'élégance. Même les corbeaux le disent.",
            "Une citrouille, ça tombe bien. De haut, surtout.",
            "Goûte, mais demande. Ou demande après. Enfin, demande.",
        ],
        angry: &["Mes légumes !", "Ça se paie, ça !", "Au voleur de tomates !"],
        hurt: &["Du gâchis ! Une si belle récolte !", "Oh ! Et ma couronne !"],
    },
    Sheet {
        name: "le père Anselme",
        looks: adult(1, 0, 6, 7, 1, true),
        hat: None,
        routine: &[
            (0.0, ("cloche", 1.8, 3.4, 0.0), Stance::Stand),
            (0.29, ("estrade", 5.6, 6.0, PI), Stance::Stand),
            (0.43, ("cloche", 1.8, 3.4, 0.0), Stance::Stand),
            (0.56, ("puits", 2.2, 1.6, PI), Stance::Stand),
            (0.63, ("estrade", 5.6, 6.0, PI), Stance::Stand),
        ],
        idle: &[
            "La cloche sonne les heures. Seulement les heures. Pas les demi-heures de rigolade.",
            "Au fond du puits, on entend parfois des voix. Et des pas.",
            "Là-haut, au temple, il y a une idole. N'y touche pas. Vraiment.",
            "Six pierres levées portent chacune un signe. Les anciens les ont dispersées exprès.",
        ],
        angry: &["Sacrilège !", "La CLOCHE ! Il n'est même pas midi !"],
        hurt: &["Je te pardonne. Mais je compte.", "Aïe ! … Sept fois soixante-dix-sept fois, hein."],
    },
    Sheet {
        name: "Tibor, gardien du phare",
        looks: adult(0, 4, 4, 1, 0, true),
        hat: Some(Hat::Hood),
        routine: &[
            (0.0, ("phare", -3.6, 5.4, 0.0), Stance::Stand),
            (0.3, ("plongeoir", -2.0, -3.4, 0.0), Stance::Stand),
            (0.45, ("phare", -3.6, 5.4, 0.4), Stance::Stand),
            (0.6, ("estrade", -5.2, 5.0, PI), Stance::Stand),
        ],
        idle: &[
            "De là-haut, on voit tout. Même ce qu'il ne faudrait pas.",
            "Quelqu'un a sauté du sommet, une fois. Il a adoré.",
            "La nuit, une lumière verte tourne au-dessus des moutons. J'ai arrêté le café.",
            "Kilomètre 42, juste avant chez moi. La borne sait des choses.",
            "La cloche du large épelle quelque chose. Le code ? Derrière la pancarte de la plage.",
        ],
        angry: &["Descends de là !", "Pas de ça dans MON phare !"],
        hurt: &["Mille sabords !", "Un paquet de mer ! Ah non."],
    },
    Sheet {
        name: "Lulu",
        looks: child(2, 5, 1, 0, 1),
        hat: None,
        routine: &[
            (0.0, ("terrain", 4.0, 1.0, 0.0), Stance::Stand),
            (0.2, ("parc", -3.0, 3.0, 0.0), Stance::Cheer),
            (0.33, ("fortA", 0.0, 0.6, 0.0), Stance::Stand),
            (0.5, ("terrain", -3.0, -2.0, 0.0), Stance::Stand),
            (0.6, ("mairie", 9.2, -13.0, 0.0), Stance::Stand),
        ],
        idle: &[
            "Tu sais planer avec une poule ? Il faut sauter d'un toit !",
            "Au col, il y a de la neige même en été. On fait une bataille ?",
            "Moi je dis que la balançoire peut faire le tour complet.",
            "Si tu cours les bras en arrière, tu vas plus vite. C'est scientifique.",
        ],
        angry: &["Hé ! Je le dirai à personne, mais quand même !", "Tricheur !"],
        hurt: &["Encore ! Encore !", "Même pas mal !"],
    },
    Sheet {
        name: "Pims",
        looks: child(2, 5, 1, 0, 1),
        hat: None,
        routine: &[
            (0.0, ("terrain", -4.0, 2.0, 0.0), Stance::Stand),
            (0.2, ("parc", 3.0, 2.0, 0.0), Stance::Laugh),
            (0.33, ("fortB", 0.0, 0.6, 0.0), Stance::Stand),
            (0.5, ("terrain", 3.0, 2.0, 0.0), Stance::Stand),
            (0.6, ("mairie", 10.3, -13.0, 0.0), Stance::Stand),
        ],
        idle: &[
            "J'ai vu un bloc qui flotte. Si tu tapes dessous, ça fait bing !",
            "Lulu et moi, on n'est pas jumeaux. C'est juste que… si, en fait.",
            "Il y a sept boules avec des étoiles. J'en ai compté cinq. Ou neuf.",
            "La cabine bleue, hier, elle était là. Aujourd'hui, non.",
        ],
        angry: &["Maman dit que c'est pas grave, mais c'est GRAVE !", "Rends !"],
        hurt: &["Ouille ! Refais-le !", "Je le note dans mon carnet à moi !"],
    },
    Sheet {
        name: "Zéphyrin, le chapelier",
        looks: adult(5, 6, 7, 5, 1, false),
        hat: Some(Hat::Felt),
        routine: &[(0.0, ("etal1", 0.0, 1.8, 0.0), Stance::Stand), (0.63, ("estrade", 4.0, 7.4, PI), Stance::Stand)],
        idle: &["Un chapeau, c'est une maison pour les idées.", "Je n'accepte que les boutons dorés. Il y en a plein, cachés partout."],
        angry: &["Mes feutres ! Mes plumes !", "Ce chapeau vaut une fortune !"],
        hurt: &["Sur mon plus beau gilet !", "Quelle faute de goût !"],
    },
    Sheet {
        name: "Basile, le crieur",
        looks: adult(3, 3, 2, 0, 0, false),
        hat: None,
        routine: &[(0.0, ("panneau", 0.0, 2.2, 0.0), Stance::Stand), (0.63, ("estrade", -4.2, 1.0, 0.4), Stance::Stand)],
        idle: &["OYEZ, OYEZ ! … Pardon, l'habitude."],
        angry: &["OYEZ ! AU VOLEUR ! OYEZ !", "Je vais le CRIER PARTOUT !"],
        hurt: &["OUILLE ! OYEZ, OUILLE !", "Nouvelle de dernière minute : AÏE !"],
    },
    Sheet {
        name: "le vieil ermite",
        looks: adult(1, 4, 6, 7, 1, true),
        hat: None,
        routine: &[(0.0, ("secret30", 0.0, 0.0, 0.0), Stance::Stand)],
        idle: &[
            "C'est dangereux d'y aller seul ! Prends ceci.",
            "Une croix de cailloux blancs, une pelle, et de la patience.",
            "Rassemble tes forces, mains jointes, puis… pousse ! Avec le cri.",
        ],
        angry: &["Les secrets ne se volent pas, ils se trouvent !"],
        hurt: &["Impoli. Mais bien visé.", "Hmpf."],
    },
    Sheet {
        name: "le vieux sage du fort",
        looks: adult(0, 4, 6, 4, 1, true),
        hat: Some(Hat::Hood),
        routine: &[(0.0, ("secret48", 0.0, 0.0, 0.0), Stance::Stand)],
        idle: &["Un pied dans le fort, l'autre dans l'énigme."],
        angry: &["Bouh !"],
        hurt: &["Le Père la Trouille ne craint rien. Aïe.", "Bouh toi-même !"],
    },
    Sheet {
        name: "Fortunée, la croupière",
        looks: adult(4, 1, 2, 0, 3, false),
        hat: Some(Hat::Visor),
        routine: &[(0.0, ("croupiere", 0.0, 0.0, 0.0), Stance::Stand), (0.64, ("estrade", 1.6, 7.8, PI), Stance::Stand)],
        idle: &[
            "Faites vos jeux ! Rouge, noir, pair, impair… ou votre numéro porte-bonheur, si vous êtes fou.",
            "Pas de boutons ? Une tomate fera l'affaire. Un képi, encore mieux. Je ne pose pas de questions.",
            "Le zéro, mon petit, c'est la maison. Et la maison, c'est moi.",
            "Les chances sont écrites sur les machines. Personne ne les lit. C'est écrit quand même.",
            "Un objet qui gagne revient avec un ami. Plus c'est osé, plus l'ami est beau.",
            "Ce qui se porte se garde pour toujours. Le reste, jusqu'à ce soir.",
            "Les machines, on leur parle doucement. On ne les secoue PAS.",
        ],
        angry: &[
            "On ne secoue pas les MACHINES !",
            "Sécurité ! … C'est moi, la sécurité !",
            "Interdit de casino jusqu'à… tout à l'heure !",
        ],
        hurt: &["Ma visière !", "Mauvais joueur !", "Ça, c'est retenu sur vos gains."],
    },
];

impl Who {
    pub fn sheet(self) -> &'static Sheet {
        &SHEETS[self as usize]
    }
    pub fn body(self) -> BodyId {
        FOLK + self as BodyId
    }
    pub fn name(self) -> &'static str {
        self.sheet().name
    }
    pub fn child(self) -> bool {
        self.sheet().looks.child
    }
    /// Ne quitte jamais sa place, et ne se fâche pas.
    pub(crate) fn rooted(self) -> bool {
        matches!(self, Who::Hermit | Who::Sage)
    }
    /// Part de la vitesse de course d'un enfant.
    fn legs(self) -> f32 {
        match self {
            Who::Gaston => 0.92,
            Who::Mayor | Who::Barnabe => 0.72,
            _ => 0.8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mood {
    Routine,
    /// Court après quelqu'un : depuis quand, vu pour la dernière fois quand et où.
    Chase {
        who: PlayerId,
        since: f32,
        seen: f32,
        last: Vec3,
    },
    /// Regarde quelque chose, jusqu'à cet instant.
    Look {
        at: Vec3,
        until: f32,
    },
    /// Sonné.
    Dizzy {
        until: f32,
    },
    /// Attendu quelque part : il y court, puis regarde par là.
    Duty {
        at: Vec3,
        to: Vec3,
        until: f32,
    },
}

pub struct Folk {
    pub who: Who,
    pub(crate) walker: Walker,
    pub(crate) hat: Option<Hat>,
    pub(crate) mood: Mood,
    /// Firmin dort jusqu'à midi passé, sauf si on l'aide.
    pub(crate) asleep: bool,
    body: RigidBodyHandle,
    hat_back: f32,
    /// Les étapes du chemin, la prochaine en dernier.
    path: Vec<Vec2>,
    goal: Vec2,
    replan: f32,
    stuck: f32,
    /// Le dernier endroit où il avançait encore.
    mark: Vec2,
    moving: bool,
    pose: Stance,
    /// Balaie du regard en attendant : vers où, et jusqu'à quand.
    wander: (f32, f32),
    /// Poussé par qui, et quand.
    pub(crate) pushed: Option<(PlayerId, f32)>,
    bashes: Vec<f32>,
    /// Ne parle pas avant cet instant, puis ne bavarde pas avant celui-là.
    hush: f32,
    chat: f32,
    throw_at: f32,
    line: usize,
    /// La poursuite déjà annoncée à tout le monde.
    told: Option<PlayerId>,
    /// Le bolide qu'il conduit : voir `circuit`.
    pub(crate) ride: Option<BodyId>,
}

impl Folk {
    pub(crate) fn info(&self) -> FolkInfo {
        FolkInfo { who: self.who, hat: self.hat, angry: self.chasing().is_some(), ride: self.ride }
    }
    /// Rien ne le fait bouger de là, ni les cris, ni les coups d'épaule.
    pub(crate) fn fixed(&self) -> bool {
        self.who.rooted() || self.ride.is_some()
    }
    pub(crate) fn stance(&self, now: f32) -> Stance {
        let w = &self.walker;
        if self.ride.is_some() {
            Stance::Drive
        } else if matches!(self.mood, Mood::Dizzy { until } if now < until) {
            Stance::Dizzy
        } else if w.swimming {
            Stance::Swim
        } else if w.climbing() {
            Stance::Climb
        } else if !w.grounded && w.air > 0.1 {
            Stance::Air
        } else if self.moving {
            Stance::Walk
        } else {
            self.pose
        }
    }
    pub(crate) fn pace(&self) -> f32 {
        flat(self.walker.vel).length() / RUN
    }
    pub(crate) fn chasing(&self) -> Option<PlayerId> {
        if let Mood::Chase { who, .. } = self.mood { Some(who) } else { None }
    }
}

/// Ce qu'un villageois décide pendant son tour, appliqué une fois tous passés.
enum Deed {
    Say(String),
    Catch(PlayerId),
    /// Abandonne ; vrai si l'enfant s'est caché.
    Lose(PlayerId, bool),
    Wet(PlayerId),
    Snow(Vec3),
    Twins(PlayerId),
}

impl Game {
    pub(crate) fn settle_folk(&mut self) {
        for f in std::mem::take(&mut self.folk) {
            self.scene.world.remove_body(f.body);
            if let Some(player) = f.told {
                self.tell(To::All, Event::Chased { player, by: f.who, on: false });
            }
        }
        for who in Who::ALL.iter().copied() {
            let (at, yaw, pose) = self.post(who, 0.06);
            let (body, _) = self.scene.world.insert(
                RigidBodyBuilder::kinematic_position_based().translation(at + Vec3::Y * 0.85),
                ColliderBuilder::capsule_y(0.5, 0.35).friction(0.2).collision_groups(body_groups(Group::GROUP_2, Group::GROUP_3)),
            );
            let chat = self.now + 5.0 + self.dice.next() * 20.0;
            self.folk.push(Folk {
                who,
                walker: Walker::new(at, yaw),
                hat: who.sheet().hat,
                mood: Mood::Routine,
                asleep: who == Who::Firmin,
                body,
                hat_back: 0.0,
                path: vec![],
                goal: flat(at),
                replan: 0.0,
                stuck: 0.0,
                mark: Vec2::ZERO,
                moving: false,
                pose,
                wander: (yaw, 0.0),
                pushed: None,
                bashes: vec![],
                hush: 0.0,
                chat,
                throw_at: 0.0,
                line: who as usize,
                told: None,
                ride: None,
            });
        }
    }

    /// Où ce villageois doit se trouver à cette heure, vers où il regarde, et ce qu'il y fait.
    pub(crate) fn post(&self, who: Who, phase: f32) -> (Vec3, f32, Stance) {
        let sheet = who.sheet();
        let step = sheet.routine.iter().rev().find(|r| phase >= r.0).unwrap_or(&sheet.routine[0]);
        let (name, x, z, more) = step.1;
        let spot = self.island.spot(name);
        let p = spot.local(x, 0.0, z);
        // Sur le ponton et l'estrade, on marche au-dessus du sol de l'île.
        let raised = matches!(name, "ponton" | "estrade" | "croupiere");
        let at = if raised {
            vec3(p.x, self.scene.floor(vec3(p.x, spot.at.y, p.z)).unwrap_or(spot.at.y), p.z)
        } else {
            self.on_ground(p.x, p.z)
        };
        (at, spot.yaw + more, step.2)
    }

    // ------------------------------------------------------------- les yeux

    /// Ce villageois voit-il ce joueur ? `wide` : il est aux aguets, et voit tout autour.
    fn sees(&self, f: &Folk, p: &Player, wide: bool) -> bool {
        if p.hidden || f.asleep || matches!(f.mood, Mood::Dizzy { .. }) || f.who.rooted() || p.info.fx == Some(Fx::Afar) {
            return false;
        }
        let eye = f.walker.at + Vec3::Y * 1.45;
        let gap = p.chest() - eye;
        let d = gap.length();
        let sneaky = p.stance == Stance::Sneak;
        let range = if wide {
            26.0
        } else if sneaky {
            8.0
        } else {
            16.0
        };
        if d > range {
            return false;
        }
        let ahead = vec3(f.walker.yaw.sin(), 0.0, f.walker.yaw.cos());
        let near = if sneaky { 1.4 } else { 3.0 };
        if !wide && d > near && ahead.dot(gap / d) < 0.62 {
            return false;
        }
        d < 0.6 || self.scene.ray_with(eye, gap / d, d - 0.4, QueryFilter::only_fixed()).is_none()
    }

    /// Un adulte voit-il ce joueur en ce moment ? `at` : là où la bêtise se passe, qui peut être ailleurs.
    pub fn anyone_watching(&self, id: PlayerId, at: Vec3) -> bool {
        let Some(p) = self.player(id) else { return false };
        self.folk.iter().any(|f| !f.who.child() && (p.at.distance(at) < 12.0 || f.walker.at.distance(at) < 16.0) && self.sees(f, p, false))
    }

    /// La bêtise se remarque : le garde et la personne lésée courent, les autres commentent.
    /// `sure` : la personne lésée s'en aperçoit forcément.
    pub(crate) fn alarm(&mut self, id: PlayerId, owner: Option<Who>, sure: bool) {
        const OH: [&str; 7] = [
            "Oh !",
            "Non mais je rêve !",
            "Ah, ces enfants…",
            "Je n'ai rien vu. Mais je l'ai vu.",
            "Quel toupet !",
            "Oh là là…",
            "Ça va barder.",
        ];
        const YEAH: [&str; 4] = ["Trop fort !", "Encore !", "Moi aussi je veux le faire !", "La classe !"];
        let now = self.now;
        let Some(p) = self.player(id).filter(|p| now > p.grace) else { return };
        let at = p.at;
        let sees: Vec<bool> = self.folk.iter().map(|f| self.sees(f, p, false)).collect();
        let (mut lines, mut started) = (vec![], 0);
        for (f, sees) in self.folk.iter_mut().zip(sees) {
            let mine = owner == Some(f.who);
            if !(sees || mine && sure) || f.asleep || matches!(f.mood, Mood::Dizzy { .. }) || f.fixed() {
                continue;
            }
            if (mine || f.who == Who::Gaston && owner.is_some()) && !f.who.child() {
                if f.chasing() != Some(id) {
                    started += 1;
                    f.mood = Mood::Chase { who: id, since: now, seen: now, last: at };
                    (f.replan, f.hush) = (0.0, now + 4.0);
                    let s = f.who.sheet().angry;
                    lines.push((f.who, s[f.line % s.len()]));
                    f.line += 1;
                }
            } else if f.chasing().is_none() {
                f.mood = Mood::Look { at, until: now + 2.5 };
                if now > f.hush {
                    f.hush = now + 7.0;
                    lines.push((f.who, if f.who.child() { YEAH[f.line % 4] } else { OH[f.line % 7] }));
                    f.line += 1;
                }
            }
        }
        for (who, line) in lines {
            self.say(who.body(), line);
        }
        if let Some(p) = self.player_mut(id) {
            p.tally.chased += started;
        }
    }

    /// Annonce les poursuites qui commencent et celles qui s'arrêtent, quelle qu'en soit la raison.
    fn announce(&mut self) {
        let mut news = vec![];
        for f in &mut self.folk {
            let now = f.chasing();
            if now != f.told {
                news.extend(f.told.map(|player| Event::Chased { player, by: f.who, on: false }));
                news.extend(now.map(|player| Event::Chased { player, by: f.who, on: true }));
                f.told = now;
            }
        }
        for e in news {
            self.tell(To::All, e);
        }
    }

    /// Caché dans un buisson ou sous une caisse, sans bouger ou presque.
    fn hide(&mut self) {
        let mut boxed = vec![];
        for k in 0..self.players.len() {
            let p = &self.players[k];
            let low = matches!(p.stance, Stance::Sneak | Stance::Sit) || (p.stance == Stance::Stand && p.pace < 0.05);
            let under = p.info.hat == Some(Hat::Crate) && p.pace < 0.1;
            let bush =
                low && p.pace < 0.55 && self.bushes.iter().any(|b| flat(*b).distance(flat(p.at)) < 1.15 && (b.y - p.at.y).abs() < 1.5);
            if under && self.folk.iter().any(|f| f.chasing() == Some(p.info.id) || !f.who.rooted() && f.walker.at.distance(p.at) < 6.0) {
                boxed.push(p.info.id);
            }
            let hidden = p.info.online && (bush || under);
            let p = &mut self.players[k];
            p.hidden = hidden;
            if hidden {
                p.tally.hidden += STEP;
            }
        }
        for id in boxed {
            self.wink(id, secret::CRATE_HIDE);
        }
    }

    // ----------------------------------------------------------- les jambes

    pub(crate) fn mind_folk(&mut self) {
        self.hide();
        let mut folk = std::mem::take(&mut self.folk);
        let mut deeds = vec![];
        for (k, f) in folk.iter_mut().enumerate() {
            let from = deeds.len();
            if f.ride.is_none() {
                self.mind_one(f, &mut deeds);
            }
            for d in &mut deeds[from..] {
                d.0 = k;
            }
            if let Some(b) = self.scene.world.bodies.get_mut(f.body) {
                phys::carry(b, f.walker.at + Vec3::Y * 0.85);
            }
        }
        self.folk = folk;
        for (k, deed) in deeds {
            let who = self.folk[k].who;
            match deed {
                Deed::Say(text) => self.say(who.body(), text),
                Deed::Catch(id) => self.caught(k, id),
                Deed::Lose(id, hidden) => {
                    self.say(who.body(), if hidden { "Mais… où est passé ce petit monstre ?" } else { "Pfff… pfff… On se reverra !" });
                    if hidden {
                        let at = self.player(id).map_or(Vec3::ZERO, |p| p.at);
                        self.crime(id, Prank::HideAndEscape, at);
                    }
                }
                Deed::Wet(by) => {
                    let at = self.folk[k].walker.at;
                    self.say(who.body(), "Glou… glou… À L'AIDE ! Ah, non, j'ai pied.");
                    self.crime(by, Prank::PushIntoWater, at);
                }
                Deed::Snow(vel) => {
                    let from = self.folk[k].walker.at + Vec3::Y * 1.1;
                    self.shoot(who.body(), Shot::Snow, from, vel);
                }
                Deed::Twins(id) => self.wink(id, secret::TWINS),
            }
        }
        self.announce();
        self.bump_folk();
    }

    fn mind_one(&mut self, f: &mut Folk, deeds: &mut Vec<(usize, Deed)>) {
        let now = self.now;
        let day = self.scoring();
        // En attendant le départ, chacun est à son poste du matin.
        let hour = if self.stage == Stage::Lobby { 0.08 } else { self.phase };
        let (post, post_yaw, post_stance) = self.post(f.who, hour);
        let mut does = |d: Deed| deeds.push((0, d));
        if f.hat.is_none() && f.hat_back > 0.0 && now > f.hat_back {
            (f.hat, f.hat_back) = (f.who.sheet().hat, 0.0);
        }
        if f.asleep && hour > 0.54 {
            f.asleep = false;
        }
        let here = f.walker.at;
        // Où aller, à quelle allure, et vers quoi se tourner une fois arrivé.
        let (mut goal, mut speed, mut run, mut face, mut still) = (flat(post), 0.62, false, post_yaw, false);
        f.pose = if !f.asleep && post_stance == Stance::Lie { Stance::Sit } else { post_stance };
        match f.mood {
            Mood::Dizzy { until } => {
                still = true;
                if now > until {
                    f.mood = Mood::Routine;
                }
            }
            Mood::Look { at, until } => {
                still = f.walker.grounded;
                face = facing(flat(here), flat(at));
                f.pose = Stance::Stand;
                if now > until {
                    f.mood = Mood::Routine;
                }
            }
            Mood::Duty { at, to, until } => {
                (goal, speed, run) = (flat(at), f.who.legs(), true);
                (face, f.pose) = (facing(flat(here), flat(to)), Stance::Stand);
                if now > until {
                    f.mood = Mood::Routine;
                }
            }
            Mood::Chase { who, since, mut seen, mut last } => {
                (run, speed) = (true, f.who.legs());
                match self.player(who).filter(|p| p.info.online) {
                    None => f.mood = Mood::Routine,
                    Some(p) => {
                        let d = p.at.distance(here);
                        if self.sees(f, p, true) {
                            (seen, last) = (now, p.at);
                        }
                        f.mood = Mood::Chase { who, since, seen, last };
                        let away = p.info.by.is_some() || p.at.y < world::island::DEEP || p.info.fx == Some(Fx::Afar);
                        let hidden = p.hidden && now - seen > 1.8;
                        // La surprise laisse le temps de détaler, ou de recommencer.
                        let startled = now - since < 1.1;
                        if d < 1.35 && now > p.grace && !away && !p.hidden && !startled {
                            does(Deed::Catch(who));
                            f.mood = Mood::Look { at: p.at, until: now + 2.2 };
                        } else if hidden || now - seen > 6.0 || now - since > 38.0 || d > 34.0 || now < p.grace {
                            does(Deed::Lose(who, hidden));
                            f.mood = Mood::Look { at: last, until: now + 2.0 };
                        }
                        face = facing(flat(here), flat(last));
                        goal = flat(if startled { here } else { last });
                    }
                }
            }
            Mood::Routine => {
                // Les deux enfants du village se battent dans la neige avec qui vient.
                if f.who.child() && self.island.snow_at(here.x, here.z) > 0.35 && now > f.throw_at {
                    f.throw_at = now + 1.5 + self.dice.next() * 1.8;
                    let prey = self.players.iter().filter(|p| p.info.online && !p.hidden && self.island.snow_at(p.at.x, p.at.z) > 0.35);
                    let prey =
                        prey.map(|p| (p.at.distance(here), p)).filter(|p| p.0 < 15.0 && p.0 > 1.5).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((d, p)) = prey {
                        // Vise où il sera, plus ou moins.
                        let t = d / 17.0;
                        let miss = vec3(self.dice.range(-1.0, 1.0), 0.0, self.dice.range(-1.0, 1.0)) * d * 0.09;
                        let gap = p.chest() + p.vel * t * 0.7 + miss - (here + Vec3::Y * 1.1);
                        f.walker.yaw = gap.x.atan2(gap.z);
                        does(Deed::Snow(vec3(gap.x / t, gap.y / t + Shot::Snow.fall() * t * 0.5, gap.z / t)));
                    }
                }
                if f.who == Who::Lulu && hour > 0.6 && here.distance(post) < 1.5 {
                    for p in self.players.iter().filter(|p| p.at.distance(here) < 5.0) {
                        does(Deed::Twins(p.info.id));
                    }
                }
                let speaking = f.who == Who::Mayor && day && (SPEECH.0..SPEECH.1).contains(&self.phase) && here.distance(post) < 2.0;
                if f.asleep {
                    if now > f.chat {
                        f.chat = now + 5.0;
                        self.tell(To::All, Event::Snore { at: here.to_array() });
                    }
                } else if speaking {
                    if !self.speech_broken && now > f.chat {
                        does(Deed::Say(TALK[f.line % TALK.len()].into()));
                        f.line += 1;
                        f.chat = now + 5.5;
                    }
                } else if now > f.chat && !matches!(self.stage, Stage::Ceremony(_)) {
                    // Une phrase en l'air quand un enfant passe.
                    f.chat = now + 22.0 + self.dice.next() * 26.0;
                    if !f.moving && self.players.iter().any(|p| p.info.online && p.at.distance(here) < 9.0) {
                        let s = f.who.sheet().idle;
                        does(Deed::Say(s[self.dice.index(s.len())].into()));
                    }
                }
            }
        }
        if f.walker.swimming
            && let Some((by, when)) = f.pushed.take()
            && now - when < 5.0
        {
            does(Deed::Wet(by));
            (f.mood, f.asleep) = (Mood::Routine, false);
        }
        // De la musique tout près de son poste ? Il plante tout là et vient danser.
        let bored = f.mood == Mood::Routine && !f.asleep && !f.who.rooted() && matches!(f.pose, Stance::Stand | Stance::Sit);
        let busy = f.who == Who::Mayor && day && (SPEECH.0..SPEECH.1).contains(&self.phase);
        if let Some(at) = self.music().filter(|at| bored && !busy && at.distance(post) < radio::EARS) {
            goal = flat(at) + Vec2::from_angle(f.who.body() as f32 * 2.4) * 2.6;
            face = facing(flat(here), flat(at));
            if here.distance(at) < radio::FLOOR {
                f.pose = Stance::Dance;
            }
        }
        // Le chemin.
        let gap = goal.distance(flat(here));
        let mut dir = Vec2::ZERO;
        if !still && !f.asleep && gap > if run { 0.9 } else { 0.35 } {
            if (f.goal.distance(goal) > 1.2 || f.path.is_empty()) && now > f.replan {
                f.goal = goal;
                f.replan = now + if run { 0.6 } else { 2.5 };
                f.path = self.roads.path(flat(here), goal).unwrap_or_default();
                f.path.reverse();
            }
            while f.path.last().is_some_and(|p| p.distance(flat(here)) < 0.7) {
                f.path.pop();
            }
            // Tout près, on va droit au but.
            let direct = run && gap < 7.0 || gap < 1.5;
            let next = if direct { goal } else { f.path.last().copied().unwrap_or(flat(here)) };
            dir = (next - flat(here)).normalize_or_zero();
        }
        f.moving = dir != Vec2::ZERO;
        // Au large ou sur un rocher, aucun chemin ne mène nulle part.
        let lost = !f.moving && !still && !f.asleep && gap > 3.0;
        let mut jump = false;
        if f.moving {
            // Contre un rebord, la vitesse s'affole : seul le chemin parcouru dit si l'on avance.
            if flat(here).distance(f.mark) > 0.5 {
                (f.mark, f.stuck) = (flat(here), 0.0);
            }
            f.stuck += STEP;
            jump = f.stuck > 0.7 && (f.stuck * 4.0).fract() < 0.1;
            if f.stuck > 3.0 {
                f.path.clear();
            }
        } else {
            f.stuck = if lost { f.stuck + STEP } else { 0.0 };
            if f.pose == Stance::Stand && f.mood == Mood::Routine && !f.who.rooted() {
                // Regarde de temps en temps ailleurs : c'est là qu'il faut en profiter.
                if now > f.wander.1 {
                    f.wander = (post_yaw + (self.dice.next() - 0.5) * 3.4, now + 2.5 + self.dice.next() * 4.0);
                }
                face = f.wander.0;
            }
            f.walker.yaw = turn(f.walker.yaw, face, 1.0 - (-6.0 * STEP).exp());
        }
        if f.stuck > 6.0 && !self.players.iter().any(|p| p.info.online && p.at.distance(here) < 16.0) {
            // Personne ne regarde : il se retrouve là où il allait.
            f.walker = Walker::new(post, post_yaw);
            f.stuck = 0.0;
        }
        let idle = !f.moving && f.walker.grounded && f.walker.vel.length() < 1.2 && !f.walker.swimming && !f.walker.climbing();
        if !idle {
            let intent = Intent { dir, run, jump, held: jump, glide: false, speed, ..Intent::default() };
            f.walker.step(&self.scene, &self.island, intent, QueryFilter::only_fixed(), STEP, &mut vec![]);
        }
    }

    // ------------------------------------------------------ ce qu'on leur fait

    /// Attrapé par le fond de culotte.
    fn caught(&mut self, k: usize, id: PlayerId) {
        const GOT: [&str; 5] = [
            "Je te tiens, garnement !",
            "Ha ! Et maintenant, on range !",
            "Tu me copieras cent fois : « Je suis un ange. »",
            "File ! Et que je ne t'y reprenne plus !",
            "Confisqué !",
        ];
        let now = self.now;
        let who = self.folk[k].who;
        let Some((held, hat)) = self.player(id).map(|p| (p.info.hold, p.info.hat)) else { return };
        self.let_go(id);
        if let Some(h) = held {
            self.vanish(h, 4.0);
        }
        // Les couvre-chefs volés retournent à leur propriétaire.
        for (stolen, owner) in [(Hat::TopHat, Who::Mayor), (Hat::Kepi, Who::Gaston)] {
            if hat == Some(stolen) {
                let f = &mut self.folk[owner as usize];
                (f.hat, f.hat_back) = (Some(stolen), 0.0);
                if let Some(p) = self.player_mut(id) {
                    p.bare();
                }
            }
        }
        for f in &mut self.folk {
            if f.chasing() == Some(id) {
                f.mood = Mood::Routine;
            }
        }
        let (at, yaw) = (self.folk[k].walker.at, self.folk[k].walker.yaw);
        let scoring = self.scoring();
        if let Some(p) = self.player_mut(id) {
            p.grace = now + 9.0;
            p.tally.caught += 1;
            if scoring {
                p.info.score = p.info.score.saturating_sub(30);
            }
        }
        self.tell(To::All, Event::Caught { player: id, by: who });
        if who == Who::Groseille {
            // Il sort d'où, ce marteau ?
            self.say(who.body(), "Et VOILÀ pour les gourmands !");
            self.fling(id, vec3(yaw.sin() * 11.0, 14.0, yaw.cos() * 11.0), 1.2, None);
            self.tell(To::All, Event::Thud { at: at.to_array(), force: 1.0 });
            self.wink(id, secret::HAMMER);
        } else {
            let line = GOT[self.dice.index(GOT.len())];
            self.say(who.body(), line);
            self.stun(id, 2.0);
        }
    }

    pub(crate) fn stun(&mut self, id: PlayerId, seconds: f32) {
        let until = self.now + seconds;
        if let Some(p) = self.player_mut(id) {
            p.stun = p.stun.max(until);
        }
        self.tell(To::All, Event::Stun { player: id, seconds });
    }

    /// Reprend ses esprits avant l'heure.
    pub(crate) fn wake(&mut self, id: PlayerId) {
        let now = self.now;
        if let Some(p) = self.player_mut(id).filter(|p| p.stun > now) {
            p.stun = 0.0;
            self.tell(To::All, Event::Stun { player: id, seconds: 0.0 });
        }
    }

    /// Projette un villageois.
    pub(crate) fn shove(&mut self, k: usize, by: PlayerId, vel: Vec3, loose: f32) {
        let now = self.now;
        let f = &mut self.folk[k];
        if f.fixed() {
            return;
        }
        f.walker.launch(vel, loose);
        f.pushed = Some((by, now));
        f.path.clear();
        self.wake_if(k, by);
    }

    fn wake_if(&mut self, k: usize, by: PlayerId) {
        if !self.folk[k].asleep {
            return;
        }
        let at = self.folk[k].walker.at;
        self.folk[k].asleep = false;
        self.folk[k].mood = Mood::Look { at: at + Vec3::Z, until: self.now + 2.0 };
        self.say(FOLK + k as BodyId, "HEIN ? QUOI ? LA BALEINE ?!");
        self.crime(by, Prank::WakeFirmin, at);
    }

    /// Un gros bruit : réveille, interrompt.
    pub(crate) fn racket(&mut self, by: PlayerId, at: Vec3) {
        self.spook(at, 9.0);
        if self.folk[Who::Firmin as usize].walker.at.distance(at) < 16.0 {
            self.wake_if(Who::Firmin as usize, by);
        }
        let mayor = self.folk[Who::Mayor as usize].walker.at;
        let speaking = self.scoring()
            && !self.speech_broken
            && (SPEECH.0..SPEECH.1).contains(&self.phase)
            && mayor.distance(self.island.spot("estrade").at) < 3.0;
        if speaking && mayor.distance(at) < 38.0 {
            self.speech_broken = true;
            self.say(Who::Mayor.body(), "MAIS ENFIN ! Mon discours ! Il restait vingt-huit points !");
            for (k, (who, text)) in
                [(Who::Barnabe, "Ouf !"), (Who::Rosalie, "Merci !"), (Who::Groseille, "Vive le vacarme !")].into_iter().enumerate()
            {
                self.soon(1.2 + k as f32 * 0.6, Later::Say { who: who.body(), text: text.into() });
            }
            self.crime(by, Prank::MayorSpeech, at);
        }
    }

    pub(crate) fn ouch(&mut self, k: usize) {
        let who = self.folk[k].who;
        let hurt = who.sheet().hurt;
        let line = hurt[self.dice.index(hurt.len())];
        self.say(who.body(), line);
    }

    /// Un objet lancé touche un villageois.
    pub(crate) fn folk_hit(&mut self, k: usize, by: PlayerId, item: Item, vel: Vec3) {
        let who = self.folk[k].who;
        self.shove(k, by, vel * if item.squashy() { 0.5 } else { 1.0 }, 0.25);
        let at = self.folk[k].walker.at;
        self.ouch(k);
        if item == Item::Tomato {
            if who == Who::Mayor {
                self.crime(by, Prank::TomatoMayor, at);
            }
            self.tomato_on(by, at);
        }
        self.alarm(by, Some(who), true);
    }

    /// Un coup de poing.
    pub(crate) fn bash_folk(&mut self, k: usize, by: PlayerId, dir: Vec2) {
        let now = self.now;
        let who = self.folk[k].who;
        self.shove(k, by, vec3(dir.x * 6.0, 3.6, dir.y * 6.0), 0.3);
        let f = &mut self.folk[k];
        f.bashes.retain(|t| now - t < 4.0);
        f.bashes.push(now);
        let at = f.walker.at;
        if f.bashes.len() >= 3 {
            f.bashes.clear();
            f.mood = Mood::Dizzy { until: now + 3.0 };
            self.tell(To::All, Event::Ko { id: who.body() });
            self.crime(by, Prank::KnockOut, at);
            return;
        }
        self.ouch(k);
        self.alarm(by, Some(who), true);
        if let Mood::Chase { since, .. } = &mut self.folk[k].mood {
            *since = now;
        }
    }

    /// Chipe un chapeau directement sur la tête.
    pub(crate) fn snatch(&mut self, id: PlayerId, k: usize) {
        let who = self.folk[k].who;
        let Some((hat, item)) = self.folk[k].hat.and_then(|h| Some((h, h.as_item()?))) else { return };
        let at = self.folk[k].walker.at;
        (self.folk[k].hat, self.folk[k].hat_back) = (None, self.now + 100.0);
        let prop = self.spawn_fleeting(item, at + Vec3::Y * 1.6, 0.0);
        self.take(id, prop);
        if let Some(p) = self.player_mut(id) {
            p.tally.hats += 1;
        }
        self.crime(id, if hat == Hat::Kepi { Prank::StealKepi } else { Prank::MayorHat }, at);
        self.alarm(id, Some(who), true);
    }

    /// Dit bonjour. Certains ont mieux à proposer.
    pub(crate) fn talk(&mut self, id: PlayerId, k: usize) {
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        p.tally.talks += 1;
        let at = p.at;
        let f = &mut self.folk[k];
        let who = f.who;
        if f.asleep {
            self.say(who.body(), "Rrrrr… zzzz… la baleine… zzzz…");
            return;
        }
        if matches!(f.mood, Mood::Chase { .. } | Mood::Dizzy { .. }) {
            return;
        }
        if matches!(f.mood, Mood::Duty { .. }) {
            return self.say(who.body(), "Chut ! Je compte.");
        }
        f.mood = Mood::Look { at, until: now + 4.5 };
        (f.hush, f.chat, f.line) = (now + 6.0, now + 25.0, f.line + 1);
        let (line, idle) = (f.line, who.sheet().idle);
        if self.show_dot(id, who) {
            return;
        }
        match who {
            Who::Celestine | Who::Sage => {
                let sage = who == Who::Sage;
                if sage {
                    self.wink(id, secret::FORT);
                }
                // Le temps d'en trouver une autre : on ne vit pas de devinettes.
                let Some(rest) = self.player_mut(id).map(|p| &mut p.riddled[usize::from(sage)]) else { return };
                let wait = (*rest - now).ceil() as u32;
                if wait > 1 {
                    let text = if sage {
                        format!("Patience, moustique ! Mon grimoire a besoin de {wait} secondes.")
                    } else {
                        format!("Laisse-moi en trouver une autre. Reviens dans {wait} secondes.")
                    };
                    return self.say(who.body(), text);
                }
                *rest = now + 50.0;
                self.riddle_for(id, if sage { Topic::Sage } else { Topic::Celestine });
            }
            Who::Zephyrin => self.show_hats(id),
            Who::Fortunee => self.welcome(id, line),
            Who::Hermit => {
                let new = self.player(id).is_some_and(|p| p.info.secrets & (1 << secret::HERMIT) == 0);
                self.say(who.body(), if new { idle[0] } else { idle[line % idle.len()] });
                self.wink(id, secret::HERMIT);
                let empty = self.player(id).is_some_and(|p| p.info.hold.is_none());
                if empty && !self.props.iter().any(|p| p.fleeting && p.there() && p.item == Item::Shovel) {
                    let shovel = self.spawn_fleeting(Item::Shovel, at + Vec3::Y, 0.0);
                    self.take(id, shovel);
                }
            }
            Who::Basile => {
                let left = (self.next_flash - now).max(0.0);
                let text = match () {
                    _ if self.flash.is_some() => "OYEZ ! C'est maintenant ! Lis en haut de ton écran et COURS !".into(),
                    _ if self.time_for_flash() && left < 90.0 => {
                        format!("OYEZ ! Prochain défi dans {} secondes. Reste dans le coin !", left as u32 + 2)
                    }
                    _ => idle[0].to_string(),
                };
                self.say(who.body(), text);
            }
            _ => {
                if self.player(id).is_some_and(|p| p.info.fx == Some(Fx::Starry)) {
                    return self.say(who.body(), "Tu as des étoiles dans les yeux. Non, vraiment. Là… et là.");
                }
                if who == Who::Odile && self.scene(Egg::Monolith).is_some() {
                    return self.say(who.body(), "Mes poules ? Montées là-haut voir le lever du soleil. Elles en reviennent… instruites.");
                }
                // Une fois sur trois, un ragot : l'indice d'une bêtise qui reste à faire.
                let todo: Vec<_> = PRANKS.iter().filter(|e| !self.has(id, e.prank)).map(|e| e.hint).collect();
                if line % 3 == 2 && !todo.is_empty() && self.scoring() {
                    let hint = *self.dice.pick(&todo);
                    self.say(who.body(), format!("On raconte des choses… {hint}"));
                } else {
                    self.say(who.body(), idle[line % idle.len()]);
                }
            }
        }
    }

    /// Une épaule qui passe un peu trop près.
    fn bump_folk(&mut self) {
        const OI: [&str; 5] =
            ["Hé ! On regarde devant soi !", "Ça roule à droite, ici !", "Doucement !", "Oups ! … Oups TOI-même !", "Mes pieds !"];
        let now = self.now;
        let mut hits = vec![];
        for p in self.players.iter().filter(|p| p.info.online && p.info.by.is_none() && flat(p.vel).length() > 5.0) {
            let dir = flat(p.vel).normalize();
            for (k, f) in self.folk.iter().enumerate() {
                let gap = flat(f.walker.at) - flat(p.at);
                let recent = f.pushed.is_some_and(|x| now - x.1 < 1.0);
                if f.ride.is_none()
                    && gap.length() < 0.95
                    && (f.walker.at.y - p.at.y).abs() < 1.2
                    && !recent
                    && gap.normalize_or_zero().dot(dir) > 0.3
                    && f.chasing() != Some(p.info.id)
                {
                    hits.push((k, p.info.id, dir));
                }
            }
        }
        for (k, id, dir) in hits {
            self.shove(k, id, vec3(dir.x * 6.5, 3.0, dir.y * 6.5), 0.35);
            let (who, at) = (self.folk[k].who, self.folk[k].walker.at);
            self.tell(To::All, Event::Thud { at: at.to_array(), force: 0.3 });
            if now > self.folk[k].hush {
                self.folk[k].hush = now + 5.0;
                let line = OI[self.dice.index(OI.len())];
                self.say(who.body(), line);
            }
        }
    }

    /// Emmène un villageois quelque part, tout de suite.
    pub(crate) fn bring(&mut self, who: Who, at: Vec3, yaw: f32) {
        let f = &mut self.folk[who as usize];
        f.walker = Walker::new(at, yaw);
        (f.mood, f.asleep, f.ride) = (Mood::Routine, false, None);
        f.path.clear();
    }

    /// Lance quelque chose tout droit.
    pub(crate) fn shoot(&mut self, by: BodyId, shot: Shot, from: Vec3, vel: Vec3) {
        let id = self.next_shot;
        self.next_shot = self.next_shot.wrapping_add(1);
        self.shots.push(Flying { id, shot, by, at: from, vel, until: self.now + shot.life() });
        self.tell(To::All, Event::Shot { id, by, shot, from: from.to_array(), vel: vel.to_array() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn someone_lost_at_sea_comes_home() {
        let mut g = Game::new(Arc::new(world::Island::new()), 3);
        g.start(15);
        g.step();
        let k = Who::Rosalie as usize;
        g.folk[k].walker = Walker::new(vec3(0.0, -0.5, 170.0), 0.0);
        for _ in 0..(20.0 / STEP) as usize {
            g.step();
        }
        let (home, at) = (g.post(Who::Rosalie, g.phase).0, g.folk[k].walker.at);
        assert!(at.distance(home) < 3.0, "toujours en {at:?}, loin de {home:?}");
    }

    #[test]
    fn an_endless_game_starts_a_new_day() {
        let mut g = Game::new(Arc::new(world::Island::new()), 3);
        g.start(0);
        (g.phase, g.ufo_done, g.speech_broken) = (0.99999, true, true);
        g.folk[Who::Firmin as usize].asleep = false;
        for _ in 0..4 {
            g.step();
        }
        assert!(g.phase < 0.01 && !g.ufo_done && !g.speech_broken && g.folk[Who::Firmin as usize].asleep);
    }
}
