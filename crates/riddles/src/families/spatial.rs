//! Énigmes visuelles : espace, chemins, formes.

use std::collections::{BTreeSet, VecDeque};

use crate::{
    Level, Riddle, Show, letter, make,
    rng::Rng,
    sketch::{Ink, Pt, Shape, Sketch},
};

fn letters(n: usize) -> Vec<String> {
    (0..n).map(|i| letter(i).to_string()).collect()
}

/// Pastille portant une lettre.
fn tag(s: &mut Sketch, x: f32, y: f32, i: usize) {
    s.circle(x, y, 17.0, Ink::Yellow).text(x, y, 22.0, Ink::Dark, letter(i).to_string());
}

pub fn cubes(level: Level, rng: &mut Rng) -> Riddle {
    let (cols, rows, top) = [(3, 2, 3), (3, 3, 3), (4, 3, 4)][level as usize - 1];
    // Hauteurs décroissantes vers l'observateur : le dessus de chaque colonne reste visible.
    let mut h = vec![vec![0i64; cols]; rows];
    for r in 0..rows {
        for c in 0..cols {
            let cap = if r == 0 && c == 0 { top } else { top.min(if r > 0 { h[r - 1][c] } else { top }) };
            let cap = if c > 0 { cap.min(h[r][c - 1]) } else { cap };
            let floor = if r == 0 && c == 0 { 2 } else { (cap - 2).max(0) };
            h[r][c] = rng.int(floor, cap);
        }
    }
    let total: i64 = h.iter().flatten().sum();
    let hidden: i64 = {
        // Un cube est caché quand il a un voisin devant, à droite et au-dessus.
        let at = |r: usize, c: usize| h.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0);
        (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .map(|(r, c)| at(r, c).min(at(r + 1, c)).min(at(r, c + 1)).min(at(r, c) - 1).max(0))
            .sum()
    };
    let u = 34.0;
    let (dx, dy) = (u * 0.866, u * 0.5);
    let mut s =
        Sketch::new((cols + rows) as f32 * dx + 20.0, (cols + rows) as f32 * dy + top as f32 * u + 20.0);
    let ox = 10.0 + rows as f32 * dx;
    let oy = 10.0 + top as f32 * u;
    let p = |x: f32, y: f32, z: f32| -> Pt { (ox + (x - y) * dx, oy + (x + y) * dy - z * u) };
    let (light, mid, dark) = *rng.pick(&[
        (Ink::Yellow, Ink::Orange, Ink::Red),
        (Ink::White, Ink::Teal, Ink::Blue),
        (Ink::White, Ink::Pink, Ink::Purple),
    ]);
    for r in 0..rows {
        for c in 0..cols {
            let (x, y) = (c as f32, r as f32);
            for z in 0..h[r][c] {
                let z = z as f32;
                let (x1, y1, z1) = (x + 1.0, y + 1.0, z + 1.0);
                s.poly(vec![p(x, y1, z), p(x1, y1, z), p(x1, y1, z1), p(x, y1, z1)], mid);
                s.poly(vec![p(x1, y, z), p(x1, y1, z), p(x1, y1, z1), p(x1, y, z1)], dark);
                s.poly(vec![p(x, y, z1), p(x1, y, z1), p(x1, y1, z1), p(x, y1, z1)], light);
            }
        }
    }
    let ask = "Combien de cubes en tout, cachés compris ? Aucun ne flotte.";
    make::number(ask, Show::Sketch(s), total, format!("{} visibles et {hidden} cachés.", total - hidden))
}

const STEPS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)]; // haut, droite, bas, gauche

