//! Énigmes de mémoire : les images défilent, puis disparaissent avant la question.

use crate::{
    Level, Riddle, Show, make,
    rng::Rng,
    sketch::{Ink, Shape, Sketch},
};

pub fn simon(level: Level, rng: &mut Rng) -> Riddle {
    let pads = vec![Ink::Red, Ink::Blue, Ink::Yellow, Ink::Green];
    let len = [4, 5, 7][level as usize - 1];
    let seq: Vec<u8> = (0..len).map(|_| rng.below(4) as u8).collect();
    let board = |lit: Option<u8>| {
        let mut s = Sketch::new(260.0, 260.0);
        for i in 0..4u8 {
            let (x, y) = (8.0 + f32::from(i % 2) * 124.0, 8.0 + f32::from(i / 2) * 124.0);
            let on = lit == Some(i);
            s.rect(x, y, 120.0, 120.0, 26.0, if on { pads[i as usize] } else { Ink::Light });
            if on {
                s.dot(x + 60.0, y + 60.0, 22.0, Ink::White);
            }
        }
        s
    };
    let mut frames = vec![board(None)];
    for i in &seq {
        frames.extend([board(Some(*i)), board(None)]);
    }
    let show = Show::Flash { frames, frame_ms: [360, 320, 280][level as usize - 1] };
    make::pads("Reproduis la suite de couleurs.", show, pads.clone(), seq, "Il fallait suivre le rythme !")
}

fn token(s: &mut Sketch, x: f32, y: f32, (shape, ink): (Shape, Ink)) {
    s.rect(x - 42.0, y - 42.0, 84.0, 84.0, 16.0, Ink::White).shape(shape, x, y, 28.0, 0.0, ink);
}

fn with_article(shape: Shape) -> String {
    match shape {
        Shape::Star => "l'étoile".to_string(),
        Shape::Hexagon => "l'hexagone".to_string(),
        Shape::Cross => "la croix".to_string(),
        s => format!("le {}", s.name()),
    }
}

pub fn recall(level: Level, rng: &mut Rng) -> Riddle {
    let (cols, rows) = [(3, 1), (3, 2), (4, 2)][level as usize - 1];
    // Formes toutes différentes : la question ne vise qu'une seule case.
    let items: Vec<(Shape, Ink)> =
        rng.sample(&Shape::ALL, cols * rows).into_iter().map(|s| (s, *rng.pick(&Ink::VIVID))).collect();
    let mut s = Sketch::new(cols as f32 * 94.0 + 6.0, rows as f32 * 94.0 + 6.0);
    for (i, it) in items.iter().enumerate() {
        token(&mut s, 50.0 + (i % cols) as f32 * 94.0, 50.0 + (i / cols) as f32 * 94.0, *it);
    }
    let (shape, ink) = *rng.pick(&items);
    let others: Vec<String> =
        Ink::VIVID.iter().filter(|i| **i != ink).map(|i| i.name().to_string()).collect();
    let bad = rng.sample(&others, 3);
    let show = Show::Flash { frames: vec![s], frame_ms: [1600, 2400, 3000][level as usize - 1] };
    let ask = format!("De quelle couleur était {} ?", with_article(shape));
    make::choice(rng, ask, show, ink.name(), bad, format!("C'était en {}.", ink.name()))
}

pub fn vanished(level: Level, rng: &mut Rng) -> Riddle {
    let n = [4, 5, 7][level as usize - 1];
    let items: Vec<(Shape, Ink)> =
        rng.sample(&Shape::ALL, n).into_iter().map(|s| (s, *rng.pick(&Ink::VIVID))).collect();
    let draw = |list: &[(Shape, Ink)]| {
        let mut s = Sketch::new(382.0, 194.0);
        for (i, it) in list.iter().enumerate() {
            token(&mut s, 50.0 + (i % 4) as f32 * 94.0, 50.0 + (i / 4) as f32 * 94.0, *it);
        }
        s
    };
    let gone = items[rng.below(n)];
    let mut rest: Vec<_> = items.iter().filter(|i| **i != gone).copied().collect();
    rng.shuffle(&mut rest);
    let (first, second) = (draw(&items), draw(&rest));
    let frames = vec![first.clone(), first.clone(), first, draw(&[]), second.clone(), second.clone(), second];
    let names: Vec<String> = rest.iter().map(|i| i.0.name().to_string()).collect();
    let bad = rng.sample(&names, 3);
    let ask = "Une forme a disparu entre les deux images. Laquelle ?";
    let why = format!("Il manquait {}.", with_article(gone.0));
    make::choice(rng, ask, Show::Flash { frames, frame_ms: 650 }, gone.0.name(), bad, why)
}
