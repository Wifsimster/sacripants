//! Huit joueurs reliés par de vraies connexions chiffrées, sur cette machine et sans Internet.

use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use game::robot::{Ground, Robot};
use game::*;
use net::{Code, Down, EndpointAddr, Link, Profile, Reach, Status};
use world::Island;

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
