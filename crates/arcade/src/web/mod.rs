//! La toile de 1997 : un navigateur qui n'a jamais existé, un modem qui crie, et des images qui descendent par bandes.

mod gifs;
mod mines;
mod pages;

pub use pages::RECIPES;

use crate::canvas::{Canvas, Pose, ink};
use crate::{Feat, Out, Pad, Score, Song, Sound, Town, art, font, key};
use gifs::Gif;
use mines::Mines;

pub const W: i32 = 480;
pub const H: i32 = 360;
/// La fenêtre où s'affichent les pages.
const TOP: i32 = 56;
const LOW: i32 = H - 16;
const PAGE: i32 = W - 16;
const VIEW: i32 = LOW - TOP;
/// Une ligne de texte.
const STEP: i32 = 13;

/// Les gris d'une fenêtre d'époque, et le bleu des liens.
const FACE: u8 = 128;
const SHADE: u8 = 129;
const BAR: u8 = 130;
const LINK: u8 = 131;
const SEEN: u8 = 132;
const BAR2: u8 = 133;

/// Le papier peint d'une page.
#[derive(Clone, Copy, PartialEq)]
enum Back {
    Plain(u8),
    /// Un ciel étoilé qui se répète, forcément.
    Stars,
    /// De petites poules, en semis.
    Hens,
    Bricks,
    Clouds,
}

enum What {
    Word {
        text: String,
        bold: bool,
        ink: u8,
        link: Option<usize>,
        more: bool,
    },
    Title {
        text: String,
        twice: bool,
        fill: &'static [u8],
    },
    Gif(Gif),
    Rule(u8),
    /// Un texte qui passe, et que personne n'a demandé.
    March {
        text: String,
        ink: u8,
    },
    Blink {
        text: String,
        ink: u8,
    },
    Counter(u32),
    Mines,
    /// Une case où écrire, et ce que l'on fait de ce qui s'y trouve.
    Field(Field),
    Box {
        ink: u8,
        edge: u8,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Field {
    Search,
    Guest,
}

struct Item {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    what: What,
}

/// Une page, mise en pages.
struct Doc {
    title: &'static str,
    back: Back,
    ink: u8,
    link: u8,
    song: bool,
    items: Vec<Item>,
    links: Vec<String>,
    y: i32,
    /// Marge gauche et largeur du texte.
    x: i32,
    w: i32,
}

impl Doc {
    fn new(title: &'static str, back: Back, ink: u8) -> Self {
        let link = if matches!(back, Back::Stars | Back::Bricks) { ink::LEMON } else { LINK };
        Self { title, back, ink, link, song: false, items: vec![], links: vec![], y: 10, x: 16, w: PAGE - 32 }
    }
    fn add(&mut self, x: i32, w: i32, h: i32, what: What) {
        self.items.push(Item { x, y: self.y, w, h, what });
    }
    fn gap(&mut self, h: i32) {
        self.y += h;
    }
    fn title(&mut self, text: &str, twice: bool, fill: &'static [u8]) {
        let twice = twice && font::large(text, true).w < PAGE - 20;
        let w = font::large(text, twice).w;
        let h = if twice { 34 } else { 20 };
        self.add((PAGE - w) / 2, w, h, What::Title { text: text.into(), twice, fill });
        self.y += h + 6;
    }
    /// Un texte, où `[adresse|mots]` fait un lien et `*mots*` du gras.
    fn flow(&mut self, text: &str, mid: bool) {
        let mut words: Vec<(String, bool, Option<usize>)> = vec![];
        let (mut bold, mut link) = (false, None);
        let mut word = String::new();
        let text = font::tied(text);
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match c {
                '*' => {
                    // Le changement vaut pour la suite du mot.
                    if !word.is_empty() {
                        words.push((std::mem::take(&mut word) + "\u{1}", bold, link));
                    }
                    bold = !bold;
                }
                '[' => {
                    let to: String = chars.by_ref().take_while(|c| *c != '|').collect();
                    self.links.push(to);
                    link = Some(self.links.len() - 1);
                }
                ']' => {
                    words.push((std::mem::take(&mut word) + "\u{1}", bold, link));
                    link = None;
                }
                ' ' => words.push((std::mem::take(&mut word), bold, link)),
                c => word.push(c),
            }
        }
        words.push((word, bold, link));
        // Des mots aux lignes. `\u{1}` : le mot suivant se colle à celui-ci.
        let (mut line, mut at): (Vec<Item>, i32) = (vec![], 0);
        let mut k = 0;
        while k < words.len() {
            let mut end = k;
            while words[end].0.ends_with('\u{1}') && end + 1 < words.len() {
                end += 1;
            }
            let wide: i32 = words[k..=end].iter().map(|w| font::width(w.0.trim_end_matches('\u{1}'), w.1) + 1).sum();
            if at > 0 && at + wide > self.w {
                self.lay(&mut line, at, mid);
                at = 0;
            }
            for (text, bold, link) in &words[k..=end] {
                let glued = text.ends_with('\u{1}');
                let text = text.trim_end_matches('\u{1}').to_string();
                let w = if text.is_empty() { 0 } else { font::width(&text, *bold) + 1 };
                let ink = if link.is_some() { self.link } else { self.ink };
                if w > 0 {
                    line.push(Item { x: at, y: 0, w, h: STEP, what: What::Word { text, bold: *bold, ink, link: *link, more: false } });
                }
                at += w + if glued { 0 } else { 4 };
            }
            k = end + 1;
        }
        self.lay(&mut line, at, mid);
    }
    fn lay(&mut self, line: &mut Vec<Item>, wide: i32, mid: bool) {
        let shift = self.x + if mid { (self.w - wide + 4).max(0) / 2 } else { 0 };
        // Le trait d'un lien court jusqu'au mot suivant s'il continue.
        for k in 0..line.len() {
            let next = line.get(k + 1).and_then(|n| if let What::Word { link, .. } = &n.what { *link } else { None });
            if let What::Word { link, more, .. } = &mut line[k].what {
                *more = link.is_some() && *link == next;
            }
        }
        for mut i in line.drain(..) {
            i.x += shift;
            i.y = self.y;
            self.items.push(i);
        }
        self.y += STEP;
    }
    fn p(&mut self, text: &str) {
        self.flow(text, false);
        self.y += 5;
    }
    fn mid(&mut self, text: &str) {
        self.flow(text, true);
        self.y += 3;
    }
    fn li(&mut self, text: &str) {
        self.add(self.x + 4, 9, 9, What::Gif(Gif::Dot));
        self.x += 18;
        self.w -= 18;
        self.flow(text, false);
        self.x -= 18;
        self.w += 18;
        self.y += 2;
    }
    /// Des images côte à côte, au milieu.
    fn gifs(&mut self, list: &[Gif]) {
        let wide: i32 = list.iter().map(|g| g.size().0 + 8).sum::<i32>() - 8;
        let tall = list.iter().map(|g| g.size().1).max().unwrap_or(0);
        let mut x = (PAGE - wide) / 2;
        for g in list {
            let (w, h) = g.size();
            self.items.push(Item { x, y: self.y + tall - h, w, h, what: What::Gif(*g) });
            x += w + 8;
        }
        self.y += tall + 6;
    }
    fn rule(&mut self, kind: u8) {
        self.add(self.x, self.w, 8, What::Rule(kind));
        self.y += 14;
    }
    fn march(&mut self, text: &str, ink: u8) {
        self.add(self.x, self.w, STEP, What::March { text: text.into(), ink });
        self.y += STEP + 5;
    }
    fn blink(&mut self, text: &str, ink: u8) {
        let w = font::width(text, true);
        self.add((PAGE - w) / 2, w, STEP, What::Blink { text: text.into(), ink });
        self.y += STEP + 4;
    }
    fn counter(&mut self, before: &str, n: u32, after: &str) {
        let (a, b) = (font::width(before, false), font::width(after, false));
        let w = a + b + 6 * 9 + 14;
        let x = (PAGE - w) / 2;
        let ink = self.ink;
        self.y += 3;
        self.add(x, a, STEP, What::Word { text: before.into(), bold: false, ink, link: None, more: false });
        self.items.push(Item { x: x + a + 7, y: self.y - 3, w: 54, h: 15, what: What::Counter(n) });
        self.add(x + a + 68, b, STEP, What::Word { text: after.into(), bold: false, ink, link: None, more: false });
        self.y += STEP + 8;
    }
    fn tall(&self) -> i32 {
        self.y + 14
    }
}

/// Où l'on en est : la page demandée, et combien il en est arrivé.
struct Tab {
    at: String,
    scroll: f32,
}

pub struct Web {
    /// Le modem fait connaissance : encore combien de temps.
    dial: f32,
    past: Vec<Tab>,
    here: Tab,
    ahead: Vec<Tab>,
    doc: Doc,
    seen: Vec<String>,
    /// Depuis quand la page arrive.
    age: f32,
    whole: f32,
    /// Le lien visé au clavier, ou celui sous la souris.
    focus: Option<usize>,
    hover: Option<usize>,
    typed: String,
    query: String,
    mines: Mines,
    /// Une fenêtre qui s'invite, une fois.
    popup: Option<bool>,
    mute: bool,
    /// Les signatures du livre d'or, la dernière fois qu'on a regardé.
    guests: Vec<String>,
    clock: f32,
    pub closed: bool,
}

/// Combien de points d'image arrivent par seconde.
const RATE: f32 = 5_200.0;

/// Les noms courts de toutes les pages.
pub fn names() -> impl Iterator<Item = &'static str> {
    pages::ALL.iter().map(|p| p.0)
}

