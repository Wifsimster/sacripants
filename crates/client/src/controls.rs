//! Les mains du joueur : clavier, souris ou manette, et la touche que chacun préfère pour chaque geste.
//!
//! Le reste du jeu demande « est-ce que l'on saute ? », jamais « est-ce que la barre d'espace est enfoncée ? ».

use std::collections::BTreeMap;

use bevy::input::ButtonState;
use bevy::input::InputSystems;
use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use game::{BodyId, Event};

use crate::party::{Heard, Party};
use crate::rod::Rod;
use crate::script::Script;
use crate::settings::Settings;
use crate::stroll::Hero;

/// Tout ce que l'on peut faire de ses mains. Les premiers gestes se règlent, les autres mènent les menus et ne bougent pas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Ahead,
    Back,
    Left,
    Right,
    Jump,
    Dash,
    Tiptoe,
    Use,
    More,
    Hit,
    Aim,
    Rod,
    Book,
    Map,
    Zoom,
    Bag,
    Talk,
    Chat,
    // ------------ les menus
    Up,
    Down,
    Prev,
    Next,
    Ok,
    Close,
    Pause,
    /// Rendre la borne ou raccrocher : là, les autres boutons servent à jouer.
    Leave,
    Begin,
    Length,
}

/// Ce que l'on enfonce.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Touch {
    Key(KeyCode),
    Mouse(MouseButton),
}

/// Un geste réglable : son nom, et ce qui le fait au départ. Sans bouton de manette, un stick s'en charge.
pub struct Way {
    pub deed: Deed,
    pub name: &'static str,
    key: Option<Touch>,
    pad: Option<GamepadButton>,
}

impl Way {
    /// Un bouton de manette peut s'en charger. Pour marcher, il faut un stick.
    pub fn presses(&self) -> bool {
        // Écrire à la manette, c'est la roue des phrases, et la croix l'ouvre toujours.
        !matches!(self.deed, Deed::Ahead | Deed::Back | Deed::Left | Deed::Right | Deed::Tiptoe | Deed::Chat)
    }
}

const fn way(deed: Deed, name: &'static str, key: Option<Touch>, pad: Option<GamepadButton>) -> Way {
    Way { deed, name, key, pad }
}

pub const WAYS: [Way; 18] = {
    use GamepadButton as P;
    use KeyCode::*;
    use Touch::{Key as K, Mouse as M};
    [
        way(Deed::Ahead, "Avancer", Some(K(KeyW)), None),
        way(Deed::Back, "Reculer", Some(K(KeyS)), None),
        way(Deed::Left, "Aller à gauche", Some(K(KeyA)), None),
        way(Deed::Right, "Aller à droite", Some(K(KeyD)), None),
        way(Deed::Jump, "Sauter, se débattre", Some(K(Space)), Some(P::South)),
        way(Deed::Dash, "Filer", Some(K(ControlLeft)), Some(P::LeftThumb)),
        way(Deed::Tiptoe, "Sur la pointe des pieds", Some(K(ShiftLeft)), None),
        way(Deed::Use, "Prendre, parler, se servir", Some(K(KeyE)), Some(P::West)),
        way(Deed::More, "L'autre idée", Some(K(KeyF)), Some(P::East)),
        way(Deed::Hit, "Cogner, se servir d'un outil", Some(M(MouseButton::Left)), Some(P::RightTrigger2)),
        way(Deed::Aim, "Lancer, boule de neige", Some(M(MouseButton::Right)), Some(P::LeftTrigger2)),
        way(Deed::Rod, "Canne à pêche", Some(K(KeyR)), Some(P::North)),
        way(Deed::Book, "Carnet", Some(K(Tab)), Some(P::Select)),
        way(Deed::Map, "Carte", Some(K(KeyC)), Some(P::LeftTrigger)),
        way(Deed::Zoom, "Rapprocher la caméra", None, Some(P::RightThumb)),
        way(Deed::Bag, "Besace", Some(K(KeyG)), Some(P::DPadDown)),
        way(Deed::Talk, "Parler aux proches (tenir)", Some(K(KeyV)), Some(P::RightTrigger)),
        way(Deed::Chat, "Écrire un message", Some(K(KeyT)), None),
    ]
};

/// Les menus, et ce qui marche toujours en plus des touches choisies.
const FIXED: [(Deed, &[KeyCode], &[GamepadButton]); 15] = {
    use GamepadButton as P;
    use KeyCode::*;
    [
        (Deed::Ahead, &[ArrowUp], &[]),
        (Deed::Back, &[ArrowDown], &[]),
        (Deed::Left, &[ArrowLeft], &[]),
        (Deed::Right, &[ArrowRight], &[]),
        (Deed::Tiptoe, &[ShiftRight], &[]),
        (Deed::Up, &[ArrowUp], &[P::DPadUp]),
        (Deed::Down, &[ArrowDown], &[P::DPadDown]),
        (Deed::Prev, &[ArrowLeft], &[P::DPadLeft]),
        (Deed::Next, &[ArrowRight], &[P::DPadRight]),
        (Deed::Ok, &[Enter, NumpadEnter], &[P::South]),
        (Deed::Close, &[Escape], &[P::East]),
        (Deed::Pause, &[Escape], &[P::Start]),
        (Deed::Leave, &[Escape], &[P::Select]),
        (Deed::Begin, &[Enter], &[]),
        (Deed::Length, &[KeyL], &[]),
    ]
};

/// Les boutons d'une manette, sous leur nom Xbox.
const PADS: [(GamepadButton, &str); 15] = {
    use GamepadButton as P;
    [
        (P::South, "A"),
        (P::East, "B"),
        (P::West, "X"),
        (P::North, "Y"),
        (P::LeftTrigger, "LB"),
        (P::RightTrigger, "RB"),
        (P::LeftTrigger2, "LT"),
        (P::RightTrigger2, "RT"),
        (P::LeftThumb, "L3"),
        (P::RightThumb, "R3"),
        (P::Select, "Vue"),
        (P::DPadUp, "Croix haut"),
        (P::DPadDown, "Croix bas"),
        (P::DPadLeft, "Croix gauche"),
        (P::DPadRight, "Croix droite"),
    ]
};

