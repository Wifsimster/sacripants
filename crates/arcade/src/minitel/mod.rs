//! Le Minitel : quarante colonnes, vingt-cinq lignes, huit gris, et 1200 bauds. On compose, ça siffle, ça s'affiche.

mod games;
mod services;

pub use services::CODES;

use crate::canvas::{Canvas, ink};
use crate::web::Web;
use crate::{Letter, Out, Pad, Screen, Song, Sound, Town, folded, font, key};

pub const COLS: i32 = 40;
pub const ROWS: i32 = 25;
const CW: i32 = 8;
const CH: i32 = 12;
/// Caractères par seconde : 1200 bauds, à dix bits pièce.
const BAUDS: f32 = 120.0;
/// Ce que coûte une minute, en francs.
const FRANCS: f32 = 1.25;

/// Un caractère, ou une mosaïque de six carrés.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Char(char),
    Blocks(u8),
}

#[derive(Clone, Copy)]
struct Cell {
    sign: Sign,
    ink: u8,
    back: u8,
    /// Largeur et hauteur, 1 ou 2.
    size: (u8, u8),
    blink: bool,
}

/// Où l'on tape, et quoi.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Field {
    None,
    Text {
        x: i32,
        y: i32,
        w: i32,
    },
    /// Rien que des chiffres : sur un clavier français, inutile d'appuyer sur Maj.
    Digits {
        x: i32,
        y: i32,
        w: i32,
    },
    /// Quatre chiffres, puis un nom.
    Code {
        x: i32,
        y: i32,
        w: i32,
    },
}

/// Une page en route : ses caractères, dans l'ordre où ils arrivent.
pub struct Page {
    puts: Vec<(i32, i32, Cell)>,
    field: Field,
    /// Ce qui a débordé : il ne faut pas.
    spill: Vec<String>,
}

impl Page {
    fn new() -> Self {
        Self { puts: vec![], field: Field::None, spill: vec![] }
    }

    fn write(&mut self, x: i32, y: i32, ink: u8, back: u8, size: (u8, u8), text: &str) {
        let (w, h) = (size.0 as i32, size.1 as i32);
        if y < 0 || y + h > ROWS || x < 0 || x + text.chars().count() as i32 * w > COLS {
            self.spill.push(text.into());
        }
        for (k, c) in text.chars().enumerate() {
            self.puts.push((x + k as i32 * w, y, Cell { sign: Sign::Char(c), ink, back, size, blink: false }));
        }
    }
    /// Du texte clair sur fond noir.
    pub fn text(&mut self, x: i32, y: i32, ink: u8, text: &str) {
        self.write(x, y, ink, 0, (1, 1), text);
    }
    pub fn on(&mut self, x: i32, y: i32, ink: u8, back: u8, text: &str) {
        self.write(x, y, ink, back, (1, 1), text);
    }
    pub fn mid(&mut self, y: i32, ink: u8, text: &str) {
        self.text((COLS - text.chars().count() as i32) / 2, y, ink, text);
    }
    /// En deux fois plus grand ; occupe deux lignes.
    pub fn big(&mut self, x: i32, y: i32, ink: u8, back: u8, text: &str) {
        self.write(x, y, ink, back, (2, 2), text);
    }
    pub fn tall(&mut self, x: i32, y: i32, ink: u8, back: u8, text: &str) {
        self.write(x, y, ink, back, (1, 2), text);
    }
    pub fn blink(&mut self, x: i32, y: i32, ink: u8, text: &str) {
        let from = self.puts.len();
        self.text(x, y, ink, text);
        self.puts[from..].iter_mut().for_each(|p| p.2.blink = true);
    }
    /// Une bande pleine, d'un bord à l'autre.
    pub fn band(&mut self, y: i32, h: i32, back: u8) {
        for j in 0..h {
            self.write(0, y + j, 7, back, (1, 1), &" ".repeat(COLS as usize));
        }
    }
    /// Un paragraphe coupé aux mots ; rend la ligne d'après.
    pub fn para(&mut self, x: i32, y: i32, w: i32, ink: u8, text: &str) -> i32 {
        let mut y = y;
        for line in wrap(text, w as usize) {
            self.text(x, y, ink, &line);
            y += 1;
        }
        y
    }
    /// Un filet.
    pub fn rule(&mut self, y: i32, ink: u8) {
        for x in 0..COLS {
            self.puts.push((x, y, Cell { sign: Sign::Blocks(0b001100), ink, back: 0, size: (1, 1), blink: false }));
        }
    }
    /// Un dessin en mosaïque : deux points par trois dans chaque case, et deux gris au plus.
    fn picture(&mut self, x: i32, y: i32, c: &Canvas) {
        for j in 0..c.h / 3 {
            for i in 0..c.w / 2 {
                let six: Vec<u8> = (0..6).map(|k| c.get(i * 2 + k % 2, j * 3 + k / 2)).collect();
                let count = |g: u8| six.iter().filter(|s| **s == g).count();
                let mut tints = six.clone();
                tints.sort_by_key(|g| (std::cmp::Reverse(count(*g)), *g));
                tints.dedup();
                let (back, ink) = (tints[0], tints.get(1).copied().unwrap_or(tints[0]));
                let bits = six.iter().enumerate().fold(0, |b, (k, s)| if *s != back { b | 1 << k } else { b });
                self.puts.push((x + i, y + j, Cell { sign: Sign::Blocks(bits), ink, back, size: (1, 1), blink: false }));
            }
        }
    }
    /// Le bandeau d'un service : son nom en grand, et ce qu'il promet.
    fn head(&mut self, name: &str, about: &str) {
        self.band(1, 3, 2);
        self.big(1, 1, 7, 2, name);
        self.on(1, 3, 5, 2, about);
    }
    /// La dernière ligne : les touches qui servent ici.
    fn foot(&mut self, text: &str) {
        self.band(24, 1, 5);
        self.on(1, 24, 0, 5, text);
    }
    fn text_field(&mut self, x: i32, y: i32, w: i32) {
        self.field = Field::Text { x, y, w };
    }
    fn digit_field(&mut self, x: i32, y: i32, w: i32) {
        self.field = Field::Digits { x, y, w };
    }
    fn code_field(&mut self, x: i32, y: i32, w: i32) {
        self.field = Field::Code { x, y, w };
    }
}

