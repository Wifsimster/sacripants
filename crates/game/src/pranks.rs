//! Le carnet : la liste des bêtises, avec leur titre, leur indice et ce qu'elles rapportent.

use serde::{Deserialize, Serialize};

/// Le numéro d'une bêtise dans le carnet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Prank {
    StealPie,
    EatPie,
    MayorHat,
    HatOnSheep,
    HatOnStatue,
    HatOnScarecrow,
    Moustache,
    RingBell,
    FreeSheep,
    SheepInFountain,
    SheepOnStage,
    RideSheep,
    HenGlide,
    LighthouseDive,
    UntieBoat,
    WakeFirmin,
    PushIntoWater,
    FishInFountain,
    StealUnderpants,
    WearUnderpants,
    TomatoMayor,
    TomatoRain,
    RollCheese,
    FlyingPumpkin,
    GnomeTravels,
    HumanCannon,
    SheepCannon,
    KnockKnock,
    StealKepi,
    HideAndEscape,
    EarlyFireworks,
    Well,
    GiantSneeze,
    GooseHat,
    CrateTower,
    ColdShower,
    StallThief,
    MayorSpeech,
    MarketDay,
    PushFriend,
    SnowInVillage,
    SwingJump,
    SledPlunge,
    ThrowFriend,
    KnockOut,
    Snowman,
    HookHat,
    HookFriend,
    FishSlap,
    MayorFish,
    Glutton,
    BlockParty,
    HitAndRun,
    Tandem,
    Plunge,
    JoyRide,
    AllIn,
    LuckyNumber,
    Jackpot,
    Tilt,
    StolenBet,
    CatDidIt,
}

pub struct Entry {
    pub prank: Prank,
    pub title: &'static str,
    pub hint: &'static str,
    pub points: u32,
    /// Ne s'annonce pas dans le carnet tant qu'elle n'est pas faite.
    pub secret: bool,
}

const fn e(prank: Prank, points: u32, title: &'static str, hint: &'static str) -> Entry {
    Entry { prank, title, hint, points, secret: false }
}
const fn hidden(prank: Prank, points: u32, title: &'static str, hint: &'static str) -> Entry {
    Entry { prank, title, hint, points, secret: true }
}