impl Web {
    pub fn new(town: &Town) -> Self {
        let seed = crate::seed_of(&town.name) ^ (town.hour * 9_000.0) as u32;
        Self {
            dial: 5.0,
            past: vec![],
            here: Tab { at: String::new(), scroll: 0.0 },
            ahead: vec![],
            doc: Doc::new("", Back::Plain(ink::WHITE), ink::BLACK),
            seen: vec![],
            age: 0.0,
            whole: 0.0,
            focus: None,
            hover: None,
            typed: String::new(),
            query: String::new(),
            mines: Mines::new(seed),
            popup: None,
            mute: false,
            guests: town.guests.clone(),
            clock: 0.0,
            closed: false,
        }
    }

    /// Va chercher la page que `here` désigne.
    fn fetch(&mut self, town: &Town) {
        self.doc = pages::find(&self.here.at, town, &self.query);
        self.age = 0.0;
        self.whole = self.doc.items.iter().map(weight).sum::<f32>() + 0.35;
        (self.focus, self.hover) = (None, None);
        self.typed.clear();
        if !self.seen.contains(&self.here.at) {
            self.seen.push(self.here.at.clone());
        }
    }

    /// Va droit à une page, sans attendre ni fenêtre invitée.
    pub fn visit(&mut self, page: &str, town: &Town, out: &mut Out) {
        self.popup = Some(false);
        self.go(page, town, out);
    }

