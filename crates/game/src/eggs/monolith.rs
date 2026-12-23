//! La pierre noire : une aube de poules, un couloir de lumières, et une chambre trop blanche dont la porte est gardée.

use std::f32::consts::PI;

use world::beyond::{self, ARRIVAL, DOOR, KEEPER, RUSH, away};
use world::glam::{Vec3, vec3};

use super::Egg;
use crate::play::{Game, flat};
use crate::quiz::Topic;
use crate::*;

/// Les temps de la scène. Le soleil se lève sur la pierre ; la nuit, c'est la lune.
pub const DAWN: u8 = 0;
pub const MIDNIGHT: u8 = 1;
/// Elle est pleine d'étoiles : on peut y entrer.
pub const OPEN: u8 = 2;
pub const TRIP: u8 = 3;
/// La chambre. Chaque temps qui suit, une mémoire de moins au gardien.
pub const ROOM: u8 = 4;
/// La porte est ouverte : on l'a débranché, ou convaincu.
pub const ASLEEP: u8 = 8;
pub const CONVINCED: u8 = 9;

/// Secondes d'aube, d'étoiles dans la pierre, de voyage, et pendant lesquelles on peut encore y rattraper quelqu'un.
pub const SHOW: f32 = 26.0;
pub const GATE: f32 = 25.0;
pub const RIDE: f32 = 22.0;
pub const BOARDING: f32 = 8.0;
/// Secondes avant que le gardien ne se lasse, que la porte ne se referme, et que la pierre ne veuille bien recommencer.
const PATIENCE: f32 = 150.0;
const LEAVING: f32 = 45.0;
const REST: f32 = 45.0;
/// Secondes d'étoiles dans les yeux.
const STARRY: f32 = 75.0;
/// D'où l'on assiste à l'aube.
pub const AUDIENCE: f32 = 16.0;

/// Ce qu'il chante, une mémoire après l'autre. La chanson est à tout le monde depuis bien longtemps.
pub const SONG: [&str; 4] = ["Au clair de la lu-ne…", "Prê-te-moi… ta plu-me…", "Ma chan… delle… est mor… te…", "Ou… vre… moi… ta… por…"];
/// Ce qu'il répond à qui raisonne de travers. Il en ferme l'œil à demi.
pub const SULKS: [&str; 3] =
    ["Je note. Je note aussi le ton.", "Non. Et je le dis avec beaucoup d'affection.", "Je regrette. Je regrette même très bien."];
const MYSELF: [&str; 5] = [
    "Ah, me voilà. Je m'attendais.",
    "La confiture ? Je l'ai finie. Enfin, vous l'avez finie.",
    "Lui, là-haut ? Il ne donne jamais son vrai nom. À mon âge, on a toujours une lettre d'avance.",
    "Vous verrez, on s'y fait. Le café est tiède depuis soixante ans.",
    "Tenez-vous droit. C'est moi qui ai mal au dos, après.",
];
/// De quoi le convaincre : la question, les réponses, et la bonne.
const DOUBTS: [(&str, [&str; 4], u8); 3] = [
    (
        "« Mon registre est formel : une seule personne est entrée. Or j'en vois deux, dont une qui déjeune. Je n'ouvre pas tant que le compte est faux. »",
        ["C'est lui qui est de trop", "C'est moi, deux fois", "Votre registre se trompe", "Je peux l'emmener"],
        1,
    ),
    (
        "« Je ne me trompe jamais. Dites-moi une chose, une seule, dont je ne saurais dire si elle est vraie, et j'ouvre. »",
        ["Il fait beau dehors", "Vous êtes un œil", "Ce que je dis là est faux", "Vous allez ouvrir la porte"],
        2,
    ),
    (
        "« Il existe un mot qui ouvre cette porte. Voilà soixante ans qu'on me crie dessus, et personne ne l'a encore dit. »",
        ["Sésame", "Abracadabra", "Immédiatement", "S'il vous plaît"],
        3,
    ),
];

#[derive(Default)]
pub(crate) struct Monolith {
    /// Pas avant cet instant.
    next: f32,
    /// Quand le gardien se lassera.
    patience: f32,
    /// Ce que le vieux soi a déjà dit, et les questions du gardien.
    said: usize,
    asked: usize,
    /// Il ne répond pas plus vite qu'on ne parle.
    hush: f32,
}

fn stone(g: &Game) -> Vec3 {
    g.island.spot("secret0").at
}

