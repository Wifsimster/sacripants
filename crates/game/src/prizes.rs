//! Les lots du casino : ce que l'on gagne, ce que l'on achète à la vitrine, et ce que chacun sait faire.
//!
//! Ce qui se porte reste gagné d'une partie à l'autre, chez celui qui l'a gagné ; le reste dure la journée.

use world::glam::{Vec3, vec3};

use crate::folk::Who;
use crate::play::{Game, flat};
use crate::*;

/// De plus en plus rare.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tier {
    Common,
    Nice,
    Rare,
    Fabulous,
    Legend,
}

impl Tier {
    pub const ALL: [Tier; 5] = [Tier::Common, Tier::Nice, Tier::Rare, Tier::Fabulous, Tier::Legend];
    pub fn name(self) -> &'static str {
        match self {
            Tier::Common => "Courant",
            Tier::Nice => "Chouette",
            Tier::Rare => "Rare",
            Tier::Fabulous => "Fabuleux",
            Tier::Legend => "Légendaire",
        }
    }
    /// Ce qu'en demande la vitrine, en boutons.
    pub fn price(self) -> u16 {
        [4, 8, 16, 35, 80][self as usize]
    }
    /// Le plus beau lot qui ne vaille pas plus que cela. En dessous du premier prix, on paie en boutons : un lot offert
    /// pour trois fois rien, et la maison y laisserait sa chemise.
    pub fn of(value: u16) -> Option<Self> {
        Self::ALL.into_iter().rev().find(|t| t.price() <= value)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Hat(Hat),
    /// Une tenue : son numéro dans `Looks::suit`.
    Outfit(u8),
    Item(Item),
}

pub struct Prize {
    /// Le nom sous lequel les réglages des joueurs le retiennent : il ne change plus jamais, lui.
    pub id: &'static str,
    pub what: What,
    pub name: &'static str,
    pub tier: Tier,
    /// Ce qu'on en dit, ou ce qu'il fait.
    pub note: &'static str,
}

const fn hat(hat: Hat, id: &'static str, tier: Tier, name: &'static str, note: &'static str) -> Prize {
    Prize { id, what: What::Hat(hat), name, tier, note }
}
const fn outfit(n: u8, id: &'static str, tier: Tier, name: &'static str, note: &'static str) -> Prize {
    Prize { id, what: What::Outfit(n), name, tier, note }
}
const fn item(item: Item, id: &'static str, tier: Tier, name: &'static str, note: &'static str) -> Prize {
    Prize { id, what: What::Item(item), name, tier, note }
}

/// Les tenues ordinaires, choisies librement ; au-delà, elles se gagnent.
pub const PLAIN: u8 = 3;
/// Combien de lots se portent : ils sont en tête de liste.
pub const WORN: usize = 22;
/// Une malle pleine. Le rang d'un lot y sert de bit, le temps d'une partie ; les réglages, eux, retiennent son `id`.
pub const ALL: u32 = (1 << PRIZES.len()) - 1;