pub fn maze(level: Level, rng: &mut Rng) -> Riddle {
    let (w, h) = [(9, 6), (13, 8), (17, 10)][level as usize - 1];
    let id = |x: i32, y: i32| (y * w + x) as usize;
    let inside = |x: i32, y: i32| (0..w).contains(&x) && (0..h).contains(&y);
    let n = (w * h) as usize;
    let mut open = vec![[false; 4]; n];
    let start = id(w / 2, 0);
    // Labyrinthe parfait par exploration en profondeur : un seul chemin entre deux cases.
    let mut parent = vec![usize::MAX; n];
    parent[start] = start;
    let mut stack = vec![(w / 2, 0)];
    while let Some(&(x, y)) = stack.last() {
        let free: Vec<usize> = (0..4)
            .filter(|d| {
                let (nx, ny) = (x + STEPS[*d].0, y + STEPS[*d].1);
                inside(nx, ny) && parent[id(nx, ny)] == usize::MAX
            })
            .collect();
        if free.is_empty() {
            stack.pop();
            continue;
        }
        let d = *rng.pick(&free);
        let (nx, ny) = (x + STEPS[d].0, y + STEPS[d].1);
        open[id(x, y)][d] = true;
        open[id(nx, ny)][(d + 2) % 4] = true;
        parent[id(nx, ny)] = id(x, y);
        stack.push((nx, ny));
    }
    // Quatre sorties en bas, une seule reliée à l'entrée.
    let exits: Vec<i32> = (0..4).map(|i| (2 * i + 1) * w / 8).collect();
    let good = rng.below(4);
    let path = |mut i: usize| {
        let mut p = vec![i];
        while parent[i] != i {
            i = parent[i];
            p.push(i);
        }
        p
    };
    let good_path: BTreeSet<usize> = path(id(exits[good], h - 1)).into_iter().collect();
    for (k, x) in exits.iter().enumerate() {
        let cell = id(*x, h - 1);
        if k == good {
            continue;
        }
        let own: Vec<usize> = path(cell).into_iter().take_while(|i| !good_path.contains(i)).collect();
        if own.is_empty() {
            // La bonne route passe par cette case : on ferme sa sortie en la condamnant plus bas.
            continue;
        }
        // On coupe plutôt près de l'entrée, pour que la fausse piste reste crédible.
        let from = (own.len() * 2 / 3).min(own.len() - 1);
        let cut = own[from + rng.below(own.len() - from)];
        let up = parent[cut];
        let d =
            (0..4).find(|d| cut as i32 + STEPS[*d].0 + STEPS[*d].1 * w == up as i32).expect("cases voisines");
        open[cut][d] = false;
        open[up][(d + 2) % 4] = false;
    }
    // Vérification indépendante : inondation depuis l'entrée.
    let mut seen = vec![false; n];
    seen[start] = true;
    let mut queue = VecDeque::from([start]);
    while let Some(i) = queue.pop_front() {
        for d in (0..4).filter(|d| open[i][*d]) {
            let j = (i as i32 + STEPS[d].0 + STEPS[d].1 * w) as usize;
            if !std::mem::replace(&mut seen[j], true) {
                queue.push_back(j);
            }
        }
    }
    let reached: Vec<usize> = (0..4).filter(|k| seen[id(exits[*k], h - 1)]).collect();
    if reached != [good] {
        return maze(level, rng);
    }
    let u = [36.0, 28.0, 23.0][level as usize - 1];
    let (ox, oy) = (8.0, 34.0);
    let mut s = Sketch::new(w as f32 * u + 16.0, h as f32 * u + 74.0);
    s.flat(ox, oy, w as f32 * u, h as f32 * u, 4.0, Ink::White);
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (ox + x as f32 * u, oy + y as f32 * u);
            let o = open[id(x, y)];
            let entry = id(x, y) == start;
            let exit = y == h - 1 && exits.contains(&x);
            if !o[0] && y == 0 && !entry {
                s.line(vec![(px, py), (px + u, py)], 4.0, Ink::Dark);
            }
            if !o[3] && x == 0 {
                s.line(vec![(px, py), (px, py + u)], 4.0, Ink::Dark);
            }
            if !o[1] {
                s.line(vec![(px + u, py), (px + u, py + u)], 4.0, Ink::Dark);
            }
            if !o[2] && !exit {
                s.line(vec![(px, py + u), (px + u, py + u)], 4.0, Ink::Dark);
            }
        }
    }
    let sx = ox + (w / 2) as f32 * u + u / 2.0;
    s.arrow((sx, 4.0), (sx, oy + 8.0), 6.0, Ink::Red);
    for (k, x) in exits.iter().enumerate() {
        tag(&mut s, ox + *x as f32 * u + u / 2.0, oy + h as f32 * u + 20.0, k);
    }
    let why = format!("Seule la sortie {} est reliée à l'entrée.", letter(good));
    make::ordered("Quelle sortie est reliée à l'entrée ?", Show::Sketch(s), letters(4), good, why)
}

pub fn wires(level: Level, rng: &mut Rng) -> Riddle {
    let n = 4;
    let stages = [3, 5, 7][level as usize - 1];
    let (w, h) = (460.0, 250.0);
    let mut lanes: Vec<Vec<usize>> = vec![(0..n).collect()];
    for _ in 0..stages {
        let mut next = lanes.last().expect("au moins un étage").clone();
        while next == *lanes.last().expect("au moins un étage") {
            rng.shuffle(&mut next);
        }
        lanes.push(next);
    }
    // lanes[k][fil] = rangée du fil à l'étage k.
    let inks = if level == 3 { vec![Ink::Blue; n] } else { rng.sample(&Ink::VIVID, n) };
    let lane_y = |l: usize| 34.0 + l as f32 * (h - 68.0) / (n - 1) as f32;
    let mut s = Sketch::new(w, h);
    let (x0, x1) = (50.0, w - 56.0);
    let mut order: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut order);
    for wire in order {
        let mut pts = Vec::new();
        for k in 0..stages {
            let (a, b) = (lane_y(lanes[k][wire]), lane_y(lanes[k + 1][wire]));
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let ease = t * t * (3.0 - 2.0 * t);
                pts.push((x0 + (x1 - x0) * (k as f32 + t) / stages as f32, a + (b - a) * ease));
            }
        }
        s.line(pts.clone(), 13.0, Ink::Dark).line(pts, 7.0, inks[wire]);
    }
    let good = rng.below(n);
    for i in 0..n {
        tag(&mut s, 26.0, lane_y(i), i);
    }
    let end = lane_y(lanes[stages][good]);
    s.circle(w - 32.0, end, 20.0, Ink::Yellow).text(w - 32.0, end, 26.0, Ink::Dark, "!");
    for i in (0..n).filter(|i| *i != good) {
        s.circle(w - 32.0, lane_y(lanes[stages][i]), 12.0, Ink::Grey);
    }
    let why = format!("Le fil {} mène à la lampe.", letter(good));
    make::ordered("Quel fil allume la lampe jaune ?", Show::Sketch(s), letters(n), good, why)
}

