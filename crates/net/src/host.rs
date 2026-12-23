//! L'hôte : fait tourner la partie et relie les joueurs.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use game::talk::{MAX_MUSIC, MUSIC_RATE, VOICE_RATE};
use game::{Act, Aired, ClientMsg, Game, Hurried, Looks, Motion, PlayerId, Refusal, STEP, ServerMsg, To, VERSION, Voice, decode, encode};
use iroh::{
    Endpoint,
    endpoint::{Connection, RecvStream, SendStream, VarInt},
};
use tokio::{
    sync::{Semaphore, mpsc},
    task::AbortHandle,
    time::{MissedTickBehavior, interval, sleep, timeout},
};

use world::Island;

use crate::{ALPN, Code, Down, Profile, Reach, Status, Up, Wire, open, open_quiet, throwaway, wire};

/// Un joueur n'envoie que de courts messages : inutile d'accepter davantage.
const MAX_MESSAGE: usize = 4 * 1024;
/// Messages, et positions, acceptés par seconde et par joueur.
const MAX_RATE: u32 = 150;
/// Un datagramme plus long n'est pas des nôtres : une position en prend une trentaine, une trame de voix cent soixante-dix,
/// une de musique deux cent cinquante.
const MAX_HURRIED: usize = 256;
/// Datagrammes par seconde au-delà desquels on raccroche. Le jeu en envoie cent vingt, et un réseau qui se débouche en
/// livre trois ou quatre cents d'un coup : mille, c'est quelqu'un qui le fait exprès.
const FLOOD: u32 = 1000;
/// Trames en attente avant de juger qu'un joueur ne suit plus.
const BACKLOG: usize = 512;
/// Présentations simultanées, puis connexions ouvertes : sept invités, et de quoi en voir revenir quelques-uns.
const HANDSHAKES: usize = 16;
const GUESTS: usize = 14;
/// Qui ne lit plus rien pendant ce temps est débranché.
const PATIENCE: Duration = Duration::from_secs(10);

type Frame = Arc<Vec<u8>>;

/// Ce que les tâches réseau racontent à la boucle de jeu.
enum Net {
    Opened { world: bool, endpoint: Endpoint },
    Unreachable,
    Hello { serial: u64, name: String, looks: Looks, conn: Connection, out: mpsc::Sender<Frame> },
    Act(u64, Act),
    Motion(u64, Motion),
    Voice(u64, Voice),
    Music(u64, Voice),
    Gone(u64),
}

struct Peer {
    id: PlayerId,
    conn: Connection,
    out: mpsc::Sender<Frame>,
}

