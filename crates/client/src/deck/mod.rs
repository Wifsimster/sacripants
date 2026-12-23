//! Passer sa propre musique à l'autoradio : le dossier où on la range, le morceau que l'on choisit, et celui qui suit.
//!
//! L'hôte dit qui tient la platine. Tant que c'est nous, `needle` envoie le morceau en direct ; ce que l'on entend soi-même
//! prend le même chemin que chez les autres.

mod needle;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::window::FileDragAndDrop;
use game::offers::ARM;
use game::radio::SENT;
use game::{Act, BodyId, Item, PlayerId, Voice, tidy_title};
use net::{PLAYABLE, Unread};

use crate::cast::Shown;
use crate::hud::{Hud, Regions, Slot, dot};
use crate::labels::Bubbles;
use crate::menu::{Menu, Page};
use crate::party::Party;
use crate::script::Script;
use crate::settings;
use crate::stroll::Hero;
use crate::ui::{DEEP, Fonts, GOLD, PLUM, hex, row};
use crate::voice::{Talk, friends};
use needle::{Belt, Needle, Pick, Word};

/// Fichiers regardés dans le dossier, puis gardés : au-delà, on n'y retrouve plus rien.
const SEEN: usize = 5000;
const KEPT: usize = 200;
/// Secondes entre deux regards sur le dossier, tant que la page est ouverte.
const LOOK: f32 = 1.5;
/// Entre deux demandes à l'hôte, et combien avant de renoncer.
const ASK: f32 = 0.7;
const TIMES: u8 = 4;
/// Un fichier met plus de temps que cela à s'ouvrir : disque endormi, antivirus. On dit au moins que l'on a compris.
const SLOW: f32 = 0.7;
/// Et là, on renonce : un disque débranché, un dossier du réseau qui ne répond plus.
const LATE: f32 = 15.0;
/// Un morceau d'une demi-seconde qui recommence sans fin ne doit pas en lancer vingt.
const BREATH: f32 = 1.0;
/// La dernière note est partie en avance : on lui laisse le temps d'être entendue avant de rendre la platine.
const TAIL: f32 = 0.8;
/// Quand personne n'est à portée, une trame vide toutes les tant : l'hôte sait que l'on tient encore la platine.
const HOLD: u16 = 50;
/// Le titre se relit quand on revient à portée.
const NEAR: f32 = 14.0;
const AWAY: f32 = 22.0;
/// Par-dessus les écrans et les bornes, qui prennent toute la place.
const ABOVE: GlobalZIndex = GlobalZIndex(60);

pub struct DeckPlugin;

impl Plugin for DeckPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Deck>().add_systems(Update, (look, catch, spin, witness, announce).chain());
    }
}

/// Un fichier du dossier. Seul son nom se montre.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Song {
    pub path: PathBuf,
    pub name: String,
}

/// La musique de ce dossier, par ordre alphabétique. Ni liens, ni dossiers, ni rien de caché.
fn songs(dir: &Path) -> Vec<Song> {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten().take(SEEN).filter(|e| e.file_type().is_ok_and(|t| t.is_file()));
    let mut all: Vec<Song> = files
        .map(|e| e.path())
        .filter(|p| {
            let kind = p.extension().map(|e| e.to_string_lossy().to_lowercase());
            let hidden = p.file_name().is_none_or(|n| n.to_string_lossy().starts_with('.'));
            !hidden && kind.is_some_and(|k| PLAYABLE.contains(&k.as_str()))
        })
        .map(|path| Song { name: tidy_title(&path.file_stem().unwrap_or_default().to_string_lossy()), path })
        .collect();
    all.sort_by_cached_key(|s| (s.name.to_lowercase(), s.path.clone()));
    all.truncate(KEPT);
    all
}

/// Un morceau en route, de la demande à la dernière note.
struct Track {
    needle: Needle,
    /// Une fois ouvert : lequel, et son titre.
    song: Option<(PathBuf, String)>,
    /// Choisi à la main, et non enchaîné : il faut que l'hôte nous donne la platine.
    chosen: bool,
    /// Le premier du dossier qui veuille bien passer, et non celui-là précisément.
    any: bool,
    /// Ce que l'on a demandé, pour le dire s'il ne se lit pas.
    name: String,
    since: f32,
    asked: f32,
    times: u8,
    /// On a prévenu que cela traînait.
    told: bool,
    /// Quand sa dernière note est partie.
    over: Option<f32>,
}