fn wrap(text: &str, wide: usize) -> Vec<String> {
    let mut out = vec![];
    for part in font::tied(text).split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > wide {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

/// Ce que l'on demande à un service : les grosses touches grises, et ce qui est tapé.
enum Ask {
    Send(String),
    Back,
    Next,
    Again,
}

/// Où l'on va ensuite.
enum Go {
    Stay,
    /// Réaffiche la page.
    Show,
    /// Au sommaire du 3615 ILE.
    Home,
    /// Raccroche.
    Quit,
    Code(&'static str),
    /// Un code tapé en entier : il faut rappeler.
    Dial(String),
}

trait Service: Send + Sync {
    fn page(&mut self, p: &mut Page, town: &Town);
    fn ask(&mut self, ask: Ask, town: &Town, out: &mut Out) -> Go;
    /// Le temps passe ; vrai s'il faut réafficher.
    fn tick(&mut self, _dt: f32, _town: &Town) -> bool {
        false
    }
    /// Ce que l'on peut avoir envie d'écrire ici, pour ceux qui n'ont pas de clavier sous la main.
    fn phrases(&self) -> Vec<&'static str> {
        vec![]
    }
}

enum State {
    /// Pas encore connecté : « composez le code ».
    Idle,
    /// Ça sonne, ça siffle.
    Dialing(f32),
    On(Box<dyn Service>),
    /// La toile : le navigateur de 1997 a pris l'écran.
    Surf(Box<Web>),
}

pub struct Minitel {
    state: State,
    code: String,
    page: Page,
    /// Combien de caractères sont arrivés.
    sent: f32,
    typed: String,
    /// Ce texte vient de haut et bas, pas du clavier : on peut le remplacer sans rien faire perdre.
    ready: bool,
    francs: f32,
    clock: f32,
    /// Un mot du terminal, en haut, un instant.
    word: Option<(&'static str, f32)>,
    /// Ce que l'on a déjà lu de la messagerie, pour prévenir quand il en arrive.
    mails: usize,
    started: bool,
}

/// Le code que l'on finit par trouver quelque part.
pub const SECRET: &str = "3617 TOILE";

impl Default for Minitel {
    fn default() -> Self {
        Self {
            state: State::Idle,
            code: String::new(),
            page: Page::new(),
            sent: 0.0,
            typed: String::new(),
            ready: false,
            francs: 0.0,
            clock: 0.0,
            word: None,
            mails: 0,
            started: false,
        }
    }
}

impl Minitel {
    fn show(&mut self, town: &Town) {
        let mut p = Page::new();
        match &mut self.state {
            State::Idle => idle(&mut p, town),
            State::Dialing(_) => {
                p.mid(10, 5, "APPEL EN COURS");
                p.big((COLS - self.code.chars().count() as i32 * 2) / 2, 12, 7, 0, &self.code);
                p.mid(16, 3, "ne raccrochez pas");
            }
            State::On(s) => s.page(&mut p, town),
            State::Surf(_) => {}
        }
        self.page = p;
        self.sent = 0.0;
        self.typed.clear();
    }

    fn hang_up(&mut self, town: &Town, out: &mut Out) {
        self.state = State::Idle;
        self.word = Some(("DÉCONNEXION", 2.0));
        out.bip(Sound::Hangup);
        self.show(town);
    }

    fn dial(&mut self, typed: &str, town: &Town, out: &mut Out) {
        let code = folded(typed);
        self.code = if code == "3611" { "3611 ANNUAIRE".into() } else { code };
        self.state = State::Dialing(2.6);
        out.bip(Sound::Carrier);
        self.show(town);
    }

    /// Va directement voir un service, comme si l'on avait déjà attendu.
    fn open(&mut self, code: &str, town: &Town, out: &mut Out) {
        self.code = code.into();
        if code == SECRET {
            self.state = State::Surf(Box::new(Web::new(town)));
            out.bip(Sound::Modem);
            return;
        }
        out.heard.extend(services::whisper(code, town).map(|k| k as u8));
        self.state = State::On(services::find(code, town));
        self.show(town);
    }

    fn follow(&mut self, go: Go, town: &Town, out: &mut Out) {
        match go {
            Go::Stay => self.typed.clear(),
            Go::Show => self.show(town),
            Go::Home if self.code == "3615 ILE" => self.hang_up(town, out),
            Go::Home => self.open("3615 ILE", town, out),
            Go::Quit => self.hang_up(town, out),
            Go::Code(c) => self.open(c, town, out),
            Go::Dial(typed) => self.dial(&typed, town, out),
        }
    }

    /// Une lettre de plus dans le champ, si elle y a sa place.
    fn type_in(&mut self, l: Letter, out: &mut Out) {
        let n = self.typed.chars().count() as i32;
        let digit = if l.c.is_ascii_digit() { Some(l.c) } else { l.digit };
        let c = match self.page.field {
            Field::None => return,
            Field::Digits { .. } => digit,
            Field::Code { .. } if n < 4 => digit,
            // « 3615ILE » ou « 3615 ILE » : l'espace se met tout seul.
            Field::Code { .. } if n == 4 && !l.c.is_whitespace() => {
                self.typed.push(' ');
                crate::plain_letter(l.c)
            }
            Field::Code { .. } => crate::plain_letter(l.c).or(l.c.is_whitespace().then_some(' ').filter(|_| n == 4)),
            Field::Text { .. } => (font::known(l.c) && !l.c.is_control()).then_some(l.c),
        };
        let room = match self.page.field {
            Field::Text { w, .. } | Field::Digits { w, .. } | Field::Code { w, .. } => w,
            Field::None => 0,
        };
        if let Some(c) = c
            && (self.typed.chars().count() as i32) < room
        {
            self.typed.push(c);
            self.ready = false;
            out.bip(Sound::Key);
        }
    }

    /// Haut et bas remplissent le champ sans clavier : un numéro, un code du sommaire, une lettre, ou une phrase toute prête.
    fn spin(&mut self, up: i32, out: &mut Out) {
        fn turn<'a>(all: &[&'a str], now: &str, by: i32) -> &'a str {
            let n = all.len() as i32;
            let k = all.iter().position(|a| *a == now).map_or(if by > 0 { 0 } else { n - 1 }, |k| (k as i32 + by).rem_euclid(n));
            all[k as usize]
        }
        let ideas = if let State::On(s) = &self.state { s.phrases() } else { vec![] };
        self.typed = match self.page.field {
            Field::None => return,
            Field::Digits { w, .. } => {
                let top = 10_i32.pow(w.clamp(1, 4) as u32) - 1;
                self.typed.parse::<i32>().map_or(1, |n| (n + up - 1).rem_euclid(top) + 1).to_string()
            }
            // Le code dont on ne parle pas se cache tout au bout de la liste.
            Field::Code { .. } if self.spelled() => {
                let last = self.typed.pop().map_or(b'A', |c| c as u8);
                format!("{}{}", self.typed, (b'A' + (i32::from(last - b'A') - up).rem_euclid(26) as u8) as char)
            }
            // Après lui, on épelle, lettre par lettre, ceux que personne ne donne.
            Field::Code { .. } => {
                let all: Vec<_> = services::CODES.iter().map(|c| c.0).chain([SECRET, "3615 A"]).collect();
                let code = turn(&all, &self.typed, -up);
                if code == "3615 A" {
                    self.word = Some(("DROITE : UNE LETTRE DE PLUS", 3.0));
                }
                code.into()
            }
            Field::Text { .. } if !ideas.is_empty() => turn(&ideas, &self.typed, -up).into(),
            Field::Text { .. } => {
                let k = self.typed.bytes().next().filter(u8::is_ascii_uppercase).map(|c| (c - b'A') as i32);
                let k = k.map_or(if up < 0 { 0 } else { 25 }, |k| (k - up).rem_euclid(26));
                ((b'A' + k as u8) as char).to_string()
            }
        };
        self.ready = true;
        out.bip(Sound::Key);
    }

    /// En train d'épeler un code qui n'est dans aucune liste ?
    fn spelled(&self) -> bool {
        let word = self.typed.strip_prefix("3615 ").filter(|w| !w.is_empty() && w.bytes().all(|c| c.is_ascii_uppercase()));
        word.is_some() && matches!(self.page.field, Field::Code { .. }) && services::CODES.iter().all(|c| c.0 != self.typed)
    }

    fn buttons(&mut self, pad: &Pad, town: &Town, out: &mut Out) {
        let up = pad.hit(key::UP) as i32 - pad.hit(key::DOWN) as i32;
        if up != 0 && (town.thumbs || self.ready || self.typed.is_empty()) {
            self.spin(up, out);
        }
        let hit = [key::RUB, key::START, key::BACK, key::HOME, key::NEXT, key::PREV, key::AGAIN].into_iter().find(|k| pad.hit(*k));
        // Les flèches tournent les pages, comme un doigt sur le bord.
        let hit = hit.or(pad.hit(key::RIGHT).then_some(key::NEXT)).or(pad.hit(key::LEFT).then_some(key::PREV));
        let Some(k) = hit else { return };
        out.bip(Sound::Key);
        if k == key::RUB || k == key::PREV && town.thumbs && self.spelled() {
            self.typed.pop();
            return;
        }
        if k == key::NEXT && town.thumbs && self.spelled() {
            if self.typed.len() < 16 {
                self.typed.push('A');
            }
            return;
        }
        let text = self.typed.trim().to_string();
        let ask = match k {
            key::START => Ask::Send(text.clone()),
            key::NEXT => Ask::Next,
            key::AGAIN => Ask::Again,
            _ => Ask::Back,
        };
        match &mut self.state {
            State::Idle => {
                if k == key::START && !text.is_empty() {
                    self.dial(&text, town, out);
                } else if k == key::NEXT {
                    self.dial("3615 ILE", town, out);
                } else {
                    self.show(town);
                }
            }
            State::Dialing(_) if k == key::BACK || k == key::HOME => self.hang_up(town, out),
            State::On(_) if k == key::HOME => self.follow(Go::Home, town, out),
            State::On(s) => {
                let go = s.ask(ask, town, out);
                self.follow(go, town, out);
            }
            _ => {}
        }
    }
}

