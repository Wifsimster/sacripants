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

/// De la musique et rien d'autre. `Fixtures::radio` compte à partir de 1 : 0, c'est éteint.
pub const STATIONS: [Station; 6] = [
    s("FIP", "https://icecast.radiofrance.fr/fip-midfi.mp3"),
    s("FIP Pop", "https://icecast.radiofrance.fr/fippop-midfi.mp3"),
    s("FIP Rock", "https://icecast.radiofrance.fr/fiprock-midfi.mp3"),
    s("FIP Groove", "https://icecast.radiofrance.fr/fipgroove-midfi.mp3"),
    s("FIP Électro", "https://icecast.radiofrance.fr/fipelectro-midfi.mp3"),
    s("FIP Hip-Hop", "https://icecast.radiofrance.fr/fiphiphop-midfi.mp3"),
];

/// Là où l'on danse, autour de l'autoradio.
pub(crate) const FLOOR: f32 = 9.0;
/// Jusqu'où la musique arrache un villageois à son poste.
pub(crate) const EARS: f32 = 24.0;

impl Game {
    fn boombox(&self) -> Option<&props::Prop> {
        self.props.iter().find(|p| p.item == Item::Boombox && p.there())
    }

    /// D'où vient la musique, s'il y en a.
    pub(crate) fn music(&self) -> Option<Vec3> {
        self.boombox().filter(|_| self.fix.radio > 0).map(|p| p.at)
    }

    /// Tourne le bouton : allumé, la station d'après, puis éteint.
    pub(crate) fn tune(&mut self, id: PlayerId, body: BodyId) {
        let Some(p) = self.prop(body).filter(|p| p.item == Item::Boombox) else { return };
        let (at, holder) = (p.at, p.holder);
        let mine = holder == Some(id) || holder.is_none() && self.close(id, at, ARM);
        if !mine {
            return;
        }
        if let Some(p) = self.prop_mut(body) {
            p.last = Some((id, p.last.map_or(0.0, |l| l.1)));
        }
        let on = self.fix.radio == 0;
        self.play_station((self.fix.radio + 1) % (STATIONS.len() as u8 + 1));
        self.wink(id, secret::BOOMBOX);
        if on {
            self.racket(id, at);
        }
    }

    /// Un choc fait sauter la station.
    pub(crate) fn jolt_radio(&mut self) {
        if self.fix.radio > 0 {
            self.play_station(self.fix.radio % STATIONS.len() as u8 + 1);
        }
    }

    pub(crate) fn play_station(&mut self, k: u8) {
        self.fix.radio = k;
        let Some(p) = self.boombox() else { return };
        // Porté, il n'a pas de place à lui : c'est au-dessus du porteur que cela se lit.
        let who = p.holder.map_or(p.id, |h| h as BodyId);
        let text = STATIONS.get((k as usize).wrapping_sub(1)).map_or("Clic.".into(), |s| format!("♪ {} ♪", s.name));
        self.say(who, text);
    }

    /// Trois villageois qui dansent, et c'est la fête avant l'heure.
    pub(crate) fn mind_radio(&mut self) {
        let Some(at) = self.music() else { return };
        let dancing = self.folk.iter().filter(|f| f.stance(self.now) == Stance::Dance).count();
        let by = self.boombox().and_then(|p| p.last).map(|l| l.0);
        if let Some(by) = by.filter(|_| dancing >= 3) {
            self.crime(by, Prank::BlockParty, at);
        }
    }
}