pub fn laser(level: Level, rng: &mut Rng) -> Riddle {
    let n: i32 = [4, 5, 6][level as usize - 1];
    let want = [2, 3, 5][level as usize - 1];
    loop {
        // 0 : vide, 1 : miroir « / », 2 : miroir « \ »
        let mut grid = vec![0u8; (n * n) as usize];
        for cell in &mut grid {
            if rng.chance(0.42) {
                *cell = 1 + rng.below(2) as u8;
            }
        }
        let row = rng.int(0, i64::from(n) - 1) as i32;
        let (mut x, mut y, mut d, mut hits, mut steps) = (0, row, 1usize, 0, 0);
        while (0..n).contains(&x) && (0..n).contains(&y) && steps < 200 {
            // Directions : 0 haut, 1 droite, 2 bas, 3 gauche.
            match grid[(y * n + x) as usize] {
                1 => (d, hits) = ([1, 0, 3, 2][d], hits + 1),
                2 => (d, hits) = ([3, 2, 1, 0][d], hits + 1),
                _ => {}
            }
            (x, y, steps) = (x + STEPS[d].0, y + STEPS[d].1, steps + 1);
        }
        if hits < want || hits > want + 3 || (x, y) == (-1, row) {
            continue;
        }
        let good = (x, y);
        let mut border: Vec<(i32, i32)> = (0..n)
            .flat_map(|i| [(i, -1), (i, n), (n, i), (-1, i)])
            .filter(|b| *b != good && *b != (-1, row))
            .collect();
        rng.shuffle(&mut border);
        let mut exits = vec![good];
        for b in border {
            // Des sorties espacées, sinon les pastilles se touchent.
            if exits.len() < 4 && exits.iter().all(|e| (e.0 - b.0).abs() + (e.1 - b.1).abs() > 1) {
                exits.push(b);
            }
        }
        if exits.len() < 4 {
            continue;
        }
        rng.shuffle(&mut exits);
        let at = exits.iter().position(|e| *e == good).expect("la sortie est listée");
        let u = [52.0, 44.0, 38.0][level as usize - 1];
        let size = (n + 2) as f32 * u;
        let mut s = Sketch::new(size, size);
        let mid = |c: i32| (c as f32 + 1.5) * u;
        s.rect(u, u, n as f32 * u, n as f32 * u, 8.0, Ink::White);
        for i in 1..n {
            let p = (i + 1) as f32 * u;
            s.line(vec![(p, u + 3.0), (p, size - u - 3.0)], 1.5, Ink::Light);
            s.line(vec![(u + 3.0, p), (size - u - 3.0, p)], 1.5, Ink::Light);
        }
        for cy in 0..n {
            for cx in 0..n {
                let k = u * 0.3;
                let slope = match grid[(cy * n + cx) as usize] {
                    1 => -k,
                    2 => k,
                    _ => continue,
                };
                s.line(vec![(mid(cx) - k, mid(cy) - slope), (mid(cx) + k, mid(cy) + slope)], 8.0, Ink::Blue);
            }
        }
        s.arrow((4.0, mid(row)), (u - 2.0, mid(row)), 7.0, Ink::Red);
        for (i, e) in exits.iter().enumerate() {
            tag(&mut s, mid(e.0), mid(e.1), i);
        }
        let why = format!("Le rayon touche {hits} miroirs et sort en {}.", letter(at));
        return make::ordered("Par où sort le rayon laser ?", Show::Sketch(s), letters(4), at, why);
    }
}

pub fn robot(level: Level, rng: &mut Rng) -> Riddle {
    let n: i32 = [5, 6, 7][level as usize - 1];
    let moves = [5, 7, 5][level as usize - 1];
    'again: loop {
        let start = (rng.int(0, i64::from(n) - 1) as i32, rng.int(0, i64::from(n) - 1) as i32);
        let (mut x, mut y) = start;
        let mut dir = rng.below(4);
        let first_dir = dir;
        let mut orders: Vec<String> = Vec::new();
        let mut arrows: Vec<usize> = Vec::new();
        for i in 0..moves {
            if level < 3 {
                let d = rng.below(4);
                (x, y) = (x + STEPS[d].0, y + STEPS[d].1);
                arrows.push(d);
            } else if i % 2 == 0 {
                let k = rng.int(1, 3) as i32;
                (x, y) = (x + STEPS[dir].0 * k, y + STEPS[dir].1 * k);
                orders.push(format!("avance de {k}"));
            } else {
                let right = rng.chance(0.5);
                dir = (dir + if right { 1 } else { 3 }) % 4;
                orders.push(if right { "tourne à droite" } else { "tourne à gauche" }.into());
            }
            if !(0..n).contains(&x) || !(0..n).contains(&y) {
                continue 'again;
            }
        }
        if (x, y) == start {
            continue;
        }
        let good = (x, y);
        let mut cells = vec![good];
        while cells.len() < 4 {
            // Les leurres entourent la bonne case : on ne peut pas répondre à vue de nez.
            let c = (x + rng.int(-2, 2) as i32, y + rng.int(-2, 2) as i32);
            if (0..n).contains(&c.0) && (0..n).contains(&c.1) && c != start && !cells.contains(&c) {
                cells.push(c);
            }
        }
        rng.shuffle(&mut cells);
        let at = cells.iter().position(|c| *c == good).expect("la case est listée");
        let u = 38.0;
        let strip = if level < 3 { 50.0 } else { 0.0 };
        let mut s = Sketch::new((n as f32 * u + 10.0).max(moves as f32 * 46.0), n as f32 * u + 10.0 + strip);
        let ox = (s.w - n as f32 * u) / 2.0;
        let mid = |c: (i32, i32)| (ox + (c.0 as f32 + 0.5) * u, 5.0 + (c.1 as f32 + 0.5) * u);
        for cy in 0..n {
            for cx in 0..n {
                let (px, py) = mid((cx, cy));
                let ink = [Ink::White, Ink::Light][((cx + cy) % 2) as usize];
                s.flat(px - u / 2.0, py - u / 2.0, u, u, 0.0, ink);
            }
        }
        let (px, py) = mid(start);
        if level < 3 {
            s.circle(px, py, 14.0, Ink::Red);
        } else {
            let (ax, ay) = (STEPS[first_dir].0 as f32 * 15.0, STEPS[first_dir].1 as f32 * 15.0);
            s.arrow((px - ax, py - ay), (px + ax, py + ay), 8.0, Ink::Red);
        }
        for (i, c) in cells.iter().enumerate() {
            let (px, py) = mid(*c);
            tag(&mut s, px, py, i);
        }
        for (i, d) in arrows.iter().enumerate() {
            let cx = s.w / 2.0 + (i as f32 - (arrows.len() - 1) as f32 / 2.0) * 42.0;
            let cy = s.h - 24.0;
            let (ax, ay) = (STEPS[*d].0 as f32 * 15.0, STEPS[*d].1 as f32 * 15.0);
            s.arrow((cx - ax, cy - ay), (cx + ax, cy + ay), 7.0, Ink::Dark);
        }
        let ask = if level < 3 {
            "Le robot rouge suit les flèches. Où arrive-t-il ?".to_string()
        } else {
            format!("Le robot suit ses ordres : {}. Où arrive-t-il ?", orders.join(", "))
        };
        return make::ordered(
            ask,
            Show::Sketch(s),
            letters(4),
            at,
            format!("Il s'arrête en {}.", letter(at)),
        );
    }
}