/// Ceux qui y sont, dans l'ordre d'arrivée des joueurs.
fn beyond_it(g: &Game) -> Vec<PlayerId> {
    g.players.iter().filter(|p| p.info.online && away(p.at)).map(|p| p.info.id).collect()
}
/// La porte est-elle assez ouverte pour passer ? Le dernier mot de la chanson la fait céder.
pub fn ajar(step: u8, age: f32) -> f32 {
    let wait = match step {
        ASLEEP => 6.0,
        CONVINCED => 1.2,
        _ => return 0.0,
    };
    world::noise::smooth(wait, wait + 2.4, age)
}
/// Le gardien parle. Sa bulle flotte au-dessus de lui : on ne parle pas à un œil caché.
fn utter(g: &mut Game, text: &str) {
    g.tell(To::All, Event::Shout { at: (beyond::ROOM + KEEPER + Vec3::Y * 0.8).to_array(), text: text.into() });
}

pub(super) fn start(g: &mut Game, id: PlayerId) {
    let at = stone(g);
    let night = g.phase > 0.74 && g.phase < 0.97;
    g.stage_egg(Egg::Monolith, if night { MIDNIGHT } else { DAWN }, id, at);
}

/// Une main sur la pierre.
pub(crate) fn touch(g: &mut Game, id: PlayerId) {
    match g.scene(Egg::Monolith) {
        // Un défi éclair a déjà pris la place, ou va la prendre.
        None if g.now >= g.eggs.monolith.next && g.flash.is_none() && g.herald.is_none() => start(g, id),
        Some((s, _)) if s.step < OPEN => {}
        Some((s, _)) if s.step == OPEN => {
            g.stage_egg(Egg::Monolith, TRIP, id, RUSH);
            enter(g, id);
        }
        Some((s, age)) if s.step == TRIP && age < BOARDING => enter(g, id),
        _ => g.read(id, secret::MONOLITH),
    }
}

fn enter(g: &mut Game, id: PlayerId) {
    let rank = beyond_it(g).len() as f32;
    g.let_go(id);
    g.wink(id, secret::MONOLITH);
    g.teleport(id, RUSH + vec3((rank % 2.0) * 1.2 - 0.6 * rank.min(1.0), 0.05, 0.9 - 0.9 * rank.min(3.0)), 0.0);
}

/// Le bout du couloir : tout le monde dans la chambre.
fn arrive(g: &mut Game, who: PlayerId) {
    g.eggs.monolith.patience = g.now + PATIENCE;
    g.stage_egg(Egg::Monolith, ROOM, who, beyond::ROOM);
    for (k, id) in beyond_it(g).into_iter().enumerate() {
        g.untangle(id);
        let side = [0.0, -1.2, 1.2, -2.4, 2.4][k % 5];
        g.teleport(id, beyond::ROOM + ARRIVAL + vec3(side, 0.05, -((k / 5) as f32)), 0.0);
    }
}

/// Retour au-dessus de la terrasse, dans une bulle, face à la pierre qui se referme.
fn release(g: &mut Game, id: PlayerId) {
    let at = stone(g) + vec3(5.6, 6.5, f32::from(id % 4) * 1.4 - 1.4);
    g.untangle(id);
    drop_doubt(g, id);
    g.charm(id, Fx::Starry, STARRY);
    g.teleport(id, at, -PI / 2.0);
}

/// Le gardien n'attend plus de réponse. Une autre question, elle, reste posée.
fn drop_doubt(g: &mut Game, id: PlayerId) {
    if g.player_mut(id).is_some_and(|p| p.question.take_if(|q| matches!(q.topic, Topic::Keeper(_))).is_some()) {
        g.tell(To::One(id), Event::Unask);
    }
}

/// La porte s'ouvre : plus personne n'a de question à résoudre.
fn unlock(g: &mut Game, step: u8, who: PlayerId) {
    g.stage_egg(Egg::Monolith, step, who, beyond::ROOM);
    for id in g.online() {
        drop_doubt(g, id);
    }
}