pub async fn run(profile: Profile, reach: Reach, island: Arc<Island>, mut link: Wire) {
    link.status(Status::Opening);
    let code = Code::random();
    let mut game = Game::new(island, rand::random());
    // Personne ne peut prendre la place de l'hôte : son jeton ne ressemble à celui d'aucune connexion.
    let me = game.join(&profile.name, profile.looks, rand::random()).expect("la partie est vide");
    link.tell(Down::Msg(ServerMsg::Welcome { you: me, code: code.as_str().into() }));

    let (net_tx, mut net) = mpsc::channel::<Net>(1024);
    if matches!(reach, Reach::Nowhere) {
        link.status(Status::Alone);
    } else {
        tokio::spawn(listen(reach, code.clone(), net_tx.clone()));
    }
    let mut endpoint: Option<Endpoint> = None;
    let mut peers: HashMap<u64, Peer> = HashMap::new();
    let mut ticker = interval(Duration::from_secs_f32(STEP));
    // L'horloge de Windows avance par à-coups : on rattrape, sinon la journée dure plus longtemps que prévu.
    ticker.set_missed_tick_behavior(MissedTickBehavior::Burst);
    let mut beat = 0u32;

    loop {
        tokio::select! {
            up = link.up.recv() => match up {
                Some(Up::Act(act)) => game.act(me, act),
                Some(Up::Motion(m)) => game.motion(me, m),
                Some(Up::Voice(v)) => pass_on((&game.ears(me), me), &peers, &link, Aired::Voice(me, v)),
                Some(Up::Music(v)) => pass_on((&game.air(me), me), &peers, &link, Aired::Music(me, v)),
                None => break,
            },
            Some(event) = net.recv() => match event {
                Net::Opened { world, endpoint: ep } => {
                    link.status(Status::Open { world, addr: Box::new(ep.addr()) });
                    endpoint = Some(ep);
                }
                Net::Unreachable => link.status(Status::Alone),
                Net::Hello { serial, name, looks, conn, out } => {
                    // L'identité est celle de la connexion chiffrée : elle ne se vole pas en écoutant.
                    let token = *conn.remote_id().as_bytes().first_chunk().expect("32 octets");
                    match game.join(&name, looks, token) {
                        Ok(id) => {
                            // La même installation revient : son ancienne connexion n'a plus lieu d'être.
                            peers.retain(|_, p| p.id != id);
                            let hello = [ServerMsg::Welcome { you: id, code: code.as_str().into() }, ServerMsg::State(Box::new(game.state()))];
                            for msg in hello {
                                let _ = out.try_send(frame(&msg));
                            }
                            peers.insert(serial, Peer { id, conn, out });
                            // Tout le monde sait qui a pris cette place avant d'en entendre un seul mot.
                            if let Some(state) = game.news() {
                                tell_all(&mut game, me, &mut peers, &link, To::All, ServerMsg::State(Box::new(state)));
                            }
                        }
                        Err(refusal) => drop(out.try_send(frame(&ServerMsg::Refused(refusal)))),
                    }
                }
                Net::Act(serial, act) => {
                    if let Some(p) = peers.get(&serial) {
                        game.act(p.id, act);
                    }
                }
                Net::Motion(serial, m) => {
                    if let Some(p) = peers.get(&serial) {
                        game.motion(p.id, m);
                    }
                }
                Net::Voice(serial, v) => {
                    if let Some(p) = peers.get(&serial) {
                        pass_on((&game.ears(p.id), me), &peers, &link, Aired::Voice(p.id, v));
                    }
                }
                Net::Music(serial, v) => {
                    // Qui ne tient pas la platine n'a personne à qui l'envoyer.
                    if let Some(p) = peers.get(&serial) {
                        pass_on((&game.air(p.id), me), &peers, &link, Aired::Music(p.id, v));
                    }
                }
                Net::Gone(serial) => {
                    if let Some(p) = peers.remove(&serial) {
                        game.leave(p.id);
                    }
                }
            },
            due = ticker.tick() => {
                // Sauf après une vraie absence, une mise en veille par exemple.
                if due.elapsed() > Duration::from_secs(1) {
                    ticker.reset();
                }
                game.step();
                beat = beat.wrapping_add(1);
                if beat % 2 == 0 {
                    for snap in game.snaps() {
                        let aired = Aired::Snap(snap);
                        let bytes = bytes::Bytes::from(encode(&aired));
                        for p in peers.values() {
                            // Une position perdue sera remplacée par la suivante.
                            let _ = p.conn.send_datagram(bytes.clone());
                        }
                        if let Aired::Snap(snap) = aired {
                            link.tell(Down::Snap(snap));
                        }
                    }
                }
                if beat % 4 == 0 && let Some(state) = game.news() {
                    tell_all(&mut game, me, &mut peers, &link, To::All, ServerMsg::State(Box::new(state)));
                }
            }
        }
        // Une réponse ne doit pas attendre le pas suivant.
        for (to, event) in game.drain() {
            tell_all(&mut game, me, &mut peers, &link, to, ServerMsg::Event(event));
        }
    }

    let bye = frame(&ServerMsg::Refused(Refusal::HostLeft));
    for p in peers.values() {
        let _ = p.out.try_send(bye.clone());
    }
    drop(peers);
    if let Some(ep) = endpoint {
        // Le temps que l'au revoir parte.
        sleep(Duration::from_millis(400)).await;
        let _ = timeout(Duration::from_secs(1), ep.close()).await;
    }
}

fn frame(msg: &ServerMsg) -> Frame {
    Arc::new(encode(msg))
}

/// Fait passer la voix de quelqu'un, ou sa musique, à ceux qui sont assez près. Les autres n'en reçoivent rien du tout.
fn pass_on((ears, me): (&[PlayerId], PlayerId), peers: &HashMap<u64, Peer>, link: &Wire, aired: Aired) {
    let bytes = bytes::Bytes::from(encode(&aired));
    for p in peers.values().filter(|p| ears.contains(&p.id)) {
        // Une trame perdue ne se renvoie pas : elle arriverait trop tard.
        let _ = p.conn.send_datagram(bytes.clone());
    }
    match aired {
        Aired::Voice(who, v) if ears.contains(&me) => link.voices.push(who, v),
        Aired::Music(who, v) if ears.contains(&me) => link.tunes.push(who, v),
        _ => {}
    }
}