/// Ce qui est imprimé sur un clavier français, touche par touche. Les autres claviers corrigent dès que l'on tape.
const KEYS: [(KeyCode, &str); 87] = {
    use KeyCode::*;
    [
        (KeyA, "Q"),
        (KeyB, "B"),
        (KeyC, "C"),
        (KeyD, "D"),
        (KeyE, "E"),
        (KeyF, "F"),
        (KeyG, "G"),
        (KeyH, "H"),
        (KeyI, "I"),
        (KeyJ, "J"),
        (KeyK, "K"),
        (KeyL, "L"),
        (KeyM, ","),
        (KeyN, "N"),
        (KeyO, "O"),
        (KeyP, "P"),
        (KeyQ, "A"),
        (KeyR, "R"),
        (KeyS, "S"),
        (KeyT, "T"),
        (KeyU, "U"),
        (KeyV, "V"),
        (KeyW, "Z"),
        (KeyX, "X"),
        (KeyY, "Y"),
        (KeyZ, "W"),
        (Semicolon, "M"),
        (Comma, ";"),
        (Period, ":"),
        (Slash, "!"),
        (Quote, "Ù"),
        (BracketLeft, "^"),
        (BracketRight, "$"),
        (Minus, ")"),
        (Equal, "="),
        (Backslash, "*"),
        (Backquote, "²"),
        (IntlBackslash, "<"),
        (Space, "Espace"),
        (Tab, "Tab"),
        (CapsLock, "Verr. maj"),
        (ShiftLeft, "Maj"),
        (ShiftRight, "Maj droite"),
        (ControlLeft, "Ctrl"),
        (ControlRight, "Ctrl droite"),
        (AltLeft, "Alt"),
        (AltRight, "Alt Gr"),
        (Backspace, "Retour arr."),
        (Insert, "Inser"),
        (Delete, "Suppr"),
        (Home, "Début"),
        (End, "Fin"),
        (PageUp, "Page haut"),
        (PageDown, "Page bas"),
        (Numpad0, "Num 0"),
        (Numpad1, "Num 1"),
        (Numpad2, "Num 2"),
        (Numpad3, "Num 3"),
        (Numpad4, "Num 4"),
        (Numpad5, "Num 5"),
        (Numpad6, "Num 6"),
        (Numpad7, "Num 7"),
        (Numpad8, "Num 8"),
        (Numpad9, "Num 9"),
        (NumpadAdd, "Num +"),
        (NumpadSubtract, "Num -"),
        (NumpadMultiply, "Num *"),
        (NumpadDivide, "Num /"),
        (NumpadDecimal, "Num ,"),
        (F1, "F1"),
        (F2, "F2"),
        (F3, "F3"),
        (F4, "F4"),
        (F5, "F5"),
        (F6, "F6"),
        (F7, "F7"),
        (F8, "F8"),
        (F9, "F9"),
        (F10, "F10"),
        // Ce qui suit se nomme, mais ne se règle pas.
        (Enter, "Entrée"),
        (NumpadEnter, "Entrée"),
        (Escape, "Échap"),
        (ArrowUp, "Haut"),
        (ArrowDown, "Bas"),
        (ArrowLeft, "Gauche"),
        (ArrowRight, "Droite"),
        (F11, "F11"),
    ]
};

const MICE: [(MouseButton, &str, &str); 5] = [
    (MouseButton::Left, "MouseLeft", "Clic"),
    (MouseButton::Right, "MouseRight", "Clic droit"),
    (MouseButton::Middle, "MouseMiddle", "Clic molette"),
    (MouseButton::Back, "MouseBack", "Souris 4"),
    (MouseButton::Forward, "MouseForward", "Souris 5"),
];

const ROW: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];
const NUMPAD: [KeyCode; 9] = [
    KeyCode::Numpad1,
    KeyCode::Numpad2,
    KeyCode::Numpad3,
    KeyCode::Numpad4,
    KeyCode::Numpad5,
    KeyCode::Numpad6,
    KeyCode::Numpad7,
    KeyCode::Numpad8,
    KeyCode::Numpad9,
];
/// La croix, dans le sens des aiguilles d'une montre.
const CROSS: [GamepadButton; 4] = [GamepadButton::DPadUp, GamepadButton::DPadRight, GamepadButton::DPadDown, GamepadButton::DPadLeft];
/// Les deux gestes de chaque branche de la croix : le second vient si l'on insiste. La branche du bas ouvre la besace ;
/// ses gestes ne reviennent que si l'on donne un autre bouton à celle-ci.
const MOODS: [[game::Emote; 2]; 4] = [
    [game::Emote::Wave, game::Emote::Cheer],
    [game::Emote::Point, game::Emote::Laugh],
    [game::Emote::Sit, game::Emote::Wave],
    [game::Emote::Dance, game::Emote::Sit],
];

/// Les sensibilités que l'on peut choisir, en centièmes : à l'oreille, chaque cran compte autant que le précédent.
const LADDER: [u16; 22] = [5, 10, 15, 20, 25, 30, 40, 50, 60, 70, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400, 500];

/// Le cran d'à côté.
pub fn notch(now: u16, by: i8) -> u16 {
    let k = LADDER.iter().position(|v| *v >= now).unwrap_or(LADDER.len() - 1);
    LADDER[k.saturating_add_signed(by as isize).min(LADDER.len() - 1)]
}

impl Touch {
    /// Le nom sous lequel il s'enregistre.
    fn id(self) -> String {
        match self {
            Touch::Key(k) => format!("{k:?}"),
            Touch::Mouse(m) => MICE.iter().find(|x| x.0 == m).map_or("MouseLeft", |x| x.1).into(),
        }
    }
    fn from_id(id: &str) -> Option<Self> {
        let mouse = MICE.iter().find(|m| m.1 == id).map(|m| Touch::Mouse(m.0));
        mouse.or_else(|| KEYS.iter().find(|k| format!("{:?}", k.0) == id).map(|k| Touch::Key(k.0)))
    }
    /// Les menus, les réponses et les photos gardent leurs touches. Alt aussi : il sert à passer d'une fenêtre à l'autre.
    fn reserved(self) -> bool {
        let Touch::Key(k) = self else { return false };
        let fixed = FIXED.iter().filter(|f| !matches!(f.0, Deed::Length | Deed::Tiptoe)).any(|f| f.1.contains(&k));
        let named = KEYS.iter().any(|x| x.0 == k);
        fixed || ROW.contains(&k) || !named || matches!(k, KeyCode::F11 | KeyCode::AltLeft | KeyCode::AltRight)
    }
}

/// Les touches de quelqu'un : une case par geste réglable.
#[derive(Clone, PartialEq, Debug)]
struct Binds {
    keys: [Option<Touch>; WAYS.len()],
    pads: [Option<GamepadButton>; WAYS.len()],
}

/// Ce qui vient des réglages d'abord, puis les touches de départ qui sont encore libres.
fn settle<T: Copy + PartialEq>(chosen: [Option<T>; WAYS.len()], base: impl Fn(&Way) -> Option<T>) -> [Option<T>; WAYS.len()] {
    let mut out = chosen;
    for (k, w) in WAYS.iter().enumerate() {
        if out[k].is_none() {
            out[k] = base(w).filter(|b| !out.contains(&Some(*b)));
        }
    }
    out
}

