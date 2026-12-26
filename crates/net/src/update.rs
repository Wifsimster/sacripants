//! La mise à jour automatique : le jeu va chercher la dernière version publiée et prend lui-même sa place sur le disque.
//!
//! Rien n'attend jamais après elle. Sans Internet, il ne se passe rien ; si le dossier refuse l'écriture, le menu
//! propose la page de téléchargement. La nouvelle version sert au prochain lancement, ou tout de suite par `relaunch`.
//!
//! Windows interdit d'effacer un programme qui tourne, mais permet de le renommer : l'ancien devient
//! `Sacripants.exe.1.0.1.ancien`, le nouveau prend son nom, et le lancement suivant fait le ménage.
//!
//! Le jeu posé par l'installateur (`tools/publication/installateur`) se met à jour de la même façon : son dossier appartient
//! au joueur. Il ne reste qu'à dire la nouvelle version à Windows.

use std::fs::{self, File};
use std::io::{self, BufWriter, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use reqwest::Client;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::sync::watch::{Receiver, Sender, channel};
use zip::ZipArchive;

/// Où en est la nouvelle version.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Update {
    /// Rien de neuf, ou pas de réseau pour le savoir.
    #[default]
    None,
    /// Elle se télécharge. `part` : pour cent.
    Coming { version: String, part: u8 },
    /// Elle est en place : il ne reste qu'à relancer le jeu.
    Ready { version: String },
    /// Elle existe, mais n'a pas pu s'installer : à prendre soi-même sur `PAGE`.
    Manual { version: String },
}

/// Les nouvelles de la mise à jour, à consulter quand on veut.
pub type Updates = Receiver<Update>;

/// La page de téléchargement, pour qui doit le faire à la main.
pub const PAGE: &str = "https://github.com/Wifsimster/sacripants/releases/latest";
const ARCHIVE: &str = "Sacripants-windows.zip";
const PROGRAM: &str = "Sacripants.exe";
/// Livré à côté du programme, et commence ainsi : sa présence dit que le joueur a gardé tout le dossier.
const NOTICE: &str = "LISEZ-MOI.txt";
const NOTICE_START: &[u8] = b"SACRIPANTS";
/// Bien plus que le jeu n'a jamais pesé : au-delà, quelque chose ne va pas.
const HEAVIEST: u64 = 400 << 20;

/// D'où viennent les nouvelles versions.
struct Source {
    latest: String,
    /// Le téléchargement doit commencer par là, sinon on n'en veut pas.
    files: String,
    https: bool,
    /// Deux jeux ouverts sur la même machine n'installent pas en même temps.
    lock: PathBuf,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            latest: "https://api.github.com/repos/Wifsimster/sacripants/releases/latest".into(),
            files: "https://github.com/Wifsimster/sacripants/releases/download/".into(),
            https: true,
            lock: std::env::temp_dir().join("sacripants-mise-a-jour.verrou"),
        }
    }
}

/// L'archive reçue n'est pas celle annoncée. Mieux vaut n'en rien dire que d'envoyer le joueur la reprendre à la main.
#[derive(Debug)]
struct Altered;

impl std::error::Error for Altered {}

impl std::fmt::Display for Altered {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("empreinte différente")
    }
}

/// Le programme en cours : son fichier, sa version.
struct Me {
    exe: PathBuf,
    version: Version,
}

impl Me {
    /// Un fichier voisin du programme : `Sacripants.exe.nouveau`.
    fn beside(&self, end: &str) -> PathBuf {
        let mut name = self.exe.file_name().unwrap_or_default().to_owned();
        name.push(format!(".{end}"));
        self.exe.with_file_name(name)
    }
    fn fresh(&self) -> PathBuf {
        self.beside("nouveau")
    }
    fn old(&self) -> PathBuf {
        self.beside(&format!("{}.ancien", self.version))
    }
}

/// Ce que GitHub dit d'une version.
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

