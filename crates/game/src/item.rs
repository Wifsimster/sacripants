//! Les objets et les bêtes : ce qu'on ramasse, qu'on lance, qu'on mange ou qu'on met sur sa tête.

use world::rapier::prelude::ColliderBuilder;

use serde::{Deserialize, Serialize};

use crate::{Fish, Hat, numbered};

numbered! {
    pub enum Item {
        Pie,
        Cheese,
        Pumpkin,
        Tomato,
        Apple,
        Carrot,
        Fish,
        Boot,
        Bucket,
        Crate,
        Keg,
        Underpants,
        TopHat,
        Kepi,
        Cowbell,
        Horn,
        Rocket,
        Shovel,
        Ball,
        Gnome,
        Sheep,
        Hen,
        GoldHen,
        Goose,
        Cat,
        Cow,
        Duck,
        Treasure,
        HeartCube,
        Idol,
        Boulder,
        /// Reste au fond de la poche, puis au bout de l'hameçon.
        Worm,
        Boombox,
        Bike,
        /// Les quatre vélos de la bande, devant la borne d'arcade.
        BikeBanana,
        BikeGreen,
        BikeBasket,
        BikeWoods,
        /// Huit pareils au paddock, et de quoi remplir une grille de départ.
        Kart,
        // Les lots du casino.
        Popper,
        MooBox,
        Umbrella,
        Flute,
        Teddy,
        Disco,
        Wand,
        BigButton,
        /// Celui du port, et celui de la ferme. `Cat` est le roux de la place.
        BlackCat,
        GreyCat,
        /// Rien qu'un point, tout petit et tout gris. Il n'y en a qu'un.
        Dot,
    }
}