/// Donne un message à qui de droit. Qui ne suit plus est débranché : il se raccrochera tout seul.
fn tell_all(game: &mut Game, me: PlayerId, peers: &mut HashMap<u64, Peer>, link: &Wire, to: To, msg: ServerMsg) {
    let is_for = |id: PlayerId| to == To::All || to == To::One(id);
    if peers.values().any(|p| is_for(p.id)) {
        let frame = frame(&msg);
        peers.retain(|_, p| {
            let slow = is_for(p.id) && p.out.try_send(frame.clone()).is_err();
            if slow {
                p.conn.close(VarInt::from_u32(2), b"trop lent");
                game.leave(p.id);
            }
            !slow
        });
    }
    if is_for(me) {
        link.tell(Down::Msg(msg));
    }
}

/// Ouvre l'accès réseau, vérifie qu'il fonctionne, puis accueille les joueurs.
async fn listen(reach: Reach, code: Code, net: mpsc::Sender<Net>) {
    let keys = tokio::task::spawn_blocking(move || code.keys()).await.expect("dérivation du code");
    let endpoint = match open(&reach, keys.secret).await {
        Ok(ep) => ep,
        Err(e) => {
            tracing::warn!("accès réseau impossible : {e:#}");
            let _ = net.send(Net::Unreachable).await;
            return;
        }
    };
    tokio::spawn(greet(endpoint.clone(), keys.pass, net.clone()));
    let world = match reach {
        Reach::Loopback => true,
        _ => timeout(Duration::from_secs(15), endpoint.online()).await.is_ok() && probe(&reach, &endpoint).await,
    };
    let _ = net.send(Net::Opened { world, endpoint }).await;
}

/// Se cherche soi-même comme le ferait un ami : le code n'est montré que s'il marche.
async fn probe(reach: &Reach, endpoint: &Endpoint) -> bool {
    let target = endpoint.id();
    for _ in 0..5 {
        let attempt = async {
            let probe = open_quiet(reach, throwaway()).await?;
            let found = probe.connect(target, ALPN).await;
            if let Ok(conn) = &found {
                conn.close(VarInt::from_u32(0), b"essai");
            }
            probe.close().await;
            found.map(drop).map_err(anyhow::Error::from)
        };
        match timeout(Duration::from_secs(8), attempt).await {
            Ok(Ok(())) => return true,
            Ok(Err(e)) => tracing::debug!("pas encore joignable : {e:#}"),
            Err(_) => tracing::debug!("pas encore joignable : délai dépassé"),
        }
        sleep(Duration::from_secs(1)).await;
    }
    false
}

/// Ceux qui frappent à la porte sans s'être encore présentés, du plus ancien au plus récent.
#[derive(Clone, Default)]
struct Porch(Arc<Mutex<VecDeque<(u64, AbortHandle)>>>);

impl Porch {
    /// S'il y a trop de monde, le plus ancien est congédié : un curieux qui se tait ne bloque pas les amis.
    fn knock(&self, serial: u64, visit: impl Future<Output = ()> + Send + 'static) {
        let mut waiting = self.0.lock().expect("jamais empoisonné");
        // Le verrou retient la visite : elle ne peut pas repartir avant d'être inscrite.
        waiting.push_back((serial, tokio::spawn(visit).abort_handle()));
        if waiting.len() > HANDSHAKES
            && let Some((_, oldest)) = waiting.pop_front()
        {
            oldest.abort();
        }
    }
    fn leave(&self, serial: u64) {
        self.0.lock().expect("jamais empoisonné").retain(|w| w.0 != serial);
    }
}

async fn greet(endpoint: Endpoint, pass: [u8; 16], net: mpsc::Sender<Net>) {
    let (porch, seats) = (Porch::default(), Arc::new(Semaphore::new(GUESTS)));
    let mut serial = 0u64;
    while let Some(incoming) = endpoint.accept().await {
        serial += 1;
        let (net, seats, door) = (net.clone(), seats.clone(), porch.clone());
        porch.knock(serial, async move {
            let hello = async {
                let conn = incoming.await?;
                let (out, input) = conn.accept_bi().await?;
                anyhow::Ok((conn, out, input))
            };
            let Ok(Ok((conn, out, input))) = timeout(Duration::from_secs(10), hello).await else { return door.leave(serial) };
            if let Err(e) = serve(serial, conn, (out, input), pass, (&door, seats), &net).await {
                tracing::debug!("joueur {serial} : {e:#}");
            }
            door.leave(serial);
            let _ = net.send(Net::Gone(serial)).await;
        });
    }
}

