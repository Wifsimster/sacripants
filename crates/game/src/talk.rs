//! Discuter : un mot écrit pour tout le monde, ou la voix pour ceux qui sont tout près.
//!
//! La partie ne sait pas ce qu'il y a dans une trame de voix. Elle en borne la taille, et dit qui est à portée.

use serde::{Deserialize, Serialize};
use world::glam::Vec3;

use crate::play::Game;
use crate::{Event, MAX_PLAYERS, Motion, PlayerId, Snap, Stage, To};

/// La longueur d'un message écrit, en lettres.
pub const MAX_LINE: usize = 120;
/// Messages d'affilée, puis secondes à attendre entre deux.
const BURST: f32 = 4.0;
const EVERY: f32 = 1.5;

/// Au-delà, on n'entend plus personne, en mètres.
pub const EARSHOT: f32 = 20.0;
/// L'hôte relaie d'un peu plus loin : les positions ont toujours un petit retard. C'est donc là que s'arrête une voix.
pub const RELAY: f32 = EARSHOT + 3.0;
/// Millisecondes de voix dans une trame.
pub const VOICE_MS: usize = 20;
/// Octets dans une trame. À 24 kbit/s il en faut 60, et le double quand la voix s'emporte.
pub const MAX_VOICE: usize = 160;
/// Trames par seconde et par joueur : cinquante, et un peu d'avance pour les horloges pressées.
pub const VOICE_RATE: u32 = 60;

/// Octets dans une trame de musique. À 64 kbit/s il en faut 160, et moitié plus dans les passages chargés.
pub const MAX_MUSIC: usize = 240;
/// Trames de musique par seconde, pour qui tient la platine : cinquante, et de quoi rattraper un petit retard.
pub const MUSIC_RATE: u32 = 100;
/// La longueur du titre d'un morceau, en lettres.
pub const MAX_TITLE: usize = 60;

/// Vingt millisecondes de voix, ou de musique. Une trame vide dit que l'on a fini de parler, ou que le morceau est fini.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Voice {
    /// Augmente de un à chaque trame, et repart de zéro après 65 535.
    pub nth: u16,
    pub sound: Vec<u8>,
}

impl Voice {
    pub fn sane(&self) -> bool {
        self.sound.len() <= MAX_VOICE
    }
}

/// Ce qu'un invité envoie sans exiger que cela arrive.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Hurried {
    Motion(Motion),
    Voice(Voice),
    /// Le morceau que l'on passe à l'autoradio.
    Music(Voice),
}

/// Ce que l'hôte envoie de même.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Aired {
    Snap(Snap),
    Voice(PlayerId, Voice),
    Music(PlayerId, Voice),
}

impl Aired {
    pub fn sane(&self) -> bool {
        match self {
            Aired::Snap(s) => s.sane(),
            Aired::Voice(who, v) => (*who as usize) < MAX_PLAYERS && v.sane(),
            Aired::Music(who, v) => (*who as usize) < MAX_PLAYERS && v.sound.len() <= MAX_MUSIC,
        }
    }
}

/// Ce qui ne se voit pas, retourne une ligne, ou se pose sur nos lettres déjà accentuées.
fn sneaky(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}'
        | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
        | '\u{fe00}'..='\u{fe2f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffc}'
        | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}'
        | '\u{300}'..='\u{36f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20ff}')
}

/// Un signe qui se pose sur la lettre d'avant, dans n'importe quelle écriture : la bibliothèque standard n'écrit pas ces
/// signes-là tout seuls, pas plus que les lettres que personne n'a encore inventées.
fn rides(c: char) -> bool {
    !c.is_ascii() && c.escape_debug().len() > 1
}

/// Un message présentable : une ligne, courte, sans rien d'invisible. Peut n'en rien rester.
pub fn tidy_line(text: &str) -> String {
    /// Le thaï et l'hébreu en posent deux sur une lettre. Au-delà, c'est une pile qui déborde sur les lignes d'à côté.
    const PILE: usize = 2;
    let mut pile = 0;
    // Personne n'a besoin de lire un roman avant de n'en garder que le début.
    let seen = text.chars().take(MAX_LINE * 8).map(|c| if c.is_whitespace() { ' ' } else { c });
    let clean = seen.filter(|c| !c.is_control() && !sneaky(*c)).filter(|c| {
        pile = if rides(*c) { pile + 1 } else { 0 };
        pile <= PILE
    });
    let clean: String = clean.collect();
    let line: String = clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_LINE).collect();
    line.trim_end().into()
}

/// Le titre d'un morceau : une ligne présentable, courte, et jamais vide.
pub fn tidy_title(text: &str) -> String {
    let line: String = tidy_line(text).chars().take(MAX_TITLE).collect();
    if line.is_empty() { "Sans titre".into() } else { line.trim_end().into() }
}