#[derive(Resource)]
pub struct Deck {
    dir: PathBuf,
    /// Ce que contient le dossier, au dernier regard.
    pub songs: Vec<Song>,
    looks: Option<Mutex<Receiver<Vec<Song>>>>,
    looked: f32,
    /// Ce que l'on vient de choisir.
    wish: Option<PathBuf>,
    /// Lâchés ensemble sur la fenêtre : ils passent l'un après l'autre.
    queue: VecDeque<PathBuf>,
    /// Le dossier s'enchaîne derrière un morceau choisi dans la liste ; un fichier lâché sur la fenêtre passe seul.
    folder: bool,
    /// Celui qui s'ouvre, et celui qui passe : on entend le second jusqu'à ce que le premier soit prêt.
    next: Option<Track>,
    now: Option<Track>,
    belt: Arc<Mutex<Belt>>,
    /// Ce qui n'a pas marché, et depuis quand : la page de l'autoradio cache le coin où le jeu le dirait.
    wrong: Option<(String, f32)>,
    /// Ceux à qui notre musique parvient, et la même chose pour le fil qui l'envoie : s'il n'y a personne, elle reste ici.
    crowd: Vec<PlayerId>,
    heard: Arc<AtomicBool>,
    /// On vient de lever l'aiguille. L'hôte dit encore un instant que la platine est à nous : on ne l'écoute pas avant cette heure.
    lifted: bool,
    deaf: f32,
}

impl Default for Deck {
    fn default() -> Self {
        Self {
            dir: settings::songs(),
            songs: vec![],
            looks: None,
            looked: -LOOK,
            wish: None,
            queue: VecDeque::new(),
            folder: false,
            next: None,
            now: None,
            belt: Arc::default(),
            wrong: None,
            crowd: vec![],
            heard: Arc::default(),
            lifted: false,
            deaf: 0.0,
        }
    }
}

impl Deck {
    /// Passe ce fichier de la liste, puis la suite du dossier.
    pub fn choose(&mut self, k: usize) {
        self.ask(self.songs.get(k).map(|s| s.path.clone()).into_iter().collect());
        self.folder = true;
    }

    /// Passe ceux-là, l'un après l'autre, et rien derrière.
    fn ask(&mut self, files: VecDeque<PathBuf>) {
        (self.queue, self.folder, self.wrong) = (files, false, None);
        self.wish = self.queue.pop_front();
    }

    /// Notre musique passe, d'ici : l'aiguille est posée.
    pub fn on(&self) -> bool {
        self.now.is_some()
    }

    /// Lève l'aiguille tout de suite, et oublie ce qui devait suivre : l'hôte l'apprendra, mais on n'attend pas sa réponse.
    pub fn stop(&mut self) {
        (self.now, self.lifted) = (None, true);
        self.forget();
    }

    /// Oublie ce qui devait suivre : on a choisi une station.
    pub fn forget(&mut self) {
        (self.next, self.wish) = (None, None);
        self.queue.clear();
    }

    /// C'est celui-là que l'on passe.
    pub fn plays(&self, k: usize) -> bool {
        let on = self.now.as_ref().filter(|t| t.over.is_none()).and_then(|t| t.song.as_ref());
        on.zip(self.songs.get(k)).is_some_and(|(on, s)| on.0 == s.path)
    }

    /// Ce qui n'a pas marché, tant que c'est encore une nouvelle.
    pub fn wrong(&self, now: f32) -> Option<&str> {
        self.wrong.as_ref().filter(|w| now < w.1 + 7.0).map(|w| w.0.as_str())
    }

    /// Ouvre le dossier dans l'Explorateur, et le crée s'il le faut.
    pub fn open(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        #[cfg(windows)]
        let shell = {
            // Par son chemin complet : sinon, un `explorer.exe` déposé à côté du jeu passerait devant.
            let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
            Path::new(&windows).join("explorer.exe")
        };
        #[cfg(not(windows))]
        let shell = "xdg-open";
        Command::new(shell).arg(&self.dir).spawn().map(drop)
    }

    fn start(&mut self, pick: Pick, chosen: bool, send: impl Fn(Voice) + Send + 'static, now: f32) {
        let (name, any) = match &pick {
            Pick::This(path) => (needle::name(path), false),
            Pick::After(path, _) => (needle::name(path), true),
        };
        let needle = Needle::drop_on(pick, self.belt.clone(), send);
        self.next = Some(Track { needle, song: None, chosen, any, name, since: now, asked: -9.0, times: 0, told: false, over: None });
    }

