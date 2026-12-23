//! L'autoradio : allumé, tout le monde entend la même station autour de lui, et les villageois ne tiennent plus en place.
//!
//! La partie ne connaît que le numéro de la station : chaque joueur se branche lui-même dessus. Un morceau à soi est
//! différent : quelqu'un tient la platine et l'envoie aux autres. La partie dit qui, et jusqu'où cela s'entend.

use serde::{Deserialize, Serialize};

use crate::offers::ARM;
use crate::*;

/// Une vraie radio, telle qu'on la capte en ce moment.
pub struct Station {
    pub name: &'static str,
    pub url: &'static str,
}

const fn s(name: &'static str, url: &'static str) -> Station {
    Station { name, url }
}

/// De la musique et rien d'autre. `Fixtures::radio` compte à partir de 1, les cassettes après les stations ; 0, c'est éteint.
pub const STATIONS: [Station; 6] = [
    s("FIP", "https://icecast.radiofrance.fr/fip-midfi.mp3"),
    s("FIP Pop", "https://icecast.radiofrance.fr/fippop-midfi.mp3"),
    s("FIP Rock", "https://icecast.radiofrance.fr/fiprock-midfi.mp3"),
    s("FIP Groove", "https://icecast.radiofrance.fr/fipgroove-midfi.mp3"),
    s("FIP Électro", "https://icecast.radiofrance.fr/fipelectro-midfi.mp3"),
    s("FIP Hip-Hop", "https://icecast.radiofrance.fr/fiphiphop-midfi.mp3"),
];

/// Les cassettes de la boîte à gants. L'orchestre du client sait les jouer, dans cet ordre.
pub const CASSETTES: [&str; 6] = [
    "Nuits de néon",
    "Huit bits de bonheur",
    "Le slow de la boum",
    "Le matin des sacripants",
    "La valse des lampions",
    "La fête au village",
];

/// Le dernier programme du bouton.
pub const LAST: u8 = (STATIONS.len() + CASSETTES.len()) as u8;
/// Après lui, la platine : le morceau de quelqu'un. Aucun bouton n'y mène, il faut l'apporter.
pub const OWN: u8 = LAST + 1;

/// Au-delà, on n'entend plus l'autoradio, en mètres.
pub const FAR: f32 = 62.0;
/// L'hôte envoie la musique d'un peu plus loin : les positions ont toujours un petit retard.
pub const SENT: f32 = FAR + 3.0;
/// Secondes sans rien recevoir de la platine : son morceau est fini, ou son jeu s'est arrêté. Un peu plus que ce qu'un joueur
/// attend un fichier qui tarde à s'ouvrir.
const MUTE: f32 = 16.0;
/// Secondes entre deux titres.
const RELABEL: f32 = 1.0;

/// Qui passe sa musique, et ce qu'il passe.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Deck {
    pub who: PlayerId,
    /// Déjà rangé par `tidy_title`.
    pub title: String,
}

/// Ce qui est écrit sur le cadran, ou sur la cassette.
pub fn program(k: u8) -> Option<&'static str> {
    let k = (k as usize).checked_sub(1)?;
    STATIONS.get(k).map(|s| s.name).or_else(|| CASSETTES.get(k - STATIONS.len()).copied())
}

/// Là où l'on danse, autour de l'autoradio.
pub(crate) const FLOOR: f32 = 9.0;
/// Jusqu'où la musique arrache un villageois à son poste.
pub(crate) const EARS: f32 = 24.0;

impl Game {
    fn boombox(&self) -> Option<&props::Prop> {
        self.props.iter().find(|p| p.item == Item::Boombox && p.there())
    }

    /// D'où vient la musique et grâce à qui, s'il y en a.
    fn tunes(&self) -> Option<(Vec3, Option<PlayerId>)> {
        let radio = self.boombox().filter(|_| self.fix.radio > 0).map(|p| (p.at, p.last.map(|l| l.0)));
        radio.or_else(|| self.disco().map(|(at, by)| (at, Some(by))))
    }
    pub(crate) fn music(&self) -> Option<Vec3> {
        self.tunes().map(|t| t.0)
    }

    /// Tient la platine en ce moment.
    pub(crate) fn spins(&self, id: PlayerId) -> bool {
        self.fix.deck.as_ref().is_some_and(|d| d.who == id)
    }

