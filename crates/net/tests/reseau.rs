//! Huit joueurs reliés par de vraies connexions chiffrées, sur cette machine et sans Internet.

use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use game::robot::{Ground, Robot};
use game::*;
use net::{Code, Down, EndpointAddr, Link, Profile, Reach, Slice, Status, Voices};
use world::Island;
use world::glam::{Vec3, vec3};

fn island() -> Arc<Island> {
    static ONE: OnceLock<Arc<Island>> = OnceLock::new();
    ONE.get_or_init(|| Arc::new(Island::new())).clone()
}

fn profile(i: u8) -> Profile {
    Profile { name: format!("Joueur {i}"), looks: Looks { cloth: i, ..Looks::default() }, token: [i + 1; 16] }
}

/// Lit la liaison jusqu'à trouver ce qu'on cherche.
fn expect<T>(link: &mut Link, what: &str, pick: impl Fn(&Down) -> Option<T>) -> T {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        match link.poll() {
            Some(down) => {
                if let Some(t) = pick(&down) {
                    return t;
                }
            }
            None => thread::sleep(Duration::from_millis(5)),
        }
    }
    panic!("jamais reçu : {what}");
}

fn open_host() -> (Link, (EndpointAddr, Code)) {
    let mut link = net::host(profile(0), Reach::Loopback, island());
    let code = expect(&mut link, "code", |d| match d {
        Down::Msg(ServerMsg::Welcome { code, .. }) => Code::parse(code),
        _ => None,
    });
    let addr = expect(&mut link, "ouverture", |d| match d {
        Down::Status(Status::Open { addr, .. }) => Some((**addr).clone()),
        _ => None,
    });
    (link, (addr, code))
}

fn join(i: u8, (addr, code): &(EndpointAddr, Code)) -> Link {
    net::join_addr(profile(i), Reach::Loopback, addr.clone(), code.clone())
}

fn state(d: &Down) -> Option<&State> {
    if let Down::Msg(ServerMsg::State(s)) = d { Some(s) } else { None }
}

fn seat(d: &Down) -> Option<PlayerId> {
    if let Down::Msg(ServerMsg::Welcome { you, .. }) = d { Some(*you) } else { None }
}

/// Un robot au bout d'une liaison. Rend le nombre d'instantanés reçus et le dernier état connu.
fn play(mut link: Link, mut robot: Option<Robot>, ground: Arc<Ground>, long: Duration) -> (u32, Option<State>) {
    let start = Instant::now();
    let (mut last, mut snaps) = (None::<State>, 0);
    while start.elapsed() < long {
        while let Some(down) = link.poll() {
            match (down, &mut robot) {
                (Down::Msg(ServerMsg::Welcome { you, .. }), r) => *r = Some(Robot::new(you, you.into())),
                (Down::Msg(ServerMsg::State(s)), _) => last = Some(*s),
                (Down::Msg(ServerMsg::Event(e)), Some(r)) => r.hear(&e),
                (Down::Snap(s), Some(r)) => {
                    snaps += 1;
                    r.see(&s);
                }
                (Down::Status(Status::Lost(why)), _) => panic!("liaison perdue : {why}"),
                _ => {}
            }
        }
        if let (Some(r), Some(s)) = (&mut robot, &last) {
            let (m, acts) = r.step(&ground, s, 0.05);
            link.motion(m);
            acts.into_iter().for_each(|a| link.act(a));
        }
        thread::sleep(Duration::from_millis(50));
    }
    (snaps, last)
}

#[test]
fn eight_players_share_the_same_day() {
    let (mut host, addr) = open_host();
    let ground = Arc::new(Ground::new(island()));
    let long = Duration::from_secs(20);
    let guests: Vec<_> = (1..8u8)
        .map(|i| {
            let (addr, ground) = (addr.clone(), ground.clone());
            thread::spawn(move || play(join(i, &addr), None, ground, long))
        })
        .collect();
    expect(&mut host, "sept invités", |d| state(d).filter(|s| s.players.len() == 8).map(|_| ()));
    host.act(Act::Start(12));
    let (snaps, mine) = play(host, Some(Robot::new(0, 99)), ground, long);
    let mine = mine.expect("l'hôte voit sa propre partie");
    println!("hôte : {snaps} instantanés");
    assert!(snaps > 250 && matches!(mine.stage, Stage::Day { minutes: 12 }));
    for g in guests {
        let (snaps, last) = g.join().unwrap();
        let last = last.expect("un état");
        println!("{snaps} instantanés, {} points en tout", last.players.iter().map(|p| p.score).sum::<u32>());
        assert!(snaps > 200 && last.players.len() == 8 && matches!(last.stage, Stage::Day { .. }));
        assert_eq!(last.fixtures.address, mine.fixtures.address);
    }
}