pub const PRIZES: [Prize; 30] = [
    hat(Hat::Visor, "visiere", Tier::Common, "Visière de croupier", "On ne voit pas vos yeux. On voit que vous bluffez."),
    hat(Hat::Party, "fete", Tier::Common, "Chapeau de fête", "C'est forcément l'anniversaire de quelqu'un."),
    hat(Hat::Chef, "toque", Tier::Common, "Toque de chef", "Tout ce que vous mangez devient de la gastronomie."),
    hat(Hat::Propeller, "helice", Tier::Nice, "Casquette à hélice", "Elle tourne. Vous ne décollez pas. Pas encore."),
    hat(Hat::Bunny, "lapin", Tier::Nice, "Oreilles de lapin", "Pour entendre arriver Gaston de très loin."),
    hat(Hat::Daisy, "paquerette", Tier::Nice, "Pâquerette géante", "S'arrose le matin, avec vous dessous."),
    hat(Hat::Sombrero, "sombrero", Tier::Nice, "Sombrero", "Trois personnes tiennent à l'ombre."),
    hat(Hat::Tricorn, "tricorne", Tier::Rare, "Tricorne de contrebandier", "Il sent le sel, la poudre et le mensonge."),
    hat(Hat::Viking, "cornes", Tier::Rare, "Casque à cornes", "Les vrais n'en portaient pas. Dommage pour eux."),
    hat(Hat::Wizard, "sorcier", Tier::Rare, "Chapeau de sorcier", "Interdit de l'enlever : il y a déjà une chouette dedans."),
    hat(Hat::Ducky, "canard", Tier::Rare, "Canard de bain", "Il flotte. Vous aussi, un peu."),
    hat(Hat::Afro, "perruque-disco", Tier::Fabulous, "Perruque disco", "Samedi soir, tous les jours de la semaine."),
    hat(Hat::Astro, "bocal", Tier::Fabulous, "Bocal de cosmonaute", "Un petit pas pour le garnement."),
    hat(Hat::Tv, "tele", Tier::Fabulous, "Tête de télé", "Trois chaînes, et de la neige après minuit."),
    hat(Hat::Super, "super-guerrier", Tier::Legend, "Perruque de super-guerrier", "Plus de neuf mille. De quoi ? Personne ne sait."),
    hat(Hat::Halo, "aureole", Tier::Legend, "Auréole", "La preuve que vous n'avez rien fait. Personne n'est dupe."),
    outfit(3, "tenue-croupier", Tier::Nice, "Gilet de croupier", "Nœud papillon compris. Manches retroussées : rien à cacher."),
    outfit(4, "tenue-mariniere", Tier::Common, "Marinière", "Pour ne pas se perdre au milieu des vagues."),
    outfit(5, "tenue-dinosaure", Tier::Rare, "Costume de dinosaure", "La queue renverse tout. C'est l'intérêt."),
    outfit(6, "tenue-cosmonaute", Tier::Fabulous, "Combinaison de cosmonaute", "Avec sa réserve d'air, et de biscuits."),
    outfit(7, "tenue-super-heros", Tier::Rare, "Tenue de super-héros", "Les super-pouvoirs sont vendus séparément."),
    outfit(8, "tenue-or", Tier::Legend, "Habit d'or", "Cousu bouton par bouton. Il y en a mille deux cents."),
    item(Item::Popper, "confettis", Tier::Common, "Canon à confettis", "Pouf ! Tout le monde sursaute, et personne ne balaie."),
    item(Item::MooBox, "meuh", Tier::Common, "Boîte à meuh", "On la retourne, elle meugle. C'est tout. C'est énorme."),
    item(Item::Umbrella, "parapluie", Tier::Nice, "Parapluie volant", "Sautez de haut : il vous porte, comme certaine gouvernante."),
    item(Item::Flute, "flute", Tier::Nice, "Flûte du berger", "Trois notes, et toutes les bêtes vous suivent."),
    item(Item::Teddy, "peluche", Tier::Rare, "Peluche géante", "Plus grosse que vous. Se câline, ou se lance."),
    item(Item::Disco, "boule-disco", Tier::Rare, "Boule à facettes", "Là où elle brille, le village danse."),
    item(Item::Wand, "baguette", Tier::Fabulous, "Baguette farceuse", "Un sort au hasard sur le plus proche. Ou sur vous."),
    item(Item::BigButton, "gros-bouton", Tier::Legend, "Le Gros Bouton d'or", "Il éclate en pluie de boutons, pour toute la bande."),
];

/// La vitrine : un lot de chaque rareté. Au-delà de la liste, la place est vide.
pub type Window = [u8; 5];

/// Le rang d'un lot dans la liste.
pub fn rank(what: What) -> Option<usize> {
    PRIZES.iter().position(|p| p.what == what)
}

impl Looks {
    /// Rien d'inventé : une tenue qui existe, et des lots que l'on peut vraiment avoir gagnés.
    pub fn honest(self) -> Self {
        let real = |what: What| rank(what).is_some();
        let (suit, hat) = (self.suit.filter(|n| real(What::Outfit(*n))), self.hat.filter(|h| real(What::Hat(*h))));
        Self { torso: self.torso % PLAIN, suit, hat, ..self }
    }
    /// Ce que l'on a sur le dos, tout compte fait.
    pub fn outfit(self) -> u8 {
        self.suit.unwrap_or(self.torso)
    }
    /// La même personne dans cette tenue, ordinaire ou gagnée.
    pub fn dressed(self, n: u8) -> Self {
        if n < PLAIN { Self { torso: n, suit: None, ..self } } else { Self { suit: Some(n), ..self } }
    }
}

impl Game {
    pub(crate) fn stock_window(&mut self) {
        for tier in Tier::ALL {
            self.fix.window[tier as usize] = self.pick_prize(tier, 0, None).unwrap_or(u8::MAX);
        }
    }

    /// Un lot de cette rareté, que l'on n'a pas encore s'il se porte.
    fn pick_prize(&mut self, tier: Tier, have: u32, but: Option<u8>) -> Option<u8> {
        let all: Vec<u8> = (0..PRIZES.len() as u8)
            .filter(|k| PRIZES[*k as usize].tier == tier && Some(*k) != but && (*k as usize >= WORN || have & (1 << k) == 0))
            .collect();
        (!all.is_empty()).then(|| *self.dice.pick(&all))
    }

