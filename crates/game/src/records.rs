//! La borne, le Minitel et le cube, vus de l'hôte : les records de la partie, et le courrier. Les jeux, eux, tournent chez chacun.

use arcade::Feat;

use crate::*;

/// Combien de noms par tableau.
pub const TOP: usize = 5;
/// La longueur d'un message de Minitel, en lettres.
pub const MAIL: usize = 60;
/// Ce que rapportent une première partie à la borne, et un cube rangé.
const COIN: u32 = 40;
const CUBE: u32 = 150;
/// Jusqu'où l'on peut se tenir de l'écran où l'on joue.
pub(crate) const REACH: f32 = 6.0;

/// Un des trois objets qui ouvrent un écran, plutôt qu'un simple mot à lire.
pub fn is_screen(k: usize) -> bool {
    matches!(k, secret::MINITEL | secret::CUBE | secret::ARCADE)
}

/// Un record de la partie : le meilleur score de quelqu'un, à un jeu.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Record {
    /// Le numéro du jeu, dans `arcade::Feat`.
    pub game: u8,
    pub points: u32,
    /// Trois initiales, à l'ancienne.
    pub tag: String,
    pub name: String,
}

impl Record {
    pub(crate) fn sane(&self) -> bool {
        tagged(&self.tag) && self.name.len() < 80 && Feat::from_u8(self.game).is_some_and(|f| f.sane(self.points))
    }
}

/// Trois capitales, rien d'autre.
pub(crate) fn tagged(tag: &str) -> bool {
    tag.len() == 3 && tag.bytes().all(|b| b.is_ascii_uppercase())
}

/// Un message présentable : une ligne, courte, sans rien d'invisible.
pub fn tidy_mail(text: &str) -> String {
    let clean: String = text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !c.is_control()).collect();
    clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAIL).collect()
}

impl Game {
    /// Une partie finie, quelque part. On retient la meilleure de chacun.
    pub(crate) fn score(&mut self, id: PlayerId, game: u8, points: u32, tag: &str) {
        let now = self.now;
        let Some(feat) = Feat::from_u8(game).filter(|f| f.sane(points) && tagged(tag)) else { return };
        // On ne joue pas à la borne depuis la plage.
        let there = self.places.at(Place::Secret(screen_of(feat) as u8), &self.island, 0).map(|p| p.0);
        let near = |at: Vec3| there.is_some_and(|t| t.distance(at) < REACH);
        let Some(p) = self.player_mut(id).filter(|p| now >= p.scored && near(p.at)) else { return };
        p.scored = now + 2.0;
        let (name, token) = (p.info.name.clone(), p.token);
        // La première fois de la journée, cela rapporte.
        let (bit, prize, why) = match feat {
            Feat::Cube => (2, CUBE, "Le cube, rangé à la main"),
            Feat::Mines => (0, 0, ""),
            _ => (1, COIN, "Première partie à la borne"),
        };
        let new = p.toys & bit == 0;
        p.toys |= bit;
        if new {
            self.reward(id, prize, why);
        }
        let all = self.records.iter().filter(|r| r.1.game == game).map(|r| r.1.points);
        let best = all.reduce(|a, b| if feat.beats(a, b) { a } else { b });
        // Une ligne par personne et par jeu : changer de nom n'en donne pas une de plus.
        let mine = self.records.iter().position(|(who, r)| r.game == game && *who == token);
        if mine.is_some_and(|k| !feat.beats(points, self.records[k].1.points)) {
            return;
        }
        if let Some(k) = mine {
            self.records.remove(k);
        }
        self.records.push((token, Record { game, points, tag: tag.into(), name }));
        self.records.sort_by_key(|(_, r)| (r.game, if feat_timed(r.game) { r.points } else { u32::MAX - r.points }));
        // Cinq noms par jeu : le sixième n'avait qu'à mieux jouer.
        let mut seen = [0usize; Feat::ALL.len()];
        self.records.retain(|(_, r)| {
            let n = &mut seen[r.game as usize];
            *n += 1;
            *n <= TOP
        });
        if best.is_some_and(|b| feat.beats(points, b)) {
            self.tell(To::All, Event::Record { player: id, game, points });
        }
    }

    /// Quelqu'un a changé de nom : ses records aussi.
    pub(crate) fn resign(&mut self, id: PlayerId) {
        let Some((name, token)) = self.player(id).map(|p| (p.info.name.clone(), p.token)) else { return };
        self.records.iter_mut().filter(|r| r.0 == token).for_each(|r| r.1.name.clone_from(&name));
    }