impl Binds {
    fn read(set: &Settings) -> Self {
        let name = |w: &Way| format!("{:?}", w.deed);
        let mut keys = [None; WAYS.len()];
        let mut pads = [None; WAYS.len()];
        for (k, w) in WAYS.iter().enumerate() {
            let key = set.keys.get(&name(w)).and_then(|id| Touch::from_id(id)).filter(|t| !t.reserved());
            keys[k] = key.filter(|t| !keys[..k].contains(&Some(*t)));
            let pad = set.pads.get(&name(w)).and_then(|id| PADS.iter().find(|p| p.1 == id)).map(|p| p.0);
            pads[k] = pad.filter(|t| !pads[..k].contains(&Some(*t)));
        }
        Self { keys: settle(keys, |w| w.key), pads: settle(pads, |w| w.pad) }
    }

    /// Ne garde que ce qui diffère du départ.
    fn write(&self, set: &mut Settings) {
        let keep = |all: Vec<(Deed, Option<String>, Option<String>)>| -> BTreeMap<String, String> {
            all.into_iter().filter(|a| a.1 != a.2).filter_map(|(d, now, _)| Some((format!("{d:?}"), now?))).collect()
        };
        let id = |b: Option<GamepadButton>| PADS.iter().find(|p| Some(p.0) == b).map(|p| p.1.to_string());
        set.keys = keep(WAYS.iter().zip(self.keys).map(|(w, t)| (w.deed, t.map(Touch::id), w.key.map(Touch::id))).collect());
        set.pads = keep(WAYS.iter().zip(self.pads).map(|(w, t)| (w.deed, id(t), id(w.pad))).collect());
    }
}

/// Donne ce bouton à ce geste. S'il servait déjà, les deux gestes échangent.
fn give<T: Copy + PartialEq>(all: &mut [Option<T>; WAYS.len()], k: usize, what: T) -> Option<usize> {
    let other = all.iter().position(|t| *t == Some(what)).filter(|o| *o != k);
    if let Some(o) = other {
        all[o] = all[k];
    }
    all[k] = Some(what);
    other
}

/// Une touche dessinée, qui suit les réglages et ce que l'on a en main.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Cap {
    /// Celle de ce geste, au clavier ou à la manette selon ce qui sert.
    Of(Deed),
    /// Toujours celle du clavier, ou toujours celle de la manette : pour la page des réglages.
    Key(Deed),
    Pad(Deed),
    /// Ce qui fait marcher, ce qui choisit dans une page, et les gestes de 1 à 6.
    Walk,
    Arrows,
    /// Les quatre lettres qui valent les flèches devant un écran, à leur place sur le clavier.
    Letters,
    Moods,
    /// Une touche qui ne se règle pas, et le bouton qui fait la même chose.
    Fixed(&'static str, GamepadButton),
    Plain(&'static str),
    /// Ce qui tourne les pages.
    Pages,
    /// Ce bouton de manette, toujours, ou seulement si l'on en tient une.
    Button(GamepadButton),
    Only(GamepadButton),
}

/// Ce que montre une touche dessinée.
#[derive(Clone, PartialEq, Debug)]
pub enum Glyph {
    Text(String),
    /// Un bouton de la manette, et ce qui est écrit dessus.
    Button(GamepadButton, &'static str),
    Stick(&'static str),
    /// On attend que le joueur enfonce quelque chose.
    Wait,
    Nothing,
}

/// Le réglage en cours : quel geste, et pour la manette ou non.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ear {
    Shut,
    Open(usize, bool),
    /// Tout doit être relâché avant de rendre les commandes : la touche qui vient d'être choisie ne doit rien déclencher.
    /// Mais pas plus d'une seconde : un bouton peut être coincé.
    Closing(u8, f32),
}

/// Ce qui mène les menus.
const NAV: u32 = 1 << Deed::Up as u32 | 1 << Deed::Down as u32 | 1 << Deed::Prev as u32 | 1 << Deed::Next as u32;

#[derive(Resource)]
pub struct Controls {
    binds: Binds,
    /// Ce qui est imprimé ailleurs que sur un clavier français.
    layout: BTreeMap<String, String>,
    /// Un accent attend sa lettre : elle ne dira rien de ce qui est imprimé sur la touche.
    dead: bool,
    down: u32,
    hit: u32,
    /// Vers où l'on marche : à droite, et devant. Un stick à peine poussé donne une petite longueur.
    pub walk: Vec2,
    /// Le stick droit, de -1 à 1.
    pub gaze: Vec2,
    /// Boutons bruts de la manette, pour les écrans qui s'en servent autrement.
    held: u32,
    struck: u32,
    /// Pareil pour les quatre directions, à la croix comme au stick, dans l'ordre de `CROSS`.
    leans: u8,
    leant: u8,
    /// Le chiffre tapé, à partir de zéro.
    pub number: Option<u8>,
    /// Le geste demandé à la croix.
    pub mood: Option<game::Emote>,
    last_mood: (usize, f32, usize),
    /// Une manette est branchée, et c'est elle qui a servi en dernier.
    pub plugged: bool,
    pub pad: bool,
    ear: Ear,
    /// Change quand les touches dessinées sont à refaire.
    pub looks: u32,
    /// Répétition d'une direction tenue, dans les menus.
    again: f32,
    /// Directions qui étaient déjà tenues quand la page s'est ouverte : elles attendent d'être relâchées.
    numb: u32,
    /// Ce que la page des réglages a à dire.
    pub note: String,
    /// On écrit un message : le clavier et la manette ne font plus rien d'autre.
    pub writing: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            binds: Binds { keys: settle([None; WAYS.len()], |w| w.key), pads: settle([None; WAYS.len()], |w| w.pad) },
            layout: BTreeMap::new(),
            dead: false,
            down: 0,
            hit: 0,
            walk: Vec2::ZERO,
            gaze: Vec2::ZERO,
            held: 0,
            struck: 0,
            leans: 0,
            leant: 0,
            number: None,
            mood: None,
            last_mood: (0, -9.0, 0),
            plugged: false,
            pad: false,
            ear: Ear::Shut,
            looks: 0,
            again: 0.0,
            numb: 0,
            note: String::new(),
            writing: false,
        }
    }
}

fn nth(b: GamepadButton) -> Option<usize> {
    PADS.iter().position(|p| p.0 == b)
}

fn drawn(b: GamepadButton) -> Glyph {
    Glyph::Button(b, nth(b).map_or("", |k| PADS[k].1))
}