/// Cherche une version plus récente que celle-ci, et l'installe ; lâcher la réponse arrête tout. Sans `search`, range
/// seulement ce que la mise à jour d'avant a laissé. Une version sans numéro, celle de l'atelier, ne fait rien.
pub fn update(version: &str, search: bool) -> Updates {
    let (tell, news) = channel(Update::None);
    if let (Ok(version), Ok(exe)) = (Version::parse(version), std::env::current_exe()) {
        let body = move || {
            let me = Me { exe, version };
            let done = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(Into::into)
                .and_then(|rt| rt.block_on(run(&Source::default(), &me, search, &tell)));
            if let Err(e) = done {
                tracing::warn!("mise à jour : {e:#}");
            }
        };
        if let Err(e) = std::thread::Builder::new().name("mise à jour".into()).spawn(body) {
            tracing::warn!("mise à jour : {e}");
        }
    }
    news
}

/// Lance la version installée ; à l'appelant de fermer celle-ci.
pub fn relaunch() -> io::Result<()> {
    Command::new(std::env::current_exe()?).spawn().map(drop)
}

/// Ouvre la page de téléchargement dans le navigateur.
pub fn browse() -> io::Result<()> {
    // Par son chemin complet : sinon, un `explorer.exe` déposé à côté du jeu passerait devant.
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Command::new(Path::new(&windows).join("explorer.exe")).arg(PAGE).spawn().map(drop)
}

async fn run(source: &Source, me: &Me, search: bool, tell: &Sender<Update>) -> Result<()> {
    let client = client("game-updater", source.https)?;
    let latest = if search { Some(latest(&client, source).await) } else { None };
    // Le second jeu ouvert attend que le premier ait fini, et trouve le travail fait.
    let lock = File::options().write(true).create(true).truncate(false).open(&source.lock)?;
    lock.lock()?;
    sweep(me);
    let Some(latest) = latest else { return Ok(()) };
    let (latest, version) = latest?;
    if version <= me.version {
        return Ok(());
    }
    let version = version.to_string();
    // Encore là malgré le ménage : le programme de cette version tourne toujours, et un autre a pris sa place.
    if me.old().exists() {
        tell.send_replace(if me.exe.exists() { Update::Ready { version } } else { Update::Manual { version } });
        return Ok(());
    }
    let done = bring(&client, source, me, &latest, &version, tell).await;
    let _ = fs::remove_file(me.fresh());
    #[cfg(windows)]
    if done.is_ok()
        && let Err(e) = declare(windows_registry::CURRENT_USER, &me.exe, &version)
    {
        tracing::warn!("Windows affichera encore l'ancienne version : {e:#}");
    }
    tell.send_replace(match &done {
        Ok(()) => Update::Ready { version },
        Err(e) if e.is::<Altered>() => Update::None,
        Err(_) => Update::Manual { version },
    });
    done
}

pub(crate) fn client(agent: &str, https: bool) -> Result<Client> {
    // Un autre a pu s'en charger avant : il n'en faut qu'un, peu importe lequel.
    let _ = iroh::tls::default_provider().as_ref().clone().install_default();
    Ok(Client::builder()
        .user_agent(agent)
        .https_only(https)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .build()?)
}

async fn latest(client: &Client, source: &Source) -> Result<(Release, Version)> {
    let answer = client.get(&source.latest).send().await?.error_for_status()?.bytes().await?;
    let release: Release = serde_json::from_slice(&answer).context("réponse illisible")?;
    let version = Version::parse(release.tag_name.trim_start_matches('v'))?;
    Ok((release, version))
}

/// Télécharge, vérifie, installe.
async fn bring(client: &Client, source: &Source, me: &Me, release: &Release, version: &str, tell: &Sender<Update>) -> Result<()> {
    let asset = release.assets.iter().find(|a| a.name == ARCHIVE).context("archive absente")?;
    let digest = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).context("archive sans empreinte")?;
    ensure!(asset.browser_download_url.starts_with(&source.files), "archive venue d'ailleurs");
    ensure!(asset.size <= HEAVIEST, "archive trop lourde");
    // Autant savoir tout de suite si le dossier refuse l'écriture.
    let fresh = File::create(me.fresh()).context("dossier protégé")?;

    let mut zip = Vec::with_capacity(asset.size as usize);
    let mut answer = client.get(&asset.browser_download_url).send().await?.error_for_status()?;
    while let Some(bit) = answer.chunk().await? {
        ensure!(!tell.is_closed(), "coupée dans les réglages");
        ensure!((zip.len() + bit.len()) as u64 <= asset.size, "archive plus longue qu'annoncé");
        zip.extend_from_slice(&bit);
        let part = (zip.len() as u64 * 100 / asset.size) as u8;
        tell.send_if_modified(|u| {
            let now = Update::Coming { version: version.into(), part };
            let new = *u != now;
            *u = now;
            new
        });
    }
    let found: String = Sha256::digest(&zip).iter().map(|b| format!("{b:02x}")).collect();
    ensure!(found == digest, Altered);
    install(&zip, fresh, me)
}