    /// Un message sur la messagerie : un par seconde et par personne, pas plus.
    pub(crate) fn mail(&mut self, id: PlayerId, text: &str) {
        let (now, text) = (self.now, tidy_mail(text));
        if text.is_empty() {
            return;
        }
        let Some(p) = self.player_mut(id).filter(|p| now >= p.mailed) else { return };
        p.mailed = now + 1.0;
        self.tell(To::All, Event::Mail { player: id, text });
    }
}

/// L'objet auquel on y joue.
fn screen_of(feat: Feat) -> usize {
    match feat {
        Feat::Cube => secret::CUBE,
        Feat::Mines => secret::MINITEL,
        _ => secret::ARCADE,
    }
}

fn feat_timed(game: u8) -> bool {
    Feat::from_u8(game).is_some_and(Feat::timed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn party(n: u8) -> Game {
        let mut g = Game::new(std::sync::Arc::new(world::Island::new()), 3);
        for k in 0..n {
            assert_eq!(g.join(&format!("Test {k}"), Looks::default(), [k; 16]), Ok(k));
        }
        g.act(0, Act::Start(15));
        g.drain();
        g
    }
    fn wait(g: &mut Game, secs: f32) {
        (0..(secs / STEP) as usize + 1).for_each(|_| g.step());
    }
    fn score(g: &mut Game, id: u8, feat: Feat, points: u32) -> Vec<Event> {
        let (at, _) = g.places.at(Place::Secret(screen_of(feat) as u8), &g.island, 0).unwrap();
        g.teleport(id, at, 0.0);
        wait(g, 2.1);
        g.drain();
        g.act(id, Act::Score { game: feat as u8, points, tag: "ABC".into() });
        g.drain().into_iter().map(|e| e.1).collect()
    }

    #[test]
    fn records_are_kept_sorted_and_announced() {
        let mut g = party(7);
        for k in 0..7 {
            score(&mut g, k, Feat::Maze, 100 + k as u32 * 10);
        }
        let table = |g: &Game, f: Feat| g.state().records.iter().filter(|r| r.game == f as u8).map(|r| r.points).collect::<Vec<_>>();
        assert_eq!(table(&g, Feat::Maze), [160, 150, 140, 130, 120]);
        // Un record tombe, et cela se sait ; un petit score, non.
        let fell = |e: &[Event]| e.iter().any(|e| matches!(e, Event::Record { .. }));
        assert!(fell(&score(&mut g, 0, Feat::Maze, 900)));
        assert!(!fell(&score(&mut g, 1, Feat::Maze, 200)));
        assert_eq!(table(&g, Feat::Maze), [900, 200, 160, 150, 140]);
        assert!(!fell(&score(&mut g, 0, Feat::Maze, 300)));
        assert_eq!(table(&g, Feat::Maze)[0], 900);
        // Au cube, c'est le plus court qui gagne.
        score(&mut g, 0, Feat::Cube, 900);
        assert!(fell(&score(&mut g, 1, Feat::Cube, 700)));
        assert_eq!(table(&g, Feat::Cube), [700, 900]);
        assert!(g.state().sane());
        // Les records survivent à la journée.
        g.act(0, Act::Skip(1));
        g.act(0, Act::Skip(1));
        assert_eq!((g.state().day, table(&g, Feat::Cube)), (2, vec![700, 900]));
    }

    /// Changer de nom ne donne pas une ligne de plus, et qui s'en va pour de bon emporte ses scores.
    #[test]
    fn one_line_each_whatever_the_name() {
        let mut g = party(3);
        score(&mut g, 2, Feat::Maze, 500);
        for (k, name) in ["Un", "Deux", "Trois", "Quatre", "Cinq"].iter().enumerate() {
            g.act(1, Act::Looks(name.to_string(), Looks::default()));
            score(&mut g, 1, Feat::Maze, 600 + k as u32);
        }
        let table = |g: &Game| g.state().records.iter().map(|r| (r.name.clone(), r.points)).collect::<Vec<_>>();
        assert_eq!(table(&g), [("Cinq".to_string(), 604), ("Test 2".to_string(), 500)]);
        g.act(2, Act::Looks("Lila".into(), Looks::default()));
        assert_eq!(table(&g)[1].0, "Lila");
        g.leave(1);
        g.back_to_lobby();
        assert_eq!(table(&g), [("Lila".to_string(), 500)]);
    }

    #[test]
    fn nobody_plays_from_afar() {
        let mut g = party(1);
        score(&mut g, 0, Feat::Cube, 900);
        // Du cube à la borne, il y a tout le village.
        wait(&mut g, 2.1);
        g.drain();
        g.act(0, Act::Score { game: Feat::Maze as u8, points: 100, tag: "ABC".into() });
        assert!(g.drain().is_empty() && g.state().records.len() == 1);
    }

    #[test]
    fn the_first_game_and_the_cube_pay_once() {
        let mut g = party(1);
        let paid =
            |e: Vec<Event>| e.iter().filter_map(|e| if let Event::Points { points, .. } = e { Some(*points) } else { None }).sum::<u32>();
        assert_eq!(paid(score(&mut g, 0, Feat::Hens, 500)), COIN);
        assert_eq!(paid(score(&mut g, 0, Feat::Rally, 500)), 0);
        assert_eq!(paid(score(&mut g, 0, Feat::Cube, 500)), CUBE);
        assert_eq!(paid(score(&mut g, 0, Feat::Cube, 400)), 0);
        assert_eq!(paid(score(&mut g, 0, Feat::Mines, 400)), 0);
    }

    #[test]
    fn cheats_and_chatterboxes_are_ignored() {
        let mut g = party(1);
        assert!(score(&mut g, 0, Feat::Maze, u32::MAX).is_empty());
        assert!(score(&mut g, 0, Feat::Cube, 1).is_empty());
        for (game, tag) in [(99, "ABC"), (0, "AB"), (0, "abc"), (0, "ABCD"), (0, "ÉÉ")] {
            wait(&mut g, 2.1);
            g.act(0, Act::Score { game, points: 100, tag: tag.into() });
        }
        assert!(g.state().records.is_empty());
        g.drain();
        let mails = |g: &mut Game| {
            let all = g.drain().into_iter().filter_map(|(_, e)| if let Event::Mail { text, .. } = e { Some(text) } else { None });
            all.collect::<Vec<_>>()
        };
        g.act(0, Act::Mail("  Rendez-vous\n au \u{7} moulin  ".into()));
        g.act(0, Act::Mail("Trop vite".into()));
        assert_eq!(mails(&mut g), ["Rendez-vous au moulin"]);
        wait(&mut g, 1.1);
        g.act(0, Act::Mail("é".repeat(4_000)));
        assert_eq!(mails(&mut g)[0].chars().count(), MAIL);
        wait(&mut g, 1.1);
        g.act(0, Act::Mail(" \n ".into()));
        assert!(mails(&mut g).is_empty());
    }

    /// Un villageois planté devant le Minitel n'empêche pas d'y jouer.
    #[test]
    fn a_villager_does_not_hide_the_screen() {
        let g = party(1);
        for feat in [Feat::Maze, Feat::Mines, Feat::Cube] {
            let place = Place::Secret(screen_of(feat) as u8);
            let (at, _) = g.places.at(place, &g.island, 0).unwrap();
            let me = at + vec3(0.0, 0.0, 1.2);
            let bodies = |b: BodyId| (b == Who::Barnabe.body()).then_some(at + vec3(0.2, 0.0, 0.5));
            let view = View {
                island: &g.island,
                places: &g.places,
                state: &g.state(),
                me: 0,
                at: me,
                yaw: std::f32::consts::PI,
                now: g.now,
                bodies: &bodies,
            };
            let all = offers(&view);
            assert!(all.iter().any(|o| matches!(o.act, Act::Talk(_))), "{feat:?} : le villageois n'est pas là");
            assert_eq!(all[0].act, Act::Use(place), "{feat:?}");
        }
    }

    /// Les trois objets ouvrent un écran : le clin d'œil compte toujours, mais il n'y a plus de mot à lire.
    #[test]
    fn screens_still_wink() {
        let mut g = party(1);
        for k in 0..secrets::SECRETS.len() {
            if !is_screen(k) {
                continue;
            }
            let place = Place::Secret(k as u8);
            let Some((at, _)) = g.places.at(place, &g.island, 0) else { panic!("{k} n'est nulle part") };
            g.teleport(0, at, 0.0);
            wait(&mut g, 1.0);
            g.drain();
            g.act(0, Act::Use(place));
            let heard = g.drain();
            assert!(heard.iter().any(|e| matches!(e.1, Event::Secret { k: got, .. } if got as usize == k)));
            assert!(!heard.iter().any(|e| matches!(e.1, Event::Read { .. })));
        }
    }
}