impl Controls {
    pub fn down(&self, d: Deed) -> bool {
        self.down & (1 << d as u32) != 0
    }
    pub fn hit(&self, d: Deed) -> bool {
        self.hit & (1 << d as u32) != 0
    }
    pub fn pad_down(&self, b: GamepadButton) -> bool {
        nth(b).is_some_and(|k| self.held & (1 << k) != 0) || b == GamepadButton::Start && self.held & START != 0
    }
    pub fn pad_hit(&self, b: GamepadButton) -> bool {
        nth(b).is_some_and(|k| self.struck & (1 << k) != 0) || b == GamepadButton::Start && self.struck & START != 0
    }
    /// Un bouton quelconque vient d'être enfoncé.
    pub fn pad_any(&self) -> bool {
        self.struck != 0
    }
    /// La croix est tenue, par une branche qui ne sert pas déjà à autre chose.
    pub fn crossed(&self) -> bool {
        CROSS.iter().any(|b| self.pad_down(*b) && !self.binds.pads.contains(&Some(*b)))
    }
    /// Une direction, à la croix ou au stick : tenue, et tout juste prise.
    pub fn lean(&self, b: GamepadButton) -> (bool, bool) {
        let k = CROSS.iter().position(|c| *c == b).unwrap_or(0);
        (self.leans & (1 << k) != 0, self.leant & (1 << k) != 0)
    }
    /// Cet appui a servi : rien d'autre ne doit y répondre.
    pub fn eat(&mut self) {
        (self.hit, self.struck, self.leant, self.number, self.mood) = (0, 0, 0, None, None);
    }
    /// Plus rien n'est enfoncé ni poussé, le temps de cette image.
    pub fn still(&mut self) {
        self.eat();
        (self.down, self.held, self.leans, self.walk, self.gaze) = (0, 0, 0, Vec2::ZERO, Vec2::ZERO);
    }
    /// Une page s'ouvre : on courait peut-être, ce n'est pas une raison pour la faire défiler.
    pub fn forget(&mut self) {
        self.numb |= self.down & NAV;
    }

    /// Attend la nouvelle touche de ce geste.
    pub fn listen(&mut self, k: usize, pad: bool) {
        self.ear = Ear::Open(k, pad);
        self.looks += 1;
        self.note = match pad {
            true if !self.plugged => "Branchez une manette, puis enfoncez un bouton. Échap pour renoncer.".into(),
            true => "Enfoncez un bouton de la manette. Un clic, Échap ou Menu pour renoncer.".into(),
            false => "Enfoncez une touche, ou un bouton de la souris. Échap pour renoncer.".into(),
        };
    }
    /// Une touche est attendue, ou vient à peine de l'être : aucun bouton de la page ne doit répondre.
    pub fn listening(&self) -> bool {
        self.ear != Ear::Shut
    }
    pub fn hush(&mut self) {
        if self.listening() {
            self.looks += 1;
        }
        self.ear = Ear::Shut;
        self.note.clear();
    }
    /// Remet toutes les touches comme au premier jour.
    pub fn reset(&mut self, set: &mut Settings) {
        (set.keys, set.pads) = default();
        self.binds = Binds::read(set);
        self.looks += 1;
        self.note = "Toutes les touches sont revenues à leur place.".into();
    }

    fn label(&self, t: Touch) -> String {
        match t {
            Touch::Mouse(_) => MICE.iter().find(|m| Touch::Mouse(m.0) == t).map_or("Souris", |m| m.2).into(),
            Touch::Key(k) => {
                let plain = || KEYS.iter().find(|x| x.0 == k).map_or("?", |x| x.1).to_string();
                self.layout.get(&format!("{k:?}")).cloned().unwrap_or_else(plain)
            }
        }
    }
    fn key(&self, d: Deed) -> Option<Touch> {
        let own = WAYS.iter().position(|w| w.deed == d).and_then(|k| self.binds.keys[k]);
        let free = |t: &Touch| !self.binds.keys.contains(&Some(*t));
        own.or_else(|| FIXED.iter().find(|f| f.0 == d)?.1.iter().map(|c| Touch::Key(*c)).find(free))
    }
    fn button(&self, d: Deed) -> Option<GamepadButton> {
        let own = WAYS.iter().position(|w| w.deed == d).and_then(|k| self.binds.pads[k]);
        own.or_else(|| FIXED.iter().find(|f| f.0 == d)?.2.first().copied())
    }

    /// Le nom de la touche de ce geste, pour une phrase.
    pub fn name(&self, d: Deed) -> String {
        if self.pad {
            let b = self.button(d);
            return b.and_then(nth).map_or(if b.is_some() { "Menu" } else { "le stick" }, |k| PADS[k].1).into();
        }
        self.key(d).map_or("?".into(), |t| self.label(t))
    }

    pub fn glyph(&self, cap: Cap) -> Vec<Glyph> {
        let key = |d: Deed| match self.key(d) {
            Some(t) => Glyph::Text(self.label(t)),
            // La vue n'a pas de touche au départ : c'est la molette qui la règle.
            None if d == Deed::Zoom => Glyph::Text("Molette".into()),
            None => Glyph::Nothing,
        };
        use Deed::{Ahead, Back, Left, Right, Tiptoe};
        let walks = matches!(cap, Cap::Of(Ahead | Back | Left | Right | Tiptoe) | Cap::Pad(Ahead | Back | Left | Right | Tiptoe));
        let pad = |d: Deed| match self.button(d) {
            Some(b) => drawn(b),
            None if walks => Glyph::Stick("L"),
            None if d == Deed::Chat => drawn(GamepadButton::DPadUp),
            None => Glyph::Nothing,
        };
        let waits = |d: Deed, side: bool| matches!(self.ear, Ear::Open(k, s) if WAYS[k].deed == d && s == side);
        match cap {
            Cap::Key(d) if waits(d, false) => vec![Glyph::Wait],
            Cap::Pad(d) if waits(d, true) => vec![Glyph::Wait],

            Cap::Key(d) => vec![key(d)],
            Cap::Pad(d) => vec![pad(d)],
            Cap::Of(d) if self.pad => vec![pad(d)],
            Cap::Of(d) => vec![key(d)],
            Cap::Walk if self.pad => vec![Glyph::Stick("L")],
            Cap::Walk => {
                let all = [Deed::Ahead, Deed::Left, Deed::Back, Deed::Right].map(|d| self.key(d).map_or("?".into(), |t| self.label(t)));
                // « ZQSD » tient sur une seule touche ; « Num 8 Num 4… », non.
                let short = all.iter().all(|t| t.chars().count() == 1);
                if short { vec![Glyph::Text(all.concat())] } else { all.into_iter().map(Glyph::Text).collect() }
            }
            Cap::Pages if self.pad => vec![drawn(GamepadButton::DPadLeft), drawn(GamepadButton::DPadRight)],
            Cap::Pages => vec![key(Left), key(Right)],
            Cap::Button(b) => vec![drawn(b)],
            Cap::Only(b) => {
                if self.pad {
                    vec![drawn(b)]
                } else {
                    vec![]
                }
            }
            Cap::Arrows if self.pad => vec![Glyph::Stick("L")],
            Cap::Arrows => vec![Glyph::Text("Flèches".into())],
            Cap::Letters if self.pad => vec![drawn(GamepadButton::DPadUp)],
            Cap::Letters => {
                let four = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
                vec![Glyph::Text(four.map(|k| self.label(Touch::Key(k))).concat())]
            }
            Cap::Moods if self.pad => vec![drawn(GamepadButton::DPadUp)],
            Cap::Moods => vec![Glyph::Text("1 à 6".into())],
            Cap::Fixed(_, b) if self.pad => vec![drawn(b)],
            Cap::Fixed(text, _) | Cap::Plain(text) => vec![Glyph::Text(text.into())],
        }
    }
}

