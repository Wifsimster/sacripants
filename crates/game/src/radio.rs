//! L'autoradio : allumé, tout le monde entend la même station autour de lui, et les villageois ne tiennent plus en place.
//!
//! La partie ne connaît que le numéro de la station : chaque joueur se branche lui-même dessus.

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

    /// Choisit un programme, ou éteint.
    pub(crate) fn tune(&mut self, id: PlayerId, body: BodyId, k: u8) {
        let Some(p) = self.prop(body).filter(|p| p.item == Item::Boombox && k <= LAST) else { return };
        let (at, holder) = (p.at, p.holder);
        let mine = holder == Some(id) || holder.is_none() && self.close(id, at, ARM);
        // Chaque programme fait décrocher le téléphone à toute la bande : pas plus vite qu'un doigt ne tourne le bouton.
        if !mine || k == self.fix.radio || self.now < self.tuned + 0.4 {
            return;
        }
        self.tuned = self.now;
        if let Some(p) = self.prop_mut(body) {
            p.last = Some((id, p.last.map_or(0.0, |l| l.1)));
        }
        let on = self.fix.radio == 0;
        self.play(k);
        self.wink(id, secret::BOOMBOX);
        if on {
            self.racket(id, at);
        }
    }

    /// Un choc fait sauter le programme.
    pub(crate) fn jolt_radio(&mut self) {
        if self.fix.radio > 0 {
            self.play(self.fix.radio % LAST + 1);
        }
    }

    pub(crate) fn play(&mut self, k: u8) {
        self.fix.radio = k;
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
        let Some((at, Some(by))) = self.tunes() else { return };
        if self.folk.iter().filter(|f| f.stance(self.now) == Stance::Dance).count() >= 3 {
            self.crime(by, Prank::BlockParty, at);
        }
    }
}