pub fn gears(level: Level, rng: &mut Rng) -> Riddle {
    let n = rng.int([3, 4, 5][level as usize - 1], [5, 6, 7][level as usize - 1]) as usize;
    let clockwise = rng.chance(0.5);
    let mut s = Sketch::new(500.0, 200.0);
    let mut dir = clockwise;
    // Rayon et type de liaison de chaque roue avec la précédente.
    let mut wheels: Vec<(f32, f32, f32)> = Vec::new();
    let mut links: Vec<usize> = Vec::new();
    let mut x = 0.0;
    for i in 0..n {
        let r = rng.float(26.0, 36.0);
        let link = if i == 0 || level == 1 { 0 } else { rng.below(3) }; // 0 dents, 1 courroie droite, 2 croisée
        if i > 0 {
            let prev = wheels[i - 1].2;
            x += prev + r + if link == 0 { 6.0 } else { 34.0 };
            if link != 1 {
                dir = !dir;
            }
            links.push(link);
        }
        wheels.push((x, 100.0 + rng.float(-8.0, 8.0), r));
    }
    let k = (450.0 / (x + 70.0)).min(1.25);
    let ox = (500.0 - x * k) / 2.0;
    for w in &mut wheels {
        *w = (ox + w.0 * k, w.1, w.2 * k);
    }
    for (i, link) in links.iter().enumerate() {
        let (a, b) = (wheels[i], wheels[i + 1]);
        let (ra, rb) = (a.2 * 0.8, b.2 * 0.8);
        let (l1, l2) = match link {
            1 => (vec![(a.0, a.1 - ra), (b.0, b.1 - rb)], vec![(a.0, a.1 + ra), (b.0, b.1 + rb)]),
            2 => (vec![(a.0, a.1 - ra), (b.0, b.1 + rb)], vec![(a.0, a.1 + ra), (b.0, b.1 - rb)]),
            _ => continue,
        };
        s.line(l1, 6.0, Ink::Red).line(l2, 6.0, Ink::Red);
    }
    for (i, (x, y, r)) in wheels.iter().enumerate() {
        let fill = if i == 0 {
            Ink::Green
        } else if i == n - 1 {
            Ink::Yellow
        } else {
            Ink::Light
        };
        for t in 0..10 {
            let a = (t as f32 + (i % 2) as f32 * 0.5) / 10.0 * std::f32::consts::TAU;
            s.line(vec![(*x, *y), (x + a.sin() * r * 1.12, y + a.cos() * r * 1.12)], 8.0 * k, Ink::Dark);
        }
        s.circle(*x, *y, r * 0.95, fill);
        if i == n - 1 {
            s.text(*x, *y, 30.0, Ink::Dark, "?");
        }
    }
    let (x, y, r) = wheels[0];
    let arc: Vec<Pt> = (0..=12)
        .map(|i| {
            let t = -0.32 + 0.64 * i as f32 / 12.0;
            let a = if clockwise { t } else { -t } * std::f32::consts::TAU;
            (x + a.sin() * r * 0.58, y - a.cos() * r * 0.58)
        })
        .collect();
    let (tip, before) = (arc[12], arc[10]);
    s.line(arc, 5.0, Ink::Dark);
    let (dx, dy) = (tip.0 - before.0, tip.1 - before.1);
    s.arrow(tip, (tip.0 + dx * 1.1, tip.1 + dy * 1.1), 5.0, Ink::Dark);
    let ask = if level == 1 {
        "La roue verte tourne comme la flèche. Dans quel sens tourne la roue jaune ?"
    } else {
        "La roue verte suit la flèche. Une courroie croisée inverse le sens. Et la roue jaune ?"
    };
    let options = vec!["Sens horaire".to_string(), "Sens antihoraire".to_string()];
    let why = "Deux roues dentées qui se touchent tournent en sens contraire.";
    make::ordered(ask, Show::Sketch(s), options, usize::from(!dir), why)
}