/// Dans l'ordre de `Prank`.
pub const PRANKS: [Entry; 62] = [
    e(Prank::StealPie, 200, "Goûter avant l'heure", "La tarte de Mamie Groseille refroidit devant chez elle."),
    e(Prank::EatPie, 100, "Pas une miette", "Une tarte, ça se mange."),
    e(Prank::MayorHat, 200, "Chapeau bas", "Le maire tient beaucoup à son haut-de-forme."),
    e(Prank::HatOnSheep, 200, "Monsieur le Mouton", "Un chapeau irait bien à un mouton."),
    e(Prank::HatOnStatue, 150, "Statue à la mode", "Les fondateurs du village ont la tête froide."),
    e(Prank::HatOnScarecrow, 150, "Épouvantable élégance", "L'épouvantail du potager manque d'allure."),
    e(Prank::Moustache, 100, "Moustache d'artiste", "La statue de la place mérite une touche personnelle."),
    e(Prank::RingBell, 100, "Midi à quatorze heures", "La corde de la cloche pend, juste là."),
    e(Prank::FreeSheep, 200, "Liberté !", "L'enclos d'Odile a un portail. Trois moutons dehors suffiront."),
    e(Prank::SheepInFountain, 300, "Bain de laine", "Un mouton, ça se lave. Où trouver de l'eau, sur la place ?"),
    e(Prank::SheepOnStage, 250, "Bête de scène", "L'estrade attend son artiste à quatre pattes."),
    e(Prank::RideSheep, 150, "Hue, mouton !", "Monter à mouton, au moins cinq secondes."),
    e(Prank::HenGlide, 150, "Vol de poule", "Une poule, un toit, et trois secondes de vol."),
    e(Prank::LighthouseDive, 250, "Le grand plongeon", "Du haut du phare jusque dans la mer."),
    e(Prank::UntieBoat, 200, "Larguez les amarres", "La barque de Firmin n'est tenue que par un nœud."),
    e(Prank::WakeFirmin, 150, "Cocorico", "Firmin dort sur le ponton. Il suffirait d'un peu de bruit."),
    e(Prank::PushIntoWater, 200, "À l'eau !", "Un villageois au bord de l'eau, un bon coup de poing…"),
    e(Prank::FishInFountain, 200, "Poisson d'eau douce", "La fontaine est jolie, mais on doit s'y sentir seul."),
    e(Prank::StealUnderpants, 100, "Culotte au vent", "Le linge sèche entre les maisons."),
    e(Prank::WearUnderpants, 100, "Haute couture", "Une culotte se porte aussi sur la tête."),
    e(Prank::TomatoMayor, 200, "Critique gastronomique", "Dire au maire ce qu'on pense, avec une tomate."),
    e(Prank::TomatoRain, 200, "Tireur du potager", "Toucher cinq fois quelqu'un avec une tomate."),
    e(Prank::RollCheese, 250, "La roue tourne", "Une meule de fromage dévale très bien les pentes."),
    e(Prank::FlyingPumpkin, 200, "Courge volante", "Lâcher une citrouille d'au moins douze mètres de haut."),
    e(Prank::GnomeTravels, 250, "Le nain voyageur", "Emmener un nain de jardin loin, très loin de chez lui."),
    e(Prank::HumanCannon, 200, "Homme-canon", "Le vieux fort a encore un canon, et de la poudre."),
    e(Prank::SheepCannon, 300, "Mouton volant", "Le canon accepte tous les volontaires, même laineux."),
    e(Prank::KnockKnock, 150, "Toc toc toc", "Frapper à trois portes et ne pas être là quand on ouvre."),
    e(Prank::StealKepi, 250, "Hors la loi", "Le képi de Gaston, le garde champêtre."),
    e(Prank::HideAndEscape, 200, "Ni vu ni connu", "Semer quelqu'un en se cachant dans un buisson."),
    e(Prank::EarlyFireworks, 250, "Bouquet anticipé", "Les fusées de la fête sont rangées derrière l'estrade."),
    e(Prank::Well, 100, "Merci, le puits", "Que devient ce qu'on jette au fond du puits ?"),
    hidden(Prank::GiantSneeze, 300, "Atchoum !", "Il ne faut pas réveiller la colline qui ronfle."),
    hidden(Prank::GooseHat, 200, "Le chapeau de l'oie", "L'oie du lac est plus sacripante que vous."),
    e(Prank::CrateTower, 200, "Architecte", "Empiler trois caisses l'une sur l'autre."),
    e(Prank::ColdShower, 150, "Douche froide", "Le feu du campement craint les seaux."),
    e(Prank::StallThief, 150, "La main dans le sac", "Chiper cinq choses sur les étals du marché."),
    e(Prank::MayorSpeech, 250, "Discours écourté", "Interrompre le maire en plein discours, vers midi, avec beaucoup de bruit."),
    hidden(Prank::MarketDay, 200, "Jour de marché", "Entasser quatre bêtes ou objets volés sur l'estrade."),
    e(Prank::PushFriend, 100, "Plouf amical", "Envoyer un autre sacripant à l'eau (à plusieurs)."),
    e(Prank::SnowInVillage, 250, "Neige en été", "Il neige au col. On pourrait en rapporter au village, en boules."),
    e(Prank::SwingJump, 150, "Saut de balançoire", "Sauter en plein élan, et retomber à plus de six mètres."),
    e(Prank::SledPlunge, 150, "Descente infernale", "La piste de luge finit dans la mer. Exprès."),
    e(Prank::ThrowFriend, 150, "Lancer de copain", "Un autre sacripant, ça se porte à bout de bras. Et ça se lance (à plusieurs)."),
    e(Prank::KnockOut, 150, "Par K.-O.", "Trois coups de poing bien sentis."),
    e(Prank::Snowman, 200, "Bonhomme malgré lui", "Cinq boules de neige sur la même personne, et la carotte se mérite."),
    e(Prank::HookHat, 200, "Pêche au chapeau", "Une canne à pêche attrape aussi ce qui dépasse des têtes."),
    e(Prank::HookFriend, 150, "Grosse prise", "Un sacripant sans chapeau mord très bien à l'hameçon (à plusieurs)."),
    e(Prank::FishSlap, 150, "Gifle marine", "Une joue, un poisson bien frais, de l'élan."),
    e(Prank::MayorFish, 200, "Pêche interdite", "Quelqu'un tourne en rond dans la fontaine. Le maire l'appelle Monsieur."),
    hidden(Prank::Glutton, 400, "Quarante ans de moqueries", "La terreur du lac a un faible pour la tarte aux groseilles."),
    e(Prank::BlockParty, 200, "Volume à fond", "Un autoradio traîne près du port. Trois villageois qui dansent, et c'est la fête."),
    e(Prank::HitAndRun, 200, "Chauffard du dimanche", "Un vélo, une descente, et quelqu'un qui regarde ailleurs."),
    e(Prank::Tandem, 100, "Monte derrière !", "Un porte-bagages, c'est fait pour les copains (à plusieurs)."),
    e(
        Prank::Plunge,
        150,
        "Terminus, tout le monde descend",
        "Le téléphérique ne s'arrête pas entre deux gares. On peut descendre quand même.",
    ),
    e(
        Prank::JoyRide,
        200,
        "La fontaine à la corde",
        "Les bolides restent sur le circuit, c'est écrit. La fontaine ferait pourtant un beau virage.",
    ),
    e(Prank::AllIn, 100, "Tapis !", "À la roulette, miser jusqu'à son dernier bouton doré, d'un seul coup."),
    hidden(Prank::LuckyNumber, 200, "En plein dans le mille", "Un seul numéro, et c'est le bon."),
    hidden(Prank::Jackpot, 200, "Pluie de boutons", "Trois boutons d'or alignés sur une machine à sous."),
    e(Prank::Tilt, 150, "TILT !", "Les machines du casino sont fragiles. Trois coups de poing devraient suffire."),
    e(Prank::StolenBet, 200, "Mise douteuse", "Fortunée accepte tous les couvre-chefs, même ceux des notables."),
    e(
        Prank::CatDidIt,
        150,
        "C'est pas moi, c'est le chat",
        "Un chat que l'on a nourri a de l'affection à revendre, et un faible pour ce qui dépasse des étals.",
    ),
];

impl Prank {
    pub fn entry(self) -> &'static Entry {
        &PRANKS[self as usize]
    }
    pub fn bit(self) -> crate::Marks {
        1 << self as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notebook_is_in_order() {
        for (k, e) in PRANKS.iter().enumerate() {
            assert_eq!(e.prank as usize, k, "{}", e.title);
        }
    }
}