#[test]
fn one_finds_ones_place_again_and_learns_that_the_host_left() {
    let (mut host, addr) = open_host();
    let mut guest = join(1, &addr);
    let first = expect(&mut guest, "accueil", seat);
    host.act(Act::Start(12));
    expect(&mut guest, "début", |d| state(d).filter(|s| s.stage != Stage::Lobby).map(|_| ()));
    drop(guest);
    expect(&mut host, "départ", |d| state(d).filter(|s| s.players.iter().any(|p| !p.online)).map(|_| ()));
    let mut guest = join(1, &addr);
    assert_eq!(expect(&mut guest, "retour", seat), first);
    drop(host);
    expect(&mut guest, "fermeture", |d| matches!(d, Down::Msg(ServerMsg::Refused(Refusal::HostLeft))).then_some(()));
}

#[test]
fn one_comes_back_from_a_cut_dressed_as_one_left() {
    let (mut host, addr) = open_host();
    let mut guest = join(1, &addr);
    let me = expect(&mut guest, "accueil", seat);
    let hat = |want: Option<Hat>| move |d: &Down| state(d).filter(|s| s.player(me).is_some_and(|p| p.looks.hat == want)).map(|_| ());
    host.act(Act::Start(12));
    expect(&mut host, "début", |d| state(d).filter(|s| s.stage != Stage::Lobby).map(|_| ()));
    guest.act(Act::Looks("Joueur 1".into(), Looks { hat: Some(Hat::Tv), ..profile(1).looks }));
    expect(&mut host, "chapeau", hat(Some(Hat::Tv)));
    // La même installation frappe à la porte, tête nue : l'hôte coupe la première connexion, qui revient toute seule.
    let mut twin = join(1, &addr);
    assert_eq!(expect(&mut twin, "jumeau", seat), me);
    expect(&mut host, "tête nue", hat(None));
    drop(twin);
    assert_eq!(expect(&mut guest, "retour", seat), me);
    expect(&mut host, "chapeau retrouvé", hat(Some(Hat::Tv)));
}

#[test]
fn the_ninth_is_refused_and_nobody_steals_the_first_seat() {
    let (mut host, addr) = open_host();
    // Quelqu'un présente le jeton de l'hôte : il est reçu, mais à une autre place.
    let mut thief = join(0, &addr);
    assert_ne!(expect(&mut thief, "accueil", seat), 0);
    // Et n'a pas le droit de donner le départ.
    thief.act(Act::Start(12));
    let _guests: Vec<Link> = (2..8).map(|i| join(i, &addr)).collect();
    let stage = expect(&mut host, "partie complète", |d| state(d).filter(|s| s.players.len() == 8).map(|s| s.stage.clone()));
    assert_eq!(stage, Stage::Lobby);
    let mut extra = join(8, &addr);
    let refusal = |d: &Down| if let Down::Msg(ServerMsg::Refused(r)) = d { Some(*r) } else { None };
    assert_eq!(expect(&mut extra, "refus", refusal), Refusal::Full);
}

#[test]
fn knowing_the_address_is_not_enough() {
    let (mut host, (addr, code)) = open_host();
    let wrong = Code::parse(if code.as_str() == "ABC234" { "ABC235" } else { "ABC234" }).unwrap();
    let mut spy = net::join_addr(profile(1), Reach::Loopback, addr.clone(), wrong);
    expect(&mut spy, "refus", |d| match d {
        Down::Msg(m) => panic!("l'hôte a répondu : {m:?}"),
        Down::Status(Status::Lost(_)) => Some(()),
        _ => None,
    });
    // Rien n'a bougé dans la partie, et un ami entre toujours.
    let mut friend = join(2, &(addr, code));
    expect(&mut friend, "accueil", seat);
    let names = expect(&mut host, "deux joueurs", |d| state(d).filter(|s| s.players.len() > 1).map(|s| s.players.len()));
    assert_eq!(names, 2);
}