    /// Une image de plus. `held` : le titre affiché, si la platine est à nous. Rend ce qu'il faut demander à l'hôte, et ce
    /// qu'il faut dire au joueur.
    fn turn(&mut self, held: Option<&str>, radio: BodyId, now: f32) -> (Option<Act>, Option<String>) {
        let (mut act, mut say) = (None, None);
        if std::mem::take(&mut self.lifted) {
            self.deaf = now + ASK * 2.0;
        }
        if held.is_none() {
            self.deaf = 0.0;
        }
        let held = held.filter(|_| now >= self.deaf);
        if let Some(t) = &mut self.next {
            let late = t.song.is_none() && now > t.since + LATE;
            match t.needle.hear().or(late.then_some(Word::Refused(Unread::Slow))) {
                Some(Word::Ready(path, title)) => t.song = Some((path, title)),
                Some(Word::Refused(why)) => {
                    say = (!t.any).then(|| refusal(&t.name, why));
                    // Plus rien ne se laisse lire à la suite : on rend la platine.
                    act = (t.any && held.is_some()).then_some(Act::Tune(radio, 0));
                    // De plusieurs fichiers lâchés ensemble, un mauvais n'emporte pas les autres.
                    if t.chosen {
                        self.wish = self.queue.pop_front();
                    }
                    self.next = None;
                }
                Some(Word::Over) => self.next = None,
                None => {}
            }
        }
        if let Some(t) = &mut self.next
            && let Some((_, title)) = &t.song
        {
            if held.is_some_and(|h| !t.chosen || h == title) {
                t.needle.go();
                t.since = now;
                self.now = self.next.take();
            } else if !t.chosen {
                // Quelqu'un a changé de musique pendant que l'on préparait la suite.
                self.next = None;
            } else if now > t.asked + ASK {
                if t.times < TIMES {
                    act = Some(Act::Spin(radio, title.clone()));
                    (t.asked, t.times) = (now, t.times + 1);
                } else {
                    say = Some("L'autoradio est trop loin, ou quelqu'un d'autre y tient beaucoup.".into());
                    self.next = None;
                }
            }
        }
        match (&mut self.now, held) {
            // Un autre programme, un choc, quelqu'un d'autre : on lève l'aiguille.
            (Some(_), None) => {
                self.now = None;
                self.queue.clear();
            }
            (Some(t), Some(held)) => {
                if t.over.is_none() && t.needle.hear() == Some(Word::Over) {
                    t.over = Some(now);
                }
                if let Some((_, title)) = t.song.as_ref().filter(|s| s.1 != held && now > t.asked + ASK * 2.0) {
                    act = act.or(Some(Act::Track(title.clone())));
                    t.asked = now;
                }
            }
            _ => {}
        }
        if self.done(now) {
            self.now = None;
            act = held.map(|_| Act::Tune(radio, 0));
        }
        if let Some(text) = &say {
            self.wrong = Some((text.clone(), now));
        }
        if let Some(t) = self.next.as_mut().filter(|t| t.chosen && t.song.is_none() && !t.told && now > t.since + SLOW) {
            t.told = true;
            say = Some(format!("On cherche « {} »…", t.name));
        }
        (act, say)
    }

    /// Le dernier fichier lâché sur la fenêtre est fini : rien ne passe derrière.
    fn done(&self, now: f32) -> bool {
        let last = !self.folder && self.next.is_none() && self.wish.is_none() && self.queue.is_empty();
        last && self.now.as_ref().and_then(|t| t.over).is_some_and(|at| now > at + TAIL)
    }

    /// Le morceau est fini : ce qui passe ensuite.
    fn follow(&mut self, now: f32) -> Option<Pick> {
        let t = self.now.as_ref().filter(|t| t.over.is_some() && self.next.is_none() && now > t.since + BREATH)?;
        let (path, _) = t.song.clone()?;
        self.queue.pop_front().map(Pick::This).or_else(|| self.folder.then(|| Pick::After(path, self.dir.clone())))
    }
}

/// Où vont les trames : dans notre propre file, et aux autres, qui entendent la même chose.
fn outlet(party: &Party, heard: &Arc<AtomicBool>) -> Option<impl Fn(Voice) + Send + 'static> {
    let heard = heard.clone();
    let (me, mouth, tunes) = (party.me, party.mouth()?, party.tunes()?);
    Some(move |v: Voice| {
        tunes.push(me, v.clone());
        sent(v, heard.load(Relaxed)).into_iter().for_each(|v| mouth.sing(v));
    })
}