/// Vie d'une connexion : présentation, puis messages dans les deux sens.
async fn serve(
    serial: u64,
    conn: Connection,
    (out, mut input): (SendStream, RecvStream),
    pass: [u8; 16],
    (porch, seats): (&Porch, Arc<Semaphore>),
    net: &mpsc::Sender<Net>,
) -> Result<()> {
    let first = timeout(Duration::from_secs(5), wire::read(&mut input, MAX_MESSAGE)).await??;
    let (tx, rx) = mpsc::channel::<Frame>(BACKLOG);
    let writer = tokio::spawn(write_all(conn.clone(), out, rx));
    // Cette place est tenue jusqu'à la fin de la connexion ; il faut le code pour l'occuper.
    let _seat = match decode::<ClientMsg>(&first) {
        // Quelqu'un a trouvé l'adresse sans connaître le code : on ne lui dit même pas bonjour.
        Some(ClientMsg::Hello { version: VERSION, pass: given, .. }) if given != pass => {
            conn.close(VarInt::from_u32(1), b"code");
            bail!("code inconnu");
        }
        Some(ClientMsg::Hello { version: VERSION, name, looks, .. }) => {
            let seat = seats.try_acquire_owned()?;
            porch.leave(serial);
            net.send(Net::Hello { serial, name, looks, conn: conn.clone(), out: tx }).await?;
            seat
        }
        // Un premier message illisible vient d'une autre version du jeu.
        _ => {
            tx.send(frame(&ServerMsg::Refused(Refusal::Version))).await?;
            drop(tx);
            writer.await?;
            bail!("version différente");
        }
    };

    let positions = {
        let (conn, net) = (conn.clone(), net.clone());
        tokio::spawn(async move {
            let mut gate = Gate::default();
            while let Ok(bytes) = conn.read_datagram().await {
                let what = match gate.sift(&bytes) {
                    Sifted::Keep(Hurried::Motion(m)) => Net::Motion(serial, m),
                    Sifted::Keep(Hurried::Voice(v)) => Net::Voice(serial, v),
                    Sifted::Keep(Hurried::Music(v)) => Net::Music(serial, v),
                    Sifted::Drop => continue,
                    Sifted::Flood => {
                        tracing::warn!("joueur {serial} : débranché, il envoie n'importe quoi");
                        return conn.close(VarInt::from_u32(3), b"trop de messages");
                    }
                };
                if net.send(what).await.is_err() {
                    break;
                }
            }
        })
    };
    let result = listen_to(serial, &mut input, net).await;
    positions.abort();
    conn.close(VarInt::from_u32(0), b"au revoir");
    result
}

async fn listen_to(serial: u64, input: &mut RecvStream, net: &mpsc::Sender<Net>) -> Result<()> {
    let mut pace = Pace::new(MAX_RATE);
    loop {
        let bytes = wire::read(input, MAX_MESSAGE).await?;
        let Some(ClientMsg::Act(act)) = decode(&bytes) else { bail!("message illisible") };
        if !pace.allows() {
            bail!("trop de messages");
        }
        net.send(Net::Act(serial, act)).await?;
    }
}

async fn write_all(conn: Connection, mut out: SendStream, mut rx: mpsc::Receiver<Frame>) {
    while let Some(frame) = rx.recv().await {
        if !matches!(timeout(PATIENCE, wire::write(&mut out, &frame)).await, Ok(Ok(()))) {
            return conn.close(VarInt::from_u32(2), b"trop lent");
        }
    }
    // Plus rien à dire : on attend que le dernier message soit lu avant de raccrocher.
    let _ = out.finish();
    let _ = timeout(Duration::from_secs(1), out.stopped()).await;
    conn.close(VarInt::from_u32(0), b"au revoir");
}

/// Ce que l'on fait d'un datagramme.
#[derive(PartialEq, Debug)]
enum Sifted {
    Keep(Hurried),
    Drop,
    /// Il y en a tant que l'on raccroche.
    Flood,
}

/// Trie ce qui arrive en vrac d'un invité. Il compte avant de lire : un déluge ne coûte que de le compter.
struct Gate {
    all: Pace,
    motion: Pace,
    voice: Pace,
    music: Pace,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            all: Pace::new(MAX_RATE + VOICE_RATE + MUSIC_RATE),
            motion: Pace::new(MAX_RATE),
            voice: Pace::new(VOICE_RATE),
            music: Pace::new(MUSIC_RATE),
        }
    }
}

impl Gate {
    fn sift(&mut self, bytes: &[u8]) -> Sifted {
        let fine = self.all.allows();
        if self.all.count > FLOOD {
            return Sifted::Flood;
        }
        if !fine || bytes.len() > MAX_HURRIED {
            return Sifted::Drop;
        }
        match decode(bytes) {
            Some(Hurried::Motion(m)) if self.motion.allows() => Sifted::Keep(Hurried::Motion(m)),
            Some(Hurried::Voice(v)) if v.sane() && self.voice.allows() => Sifted::Keep(Hurried::Voice(v)),
            Some(Hurried::Music(v)) if v.sound.len() <= MAX_MUSIC && self.music.allows() => Sifted::Keep(Hurried::Music(v)),
            _ => Sifted::Drop,
        }
    }
}

