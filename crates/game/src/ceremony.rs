//! La nuit est tombée : le podium, le classement, et les prix que personne n'a demandés.

use crate::folk::Who;
use crate::play::{Game, Later, Player, Tally};
use crate::*;

/// Un prix : son nom, ce qu'on mesure, le minimum pour l'obtenir, et la phrase qui va avec.
type Prize = (&'static str, fn(&Tally) -> f32, f32, fn(f32) -> String);

const PRIZES: [Prize; 21] = [
    ("Poids plume", |t| t.punched as f32, 4.0, |v| format!("A encaissé {v} coups de poing sans jamais apprendre.")),
    ("Gant d'or", |t| t.punches as f32, 6.0, |v| format!("{v} coups de poing donnés. Avec amour.")),
    ("Abominable enfant des neiges", |t| t.snow as f32, 4.0, |v| format!("{v} boules de neige en plein dans le mille.")),
    ("Déménageur de copains", |t| t.throws as f32, 2.0, |v| format!("{v} lancers de sacripant homologués.")),
    ("Courant d'air", |t| t.flown, 260.0, |v| format!("{} mètres dans les airs, dont peu de volontaires.", v as u32)),
    ("Têtard d'honneur", |t| t.swum, 90.0, |v| format!("{} mètres à la nage, tout habillé.", v as u32)),
    (
        "Semelles de vent",
        |t| t.walked,
        1500.0,
        |v| format!("{} km à pied. Et ça use, ça use.", format!("{:.1}", v / 1000.0).replace('.', ",")),
    ),
    ("Ennemi public", |t| t.chased as f32, 5.0, |v| format!("{v} poursuites. Gaston demande des vacances.")),
    ("Abonné au piquet", |t| t.caught as f32, 2.0, |v| format!("Attrapé {v} fois. La persévérance paie. Enfin, coûte.")),
    ("Buisson de l'année", |t| t.hidden, 14.0, |v| format!("{} secondes sans bouger dans la verdure.", v as u32)),
    ("Estomac sur pattes", |t| t.eaten as f32, 3.0, |v| format!("{v} choses avalées, dont certaines comestibles.")),
    ("Ami des bêtes", |t| t.petted as f32, 2.0, |v| format!("{v} caresses distribuées. La vache a rougi.")),
    ("Moulin à paroles", |t| t.talks as f32, 6.0, |v| format!("{v} conversations. Personne n'a pu en placer une.")),
    ("Tête bien pleine", |t| t.riddles as f32, 2.0, |v| format!("{v} énigmes résolues. C'est louche.")),
    ("Capitaine d'eau douce", |t| t.fish as f32, 4.0, |v| format!("{v} poissons, tous convaincus de l'avoir laissé gagner.")),
    ("Histoire de pêcheur", |t| t.biggest, 90.0, |v| format!("« Grand comme ça ! » Pour une fois, c'était vrai : {} cm.", v as u32)),
    ("Porte-chapeaux", |t| t.hats as f32, 2.0, |v| format!("{v} couvre-chefs essayés, une seule tête.")),
    ("Taupe d'honneur", |t| t.holes as f32, 12.0, |v| format!("{v} trous. On ne marche plus tranquille nulle part.")),
    (
        "Maçon des sables",
        |t| t.castles as f32,
        1.0,
        |v| format!("{v} château{} fini{}, sans permis de construire.", s(v), s(v)).replace("châteaus", "châteaux"),
    ),
    ("Vacancier modèle", |t| t.rested, 45.0, |v| format!("{} secondes à ne rien faire. Un travail d'artiste.", v as u32)),
    ("Fou du volant", |t| t.laps as f32, 5.0, |v| format!("{v} tours de circuit. Pour revenir, à chaque fois, au même endroit.")),
];

fn s(n: f32) -> &'static str {
    if n > 1.0 { "s" } else { "" }
}

