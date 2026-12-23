//! Photographie les écrans sans lancer le jeu : `cargo run -p arcade --example planche -- <dossier> [quoi]`.

use arcade::canvas::{Art, Canvas, Pose, ink, size};
use arcade::minitel::Minitel;
use arcade::{Best, Dice, Feat, Out, Pad, Screen, Town, art, cab, games, key};
use std::io::Write;
use std::path::Path;

/// Un PNG sans compression : assez pour regarder.
fn save(path: &Path, c: &Canvas, zoom: usize) -> std::io::Result<()> {
    let mut px = vec![];
    c.rgba(&mut px);
    let (w, h) = (c.w as usize, c.h as usize);
    let mut raw = vec![];
    for y in 0..h * zoom {
        raw.push(0);
        for x in 0..w * zoom {
            let at = (y / zoom * w + x / zoom) * 4;
            raw.extend(&px[at..at + 3]);
        }
    }
    let mut z = vec![0x78, 1];
    let mut parts = raw.chunks(65_535).peekable();
    while let Some(part) = parts.next() {
        z.push(parts.peek().is_none() as u8);
        z.extend((part.len() as u16).to_le_bytes());
        z.extend((!(part.len() as u16)).to_le_bytes());
        z.extend(part);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), v| ((a + *v as u32) % 65_521, (b + a + *v as u32) % 65_521));
    z.extend((b << 16 | a).to_be_bytes());
    let mut f = std::fs::File::create(path)?;
    f.write_all(b"\x89PNG\r\n\x1a\n")?;
    let mut head = vec![];
    head.extend(((w * zoom) as u32).to_be_bytes());
    head.extend(((h * zoom) as u32).to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    for (name, data) in [(b"IHDR", &head), (b"IDAT", &z), (b"IEND", &vec![])] {
        f.write_all(&(data.len() as u32).to_be_bytes())?;
        let body = [&name[..], &data[..]].concat();
        f.write_all(&body)?;
        f.write_all(&crc(&body).to_be_bytes())?;
    }
    Ok(())
}

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |c, b| (0..8).fold(c ^ *b as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }))
}

fn sprites() -> Canvas {
    let mut c = Canvas::new(300, 150);
    c.clear(ink::GREEN);
    let all: Vec<Art> = [
        &art::MOUSE[..],
        &[art::MOUSE_DOWN, art::MOUSE_UP, art::CLOGS, art::MAMIE, art::GASTON, art::FIRMIN],
        &art::EWE,
        &art::LAMB,
        &art::HEN,
        &art::HEN_SIDE,
        &[art::CHICK],
        &art::KID,
        &[art::KID_BACK],
        &art::GOOSE,
        &[art::SAUCER],
        &art::WOLF,
        &art::HEDGEHOG,
        &[art::HEART, art::CLOVER, art::TART, art::CHERRY, art::CHEESE, art::APPLE, art::FISH, art::BELL],
    ]
    .concat();
    let (mut x, mut y) = (6.0, 24.0);
    for a in all {
        let w = size(a).0 as f32;
        if x + w > 294.0 {
            (x, y) = (6.0, y + 26.0);
        }
        c.stamp(a, x, y - size(a).1 as f32, Pose { edge: Some(ink::DEEP), ..Pose::default() });
        x += w + 7.0;
    }
    c
}

/// Fait jouer quelqu'un de pas très doué, et photographie de temps en temps.
fn game(dir: &Path, feat: arcade::Feat, level: u8, at: &[usize]) -> std::io::Result<()> {
    let (mut g, mut dice, mut pad, mut out) = (games::start(feat, 7), Dice::new(5), Pad::default(), Out::default());
    let mut c = Canvas::new(games::W, games::H);
    if level > 1 {
        g.skip(level);
    }
    for k in 0..=at.last().copied().unwrap_or(0) {
        let before = pad.held;
        if dice.chance(0.08) {
            pad.held = [key::UP, key::UP, key::LEFT, key::RIGHT, key::DOWN][dice.index(5)] | if dice.chance(0.6) { key::A } else { 0 };
        }
        pad.hit = pad.held & !before;
        g.step(&pad, &mut out);
        if at.contains(&k) {
            g.draw(&mut c);
            save(&dir.join(format!("{feat:?}-{level}-{k:05}.png")), &c, 3)?;
        }
        if g.run().over {
            g = games::start(feat, k as u32);
        }
    }
    Ok(())
}

fn town() -> Town {
    let best = |feat, points, tag: &str, name: &str, mine| Best { feat, points, tag: tag.into(), name: name.into(), mine };
    Town {
        name: "Baptiste".into(),
        tag: "BAT".into(),
        bests: vec![best(Feat::Maze, 13_370, "BAT", "Baptiste", true), best(Feat::Maze, 8_200, "ZOE", "Zoé", false)],
        mine: vec![(Feat::Maze, 13_370), (Feat::Cube, 1_234)],
        friends: vec!["Zoé".into(), "Marius".into()],
        ..Town::default()
    }
}