/// Compte les messages, seconde par seconde.
struct Pace {
    since: Instant,
    count: u32,
    most: u32,
}

impl Pace {
    fn new(most: u32) -> Self {
        Pace { since: Instant::now(), count: 0, most }
    }

    fn allows(&mut self) -> bool {
        if self.since.elapsed() > Duration::from_secs(1) {
            *self = Pace::new(self.most);
        }
        self.count += 1;
        self.count <= self.most
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une horloge à nous : la seconde ne finit que lorsqu'on le dit, même sur une machine à la peine.
    fn hold(p: &mut Pace) {
        p.since = Instant::now() + Duration::from_secs(3600);
    }

    fn gate() -> Gate {
        let mut g = Gate::default();
        [&mut g.all, &mut g.motion, &mut g.voice, &mut g.music].into_iter().for_each(hold);
        g
    }

    fn voice(size: usize) -> Vec<u8> {
        encode(&Hurried::Voice(Voice { nth: 1, sound: vec![7; size] }))
    }

    fn music(size: usize) -> Vec<u8> {
        encode(&Hurried::Music(Voice { nth: 65_535, sound: vec![7; size] }))
    }

    /// Chacun son compte : la musique ne prend pas la place d'une voix, ni une voix celle de la musique.
    #[test]
    fn a_flood_of_music_leaves_the_voices_alone() {
        let mut g = gate();
        let kept = (0..200).filter(|_| matches!(g.sift(&music(160)), Sifted::Keep(Hurried::Music(_)))).count();
        assert_eq!(kept, MUSIC_RATE as usize);
        assert!((0..VOICE_RATE).all(|_| matches!(g.sift(&voice(60)), Sifted::Keep(_))));
        assert_eq!(g.sift(&voice(60)), Sifted::Drop);
        let mut g = gate();
        assert!((0..200).filter(|_| matches!(g.sift(&voice(60)), Sifted::Keep(_))).count() == VOICE_RATE as usize);
        assert!((0..MUSIC_RATE).all(|_| matches!(g.sift(&music(160)), Sifted::Keep(_))));
        assert!(matches!(g.sift(&encode(&Hurried::Motion(Motion::default()))), Sifted::Keep(_)));
    }

    #[test]
    fn a_flood_of_voices_is_cut_short() {
        let mut g = gate();
        let kept = (0..200).filter(|_| matches!(g.sift(&voice(60)), Sifted::Keep(_))).count();
        assert_eq!(kept, VOICE_RATE as usize);
        // Qui parle trop n'en marche pas moins.
        assert!(matches!(g.sift(&encode(&Hurried::Motion(Motion::default()))), Sifted::Keep(_)));
        g.voice.since = Instant::now() - Duration::from_secs(2);
        assert!(matches!(g.sift(&voice(60)), Sifted::Keep(_)), "la seconde d'après, on l'entend de nouveau");
    }

    #[test]
    fn who_sends_far_too_much_is_shown_out() {
        for junk in [vec![], vec![0xff; 1200], voice(60), voice(4000)] {
            let mut g = gate();
            let got: Vec<Sifted> = (0..=FLOOD).map(|_| g.sift(&junk)).collect();
            assert_eq!(got.iter().position(|s| *s == Sifted::Flood), Some(FLOOD as usize));
        }
        // Un jeu honnête, même rattrapé par trois secondes de réseau d'un coup, reste.
        let mut g = gate();
        assert!((0..3 * 120).all(|_| g.sift(&music(160)) != Sifted::Flood));
    }

    #[test]
    fn our_own_datagrams_fit_through_the_gate() {
        let far = Motion { at: [999.0; 3], vel: [99.0; 3], ..Motion::default() };
        assert!(encode(&Hurried::Motion(far)).len() <= 64);
        assert!(voice(game::talk::MAX_VOICE).len() <= MAX_HURRIED);
        assert!(matches!(gate().sift(&voice(game::talk::MAX_VOICE)), Sifted::Keep(_)));
        assert_eq!(gate().sift(&voice(game::talk::MAX_VOICE + 1)), Sifted::Drop);
        assert!(music(MAX_MUSIC).len() <= MAX_HURRIED);
        assert!(matches!(gate().sift(&music(MAX_MUSIC)), Sifted::Keep(_)));
        assert_eq!(gate().sift(&music(MAX_MUSIC + 1)), Sifted::Drop);
    }
}