impl Screen for Minitel {
    fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out) {
        self.clock += dt;
        if !self.started {
            self.started = true;
            self.mails = town.mail.len();
            self.show(town);
        }
        if let State::Surf(web) = &mut self.state {
            web.step(pad, dt, town, out);
            if web.closed {
                self.hang_up(town, out);
            }
            return;
        }
        if let Some((_, t)) = &mut self.word {
            *t -= dt;
            if *t <= 0.0 {
                self.word = None;
            }
        }
        let all = self.page.puts.len() as f32;
        let before = self.sent;
        self.sent = (self.sent + dt * BAUDS * 2.0).min(all);
        if before < all && (before / 16.0) as i32 != (self.sent / 16.0) as i32 {
            out.at(Sound::Disk, 1.6);
        }
        if !pad.typed.is_empty() || pad.hit != 0 || pad.click {
            self.sent = all;
        }
        for l in &pad.typed {
            self.type_in(*l, out);
        }
        self.buttons(pad, town, out);
        match &mut self.state {
            State::Dialing(t) => {
                *t -= dt;
                if *t <= 0.0 {
                    let code = self.code.clone();
                    self.open(&code, town, out);
                }
            }
            State::On(s) => {
                self.francs += dt * FRANCS / 60.0;
                if s.tick(dt, town) {
                    let typed = std::mem::take(&mut self.typed);
                    self.show(town);
                    self.typed = typed;
                    self.sent = self.page.puts.len() as f32;
                }
            }
            _ => {}
        }
        if town.mail.len() != self.mails {
            self.mails = town.mail.len();
            if self.code != "3615 AMIS" {
                self.word = Some(("MESSAGE : 3615 AMIS", 5.0));
                out.bip(Sound::Mail);
            }
        }
    }

    fn draw(&mut self, c: &mut Canvas, town: &Town) {
        if let State::Surf(web) = &mut self.state {
            return web.draw(c, town);
        }
        c.whole();
        c.clear(ink::GREYS);
        let lit = self.clock % 1.0 < 0.6;
        for (x, y, cell) in self.page.puts.iter().take(self.sent as usize) {
            stamp(c, *x, *y, *cell, lit);
        }
        // Le curseur court devant ce qui arrive.
        if let Some((x, y, _)) = self.page.puts.get(self.sent as usize)
            && self.sent > 0.0
        {
            c.rect(x * CW, y * CH, CW, CH, ink::GREYS + 7);
        }
        let done = self.sent as usize >= self.page.puts.len();
        if let Field::Text { x, y, w } | Field::Digits { x, y, w } | Field::Code { x, y, w } = self.page.field
            && done
        {
            let mut n = 0;
            for ch in self.typed.chars() {
                stamp(c, x + n, y, Cell { sign: Sign::Char(ch), ink: 7, back: 0, size: (1, 1), blink: false }, lit);
                n += 1;
            }
            for k in n..w {
                stamp(c, x + k, y, Cell { sign: Sign::Char('.'), ink: 3, back: 0, size: (1, 1), blink: false }, lit);
            }
            if lit && n < w {
                c.rect((x + n) * CW, y * CH + CH - 3, CW, 2, ink::GREYS + 7);
            }
        }
        // La ligne du haut n'appartient qu'au terminal.
        c.rect(0, 0, COLS * CW, CH, ink::GREYS + 1);
        let say = |c: &mut Canvas, x: i32, text: &str, g: u8| {
            for (k, ch) in text.chars().enumerate() {
                stamp(c, x + k as i32, 0, Cell { sign: Sign::Char(ch), ink: g, back: 1, size: (1, 1), blink: false }, true);
            }
        };
        match (&self.state, self.word) {
            (_, Some((word, _))) => say(c, 1, word, 7),
            (State::Idle, _) => say(c, 1, "MINITEL 1B", 5),
            _ => say(c, 1, &self.code, 7),
        }
        if self.francs > 0.0 {
            say(c, 26, &format!("{:>6} F", format!("{:.2}", self.francs).replace('.', ",")), 5);
        }
        let on = matches!(self.state, State::On(_));
        say(c, 37, if on { "C" } else { "F" }, if on || lit { 7 } else { 1 });
    }

    fn song(&self) -> Option<Song> {
        match &self.state {
            State::Surf(web) => web.song(),
            _ => None,
        }
    }

    fn writes(&self) -> bool {
        match &self.state {
            State::Surf(web) => web.writes(),
            _ => true,
        }
    }

    fn size(&self) -> (i32, i32) {
        match &self.state {
            State::Surf(web) => web.size(),
            _ => (COLS * CW, ROWS * CH),
        }
    }
}