/// La forme solide d'un objet, en mètres.
enum Form {
    Ball(f32),
    Box(f32, f32, f32),
    Drum(f32, f32),
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::Pie => "la tarte aux groseilles",
            Item::Cheese => "la meule de fromage",
            Item::Pumpkin => "la citrouille",
            Item::Tomato => "la tomate",
            Item::Apple => "la pomme",
            Item::Carrot => "la carotte",
            Item::Fish => "le poisson",
            Item::Boot => "la vieille botte",
            Item::Bucket => "le seau",
            Item::Crate => "la caisse",
            Item::Keg => "le tonnelet",
            Item::Underpants => "la culotte",
            Item::TopHat => "le chapeau du maire",
            Item::Kepi => "le képi",
            Item::Cowbell => "la cloche à vache",
            Item::Horn => "la corne de brume",
            Item::Rocket => "la fusée",
            Item::Shovel => "la pelle",
            Item::Ball => "le ballon",
            Item::Gnome => "le nain de jardin",
            Item::Sheep => "le mouton",
            Item::Hen => "la poule",
            Item::GoldHen => "la poule dorée",
            Item::Goose => "l'oie",
            Item::Cat => "Caramel",
            Item::BlackCat => "Réglisse",
            Item::GreyCat => "Biscotte",
            Item::Cow => "la vache",
            Item::Duck => "le canard",
            Item::Treasure => "le trésor",
            Item::HeartCube => "le cube de compagnie",
            Item::Idol => "l'idole dorée",
            Item::Boulder => "le rocher",
            Item::Worm => "le ver de terre",
            Item::Boombox => "l'autoradio",
            Item::Bike => "le vélo",
            Item::BikeBanana => "le vélo du meneur",
            Item::BikeGreen => "le vélo de l'éclaireur",
            Item::BikeBasket => "le vélo du gourmand",
            Item::BikeWoods => "le vélo retrouvé dans les bois",
            Item::Kart => "le bolide",
            Item::Popper => "le canon à confettis",
            Item::MooBox => "la boîte à meuh",
            Item::Umbrella => "le parapluie volant",
            Item::Flute => "la flûte du berger",
            Item::Teddy => "la peluche géante",
            Item::Disco => "la boule à facettes",
            Item::Wand => "la baguette farceuse",
            Item::BigButton => "le Gros Bouton d'or",
            Item::Dot => "le point gris",
        }
    }
    /// Modèle, échelle, et de combien il faut le descendre pour que son pied touche le bas de la forme.
    pub fn look(self) -> (&'static str, f32) {
        match self {
            Item::Pie => ("pie", 1.0),
            Item::Cheese => ("cheese", 0.85),
            Item::Pumpkin => ("pumpkin", 1.0),
            Item::Tomato => ("tomato", 1.15),
            Item::Apple => ("apple", 1.1),
            Item::Carrot => ("carrot", 1.1),
            Item::Fish => ("fish", 1.0),
            Item::Boot => ("oldBoot", 1.2),
            Item::Bucket => ("bucket", 1.0),
            Item::Crate => ("crate", 0.9),
            Item::Keg => ("keg", 0.95),
            Item::Underpants => ("underpants", 1.1),
            Item::TopHat => ("topHat", 0.95),
            Item::Kepi => ("kepi", 1.25),
            Item::Cowbell => ("cowbell", 1.3),
            Item::Horn => ("horn", 1.2),
            Item::Rocket => ("rocket", 1.0),
            Item::Shovel => ("shovel", 1.0),
            Item::Ball => ("orb", 0.42),
            Item::Gnome => ("gnome", 1.0),
            Item::Sheep => ("sheep", 3.3),
            Item::Hen => ("chicken0", 2.7),
            Item::GoldHen => ("chicken1", 3.0),
            Item::Goose => ("goose", 1.0),
            Item::Cat | Item::BlackCat | Item::GreyCat => ("cat", 0.8),
            Item::Cow => ("cow", 1.0),
            Item::Duck => ("duck", 1.0),
            Item::Treasure => ("chestBase", 0.8),
            Item::HeartCube => ("heartCrate", 0.75),
            Item::Idol => ("idol", 1.3),
            Item::Boulder => ("boulder", 1.5),
            Item::Worm => ("worm", 1.0),
            Item::Boombox => ("boombox", 0.55),
            Item::Bike => ("bike", 1.0),
            Item::BikeBanana => ("bikeBanana", 1.0),
            Item::BikeGreen => ("bikeGreen", 1.0),
            Item::BikeBasket => ("bikeBasket", 1.0),
            Item::BikeWoods => ("bikeWoods", 1.0),
            // Le premier des huit : voir `wheels::KARTS`.
            Item::Kart => ("kart0", 1.0),
            Item::Popper => ("popper", 1.0),
            Item::MooBox => ("mooBox", 1.0),
            Item::Umbrella => ("umbrella", 1.0),
            Item::Flute => ("flute", 1.0),
            Item::Teddy => ("teddy", 1.0),
            Item::Disco => ("discoBall", 1.0),
            Item::Wand => ("wand", 1.0),
            Item::BigButton => ("bigButton", 1.0),
            Item::Dot => ("dot", 0.18),
        }
    }
    /// De combien le modèle descend sous le centre de la forme : certains sont déjà centrés.
    pub fn sink(self) -> f32 {
        if matches!(self, Item::Ball | Item::HeartCube | Item::Boulder) { 0.0 } else { self.foot() }
    }
    fn form(self) -> Form {
        match self {
            Item::Pie => Form::Drum(0.32, 0.075),
            Item::Cheese => Form::Drum(0.58, 0.19),
            Item::Pumpkin => Form::Ball(0.38),
            Item::Tomato | Item::Apple | Item::Carrot => Form::Ball(0.15),
            Item::Fish => Form::Box(0.12, 0.12, 0.38),
            Item::Boot => Form::Box(0.15, 0.24, 0.22),
            Item::Bucket => Form::Drum(0.25, 0.2),
            Item::Crate => Form::Box(0.47, 0.47, 0.47),
            Item::Keg => Form::Drum(0.4, 0.47),
            Item::Underpants => Form::Box(0.3, 0.12, 0.1),
            Item::TopHat => Form::Drum(0.36, 0.18),
            Item::Kepi => Form::Drum(0.3, 0.17),
            Item::Cowbell | Item::Horn => Form::Ball(0.24),
            Item::Rocket => Form::Drum(0.13, 0.7),
            Item::Shovel => Form::Box(0.13, 0.62, 0.08),
            Item::Ball => Form::Ball(0.42),
            Item::Gnome => Form::Drum(0.24, 0.5),
            Item::Sheep => Form::Ball(0.46),
            Item::Hen => Form::Ball(0.24),
            Item::GoldHen => Form::Ball(0.28),
            Item::Goose => Form::Ball(0.36),
            Item::Cat | Item::BlackCat | Item::GreyCat => Form::Ball(0.24),
            Item::Cow => Form::Ball(0.85),
            Item::Duck => Form::Ball(0.2),
            Item::Treasure => Form::Box(0.48, 0.3, 0.34),
            Item::HeartCube => Form::Box(0.35, 0.35, 0.35),
            Item::Idol => Form::Drum(0.2, 0.32),
            Item::Boulder => Form::Ball(1.5),
            Item::Worm => Form::Ball(0.08),
            Item::Boombox => Form::Box(0.41, 0.27, 0.13),
            Item::Bike | Item::BikeBanana | Item::BikeGreen | Item::BikeBasket | Item::BikeWoods => Form::Box(0.16, 0.42, 0.66),
            Item::Kart => Form::Box(0.52, 0.3, 0.85),
            Item::Popper => Form::Drum(0.14, 0.26),
            Item::MooBox => Form::Drum(0.17, 0.14),
            Item::Umbrella => Form::Drum(0.3, 0.6),
            Item::Flute => Form::Box(0.21, 0.21, 0.06),
            Item::Wand => Form::Drum(0.07, 0.41),
            Item::Teddy => Form::Ball(0.5),
            Item::Disco => Form::Ball(0.22),
            Item::BigButton => Form::Box(0.42, 0.42, 0.09),
            Item::Dot => Form::Box(0.09, 0.09, 0.09),
        }
    }
    /// Du centre de la forme jusqu'en bas.
    pub fn foot(self) -> f32 {
        match self.form() {
            Form::Ball(r) => r,
            Form::Box(_, y, _) => y,
            Form::Drum(_, h) => h,
        }
    }
    pub fn reach(self) -> f32 {
        match self.form() {
            Form::Ball(r) => r,
            Form::Box(x, y, z) => x.max(y).max(z),
            Form::Drum(r, h) => r.max(h),
        }
    }
    pub fn collider(self) -> ColliderBuilder {
        let c = match self.form() {
            Form::Ball(r) => ColliderBuilder::ball(r),
            Form::Box(x, y, z) => ColliderBuilder::cuboid(x, y, z),
            Form::Drum(r, h) => ColliderBuilder::cylinder(h, r),
        };
        let bounce = match self {
            Item::Ball | Item::Teddy => 0.72,
            Item::Pumpkin | Item::Sheep => 0.4,
            _ => 0.15,
        };
        c.mass(self.mass()).restitution(bounce).friction(if self.alive() { 0.2 } else { 0.7 })
    }
    pub fn mass(self) -> f32 {
        match self {
            Item::Cow => 80.0,
            Item::Boulder => 200.0,
            Item::Sheep => 9.0,
            Item::Crate | Item::Keg | Item::Cheese | Item::Treasure => 8.0,
            i if i.bike() => 8.0,
            Item::Kart => 20.0,
            Item::Pumpkin | Item::Gnome | Item::Boombox => 4.0,
            Item::Ball | Item::Teddy => 0.7,
            _ => 1.0,
        }
    }
    /// La bande : un vélo chacun.
    pub const GANG: [Item; 4] = [Item::BikeBanana, Item::BikeGreen, Item::BikeBasket, Item::BikeWoods];
    /// Un vélo, à la bande ou à tout le monde.
    pub fn bike(self) -> bool {
        self == Item::Bike || Self::GANG.contains(&self)
    }
    pub fn cat(self) -> bool {
        matches!(self, Item::Cat | Item::BlackCat | Item::GreyCat)
    }
    /// Une bête : elle se promène toute seule.
    pub fn alive(self) -> bool {
        self.cat() || matches!(self, Item::Sheep | Item::Hen | Item::GoldHen | Item::Goose | Item::Cow | Item::Duck)
    }
    pub fn portable(self) -> bool {
        self.wheels().is_none() && !matches!(self, Item::Ball | Item::Goose | Item::Cow | Item::Duck | Item::Boulder)
    }
    /// On marche moins vite avec.
    pub fn heavy(self) -> bool {
        matches!(self, Item::Sheep | Item::Crate | Item::Keg | Item::Cheese | Item::Pumpkin | Item::Treasure)
    }
    pub fn edible(self) -> bool {
        matches!(self, Item::Pie | Item::Tomato | Item::Apple | Item::Carrot | Item::Fish)
    }
    /// S'écrase sur ce qu'il touche.
    pub fn squashy(self) -> bool {
        matches!(self, Item::Tomato | Item::Pie | Item::Apple)
    }
    pub fn floats(self) -> bool {
        self.wheels().is_none()
            && !matches!(
                self,
                Item::Cowbell | Item::Shovel | Item::Gnome | Item::Horn | Item::Idol | Item::Boulder | Item::Boombox | Item::BigButton
            )
    }
    /// Fait du bruit quand on s'en sert.
    pub fn noisy(self) -> bool {
        matches!(self, Item::Cowbell | Item::Horn | Item::MooBox)
    }
    /// Porte dans les airs celui qui s'y accroche.
    pub fn lifts(self) -> bool {
        matches!(self, Item::Hen | Item::GoldHen | Item::Umbrella)
    }
    /// Ce qui sert à quelque chose tant qu'on l'a en main : le clic l'actionne au lieu de le lancer.
    pub fn tool(self) -> Option<&'static str> {
        Some(match self {
            Item::Shovel => "Creuser",
            Item::Rocket => "Allumer la mèche",
            Item::Cowbell => "Faire tinter la cloche",
            Item::Horn => "Souffler dans la corne",
            Item::Popper => "Tirer la ficelle",
            Item::MooBox => "Retourner la boîte",
            Item::Flute => "Jouer trois notes",
            Item::Teddy => "Faire un câlin",
            Item::Disco => "Faire tourner la boule",
            Item::Wand => "Jeter un sort",
            Item::BigButton => "Le faire éclater",
            _ => return None,
        })
    }
    pub fn as_hat(self) -> Option<Hat> {
        Some(match self {
            Item::TopHat => Hat::TopHat,
            Item::Kepi => Hat::Kepi,
            Item::Underpants => Hat::Underpants,
            Item::Bucket => Hat::Bucket,
            Item::Pie => Hat::Pie,
            Item::Pumpkin => Hat::Pumpkin,
            Item::Crate => Hat::Crate,
            _ => return None,
        })
    }
}

