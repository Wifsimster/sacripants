//! Les questions posées à une personne : énigmes de Célestine, du sage et du Sphinx, chapeaux du marchand, vœu du dragon.

use riddles::{Family, Riddle, generate};

use crate::play::{Game, Later};
use crate::secrets::WISHES;
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Topic {
    Celestine,
    Sage,
    Sphinx,
    /// L'épreuve éclair du moment.
    Flash,
    /// Les chapeaux proposés, dans l'ordre des réponses.
    Shop,
    Wish,
    /// Un défi, ou cinq ? Puis : qui en est ?
    Contest,
    Vote,
    /// De quoi le gardien de la chambre blanche doute, cette fois.
    Keeper(u8),
}

pub struct Question {
    pub(crate) topic: Topic,
    count: u8,
    good: Option<u8>,
    solution: String,
    why: String,
    pub(crate) until: f32,
}

impl Game {
    /// Une énigme à choix, lisible d'un coup d'œil, et pas encore posée aujourd'hui.
    pub(crate) fn draw_riddle(&mut self, level: u8) -> Riddle {
        for _ in 0..60 {
            let family = *self.dice.pick(Family::ALL);
            let r = generate(family, level, (self.dice.next() * 16_000_000.0) as u64);
            // Une réponse trop longue ne tiendrait pas sur son bouton.
            if r.options.iter().all(|o| o.chars().count() < 46) && self.seen.insert(r.fingerprint()) {
                return r;
            }
        }
        generate(Family::Operators, level, 1)
    }

    /// Une seule question à la fois : la nouvelle remplace l'ancienne. Un vœu qu'on n'a pas eu le temps de faire se
    /// change en boutons dorés.
    fn ask(&mut self, id: PlayerId, q: Question, ask: Ask) {
        let Some(p) = self.player_mut(id).filter(|p| p.info.online) else { return };
        let was = p.question.replace(q);
        if was.is_some_and(|q| q.topic == Topic::Wish) {
            self.wish(id, 0);
        }
        self.tell(To::One(id), Event::Ask(ask));
    }

    pub(crate) fn pose(&mut self, id: PlayerId, topic: Topic, title: &str, r: &Riddle, seconds: f32) {
        let q = Question {
            topic,
            count: r.options.len() as u8,
            good: Some(r.good),
            solution: r.solution().into(),
            why: r.why.clone(),
            until: self.now + seconds,
        };
        self.ask(id, q, Ask { title: title.into(), text: r.prompt.clone(), big: r.big.clone(), options: r.options.clone(), seconds });
    }

    pub(crate) fn choose(&mut self, id: PlayerId, topic: Topic, title: &str, text: &str, options: Vec<String>, seconds: f32) {
        let (count, until) = (options.len() as u8, self.now + seconds);
        let q = Question { topic, count, good: None, solution: String::new(), why: String::new(), until };
        self.ask(id, q, Ask { title: title.into(), text: text.into(), big: None, options, seconds });
    }

    pub(crate) fn riddle_for(&mut self, id: PlayerId, topic: Topic) {
        let solved = self.player(id).map_or(0, |p| p.tally.riddles);
        let level = 1 + (solved / 3).min(2) as u8;
        let r = self.draw_riddle(level);
        let title = match topic {
            Topic::Sage => "Le Père la Trouille",
            Topic::Sphinx => "Le Sphinx",
            _ => "Célestine",
        };
        self.pose(id, topic, title, &r, if topic == Topic::Sphinx { 18.0 } else { 26.0 });
    }

    pub(crate) fn show_hats(&mut self, id: PlayerId) {
        let Some(purse) = self.player(id).map(|p| p.info.purse) else { return };
        let options = Hat::SHOP.iter().map(|(_, name, price)| format!("{name} · {price}")).collect();
        let text = format!(
            "« Bienvenue ! Un chapeau, c'est une maison pour les idées. » Vous avez {purse} bouton{} doré{}.",
            if purse > 1 { "s" } else { "" },
            if purse > 1 { "s" } else { "" }
        );
        self.choose(id, Topic::Shop, "Chez Zéphyrin", &text, options, 60.0);
    }

    pub(crate) fn ask_wish(&mut self, id: PlayerId) {
        self.choose(
            id,
            Topic::Wish,
            "Le dragon",
            "« Vous avez réuni les sept boules. Je n'exaucerai qu'un seul vœu. »",
            WISHES.iter().map(|w| w.to_string()).collect(),
            30.0,
        );
    }