/// Le bouton Menu ne se règle pas : il a sa place à part.
const START: u32 = 1 << 31;

/// Zone morte ronde, et course ramenée de 0 à 1.
fn stick(v: Vec2) -> Vec2 {
    const DEAD: f32 = 0.2;
    let long = v.length();
    if long <= DEAD { Vec2::ZERO } else { v / long * ((long - DEAD) / (0.95 - DEAD)).min(1.0) }
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_systems(PreUpdate, read.after(InputSystems).after(crate::script::Played))
            .add_systems(Update, rumble);
    }
}

type Devices<'w> = (Res<'w, ButtonInput<KeyCode>>, ResMut<'w, ButtonInput<MouseButton>>, Res<'w, AccumulatedMouseMotion>);

pub fn read(
    (time, script): (Res<Time<Real>>, Option<Res<Script>>),
    (keys, mut mouse, motion): Devices,
    (pads, window): (Query<&Gamepad>, Query<&Window, With<PrimaryWindow>>),
    mut typed: MessageReader<KeyboardInput>,
    mut set: ResMut<Settings>,
    mut me: ResMut<Controls>,
) {
    let me = &mut *me;
    // Une manette parle à toutes les fenêtres à la fois : la nôtre n'écoute que quand on la regarde.
    let awake = script.is_some() || window.single().is_ok_and(|w| w.focused);
    if !awake && mouse.get_pressed().next().is_some() {
        // Bevy relâche le clavier quand on passe à une autre fenêtre, mais pas la souris : relâchée ailleurs, elle resterait
        // enfoncée ici.
        mouse.release_all();
    }
    if set.is_changed() {
        let binds = Binds::read(&set);
        if binds != me.binds || set.layout != me.layout {
            (me.binds, me.layout) = (binds, set.layout.clone());
            me.looks += 1;
        }
    }
    for k in typed.read().filter(|k| k.state == ButtonState::Pressed && !k.repeat) {
        // Un tréma, puis E : cela donne « ë », et la touche s'appelle toujours E.
        let bent = match k.logical_key {
            Key::Dead(_) => std::mem::replace(&mut me.dead, true),
            Key::Character(_) | Key::Space => std::mem::take(&mut me.dead),
            _ => false,
        };
        if let Some((id, sign)) = printed(k, &keys, &me.layout).filter(|_| !bent) {
            set.layout.insert(id, sign);
            set.save();
            me.layout.clone_from(&set.layout);
            me.looks += 1;
        }
    }

    let plugged = !pads.is_empty();
    let pads: Vec<&Gamepad> = pads.iter().filter(|_| awake).collect();
    let held = |b: GamepadButton| pads.iter().any(|p| p.pressed(b));
    let struck = |b: GamepadButton| pads.iter().any(|p| p.just_pressed(b));
    let bits = |f: &dyn Fn(GamepadButton) -> bool| {
        let all = PADS.iter().enumerate().filter(|(_, p)| f(p.0)).fold(0, |a, (k, _)| a | 1 << k);
        all | if f(GamepadButton::Start) { START } else { 0 }
    };
    let sum = |f: fn(&Gamepad) -> Vec2| stick(pads.iter().map(|p| f(p)).sum::<Vec2>());
    let (left, right) = (sum(Gamepad::left_stick), sum(Gamepad::right_stick));

    // La main change d'outil : les touches dessinées suivent.
    let was = me.pad;
    let by_pad = pads.iter().any(|p| p.get_just_pressed().next().is_some()) || left != Vec2::ZERO || right != Vec2::ZERO;
    let by_hand = keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || motion.delta.length() > 3.0;
    if by_pad || by_hand || !plugged {
        me.pad = by_pad;
    }
    if me.pad != was {
        me.looks += 1;
    }
    me.plugged = plugged;

    let quiet = Controls::still;
    if me.writing {
        return quiet(me);
    }
    match me.ear {
        Ear::Shut => {}
        Ear::Open(k, pad) => {
            if pad && mouse.get_just_pressed().next().is_some() {
                // On a changé d'avis : ce clic va où il veut.
                me.hush();
                return quiet(me);
            }
            let stop = keys.just_pressed(KeyCode::Escape) || struck(GamepadButton::Start);
            let what = if pad {
                PADS.iter().find(|p| struck(p.0)).map(|p| me.choose_button(k, p.0))
            } else {
                let key = keys.get_just_pressed().next().map(|k| Touch::Key(*k));
                let click = MICE.iter().find(|m| mouse.just_pressed(m.0)).map(|m| Touch::Mouse(m.0));
                key.or(click).filter(|_| !stop).map(|t| me.choose_key(k, t))
            };
            if stop {
                me.note.clear();
            }
            if stop || what == Some(true) {
                me.binds.write(&mut set);
                set.save();
                me.ear = Ear::Closing(2, 1.0);
                me.looks += 1;
            }
            return quiet(me);
        }
        Ear::Closing(n, left) => {
            let left = left - time.delta_secs();
            let calm = keys.get_pressed().next().is_none() && mouse.get_pressed().next().is_none();
            let calm = calm && pads.iter().all(|p| p.get_pressed().next().is_none());
            me.ear = match n {
                _ if left <= 0.0 => Ear::Shut,
                _ if !calm => Ear::Closing(2, left),
                0 => Ear::Shut,
                n => Ear::Closing(n - 1, left),
            };
            return quiet(me);
        }
    }

    let (mut down, mut hit) = (0u32, 0u32);
    let mut mark = |d: Deed, pressed: bool, just: bool| {
        down |= (pressed as u32) << d as u32;
        hit |= (just as u32) << d as u32;
    };
    for (k, w) in WAYS.iter().enumerate() {
        match me.binds.keys[k] {
            Some(Touch::Key(c)) => mark(w.deed, keys.pressed(c), keys.just_pressed(c)),
            Some(Touch::Mouse(b)) => mark(w.deed, mouse.pressed(b), mouse.just_pressed(b)),
            None => {}
        }
        if let Some(b) = me.binds.pads[k] {
            mark(w.deed, held(b), struck(b));
        }
    }
    let own = me.binds.keys;
    let taken = |c: KeyCode| own.contains(&Some(Touch::Key(c)));
    for (d, codes, buttons) in FIXED {
        // Une touche que l'on s'est choisie ne sert plus qu'à cela.
        for c in codes.iter().filter(|c| !taken(**c)) {
            mark(d, keys.pressed(*c), keys.just_pressed(*c));
        }
        for b in buttons {
            mark(d, held(*b), struck(*b));
        }
    }
    // Dans les menus, le stick vaut la croix.
    let mut leans = 0;
    for (k, (d, way)) in [(Deed::Up, left.y), (Deed::Next, left.x), (Deed::Down, -left.y), (Deed::Prev, -left.x)].into_iter().enumerate() {
        let was = me.leans & (1 << k) != 0;
        let now = held(CROSS[k]) || way > if was { 0.35 } else { 0.6 };
        leans |= (now as u8) << k;
        mark(d, now, now && !was);
    }
    (me.leans, me.leant) = (leans, leans & !me.leans);
    me.numb &= down;
    (down, hit) = (down & !me.numb, hit & !me.numb);
    // Et une direction tenue se répète.
    if down & NAV == 0 || hit & NAV != 0 {
        me.again = 0.45;
    } else {
        me.again -= time.delta_secs();
        if me.again <= 0.0 {
            me.again = 0.11;
            hit |= down & NAV;
        }
    }

    let axis = |a: Deed, b: Deed| (down >> a as u32 & 1) as f32 - (down >> b as u32 & 1) as f32;
    let step = vec2(axis(Deed::Right, Deed::Left), axis(Deed::Ahead, Deed::Back));
    me.walk = if step == Vec2::ZERO { left } else { step };
    // Une petite course pour viser, une grande pour se retourner.
    me.gaze = right * right.length();
    (me.down, me.hit, me.held, me.struck) = (down, hit, bits(&held), bits(&struck));
    let typed = |row: &[KeyCode; 9]| row.iter().position(|c| keys.just_pressed(*c) && !taken(*c));
    me.number = typed(&ROW).or(typed(&NUMPAD)).map(|k| k as u8);
    let busy = me.binds.pads;
    me.mood = CROSS.iter().position(|b| struck(*b) && !busy.contains(&Some(*b))).map(|k| {
        let now = time.elapsed_secs();
        let (last, when, n) = me.last_mood;
        let n = if last == k && now < when + 2.2 { (n + 1) % 2 } else { 0 };
        me.last_mood = (k, now, n);
        MOODS[k][n]
    });
}