type Cells = BTreeSet<(i32, i32)>;

fn shift(cells: &Cells) -> Cells {
    let (mx, my) =
        (cells.iter().map(|c| c.0).min().unwrap_or(0), cells.iter().map(|c| c.1).min().unwrap_or(0));
    cells.iter().map(|c| (c.0 - mx, c.1 - my)).collect()
}

fn turned(cells: &Cells, quarter: usize) -> Cells {
    let mut out = cells.clone();
    for _ in 0..quarter {
        out = out.iter().map(|(x, y)| (-y, *x)).collect();
    }
    shift(&out)
}

fn mirrored(cells: &Cells) -> Cells {
    shift(&cells.iter().map(|(x, y)| (-x, *y)).collect())
}

fn draw_piece(cells: &Cells, ink: Ink, size: f32) -> Sketch {
    let (w, h) =
        (cells.iter().map(|c| c.0).max().unwrap_or(0) + 1, cells.iter().map(|c| c.1).max().unwrap_or(0) + 1);
    let u = (size - 16.0) / w.max(h).max(4) as f32;
    let mut s = Sketch::new(size, size);
    let (ox, oy) = ((size - w as f32 * u) / 2.0, (size - h as f32 * u) / 2.0);
    for (x, y) in cells {
        s.rect(ox + *x as f32 * u, oy + *y as f32 * u, u, u, 5.0, ink);
    }
    s
}

pub fn rotation(level: Level, rng: &mut Rng) -> Riddle {
    let size = [4, 5, 6][level as usize - 1];
    loop {
        let mut cells: Cells = BTreeSet::from([(0, 0)]);
        while cells.len() < size {
            let base: Vec<_> = cells.iter().copied().collect();
            let (x, y) = *rng.pick(&base);
            let (dx, dy) = *rng.pick(&STEPS);
            cells.insert((x + dx, y + dy));
        }
        let cells = shift(&cells);
        let turns: BTreeSet<Cells> = (0..4).map(|q| turned(&cells, q)).collect();
        let flips: Vec<Cells> = (0..4).map(|q| turned(&mirrored(&cells), q)).collect();
        // Il faut une pièce sans symétrie, sinon son reflet serait aussi une bonne réponse.
        if turns.len() < 4 || flips.iter().any(|f| turns.contains(f)) {
            continue;
        }
        let ink = *rng.pick(&Ink::VIVID);
        let good = turned(&cells, 1 + rng.below(3));
        let bad = rng.sample(&flips, 3).iter().map(|f| draw_piece(f, ink, 130.0)).collect();
        let ask = "Quelle pièce est la même, simplement tournée ? Les autres sont des reflets.";
        let show = Show::Sketch(draw_piece(&cells, ink, 190.0));
        let why = "Les trois autres sont vues dans un miroir.";
        return make::pick(rng, ask, show, draw_piece(&good, ink, 130.0), bad, why);
    }
}

pub fn folding(level: Level, rng: &mut Rng) -> Riddle {
    const N: i32 = 4;
    let half = N / 2;
    let double = level == 3;
    // On replie la moitié droite sur la gauche, puis au besoin le bas sur le haut.
    let holes: BTreeSet<(i32, i32)> = {
        let want = if level == 1 { 1 } else { 2 };
        let mut set = BTreeSet::new();
        while set.len() < want {
            set.insert((
                rng.below(half as usize) as i32,
                rng.below(if double { half } else { N } as usize) as i32,
            ));
        }
        set
    };
    let unfold = |fx: &dyn Fn(i32) -> i32, fy: &dyn Fn(i32) -> i32| -> Cells {
        let mut all = holes.clone();
        all.extend(holes.iter().map(|(x, y)| (fx(*x), *y)));
        if double {
            let half: Vec<_> = all.iter().map(|(x, y)| (*x, fy(*y))).collect();
            all.extend(half);
        }
        all
    };
    let good = unfold(&|x| N - 1 - x, &|y| N - 1 - y);
    let mut wrong: Vec<Cells> = vec![
        unfold(&|x| x + half, &|y| N - 1 - y),
        unfold(&|x| N - 1 - x, &|y| (y + half) % N),
        unfold(&|x| x + half, &|y| (y + half) % N),
        holes.clone(),
        good.iter().map(|(x, y)| (*x, (y + 1) % N)).collect(),
        good.iter().map(|(x, y)| ((x + 1) % N, *y)).collect(),
        good.iter().map(|(x, y)| (*y, *x)).collect(),
    ];
    wrong.retain(|w| *w != good);
    rng.shuffle(&mut wrong);
    let ink = *rng.pick(&[Ink::Yellow, Ink::Pink, Ink::Teal, Ink::Orange]);
    let paper = |cells: &Cells| {
        let mut s = Sketch::new(130.0, 130.0);
        s.rect(7.0, 7.0, 116.0, 116.0, 4.0, ink);
        for (x, y) in cells {
            s.circle(21.5 + *x as f32 * 29.0, 21.5 + *y as f32 * 29.0, 9.0, Ink::White);
        }
        s
    };
    let mut s = Sketch::new(if double { 470.0 } else { 330.0 }, 150.0);
    let folded_h = if double { 68.0 } else { 136.0 };
    s.rect(7.0, 7.0, 136.0, 136.0, 4.0, ink).line(vec![(75.0, 12.0), (75.0, 138.0)], 3.0, Ink::Dark);
    s.arrow((125.0, 60.0), (32.0, 60.0), 6.0, Ink::Dark);
    let mut x0 = 220.0;
    s.arrow((154.0, 75.0), (208.0, 75.0), 8.0, Ink::Red);
    if double {
        s.rect(x0, 7.0, 68.0, 136.0, 4.0, ink).line(
            vec![(x0 + 5.0, 75.0), (x0 + 63.0, 75.0)],
            3.0,
            Ink::Dark,
        );
        s.arrow((x0 + 34.0, 126.0), (x0 + 34.0, 34.0), 6.0, Ink::Dark);
        s.arrow((x0 + 80.0, 75.0), (x0 + 134.0, 75.0), 8.0, Ink::Red);
        x0 = 372.0;
    }
    s.rect(x0, 7.0, 68.0, folded_h, 4.0, ink);
    for (x, y) in &holes {
        s.circle(x0 + 17.0 + *x as f32 * 34.0, 24.0 + *y as f32 * 34.0, 10.0, Ink::White);
    }
    let bad = wrong.iter().map(&paper).collect();
    let why = "Chaque trou se retrouve en miroir de l'autre côté du pli.";
    make::pick(rng, "On plie, on perce, on déplie. Que voit-on ?", Show::Sketch(s), paper(&good), bad, why)
}