    fn go(&mut self, to: &str, town: &Town, out: &mut Out) {
        match to {
            "mute" => {
                self.mute = !self.mute;
                return;
            }
            "back" => return self.back(town, out),
            "send" => {
                if let Some(f) = self.field() {
                    self.send(f, town, out);
                }
                return;
            }
            "bye" => {
                self.closed = true;
                return;
            }
            "redo" => {
                self.mines.restart();
                return;
            }
            _ => {}
        }
        let to = if to == "ring" { pages::ring(&self.here.at, self.clock) } else { to };
        out.bip(Sound::Disk);
        let old = std::mem::replace(&mut self.here, Tab { at: to.into(), scroll: 0.0 });
        self.past.push(old);
        self.ahead.clear();
        self.fetch(town);
    }

    fn back(&mut self, town: &Town, out: &mut Out) {
        let Some(tab) = self.past.pop() else { return out.bip(Sound::Bad) };
        out.bip(Sound::Tick);
        self.ahead.push(std::mem::replace(&mut self.here, tab));
        self.fetch(town);
    }

    /// La part déjà arrivée d'un élément, de 0 à 1 ; tout arrive l'un après l'autre.
    fn landed(&self, k: usize) -> f32 {
        let before: f32 = self.doc.items[..k].iter().map(weight).sum();
        ((self.age - 0.35 - before) / weight(&self.doc.items[k]).max(0.001)).clamp(0.0, 1.0)
    }

    fn deep(&self) -> f32 {
        (self.doc.tall() - VIEW).max(0) as f32
    }

    /// Le lien sous ce point de l'écran.
    fn link_at(&self, x: f32, y: f32) -> Option<usize> {
        if !(TOP as f32..LOW as f32).contains(&y) {
            return None;
        }
        let y = y as i32 - TOP + self.here.scroll as i32;
        self.doc.items.iter().find_map(|i| match &i.what {
            What::Word { link: Some(l), .. } if x as i32 >= i.x - 1 && (x as i32) < i.x + i.w + 4 && y >= i.y - 3 && y < i.y + 11 => {
                Some(*l)
            }
            _ => None,
        })
    }

    fn mines_at(&self) -> Option<(i32, i32)> {
        self.doc.items.iter().find(|i| matches!(i.what, What::Mines)).map(|i| (i.x, i.y + TOP - self.here.scroll as i32))
    }

    fn field(&self) -> Option<Field> {
        self.doc.items.iter().find_map(|i| if let What::Field(f) = i.what { Some(f) } else { None })
    }

    fn send(&mut self, field: Field, town: &Town, out: &mut Out) {
        let text = self.typed.trim().to_string();
        if text.is_empty() {
            return;
        }
        match field {
            Field::Search => {
                self.query = text;
                self.go("chercher", town, out);
            }
            Field::Guest => {
                out.signed.push(text.chars().take(60).collect());
                out.bip(Sound::Good);
                self.typed.clear();
            }
        }
    }

    fn click(&mut self, x: f32, y: f32, town: &Town, out: &mut Out) {
        let button = |k: i32| (6 + k * 56..6 + k * 56 + 54).contains(&(x as i32)) && (26..42).contains(&(y as i32));
        if y < TOP as f32 {
            if x > W as f32 - 18.0 && y < 14.0 {
                self.closed = true;
            } else if button(0) {
                self.back(town, out);
            } else if button(1) {
                if let Some(tab) = self.ahead.pop() {
                    self.past.push(std::mem::replace(&mut self.here, tab));
                    self.fetch(town);
                }
            } else if button(2) {
                self.go("accueil", town, out);
            } else if button(3) {
                out.bip(Sound::Disk);
                self.fetch(town);
            } else if button(4) {
                self.age = self.whole;
            }
        } else if x > PAGE as f32 {
            self.here.scroll = ((y - TOP as f32) / VIEW as f32 * self.doc.tall() as f32 - VIEW as f32 / 2.0).clamp(0.0, self.deep());
        } else if let Some(l) = self.link_at(x, y) {
            let to = self.doc.links[l].clone();
            self.go(&to, town, out);
        }
    }