/// Ce que cette touche porte sur ce clavier-ci, si c'est nouveau.
fn printed(k: &KeyboardInput, keys: &ButtonInput<KeyCode>, known: &BTreeMap<String, String>) -> Option<(String, String)> {
    let Key::Character(text) = &k.logical_key else { return None };
    let mut signs = text.chars();
    let (Some(c), None) = (signs.next(), signs.next()) else { return None };
    let base = KEYS.iter().find(|x| x.0 == k.key_code)?.1;
    // Un signe dépend de Maj, une lettre non.
    let mixed = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::AltLeft, KeyCode::AltRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::CapsLock]);
    if base.chars().count() != 1 || c.is_whitespace() || c.is_control() || mixed || shift && !c.is_alphabetic() {
        return None;
    }
    let sign = c.to_uppercase().to_string();
    let id = format!("{:?}", k.key_code);
    let now = known.get(&id).map_or(base, String::as_str);
    (now != sign).then_some((id, sign))
}

impl Controls {
    /// Vrai si la touche est acceptée.
    fn choose_key(&mut self, k: usize, t: Touch) -> bool {
        let name = self.label(t);
        if t.reserved() {
            self.note = "Cette touche est prise par les menus, les réponses ou Windows. Une autre ?".into();
            return false;
        }
        let other = give(&mut self.binds.keys, k, t);
        self.tell(k, other, &name, other.and_then(|o| self.binds.keys[o]).map(|t| self.label(t)));
        true
    }
    fn choose_button(&mut self, k: usize, b: GamepadButton) -> bool {
        if CROSS.contains(&b) {
            self.note = "La croix sert aux gestes et aux réponses. Un autre bouton ?".into();
            return false;
        }
        let name = |b: GamepadButton| nth(b).map_or("?", |k| PADS[k].1).to_string();
        let other = give(&mut self.binds.pads, k, b);
        self.tell(k, other, &name(b), other.and_then(|o| self.binds.pads[o]).map(name));
        true
    }
    fn tell(&mut self, k: usize, other: Option<usize>, name: &str, left: Option<String>) {
        self.note = match (other, left) {
            (None, _) => format!("{} : {name}.", WAYS[k].name),
            (Some(o), Some(left)) => format!("{} : {name}. En échange, {} : {left}.", WAYS[k].name, WAYS[o].name),
            (Some(o), None) => format!("{} : {name}. Attention, plus rien pour : {}.", WAYS[k].name, WAYS[o].name),
        };
    }
}

// ------------------------------------------------------------ la manette tremble

/// Force, finesse et durée d'une secousse.
fn jolt(e: &Event, me: BodyId, at: Vec3) -> Option<(f32, f32, f32)> {
    let near = |p: &[f32; 3], reach: f32| (1.0 - Vec3::from(*p).distance(at) / reach).max(0.0);
    let (strong, weak, long) = match e {
        Event::Ko { id } if *id == me => (0.9, 0.6, 0.45),
        Event::Caught { player, .. } if *player as BodyId == me => (0.7, 0.4, 0.4),
        Event::Punch { by, hit: true, .. } if *by as BodyId == me => (0.35, 0.5, 0.12),
        Event::Punch { at: p, hit: true, .. } => (0.6 * near(p, 2.5), 0.3 * near(p, 2.5), 0.16),
        Event::Catch { player, .. } if *player as BodyId == me => (0.3, 0.8, 0.35),
        Event::Throw { player } if *player as BodyId == me => (0.0, 0.35, 0.1),
        Event::Burst { at: p, .. } => (0.8 * near(p, 9.0), 0.5 * near(p, 9.0), 0.25),
        Event::Thud { at: p, force } => (force * near(p, 7.0), 0.0, 0.14),
        _ => return None,
    };
    (strong + weak > 0.08).then_some((strong, weak, long))
}

