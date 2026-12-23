//! Le réseau : héberger une partie, ou en rejoindre une avec un code.
//!
//! Le jeu ne voit qu'un `Link` : il y pousse des `Up` et y lit des `Down`, sans jamais attendre. Tout le reste
//! vit dans un fil d'exécution à part. L'hôte joue par le même chemin que les autres, sans passer par le réseau.

mod code;
mod guest;
mod host;
mod id3;
mod radio;
mod reel;
#[cfg(test)]
mod traps;
mod update;
mod voices;
mod wire;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{sync::Arc, time::Duration};

use anyhow::Result;
use game::{Act, Looks, Motion, ServerMsg, Snap, Voice};
use iroh::{
    Endpoint, RelayMode, SecretKey,
    endpoint::{IdleTimeout, QuicTransportConfig, VarInt, presets},
};
use iroh_mdns_address_lookup::MdnsAddressLookup;
use tokio::sync::mpsc::{Receiver, Sender, UnboundedReceiver, UnboundedSender, WeakUnboundedSender, channel, unbounded_channel};

pub use code::{Code, LEN as CODE_LEN};
pub use iroh::{EndpointAddr, RelayUrl};
pub use radio::{Radio, Tap};
pub use reel::{PLAYABLE, Song, Unread};
pub use update::{Update, Updates, browse, relaunch, update};
pub use voices::{Slice, Voices};
use world::Island;

/// Ne change jamais : c'est le premier message qui compare les versions, pour pouvoir l'expliquer aux joueurs.
const ALPN: &[u8] = b"sacripants";

#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub looks: Looks,
    /// Identifie cette installation, pour retrouver sa place après une coupure. Ne sort jamais d'ici tel quel.
    pub token: [u8; 16],
}

/// De quoi reconnaître cette installation, tiré au hasard une fois pour toutes.
pub fn token() -> [u8; 16] {
    rand::random()
}

/// Où se faire trouver.
#[derive(Clone, Debug, Default)]
pub enum Reach {
    /// Internet et réseau local.
    #[default]
    World,
    /// Internet, par un relais choisi.
    Relay(RelayUrl),
    /// Cette machine uniquement, pour les tests.
    Loopback,
    /// Personne : la partie reste dans ce programme.
    Nowhere,
}