#[test]
fn silent_strangers_do_not_block_the_door() {
    use iroh::{Endpoint, RelayMode, endpoint::presets};
    let (_host, (addr, code)) = open_host();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let to = addr.clone();
    // Ils frappent, n'ont pas le code, et ne disent rien.
    let _strangers = rt.block_on(async move {
        let stranger = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let mut held = vec![];
        for _ in 0..20 {
            held.push(stranger.connect(to.clone(), b"sacripants").await.unwrap());
        }
        (stranger, held)
    });
    expect(&mut join(1, &(addr, code)), "accueil", seat);
}

/// Tient chacun à sa place, l'hôte à la première, jusqu'à ce que celui-ci les y voie.
fn place<const N: usize>(host: &mut Link, me: Vec3, at: [(&Link, PlayerId, Vec3); N]) {
    // Ce qui attend d'être lu date d'avant : qui revient n'est plus là où on l'avait laissé.
    while host.poll().is_some() {}
    let stand = |link: &Link, at: Vec3| link.motion(Motion { at: at.to_array(), ..Motion::default() });
    let (mut there, start) = ([false; N], Instant::now());
    while start.elapsed() < Duration::from_secs(20) {
        stand(host, me);
        at.iter().for_each(|(link, _, at)| stand(link, *at));
        thread::sleep(Duration::from_millis(20));
        while let Some(d) = host.poll() {
            let Down::Snap(s) = d else { continue };
            for (there, (_, id, at)) in there.iter_mut().zip(&at) {
                *there |= s.poses.iter().any(|p| p.id == *id as BodyId && p.at().distance(*at) < 0.5);
            }
        }
        if there == [true; N] {
            return;
        }
    }
    panic!("chacun à sa place : {there:?}");
}

/// Parle jusqu'à ce que tous ceux qui le doivent aient entendu vingt trames, et rend ce que chacun a entendu. Une machine à
/// la peine y met le temps qu'il lui faut ; personne à attendre : une seconde de paroles suffit.
fn chatter<const N: usize>(from: &Link, who: PlayerId, nth: &mut u16, size: usize, ears: [(&Link, bool); N]) -> [usize; N] {
    let mouth = from.mouth();
    listen(who, nth, size, ears.map(|e| (e.0.voices(), e.1)), |v| mouth.say(v))
}

/// La même chose, de la platine à l'autoradio.
fn sing<const N: usize>(from: &Link, who: PlayerId, nth: &mut u16, size: usize, ears: [(&Link, bool); N]) -> [usize; N] {
    let mouth = from.mouth();
    listen(who, nth, size, ears.map(|e| (e.0.tunes(), e.1)), |v| mouth.sing(v))
}

/// Écoute ce qui était déjà en route, jusqu'à ce que plus rien ne vienne : une demi-seconde de repos d'affilée chez tous.
fn drain<const N: usize>(who: PlayerId, ears: [&Link; N]) {
    let (start, mut rests) = (Instant::now(), 0);
    while rests < 25 {
        assert!(start.elapsed() < Duration::from_secs(20), "cela ne s'arrête pas");
        thread::sleep(Duration::from_millis(20));
        let calm = ears.map(|e| matches!(e.tunes().pop(who), Some(Slice::Rest)));
        rests = if calm == [true; N] { rests + 1 } else { 0 };
    }
}

fn listen<const N: usize>(who: PlayerId, nth: &mut u16, size: usize, ears: [(Voices, bool); N], send: impl Fn(Voice)) -> [usize; N] {
    let start = Instant::now();
    let mut heard = [0; N];
    for k in 0.. {
        send(Voice { nth: *nth, sound: vec![k as u8; size] });
        *nth += 1;
        thread::sleep(Duration::from_millis(20));
        for (n, (v, _)) in heard.iter_mut().zip(&ears) {
            *n += matches!(v.pop(who), Some(Slice::Sound(s)) if s.len() == size) as usize;
        }
        let done = heard.iter().zip(&ears).all(|(n, e)| !e.1 || *n >= 20);
        if k >= 50 && done || start.elapsed() > Duration::from_secs(20) {
            break;
        }
    }
    heard
}