/// Ce qui part vraiment. Pour personne : rien, ou une trame vide de temps en temps. La fin d'un morceau, elle, se dit toujours.
fn sent(v: Voice, heard: bool) -> Option<Voice> {
    if heard || v.sound.is_empty() { Some(v) } else { v.nth.is_multiple_of(HOLD).then(|| Voice { sound: vec![], ..v }) }
}

/// Ceux à qui l'hôte fait suivre ce que l'on passe, d'après les positions qu'il nous donne. `None` : on ne sait pas encore d'où
/// vient le son.
fn crowd(party: &Party, radio: BodyId) -> Option<Vec<PlayerId>> {
    let holder = party.state.as_ref()?.holder(radio);
    let from = party.at(holder.map_or(radio, |h| h as BodyId))?.at;
    let near = |id: PlayerId| party.at(id as BodyId).is_none_or(|p| p.at.distance(from) < SENT);
    Some(friends(party).map(|p| p.id).filter(|id| near(*id)).collect())
}

fn refusal(name: &str, why: Unread) -> String {
    match why {
        Unread::Missing => format!("« {name} » : il n'y a pas de fichier à lire ici."),
        Unread::Huge => format!("« {name} » est bien trop gros pour une chanson."),
        Unread::Garbled => format!("« {name} » n'est pas une musique que l'autoradio sait lire."),
        Unread::Slow => format!("« {name} » met trop longtemps à s'ouvrir."),
    }
}

/// L'autoradio, si on le porte ou si l'on est devant. L'hôte vérifie de son côté.
fn at_hand(party: &Party, shown: &Shown, hero: &Hero) -> Option<BodyId> {
    let state = party.state.as_ref()?;
    let radio = state.props.iter().find(|p| p.item == Item::Boombox)?.id;
    match state.holder(radio) {
        Some(who) => (who == party.me).then_some(radio),
        None => shown.0.get(&radio).filter(|at| at.distance(hero.walker.at) < ARM + 0.6).map(|_| radio),
    }
}

/// Regarde ce qu'il y a dans le dossier, hors du fil du jeu : il peut être au bout du réseau.
fn look(time: Res<Time>, menu: Res<Menu>, mut deck: ResMut<Deck>) {
    let now = time.elapsed_secs();
    let seen = deck.looks.as_mut().and_then(|l| l.get_mut().ok()?.try_recv().ok());
    if let Some(list) = seen {
        deck.looks = None;
        if deck.songs != list {
            deck.songs = list;
        }
    }
    if menu.page != Page::Radio || deck.looks.is_some() && now < deck.looked + LOOK * 20.0 || now < deck.looked + LOOK {
        return;
    }
    let (tell, looks) = channel();
    let dir = deck.dir.clone();
    let went = std::thread::Builder::new().name("dossier".into()).spawn(move || drop(tell.send(songs(&dir))));
    (deck.looks, deck.looked) = (went.ok().map(|_| Mutex::new(looks)), now);
}

/// Un fichier lâché sur la fenêtre.
fn catch(
    time: Res<Time>,
    (party, shown, hero): (Res<Party>, Res<Shown>, Res<Hero>),
    mut drops: MessageReader<FileDragAndDrop>,
    (mut deck, mut hud): (ResMut<Deck>, ResMut<Hud>),
) {
    let files: VecDeque<PathBuf> = drops
        .read()
        .filter_map(|d| match d {
            FileDragAndDrop::DroppedFile { path_buf, .. } => Some(path_buf.clone()),
            _ => None,
        })
        .take(KEPT)
        .collect();
    if files.is_empty() || !party.ready() {
        return;
    }
    if at_hand(&party, &shown, &hero).is_none() {
        let text = "Pour passer un morceau, il faut être devant l'autoradio, ou le porter.";
        return hud.say(text, time.elapsed_secs());
    }
    deck.ask(files);
}