/// Un objet précis : un poisson a son espèce, et surtout sa taille.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Make {
    pub item: Item,
    pub fish: Option<Fish>,
}

impl Make {
    /// Celui qui vient de l'eau et n'a pas d'autre forme que la sienne.
    fn catch(self) -> Option<Fish> {
        self.fish.filter(|_| self.item == Item::Fish)
    }
    pub fn name(self) -> String {
        self.catch().map_or_else(|| self.item.name().into(), |f| f.kind().plain())
    }
    pub fn heavy(self) -> bool {
        self.catch().map_or(self.item.heavy(), Fish::heavy)
    }
    pub fn edible(self) -> bool {
        self.item.edible() && !self.catch().is_some_and(Fish::junk)
    }
    /// De quoi gifler quelqu'un : un vrai poisson, frais.
    pub fn slaps(&self) -> bool {
        self.item == Item::Fish && !self.fish.is_some_and(Fish::junk)
    }
    /// Modèle, échelle, et de combien il descend sous le centre de la forme.
    pub fn look(self) -> (&'static str, f32, f32) {
        match self.catch() {
            Some(f) => (f.kind().model, f.long(), 0.0),
            None => (self.item.look().0, self.item.look().1, self.item.sink()),
        }
    }
    pub fn foot(self) -> f32 {
        self.catch().map_or(self.item.foot(), |f| (f.long() * 0.14).max(0.05))
    }
    pub fn reach(self) -> f32 {
        self.catch().map_or(self.item.reach(), |f| f.long() * 0.5)
    }
    pub fn collider(self) -> ColliderBuilder {
        let Some(f) = self.catch() else { return self.item.collider() };
        let l = f.long();
        ColliderBuilder::cuboid((l * 0.12).max(0.05), self.foot(), (l * 0.46).max(0.06))
            .mass((l * 4.0).clamp(0.5, 9.0))
            .restitution(0.35)
            .friction(0.5)
    }
}

impl Hat {
    /// L'objet que redevient ce chapeau quand on l'enlève. Ceux du marchand restent à soi.
    pub fn as_item(self) -> Option<Item> {
        Some(match self {
            Hat::TopHat => Item::TopHat,
            Hat::Kepi => Item::Kepi,
            Hat::Underpants => Item::Underpants,
            Hat::Bucket => Item::Bucket,
            Hat::Pumpkin => Item::Pumpkin,
            Hat::Pie => Item::Pie,
            Hat::Crate => Item::Crate,
            _ => return None,
        })
    }
}