#[test]
fn voices_reach_the_neighbours_and_nobody_else() {
    let (mut host, addr) = open_host();
    let mut near = join(1, &addr);
    let mut far = join(2, &addr);
    let ids = [expect(&mut near, "accueil", seat), expect(&mut far, "accueil", seat)];
    let spot = |x: f32| vec3(x, 5.0, 40.0);
    place(&mut host, spot(0.0), [(&near, ids[0], spot(6.0)), (&far, ids[1], spot(60.0))]);
    let (mut from_near, mut from_host) = (0, 0);
    let [h, f] = chatter(&near, ids[0], &mut from_near, 60, [(&host, true), (&far, false)]);
    assert!(h >= 20 && f == 0, "l'hôte en entend {h}, le lointain {f}");
    let [n, f] = chatter(&host, 0, &mut from_host, 60, [(&near, true), (&far, false)]);
    assert!(n >= 20 && f == 0, "l'invité en entend {n}, le lointain {f}");

    // Il s'approche, et l'invité lui parle en passant par l'hôte.
    place(&mut host, spot(0.0), [(&near, ids[0], spot(6.0)), (&far, ids[1], spot(14.0))]);
    let [h, f] = chatter(&near, ids[0], &mut from_near, 60, [(&host, true), (&far, true)]);
    assert!(h >= 20 && f >= 20, "à portée : {h} et {f}");
    // Une trame trop grosse n'est relayée à personne, et ne coupe rien.
    assert_eq!(chatter(&near, ids[0], &mut from_near, 400, [(&host, false), (&far, false)]), [0, 0]);
    // Parti, puis revenu à la même place : sa numérotation repart de zéro.
    drop(near);
    let mut near = join(1, &addr);
    assert_eq!(expect(&mut near, "retour", seat), ids[0]);
    place(&mut host, spot(0.0), [(&near, ids[0], spot(6.0)), (&far, ids[1], spot(14.0))]);
    let [h, f] = chatter(&near, ids[0], &mut 0, 60, [(&host, true), (&far, true)]);
    assert!(h >= 20 && f >= 20, "de retour : {h} et {f}");
}

/// Un morceau va de la platine à ceux qui entendent l'autoradio, et l'on ne passe rien à la place de qui la tient.
#[test]
fn a_song_comes_from_the_deck_and_reaches_those_around_the_boombox() {
    let (mut host, addr) = open_host();
    let mut near = join(1, &addr);
    let mut far = join(2, &addr);
    let ids = [expect(&mut near, "accueil", seat), expect(&mut far, "accueil", seat)];
    let radio = expect(&mut host, "l'autoradio", |d| state(d)?.props.iter().find(|p| p.item == Item::Boombox).map(|p| p.id));
    let at = expect(&mut host, "sa place", |d| match d {
        Down::Snap(s) => s.poses.iter().find(|p| p.id == radio).map(|p| p.at()),
        _ => None,
    });
    let spot = |x: f32| at + Vec3::X * x;
    let holds = |who: Option<PlayerId>| move |d: &Down| state(d).filter(|s| s.fixtures.deck.as_ref().map(|d| d.who) == who).map(|_| ());
    place(&mut host, spot(1.0), [(&near, ids[0], spot(-1.0)), (&far, ids[1], spot(radio::FAR + 10.0))]);
    let (mut from_near, mut from_host) = (0, 0);
    assert_eq!(sing(&near, ids[0], &mut from_near, 160, [(&host, false), (&far, false)]), [0, 0], "il ne tient pas la platine");

    // L'invité la prend : l'hôte l'entend, le lointain non, et personne ne prend sa musique pour sa voix.
    near.act(Act::Spin(radio, "La mienne".into()));
    expect(&mut host, "la platine de l'invité", holds(Some(ids[0])));
    let [h, f] = sing(&near, ids[0], &mut from_near, 160, [(&host, true), (&far, false)]);
    assert!(h >= 20 && f == 0, "l'hôte en entend {h}, le lointain {f}");
    assert!(!host.voices().talks(ids[0]));
    assert_eq!(sing(&near, ids[0], &mut from_near, 400, [(&host, false)]), [0], "une trame trop grosse ne passe pas");

    // L'hôte la lui prend ; de plus près, le lointain l'entend aussi. L'ancien a beau continuer, on ne l'entend plus.
    place(&mut host, spot(1.0), [(&near, ids[0], spot(-1.0)), (&far, ids[1], spot(40.0))]);
    host.act(Act::Spin(radio, "La sienne".into()));
    expect(&mut near, "la platine de l'hôte", holds(Some(0)));
    let [n, f] = sing(&host, 0, &mut from_host, 160, [(&near, true), (&far, true)]);
    assert!(n >= 20 && f >= 20, "à portée : {n} et {f}");
    drain(ids[0], [&host, &far]);
    assert_eq!(sing(&near, ids[0], &mut from_near, 160, [(&host, false), (&far, false)]), [0, 0]);

    near.act(Act::Tune(radio, 0));
    expect(&mut far, "le silence", holds(None));
    drain(0, [&near, &far]);
    assert_eq!(sing(&host, 0, &mut from_host, 160, [(&near, false), (&far, false)]), [0, 0], "éteint pour tout le monde");
}