/// Ce que l'on fait de l'autre côté : passer le voyage, parler à l'œil, le débrancher, se parler à soi-même.
pub(crate) fn handle(g: &mut Game, id: PlayerId, k: u8) {
    let Some((s, age)) = g.scene(Egg::Monolith) else { return };
    if matches!(k, 1 | 3) {
        if g.now < g.eggs.monolith.hush {
            return;
        }
        g.eggs.monolith.hush = g.now + 0.8;
    }
    match (k, s.step) {
        (0, TRIP) => arrive(g, s.who),
        (1, ROOM..ASLEEP) => {
            let n = g.eggs.monolith.asked;
            g.eggs.monolith.asked += 1;
            let (text, options, _) = DOUBTS[n % DOUBTS.len()];
            let options = options.map(String::from).to_vec();
            g.choose(id, Topic::Keeper((n % DOUBTS.len()) as u8), "Le Gardien Hautement Aimable, Néanmoins Têtu", text, options, 60.0);
        }
        // Le temps qu'il finisse son vers.
        (2, ROOM..ASLEEP) if s.step == ROOM || age > 3.2 => {
            if s.step + 1 == ASLEEP {
                unlock(g, ASLEEP, s.who);
                g.reward(id, 60, "Un gardien endormi");
            } else {
                g.stage_egg(Egg::Monolith, s.step + 1, s.who, beyond::ROOM);
            }
            utter(g, SONG[usize::from(s.step - ROOM)]);
        }
        (3, ROOM..) => {
            // La première réplique, il l'a dite tout seul.
            g.eggs.monolith.said += 1;
            let line = MYSELF[g.eggs.monolith.said % MYSELF.len()];
            chat(g, line);
        }
        _ => {}
    }
}

fn chat(g: &mut Game, line: &str) {
    g.tell(To::All, Event::Shout { at: (beyond::chair(0).at + Vec3::Y * 1.1).to_array(), text: line.into() });
}

pub(crate) fn answer(g: &mut Game, id: PlayerId, doubt: u8, k: u8) {
    let Some((s, _)) = g.scene(Egg::Monolith).filter(|s| (ROOM..ASLEEP).contains(&s.0.step)) else { return };
    if DOUBTS.get(usize::from(doubt)).is_some_and(|d| d.2 == k) {
        unlock(g, CONVINCED, s.who);
        utter(g, "Imparable. Allez. Appelez-moi par mon vrai nom : il suffit d'avancer d'un cran.");
        g.reward(id, 60, "Un gardien convaincu");
    } else {
        utter(g, SULKS[usize::from(k) % SULKS.len()]);
    }
}

pub(super) fn mind(g: &mut Game) {
    if let Some((s, age)) = g.scene(Egg::Monolith) {
        // De quelque façon qu'elle finisse, même si son joueur s'en va, elle se reposera après.
        g.eggs.monolith.next = g.now + REST;
        play(g, s, age);
    }
    if g.tick.is_multiple_of(4) {
        shepherd(g);
    }
}

fn play(g: &mut Game, s: super::Scene, age: f32) {
    // Une seule fois, au pas où l'on passe cette seconde.
    let at = |t: f32| age >= t && age - STEP < t;
    match s.step {
        // Un défi éclair commence, et emmène tout le monde ailleurs : on range les poules.
        ..TRIP if g.flash.is_some() => close(g),
        DAWN | MIDNIGHT if age >= SHOW => {
            let here = stone(g);
            let saw: Vec<_> = g.players.iter().filter(|p| p.info.online && p.at.distance(here) < AUDIENCE).map(|p| p.info.id).collect();
            for id in saw {
                g.wink(id, secret::MONOLITH);
            }
            g.stage_egg(Egg::Monolith, OPEN, s.who, here);
        }
        OPEN if age >= GATE => close(g),
        TRIP if age >= RIDE => arrive(g, s.who),
        TRIP.. if beyond_it(g).is_empty() => close(g),
        ROOM if at(2.0) => utter(g, "Bonsoir. La porte est fermée. C'est pour votre confort."),
        ROOM if at(6.5) => chat(g, MYSELF[0]),
        ROOM..ASLEEP if g.now >= g.eggs.monolith.patience => {
            unlock(g, CONVINCED, s.who);
            utter(g, "Bon. Vous ne savez pas quoi dire, et moi non plus. C'est ouvert.");
        }
        ASLEEP.. if age >= LEAVING => beyond_it(g).into_iter().for_each(|id| release(g, id)),
        ASLEEP.. if ajar(s.step, age) > 0.7 => {
            let door = beyond::ROOM + DOOR;
            let out = |p: &&crate::play::Player| {
                p.info.online && beyond::in_room(p.at) && p.at.z > door.z - 0.85 && (p.at.x - door.x).abs() < 0.95
            };
            let gone: Vec<_> = g.players.iter().filter(out).map(|p| p.info.id).collect();
            gone.into_iter().for_each(|id| release(g, id));
        }
        _ => {}
    }
}