/// Ce qu'il reste d'une voix à cette distance, de 1 à 0 : entière à deux pas, plus rien au-delà de la portée.
pub fn carries(far: f32) -> f32 {
    const CLOSE: f32 = 2.5;
    let left = 1.0 - ((far - CLOSE) / (EARSHOT - CLOSE)).clamp(0.0, 1.0);
    if far.is_finite() { left * left } else { 0.0 }
}

impl Game {
    pub(crate) fn chat(&mut self, id: PlayerId, text: &str) {
        let (now, text) = (self.now, tidy_line(text));
        if text.is_empty() {
            return;
        }
        let Some(p) = self.player_mut(id) else { return };
        let next = p.chatted.max(now);
        if next > now + EVERY * (BURST - 0.5) {
            return self.tell(To::One(id), Event::Notice("Doucement, laissez-leur le temps de lire !".into()));
        }
        p.chatted = next + EVERY;
        self.tell(To::All, Event::Chat { player: id, text });
    }

    /// Ceux qui entendent ce joueur parler. À la remise des prix, tout le monde est assis au même endroit.
    pub fn ears(&self, who: PlayerId) -> Vec<PlayerId> {
        let Some(from) = self.player(who).filter(|p| p.info.online).map(|p| p.at) else { return vec![] };
        let gala = matches!(self.stage, Stage::Ceremony(_));
        let near = |at: Vec3| gala || at.distance(from) < RELAY;
        self.players.iter().filter(|p| p.info.online && p.info.id != who && near(p.at)).map(|p| p.info.id).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{Act, Looks, decode, encode};

    fn trio() -> Game {
        let mut g = Game::new(Arc::new(world::Island::new()), 1);
        for id in 0..3 {
            g.join("Lila", Looks::default(), [id; 16]).unwrap();
        }
        g.drain();
        g
    }

    fn chats(g: &mut Game) -> Vec<(PlayerId, String)> {
        let said = |(_, e)| if let Event::Chat { player, text } = e { Some((player, text)) } else { None };
        g.drain().into_iter().filter_map(said).collect()
    }

    #[test]
    fn a_line_is_clean_and_short() {
        assert_eq!(tidy_line("  Où ça ?\tLà-bas,\r\nprès  du phare… "), "Où ça ? Là-bas, près du phare…");
        assert_eq!(tidy_line("\u{202e}ge\u{200b}nt\u{7}il\u{1b}[31m\0"), "gentil[31m");
        assert_eq!(tidy_line("e\u{301}\u{302}\u{303}\u{304}h"), "eh");
        assert_eq!(tidy_line("\u{200b} \n\u{feff}"), "");
        assert_eq!(tidy_line(&"é".repeat(500)), "é".repeat(MAX_LINE));
        assert!(tidy_line(&"a ".repeat(5000)).chars().count() <= MAX_LINE);
        let odd = tidy_line(&format!("{} b", "a".repeat(MAX_LINE - 1)));
        assert!(!odd.ends_with(' '));
        assert_eq!(tidy_line(&odd), odd, "déjà propre, rien ne bouge");
    }

    #[test]
    fn nothing_invisible_and_no_piles() {
        for c in ['\u{3164}', '\u{115f}', '\u{1160}', '\u{2800}', '\u{ffa0}', '\u{180b}', '\u{e0100}', '\u{e01ef}', '\u{e0041}'] {
            assert_eq!(tidy_line(&format!("{c}")), "", "{c:?}");
            assert_eq!(tidy_line(&format!("a{c}b{c}")), "ab", "{c:?}");
        }
        // Une pile thaïe, une cyrillique, une arabe : la lettre et deux signes restent, jamais la tour.
        for (letter, mark) in [('ก', '\u{e49}'), ('ж', '\u{488}'), ('ب', '\u{651}'), ('क', '\u{941}'), ('ש', '\u{5b8}')] {
            let pile: String = [letter].into_iter().chain([mark; 30]).chain([letter]).collect();
            assert_eq!(tidy_line(&pile), format!("{letter}{mark}{mark}{letter}"));
        }
        for fine in ["ที่นี่", "שָׁלוֹם", "Привет !", "日本語", "🎣🔥 c'est \"bon\" \\o/", "Où ça ? Là-bas, à 20 € près…"]
        {
            assert_eq!(tidy_line(fine), fine);
        }
    }

    /// Un invité refuse ce que son hôte n'a pas rangé : ranger deux fois ne doit donc jamais rien changer.
    #[test]
    fn tidying_twice_changes_nothing() {
        let bits: Vec<char> = "ab é  \t\u{301}\u{488}\u{e49}\u{651}\u{200d}\u{3164}\u{202e}\u{fe0f}\u{e0101}👋🏽\u{7}\n".chars().collect();
        let mut dice = 5u32;
        for _ in 0..3000 {
            let text: String = (0..200)
                .map(|_| {
                    dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    bits[(dice >> 16) as usize % bits.len()]
                })
                .collect();
            let once = tidy_line(&text);
            assert_eq!(tidy_line(&once), once, "{text:?}");
            let title = tidy_title(&text);
            assert_eq!(tidy_title(&title), title, "{text:?}");
            assert!((1..=MAX_TITLE).contains(&title.chars().count()));
        }
    }

    /// De quoi reconnaître quelqu'un d'une fois à l'autre, sans rien livrer de ce qui l'identifie.
    #[test]
    fn a_tag_follows_the_person_and_not_the_name() {
        let mut g = trio();
        let tag = |g: &Game, id: PlayerId| g.state().player(id).unwrap().tag;
        let (lila, milo) = (tag(&g, 1), tag(&g, 2));
        assert!(lila != milo && lila != tag(&g, 0));
        g.leave(1);
        g.leave(2);
        // En attendant le départ, une place se libère : ils reviennent dans l'autre sens, sous d'autres noms.
        assert_eq!(g.join("Zoé", Looks::default(), [2; 16]), Ok(1));
        assert_eq!(g.join("Lila", Looks::default(), [1; 16]), Ok(2));
        assert_eq!((tag(&g, 1), tag(&g, 2)), (milo, lila));
        assert_ne!(tag(&trio(), 1), lila, "une autre partie ne reconnaît personne");
        assert_ne!(lila.to_le_bytes(), [1; 8]);
    }

    #[test]
    fn a_chatterbox_is_slowed_down_but_not_silenced() {
        let mut g = trio();
        (0..40).for_each(|k| g.act(1, Act::Chat(format!("message {k}"))));
        let said = chats(&mut g);
        assert_eq!(said.len(), BURST as usize, "{said:?}");
        assert_eq!(said[0], (1, "message 0".into()));
        g.act(2, Act::Chat("Moi aussi".into()));
        g.act(2, Act::Chat("\n\u{202e}".into()));
        assert_eq!(chats(&mut g), [(2, "Moi aussi".into())], "les autres parlent quand ils veulent");
        g.now += EVERY * 1.1;
        (0..5).for_each(|_| g.act(1, Act::Chat("encore".into())));
        assert_eq!(chats(&mut g).len(), 1);
    }

    #[test]
    fn only_the_neighbours_hear() {
        let mut g = trio();
        let at = g.players[0].at;
        g.players[1].at = at + Vec3::X * (EARSHOT - 1.0);
        g.players[2].at = at + Vec3::X * (RELAY + 0.5);
        assert_eq!((g.ears(0), g.ears(1), g.ears(2)), (vec![1], vec![0, 2], vec![1]));
        assert!(g.ears(7).is_empty());
        g.players[1].at = Vec3::splat(f32::NAN);
        assert!(g.ears(0).is_empty());
        g.players[1].at = at;
        g.leave(1);
        assert!(g.ears(0).is_empty() && g.ears(1).is_empty(), "une place vide n'écoute pas");
        g.join("Lila", Looks::default(), [1; 16]).unwrap();
        g.players[1].at = at;
        assert_eq!(g.ears(0), [1], "de retour, on entend de nouveau");
    }

    #[test]
    fn a_voice_fades_then_stops() {
        assert_eq!((carries(0.0), carries(2.0), carries(EARSHOT), carries(500.0)), (1.0, 1.0, 0.0, 0.0));
        assert_eq!((carries(f32::NAN), carries(f32::INFINITY)), (0.0, 0.0));
        assert!((1..40).all(|k| carries(k as f32 * 0.5) >= carries(k as f32 * 0.5 + 0.5)));
        assert!(carries(10.0) > 0.2 && carries(10.0) < 0.5);
    }

    #[test]
    fn hostile_frames_are_seen_through() {
        let v = |n| Voice { nth: 3, sound: vec![1; n] };
        assert!(v(0).sane() && v(MAX_VOICE).sane() && !v(MAX_VOICE + 1).sane());
        assert!(!Aired::Voice(MAX_PLAYERS as u8, v(4)).sane() && Aired::Voice(1, v(4)).sane());
        assert!(Aired::Music(1, v(MAX_MUSIC)).sane() && !Aired::Music(1, v(MAX_MUSIC + 1)).sane());
        assert!(!Aired::Music(MAX_PLAYERS as u8, v(4)).sane());
        // La taille annoncée ment : rien n'est réservé pour elle.
        assert_eq!(decode::<Hurried>(&[1, 0, 0xff, 0xff, 0xff, 0xff, 0x0f, 1, 2]), None);
        assert_eq!(decode::<Hurried>(&encode(&Hurried::Voice(v(9)))), Some(Hurried::Voice(v(9))));
    }
}