fn rumble(
    time: Res<Time<Real>>,
    (party, hero, rod): (Res<Party>, Res<Hero>, Res<Rod>),
    (set, me): (Res<Settings>, Res<Controls>),
    pads: Query<Entity, With<Gamepad>>,
    mut heard: MessageReader<Heard>,
    mut out: MessageWriter<GamepadRumbleRequest>,
    (mut bit, mut next): (Local<bool>, Local<f32>),
) {
    let now = time.elapsed_secs();
    let mut all: Vec<_> = heard.read().filter_map(|Heard(e)| jolt(e, party.me as BodyId, hero.walker.at)).collect();
    // Ça mord : un coup sec dans le poignet. Puis la ligne vibre, d'autant plus qu'elle est près de casser.
    let bites = rod.bites(party.me);
    if bites && !*bit {
        all.push((0.8, 0.8, 0.25));
    }
    *bit = bites;
    if let Some(f) = rod.fight.as_ref().filter(|_| now > *next) {
        *next = now + 0.12;
        all.push((0.0, 0.08 + f.strain.clamp(0.0, 1.0).powi(2) * 0.8, 0.14));
    }
    if !me.pad || !set.rumble {
        return;
    }
    for gamepad in &pads {
        for (strong, weak, long) in &all {
            let intensity = GamepadRumbleIntensity { strong_motor: strong.clamp(0.0, 1.0), weak_motor: weak.clamp(0.0, 1.0) };
            out.write(GamepadRumbleRequest::Add { duration: std::time::Duration::from_secs_f32(*long), intensity, gamepad });
        }
    }
}

/// Un vrai clavier et une vraie manette, au bout de fils que tirent les essais.
#[cfg(test)]
pub mod wires {
    use bevy::input::InputPlugin;
    use bevy::input::gamepad::{
        GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
    };
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    pub struct Desk {
        pub app: App,
        pub pad: Entity,
    }