    pub fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out) {
        self.clock += dt;
        if self.dial > 0.0 {
            self.dial -= dt;
            if pad.yes() || pad.click {
                self.dial = 0.0;
            }
            if self.dial <= 0.0 {
                self.here.at = "accueil".into();
                self.fetch(town);
                out.bip(Sound::Good);
            }
            return;
        }
        let before = self.age;
        self.age = (self.age + dt).min(self.whole);
        if before < self.whole && (before * 7.0) as i32 != (self.age * 7.0) as i32 {
            out.at(Sound::Disk, 0.8 + (self.age * 3.0).fract() * 0.4);
        }
        // La fenêtre invitée arrive au bout de vingt-cinq secondes, comme de juste au mauvais moment.
        if self.popup.is_none() && self.clock > 30.0 && self.here.at != "mines" {
            self.popup = Some(true);
            out.bip(Sound::Bonus);
        }
        if self.popup == Some(true) {
            if pad.click || pad.yes() || pad.hit(key::BACK) {
                self.popup = Some(false);
                out.bip(Sound::Tick);
            }
            return;
        }
        let field = self.field();
        if let Some(f) = field {
            for l in &pad.typed {
                if self.typed.chars().count() < 40 && font::known(l.c) && !l.c.is_control() {
                    self.typed.push(l.c);
                    out.bip(Sound::Key);
                }
            }
            // Effacer dans une case déjà vide, c'est revenir en arrière.
            if pad.hit(key::RUB) && self.typed.pop().is_none() && !pad.hit(key::STILL) {
                return self.back(town, out);
            }
            if pad.hit(key::START) && self.focus.is_none() {
                self.send(f, town, out);
                if f == Field::Guest {
                    return;
                }
            }
        }
        // Le livre d'or se relit dès que quelqu'un l'a signé.
        if self.guests != town.guests {
            self.guests.clone_from(&town.guests);
            if self.here.at == "livre" {
                self.fetch(town);
                self.age = self.whole;
            }
        }
        let over = pad.at;
        self.hover = over.and_then(|(x, y)| self.link_at(x, y));
        if let Some(at) = self.mines_at() {
            // Les flèches choisissent une case : le lien que l'on visait n'est plus visé. Sinon, le bouton va au lien.
            if (pad.hit & (key::UP | key::DOWN | key::LEFT | key::RIGHT)) != 0 {
                self.focus = None;
            }
            let link = self.focus.is_some() && pad.hit(key::START);
            let own = Pad { hit: pad.hit & !if link { key::A } else { 0 }, ..pad.clone() };
            if let Some(time) = self.mines.step(&own, dt, at, out) {
                let tag = if town.tag.len() == 3 { town.tag.clone() } else { crate::tag_of(&town.name) };
                out.scores.push(Score { feat: Feat::Mines, points: time, tag });
            }
        } else {
            self.here.scroll += pad.dy() * 260.0 * dt;
        }
        if pad.hit(key::NEXT) {
            self.here.scroll += VIEW as f32 * 0.85;
        }
        if pad.hit(key::PREV) {
            self.here.scroll -= VIEW as f32 * 0.85;
        }
        if pad.hit(key::AGAIN) {
            self.here.scroll = self.deep();
        }
        self.here.scroll = (self.here.scroll - pad.wheel * 42.0).clamp(0.0, self.deep());
        if pad.hit(key::TAB) && !self.doc.links.is_empty() {
            let n = self.doc.links.len();
            self.focus = Some(match self.focus {
                Some(k) if pad.held(key::SHIFT) => (k + n - 1) % n,
                Some(k) => (k + 1) % n,
                None => 0,
            });
            // On amène le lien visé à l'écran.
            let y = self.doc.items.iter().find(|i| matches!(&i.what, What::Word { link, .. } if *link == self.focus)).map_or(0, |i| i.y);
            if (y as f32) < self.here.scroll || y as f32 > self.here.scroll + VIEW as f32 - 24.0 {
                self.here.scroll = (y as f32 - VIEW as f32 / 2.0).clamp(0.0, self.deep());
            }
            out.bip(Sound::Key);
        }
        if pad.hit(key::START)
            && let Some(l) = self.focus
        {
            let to = self.doc.links[l].clone();
            self.go(&to, town, out);
        } else if pad.hit(key::BACK) {
            self.back(town, out);
        } else if pad.hit(key::HOME) {
            self.go("accueil", town, out);
        } else if pad.click
            && let Some((x, y)) = over
        {
            self.click(x, y, town, out);
        }
    }

    pub fn song(&self) -> Option<Song> {
        (self.dial <= 0.0 && self.doc.song && !self.mute).then_some(Song::Midi)
    }
    pub fn size(&self) -> (i32, i32) {
        (W, H)
    }
    /// Vrai si les lettres servent à écrire.
    pub fn writes(&self) -> bool {
        self.dial <= 0.0 && self.field().is_some()
    }

    // ---------------------------------------------------------- le dessin

    pub fn draw(&mut self, c: &mut Canvas, town: &Town) {
        for (k, rgb) in [(FACE, 0xc6c3ce), (SHADE, 0x84808f), (BAR, 0x1b2a86), (LINK, 0x1a28e0), (SEEN, 0x6b1f9c), (BAR2, 0x3f7fd0)] {
            c.paint(k, rgb);
        }
        c.whole();
        if self.dial > 0.0 {
            return self.handshake(c);
        }
        self.page(c, town);
        self.chrome(c);
        if self.popup == Some(true) {
            self.advert(c);
        }
    }

    fn handshake(&self, c: &mut Canvas) {
        // Un bureau, avant la toile.
        c.clear(BAR2);
        for (k, name) in ["Poste", "Corbeille", "Discours", "Tarte"].iter().enumerate() {
            let y = 14 + k as i32 * 52;
            c.rect(20, y, 24, 22, FACE);
            c.bevel(20, y, 24, 22, ink::WHITE, SHADE);
            let sprite = [art::BELL, art::CLOVER, art::FISH, art::TART][k];
            c.stamp(
                sprite,
                32.0 - crate::canvas::size(sprite).0 as f32 / 2.0,
                y as f32 + 7.0,
                Pose { edge: Some(ink::DEEP), ..Pose::default() },
            );
            c.text_mid(32, y + 27, name, ink::WHITE);
        }
        let (x, y, w, h) = (110, 104, 280, 132);
        window(c, x, y, w, h, "Connexion à la toile");
        let t = 5.0 - self.dial;
        for (k, cx) in [(0, x + 44), (1, x + w - 78)] {
            c.rect(cx, y + 30, 34, 26, FACE);
            c.bevel(cx, y + 30, 34, 26, ink::WHITE, SHADE);
            c.rect(cx + 4, y + 34, 26, 17, if t > 2.6 || k == 0 { ink::SKY } else { ink::NAVY });
            c.rect(cx - 3, y + 57, 40, 6, SHADE);
        }
        for k in 0..12 {
            let on = ((t * 14.0) as i32 - k).rem_euclid(12) < 3 && t > 1.0;
            c.rect(x + 86 + k * 9, y + 44, 5, 3, if on { ink::RED } else { SHADE });
        }
        let say = match t {
            t if t < 1.2 => "Composition du numéro…",
            t if t < 2.6 => "Le modem fait connaissance…",
            t if t < 3.8 => "Vérification du mot de passe : ••••••",
            _ => "Connecté à 33 600 bauds. Bon voyage !",
        };
        c.text_mid(x + w / 2, y + 78, say, ink::BLACK);
        c.rect(x + 30, y + 98, w - 60, 12, ink::WHITE);
        c.bevel(x + 30, y + 98, w - 60, 12, SHADE, ink::WHITE);
        for k in 0..(t / 5.0 * 21.0) as i32 {
            c.rect(x + 33 + k * 10, y + 100, 8, 8, BAR);
        }
        c.rect(0, H - 18, W, 18, FACE);
        c.rect(0, H - 18, W, 1, ink::WHITE);
        c.bevel(3, H - 15, 64, 13, ink::WHITE, SHADE);
        c.bold(10, H - 12, "Démarrer", ink::BLACK);
    }

    fn chrome(&self, c: &mut Canvas) {
        c.rect(0, 0, W, TOP, FACE);
        for x in 0..W {
            // Le dégradé du titre, en trame.
            c.veil(x, 1, 1, 13, BAR2, (x * 16 / W) as u8);
        }
        c.rect(0, 0, W, 14, BAR);
        for k in 0..8 {
            c.veil(W / 2 + k * 30, 0, 30, 14, BAR2, 2 + k as u8 * 2);
        }
        c.bold(6, 4, &format!("{} - Nautilune 3.0", self.doc.title), ink::WHITE);
        for (k, s) in ["_", "■", "×"].iter().enumerate() {
            let x = W - 45 + k as i32 * 15;
            c.rect(x, 2, 12, 11, FACE);
            c.bevel(x, 2, 12, 11, ink::WHITE, ink::BLACK);
            c.bold_mid(x + 6, 4 - (k == 0) as i32, s, ink::BLACK);
        }
        let mut x = 6;
        for m in ["Fichier", "Édition", "Affichage", "Aller", "Signets", "Aide"] {
            x += c.text(x, 17, m, ink::BLACK) + 10;
        }
        for (k, b) in ["Précédent", "Suivant", "Accueil", "Recharger", "Arrêt"].iter().enumerate() {
            let x = 6 + k as i32 * 56;
            let dim = k == 0 && self.past.is_empty() || k == 1 && self.ahead.is_empty() || k == 4 && self.age >= self.whole;
            c.rect(x, 26, 54, 15, FACE);
            c.bevel(x, 26, 54, 15, ink::WHITE, SHADE);
            c.text_mid(x + 27, 30, b, if dim { SHADE } else { ink::BLACK });
        }
        c.text(8, 45, "Adresse :", ink::BLACK);
        c.rect(58, 43, 344, 12, ink::WHITE);
        c.bevel(58, 43, 344, 12, SHADE, ink::WHITE);
        c.text(62, 45, &pages::address(&self.here.at), ink::BLACK);
        // Le mouton du coin saute tant que quelque chose arrive.
        let busy = self.age < self.whole;
        c.rect(W - 66, 17, 60, 37, ink::NAVY);
        c.bevel(W - 66, 17, 60, 37, SHADE, ink::WHITE);
        c.within(W - 65, 18, 58, 35);
        for k in 0..9 {
            let sx = (k * 23 + 11) % 58 - if busy { (self.clock * 30.0) as i32 % 58 } else { 0 };
            c.set(W - 65 + sx.rem_euclid(58), 19 + (k * 7) % 22, ink::ICE);
        }
        c.rect(W - 65, 46, 58, 8, ink::GREEN);
        c.rect(W - 38, 40, 3, 9, ink::BROWN);
        let hop = if busy { (self.clock * 0.9).fract() } else { 0.18 };
        let y = 48.0 - if busy { (hop * std::f32::consts::PI).sin() * 16.0 } else { 0.0 };
        c.stand(art::LAMB[(busy && (0.1..0.9).contains(&hop)) as usize], (W - 74) as f32 + hop * 76.0, y, false);
        c.whole();
        // L'ascenseur.
        c.rect(PAGE, TOP, 16, VIEW, FACE);
        c.veil(PAGE, TOP, 16, VIEW, ink::WHITE, 8);
        let (tall, deep) = (self.doc.tall().max(VIEW), self.deep().max(1.0));
        let thumb = (VIEW * VIEW / tall).max(18);
        let y = TOP + ((VIEW - thumb) as f32 * self.here.scroll / deep) as i32;
        c.rect(PAGE + 1, y, 14, thumb, FACE);
        c.bevel(PAGE + 1, y, 14, thumb, ink::WHITE, ink::BLACK);
        // La barre d'état, qui commente.
        c.rect(0, LOW, W, H - LOW, FACE);
        c.rect(0, LOW, W, 1, SHADE);
        let link = self.hover.or(self.focus).map(|l| self.doc.links[l].as_str());
        let say = match link {
            Some(l) => pages::address(l),
            None if busy => self.arriving(),
            None => "Document : terminé".into(),
        };
        c.text(6, LOW + 5, &say, ink::BLACK);
        c.rect(W - 142, LOW + 3, 100, 10, ink::WHITE);
        c.bevel(W - 142, LOW + 3, 100, 10, SHADE, ink::WHITE);
        if busy {
            c.rect(W - 141, LOW + 4, (self.age / self.whole.max(0.01) * 98.0) as i32, 8, BAR);
        }
        c.text(W - 36, LOW + 5, "33,6 k", SHADE);
    }

    /// Ce qui arrive en ce moment, avec un pourcentage inventé avec soin.
    fn arriving(&self) -> String {
        let now = (0..self.doc.items.len()).find(|k| self.landed(*k) < 1.0);
        match now.map(|k| (&self.doc.items[k].what, self.landed(k))) {
            Some((What::Gif(g), f)) => {
                format!("Lecture de {}.gif : {} % de {} Ko", g.name(), (f * 100.0) as i32, 3 + g.size().0 * g.size().1 / 500)
            }
            _ => "Hôte contacté. En attente de réponse…".into(),
        }
    }

    fn page(&mut self, c: &mut Canvas, town: &Town) {
        let top = TOP - self.here.scroll as i32;
        c.within(0, TOP, PAGE, VIEW);
        paper(c, self.doc.back, top);
        if self.age < 0.35 {
            c.rect(0, TOP, PAGE, VIEW, FACE);
            c.whole();
            return;
        }
        for (k, i) in self.doc.items.iter().enumerate() {
            let y = top + i.y;
            if y > LOW || y + i.h < TOP - 8 {
                continue;
            }
            match &i.what {
                What::Word { text, bold, ink: tint, link, more } => {
                    let hot = link.is_some() && (*link == self.hover || *link == self.focus);
                    let seen = link.is_some_and(|l| self.seen.contains(&self.doc.links[l]));
                    let tint = if hot {
                        ink::RED
                    } else if seen && *tint == LINK {
                        SEEN
                    } else {
                        *tint
                    };
                    if *bold {
                        c.bold(i.x, y, text, tint)
                    } else {
                        c.text(i.x, y, text, tint)
                    };
                    if link.is_some() {
                        c.rect(i.x, y + 8, i.w - 1 + if *more { 5 } else { 0 }, 1, tint);
                    }
                }
                What::Title { text, twice, fill } => {
                    let edge = if matches!(self.doc.back, Back::Stars | Back::Bricks) { ink::BLUE } else { ink::DEEP };
                    c.title(PAGE / 2, y + 2, text, *twice, fill, edge);
                }
                What::Rule(kind) => rule(c, *kind, i.x, y, i.w, self.clock),
                What::March { text, ink: tint } => {
                    let w = font::width(text, true);
                    let x = i.x + i.w - (self.clock * 46.0) as i32 % (i.w + w + 20);
                    let old = c.tighten(i.x, y - 2, i.w, 14);
                    c.bold(x, y, text, *tint);
                    c.loosen(old);
                }
                What::Blink { text, ink: tint } => {
                    if self.clock % 1.0 < 0.62 {
                        c.bold(i.x, y, text, *tint);
                    }
                }
                What::Counter(n) => {
                    c.rect(i.x, y, i.w, i.h, ink::BLACK);
                    c.bevel(i.x - 1, y - 1, i.w + 2, i.h + 2, SHADE, ink::WHITE);
                    for (k, d) in format!("{n:06}").chars().enumerate() {
                        c.bold(i.x + 3 + k as i32 * 8 + (k as i32 / 2), y + 4, &d.to_string(), ink::LIME);
                    }
                }
                What::Gif(g) => {
                    let f = self.landed(k);
                    if f < 1.0 {
                        // Le cadre vide, et sa petite image cassée.
                        c.frame(i.x, y, i.w, i.h, SHADE);
                        if i.w > 20 && i.h > 16 {
                            c.rect(i.x + 4, y + 4, 9, 9, ink::WHITE);
                            c.frame(i.x + 4, y + 4, 9, 9, SHADE);
                            c.line(i.x + 5, y + 5, i.x + 11, y + 11, ink::RED);
                        }
                    }
                    let band = if i.h > 24 { 8 } else { 2 };
                    let shown = if f >= 1.0 { i.h } else { (f * i.h as f32) as i32 / band * band };
                    if shown > 0 {
                        let old = c.tighten(i.x, y, i.w, shown);
                        gifs::draw(c, *g, i.x, y, self.clock, town);
                        c.loosen(old);
                    }
                }
                What::Mines => self.mines.draw(c, i.x, y),
                What::Field(_) => {
                    c.rect(i.x, y, i.w, i.h, ink::WHITE);
                    c.bevel(i.x, y, i.w, i.h, SHADE, FACE);
                    let w = c.text(i.x + 5, y + 5, &self.typed, ink::BLACK).max(0);
                    if self.clock % 0.9 < 0.5 {
                        c.rect(i.x + 6 + w, y + 3, 1, 10, ink::BLACK);
                    }
                }
                What::Box { ink: fill, edge } => {
                    c.rect(i.x, y, i.w, i.h, *fill);
                    c.frame(i.x, y, i.w, i.h, *edge);
                    c.frame(i.x + 2, y + 2, i.w - 4, i.h - 4, *edge);
                }
            }
        }
        c.whole();
    }

    fn advert(&self, c: &mut Canvas) {
        let (x, y, w, h) = (112, 120, 256, 128);
        window(c, x, y, w, h, "Félicitations !!!");
        c.rect(x + 8, y + 22, w - 16, 66, if self.clock % 0.5 < 0.25 { ink::LEMON } else { ink::GOLD });
        c.stand(art::EWE[(self.clock * 4.0) as usize % 2], (x + 32) as f32, (y + 70) as f32, false);
        c.title(x + w / 2 + 18, y + 28, "GAGNÉ !", false, &[ink::RED, ink::BLOOD], ink::WHITE);
        c.bold_mid(x + w / 2 + 18, y + 54, "Vous êtes le 1 000 000e", ink::DEEP);
        c.bold_mid(x + w / 2 + 18, y + 66, "visiteur (encore)", ink::DEEP);
        c.rect(x + w / 2 - 62, y + 98, 124, 18, FACE);
        c.bevel(x + w / 2 - 62, y + 98, 124, 18, ink::WHITE, ink::BLACK);
        c.bold_mid(x + w / 2, y + 104, "Réclamer mon mouton", ink::BLACK);
    }
}