/// Fait avancer la platine.
fn spin(time: Res<Time>, party: Res<Party>, (mut deck, mut hud): (ResMut<Deck>, ResMut<Hud>)) {
    let now = time.elapsed_secs();
    let radio = party.state.as_ref().and_then(|s| s.props.iter().find(|p| p.item == Item::Boombox)).map(|p| p.id);
    let Some((state, radio)) = party.state.as_ref().zip(radio) else {
        if deck.now.is_some() || deck.next.is_some() || deck.wish.is_some() {
            deck.stop();
        }
        return;
    };
    // Le temps d'une image, l'autoradio peut n'être nulle part : on garde ce que l'on savait. Au départ, on suppose que tous écoutent.
    let near = crowd(&party, radio).or_else(|| (!deck.on()).then(|| friends(&party).map(|p| p.id).collect()));
    if let Some(near) = near.filter(|n| *n != deck.crowd) {
        deck.crowd = near;
    }
    deck.heard.store(!deck.crowd.is_empty(), Relaxed);
    let held = state.fixtures.deck.as_ref().filter(|d| d.who == party.me).map(|d| d.title.as_str());
    if let Some((path, send)) = deck.wish.take().zip(outlet(&party, &deck.heard)) {
        deck.start(Pick::This(path), true, send, now);
    }
    let (act, say) = deck.turn(held, radio, now);
    act.into_iter().for_each(|a| party.act(a));
    if let Some(text) = say {
        hud.say(&text, now);
    }
    if let Some((pick, send)) = deck.follow(now).zip(outlet(&party, &deck.heard)) {
        deck.start(pick, false, send, now);
    }
}

/// Ce que dit le témoin, selon ceux à qui notre musique parvient.
fn light(near: &[&str]) -> String {
    let who = match near {
        [] => "personne d'autre à portée".into(),
        [one] => format!("{one} peut l'entendre"),
        _ => format!("{} joueurs peuvent l'entendre", near.len()),
    };
    format!("Votre musique passe : {who}")
}

/// Tant que notre musique passe, c'est écrit tout en bas de l'écran, où que l'on soit et quelle que soit la page : on peut l'avoir
/// lancée d'ici et l'oublier là-bas. Rien d'autre ne descend jusqu'au bord ; le témoin du micro, lui, est au milieu.
fn witness(mut commands: Commands, (party, fonts, deck): (Res<Party>, Res<Fonts>, Res<Deck>), mut regions: ResMut<Regions>) {
    let text = deck.on().then(|| light(&deck.crowd.iter().map(|id| party.name(*id)).collect::<Vec<_>>()));
    regions.keep(&mut commands, Slot::Song, text.clone(), |commands, _| {
        let tab = Node {
            position_type: PositionType::Absolute,
            left: px(34),
            bottom: px(0),
            height: px(27),
            padding: UiRect::axes(px(14), px(0)),
            border: UiRect { left: px(3), right: px(3), top: px(3), bottom: px(0) },
            border_radius: BorderRadius::top(px(12)),
            ..row(9.0)
        };
        commands
            .spawn((tab, BackgroundColor(hex(PLUM)), BorderColor::all(hex(DEEP)), ABOVE, Pickable::IGNORE))
            .with_children(|p| {
                dot(p, GOLD, 13.0);
                p.spawn(fonts.label(text.as_deref().unwrap_or(""), 17.0, 0xffffff));
            })
            .id()
    });
}

/// Ce que l'on dit d'un morceau qui passe.
pub fn caption(name: &str, title: &str) -> String {
    format!("{name} passe «\u{202f}{title}\u{202f}»")
}

/// Au-dessus de l'autoradio, le titre se lit quand il change, et quand on s'en approche.
fn announce(
    (party, shown, hero, talk): (Res<Party>, Res<Shown>, Res<Hero>, Res<Talk>),
    mut bubbles: ResMut<Bubbles>,
    mut told: Local<Option<(PlayerId, String)>>,
) {
    let on = party.state.as_ref().and_then(|s| {
        let d = s.fixtures.deck.as_ref().filter(|d| !talk.mutes(&party, d.who))?;
        let radio = s.props.iter().find(|p| p.item == Item::Boombox)?.id;
        let holder = s.holder(radio);
        let at = *shown.0.get(&holder.map_or(radio, |h| h as BodyId))?;
        Some((d, holder.is_none().then_some(radio), at))
    });
    let Some((d, radio, at)) = on else { return *told = None };
    let far = at.distance(hero.walker.at);
    if far > AWAY {
        *told = None;
    } else if far < NEAR && told.as_ref().is_none_or(|t| (t.0, &t.1) != (d.who, &d.title)) {
        let text = caption(party.name(d.who), &d.title);
        match radio {
            Some(id) => bubbles.say(id, &text),
            // Porté, il se lit au-dessus du porteur, sans que celui-ci ait l'air de le dire.
            None => bubbles.shout(at + Vec3::Y * 2.1, &text),
        }
        *told = Some((d.who, d.title.clone()));
    }
}