    impl Desk {
        pub fn new() -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, InputPlugin)).init_resource::<Controls>().insert_resource(Settings::default());
            app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16)));
            app.add_systems(PreUpdate, read.after(InputSystems));
            app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
            let mut desk = Self { app, pad: Entity::PLACEHOLDER };
            desk.pad = desk.plug();
            desk
        }
        pub fn plug(&mut self) -> Entity {
            let gamepad = self.app.world_mut().spawn_empty().id();
            let connection = GamepadConnection::Connected { name: "essai".into(), vendor_id: None, product_id: None };
            self.app.world_mut().write_message(GamepadConnectionEvent { gamepad, connection });
            self.wait(2);
            gamepad
        }
        pub fn wait(&mut self, frames: u32) {
            (0..frames).for_each(|_| self.app.update());
        }
        pub fn button(&mut self, pad: Entity, b: GamepadButton, down: bool) {
            let e = RawGamepadButtonChangedEvent::new(pad, b, down as u8 as f32);
            self.app.world_mut().write_message(RawGamepadEvent::Button(e));
            self.app.update();
        }
        pub fn push(&mut self, y: f32) {
            let e = RawGamepadAxisChangedEvent::new(self.pad, GamepadAxis::LeftStickY, y);
            self.app.world_mut().write_message(RawGamepadEvent::Axis(e));
            self.app.update();
        }
        pub fn key(&mut self, key_code: KeyCode, logical_key: Key, down: bool) {
            let window = self.app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(self.app.world()).unwrap();
            let state = if down { ButtonState::Pressed } else { ButtonState::Released };
            self.app.world_mut().write_message(KeyboardInput { key_code, logical_key, state, text: None, repeat: false, window });
            self.app.update();
        }
        pub fn window(&mut self) -> Entity {
            self.app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(self.app.world()).unwrap()
        }
        pub fn letter(&mut self, code: KeyCode, sign: &str) {
            self.key(code, Key::Character(sign.into()), true);
            self.key(code, Key::Character(sign.into()), false);
        }
        pub fn now(&self) -> &Controls {
            self.app.world().resource()
        }
        pub fn edit(&mut self) -> Mut<'_, Controls> {
            self.app.world_mut().resource_mut()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::wires::Desk;
    use super::*;

    fn fresh() -> Settings {
        Settings::default()
    }

    /// Un clavier américain se fait connaître en tapant, une fois pour toutes ; un prénom à tréma ne change rien.
    #[test]
    fn keys_tell_what_they_are() {
        let mut d = Desk::new();
        for (k, s) in [(KeyCode::KeyW, "w"), (KeyCode::KeyA, "a"), (KeyCode::KeyS, "s"), (KeyCode::KeyD, "d")] {
            d.letter(k, s);
        }
        assert_eq!(d.now().glyph(Cap::Walk), [Glyph::Text("WASD".into())]);
        let looks = d.now().looks;
        d.letter(KeyCode::KeyW, "w");
        assert_eq!(d.now().looks, looks, "déjà su");
        d.key(KeyCode::BracketLeft, Key::Dead(Some('¨')), true);
        d.key(KeyCode::ShiftLeft, Key::Shift, true);
        d.letter(KeyCode::KeyE, "Ë");
        assert_eq!(d.now().name(Deed::Use), "E");
        d.letter(KeyCode::KeyE, "f");
        assert_eq!(d.now().name(Deed::Use), "F", "une seule lettre pardonnée par accent");
    }

    /// On met en pause en pleine course : le menu ne défile pas tant que l'on n'a pas relâché.
    #[test]
    fn a_page_opened_on_the_run_stays_put() {
        let mut d = Desk::new();
        d.push(1.0);
        d.key(KeyCode::ArrowDown, Key::ArrowDown, true);
        d.wait(60);
        d.edit().forget();
        d.edit().forget();
        for _ in 0..90 {
            d.wait(1);
            assert!(!d.now().hit(Deed::Up) && !d.now().hit(Deed::Down));
        }
        assert!(d.now().down(Deed::Back) && d.now().walk != Vec2::ZERO, "les jambes, elles, courent toujours");
        d.push(0.0);
        d.push(1.0);
        assert!(d.now().hit(Deed::Up), "après un relâchement, tout remarche");
    }

    #[test]
    fn both_shifts_tiptoe_until_one_is_taken() {
        let mut d = Desk::new();
        d.key(KeyCode::ShiftRight, Key::Shift, true);
        assert!(d.now().down(Deed::Tiptoe));
        assert!(d.edit().choose_key(Deed::Rod as usize, Touch::Key(KeyCode::ShiftRight)));
        d.wait(1);
        assert!(!d.now().down(Deed::Tiptoe) && d.now().down(Deed::Rod));
    }

    /// Réattribuer un bouton rend toujours la main : à qui change d'avis, et même avec une manette au bouton coincé.
    #[test]
    fn rebinding_always_ends() {
        let mut d = Desk::new();
        let (pad, broken) = (d.pad, d.plug());
        d.button(broken, GamepadButton::RightThumb, true);
        d.edit().listen(Deed::Jump as usize, true);
        d.button(pad, GamepadButton::RightTrigger, true);
        d.button(pad, GamepadButton::RightTrigger, false);
        assert!(d.now().listening());
        d.wait(80);
        assert!(!d.now().listening() && d.now().button(Deed::Jump) == Some(GamepadButton::RightTrigger));

        d.edit().listen(Deed::Jump as usize, true);
        d.app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        d.app.world_mut().run_system_cached(read).unwrap();
        assert!(!d.now().listening(), "un clic renonce");

        // Alt+Tab pendant l'attente ne donne pas Alt à un geste.
        d.edit().listen(Deed::Jump as usize, false);
        d.key(KeyCode::AltLeft, Key::Alt, true);
        assert!(d.now().listening() && d.now().key(Deed::Jump) == Some(Touch::Key(KeyCode::Space)));
    }

    /// Un bouton de la souris fait parler. On passe à une autre fenêtre, on y relâche le bouton : Bevy n'en sait jamais rien.
    #[test]
    fn a_mouse_button_does_not_stay_down_behind_another_window() {
        let mut d = Desk::new();
        assert!(d.edit().choose_key(Deed::Talk as usize, Touch::Mouse(MouseButton::Back)));
        let window = d.window();
        let press = |d: &mut Desk, state| {
            d.app.world_mut().write_message(bevy::input::mouse::MouseButtonInput { button: MouseButton::Back, state, window });
            d.wait(1);
        };
        press(&mut d, ButtonState::Pressed);
        assert!(d.now().hit(Deed::Talk));
        d.wait(5);
        assert!(d.now().down(Deed::Talk));
        let front = |d: &mut Desk, focused| {
            d.app.world_mut().get_mut::<Window>(window).unwrap().focused = focused;
            d.wait(1);
        };
        front(&mut d, false);
        assert!(!d.now().down(Deed::Talk));
        front(&mut d, true);
        assert!(!d.now().down(Deed::Talk), "de retour, il faut appuyer de nouveau");
        press(&mut d, ButtonState::Pressed);
        assert!(d.now().hit(Deed::Talk) && d.now().down(Deed::Talk));
    }

    #[test]
    fn every_deed_has_its_own_key() {
        let b = Binds::read(&fresh());
        for (k, w) in WAYS.iter().enumerate() {
            assert_eq!(b.keys[k], w.key, "{}", w.name);
            assert_eq!(b.pads[k], w.pad, "{}", w.name);
            assert_eq!(WAYS[k].deed as usize, k, "les gestes réglables viennent en premier, dans l'ordre");
            assert!(w.key.is_none_or(|t| !t.reserved() && Touch::from_id(&t.id()) == Some(t)), "{}", w.name);
        }
        for (k, _) in KEYS {
            assert_eq!(Touch::from_id(&format!("{k:?}")), Some(Touch::Key(k)));
        }
        assert!((Deed::Length as u32) < 32);
    }

    #[test]
    fn swapping_and_remembering() {
        let mut c = Controls::default();
        let (jump, usage) = (Deed::Jump as usize, Deed::Use as usize);
        assert!(c.choose_key(jump, Touch::Key(KeyCode::KeyE)));
        assert_eq!(c.binds.keys[usage], Some(Touch::Key(KeyCode::Space)), "les deux gestes échangent");
        assert!(c.note.contains("Espace"), "{}", c.note);
        assert!(!c.choose_key(jump, Touch::Key(KeyCode::Enter)) && !c.choose_key(jump, Touch::Key(KeyCode::Digit3)));
        assert!(c.choose_button(jump, GamepadButton::RightTrigger) && !c.choose_button(jump, GamepadButton::DPadUp));
        let mut set = fresh();
        c.binds.write(&mut set);
        assert_eq!((set.keys.len(), set.pads.len()), (2, 2), "seulement ce qui a changé : RB servait à parler");
        assert_eq!(Binds::read(&set), c.binds);
        c.reset(&mut set);
        assert_eq!(c.binds, Binds::read(&fresh()));
    }

    /// Un fichier trafiqué, ou écrit par une autre version, ne doit jamais laisser deux gestes sur la même touche.
    #[test]
    fn a_strange_file_is_no_trouble() {
        let mut set = fresh();
        for (d, k) in [("Jump", "KeyF"), ("Use", "KeyF"), ("Rod", "Enter"), ("Map", "Bidule"), ("Danser", "KeyP")] {
            set.keys.insert(d.into(), k.into());
        }
        set.pads.insert("Jump".into(), "Y".into());
        let b = Binds::read(&set);
        assert_eq!(b.keys[Deed::Jump as usize], Some(Touch::Key(KeyCode::KeyF)));
        assert_eq!(b.keys[Deed::Use as usize], Some(Touch::Key(KeyCode::KeyE)));
        assert_eq!(b.keys[Deed::More as usize], None, "sa touche de départ est prise");
        assert_eq!(b.keys[Deed::Rod as usize], Some(Touch::Key(KeyCode::KeyR)));
        assert_eq!((b.pads[Deed::Jump as usize], b.pads[Deed::Rod as usize]), (Some(GamepadButton::North), None));
        let used: Vec<_> = b.keys.iter().flatten().map(|t| t.id()).collect();
        assert!(used.iter().enumerate().all(|(k, t)| !used[..k].contains(t)));
    }

    #[test]
    fn sensitivity_climbs_by_notches() {
        assert_eq!((notch(100, 1), notch(100, -1), notch(5, -1), notch(500, 1)), (110, 90, 5, 500));
        assert_eq!(notch(103, 1), 125);
        assert!(stick(vec2(0.1, 0.1)) == Vec2::ZERO && stick(vec2(1.0, 0.0)).x == 1.0);
    }

    #[test]
    fn keys_are_named_as_they_are_printed() {
        let mut c = Controls::default();
        assert_eq!(c.name(Deed::Ahead), "Z");
        assert_eq!(c.glyph(Cap::Walk), [Glyph::Text("ZQSD".into())]);
        assert_eq!(c.glyph(Cap::Of(Deed::Zoom)), [Glyph::Text("Molette".into())]);
        c.layout.insert("KeyW".into(), "W".into());
        c.layout.insert("KeyA".into(), "A".into());
        assert_eq!(c.glyph(Cap::Walk), [Glyph::Text("WASD".into())]);
        c.pad = true;
        assert_eq!((c.name(Deed::Jump).as_str(), c.name(Deed::Pause).as_str(), c.name(Deed::Ahead).as_str()), ("A", "Menu", "le stick"));
        assert_eq!(c.glyph(Cap::Of(Deed::Use)), [Glyph::Button(GamepadButton::West, "X")]);
    }
}
