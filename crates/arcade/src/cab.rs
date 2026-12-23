//! La borne elle-même : l'accueil qui tourne en boucle, le choix du jeu, la partie, les initiales et le tableau.

use crate::canvas::{Canvas, Pose, ink};
use crate::games::{self, DT, Game, H, W};
use crate::{Best, Dice, Feat, Out, Pad, Score, Screen, Song, Sound, Town, art, font, key, tag_of};

/// Ceux qui étaient là avant vous : la borne ne montre jamais un tableau vide.
const LOCALS: [(&str, &str); 6] =
    [("LUL", "Lulu"), ("PIM", "Pims"), ("GAS", "Gaston"), ("MAM", "Mamie Groseille"), ("ODI", "Odile"), ("MOI", "un inconnu")];

/// Ce qu'ils ont fait, jeu par jeu : de quoi donner envie, sans décourager.
fn local_score(feat: Feat, k: usize) -> u32 {
    let top = match feat {
        Feat::Maze => 12_000,
        Feat::Hens => 9_000,
        Feat::Bricks => 14_000,
        Feat::Herd => 6_000,
        Feat::Rally => 16_000,
        Feat::Mill => 11_000,
        _ => 5_000,
    };
    top * [100, 74, 52, 34, 20, 8][k.min(5)] / 100
}

enum Scene {
    /// La machine s'allume.
    Boot(f32),
    /// Personne ne joue : le titre, une partie de démonstration, un tableau.
    Attract(f32),
    Menu,
    Play {
        paused: bool,
    },
    Over(f32),
    Sign {
        tag: [u8; 3],
        at: usize,
    },
    Table(f32),
}

pub struct Cab {
    scene: Scene,
    dice: Dice,
    /// Le jeu choisi, dans l'ordre du menu.
    pick: usize,
    game: Option<Box<dyn Game>>,
    /// Le jeu de démonstration, sa toile à lui, et depuis combien de temps il tourne.
    demo: Box<dyn Game>,
    screen: Canvas,
    /// Où regarde la lucarne du menu : elle suit le héros, sans se presser.
    look: (f32, f32),
    shown: usize,
    demo_t: f32,
    /// Le dernier score signé : il est au tableau avant même que l'hôte ait répondu.
    fresh: Option<Score>,
    clock: f32,
    spare: f32,
    wait: Pad,
    /// L'éclair d'un changement d'écran.
    wipe: f32,
    auto: bool,
}

impl Cab {
    pub fn new(seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let shown = dice.index(games::LIST.len());
        Self {
            scene: Scene::Boot(1.9),
            demo: games::start(games::LIST[shown], seed),
            dice,
            pick: 0,
            game: None,
            screen: Canvas::new(W, H),
            look: (160.0, 120.0),
            shown,
            demo_t: 0.0,
            fresh: None,
            clock: 0.0,
            spare: 0.0,
            wait: Pad::default(),
            wipe: 0.0,
            auto: false,
        }
    }