    /// Un lot tiré au sort dans cette rareté.
    pub(crate) fn loot(&mut self, id: PlayerId, tier: Tier) {
        let have = self.player(id).map_or(0, |p| p.info.trunk);
        if let Some(k) = self.pick_prize(tier, have, None) {
            self.award(id, k);
        }
    }

    /// Le lot `k` est à lui. Ce qui se porte se met tout de suite.
    pub(crate) fn award(&mut self, id: PlayerId, k: u8) {
        let Some(prize) = PRIZES.get(k as usize) else { return };
        if let Some(p) = self.player_mut(id) {
            p.info.trunk |= 1 << k;
        }
        match prize.what {
            What::Item(item) => self.give(id, Make { item, fish: None }),
            what => self.wear_prize(id, what),
        }
        self.tell(To::All, Event::Won { player: id, prize: k });
    }

    fn wear_prize(&mut self, id: PlayerId, what: What) {
        if let What::Hat(_) = what {
            // Ce que l'on avait chipé et posé dessus retombe par terre.
            self.doff(id);
        }
        let Some(p) = self.player_mut(id) else { return };
        match what {
            What::Outfit(n) => p.info.looks.suit = Some(n),
            What::Hat(hat) => {
                p.top(Some(hat));
                p.tally.hats += 1;
            }
            What::Item(_) => {}
        }
    }

    /// Met ce que l'on a déjà gagné ; une seconde fois, l'ôte, et l'on retrouve ce que l'on avait dessous.
    pub(crate) fn put_on(&mut self, id: PlayerId, k: u8) {
        let Some(prize) = PRIZES[..WORN].get(k as usize) else { return };
        let Some(p) = self.player_mut(id).filter(|p| p.info.trunk & (1 << k) != 0) else { return };
        match prize.what {
            What::Outfit(n) if p.info.looks.suit == Some(n) => p.info.looks.suit = None,
            What::Hat(hat) if p.info.hat == Some(hat) => p.top(None),
            what => self.wear_prize(id, what),
        }
    }

    pub(crate) fn shop(&mut self, id: PlayerId, k: u8, prize: u8) {
        let Some((at, reach)) = self.places.at(Place::Window, &self.island, 0) else { return };
        // Vendu entre-temps, à soi ou à un autre : on n'achète pas les yeux fermés ce qui l'a remplacé.
        if self.fix.window.get(k as usize) != Some(&prize) {
            return;
        }
        let Some(what) = PRIZES.get(prize as usize).filter(|_| self.close(id, at, reach)) else { return };
        let Some(p) = self.player_mut(id) else { return };
        let price = what.tier.price();
        if (prize as usize) < WORN && p.info.trunk & (1 << prize) != 0 {
            self.tell(To::One(id), Event::Notice("Celui-là, vous l'avez déjà. Il vous attend dans votre malle.".into()));
            return;
        }
        if p.info.purse < price {
            let short = price - p.info.purse;
            let s = if short > 1 { "s" } else { "" };
            self.tell(To::One(id), Event::Notice(format!("Il manque {short} bouton{s} doré{s}.")));
            return;
        }
        p.info.purse -= price;
        self.award(id, prize);
        self.fix.window[k as usize] = self.pick_prize(what.tier, 0, Some(prize)).unwrap_or(u8::MAX);
        self.dealer("Emballé, c'est pesé ! Et ça, c'est cadeau : mon sourire.");
    }