/// Pendant un essai, rien ne s'ouvre chez qui travaille sur la même machine.
pub fn visit(deck: Res<Deck>, script: Option<Res<Script>>) {
    let done = if script.is_some() { std::fs::create_dir_all(&deck.dir) } else { deck.open() };
    match done {
        Ok(()) => info!("dossier de musique ouvert"),
        Err(e) => warn!("dossier de musique : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::needle::tests::{Attic, silent};
    use super::*;

    /// Une platine et l'hôte qu'elle a en face, sans réseau ni fenêtre.
    struct Bench {
        deck: Deck,
        /// Ce que l'hôte affiche, si la platine est à nous.
        held: Option<String>,
        /// Ce que l'on a demandé, et ce que l'on a dit au joueur.
        asked: Vec<Act>,
        said: Vec<String>,
        now: f32,
    }

    const RADIO: BodyId = 80;

    impl Bench {
        fn new(attic: &Attic) -> Self {
            let deck = Deck { dir: attic.0.clone(), songs: songs(&attic.0), ..default() };
            Self { deck, held: None, asked: vec![], said: vec![], now: 100.0 }
        }
        /// Joue jusqu'à ce que ceci soit vrai, l'hôte acceptant ou non ce qu'on lui demande.
        fn until(&mut self, host: bool, what: impl Fn(&Bench) -> bool) {
            let since = Instant::now();
            while !what(self) {
                assert!(since.elapsed() < Duration::from_secs(20), "{:?} {:?} {:?}", self.held, self.asked, self.said);
                std::thread::sleep(Duration::from_millis(4));
                self.now += 0.05;
                if let Some(path) = self.deck.wish.take() {
                    self.deck.start(Pick::This(path), true, |_| {}, self.now);
                }
                let (act, say) = self.deck.turn(self.held.as_deref(), RADIO, self.now);
                // Une machine à la peine peut mettre longtemps à ouvrir un fichier : ce n'est pas ce que l'on regarde ici.
                self.said.extend(say.filter(|s| !s.starts_with("On cherche")));
                if let Some(act) = act {
                    match &act {
                        Act::Spin(RADIO, title) if host => self.held = Some(title.clone()),
                        Act::Track(title) if host && self.held.is_some() => self.held = Some(title.clone()),
                        Act::Tune(RADIO, 0) => self.held = None,
                        _ => {}
                    }
                    self.asked.push(act);
                }
                if let Some(pick) = self.deck.follow(self.now) {
                    self.deck.start(pick, false, |_| {}, self.now);
                }
            }
        }
        fn playing(&self) -> Option<&str> {
            self.deck.now.as_ref().filter(|t| t.over.is_none())?.song.as_ref().map(|s| s.1.as_str())
        }
    }

    #[test]
    fn the_folder_lists_music_and_nothing_else() {
        let attic = Attic::new("liste");
        for name in ["zèbre.MP3", "Abeille.flac", "mouche.ogg", "photo.jpg", "sans", ".cachée.mp3", "a\u{202e}b.wav"] {
            attic.put(name, b"peu importe");
        }
        std::fs::create_dir(attic.0.join("dossier.mp3")).unwrap();
        let names: Vec<String> = songs(&attic.0).into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["ab", "Abeille", "mouche", "zèbre"]);
        assert!(songs(&attic.0.join("nulle part")).is_empty());
        (0..KEPT + 20).for_each(|k| drop(attic.put(&format!("{k}.mp3"), b"")));
        assert_eq!(songs(&attic.0).len(), KEPT);
    }

    /// On choisit, l'hôte dit oui, cela joue ; à la fin, le suivant ; et le dernier ramène au premier.
    #[test]
    fn one_song_follows_another() {
        let attic = Attic::new("enchaine");
        ["a", "b"].iter().for_each(|n| drop(attic.note(&format!("{n}.wav"), 440.0, 0.4)));
        let mut b = Bench::new(&attic);
        b.deck.choose(0);
        b.until(true, |b| b.playing() == Some("a"));
        assert_eq!(b.asked, [Act::Spin(RADIO, "a".into())]);
        assert!(b.deck.plays(0) && !b.deck.plays(1));
        b.until(true, |b| b.held.as_deref() == Some("b") && b.playing() == Some("b"));
        assert_eq!(b.asked[1..], [Act::Track("b".into())], "la platine est déjà à nous : seul le titre change");
        b.until(true, |b| b.held.as_deref() == Some("a") && b.playing() == Some("a"));
        // Un seul fichier : il recommence.
        attic.put("b.wav", b"");
        let n = b.asked.len();
        b.until(true, |b| b.deck.now.as_ref().is_some_and(|t| t.over.is_some()));
        b.until(true, |b| b.playing() == Some("a"));
        assert_eq!(b.asked.len(), n, "même titre, rien à redire");
        // Tout disparaît : la platine est rendue.
        drop(std::fs::remove_dir_all(&attic.0));
        b.until(true, |b| b.asked.last() == Some(&Act::Tune(RADIO, 0)) && b.deck.now.is_none());
        assert!(b.said.is_empty(), "{:?}", b.said);
    }

    #[test]
    fn losing_the_deck_lifts_the_needle() {
        let attic = Attic::new("perdu");
        ["a", "b", "c"].iter().for_each(|n| drop(attic.note(&format!("{n}.wav"), 440.0, 8.0)));
        let mut b = Bench::new(&attic);
        // Trois fichiers lâchés ensemble : le premier passe, les autres attendent.
        b.deck.ask(b.deck.songs.iter().map(|s| s.path.clone()).collect());
        b.until(true, |b| b.playing() == Some("a"));
        assert_eq!(b.deck.queue.len(), 2);
        // On en choisit un autre : le premier passe jusqu'à ce que l'hôte ait dit oui.
        b.deck.choose(1);
        b.until(false, |b| b.asked.len() == 2);
        assert_eq!(b.playing(), Some("a"));
        b.until(true, |b| b.playing() == Some("b"));
        b.held = None;
        b.until(true, |b| b.deck.now.is_none());
        assert!(b.deck.next.is_none() && b.deck.queue.is_empty() && b.said.is_empty());
    }

    /// Un fichier lâché sur la fenêtre passe seul : le dossier ne s'enchaîne pas derrière, et la platine est rendue.
    #[test]
    fn what_is_dropped_on_the_window_plays_alone() {
        let attic = Attic::new("seul");
        ["a", "b", "c"].iter().for_each(|n| drop(attic.note(&format!("{n}.wav"), 440.0, 0.4)));
        let mut b = Bench::new(&attic);
        b.deck.ask(b.deck.songs[..2].iter().map(|s| s.path.clone()).collect());
        b.until(true, |b| b.playing() == Some("a"));
        b.until(true, |b| b.playing() == Some("b"));
        b.until(true, |b| b.asked.last() == Some(&Act::Tune(RADIO, 0)));
        assert!(!b.deck.on() && b.deck.next.is_none() && b.said.is_empty(), "{:?}", b.said);
        let n = b.asked.len();
        let end = b.now + 5.0;
        b.until(true, |b| b.now > end);
        assert!(b.asked.len() == n && b.deck.next.is_none(), "{:?}", b.asked);
    }

    /// Éteindre n'attend pas l'hôte : même s'il ne répond jamais, l'aiguille est levée et rien ne reprend.
    #[test]
    fn stopping_does_not_wait_for_the_host() {
        let attic = Attic::new("stop");
        ["a", "b"].iter().for_each(|n| drop(attic.note(&format!("{n}.wav"), 440.0, 8.0)));
        let mut b = Bench::new(&attic);
        b.deck.choose(0);
        b.until(true, |b| b.playing() == Some("a"));
        b.deck.choose(1);
        b.deck.stop();
        assert!(!b.deck.on());
        let (n, end) = (b.asked.len(), b.now + 20.0);
        b.until(false, |b| b.now > end);
        assert!(b.held.is_some() && !b.deck.on() && b.deck.next.is_none() && b.asked.len() == n, "{:?}", b.asked);
        // Ce que l'on choisit ensuite passe normalement.
        b.held = None;
        b.deck.choose(1);
        b.until(true, |b| b.playing() == Some("b"));
        // Le même, aussitôt : l'hôte dit encore que la platine est à nous, mais il va la reprendre. On la lui redemande.
        let n = b.asked.len();
        b.deck.stop();
        b.deck.choose(1);
        b.until(true, |b| b.playing() == Some("b"));
        assert!(b.asked.len() > n && b.asked[n..].iter().all(|a| *a == Act::Spin(RADIO, "b".into())), "{:?}", b.asked);
        // Une station à la place : ce qui s'ouvrait est oublié, ce qui passe attend la réponse de l'hôte.
        b.deck.choose(0);
        b.deck.forget();
        let end = b.now + 3.0;
        b.until(true, |b| b.now > end);
        assert!(b.playing() == Some("b") && b.deck.next.is_none());
    }

    #[test]
    fn nothing_leaves_when_nobody_is_near() {
        let v = |nth: u16, sound: &[u8]| Voice { nth, sound: sound.to_vec() };
        assert_eq!(sent(v(7, b"la"), true), Some(v(7, b"la")));
        assert_eq!(sent(v(7, b"la"), false), None);
        assert_eq!(sent(v(7, b""), false), Some(v(7, b"")), "la fin se dit toujours");
        // De quoi garder la platine : sans nouvelles, l'hôte finit par la reprendre.
        let gone: Vec<Voice> = (0..=u16::MAX).filter_map(|n| sent(v(n, b"la"), false)).collect();
        assert!(gone.iter().all(|v| v.sound.is_empty()));
        assert!(gone.windows(2).all(|w| (w[1].nth - w[0].nth) as u32 * game::talk::VOICE_MS as u32 <= 1000));
        assert!(gone.len() < 1400);
    }

    #[test]
    fn the_witness_says_who_can_hear() {
        assert_eq!(light(&[]), "Votre musique passe : personne d'autre à portée");
        assert_eq!(light(&["Nina"]), "Votre musique passe : Nina peut l'entendre");
        assert_eq!(light(&["Nina", "Zoé"]), "Votre musique passe : 2 joueurs peuvent l'entendre");
    }

    #[test]
    fn a_slow_disk_is_mentioned_once_then_given_up() {
        let mut deck = Deck::default();
        let (needle, words) = silent();
        let name = "long.mp3".to_string();
        deck.next =
            Some(Track { needle, song: None, chosen: true, any: false, name, since: 5.0, asked: -9.0, times: 0, told: false, over: None });
        assert_eq!(deck.turn(None, RADIO, 5.5), (None, None));
        assert_eq!(deck.turn(None, RADIO, 6.0), (None, Some("On cherche « long.mp3 »…".into())));
        assert_eq!(deck.turn(None, RADIO, 6.5), (None, None));
        assert!(deck.wrong(6.5).is_none(), "rien n'a raté");
        words.send(Word::Ready("long.mp3".into(), "Long".into())).unwrap();
        assert_eq!(deck.turn(None, RADIO, 7.0), (Some(Act::Spin(RADIO, "Long".into())), None));
        // Celui-là ne s'ouvrira jamais : on le dit, et l'on n'y pense plus.
        let (needle, _words) = silent();
        deck.next = Some(Track {
            needle,
            song: None,
            chosen: true,
            any: false,
            name: "mort.mp3".into(),
            since: 10.0,
            asked: -9.0,
            times: 0,
            told: true,
            over: None,
        });
        assert_eq!(deck.turn(None, RADIO, 10.0 + LATE), (None, None));
        let said = deck.turn(None, RADIO, 10.1 + LATE).1.unwrap();
        assert!(said.contains("« mort.mp3 »") && deck.next.is_none() && deck.wrong(10.2 + LATE).is_some(), "{said}");
    }

    #[test]
    fn a_no_is_explained_and_costs_nothing() {
        let attic = Attic::new("refus");
        attic.note("bon.wav", 440.0, 8.0);
        let bad = attic.put("faux.mp3", &[0x55; 6000]);
        let mut b = Bench::new(&attic);
        b.deck.choose(0);
        b.until(true, |b| b.playing() == Some("bon"));
        // Un faux morceau n'arrête pas celui qui passe.
        b.deck.ask([bad.clone()].into());
        b.until(true, |b| !b.said.is_empty());
        assert!(b.said[0].contains("« faux.mp3 »") && !b.said[0].contains("platine"), "{}", b.said[0]);
        assert!(b.playing() == Some("bon") && b.deck.wrong(b.now).is_some() && b.deck.wrong(b.now + 60.0).is_none());
        // Lâché avec un bon, il lui laisse la place.
        let good = attic.note("autre.wav", 440.0, 8.0);
        b.deck.ask([bad, good].into());
        b.until(true, |b| b.playing() == Some("autre"));
        assert_eq!(b.said.len(), 2);
        // Au milieu d'une file, on le saute sans rendre la platine.
        let (short, last) = (attic.note("court.wav", 440.0, 0.3), attic.note("fin.wav", 440.0, 8.0));
        b.deck.ask([short, b.deck.dir.join("faux.mp3"), last].into());
        b.until(true, |b| b.playing() == Some("fin"));
        assert!(b.said.len() == 3 && !b.asked.contains(&Act::Tune(RADIO, 0)), "{:?} {:?}", b.said, b.asked);
        // Et l'hôte peut toujours refuser : on n'insiste pas sans fin.
        let mut b = Bench::new(&attic);
        b.deck.choose(0);
        b.until(false, |b| !b.said.is_empty());
        assert!(b.asked.len() == TIMES as usize && b.deck.next.is_none() && b.playing().is_none());
    }
}
