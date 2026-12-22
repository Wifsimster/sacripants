//! Remplit une partie de robots, pour l'essayer à plusieurs sans déranger personne :
//! `cargo run --release -p net --example robots -- K7PQ2M 7 120`
//! Le premier mot est le code de la partie, ou un fichier qui le contient ; puis le nombre de robots, et les secondes.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use game::robot::{Ground, Robot};
use game::{Looks, ServerMsg, State};
use net::{Code, Down, Profile, Reach, Status};
use world::Island;

const NAMES: [&str; 7] = ["Capucine", "Anatole", "Zoé", "Gaspard", "Lison", "Marius", "Fantine"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = args.first().expect("le code de la partie, ou un fichier qui le contient");
    let count: usize = args.get(1).map_or(7, |n| n.parse().expect("un nombre de robots"));
    let long = Duration::from_secs(args.get(2).map_or(120, |n| n.parse().expect("des secondes")));
    let start = Instant::now();
    let code = loop {
        let read = std::fs::read_to_string(text).unwrap_or_else(|_| text.clone());
        if let Some(code) = Code::parse(read.trim()) {
            break code;
        }
        assert!(start.elapsed() < long, "code illisible");
        thread::sleep(Duration::from_millis(300));
    };
    let ground = Arc::new(Ground::new(Arc::new(Island::new())));
    let all: Vec<_> = (0..count.min(NAMES.len()))
        .map(|k| {
            let (code, ground) = (code.clone(), ground.clone());
            thread::spawn(move || play(k, code, &ground, long))
        })
        .collect();
    for robot in all {
        robot.join().expect("un robot est tombé en panne");
    }
}

fn play(k: usize, code: Code, ground: &Ground, long: Duration) {
    let i = k as u8;
    let looks = Looks { skin: i % 5, hair: i % 6, hair_color: i % 7, cloth: i + 1, torso: i % 4, ..Looks::default() };
    let mut link = net::join(Profile { name: NAMES[k].into(), looks, token: net::token() }, Reach::World, code);
    let (start, mut robot, mut state) = (Instant::now(), None::<Robot>, None::<State>);
    while start.elapsed() < long {
        while let Some(down) = link.poll() {
            match (down, &mut robot) {
                (Down::Msg(ServerMsg::Welcome { you, .. }), r) => {
                    println!("{} entre", NAMES[k]);
                    *r = Some(Robot::new(you, you.into()));
                }
                (Down::Msg(ServerMsg::State(s)), _) => state = Some(*s),
                (Down::Msg(ServerMsg::Event(e)), Some(r)) => r.hear(&e),
                (Down::Snap(s), Some(r)) => r.see(&s),
                (Down::Status(Status::Lost(why)), _) => return println!("{} s'en va : {why}", NAMES[k]),
                _ => {}
            }
        }
        if let (Some(r), Some(s)) = (&mut robot, &state) {
            let (motion, acts) = r.step(ground, s, 0.05);
            link.motion(motion);
            acts.into_iter().for_each(|a| link.act(a));
        }
        thread::sleep(Duration::from_millis(50));
    }
}