    /// Ce que font les lots quand on s'en sert. Vrai si l'objet en était un.
    pub(crate) fn play_with(&mut self, id: PlayerId, prop: BodyId, item: Item) -> bool {
        if !matches!(item, Item::Popper | Item::Flute | Item::Teddy | Item::Disco | Item::Wand | Item::BigButton) {
            return false;
        }
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return true };
        if now < p.trick {
            return true;
        }
        p.trick = now
            + match item {
                Item::Wand => 6.0,
                Item::Disco => 3.0,
                _ => 1.3,
            };
        let (at, yaw, chest) = (p.at, p.yaw, p.chest());
        self.tell(To::All, Event::Honk { at: chest.to_array(), item });
        match item {
            Item::Popper => {
                // Les plus proches en font un bond.
                let ahead = vec3(yaw.sin(), 0.0, yaw.cos());
                let hit: Vec<_> = self
                    .players
                    .iter()
                    .filter(|q| {
                        q.info.id != id && q.free(now) && q.at.distance(at) < 4.0 && (q.at - at).normalize_or_zero().dot(ahead) > 0.5
                    })
                    .map(|q| q.info.id)
                    .collect();
                for q in hit {
                    self.fling(q, ahead * 3.0 + Vec3::Y * 5.0, 0.25, Some((id, false)));
                }
                self.racket(id, at);
            }
            Item::Flute => {
                // La poule aux œufs d'or et l'oie n'écoutent personne. Les chats, eux, ont leur réponse.
                let hears = |i: Item| i.alive() && !i.cat() && !matches!(i, Item::GoldHen | Item::Goose);
                for q in self.props.iter_mut().filter(|q| hears(q.item) && q.holder.is_none() && q.at.distance(at) < 22.0) {
                    q.brain.after = Some((id, now + 14.0));
                }
                self.snub(at);
            }
            Item::Teddy => self.tell(To::All, Event::Pet { at: chest.to_array() }),
            Item::Disco => self.house.disco = Some((prop, id, now + 25.0)),
            Item::Wand => {
                let near = self
                    .players
                    .iter()
                    .filter(|q| q.info.id != id && q.info.online && q.at.distance(at) < 9.0)
                    .min_by(|a, b| a.at.distance_squared(at).total_cmp(&b.at.distance_squared(at)))
                    .map(|q| (q.info.id, q.chest()));
                let (who, to) = near.unwrap_or((id, chest));
                let fx = *self.dice.pick(&[Fx::Tiny, Fx::Giant, Fx::Moon, Fx::Fast, Fx::Pep, Fx::Woozy, Fx::Snowman]);
                self.charm(who, fx, if fx == Fx::Snowman { 4.0 } else { 14.0 });
                self.tell(To::All, Event::Pet { at: to.to_array() });
            }
            _ => {
                self.vanish(prop, 0.0);
                let lucky: Vec<_> = self.players.iter().filter(|q| q.info.online && q.at.distance(at) < 14.0).map(|q| q.info.id).collect();
                for q in lucky {
                    self.gild(q, 10);
                }
            }
        }
        true
    }

    /// La boule à facettes en marche : où, et qui l'a allumée.
    pub(crate) fn disco(&self) -> Option<(Vec3, PlayerId)> {
        let (prop, by, _) = self.house.disco.filter(|d| self.now < d.2)?;
        self.prop(prop).filter(|p| p.there()).map(|p| (p.at, by))
    }

    /// Fortunée parle, si elle est à son poste.
    pub(crate) fn dealer(&mut self, text: &str) {
        let post = self.island.spot("croupiere").at;
        let there = self.folk.get(Who::Fortunee as usize).is_some_and(|f| flat(f.walker.at).distance(flat(post)) < 6.0);
        if there && !matches!(self.stage, Stage::Ceremony(_)) {
            self.say(Who::Fortunee.body(), text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_worn_comes_first_and_every_tier_has_a_toy() {
        for (k, p) in PRIZES.iter().enumerate() {
            assert_eq!(k < WORN, !matches!(p.what, What::Item(_)), "{}", p.name);
            assert!(PRIZES[..k].iter().all(|q| q.what != p.what && q.name != p.name && q.id != p.id), "{} en double", p.name);
        }
        for tier in Tier::ALL {
            assert!(PRIZES[WORN..].iter().any(|p| p.tier == tier), "{tier:?}");
        }
    }

    #[test]
    fn nobody_dresses_above_their_means() {
        let l = Looks { torso: 200, suit: Some(1), hat: Some(Hat::Crown), ..Looks::default() }.honest();
        assert!(l.torso < PLAIN && l.suit.is_none() && l.hat.is_none());
        let l = Looks { torso: 2, suit: Some(5), hat: Some(Hat::Tv), ..Looks::default() };
        assert_eq!((l.honest(), l.outfit()), (l, 5));
    }

    /// Ces noms sont dans les réglages des joueurs : on en ajoute, on n'en change pas.
    #[test]
    fn prizes_keep_their_names_forever() {
        let ids: Vec<_> = PRIZES.iter().map(|p| p.id).collect();
        assert_eq!(
            ids.join(" "),
            "visiere fete toque helice lapin paquerette sombrero tricorne cornes sorcier canard perruque-disco bocal tele \
             super-guerrier aureole tenue-croupier tenue-mariniere tenue-dinosaure tenue-cosmonaute tenue-super-heros tenue-or \
             confettis meuh parapluie flute peluche boule-disco baguette gros-bouton"
        );
    }

    #[test]
    fn a_prize_is_never_worth_more_than_what_it_pays_for() {
        assert_eq!((0..4).find_map(Tier::of), None);
        for value in 4..2000 {
            assert!(Tier::of(value).is_some_and(|t| t.price() <= value), "{value}");
        }
        assert_eq!((Tier::of(15), Tier::of(80)), (Some(Tier::Nice), Some(Tier::Legend)));
        // Et le rejouer ne rapporte pas plus que l'avoir acheté.
        for p in &PRIZES[WORN..] {
            let What::Item(item) = p.what else { panic!() };
            assert!(Make { item, fish: None }.worth() < p.tier.price(), "{}", p.name);
        }
    }
}