pub fn matrix(level: Level, rng: &mut Rng) -> Riddle {
    let shapes = rng.sample(&Shape::ALL, 3);
    let inks = rng.sample(&Ink::VIVID, 3);
    // Règle de chaque attribut : 0 par ligne, 1 par colonne, 2 et 3 en diagonale.
    let shape_rule = rng.below(4);
    let ink_rule = (shape_rule + 1 + rng.below(3)) % 4;
    let count_rule = if level > 1 { rng.below(4) } else { 4 };
    let size_rule = if level > 2 { rng.below(4) } else { 4 };
    let value = |rule: usize, r: usize, c: usize| match rule {
        0 => r,
        1 => c,
        2 => (r + c) % 3,
        3 => (r + 2 * c) % 3,
        _ => 0,
    };
    type Cell = [usize; 4];
    let cell = |r: usize, c: usize| -> Cell {
        [value(shape_rule, r, c), value(ink_rule, r, c), value(count_rule, r, c), value(size_rule, r, c)]
    };
    let draw = |s: &mut Sketch, x: f32, y: f32, u: f32, [sh, ink, count, size]: Cell| {
        let r = u * [0.17, 0.12, 0.21][size] * if level > 1 { 0.95 } else { 1.7 };
        let spots: &[Pt] =
            [&[(0.0, 0.0)][..], &[(-0.23, 0.0), (0.23, 0.0)], &[(0.0, -0.22), (-0.24, 0.2), (0.24, 0.2)]]
                [count];
        for (px, py) in spots {
            s.shape(shapes[sh], x + px * u, y + py * u, r, 0.0, inks[ink]);
        }
    };
    let u = 92.0;
    let mut s = Sketch::new(3.0 * u + 10.0, 3.0 * u + 10.0);
    for r in 0..3 {
        for c in 0..3 {
            let (x, y) = (5.0 + c as f32 * u, 5.0 + r as f32 * u);
            let last = r == 2 && c == 2;
            s.rect(x + 2.0, y + 2.0, u - 4.0, u - 4.0, 12.0, if last { Ink::Yellow } else { Ink::White });
            if last {
                s.text(x + u / 2.0, y + u / 2.0, 44.0, Ink::Dark, "?");
            } else {
                draw(&mut s, x + u / 2.0, y + u / 2.0, u, cell(r, c));
            }
        }
    }
    let good = cell(2, 2);
    let mut wrong: Vec<Cell> = Vec::new();
    let active: Vec<usize> = [shape_rule, ink_rule, count_rule, size_rule]
        .iter()
        .enumerate()
        .filter(|(_, r)| **r < 4)
        .map(|(i, _)| i)
        .collect();
    while wrong.len() < 3 {
        let mut w = good;
        for _ in 0..1 + rng.below(2) {
            let k = *rng.pick(&active);
            w[k] = (w[k] + 1 + rng.below(2)) % 3;
        }
        if w != good && !wrong.contains(&w) {
            wrong.push(w);
        }
    }
    let one = |c: Cell| {
        let mut s = Sketch::new(120.0, 120.0);
        draw(&mut s, 60.0, 60.0, 120.0, c);
        s
    };
    let why = format!("Il fallait : {}.", shapes[good[0]].described(inks[good[1]], false));
    let bad = wrong.into_iter().map(one).collect();
    make::pick(rng, "Quel dessin complète la grille ?", Show::Sketch(s), one(good), bad, why)
}