#[test]
fn an_open_mouth_does_not_keep_the_party() {
    let (mut host, addr) = open_host();
    let mut guest = join(1, &addr);
    expect(&mut guest, "accueil", seat);
    expect(&mut host, "arrivée", |d| state(d).filter(|s| s.players.len() == 2).map(|_| ()));
    let mouth = guest.mouth();
    drop(guest);
    expect(&mut host, "départ", |d| state(d).filter(|s| s.players.len() == 1).map(|_| ()));
    mouth.say(Voice { nth: 0, sound: vec![1; 60] });
}

#[test]
fn a_flood_is_shown_out() {
    let (mut host, addr) = open_host();
    let mut guest = join(1, &addr);
    expect(&mut guest, "accueil", seat);
    expect(&mut host, "arrivée", |d| state(d).filter(|s| s.players.len() == 2).map(|_| ()));
    let (mouth, start) = (guest.mouth(), Instant::now());
    let out = loop {
        (0..500).for_each(|_| mouth.say(Voice { nth: 0, sound: vec![1; 60] }));
        thread::sleep(Duration::from_millis(5));
        let gone = std::iter::from_fn(|| host.poll()).any(|d| state(&d).is_some_and(|s| s.players.len() == 1));
        if gone || start.elapsed() > Duration::from_secs(20) {
            break gone;
        }
    };
    assert!(out, "il inonde l'hôte depuis vingt secondes, et il est encore là");
}

/// On reconnaît quelqu'un quand il revient, même sous un autre nom ; rien de ce qui circule ne vient de son jeton.
#[test]
fn one_is_known_again_under_another_name() {
    let (mut host, addr) = open_host();
    let mut guest = join(1, &addr);
    let me = expect(&mut guest, "accueil", seat);
    let tag = |s: &State, name: &str| s.players.iter().find(|p| p.name == name).map(|p| (p.id, p.tag));
    let first = expect(&mut host, "arrivée", |d| tag(state(d)?, "Joueur 1"));
    assert_eq!(first.0, me);
    drop(guest);
    expect(&mut host, "départ", |d| state(d).filter(|s| s.players.len() == 1).map(|_| ()));
    // Un autre prend sa place, et il en trouve une nouvelle.
    let mut other = join(2, &addr);
    assert_eq!(expect(&mut other, "accueil", seat), me);
    let mut back = net::join_addr(Profile { name: "Personne".into(), ..profile(1) }, Reach::Loopback, addr.0.clone(), addr.1.clone());
    let seat = expect(&mut back, "retour", seat);
    assert_ne!(seat, me);
    let (them, again) = expect(&mut host, "retour", |d| state(d).and_then(|s| Some((tag(s, "Joueur 2")?, tag(s, "Personne")?))));
    assert_eq!(again, (seat, first.1));
    assert_ne!(them.1, first.1);
    assert!(![1u8, 2].iter().any(|t| u64::from_le_bytes([t + 1; 8]) == first.1));
}