fn stamp(c: &mut Canvas, x: i32, y: i32, cell: Cell, lit: bool) {
    let (px, py) = (x * CW, y * CH);
    let (w, h) = (cell.size.0 as i32, cell.size.1 as i32);
    c.rect(px, py, CW * w, CH * h, ink::GREYS + cell.back);
    if cell.blink && !lit {
        return;
    }
    match cell.sign {
        Sign::Blocks(bits) => {
            for k in 0..6 {
                if bits >> k & 1 == 1 {
                    c.rect(px + k % 2 * 4, py + k / 2 * 4, 4, 4, ink::GREYS + cell.ink);
                }
            }
        }
        Sign::Char(ch) => {
            let wide = font::each(ch, true, |_, _| {});
            let shift = (CW - wide).max(0) / 2;
            font::each(ch, true, |i, j| {
                c.rect(px + (shift + i) * w, py + (3 + j) * h, w, h, ink::GREYS + cell.ink);
            });
        }
    }
}

/// L'écran d'accueil, avant d'appeler qui que ce soit.
fn idle(p: &mut Page, town: &Town) {
    let mut art = Canvas::new(80, 27);
    art.clear(0);
    // Un petit Minitel, qui se regarde lui-même.
    art.rect(26, 2, 28, 17, 4);
    art.rect(28, 3, 24, 14, 6);
    art.rect(30, 5, 18, 10, 0);
    for (y, w) in [(6, 9), (8, 13), (10, 6), (12, 11)] {
        art.rect(32, y, w, 1, 7);
    }
    art.rect(49, 6, 2, 1, 2);
    art.rect(49, 9, 2, 1, 2);
    art.slab((19.0, 24.0, 56.0), (25.0, 18.0, 62.0), 5);
    for y in 0..2 {
        for x in 0..10 {
            art.rect(24 + x * 3 + y, 20 + y * 2, 2, 1, 1);
        }
    }
    p.picture(0, 2, &art);
    p.big(9, 11, 7, 0, "BONSOIR ILE");
    p.mid(14, 5, "Composez le code du service,");
    p.mid(15, 5, town.hands("puis la touche Envoi (Entrée)", "puis le bouton Envoi (A)"));
    p.tall(8, 17, 7, 0, "►");
    p.code_field(10, 18, 22);
    p.text(4, 20, 4, "3615 ILE");
    p.text(16, 20, 3, "le sommaire de l'île");
    p.text(4, 21, 4, "3611");
    p.text(16, 21, 3, "l'annuaire");
    p.foot(town.hands("Envoi : appeler     Échap : s'en aller", "Envoi : appeler     Vue : s'en aller"));
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn town() -> Town {
        Town {
            name: "Bartholomée-Sidonie d'Île".into(),
            friends: vec!["Un nom de vingt-quatre let".into(), "Zoé".into()],
            mail: (0..12)
                .map(|k| (format!("Bartholomée-Sidonie {k}"), "Un message assez long pour prendre deux lignes entières, oui.".into()))
                .collect(),
            pranks: (0..9)
                .map(|k| {
                    (
                        format!("Une bêtise au titre plutôt long {k}"),
                        "Un indice qui prend son temps, avec des virgules, et même une ou deux propositions.".into(),
                        250,
                    )
                })
                .collect(),
            winks: (0..9)
                .map(|k| (format!("Rayon {k}"), "Près d'un arbre, mais pas celui-là : l'autre, un peu plus loin, vers le nord.".into()))
                .collect(),
            done: [12, 52, 7, 42],
            hour: 14.5,
            sky: Some("Un dragon est signalé au-dessus de la mairie.".into()),
            ..Town::default()
        }
    }

    fn drive(m: &mut Minitel, text: &str, k: u16, town: &Town) -> Out {
        let mut out = Out::default();
        for c in text.chars() {
            m.step(&Pad { typed: vec![c.into()], ..Pad::default() }, 0.02, town, &mut out);
        }
        m.step(&Pad { hit: k, ..Pad::default() }, 0.02, town, &mut out);
        out
    }

    /// Tous les services, toutes leurs pages : rien ne dépasse, et tout s'écrit avec notre police.
    #[test]
    fn no_page_spills() {
        let town = town();
        let mut c = Canvas::new(320, 300);
        let mut spills: Vec<String> = vec![];
        for (code, _) in services::CODES {
            let mut m = Minitel::default();
            let mut out = drive(&mut m, code, key::START, &town);
            for _ in 0..200 {
                m.step(&Pad::default(), 0.02, &town, &mut out);
            }
            assert!(matches!(m.state, State::On(_)), "{code} ne répond pas");
            let mut dice = crate::Dice::new(crate::seed_of(code));
            for turn in 0..400 {
                for s in &m.page.spill {
                    let s = format!("{code} : {s}");
                    if !spills.contains(&s) {
                        spills.push(s);
                    }
                }
                for (_, _, cell) in &m.page.puts {
                    if let Sign::Char(ch) = cell.sign {
                        assert!(font::known(ch), "{code} : « {ch} »");
                    }
                }
                m.draw(&mut c, &town);
                let text =
                    *dice.pick(&["1", "2", "3", "4", "5", "", "7", "12", "E", "A", "S", "NORD", "PRENDRE LAMPE", "Bonjour", "MAIRE"]);
                let k = *dice.pick(&[key::START, key::START, key::START, key::NEXT, key::BACK, key::AGAIN, key::RUB]);
                drive(&mut m, text, k, &town);
                m.step(&Pad::default(), 0.3, &town, &mut out);
                if !matches!(m.state, State::On(_)) || m.code != *code {
                    m.code = code.to_string();
                    m.state = State::On(services::find(code, &town));
                    m.show(&town);
                }
                assert!(turn < 1_000);
            }
        }
        assert!(spills.is_empty(), "ça déborde : {spills:#?}");
    }

    #[test]
    fn a_french_keyboard_dials_without_shift() {
        let (mut m, town, mut out) = (Minitel::default(), town(), Out::default());
        // Les touches « " », « ' », « & », « ( » : 3, 6, 1, 5 sans Maj ; ici 3-6-1-5.
        for (c, d) in [('"', '3'), ('-', '6'), ('&', '1'), ('(', '5')] {
            m.step(&Pad { typed: vec![Letter { c, digit: Some(d) }], ..Pad::default() }, 0.02, &town, &mut out);
        }
        for c in "île".chars() {
            m.step(&Pad { typed: vec![c.into()], ..Pad::default() }, 0.02, &town, &mut out);
        }
        assert_eq!(m.typed, "3615 ILE");
        m.step(&Pad { hit: key::START, ..Pad::default() }, 0.02, &town, &mut out);
        assert!(matches!(m.state, State::Dialing(_)));
        assert!(out.bips.iter().any(|b| b.sound == Sound::Carrier));
        for _ in 0..160 {
            m.step(&Pad::default(), 0.02, &town, &mut out);
        }
        assert!(matches!(m.state, State::On(_)) && m.francs > 0.0);
        // Sommaire, au sommaire, raccroche.
        m.step(&Pad { hit: key::HOME, ..Pad::default() }, 0.02, &town, &mut out);
        assert!(matches!(m.state, State::Idle));
    }

    #[test]
    fn the_menu_takes_a_number_or_a_whole_code() {
        for (typed, code) in [("6", "3615 PENDU"), ("3615pendu", "3615 PENDU"), ("3611", "3611 ANNUAIRE"), ("3617toile", SECRET)] {
            let (mut m, town) = (Minitel { started: true, ..Minitel::default() }, town());
            m.open("3615 ILE", &town, &mut Out::default());
            let mut out = drive(&mut m, typed, key::START, &town);
            for _ in 0..160 {
                m.step(&Pad::default(), 0.02, &town, &mut out);
            }
            assert_eq!(m.code, code);
        }
    }

    #[test]
    fn the_secret_code_opens_the_web() {
        let (mut m, town) = (Minitel::default(), town());
        let mut out = drive(&mut m, "3617toile", key::START, &town);
        for _ in 0..160 {
            m.step(&Pad::default(), 0.02, &town, &mut out);
        }
        assert!(matches!(m.state, State::Surf(_)));
        assert_eq!(m.size(), (480, 360));
        // Et il se trouve quelque part : une annonce, l'annuaire, et le trésor de l'aventure.
        assert!(services::everything().contains(SECRET));
    }

    #[test]
    fn numbers_nobody_has_answer_politely() {
        let (mut m, town) = (Minitel::default(), town());
        let mut out = drive(&mut m, "3615 RIEN", key::START, &town);
        for _ in 0..160 {
            m.step(&Pad::default(), 0.02, &town, &mut out);
        }
        assert!(m.page.spill.is_empty() && matches!(m.state, State::On(_)));
    }

    #[test]
    fn a_whisper_answers_once_dialled() {
        let (mut m, mut town) = (Minitel::default(), town());
        let cross = vec![vec![(-1.0, -1.0), (1.0, 1.0)], vec![(-1.0, 1.0), (1.0, -1.0)]];
        let answer = "Une réponse assez longue pour prendre plusieurs lignes, avec un chiffre ou deux, et de quoi réfléchir. ".repeat(2);
        for (word, n) in [("BATEAU", 1), ("ETOILE", 3)] {
            let signs = (0..n).map(|k| (format!("Le Signe numéro {k}"), cross.clone())).collect();
            town.whispers.push(crate::Murmur { word: word.into(), answer: answer.clone(), signs });
        }
        for (k, word) in ["bateau", "étoile"].into_iter().enumerate() {
            let mut out = drive(&mut m, &format!("3615 {word}"), key::START, &town);
            for _ in 0..160 {
                m.step(&Pad::default(), 0.02, &town, &mut out);
            }
            assert_eq!(out.heard, [k as u8]);
            assert!(m.page.spill.is_empty(), "{word} : {:?}", m.page.spill);
            m.step(&Pad { hit: key::HOME, ..Pad::default() }, 0.02, &town, &mut out);
            m.step(&Pad { hit: key::HOME, ..Pad::default() }, 0.02, &town, &mut out);
        }
    }

    #[test]
    fn mail_goes_out_short_and_slowly() {
        let (mut m, town) = (Minitel::default(), town());
        m.started = true;
        m.open("3615 AMIS", &town, &mut Out::default());
        let out = drive(&mut m, "Rendez-vous au phare", key::START, &town);
        assert_eq!(out.mails, vec!["Rendez-vous au phare".to_string()]);
        let out = drive(&mut m, "Encore", key::START, &town);
        assert!(out.mails.is_empty(), "un message par seconde, pas plus");
    }

    #[test]
    fn arrows_never_eat_what_was_typed() {
        let (mut m, mut town) = (Minitel::default(), town());
        m.open("3615 AMIS", &town, &mut Out::default());
        m.started = true;
        let up = Pad { hit: key::UP, ..Pad::default() };
        let step = |m: &mut Minitel, pad: &Pad, town: &Town| m.step(pad, 0.02, town, &mut Out::default());
        for c in "Rendez-vous au phare".chars() {
            step(&mut m, &Pad { typed: vec![c.into()], ..Pad::default() }, &town);
        }
        step(&mut m, &up, &town);
        assert_eq!(m.typed, "Rendez-vous au phare");
        // Avec une manette en main, haut et bas sont la seule façon d'écrire.
        town.thumbs = true;
        step(&mut m, &up, &town);
        let first = m.typed.clone();
        assert!(m.ready && first != "Rendez-vous au phare");
        step(&mut m, &up, &town);
        assert_ne!(m.typed, first);
    }

    #[test]
    fn every_code_can_be_dialled_without_a_keyboard() {
        let (mut m, town) = (Minitel { started: true, ..Minitel::default() }, town());
        m.show(&town);
        let mut seen = vec![];
        for _ in 0..services::CODES.len() + 1 {
            m.spin(-1, &mut Out::default());
            seen.push(m.typed.clone());
        }
        assert_eq!(seen[0], "3615 ILE");
        assert!(seen.last().is_some_and(|s| s == SECRET), "le code dont on ne parle pas vient en dernier : {seen:?}");
        // Puis n'importe quel mot, à la manette seule.
        let town = Town { thumbs: true, ..town };
        let mut press = |hit: u16| m.step(&Pad { hit, ..Pad::default() }, 0.02, &town, &mut Out::default());
        press(key::DOWN);
        for k in [key::DOWN, key::NEXT, key::DOWN, key::DOWN, key::NEXT, key::PREV] {
            press(k);
        }
        assert_eq!(m.typed, "3615 BC");
    }
}