pub fn odd_one(level: Level, rng: &mut Rng) -> Riddle {
    let n = [4, 5, 6][level as usize - 1];
    let mut items: Vec<(Pt, Shape, Ink)> = Vec::new();
    let mut tries = 0;
    while items.len() < n {
        let p = (rng.float(-46.0, 46.0), rng.float(-46.0, 46.0));
        let far = |q: &Pt| (p.0 - q.0).hypot(p.1 - q.1) > 32.0;
        if p.0.hypot(p.1) < 48.0 && items.iter().all(|i| far(&i.0)) {
            items.push((p, *rng.pick(&Shape::ALL), *rng.pick(&Ink::VIVID)));
        }
        tries += 1;
        if tries > 400 {
            (items, tries) = (Vec::new(), 0);
        }
    }
    let mut other = items.clone();
    let k = rng.below(n);
    if level < 3 || rng.chance(0.5) {
        let inks: Vec<Ink> = Ink::VIVID.into_iter().filter(|i| *i != items[k].2).collect();
        other[k].2 = *rng.pick(&inks);
    } else {
        let shapes: Vec<Shape> = Shape::ALL.into_iter().filter(|s| *s != items[k].1).collect();
        other[k].1 = *rng.pick(&shapes);
    }
    let start = rng.unit();
    let draw = |items: &[(Pt, Shape, Ink)], turn: f32| {
        let mut s = Sketch::new(140.0, 140.0);
        s.circle(70.0, 70.0, 67.0, Ink::White);
        let (sn, cs) = (turn * std::f32::consts::TAU).sin_cos();
        for ((x, y), shape, ink) in items {
            s.shape(*shape, 70.0 + x * cs - y * sn, 70.0 + x * sn + y * cs, 14.5, turn, *ink);
        }
        s
    };
    let turns: Vec<f32> = (0..4).map(|i| start + i as f32 * 0.25 + rng.float(-0.05, 0.05)).collect();
    let bad = (1..4).map(|i| draw(&items, turns[i])).collect();
    let ask = "Trois assiettes sont identiques, seulement tournées. Quelle est l'intruse ?";
    let good = draw(&other, turns[0]);
    make::pick(rng, ask, Show::Nothing, good, bad, "Un seul élément avait changé.")
}

fn sudoku_solutions(grid: &mut [u8; 16], limit: usize) -> usize {
    let Some(i) = grid.iter().position(|v| *v == 0) else { return 1 };
    let mut found = 0;
    for v in 1..=4 {
        let (r, c) = (i / 4, i % 4);
        let clash = (0..16).any(|j| {
            let (r2, c2) = (j / 4, j % 4);
            grid[j] == v && (r == r2 || c == c2 || (r / 2 == r2 / 2 && c / 2 == c2 / 2))
        });
        if !clash {
            grid[i] = v;
            found += sudoku_solutions(grid, limit - found);
            grid[i] = 0;
            if found >= limit {
                break;
            }
        }
    }
    found
}

pub fn sudoku(level: Level, rng: &mut Rng) -> Riddle {
    // Grille de base brassée par des échanges qui conservent les règles.
    let mut full = [1, 2, 3, 4, 3, 4, 1, 2, 2, 1, 4, 3, 4, 3, 2, 1u8];
    let digits = rng.sample(&[1u8, 2, 3, 4], 4);
    full = full.map(|v| digits[v as usize - 1]);
    for _ in 0..12 {
        let (band, by_row) = (rng.below(2) * 2, rng.chance(0.5));
        for k in 0..4 {
            let (a, b) =
                if by_row { (band * 4 + k, (band + 1) * 4 + k) } else { (k * 4 + band, k * 4 + band + 1) };
            full.swap(a, b);
        }
        if rng.chance(0.5) {
            full = std::array::from_fn(|i| full[i % 4 * 4 + i / 4]);
        }
    }
    let goal = rng.below(16);
    let mut grid = full;
    grid[goal] = 0;
    let mut order: Vec<usize> = (0..16).filter(|i| *i != goal).collect();
    rng.shuffle(&mut order);
    let want = [7, 9, 11][level as usize - 1];
    for i in order {
        if grid.iter().filter(|v| **v == 0).count() >= want {
            break;
        }
        let keep = std::mem::replace(&mut grid[i], 0);
        if sudoku_solutions(&mut grid.clone(), 2) != 1 {
            grid[i] = keep;
        }
    }
    let shapes = rng.sample(&Shape::ALL, 4);
    let inks = rng.sample(&Ink::VIVID, 4);
    let u = 62.0;
    let mut s = Sketch::new(4.0 * u + 12.0, 4.0 * u + 12.0);
    for i in 0..16 {
        let (x, y) = (6.0 + (i % 4) as f32 * u, 6.0 + (i / 4) as f32 * u);
        s.flat(x + 1.0, y + 1.0, u - 2.0, u - 2.0, 6.0, if i == goal { Ink::Yellow } else { Ink::White });
        if i == goal {
            s.text(x + u / 2.0, y + u / 2.0, 36.0, Ink::Dark, "?");
        } else if grid[i] > 0 {
            let k = grid[i] as usize - 1;
            s.shape(shapes[k], x + u / 2.0, y + u / 2.0, 20.0, 0.0, inks[k]);
        }
    }
    let (a, b, m) = (6.0, 6.0 + 4.0 * u, 6.0 + 2.0 * u);
    for p in [a, m, b] {
        s.line(vec![(p, a), (p, b)], 5.0, Ink::Dark).line(vec![(a, p), (b, p)], 5.0, Ink::Dark);
    }
    let one = |k: usize| {
        let mut s = Sketch::new(110.0, 110.0);
        s.shape(shapes[k], 55.0, 55.0, 38.0, 0.0, inks[k]);
        s
    };
    let good = full[goal] as usize - 1;
    let bad = (0..4).filter(|k| *k != good).map(one).collect();
    let ask = "Chaque forme apparaît une fois par ligne, par colonne et par carré. Que cache « ? » ?";
    let why = format!("C'était : {}.", shapes[good].described(inks[good], false));
    make::pick(rng, ask, Show::Sketch(s), one(good), bad, why)
}