/// Le poids d'un élément sur la ligne : les images coûtent, le texte presque rien.
fn weight(i: &Item) -> f32 {
    match i.what {
        What::Gif(Gif::Dot) => 0.02,
        What::Gif(_) => (i.w * i.h) as f32 / RATE,
        _ => 0.012,
    }
}

fn window(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, title: &str) {
    c.rect(x + 3, y + 3, w, h, ink::BLACK);
    c.rect(x, y, w, h, FACE);
    c.bevel(x, y, w, h, ink::WHITE, ink::BLACK);
    c.rect(x + 3, y + 3, w - 6, 13, BAR);
    c.bold(x + 7, y + 6, title, ink::WHITE);
    c.rect(x + w - 16, y + 4, 11, 11, FACE);
    c.bevel(x + w - 16, y + 4, 11, 11, ink::WHITE, ink::BLACK);
    c.bold_mid(x + w - 10, y + 6, "×", ink::BLACK);
}

fn paper(c: &mut Canvas, back: Back, top: i32) {
    match back {
        Back::Plain(k) => c.rect(0, TOP, PAGE, VIEW, k),
        Back::Stars => {
            c.rect(0, TOP, PAGE, VIEW, ink::BLACK);
            // Le même carreau, partout : c'est à cela qu'on reconnaît un fond étoilé.
            for y in (TOP - (TOP - top) % 64 - 64..LOW).step_by(64) {
                for x in (0..PAGE).step_by(64) {
                    for (i, j, k) in
                        [(5, 9, 23), (22, 30, 22), (41, 6, 25), (52, 44, 23), (13, 52, 9), (33, 57, 25), (60, 21, 24), (28, 14, 26)]
                    {
                        c.set(x + i, y + j, k);
                    }
                    for (i, j) in [(47, 26), (9, 36)] {
                        for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                            c.set(x + i + a, y + j + b, if a == 0 && b == 0 { ink::WHITE } else { ink::GREY });
                        }
                    }
                }
            }
        }
        Back::Hens => {
            c.rect(0, TOP, PAGE, VIEW, ink::PINK);
            c.paint(140, 0xeb86b2);
            for (row, y) in (TOP - (TOP - top) % 36 - 36..LOW).step_by(36).enumerate() {
                for x in (0..PAGE).step_by(44) {
                    let shift = if (row as i32 + (TOP - top) / 36) % 2 == 0 { 0 } else { 22 };
                    c.stamp(art::HEN_SIDE[0], (x + shift) as f32, y as f32, Pose { flat: Some(140), ..Pose::default() });
                }
            }
        }
        Back::Bricks => {
            c.paint(141, 0x3a1430);
            c.paint(142, 0x2a0c24);
            c.rect(0, TOP, PAGE, VIEW, 141);
            for (k, y) in (TOP - (TOP - top) % 24 - 24..LOW).step_by(12).enumerate() {
                c.rect(0, y, PAGE, 1, 142);
                for x in (0..PAGE).step_by(26) {
                    c.rect(x + (k as i32 % 2) * 13, y, 1, 12, 142);
                }
            }
        }
        Back::Clouds => {
            c.rect(0, TOP, PAGE, VIEW, ink::ICE);
            c.paint(143, 0xd8f7ff);
            for y in (TOP - (TOP - top) % 70 - 70..LOW).step_by(70) {
                for x in (0..PAGE).step_by(96) {
                    for (i, j, r) in [(20, 24, 9), (32, 20, 12), (46, 25, 9), (72, 56, 7), (82, 54, 9)] {
                        c.disc((x + i) as f32, (y + j) as f32, r as f32, 143);
                    }
                }
            }
        }
    }
}