    pub(crate) fn answer(&mut self, id: PlayerId, k: u8) {
        let Some(q) = self.player_mut(id).and_then(|p| p.question.take()) else { return };
        if k >= q.count {
            // Fermé sans répondre.
            self.tell(To::One(id), Event::Unask);
            if q.topic == Topic::Wish {
                self.wish(id, 0);
            }
            return;
        }
        let right = q.good == Some(k);
        if q.good.is_some() {
            self.tell(To::One(id), Event::Told { right, answer: q.solution.clone(), why: q.why.clone() });
            if right && let Some(p) = self.player_mut(id) {
                p.tally.riddles += 1;
            }
        } else {
            self.tell(To::One(id), Event::Unask);
        }
        match q.topic {
            Topic::Celestine => {
                self.say(
                    folk::Who::Celestine.body(),
                    if right { "Exact ! Reviens quand tu veux." } else { "Non. Mais c'était dit avec aplomb." },
                );
                if right {
                    self.reward(id, 50, "Énigme de Célestine");
                }
            }
            Topic::Sage => {
                self.say(
                    folk::Who::Sage.body(),
                    if right { "Quoi ? COMMENT ?! … Bon. Bravo." } else { "MOUHAHAHA ! Au cachot ! … Ah, il n'y en a plus." },
                );
                if right {
                    self.reward(id, 60, "Énigme du vieux sage");
                }
            }
            Topic::Sphinx => self.sphinx(id, right),
            Topic::Flash => self.flash_answer(id, right, q.until),
            Topic::Shop => self.buy(id, k as usize),
            Topic::Wish => self.wish(id, k),
            Topic::Contest => self.call_vote(id, k),
            Topic::Vote => self.cast_vote(id, k == 0),
            Topic::Keeper(doubt) => crate::eggs::monolith::answer(self, id, doubt, k),
        }
    }

    /// Trois énigmes d'affilée sans se tromper.
    fn sphinx(&mut self, id: PlayerId, right: bool) {
        let Some(p) = self.player_mut(id) else { return };
        if !right {
            p.sphinx = 0;
            let at = p.at;
            // Il souffle, et on se retrouve à l'eau.
            self.tell(To::One(id), Event::Notice("Le Sphinx éternue. C'est sa façon de dire non.".into()));
            self.tell(To::All, Event::Sneeze { at: at.to_array() });
            self.fling(id, Vec3::new(-9.0, 9.0, 3.0), 1.0, None);
            return;
        }
        p.sphinx += 1;
        if p.sphinx < 3 {
            let left = 3 - p.sphinx;
            self.tell(To::One(id), Event::Notice(format!("Le Sphinx hausse un sourcil. Encore {left}.")));
            self.riddle_for(id, Topic::Sphinx);
            return;
        }
        p.sphinx = 0;
        self.reward(id, 250, "Le Sphinx vaincu");
        self.own(id, Hat::Crown);
        self.tell(To::All, Event::Notice("Le Sphinx s'incline. Il a même une couronne à offrir.".into()));
    }

    fn buy(&mut self, id: PlayerId, k: usize) {
        let Some(&(hat, _, price)) = Hat::SHOP.get(k) else { return };
        let body = folk::Who::Zephyrin.body();
        let Some(p) = self.player_mut(id) else { return };
        let price = u16::from(price);
        if p.info.purse < price {
            let short = price - p.info.purse;
            self.say(
                body,
                format!(
                    "Il manque {short} bouton{} doré{}. Cherche bien : ils brillent.",
                    if short > 1 { "s" } else { "" },
                    if short > 1 { "s" } else { "" }
                ),
            );
            return;
        }
        p.info.purse -= price;
        self.own(id, hat);
        self.say(body, "Mais c'est… SUBLIME ! On ne voit plus que toi. Hélas.");
    }

    /// Le vœu exaucé, puis le dragon s'en va.
    pub(crate) fn wish(&mut self, id: PlayerId, k: u8) {
        self.tell(To::All, Event::Wish { player: id, k });
        let now = self.now;
        match k {
            0 => self.gild(id, 12),
            1 | 2 => {
                if let Some(p) = self.player_mut(id) {
                    p.info.fx = Some(if k == 1 { Fx::Giant } else { Fx::Fast });
                    p.fx_until = now + 75.0;
                }
            }
            _ => self.soon(0.5, Later::TomatoRain { until: now + 14.0 }),
        }
        self.soon(4.0, Later::DragonLeaves);
    }

    /// Le temps de réflexion est passé.
    pub(crate) fn mind_questions(&mut self) {
        let now = self.now;
        let late: Vec<_> = self.players.iter().filter(|p| p.question.as_ref().is_some_and(|q| now > q.until)).map(|p| p.info.id).collect();
        for id in late {
            let Some(q) = self.player_mut(id).and_then(|p| p.question.take()) else { continue };
            if q.good.is_some() {
                self.tell(To::One(id), Event::Told { right: false, answer: q.solution, why: q.why });
            } else {
                self.tell(To::One(id), Event::Unask);
            }
            match q.topic {
                Topic::Sphinx => self.sphinx(id, false),
                Topic::Wish => self.wish(id, 0),
                _ => {}
            }
        }
    }
}
