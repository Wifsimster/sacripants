//! L'invité : trouve l'hôte, se présente, et se raccroche après une coupure.

use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use game::{ClientMsg, ServerMsg, Snap, VERSION, decode, encode};
use iroh::{
    Endpoint, EndpointAddr,
    endpoint::{Connection, RecvStream, SendStream, VarInt},
};
use tokio::{
    sync::mpsc,
    time::{sleep, timeout},
};

use crate::{ALPN, Down, Profile, Reach, Status, Up, Wire, open, throwaway, wire};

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
    Cut,
}

pub async fn run(profile: Profile, reach: Reach, addr: EndpointAddr, mut link: Wire) {
    link.status(Status::Searching);
    let endpoint = match open(&reach, throwaway()).await {
        Ok(ep) => ep,
        Err(e) => return link.status(Status::Lost(format!("Pas d'accès au réseau : {e}"))),
    };
    let mut cut: Option<Instant> = None;
    loop {
        let limit = if cut.is_some() { RETRY } else { FIRST_TRY };
        let tried = tokio::select! {
            r = timeout(limit, connect(&endpoint, addr.clone(), &profile)) => r.context("délai dépassé").flatten(),
            _ = quit(&mut link.up) => break,
        };
        match (tried, cut) {
            (Ok(session), _) => match play(session, &mut link).await {
                End::Quit | End::Refused => break,
                End::Cut => {
                    cut = Some(Instant::now());
                    link.status(Status::Reconnecting);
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

/// Rend la main quand le jeu abandonne. Ce qu'il envoie sans être connecté est perdu, et c'est voulu.
async fn quit(up: &mut mpsc::UnboundedReceiver<Up>) {
    while up.recv().await.is_some() {}
}

async fn connect(endpoint: &Endpoint, addr: EndpointAddr, profile: &Profile) -> Result<(Connection, SendStream, RecvStream)> {
    let conn = endpoint.connect(addr, ALPN).await?;
    let (mut out, input) = conn.open_bi().await?;
    let hello = ClientMsg::Hello { version: VERSION, name: profile.name.clone(), looks: profile.looks, token: profile.token };
    wire::write(&mut out, &encode(&hello)).await?;
    Ok((conn, out, input))
}

async fn play((conn, mut out, mut input): (Connection, SendStream, RecvStream), link: &mut Wire) -> End {
    // Lire une trame ne supporte pas d'être interrompu : une tâche à part s'en charge.
    let (tx, mut frames) = mpsc::channel::<ServerMsg>(256);
    let reader = tokio::spawn(async move {
        while let Ok(bytes) = wire::read(&mut input, MAX_FRAME).await {
            let Some(msg) = decode::<ServerMsg>(&bytes) else { break };
            if tx.send(msg).await.is_err() {
                break;
            }
        }
    });
    let end = loop {
        tokio::select! {
            // Les messages d'abord : le dernier explique souvent pourquoi la connexion se ferme.
            biased;
            msg = frames.recv() => match msg {
                Some(msg) => {
                    if matches!(msg, ServerMsg::Welcome { .. }) {
                        link.status(Status::Joined);
                    }
                    let refused = matches!(msg, ServerMsg::Refused(_));
                    link.tell(Down::Msg(msg));
                    if refused {
                        break End::Refused;
                    }
                }
                None => break End::Cut,
            },
            up = link.up.recv() => match up {
                Some(Up::Act(act)) => if wire::write(&mut out, &encode(&ClientMsg::Act(act))).await.is_err() {
                    break End::Cut;
                },
                Some(Up::Motion(m)) => drop(conn.send_datagram(encode(&m).into())),
                None => break End::Quit,
            },
            // Une connexion fermée se remarque aussi par `frames`, qui livre d'abord ce qui était déjà arrivé.
            Ok(bytes) = conn.read_datagram() => if let Some(s) = decode::<Snap>(&bytes) {
                link.tell(Down::Snap(s));
            },
        }
    };
    reader.abort();
    conn.close(VarInt::from_u32(0), b"au revoir");
    end
}