/// Remplace le programme par celui de l'archive, et les textes livrés avec s'ils sont là.
fn install(zip: &[u8], fresh: File, me: &Me) -> Result<()> {
    let mut zip = ZipArchive::new(Cursor::new(zip))?;
    let mut fresh = Some(fresh);
    let mut texts = Vec::new();
    for k in 0..zip.len() {
        let mut file = zip.by_index(k)?;
        let Some(name) = file.enclosed_name().and_then(|p| Some(p.file_name()?.to_str()?.to_owned())) else { continue };
        if name == PROGRAM
            && let Some(fresh) = fresh.take()
        {
            let mut out = BufWriter::new(fresh);
            io::copy(&mut file, &mut out)?;
            out.into_inner()?.sync_all()?;
        } else if name.ends_with(".txt") || name.ends_with(".md") {
            let mut text = Vec::new();
            io::copy(&mut file, &mut text)?;
            texts.push((name, text));
        }
    }
    if fresh.is_some() {
        bail!("archive sans programme");
    }
    swap(&me.exe, &me.fresh(), &me.old())?;
    // Un programme posé seul sur le bureau le reste : on ne sème pas de fichiers autour.
    if fs::read(me.exe.with_file_name(NOTICE)).is_ok_and(|t| t.starts_with(NOTICE_START)) {
        for (name, text) in texts {
            if let Err(e) = File::create(me.exe.with_file_name(&name)).and_then(|mut f| f.write_all(&text)) {
                tracing::warn!("{name} n'a pas suivi la mise à jour : {e}");
            }
        }
    }
    Ok(())
}

/// La fiche que l'installateur a ouverte pour le jeu dans « Applications installées ».
#[cfg(windows)]
const CARD: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Sacripants";

/// Y corrige la version, si ce programme est bien celui que l'installateur a posé.
#[cfg(windows)]
fn declare(user: &windows_registry::Key, exe: &Path, version: &str) -> Result<()> {
    // Pas de fiche : le dossier vient du `.zip`, et Windows n'en sait rien.
    let Ok(card) = user.options().read().write().open(CARD) else { return Ok(()) };
    let home = exe.parent().context("programme sans dossier")?;
    // Le même dossier peut s'écrire de deux façons ; et celui de la fiche a pu être effacé à la main.
    if fs::canonicalize(card.get_string("InstallLocation")?).ok() == Some(fs::canonicalize(home)?) {
        card.set_string("DisplayVersion", version)?;
    }
    Ok(())
}

/// Le nouveau prend la place du programme, qui devient l'ancien. En cas d'échec, tout revient comme avant.
///
/// On insiste sur les deux gestes ensemble : entre les deux, il n'y a plus de programme, et le joueur peut quitter.
fn swap(exe: &Path, fresh: &Path, old: &Path) -> io::Result<()> {
    patient(|| {
        fs::rename(exe, old)?;
        fs::rename(fresh, exe).inspect_err(|_| {
            if let Err(e) = patient(|| fs::rename(old, exe)) {
                tracing::error!("le jeu s'appelle maintenant {} : {e}", old.display());
            }
        })
    })
}

/// Un antivirus tient souvent un fichier tout neuf pendant un instant : on insiste un peu.
fn patient<T>(mut act: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..12 {
        match act() {
            Err(e) if e.kind() != io::ErrorKind::NotFound => sleep(Duration::from_millis(400)),
            done => return done,
        }
    }
    act()
}