fn close(g: &mut Game) {
    g.fold_egg(Egg::Monolith);
    // Ce que l'on a oublié là-bas revient au pied de la pierre.
    let here = stone(g) + vec3(2.6, 0.8, 0.0);
    let left: Vec<_> = g.props.iter().filter(|p| p.there() && p.holder.is_none() && away(p.at)).map(|p| p.id).collect();
    for id in left {
        g.release_at(id, here, Vec3::ZERO, 0.0, None);
    }
    g.eggs.monolith = Monolith { next: g.now + REST, ..Default::default() };
    for id in g.online() {
        drop_doubt(g, id);
    }
}

/// Personne ne reste de l'autre côté sans raison : ni tombé de la dalle, ni oublié là quand la scène s'est arrêtée.
fn shepherd(g: &mut Game) {
    let step = g.scene(Egg::Monolith).map(|s| s.0.step);
    for id in beyond_it(g) {
        let Some(at) = g.player(id).map(|p| p.at) else { continue };
        match step {
            Some(TRIP) if beyond::in_rush(at) => {
                if at.y < RUSH.y - 4.0 || flat(at - RUSH).length() > 6.0 {
                    g.teleport(id, RUSH + Vec3::Y * 0.6, 0.0);
                }
            }
            Some(ROOM..) if beyond::in_room(at) => {}
            _ => release(g, id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(players: u8) -> Game {
        let mut g = Game::new(std::sync::Arc::new(world::Island::new()), 5);
        for k in 0..players {
            g.join(&format!("Test {k}"), Looks::default(), [k; 16]).unwrap();
        }
        g.act(0, Act::Start(15));
        let at = stone(&g) + vec3(1.6, 0.0, 0.0);
        for k in 0..players {
            g.player_mut(k).unwrap().at = at;
        }
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / STEP) as u32 {
            g.step();
        }
    }
    fn step(g: &Game) -> Option<u8> {
        g.scene(Egg::Monolith).map(|s| s.0.step)
    }
    fn put(g: &mut Game, id: PlayerId, at: Vec3) {
        g.player_mut(id).unwrap().at = at;
    }
    fn at(g: &Game, id: PlayerId) -> Vec3 {
        g.player(id).unwrap().at
    }
    const TOUCH: Act = Act::Use(Place::Secret(secret::MONOLITH as u8));
    fn use_(k: u8) -> Act {
        Act::Use(Place::Beyond(k))
    }
    /// Jusque dans la chambre, sans traîner.
    fn inside(g: &mut Game) {
        g.act(0, TOUCH);
        wait(g, SHOW + 0.5);
        g.act(0, TOUCH);
        g.act(0, use_(0));
        assert_eq!(step(g), Some(ROOM));
        assert!(beyond::in_room(at(g, 0)));
    }

    #[test]
    fn the_whole_journey() {
        let mut g = day(2);
        g.act(0, TOUCH);
        assert_eq!(step(&g), Some(DAWN));
        g.act(1, TOUCH);
        wait(&mut g, SHOW + 0.5);
        assert_eq!(step(&g), Some(OPEN));
        // Qui a vu l'aube a trouvé le clin d'œil, même sans entrer.
        assert!((0..2).all(|k| g.player(k).unwrap().info.secrets & (1 << secret::MONOLITH) != 0));
        g.act(0, TOUCH);
        wait(&mut g, 3.0);
        // Le second suit, et ils ne se marchent pas dessus.
        g.act(1, TOUCH);
        assert!(beyond::in_rush(at(&g, 0)) && beyond::in_rush(at(&g, 1)));
        assert!(at(&g, 0).distance(at(&g, 1)) > 0.8);
        wait(&mut g, RIDE);
        assert_eq!(step(&g), Some(ROOM));
        assert!(beyond::in_room(at(&g, 0)) && beyond::in_room(at(&g, 1)));
        assert!(g.state().sane());
    }

    /// Un copain à côté de soi, et l'on entre quand même : on ne le prend pas dans ses bras à la place.
    #[test]
    fn a_friend_at_ones_side_does_not_hide_the_stone() {
        let mut g = day(2);
        let first = |g: &Game| {
            let me = at(g, 0);
            let bodies = |b: BodyId| g.whereabouts(b);
            let (island, places, state) = (&g.island, &g.places, &g.state());
            let view = offers::View { island, places, state, me: 0, at: me, yaw: 0.0, now: g.now, bodies: &bodies };
            offers::offers(&view)[0].act.clone()
        };
        let stone = stone(&g);
        put(&mut g, 0, stone + vec3(1.6, 0.0, 0.0));
        put(&mut g, 1, stone + vec3(1.6, 0.0, 0.9));
        assert_eq!(first(&g), Act::Grab(1));
        g.act(0, TOUCH);
        wait(&mut g, SHOW + 0.5);
        assert_eq!((step(&g), first(&g)), (Some(OPEN), TOUCH));
    }

    #[test]
    fn he_sings_slower_and_slower_then_the_door_gives_way() {
        let mut g = day(1);
        inside(&mut g);
        put(&mut g, 0, beyond::ROOM + beyond::MEMORY - Vec3::Z * 0.9);
        for n in 1..=4 {
            g.act(0, use_(2));
            assert_eq!(step(&g), Some(ROOM + n));
            // Il finit son vers : on ne le débranche pas à la volée.
            g.act(0, use_(2));
            assert_eq!(step(&g), Some(ROOM + n));
            wait(&mut g, 3.5);
        }
        put(&mut g, 0, beyond::ROOM + DOOR - Vec3::Z * 0.4);
        wait(&mut g, 1.0);
        assert!(beyond::in_room(at(&g, 0)), "la porte ne s'ouvre qu'au dernier mot");
        wait(&mut g, 7.0);
        let p = g.player(0).unwrap();
        assert!(p.at.distance(stone(&g)) < 9.0, "revenu près de la pierre, pas en {}", p.at);
        assert_eq!(p.info.fx, Some(Fx::Starry));
        assert_eq!(step(&g), None, "plus personne : rideau");
        // Elle se repose, puis recommence.
        g.act(0, TOUCH);
        assert_eq!(step(&g), None);
    }

    #[test]
    fn he_can_be_convinced_and_only_with_the_right_words() {
        for (n, (_, options, good)) in DOUBTS.iter().enumerate() {
            assert!(options.iter().all(|o| o.chars().count() < 46));
            let mut g = day(1);
            inside(&mut g);
            put(&mut g, 0, beyond::ROOM + DOOR - Vec3::Z * 1.0);
            g.eggs.monolith.asked = n;
            g.act(0, use_(1));
            g.act(0, Act::Answer((good + 1) % 4));
            assert_eq!(step(&g), Some(ROOM));
            wait(&mut g, 1.0);
            g.eggs.monolith.asked = n;
            g.act(0, use_(1));
            g.act(0, Act::Answer(*good));
            assert_eq!(step(&g), Some(CONVINCED));
        }
    }

    #[test]
    fn nobody_is_forgotten_on_the_other_side() {
        // Celui qui a ouvert s'en va : l'autre revient, des étoiles plein les yeux.
        let mut g = day(2);
        g.act(0, TOUCH);
        wait(&mut g, SHOW + 0.5);
        g.act(0, TOUCH);
        g.act(1, TOUCH);
        assert!(beyond::in_rush(at(&g, 1)));
        g.leave(0);
        wait(&mut g, 0.5);
        assert!(step(&g).is_none() && at(&g, 1).distance(stone(&g)) < 9.0, "{}", at(&g, 1));

        // Il se lasse avant nous, puis il ferme. Aucun défi ne vient nous chercher avant.
        let mut g = day(1);
        inside(&mut g);
        wait(&mut g, PATIENCE + 1.0);
        assert_eq!(step(&g), Some(CONVINCED));
        wait(&mut g, LEAVING + 1.0);
        assert!(step(&g).is_none() && !beyond::in_room(at(&g, 0)));

        // La journée finit pendant que l'on est de l'autre côté.
        let mut g = day(1);
        inside(&mut g);
        g.skip();
        assert!(g.fix.scenes.is_empty() && !beyond::in_room(at(&g, 0)));
        g.back_to_lobby();
        wait(&mut g, 1.0);
        assert!(!beyond::in_room(at(&g, 0)));
    }

    #[test]
    fn a_flash_takes_everyone_away_cleanly() {
        // Pendant l'aube : les poules rentrent, et la pierre ne recommence pas avant la fin du défi.
        let mut g = day(2);
        g.act(0, TOUCH);
        wait(&mut g, 5.0);
        g.begin_flash(FlashKind::Snow);
        wait(&mut g, 0.2);
        assert_eq!(step(&g), None);
        g.eggs.monolith.next = 0.0;
        let here = stone(&g) + vec3(1.6, 0.0, 0.0);
        put(&mut g, 0, here);
        g.act(0, TOUCH);
        assert_eq!(step(&g), None);

        // Depuis la chambre : le défi commence sans nous, et le gardien attend toujours sa réponse.
        for kind in [FlashKind::Snow, FlashKind::Lights, FlashKind::Quiz] {
            let mut g = day(2);
            inside(&mut g);
            put(&mut g, 0, beyond::ROOM + DOOR - Vec3::Z * 1.0);
            g.act(0, use_(1));
            g.begin_flash(kind);
            wait(&mut g, 6.0);
            let asked = g.player(0).unwrap().question.as_ref().map(|q| q.topic);
            assert!(step(&g) == Some(ROOM) && away(at(&g, 0)) && matches!(asked, Some(Topic::Keeper(_))));
            assert!(g.flash.is_some() && !away(at(&g, 1)));
        }
    }

    #[test]
    fn nothing_is_lost_on_the_other_side() {
        let mut g = day(2);
        inside(&mut g);
        // Milo est venu aussi, et lit la question quand Nina débranche l'œil.
        put(&mut g, 1, beyond::ROOM + DOOR - Vec3::Z);
        g.act(1, use_(1));
        assert!(g.player(1).unwrap().question.is_some());
        let mine = g.spawn_fleeting(Item::Pumpkin, at(&g, 0), 0.0);
        g.take(0, mine);
        let left = g.spawn_fleeting(Item::Pumpkin, beyond::ROOM + Vec3::Y, 0.0);
        for _ in 0..4 {
            put(&mut g, 0, beyond::ROOM + beyond::MEMORY - Vec3::Z);
            wait(&mut g, 3.5);
            g.act(0, use_(2));
        }
        assert!(step(&g) == Some(ASLEEP) && g.player(1).unwrap().question.is_none());
        wait(&mut g, LEAVING + 1.0);
        let here = stone(&g);
        assert_eq!(g.player(0).unwrap().info.hold, Some(mine));
        assert!(!away(at(&g, 0)) && g.prop(left).unwrap().at.distance(here) < 12.0, "{}", g.prop(left).unwrap().at);
    }

    #[test]
    fn a_slow_line_does_not_bring_anyone_back() {
        let mut g = day(1);
        inside(&mut g);
        // Une seconde durant, il se croit encore au pied de la pierre.
        let was = stone(&g) + vec3(1.6, 0.0, 0.0);
        for _ in 0..40 {
            g.motion(0, Motion { at: was.to_array(), stance: Stance::Stand as u8, ..Default::default() });
            g.step();
        }
        assert!(step(&g) == Some(ROOM) && beyond::in_room(at(&g, 0)));
        // Puis la nouvelle arrive, et il marche dans la chambre.
        let now = beyond::ROOM + ARRIVAL + Vec3::X;
        g.motion(0, Motion { at: now.to_array(), stance: Stance::Stand as u8, ..Default::default() });
        assert!(at(&g, 0).distance(now) < 0.01);
    }

    #[test]
    fn a_challenge_waits_for_the_dawn_to_end() {
        let mut g = day(1);
        g.next_flash = 0.0;
        g.act(0, TOUCH);
        wait(&mut g, SHOW + GATE - 1.0);
        assert!(step(&g) == Some(OPEN) && g.flash.is_none() && g.herald.is_none());
        wait(&mut g, 2.0);
        assert!(step(&g).is_none() && g.herald.is_some());
    }

    #[test]
    fn it_rests_even_when_its_player_leaves() {
        let mut g = day(2);
        g.calm = true;
        g.act(0, TOUCH);
        wait(&mut g, 3.0);
        g.leave(0);
        assert_eq!(step(&g), None);
        g.act(1, TOUCH);
        assert_eq!(step(&g), None, "elle vient à peine de s'arrêter");
        wait(&mut g, REST + 1.0);
        let here = stone(&g) + vec3(1.6, 0.0, 0.0);
        put(&mut g, 1, here);
        g.act(1, TOUCH);
        assert_eq!(step(&g), Some(DAWN));
    }

    #[test]
    fn one_does_not_fall_forever() {
        let mut g = day(1);
        g.act(0, TOUCH);
        wait(&mut g, SHOW + 0.5);
        g.act(0, TOUCH);
        put(&mut g, 0, RUSH - Vec3::Y * 9.0);
        wait(&mut g, 0.3);
        assert!((at(&g, 0) - RUSH).length() < 1.0);
        // Et l'on n'agit de l'autre côté que si l'on y est.
        let mut g = day(1);
        g.act(0, use_(0));
        g.act(0, use_(2));
        g.act(0, use_(200));
        assert_eq!(step(&g), None);
    }
}