/// La borne, de l'allumage aux initiales.
fn cabinet(dir: &Path) -> std::io::Result<()> {
    let (mut cab, town, mut out, mut c) = (cab::Cab::new(4), town(), Out::default(), Canvas::new(games::W, games::H));
    let hit = |k: u16| Pad { hit: k, held: k, ..Pad::default() };
    let mut go = |name: &str, first: Pad, secs: f32| {
        cab.step(&first, 1.0 / 60.0, &town, &mut out);
        for _ in 0..(secs * 60.0) as usize {
            cab.step(&Pad::default(), 1.0 / 60.0, &town, &mut out);
        }
        cab.draw(&mut c, &town);
        save(&dir.join(format!("cab-{name}.png")), &c, 3)
    };
    go("0-boot", Pad::default(), 1.5)?;
    go("1-titre", Pad::default(), 5.0)?;
    go("2-demo", Pad::default(), 8.0)?;
    go("3-tableau", Pad::default(), 11.0)?;
    go("4-menu", hit(key::A), 2.0)?;
    go("5-menu", hit(key::DOWN), 2.0)?;
    for k in 6..11 {
        go(&format!("{k}-menu"), hit(key::DOWN), 1.0)?;
    }
    go("11-jeu", hit(key::A), 4.0)?;
    go("12-pause", hit(key::START), 0.5)?;
    go("13-suite", hit(key::START), 60.0)?;
    go("14-fin", Pad::default(), 60.0)?;
    Ok(())
}

/// Le Minitel, service après service, puis la toile.
fn terminal(dir: &Path, web: bool) -> std::io::Result<()> {
    let mut town = town();
    town.done = [12, 52, 7, 42];
    town.hour = 15.4;
    town.visits = 7;
    town.guests = vec!["Très beau site, on dirait la mairie mais en bien.".into()];
    town.mail = vec![
        ("Zoé".into(), "Rendez-vous au moulin avec une poule.".into()),
        ("Marius".into(), "Laquelle ?".into()),
        ("Zoé".into(), "Celle qui court le moins vite.".into()),
    ];
    town.pranks = vec![
        ("Statue à la mode".into(), "Les fondateurs du village ont la tête froide.".into(), 150),
        ("Moustache d'artiste".into(), "La statue de la place mérite une touche personnelle.".into(), 100),
    ];
    town.winks = vec![("Nains de jardin".into(), "Près du moulin, sous une feuille.".into())];
    let mut m = Minitel::default();
    let mut out = Out::default();
    let mut c = Canvas::new(320, 300);
    let mut go = |m: &mut Minitel, c: &mut Canvas, name: &str, text: &str, hit: u16, secs: f32| {
        for ch in text.chars() {
            m.step(&Pad { typed: vec![ch.into()], ..Pad::default() }, 0.02, &town, &mut out);
        }
        m.step(&Pad { hit, ..Pad::default() }, 0.02, &town, &mut out);
        for _ in 0..(secs * 50.0) as usize {
            m.step(&Pad::default(), 0.02, &town, &mut out);
        }
        let (w, h) = m.size();
        if (c.w, c.h) != (w, h) {
            *c = Canvas::new(w, h);
        }
        m.draw(c, &town);
        save(&dir.join(format!("{name}.png")), c, 2)
    };
    if !web {
        go(&mut m, &mut c, "m-00-accueil", "", 0, 9.0)?;
        go(&mut m, &mut c, "m-01-appel", "3615 ILE", key::START, 1.0)?;
        go(&mut m, &mut c, "m-02-sommaire", "", 0, 3.4)?;
        go(&mut m, &mut c, "m-03-sommaire", "", 0, 9.0)?;
        for k in 1..=9 {
            go(&mut m, &mut c, &format!("m-{k}a"), &k.to_string(), key::START, 9.0)?;
            go(&mut m, &mut c, &format!("m-{k}b"), "", key::NEXT, 9.0)?;
            go(&mut m, &mut c, &format!("m-{k}c"), "1", key::START, 9.0)?;
            go(&mut m, &mut c, &format!("m-{k}d"), "E", key::START, 9.0)?;
            m = Minitel::default();
            go(&mut m, &mut c, "m-00-accueil", "3615 ILE", key::START, 12.0)?;
        }
        return Ok(());
    }
    go(&mut m, &mut c, "w-00-modem", "3617 TOILE", key::START, 5.0)?;
    go(&mut m, &mut c, "w-01-arrive", "", 0, 5.0)?;
    let mut w = arcade::web::Web::new(&town);
    let mut c = Canvas::new(480, 360);
    let mut out = Out::default();
    w.step(&Pad { click: true, ..Pad::default() }, 0.02, &town, &mut out);
    for page in arcade::web::names() {
        w.visit(page, &town, &mut out);
        for (k, secs) in [1.4, 24.0].into_iter().enumerate() {
            for _ in 0..(secs * 50.0) as usize {
                w.step(&Pad::default(), 0.02, &town, &mut out);
            }
            w.draw(&mut c, &town);
            save(&dir.join(format!("w-{page}-{k}.png")), &c, 2)?;
        }
        for k in 2..5 {
            w.step(&Pad { hit: key::NEXT, ..Pad::default() }, 0.02, &town, &mut out);
            w.draw(&mut c, &town);
            save(&dir.join(format!("w-{page}-{k}.png")), &c, 2)?;
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| ".".into());
    let what = args.next().unwrap_or_default();
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir)?;
    if what.is_empty() || what == "sprites" {
        save(&dir.join("sprites.png"), &sprites(), 5)?;
    }
    if what.is_empty() || what == "cab" {
        cabinet(dir)?;
    }
    if what.is_empty() || what == "minitel" {
        terminal(dir, false)?;
    }
    if what.is_empty() || what == "web" {
        terminal(dir, true)?;
    }
    for feat in games::LIST {
        if what.is_empty() || format!("{feat:?}").eq_ignore_ascii_case(&what) {
            for level in 1..=6 {
                game(dir, feat, level, &[60, 420, 1100])?;
            }
        }
    }
    Ok(())
}