impl Reach {
    /// `None` si l'adresse du relais est illisible.
    pub fn from_relay(url: &str) -> Option<Reach> {
        match url.trim() {
            "" => Some(Reach::World),
            url => url.parse().ok().map(Reach::Relay),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// L'hôte prépare l'accès réseau.
    Opening,
    /// La partie est joignable avec son code. `world` : depuis Internet, sinon seulement sur le réseau local.
    Open {
        world: bool,
        addr: Box<EndpointAddr>,
    },
    /// Pas de réseau : on joue sans amis.
    Alone,
    Searching,
    Joined,
    Reconnecting,
    /// Fin de la liaison, avec l'explication à montrer.
    Lost(String),
}

/// Du jeu vers la partie.
#[derive(Debug)]
pub enum Up {
    Act(Act),
    Motion(Motion),
    Voice(Voice),
    Music(Voice),
}

/// De la partie vers le jeu.
#[derive(Debug)]
pub enum Down {
    Status(Status),
    Msg(ServerMsg),
    Snap(Snap),
}

/// Liaison vers une partie. La lâcher quitte la partie.
pub struct Link {
    up: UnboundedSender<Up>,
    down: Receiver<Down>,
    voices: Voices,
    tunes: Voices,
}

/// De quoi se faire entendre depuis un autre fil que celui du jeu. Elle ne retient pas la liaison : quand le jeu la lâche,
/// la partie est quittée, même si quelqu'un a encore la bouche ouverte.
#[derive(Clone)]
pub struct Mouth(WeakUnboundedSender<Up>);

impl Mouth {
    pub fn say(&self, v: Voice) {
        if let Some(up) = self.0.upgrade() {
            let _ = up.send(Up::Voice(v));
        }
    }

    /// Vingt millisecondes de sa musique. L'hôte ne les fait passer que si l'on tient la platine.
    pub fn sing(&self, v: Voice) {
        if let Some(up) = self.0.upgrade() {
            let _ = up.send(Up::Music(v));
        }
    }
}

impl Link {
    // Si l'autre fil s'est arrêté, il a déjà dit pourquoi par un `Status::Lost`.
    pub fn act(&self, act: Act) {
        let _ = self.up.send(Up::Act(act));
    }

    pub fn motion(&self, m: Motion) {
        let _ = self.up.send(Up::Motion(m));
    }

    pub fn poll(&mut self) -> Option<Down> {
        self.down.try_recv().ok()
    }

    pub fn mouth(&self) -> Mouth {
        Mouth(self.up.downgrade())
    }

    /// Les voix ne passent pas par `poll` : une image qui traîne ne doit pas les hacher.
    pub fn voices(&self) -> Voices {
        self.voices.clone()
    }

    /// Ce que l'on passe à l'autoradio, de la même façon.
    pub fn tunes(&self) -> Voices {
        self.tunes.clone()
    }
}

/// Messages que le jeu peut avoir en retard : une minute de fenêtre figée, pas davantage.
const LATE: usize = 8192;

/// Côté réseau de la liaison.
struct Wire {
    up: UnboundedReceiver<Up>,
    down: Sender<Down>,
    voices: Voices,
    tunes: Voices,
}

impl Wire {
    fn tell(&self, down: Down) {
        // Si le jeu ne lit plus, ce message est perdu plutôt que de remplir la mémoire ; le prochain état remettra tout d'aplomb.
        let _ = self.down.try_send(down);
    }

    fn status(&self, status: Status) {
        self.tell(Down::Status(status));
    }
}

fn spawn<F: Future<Output = ()>>(run: impl FnOnce(Wire) -> F + Send + 'static) -> Link {
    let ((up_tx, up_rx), (down_tx, down_rx)) = (unbounded_channel(), channel(LATE));
    let failed = down_tx.clone();
    let (voices, tunes) = (Voices::default(), Voices::tunes());
    let wire = Wire { up: up_rx, down: down_tx, voices: voices.clone(), tunes: tunes.clone() };
    let body = move || match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
        Ok(rt) => {
            rt.block_on(run(wire));
            rt.shutdown_timeout(Duration::from_millis(500));
        }
        Err(e) => wire.status(Status::Lost(format!("Le réseau n'a pas démarré : {e}"))),
    };
    let broken = failed.clone();
    let body = move || {
        // Une erreur du jeu referme la partie et le dit, au lieu de laisser une île où plus rien ne répond.
        if catch_unwind(AssertUnwindSafe(body)).is_err() {
            let _ = broken.try_send(Down::Status(Status::Lost("La partie s'est arrêtée sur une erreur du jeu.".into())));
        }
    };
    if let Err(e) = std::thread::Builder::new().name("reseau".into()).spawn(body) {
        let _ = failed.try_send(Down::Status(Status::Lost(format!("Le réseau n'a pas démarré : {e}"))));
    }
    Link { up: up_tx, down: down_rx, voices, tunes }
}

/// Ouvre une partie. Elle est jouable tout de suite ; les amis entrent après `Status::Open`.
pub fn host(profile: Profile, reach: Reach, island: Arc<Island>) -> Link {
    spawn(move |wire| host::run(profile, reach, island, wire))
}

/// Rejoint la partie qui porte ce code.
pub fn join(profile: Profile, reach: Reach, code: Code) -> Link {
    spawn(move |wire| async move {
        let keys = tokio::task::spawn_blocking(move || code.keys()).await.expect("dérivation du code");
        guest::run(profile, keys.pass, reach, keys.secret.public().into(), wire).await;
    })
}

/// Rejoint une adresse connue, sans annuaire : pour les tests.
pub fn join_addr(profile: Profile, reach: Reach, addr: EndpointAddr, code: Code) -> Link {
    spawn(move |wire| async move {
        let keys = tokio::task::spawn_blocking(move || code.keys()).await.expect("dérivation du code");
        guest::run(profile, keys.pass, reach, addr, wire).await;
    })
}

/// Une clé jetable, pour qui n'a pas besoin d'être retrouvé.
fn throwaway() -> SecretKey {
    SecretKey::from_bytes(&rand::random())
}

async fn open(reach: &Reach, secret: SecretKey) -> Result<Endpoint> {
    let endpoint = open_quiet(reach, secret).await?;
    if !matches!(reach, Reach::Loopback) {
        // Sur un même réseau local, on se trouve même sans Internet. Facultatif : certains pare-feu l'interdisent.
        match MdnsAddressLookup::builder().build(endpoint.id()) {
            Ok(mdns) => endpoint.address_lookup()?.add(mdns),
            Err(e) => tracing::warn!("découverte locale indisponible : {e:#}"),
        }
    }
    Ok(endpoint)
}

/// Comme `open`, sans se signaler sur le réseau local.
async fn open_quiet(reach: &Reach, secret: SecretKey) -> Result<Endpoint> {
    let builder = match reach {
        Reach::World => Endpoint::builder(presets::N0),
        Reach::Relay(url) => Endpoint::builder(presets::N0).relay_mode(RelayMode::custom([url.clone()])),
        Reach::Loopback | Reach::Nowhere => Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled),
    };
    // Une coupure se remarque en 8 s : assez long pour un trou de Wi-Fi, assez court pour ne pas figer la partie.
    let idle = IdleTimeout::try_from(Duration::from_secs(8)).expect("durée valide");
    // Un seul flux par connexion, et peu de mémoire promise à l'autre bout : un état de la partie y tient largement.
    let transport = QuicTransportConfig::builder()
        .max_idle_timeout(Some(idle))
        .keep_alive_interval(Duration::from_secs(2))
        .max_concurrent_bidi_streams(VarInt::from_u32(1))
        .max_concurrent_uni_streams(VarInt::from_u32(0))
        .stream_receive_window(VarInt::from_u32(512 * 1024))
        .receive_window(VarInt::from_u32(512 * 1024))
        .build();
    Ok(builder.transport_config(transport).alpns(vec![ALPN.to_vec()]).secret_key(secret).bind().await?)
}
