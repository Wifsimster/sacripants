//! L'invité : trouve l'hôte, se présente, et se raccroche après une coupure.

use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use game::{Act, Aired, ClientMsg, Hurried, Looks, ServerMsg, VERSION, decode, encode};
use iroh::{
    Endpoint, EndpointAddr,
    endpoint::{Connection, RecvStream, SendStream, VarInt},
};
use tokio::{
    sync::mpsc,
    time::{sleep, timeout},
};

use crate::{ALPN, Down, Profile, Reach, Status, Up, Wire, code::guest_key, open, wire};

/// Un état entier de la partie tient largement là-dedans.
const MAX_FRAME: usize = 256 * 1024;
const FIRST_TRY: Duration = Duration::from_secs(20);
const RETRY: Duration = Duration::from_secs(8);
/// Au-delà, on considère la partie perdue.
const GIVE_UP: Duration = Duration::from_secs(40);

const NOT_FOUND: &str = "Personne au bout du fil. Vérifiez le code, et que la partie est toujours ouverte.";

enum End {
    /// Le jeu a lâché la liaison.
    Quit,
    /// L'hôte a refusé l'entrée ou fermé la partie : son message est déjà transmis.
    Refused,
    /// Coupé ; `met` si l'hôte avait eu le temps de nous accueillir.
    Cut { met: bool },
}

pub async fn run(mut profile: Profile, pass: [u8; 16], reach: Reach, addr: EndpointAddr, mut link: Wire) {
    link.status(Status::Searching);
    let endpoint = match open(&reach, guest_key(&profile.token, &addr.id)).await {
        Ok(ep) => ep,
        Err(e) => return link.status(Status::Lost(format!("Pas d'accès au réseau : {e}"))),
    };
    let mut cut: Option<Instant> = None;
    loop {
        let limit = if cut.is_some() { RETRY } else { FIRST_TRY };
        let mut changed = None;
        let tried = tokio::select! {
            r = timeout(limit, connect(&endpoint, addr.clone(), &profile, pass)) => r.context("délai dépassé").flatten(),
            _ = quit(&mut link.up, &mut changed) => break,
        };
        if let Some((name, looks)) = changed {
            (profile.name, profile.looks) = (name, looks);
        }
        match (tried, cut) {
            (Ok(session), _) => match play(session, &mut link, &mut profile).await {
                End::Quit | End::Refused => break,
                // Raccroché au nez, sans un mot : inutile d'insister sans fin.
                End::Cut { met: false } if cut.is_none_or(|since| since.elapsed() > GIVE_UP) => {
                    link.status(Status::Lost(NOT_FOUND.into()));
                    break;
                }
                End::Cut { met } => {
                    if met {
                        cut = Some(Instant::now());
                    }
                    link.status(Status::Reconnecting);
                    sleep(Duration::from_millis(500)).await;
                }
            },
            (Err(e), Some(since)) if since.elapsed() < GIVE_UP => {
                tracing::debug!("nouvel essai : {e:#}");
                sleep(Duration::from_secs(1)).await;
            }
            (Err(e), _) => {
                tracing::debug!("abandon : {e:#}");
                let why = if cut.is_some() { "La liaison avec l'hôte est perdue." } else { NOT_FOUND };
                link.status(Status::Lost(why.into()));
                break;
            }
        }
    }
    let _ = timeout(Duration::from_secs(1), endpoint.close()).await;
}

/// Rend la main quand le jeu abandonne. Ce qu'il envoie sans être connecté est perdu, et c'est voulu ; sauf la tenue, que
/// l'on présentera au prochain essai.
async fn quit(up: &mut mpsc::UnboundedReceiver<Up>, changed: &mut Option<(String, Looks)>) {
    while let Some(sent) = up.recv().await {
        if let Up::Act(Act::Looks(name, looks)) = sent {
            *changed = Some((name, looks));
        }
    }
}

async fn connect(
    endpoint: &Endpoint,
    addr: EndpointAddr,
    profile: &Profile,
    pass: [u8; 16],
) -> Result<(Connection, SendStream, RecvStream)> {
    let conn = endpoint.connect(addr, ALPN).await?;
    let (mut out, input) = conn.open_bi().await?;
    let hello = ClientMsg::Hello { version: VERSION, pass, name: profile.name.clone(), looks: profile.looks };
    wire::write(&mut out, &encode(&hello)).await?;
    Ok((conn, out, input))
}

/// Une connexion, de l'accueil à la coupure. `profile` suit ce que l'on porte : au retour, on se présente tel que l'on était.
async fn play((conn, mut out, mut input): (Connection, SendStream, RecvStream), link: &mut Wire, profile: &mut Profile) -> End {
    // Lire une trame ne supporte pas d'être interrompu : une tâche à part s'en charge.
    let (tx, mut frames) = mpsc::channel::<ServerMsg>(256);
    let reader = tokio::spawn(async move {
        while let Ok(bytes) = wire::read(&mut input, MAX_FRAME).await {
            let Some(msg) = decode::<ServerMsg>(&bytes) else { break };
            // Un hôte trafiqué ne doit pas pouvoir planter le jeu de ses invités.
            if !msg.sane() {
                tracing::debug!("message absurde ignoré");
                continue;
            }
            if tx.send(msg).await.is_err() {
                break;
            }
        }
    });
    let mut met = false;
    let mut me = None;
    let end = loop {
        tokio::select! {
            // Les messages d'abord : le dernier explique souvent pourquoi la connexion se ferme.
            biased;
            msg = frames.recv() => match msg {
                Some(msg) => {
                    if let ServerMsg::Welcome { you, .. } = msg {
                        (met, me) = (true, Some(you));
                        link.status(Status::Joined);
                    }
                    // L'hôte aussi nous habille : un lot gagné se met tout seul.
                    if let ServerMsg::State(s) = &msg
                        && let Some(p) = me.and_then(|id| s.player(id))
                    {
                        profile.looks = p.looks;
                    }
                    let refused = matches!(msg, ServerMsg::Refused(_));
                    link.tell(Down::Msg(msg));
                    if refused {
                        break End::Refused;
                    }
                }
                None => break End::Cut { met },
            },
            up = link.up.recv() => match up {
                Some(Up::Act(act)) => {
                    if let Act::Looks(name, looks) = &act {
                        (profile.name, profile.looks) = (name.clone(), *looks);
                    }
                    if wire::write(&mut out, &encode(&ClientMsg::Act(act))).await.is_err() {
                        break End::Cut { met };
                    }
                }
                Some(Up::Motion(m)) => drop(conn.send_datagram(encode(&Hurried::Motion(m)).into())),
                Some(Up::Voice(v)) => drop(conn.send_datagram(encode(&Hurried::Voice(v)).into())),
                Some(Up::Music(v)) => drop(conn.send_datagram(encode(&Hurried::Music(v)).into())),
                None => break End::Quit,
            },
            // Une connexion fermée se remarque aussi par `frames`, qui livre d'abord ce qui était déjà arrivé.
            Ok(bytes) = conn.read_datagram() => match decode::<Aired>(&bytes).filter(Aired::sane) {
                Some(Aired::Snap(s)) => link.tell(Down::Snap(s)),
                Some(Aired::Voice(who, v)) => link.voices.push(who, v),
                Some(Aired::Music(who, v)) => link.tunes.push(who, v),
                None => {}
            },
        }
    };
    reader.abort();
    conn.close(VarInt::from_u32(0), b"au revoir");
    end
}