/// Les séparateurs : gravé, arc-en-ciel, ou un feu de Bengale qui court.
fn rule(c: &mut Canvas, kind: u8, x: i32, y: i32, w: i32, t: f32) {
    match kind {
        0 => {
            c.rect(x, y + 3, w, 1, SHADE);
            c.rect(x, y + 4, w, 1, ink::WHITE);
        }
        1 => {
            let bow = [ink::RED, ink::ORANGE, ink::GOLD, ink::LIME, ink::TEAL, ink::BLUE, ink::PURPLE, ink::PINK];
            for k in 0..w / 8 {
                let shift = (t * 8.0) as i32;
                c.rect(x + k * 8, y + 2, 8, 4, bow[(k - shift).rem_euclid(8) as usize]);
            }
        }
        _ => {
            for k in 0..w / 10 {
                c.rect(x + k * 10, y + 2, 10, 5, if (k + (t * 3.0) as i32) % 2 == 0 { ink::GOLD } else { ink::BLACK });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surf() -> (Web, Town, Out) {
        let town = Town {
            name: "Un nom de vingt-quatre le".into(),
            guests: (0..15).map(|k| format!("Passage numéro {k}, avec un mot assez long pour deux lignes.")).collect(),
            visits: 12,
            hour: 14.0,
            ..Town::default()
        };
        let (mut web, mut out) = (Web::new(&town), Out::default());
        web.step(&Pad { click: true, ..Pad::default() }, 0.02, &town, &mut out);
        (web, town, out)
    }

    /// En suivant les liens depuis l'accueil, on finit par tout voir ; et rien ne sort de la page.
    #[test]
    fn every_page_is_reachable_and_fits() {
        let (mut web, town, mut out) = surf();
        let mut c = Canvas::new(W, H);
        let mut wrong = vec![];
        let (mut seen, mut todo): (Vec<String>, Vec<String>) = (vec![], vec!["accueil".into(), "chercher".into()]);
        while let Some(at) = todo.pop() {
            if seen.contains(&at) || ["mute", "back", "bye", "redo", "ring", "send"].contains(&at.as_str()) {
                continue;
            }
            web.go(&at, &town, &mut out);
            assert!(!web.doc.title.is_empty() && web.doc.title != "Introuvable" || at == "404", "{at} n'existe pas");
            for i in &web.doc.items {
                if i.x < 0 || i.x + i.w > PAGE {
                    wrong.push(format!("{at} : ça dépasse, {} + {}", i.x, i.w));
                }
                if let What::Word { text, .. } | What::Title { text, .. } | What::March { text, .. } | What::Blink { text, .. } = &i.what {
                    assert!(text.chars().all(font::known), "{at} : {text}");
                }
            }
            // On la regarde arriver, du haut en bas.
            for k in 0..60 {
                web.step(&Pad { wheel: if k > 30 { -1.0 } else { 0.0 }, ..Pad::default() }, 0.2, &town, &mut out);
                web.popup = Some(false);
                web.draw(&mut c, &town);
            }
            todo.extend(web.doc.links.iter().cloned());
            seen.push(at);
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        for page in pages::ALL {
            assert!(seen.iter().any(|s| s == page.0), "{} : aucun lien n'y mène", page.0);
        }
        assert!(seen.len() >= 12, "{seen:?}");
    }

    #[test]
    fn one_can_go_back_sign_and_search() {
        let (mut web, town, _) = surf();
        let mut out = Out::default();
        web.go("lulu", &town, &mut out);
        web.go("livre", &town, &mut out);
        for ch in "Coucou".chars() {
            web.step(&Pad { typed: vec![ch.into()], ..Pad::default() }, 0.02, &town, &mut out);
        }
        web.step(&Pad { hit: key::START, ..Pad::default() }, 0.02, &town, &mut out);
        assert_eq!(out.signed, vec!["Coucou".to_string()]);
        web.step(&Pad { hit: key::BACK, ..Pad::default() }, 0.02, &town, &mut out);
        assert_eq!(web.here.at, "lulu");
        web.go("accueil", &town, &mut out);
        for ch in "poule".chars() {
            web.step(&Pad { typed: vec![ch.into()], ..Pad::default() }, 0.02, &town, &mut out);
        }
        web.step(&Pad { hit: key::START, ..Pad::default() }, 0.02, &town, &mut out);
        assert_eq!(web.here.at, "chercher");
        assert!(web.doc.links.iter().any(|l| l == "poules"));
    }

    #[test]
    fn links_can_be_clicked_and_tabbed() {
        let (mut web, town, mut out) = surf();
        web.age = web.whole;
        let i = web
            .doc
            .items
            .iter()
            .find(|i| matches!(i.what, What::Word { link: Some(l), .. } if web.doc.links[l] != "send") && i.y < VIEW - 20)
            .map(|i| (i.x, i.y));
        let Some((x, y)) = i else { panic!("pas un lien à l'écran") };
        let at = Some((x as f32 + 2.0, (y + TOP) as f32 + 2.0));
        web.step(&Pad { at, click: true, ..Pad::default() }, 0.02, &town, &mut out);
        assert_ne!(web.here.at, "accueil");
        let from = web.here.at.clone();
        web.step(&Pad { hit: key::TAB, ..Pad::default() }, 0.02, &town, &mut out);
        assert_eq!(web.focus, Some(0));
        web.doc.links[0] = "faq".into();
        web.step(&Pad { hit: key::START, ..Pad::default() }, 0.02, &town, &mut out);
        assert!(web.here.at == "faq" && web.past.last().is_some_and(|p| p.at == from));
    }

    /// À la manette, un seul bouton sert aux liens et aux cases : il ne doit jamais faire les deux.
    #[test]
    fn one_button_does_not_both_dig_and_start_over() {
        let (mut web, town, mut out) = surf();
        web.go("mines", &town, &mut out);
        web.age = web.whole;
        let both = Pad { hit: key::START | key::A, ..Pad::default() };
        web.step(&Pad { hit: key::TAB, ..Pad::default() }, 0.02, &town, &mut out);
        web.step(&Pad { hit: key::LEFT, ..Pad::default() }, 0.02, &town, &mut out);
        assert_eq!(web.focus, None, "la croix quitte les liens pour les cases");
        web.step(&both, 0.02, &town, &mut out);
        assert!(web.here.at == "mines" && web.mines.opened() > 0, "la case s'ouvre, et la grille reste");
        web.step(&Pad { hit: key::TAB, ..Pad::default() }, 0.02, &town, &mut out);
        web.doc.links[0] = "mute".into();
        let open = web.mines.opened();
        web.step(&both, 0.02, &town, &mut out);
        assert!(web.mute && web.mines.opened() == open, "le lien, et rien que lui");
    }
}