/// Efface ce que la mise à jour d'avant a laissé. La version précédente finit peut-être juste de se fermer.
fn sweep(me: &Me) {
    let _ = fs::remove_file(me.fresh());
    let (Some(dir), Some(name)) = (me.exe.parent(), me.exe.file_name().and_then(|n| n.to_str())) else { return };
    for file in fs::read_dir(dir).into_iter().flatten().flatten() {
        // Seulement les nôtres : le joueur a pu garder une copie sous un nom voisin.
        let ours = |n: &str| {
            let version = n.strip_prefix(name).and_then(|end| end.strip_prefix('.')?.strip_suffix(".ancien"));
            version.is_some_and(|v| Version::parse(v).is_ok())
        };
        if file.file_name().to_str().is_some_and(ours)
            && let Err(e) = patient(|| fs::remove_file(file.path()))
        {
            tracing::info!("{} reste là : {e}", file.path().display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use zip::write::{SimpleFileOptions, ZipWriter};

    /// Un dossier de jeu tout neuf, avec un programme en version 1.0.1.
    fn game(texts: bool) -> Me {
        let dir = std::env::temp_dir().join(format!("sacripants-essai-{:032x}", u128::from_ne_bytes(rand::random())));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Jeu.exe"), "ancien").unwrap();
        if texts {
            fs::write(dir.join(NOTICE), "SACRIPANTS, vieux texte").unwrap();
        }
        Me { exe: dir.join("Jeu.exe"), version: Version::new(1, 0, 1) }
    }

    /// Fini : on ne laisse rien traîner.
    fn tidy(me: &Me) {
        fs::remove_dir_all(me.exe.parent().unwrap()).unwrap();
    }

    fn files(me: &Me) -> Vec<String> {
        let mut all: Vec<_> =
            fs::read_dir(me.exe.parent().unwrap()).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        all.sort();
        all
    }

    fn read(me: &Me, name: &str) -> String {
        fs::read_to_string(me.exe.with_file_name(name)).unwrap()
    }

    fn archive(names: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in names {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn whole() -> Vec<u8> {
        archive(&[("Sacripants/Sacripants.exe", "nouveau"), ("Sacripants/LISEZ-MOI.txt", "texte neuf"), ("../dehors.txt", "non")])
    }

    /// Un faux GitHub, qui annonce cette version et sert ces octets. `lie` : l'empreinte annoncée est fausse.
    async fn github(tag: &str, zip: Vec<u8>, sent: usize, lie: bool) -> Source {
        let door = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let home = format!("http://{}", door.local_addr().unwrap());
        let digest: String = Sha256::digest(if lie { b"autre chose" } else { &zip[..] }).iter().map(|b| format!("{b:02x}")).collect();
        let about = format!(
            r#"{{"tag_name":"{tag}","assets":[{{"name":"{ARCHIVE}","size":{},"digest":"sha256:{digest}","browser_download_url":"{home}/fichiers/x.zip"}}]}}"#,
            zip.len()
        );
        tokio::spawn(async move {
            loop {
                let (mut s, _) = door.accept().await.unwrap();
                let mut asked = [0; 2048];
                let n = s.read(&mut asked).await.unwrap();
                let latest = asked[..n].starts_with(b"GET /derniere");
                let (body, size) = if latest { (about.as_bytes(), about.len()) } else { (&zip[..sent], zip.len()) };
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
                let _ = s.write_all(head.as_bytes()).await;
                let _ = s.write_all(body).await;
            }
        });
        Source { latest: format!("{home}/derniere"), files: format!("{home}/fichiers/"), https: false, lock: lock() }
    }

    /// Pas celui du vrai jeu, qui tourne peut-être sur cette machine.
    fn lock() -> PathBuf {
        std::env::temp_dir().join("sacripants-essai.verrou")
    }

    async fn go(source: &Source, me: &Me) -> Update {
        let (tell, news) = channel(Update::None);
        let _ = run(source, me, true, &tell).await;
        news.borrow().clone()
    }

    fn ready() -> Update {
        Update::Ready { version: "1.2.0".into() }
    }

    fn manual() -> Update {
        Update::Manual { version: "1.2.0".into() }
    }

    #[tokio::test]
    async fn a_newer_version_takes_the_place_of_the_game() {
        let (zip, me) = (whole(), game(true));
        let source = github("v1.2.0", zip.clone(), zip.len(), false).await;
        assert_eq!(go(&source, &me).await, ready());
        assert_eq!(files(&me), ["Jeu.exe", "Jeu.exe.1.0.1.ancien", NOTICE]);
        assert_eq!((read(&me, "Jeu.exe").as_str(), read(&me, NOTICE).as_str()), ("nouveau", "texte neuf"));
        assert!(!me.exe.parent().unwrap().with_file_name("dehors.txt").exists());
        // Au lancement suivant, la nouvelle version fait le ménage et ne cherche plus rien. La copie du joueur reste.
        fs::write(me.exe.with_file_name("Jeu.exe.à moi.ancien"), "copie").unwrap();
        let next = Me { version: Version::new(1, 2, 0), ..me };
        assert_eq!(go(&source, &next).await, Update::None);
        assert_eq!(files(&next), ["Jeu.exe", "Jeu.exe.à moi.ancien", NOTICE]);
        tidy(&next);
    }

    #[tokio::test]
    async fn turned_off_it_only_tidies_up() {
        let (zip, me) = (whole(), game(true));
        let source = github("v1.2.0", zip.clone(), zip.len(), false).await;
        fs::write(me.old(), "avant").unwrap();
        let (tell, news) = channel(Update::None);
        run(&source, &me, false, &tell).await.unwrap();
        assert_eq!((news.borrow().clone(), files(&me)), (Update::None, vec!["Jeu.exe".to_owned(), NOTICE.into()]));
        // Coupée en plein téléchargement : personne n'attend plus la réponse, et rien n'est installé.
        drop(news);
        assert!(run(&source, &me, true, &tell).await.is_err());
        assert_eq!((read(&me, "Jeu.exe").as_str(), files(&me).len()), ("ancien", 2));
        tidy(&me);
    }

    /// Un second jeu de la même version, encore ouvert : le premier a déjà tout fait.
    #[cfg(windows)]
    #[tokio::test]
    async fn two_games_install_once() {
        use std::os::windows::fs::OpenOptionsExt;
        let (zip, me) = (whole(), game(true));
        let source = github("v1.2.0", zip.clone(), zip.len(), false).await;
        assert_eq!(go(&source, &me).await, ready());
        let running = File::options().read(true).share_mode(0).open(me.old()).unwrap();
        let empty = github("v1.2.0", zip.clone(), 0, false).await;
        assert_eq!(go(&empty, &me).await, ready());
        assert_eq!(read(&me, "Jeu.exe"), "nouveau");
        drop(running);
        tidy(&me);
    }

    /// Un antivirus tient le nouveau programme : l'ancien reste à sa place pendant tout ce temps.
    #[cfg(windows)]
    #[test]
    fn the_game_is_there_while_we_wait() {
        use std::os::windows::fs::OpenOptionsExt;
        let me = game(true);
        fs::write(me.fresh(), "nouveau").unwrap();
        let held = File::options().read(true).share_mode(1).open(me.fresh()).unwrap();
        let (exe, fresh, old) = (me.exe.clone(), me.fresh(), me.old());
        let work = std::thread::spawn(move || swap(&exe, &fresh, &old));
        sleep(Duration::from_millis(200));
        let there = (0..10).filter(|_| (sleep(Duration::from_millis(70)), me.exe.exists()).1).count();
        assert!(there >= 9, "{there}");
        drop(held);
        work.join().unwrap().unwrap();
        assert_eq!(read(&me, "Jeu.exe"), "nouveau");
        tidy(&me);
    }

    #[tokio::test]
    async fn a_program_alone_stays_alone() {
        let (zip, me) = (whole(), game(false));
        let source = github("v1.2.0", zip.clone(), zip.len(), false).await;
        assert_eq!(go(&source, &me).await, ready());
        assert_eq!(files(&me), ["Jeu.exe", "Jeu.exe.1.0.1.ancien"]);
        // Ni autour du `LISEZ-MOI.txt` d'un autre logiciel.
        let guest = game(false);
        fs::write(guest.exe.with_file_name(NOTICE), "AUTRE CHOSE").unwrap();
        assert_eq!(go(&source, &guest).await, ready());
        assert_eq!((files(&guest).len(), read(&guest, NOTICE).as_str()), (3, "AUTRE CHOSE"));
        tidy(&me);
        tidy(&guest);
    }

    #[tokio::test]
    async fn an_older_version_is_ignored() {
        for tag in ["v1.0.1", "v1.0.0", "v0.9.12"] {
            let (zip, me) = (whole(), game(true));
            assert_eq!(go(&github(tag, zip.clone(), zip.len(), false).await, &me).await, Update::None);
            assert_eq!(read(&me, "Jeu.exe"), "ancien");
            tidy(&me);
        }
    }

    #[tokio::test]
    async fn a_bad_archive_changes_nothing() {
        let zip = whole();
        let empty = archive(&[("Sacripants/LISEZ-MOI.txt", "texte neuf")]);
        let mut elsewhere = github("v1.2.0", zip.clone(), zip.len(), false).await;
        elsewhere.files = "https://github.com/".into();
        let cases = [
            ("empreinte", github("v1.2.0", zip.clone(), zip.len(), true).await, Update::None),
            ("coupure", github("v1.2.0", zip.clone(), zip.len() / 2, false).await, manual()),
            ("sans programme", github("v1.2.0", empty.clone(), empty.len(), false).await, manual()),
            ("ailleurs", elsewhere, manual()),
        ];
        for (case, source, end) in cases {
            let me = game(true);
            assert_eq!(go(&source, &me).await, end, "{case}");
            assert_eq!(files(&me), ["Jeu.exe", NOTICE], "{case}");
            assert_eq!((read(&me, "Jeu.exe").as_str(), read(&me, NOTICE).as_str()), ("ancien", "SACRIPANTS, vieux texte"), "{case}");
            tidy(&me);
        }
    }

    #[tokio::test]
    async fn without_internet_nothing_happens() {
        let me = game(true);
        let nobody = Source { latest: "http://127.0.0.1:9/".into(), files: String::new(), https: false, lock: lock() };
        assert_eq!(go(&nobody, &me).await, Update::None);
        let plain = Source { https: true, ..github("v1.2.0", whole(), 0, false).await };
        assert_eq!(go(&plain, &me).await, Update::None, "jamais sans chiffrement");
        assert_eq!(files(&me), ["Jeu.exe", NOTICE]);
        tidy(&me);
    }

    /// Un faux registre, rangé dans le vrai sous un nom d'essai.
    #[cfg(windows)]
    #[test]
    fn windows_learns_the_new_version_of_an_installed_game() {
        let name = format!(r"Software\sacripants-essai-{:032x}", u128::from_ne_bytes(rand::random()));
        let user = windows_registry::CURRENT_USER.create(&name).unwrap();
        let shown = || user.open(CARD).and_then(|k| k.get_string("DisplayVersion")).ok();
        let (installed, unzipped) = (game(true), game(true));
        let before = (declare(&user, &unzipped.exe, "1.2.0").is_ok(), shown());

        let card = user.create(CARD).unwrap();
        // L'installateur termine le dossier par une barre.
        card.set_string("InstallLocation", format!(r"{}\", installed.exe.parent().unwrap().display())).unwrap();
        card.set_string("DisplayVersion", "1.0.1").unwrap();
        declare(&user, &unzipped.exe, "1.2.0").unwrap();
        let elsewhere = shown();
        declare(&user, &installed.exe, "1.2.0").unwrap();
        let after = shown();
        windows_registry::CURRENT_USER.remove_tree(&name).unwrap();
        tidy(&installed);
        tidy(&unzipped);
        assert_eq!(before, (true, None), "sorti du .zip, le jeu n'ouvre pas de fiche");
        assert_eq!(elsewhere.as_deref(), Some("1.0.1"), "une copie posée ailleurs ne parle pas pour l'installé");
        assert_eq!(after.as_deref(), Some("1.2.0"));
    }

    #[test]
    fn a_failed_swap_puts_everything_back() {
        let me = game(true);
        assert!(swap(&me.exe, &me.fresh(), &me.old()).is_err());
        assert_eq!(files(&me), ["Jeu.exe", NOTICE]);
        assert_eq!(read(&me, "Jeu.exe"), "ancien");
        tidy(&me);
    }
}