fn prizes(players: &[Player]) -> Vec<Award> {
    // Pour chaque prix, le meilleur ; puis on distribue du plus mérité au moins mérité, deux par personne au plus.
    let mut wins: Vec<(f32, PlayerId, &Prize, f32)> = PRIZES
        .iter()
        .filter_map(|prize| {
            let best =
                players.iter().filter(|p| p.info.online).map(|p| (prize.1(&p.tally), p.info.id)).max_by(|a, b| a.0.total_cmp(&b.0))?;
            (best.0 >= prize.2).then_some((best.0 / prize.2, best.1, prize, best.0))
        })
        .collect();
    wins.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<Award> = vec![];
    for (_, player, prize, value) in wins {
        if out.iter().filter(|a| a.player == player).count() < 2 {
            out.push(Award { player, title: prize.0.into(), why: prize.3(value) });
        }
    }
    for p in players.iter().filter(|p| p.info.online) {
        if !out.iter().any(|a| a.player == p.info.id) {
            let (title, why) = match p.info.pranks.count_ones() {
                0 => ("Trop sage pour être honnête", "Rien à signaler. C'est bien ce qui inquiète tout le monde.".into()),
                1 => ("Débutant prometteur", "Une seule bêtise, mais on sent le potentiel.".into()),
                n => ("Discrétion assurée", format!("{n} bêtises, et personne n'a rien remarqué de spécial.")),
            };
            out.push(Award { player: p.info.id, title: title.into(), why });
        }
    }
    out
}

impl Game {
    pub(crate) fn crown(&mut self) {
        self.close_house();
        self.clear_eggs();
        let mut ranking: Vec<_> = self.players.iter().filter(|p| p.info.online).map(|p| (p.info.id, p.info.score)).collect();
        ranking.sort_by_key(|r| std::cmp::Reverse(r.1));
        let awards = prizes(&self.players);
        // La première marche, à égalité, se partage. Avec zéro point, elle ne vaut rien.
        let top = ranking.first().map_or(0, |r| r.1);
        for p in self.players.iter_mut().filter(|p| top > 0 && p.info.online && p.info.score == top) {
            p.info.crowns = p.info.crowns.saturating_add(1);
        }
        self.drop_flash();
        (self.stage_since, self.phase) = (self.now, self.phase.clamp(0.70, 0.78));
        self.later.retain(|l| matches!(l.1, Later::FireAgain | Later::GiantSleeps));
        if self.fix.dragon {
            self.happen(Later::DragonLeaves);
        }
        for (k, (id, _)) in ranking.iter().enumerate() {
            self.let_go(*id);
            let (at, yaw) = podium(&self.island, k);
            if let Some(p) = self.player_mut(*id) {
                (p.question, p.race, p.stun, p.info.fx) = (None, None, 0.0, None);
            }
            self.tell(To::One(*id), Event::Unask);
            self.teleport(*id, at, yaw);
        }
        // Le village au complet, autour de l'estrade.
        let stage = self.island.spot("estrade");
        for (k, who) in Who::ALL.iter().copied().filter(|w| !w.rooted()).enumerate() {
            let (x, z) = ((k % 8) as f32 * 1.35 - 4.7, 6.2 + (k / 8) as f32 * 1.4);
            let p = if who == Who::Mayor { stage.local(4.1, 0.0, 0.6) } else { stage.local(x, 0.0, z) };
            let at = if who == Who::Mayor { p } else { self.on_ground(p.x, p.z) };
            self.bring(who, at, stage.yaw + if who == Who::Mayor { -0.5 } else { std::f32::consts::PI });
        }
        self.say(Who::Mayor.body(), "Mes chers administrés… quelqu'un a-t-il vu ma tarte ? Bref. Les résultats !");
        for k in 0..26 {
            let (x, z) = (self.dice.range(-14.0, 14.0), self.dice.range(-13.0, -7.0));
            let p = stage.local(x, 0.0, z);
            let at = self.on_ground(p.x, p.z);
            let when = 9.0 + k as f32 * 1.3 + self.dice.next();
            self.soon(when, Later::Rocket { at, color: k % 6 });
        }
        self.stage = Stage::Ceremony(Ceremony { ranking, awards, since: self.tick });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prizes_read_well() {
        assert_eq!(PRIZES[6].3(2345.0), "2,3 km à pied. Et ça use, ça use.");
        assert_eq!(PRIZES[18].3(1.0), "1 château fini, sans permis de construire.");
        assert_eq!(PRIZES[18].3(3.0), "3 châteaux finis, sans permis de construire.");
    }
}