    /// Les jeux avancent par soixantièmes ; une touche enfoncée entre deux pas attend le suivant.
    pub fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out) {
        self.wait.hit |= pad.hit;
        self.wait.typed.extend(pad.typed.iter().copied());
        self.wait.click |= pad.click;
        self.wait.moved |= pad.moved;
        self.wait.wheel += pad.wheel;
        (self.wait.held, self.wait.down, self.wait.at) = (pad.held, pad.down, pad.at);
        self.spare = (self.spare + dt).min(DT * 5.0);
        while self.spare >= DT {
            self.spare -= DT;
            let pad = std::mem::take(&mut self.wait);
            self.wait = pad.after();
            self.tick(&pad, town, out);
        }
    }

    fn feat(&self) -> Feat {
        games::LIST[self.pick]
    }

    fn go(&mut self, scene: Scene) {
        self.scene = scene;
        self.wipe = 1.0;
    }

    /// Lance la démonstration d'un jeu, déjà bien entamée.
    fn show(&mut self, k: usize) {
        self.shown = k;
        self.demo_t = 0.0;
        self.demo = games::start(games::LIST[k], (self.clock * 1_000.0) as u32);
        for _ in 0..260 {
            self.watch();
        }
        self.look = self.demo.eye();
    }
    fn watch(&mut self) {
        self.demo_t += DT;
        let pad = self.demo.pilot();
        self.demo.step(&pad, &mut Out::default());
        let (x, y) = self.demo.eye();
        self.look.0 += (x - self.look.0) * 0.05;
        self.look.1 += (y - self.look.1) * 0.05;
        if self.demo.run().over {
            self.demo = games::start(games::LIST[self.shown], (self.clock * 1_000.0) as u32);
        }
    }

    fn play(&mut self, town: &Town, out: &mut Out) {
        let feat = self.feat();
        let mut game = games::start(feat, (self.clock * 7_919.0) as u32 ^ self.dice.index(1 << 20) as u32);
        game.run_mut().best = table(feat, town, self.fresh.as_ref()).first().map_or(0, |b| b.points);
        self.game = Some(game);
        self.go(Scene::Play { paused: false });
        out.bip(Sound::Ready);
    }

    fn tick(&mut self, pad: &Pad, town: &Town, out: &mut Out) {
        self.clock += DT;
        self.wipe = (self.wipe - DT * 3.5).max(0.0);
        match &mut self.scene {
            Scene::Boot(t) => {
                *t -= DT;
                if *t <= 0.0 || pad.yes() {
                    out.bip(Sound::Tick);
                    self.go(Scene::Attract(0.0));
                }
            }
            Scene::Attract(t) => {
                *t += DT;
                let t = *t;
                if pad.yes() || pad.click {
                    out.bip(Sound::Coin);
                    self.show(self.pick);
                    self.go(Scene::Menu);
                    return;
                }
                // Neuf secondes de titre, douze de partie, sept de tableau.
                if (9.0..21.0).contains(&t) {
                    if t - DT < 9.0 {
                        self.show((self.shown + 1) % games::LIST.len());
                    }
                    self.watch();
                } else if t > 28.0 {
                    self.scene = Scene::Attract(0.0);
                }
            }
            Scene::Menu => {
                self.watch();
                let n = games::LIST.len();
                let mut pick = self.pick;
                if pad.hit(key::DOWN) || pad.wheel < 0.0 {
                    pick = (pick + 1) % n;
                }
                if pad.hit(key::UP) || pad.wheel > 0.0 {
                    pick = (pick + n - 1) % n;
                }
                let over = pad.at.and_then(|(x, y)| row_at(x, y));
                if pad.moved
                    && let Some(k) = over
                {
                    pick = k;
                }
                if pick != self.pick {
                    self.pick = pick;
                    out.bip(Sound::Tick);
                    self.show(pick);
                }
                if pad.yes() || pad.click && over.is_some() {
                    self.play(town, out);
                } else if pad.hit(key::BACK) {
                    out.bip(Sound::Back);
                    self.go(Scene::Attract(0.0));
                }
            }
            Scene::Play { paused } => {
                if pad.hit(key::BACK) {
                    self.game = None;
                    out.bip(Sound::Back);
                    self.show(self.pick);
                    self.go(Scene::Menu);
                    return;
                }
                if pad.hit(key::START) {
                    *paused = !*paused;
                    out.bip(Sound::Tick);
                }
                if *paused {
                    return;
                }
                let Some(game) = &mut self.game else { return self.go(Scene::Menu) };
                if self.auto {
                    let pad = game.pilot();
                    game.step(&pad, out);
                } else {
                    game.step(pad, out);
                }
                if game.run().over {
                    out.bip(Sound::Over);
                    self.go(Scene::Over(0.0));
                }
            }
            Scene::Over(t) => {
                *t += DT;
                if *t > 3.5 || *t > 0.8 && (pad.yes() || pad.click) {
                    let points = self.game.as_ref().map_or(0, |g| g.run().points);
                    if points == 0 {
                        self.show(self.pick);
                        return self.go(Scene::Menu);
                    }
                    let first = self
                        .fresh
                        .as_ref()
                        .map(|s| s.tag.clone())
                        .unwrap_or_else(|| if town.tag.len() == 3 { town.tag.clone() } else { tag_of(&town.name) });
                    let mut tag = [b'A'; 3];
                    tag.iter_mut().zip(first.bytes()).for_each(|(a, b)| *a = b);
                    self.go(Scene::Sign { tag, at: 0 });
                }
            }
            Scene::Sign { tag, at } => {
                if let Some(c) = pad.typed.iter().find_map(|l| crate::plain_letter(l.c)) {
                    // Au clavier, on tape ses lettres ; elles ne sont pas aussi des flèches.
                    tag[(*at).min(2)] = c as u8;
                    *at = (*at + 1).min(3);
                    out.bip(Sound::Letter);
                    return;
                }
                let turn = pad.hit(key::DOWN) as i32 - pad.hit(key::UP) as i32;
                if turn != 0 && *at < 3 {
                    tag[*at] = b'A' + (tag[*at] as i32 - b'A' as i32 + turn).rem_euclid(26) as u8;
                    out.bip(Sound::Letter);
                }
                if pad.hit(key::LEFT) || pad.hit(key::BACK) {
                    *at = at.saturating_sub(1);
                    out.bip(Sound::Tick);
                }
                if pad.hit(key::RIGHT) {
                    *at = (*at + 1).min(3);
                    out.bip(Sound::Tick);
                }
                if pad.yes() || pad.click {
                    if *at < 3 && !pad.hit(key::START) {
                        *at += 1;
                        out.bip(Sound::Letter);
                        return;
                    }
                    let tag = String::from_utf8_lossy(tag).into_owned();
                    let points = self.game.as_ref().map_or(0, |g| g.run().points);
                    let score = Score { feat: self.feat(), points, tag };
                    let first = table(score.feat, town, None).first().is_none_or(|b| points > b.points);
                    out.bip(if first { Sound::Record } else { Sound::Good });
                    out.scores.push(score.clone());
                    self.fresh = Some(score);
                    self.game = None;
                    self.go(Scene::Table(0.0));
                }
            }
            Scene::Table(t) => {
                *t += DT;
                if *t > 9.0 || *t > 0.5 && (pad.yes() || pad.click || pad.hit(key::BACK)) {
                    out.bip(Sound::Tick);
                    self.show(self.pick);
                    self.go(Scene::Menu);
                }
            }
        }
    }

    pub fn song(&self) -> Option<Song> {
        match self.scene {
            Scene::Attract(_) | Scene::Menu | Scene::Table(_) => Some(Song::Attract),
            Scene::Play { paused: false } => Some(games::song(self.feat())),
            _ => None,
        }
    }

    pub fn draw(&mut self, c: &mut Canvas, town: &Town) {
        c.whole();
        match &self.scene {
            Scene::Boot(t) => boot(c, 1.9 - t),
            Scene::Attract(t) if *t < 9.0 => {
                self.sunset(c);
                logo(c, 30, *t);
                c.shout_mid(W / 2, 112, "7 JEUX  ·  1 BOUTON", ink::PAPER);
                self.button(c, 176);
                c.text_mid(W / 2, H - 14, "© 1987 La mairie, salle des fêtes", ink::LILAC);
            }
            Scene::Attract(t) if *t < 21.0 => {
                self.demo.draw(c);
                if self.clock % 1.6 < 1.1 {
                    c.title(W / 2, 176, "INSÉREZ UN BOUTON", false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
                }
                c.shout_mid(W / 2, 200, town.hands("ESPACE", "BOUTON A"), ink::PAPER);
            }
            Scene::Attract(t) => {
                self.sunset(c);
                self.board(c, games::LIST[self.shown], town, (*t - 21.0) * 1.4);
                self.button(c, 206);
            }
            Scene::Menu => self.menu(c, town),
            Scene::Play { paused } => {
                if let Some(g) = &self.game {
                    g.draw(c);
                }
                if *paused {
                    c.veil(0, 0, W, H, ink::DEEP, 9);
                    c.title(W / 2, 74, "PAUSE", true, &[ink::LEMON, ink::GOLD, ink::ORANGE], ink::DEEP);
                    c.shout_mid(W / 2, 124, town.hands("ENTRÉE  reprendre", "MENU  reprendre"), ink::PAPER);
                    c.shout_mid(W / 2, 140, town.hands("RETOUR ARRIÈRE  autre jeu", "LB  autre jeu"), ink::PAPER);
                    c.shout_mid(W / 2, 156, town.hands("ÉCHAP  quitter la borne", "VUE  quitter la borne"), ink::PAPER);
                }
            }
            Scene::Over(t) => {
                if let Some(g) = &self.game {
                    g.draw(c);
                    c.veil(0, 0, W, H, ink::DEEP, (t * 20.0).min(10.0) as u8);
                    let drop = (1.0 - (t * 2.0).min(1.0)).powi(2) * 90.0;
                    c.title(W / 2, 76 - drop as i32, "PARTIE FINIE", true, &[ink::PINK, ink::RED, ink::BLOOD], ink::DEEP);
                    if *t > 0.6 {
                        c.title(W / 2, 130, &crate::spaced(g.run().points), false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
                    }
                }
            }
            Scene::Sign { tag, at } => {
                self.sunset(c);
                c.title(W / 2, 34, "VOS INITIALES", false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
                let points = self.game.as_ref().map_or(0, |g| g.run().points);
                c.shout_mid(W / 2, 62, &format!("{} : {}", self.feat().name(), crate::spaced(points)), ink::PAPER);
                for (k, b) in tag.iter().enumerate() {
                    let x = W / 2 + (k as i32 - 1) * 46;
                    let on = k == *at;
                    c.rect(x - 19, 88, 38, 46, ink::DEEP);
                    c.frame(x - 19, 88, 38, 46, if on { ink::GOLD } else { ink::PURPLE });
                    let fill: &[u8] = if on { &[ink::WHITE, ink::LEMON, ink::GOLD] } else { &[ink::LILAC, ink::PURPLE] };
                    c.title(x, 97, &(*b as char).to_string(), true, fill, ink::BLACK);
                    if on && self.clock % 0.6 < 0.4 {
                        c.shout_mid(x, 78, "↑", ink::GOLD);
                        c.shout_mid(x, 139, "↓", ink::GOLD);
                    }
                }
                let ready = *at == 3;
                c.shout_mid(
                    W / 2,
                    166,
                    if ready {
                        town.hands("ENTRÉE pour signer", "A pour signer")
                    } else {
                        town.hands("Tapez vos trois lettres", "Choisissez vos trois lettres")
                    },
                    if ready { ink::LEMON } else { ink::PAPER },
                );
            }
            Scene::Table(t) => {
                self.sunset(c);
                self.board(c, self.feat(), town, *t * 2.2);
                c.shout_mid(W / 2, H - 20, town.hands("ESPACE  continuer", "A  continuer"), ink::PAPER);
            }
        }
        // Un volet qui s'ouvre, d'un écran à l'autre.
        if self.wipe > 0.0 {
            for y in 0..H / 12 {
                let tall = (self.wipe * 12.0) as i32;
                c.rect(0, y * 12, W, tall, ink::BLACK);
            }
        }
    }

    /// « INSÉREZ UN BOUTON », et le bouton.
    fn button(&self, c: &mut Canvas, y: i32) {
        if self.clock % 1.2 < 0.85 {
            c.title(W / 2, y, "INSÉREZ UN BOUTON", false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
        }
        let turn = (self.clock * 3.0).cos();
        for x in [38.0, W as f32 - 38.0] {
            c.oval(x, y as f32 + 7.0, 9.0 * turn.abs().max(0.12) + 1.0, 10.0, ink::DEEP);
            c.oval(x, y as f32 + 7.0, 9.0 * turn.abs().max(0.12), 9.0, ink::MINT);
            if turn.abs() > 0.45 {
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    c.disc(x + a * 3.0 * turn.abs(), y as f32 + 7.0 + b * 3.0, 1.4, ink::PINE);
                }
            }
        }
    }

    /// Le décor de la maison : un soleil en tranches, l'île, et une grille qui file.
    fn sunset(&self, c: &mut Canvas) {
        c.ramp(128, 10, 0x1a0b3a, 0xff7a6a);
        c.sweep(0, 150, 128, 10);
        let mut star = Dice::new(3);
        for _ in 0..50 {
            let (x, y) = (star.index(W as usize) as i32, star.index(70) as i32);
            if (self.clock * 2.0 + x as f32).sin() > -0.6 {
                c.set(x, y, if star.chance(0.3) { ink::WHITE } else { ink::LILAC });
            }
        }
        c.disc(160.0, 128.0, 46.0, ink::GOLD);
        for k in 0..46 {
            let y = 82 + k;
            c.veil(114, y, 92, 1, ink::LEMON, (16 - k * 16 / 46).clamp(0, 16) as u8);
        }
        // Tout ce qui n'est pas dans le disque reprend la couleur du ciel.
        for y in 82..128 {
            let half = (46.0f32.powi(2) - (y as f32 + 0.5 - 128.0).powi(2)).max(0.0).sqrt() as i32;
            for (x, w) in [(114, 46 - half), (160 + half, 46 - half)] {
                let k = (y as f32 / 150.0 * 9.0) as u8;
                c.rect(x, y, w, 1, 128 + k);
            }
        }
        for k in 0..6 {
            c.rect(110, 98 + k * 6, 100, 1 + k / 2, 128 + 7 + (k > 2) as u8);
        }
        // L'île, le phare et le clocher.
        for (x, y, rx, ry) in [(70.0, 152.0, 74.0, 20.0), (236.0, 152.0, 92.0, 28.0), (160.0, 152.0, 60.0, 9.0)] {
            c.oval(x, y, rx, ry, ink::PLUM);
        }
        c.slab((104.0, 43.0, 48.0), (136.0, 41.0, 50.0), ink::PLUM);
        c.rect(41, 100, 9, 5, ink::PLUM);
        c.rect(43, 101, 5, 3, if self.clock % 2.0 < 1.0 { ink::LEMON } else { ink::GOLD });
        c.rect(238, 112, 12, 16, ink::PLUM);
        c.slab((100.0, 243.0, 245.0), (112.0, 236.0, 252.0), ink::PLUM);
        for (x, y) in [(212, 122), (262, 122), (274, 126)] {
            c.rect(x, y, 12, 12, ink::PLUM);
            c.slab((y as f32 - 6.0, x as f32 + 5.0, x as f32 + 7.0), (y as f32, x as f32 - 2.0, x as f32 + 14.0), ink::PLUM);
            c.rect(x + 4, y + 4, 3, 3, ink::GOLD);
        }
        c.rect(0, 150, W, H, ink::DEEP);
        c.rect(0, 150, W, 1, ink::PINK);
        for k in 0..13 {
            let f = ((k as f32 + (self.clock * 1.4).fract()) / 13.0).powi(3);
            let y = 150 + (f * 92.0) as i32;
            c.rect(0, y, W, 1, if f < 0.12 { ink::PURPLE } else { ink::PINK });
        }
        for k in -14..=14 {
            c.line(160 + k * 11, 151, 160 + k * 62, H, ink::PURPLE);
        }
        // Une poule traverse, un mouton suit, et tout recommence.
        let x = (self.clock * 34.0) % 520.0 - 60.0;
        let foot = (self.clock * 8.0) as usize % 2;
        c.stand(art::HEN_SIDE[foot], x, 166.0, false);
        c.stand(art::EWE[foot], x - 26.0, 167.0, false);
        c.stand(art::KID[1 + foot], x - 54.0, 167.0, false);
    }

    fn menu(&mut self, c: &mut Canvas, town: &Town) {
        c.ramp(128, 6, 0x1a0b2e, 0x43154f);
        c.sweep(0, H, 128, 6);
        for k in 0..9 {
            // De petits carreaux en biais, qui défilent lentement.
            let y = (k * 32) as f32 - (self.clock * 9.0) % 32.0;
            for i in 0..11 {
                c.veil(i * 32 + (k % 2) * 16, y as i32, 16, 16, 129, 5);
            }
        }
        c.title(W / 2, 7, "CHOISISSEZ", false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
        for (k, feat) in games::LIST.iter().enumerate() {
            let y = ROWS + k as i32 * STEP;
            let on = k == self.pick;
            if on {
                c.rect(5, y - 5, 146, STEP - 2, ink::GOLD);
                c.bevel(5, y - 5, 146, STEP - 2, ink::LEMON, ink::HONEY);
            } else {
                c.rect(5, y - 5, 146, STEP - 2, ink::DEEP);
                c.bevel(5, y - 5, 146, STEP - 2, ink::PURPLE, ink::BLACK);
            }
            c.bold(20, y, feat.name(), if on { ink::DEEP } else { ink::PAPER });
            c.bold(10, y, if on { "►" } else { "·" }, if on { ink::RED } else { ink::LILAC });
        }
        // La lucarne : le jeu, en vrai, qui se joue tout seul.
        let feat = games::LIST[self.pick];
        self.demo.draw(&mut self.screen);
        let (x, y, w, h) = (160, 32, 154, 112);
        let from = ((self.look.0 as i32 - w / 2).clamp(0, W - w), (self.look.1 as i32 - h / 2).clamp(games::BAR, H - h));
        c.rect(x - 3, y - 3, w + 6, h + 6, ink::BLACK);
        c.bevel(x - 3, y - 3, w + 6, h + 6, ink::LEAD, ink::SILVER);
        c.window(&self.screen, from, x, y, w, h);
        let [what, keys] = games::pitch(feat);
        let keys = if town.thumbs { keys.replace("ESPACE", "A").replace("FLÈCHES", "STICK") } else { keys.into() };
        let mut at = y + h + 9;
        for line in font::wrap(what, w, false) {
            c.text(x, at, &line, ink::PAPER);
            at += font::LINE;
        }
        for (k, line) in font::wrap(&keys, w, false).iter().enumerate() {
            c.text(x, at + 2 + k as i32 * font::LINE, line, ink::MINT);
        }
        let mine = town.best(feat).map_or("jamais joué".into(), |p| format!("vous : {}", crate::spaced(p)));
        c.bold(x, 204, &mine, ink::GOLD);
        if let Some(b) = table(feat, town, self.fresh.as_ref()).first() {
            c.text(x, 216, &format!("record : {} {}", b.tag, crate::spaced(b.points)), ink::LILAC);
        }
        c.rect(0, H - 13, W, 13, ink::DEEP);
        let foot = town.hands("↑ ↓ choisir    ESPACE jouer    ÉCHAP quitter", "↑ ↓ choisir    A jouer    VUE quitter");
        c.text_mid(W / 2, H - 10, foot, ink::PAPER);
    }

    /// Le tableau d'un jeu ; les lignes arrivent une à une.
    fn board(&self, c: &mut Canvas, feat: Feat, town: &Town, shown: f32) {
        c.title(W / 2, 12, feat.name(), false, &[ink::WHITE, ink::LEMON, ink::GOLD], ink::DEEP);
        c.rect(34, 38, 252, 150, ink::DEEP);
        c.frame(34, 38, 252, 150, ink::PURPLE);
        c.frame(36, 40, 248, 146, ink::PLUM);
        for (k, b) in table(feat, town, self.fresh.as_ref()).iter().enumerate() {
            let slide = ((shown * 3.0 - k as f32).clamp(0.0, 1.0) - 1.0).powi(2) * 200.0;
            let y = 48 + k as i32 * 17 + (k > 0) as i32 * 3;
            let blink = b.mine && self.clock % 0.4 < 0.26;
            let tint = if blink {
                ink::WHITE
            } else {
                [ink::GOLD, ink::SILVER, ink::ORANGE, ink::LILAC, ink::LILAC, ink::LILAC, ink::LILAC, ink::LILAC][k.min(7)]
            };
            c.within(37, 41, 246, 144);
            let x = 46 + slide as i32;
            c.bold(x, y, &format!("{}.", k + 1), tint);
            c.bold(x + 20, y, &b.tag, tint);
            let name: String = b.name.chars().take(16).collect();
            c.text(x + 56, y, &name, if b.mine { ink::PAPER } else { ink::GREY });
            c.bold_end(274 + slide as i32, y, &crate::spaced(b.points), tint);
            c.whole();
        }
    }
}

/// Le haut de la première ligne du menu, et l'écart entre deux.
const ROWS: i32 = 38;
const STEP: i32 = 26;

fn row_at(x: f32, y: f32) -> Option<usize> {
    let k = ((y as i32) - ROWS + 5).div_euclid(STEP);
    ((5.0..152.0).contains(&x) && (0..games::LIST.len() as i32).contains(&k)).then_some(k as usize)
}

/// Les huit meilleurs : ceux de la partie, celui que l'on vient de faire, et les gens du village pour finir.
fn table(feat: Feat, town: &Town, fresh: Option<&Score>) -> Vec<Best> {
    let mut all: Vec<Best> = town.bests.iter().filter(|b| b.feat == feat).cloned().collect();
    if let Some(s) = fresh.filter(|s| s.feat == feat)
        && !all.iter().any(|b| b.points == s.points && b.tag == s.tag)
    {
        all.push(Best { feat, points: s.points, tag: s.tag.clone(), name: town.name.clone(), mine: true });
    }
    for (k, (tag, name)) in LOCALS.into_iter().enumerate() {
        all.push(Best { feat, points: local_score(feat, k), tag: tag.into(), name: name.into(), mine: false });
    }
    all.sort_by_key(|b| std::cmp::Reverse(b.points));
    all.truncate(8);
    all
}

fn boot(c: &mut Canvas, t: f32) {
    c.clear(ink::BLACK);
    let lines = [
        "SACRI-7  VERSION 1.987",
        "",
        "MÉMOIRE ............ 64 K, je crois",
        "MANETTE ............ COLLANTE",
        "MONNAYEUR .......... 41 BOUTONS",
        "FROMAGE ............ PRÉSENT",
        "",
        "TOUT VA BIEN.",
    ];
    for (k, l) in lines.iter().enumerate().take((t * 6.0) as usize) {
        c.text(24, 40 + k as i32 * 14, l, if k == 7 { ink::LIME } else { ink::MINT });
    }
}

/// Le nom de la borne, qui tombe lettre à lettre puis brille.
fn logo(c: &mut Canvas, y: i32, t: f32) {
    let text = "SACRIPANTS";
    let whole = font::large(text, true).w;
    let mut x = W / 2 - whole / 2;
    for (k, ch) in text.chars().enumerate() {
        let one = ch.to_string();
        let wide = font::large(&one, true).w;
        let f = (t * 1.8 - k as f32 * 0.12).clamp(0.0, 1.0);
        let bounce = (1.0 - f).powi(2) * -90.0 + (t * 3.0 + k as f32 * 0.6).sin() * 1.5 * (f >= 1.0) as i32 as f32;
        let lit = ((t * 9.0 - 14.0) as i32).rem_euclid(26) == k as i32;
        let fill: &[u8] = if lit { &[ink::WHITE] } else { &[ink::LEMON, ink::GOLD, ink::ORANGE, ink::RED, ink::PINK] };
        c.title(x + wide / 2, y + bounce as i32, &one, true, fill, ink::DEEP);
        x += wide + 4;
    }
    if t > 1.0 {
        c.title(W / 2, y + 42, "SALLE DE JEUX", false, &[ink::ICE, ink::SKY, ink::BLUE], ink::DEEP);
    }
    let swing = Pose { edge: Some(ink::DEEP), scale: 2.0, ..Pose::default() };
    if t > 1.6 {
        c.put(art::MOUSE[(t * 6.0) as usize % 2], 40.0, y as f32 + 66.0, swing);
        c.put(art::GOOSE[(t % 2.0 < 0.4) as usize], 276.0, y as f32 + 72.0, Pose { flip: true, scale: 1.0, ..swing });
    }
}

impl Screen for Cab {
    fn autopilot(&mut self, on: bool) {
        self.auto = on;
    }
    fn step(&mut self, pad: &Pad, dt: f32, town: &Town, out: &mut Out) {
        Cab::step(self, pad, dt, town, out);
    }
    fn draw(&mut self, c: &mut Canvas, town: &Town) {
        Cab::draw(self, c, town);
    }
    fn song(&self) -> Option<Song> {
        Cab::song(self)
    }
    fn size(&self) -> (i32, i32) {
        (W, H)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(cab: &mut Cab, pad: &Pad, n: usize, out: &mut Out) {
        let town = Town { name: "Élodie".into(), ..Town::default() };
        cab.step(pad, DT * 1.01, &town, out);
        for _ in 0..n {
            cab.step(&Pad::default(), DT * 1.01, &town, out);
        }
    }
    fn hit(k: u16) -> Pad {
        Pad { hit: k, held: k, ..Pad::default() }
    }

    #[test]
    fn from_the_coin_to_the_table() {
        let (mut cab, mut out, mut c) = (Cab::new(3), Out::default(), Canvas::new(W, H));
        run(&mut cab, &Pad::default(), 140, &mut out);
        assert!(matches!(cab.scene, Scene::Attract(_)));
        run(&mut cab, &hit(key::A), 5, &mut out);
        assert!(matches!(cab.scene, Scene::Menu));
        run(&mut cab, &hit(key::DOWN), 5, &mut out);
        run(&mut cab, &hit(key::START), 5, &mut out);
        assert!(matches!(cab.scene, Scene::Play { paused: false }) && cab.feat() == Feat::Hens);
        assert_eq!(cab.song(), Some(Song::Hens));
        if let Some(g) = &mut cab.game {
            (g.run_mut().points, g.run_mut().over) = (54_321, true);
        }
        run(&mut cab, &Pad::default(), 260, &mut out);
        assert!(matches!(cab.scene, Scene::Sign { tag: [b'E', b'L', b'O'], at: 0 }));
        for ch in "zou".chars() {
            run(&mut cab, &Pad { typed: vec![ch.into()], hit: key::UP, ..Pad::default() }, 2, &mut out);
        }
        run(&mut cab, &hit(key::START), 2, &mut out);
        assert_eq!(out.scores, vec![Score { feat: Feat::Hens, points: 54_321, tag: "ZOU".into() }]);
        assert!(matches!(cab.scene, Scene::Table(_)));
        let town = Town::default();
        cab.draw(&mut c, &town);
        assert!(table(Feat::Hens, &town, cab.fresh.as_ref())[0].mine);
        run(&mut cab, &Pad::default(), 700, &mut out);
        assert!(matches!(cab.scene, Scene::Menu));
    }

    #[test]
    fn a_quick_tap_between_two_steps_is_not_lost() {
        let (mut cab, mut out, town) = (Cab::new(3), Out::default(), Town::default());
        cab.scene = Scene::Menu;
        // Trois images très courtes, la touche dans la première.
        cab.step(&hit(key::DOWN), 0.004, &town, &mut out);
        assert_eq!(cab.pick, 0);
        cab.step(&Pad::default(), 0.004, &town, &mut out);
        cab.step(&Pad::default(), 0.01, &town, &mut out);
        assert_eq!(cab.pick, 1);
    }

    #[test]
    fn the_table_mixes_everyone() {
        let town = Town {
            bests: vec![Best { feat: Feat::Mill, points: 99_000, tag: "ZAZ".into(), name: "Zaza".into(), mine: false }],
            ..Town::default()
        };
        let t = table(Feat::Mill, &town, None);
        assert_eq!((t.len(), t[0].tag.as_str()), (7, "ZAZ"));
        assert!(t.windows(2).all(|w| w[0].points >= w[1].points));
    }
}