    /// Choisit un programme, ou éteint. Qui passe sa musique et veut l'arrêter n'en arrive pas là : `act` l'a déjà écouté.
    pub(crate) fn tune(&mut self, id: PlayerId, body: BodyId, k: u8) {
        if k <= LAST && k != self.fix.radio && self.turn(id, body) {
            let on = self.fix.radio == 0;
            self.play(k);
            self.enjoy(id, on);
        }
    }

    /// Prend la platine, avec ce morceau.
    pub(crate) fn spin(&mut self, id: PlayerId, body: BodyId, title: &str) {
        if self.turn(id, body) {
            let on = self.fix.radio == 0;
            (self.fix.radio, self.fix.deck) = (OWN, Some(Deck { who: id, title: talk::tidy_title(title) }));
            (self.aired, self.titled) = (self.now, self.now);
            self.enjoy(id, on);
        }
    }

    /// Le morceau d'après, sur la platine que l'on tient déjà : on peut être loin de l'autoradio.
    pub(crate) fn track(&mut self, id: PlayerId, title: &str) {
        let now = self.now;
        // Chaque titre renvoie tout l'état à toute la bande.
        if let Some(d) = self.fix.deck.as_mut().filter(|d| d.who == id && now >= self.titled + RELABEL) {
            (d.title, self.titled) = (talk::tidy_title(title), now);
        }
    }

    /// Met la main sur le bouton, si on l'a sous la main.
    fn turn(&mut self, id: PlayerId, body: BodyId) -> bool {
        let Some(p) = self.prop(body).filter(|p| p.item == Item::Boombox) else { return false };
        let mine = p.holder == Some(id) || p.holder.is_none() && self.close(id, p.at, ARM);
        // Chaque programme fait décrocher le téléphone à toute la bande : pas plus vite qu'un doigt ne tourne le bouton.
        if !mine || self.now < self.tuned + 0.4 {
            return false;
        }
        self.tuned = self.now;
        if let Some(p) = self.prop_mut(body) {
            p.last = Some((id, p.last.map_or(0.0, |l| l.1)));
        }
        true
    }

    /// Sa musique s'arrête : il l'a voulu, ou il s'en va.
    pub(crate) fn lift_needle(&mut self, id: PlayerId) {
        if self.spins(id) {
            self.play(0);
        }
    }

    /// `on` : il était éteint.
    fn enjoy(&mut self, id: PlayerId, on: bool) {
        self.wink(id, secret::BOOMBOX);
        if let Some(at) = self.boombox().map(|p| p.at).filter(|_| on) {
            self.racket(id, at);
        }
    }

    /// À qui envoyer ce que `who` passe. À personne, s'il ne tient pas la platine.
    pub fn air(&mut self, who: PlayerId) -> Vec<PlayerId> {
        if !self.spins(who) {
            return vec![];
        }
        self.aired = self.now;
        let Some(from) = self.boombox().map(|p| p.at) else { return vec![] };
        let near = |p: &&play::Player| p.info.online && p.info.id != who && p.at.distance(from) < SENT;
        self.players.iter().filter(near).map(|p| p.info.id).collect()
    }

    /// Un choc fait sauter le programme.
    pub(crate) fn jolt_radio(&mut self) {
        if self.fix.radio > 0 {
            self.play(if self.fix.radio < LAST { self.fix.radio + 1 } else { 1 });
        }
    }

    pub(crate) fn play(&mut self, k: u8) {
        (self.fix.radio, self.fix.deck) = (k, None);
        let Some(p) = self.boombox() else { return };
        // Porté, il n'a pas de place à lui : c'est au-dessus du porteur que cela se lit.
        let who = p.holder.map_or(p.id, |h| h as BodyId);
        let text = match program(k) {
            None => "Clic.".into(),
            Some(name) if k as usize <= STATIONS.len() => format!("Vous écoutez {name}, en direct."),
            Some(name) => format!("« {name} », face A."),
        };
        self.say(who, text);
    }

    /// Trois villageois qui dansent, et c'est la fête avant l'heure.
    pub(crate) fn mind_radio(&mut self) {
        if self.fix.deck.is_some() && self.now > self.aired + MUTE {
            self.play(0);
        }
        let Some((at, Some(by))) = self.tunes() else { return };
        if self.folk.iter().filter(|f| f.stance(self.now) == Stance::Dance).count() >= 3 {
            self.crime(by, Prank::BlockParty, at);
        }
    }
}