fn domino(s: &mut Sketch, x: f32, y: f32, (top, bottom): (i64, i64)) {
    const PIPS: [&[(f32, f32)]; 7] = [
        &[],
        &[(0.0, 0.0)],
        &[(-1.0, -1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
    ];
    s.rect(x, y, 56.0, 108.0, 12.0, Ink::White);
    s.line(vec![(x + 8.0, y + 54.0), (x + 48.0, y + 54.0)], 3.0, Ink::Grey);
    for (cy, n) in [(y + 28.0, top), (y + 81.0, bottom)] {
        for (px, py) in PIPS[n as usize] {
            s.dot(x + 28.0 + px * 14.0, cy + py * 14.0, 5.0, Ink::Dark);
        }
    }
}

pub fn dominoes(level: Level, rng: &mut Rng) -> Riddle {
    let (a, b) = (rng.int(0, 6), rng.int(0, 6));
    let (da, db) = match level {
        1 => (rng.int(1, 2), 0),
        2 => (rng.int(1, 3), rng.int(1, 3)),
        _ => (rng.int(2, 5), -rng.int(1, 5)),
    };
    let at = |i: i64| ((a + da * i).rem_euclid(7), (b + db * i).rem_euclid(7));
    let shown = 5;
    let mut s = Sketch::new((shown + 1) as f32 * 70.0 + 6.0, 116.0);
    for i in 0..shown {
        domino(&mut s, 6.0 + i as f32 * 70.0, 4.0, at(i));
    }
    let x = 6.0 + shown as f32 * 70.0;
    s.rect(x, 4.0, 56.0, 108.0, 12.0, Ink::Yellow).text(x + 28.0, 58.0, 40.0, Ink::Dark, "?");
    let good = at(shown);
    let mut wrong: Vec<(i64, i64)> = Vec::new();
    let near = [
        (good.1, good.0),
        ((good.0 + 1) % 7, good.1),
        (good.0, (good.1 + 1) % 7),
        ((good.0 + 6) % 7, good.1),
    ];
    for w in near.into_iter().chain([(good.0, (good.1 + 6) % 7)]) {
        if w != good && !wrong.contains(&w) {
            wrong.push(w);
        }
    }
    let one = |d: (i64, i64)| {
        let mut s = Sketch::new(68.0, 116.0);
        domino(&mut s, 6.0, 4.0, d);
        s
    };
    let bad = rng.sample(&wrong, 3).into_iter().map(one).collect();
    let up = |d: i64| match d.signum() {
        0 => "ne bouge pas".to_string(),
        1 => format!("avance de {d}"),
        _ => format!("recule de {}", -d),
    };
    let why = format!("Le haut {}, le bas {}. Après 6, on repart à 0.", up(da), up(db));
    let ask = "Quel domino vient ensuite ? Après le 6, on repart à 0.";
    make::pick(rng, ask, Show::Sketch(s), one(good), bad, why)
}

pub fn crowd(level: Level, rng: &mut Rng) -> Riddle {
    let base = rng.int([9, 14, 22][level as usize - 1], [14, 22, 32][level as usize - 1]);
    let gap = [3, 2, 1][level as usize - 1];
    let ink = *rng.pick(&Ink::VIVID);
    let mut panel = |count: i64| {
        let mut s = Sketch::new(150.0, 150.0);
        s.rect(4.0, 4.0, 142.0, 142.0, 14.0, Ink::White);
        // Grille légèrement bousculée : jamais de points superposés.
        let mut spots: Vec<(usize, usize)> = (0..6).flat_map(|x| (0..6).map(move |y| (x, y))).collect();
        rng.shuffle(&mut spots);
        for (x, y) in spots.into_iter().take(count as usize) {
            let (jx, jy) = (rng.float(-3.0, 3.0), rng.float(-3.0, 3.0));
            s.dot(21.0 + x as f32 * 21.6 + jx, 21.0 + y as f32 * 21.6 + jy, rng.float(4.5, 7.5), ink);
        }
        s
    };
    let good = panel(base + gap);
    let bad = vec![panel(base), panel(base - gap), panel(base - 2 * gap)];
    let why = format!("Il y en avait {}.", base + gap);
    make::pick(rng, "Quel panneau contient le plus de points ?", Show::Nothing, good, bad, why)
}

pub fn counting(level: Level, rng: &mut Rng) -> Riddle {
    let (cols, rows) = [(6, 3), (8, 4), (9, 5)][level as usize - 1];
    let (shapes, inks) = (rng.sample(&Shape::ALL, 3), rng.sample(&Ink::VIVID, 3));
    let (shape, ink) = (shapes[0], inks[0]);
    let u = 52.0;
    let mut s = Sketch::new(cols as f32 * u + 10.0, rows as f32 * u + 10.0);
    let mut answer = 0;
    for r in 0..rows {
        for c in 0..cols {
            let it = if rng.chance(0.22) { (shape, ink) } else { (*rng.pick(&shapes), *rng.pick(&inks)) };
            answer += i64::from(it == (shape, ink));
            let (x, y) =
                (31.0 + c as f32 * u + rng.float(-4.0, 4.0), 31.0 + r as f32 * u + rng.float(-4.0, 4.0));
            s.shape(it.0, x, y, 19.0, rng.float(-0.06, 0.06), it.1);
        }
    }
    let asked = shape.described(ink, true);
    let of = if asked.starts_with(['é', 'h']) { "d'" } else { "de " };
    let ask = format!("Combien {of}{asked} ?");
    make::number(ask, Show::Sketch(s), answer, format!("Il y en avait {answer}."))
}
