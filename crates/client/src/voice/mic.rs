//! Le micro. Il n'est ouvert que pendant que l'on tient la touche, et sur un fil à part : une carte son qui se fait
//! prier ne doit jamais figer l'image.
//!
//! Chaque appui porte un numéro. Un ordre qui a traîné, le temps qu'un casque sans fil se réveille, ne vaut que pour le
//! sien : l'appui suivant n'est peut-être pas destiné aux mêmes gens.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{
    AtomicBool, AtomicU32,
    Ordering::{Relaxed, SeqCst},
};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use game::Voice;
use game::talk::VOICE_MS;

use super::codec::{FRAME, Leveler, Packer, Pcm, RATE, Resampler, loudness};

/// D'où vient la voix.
#[derive(Clone, PartialEq, Debug)]
pub enum Source {
    /// Le micro qui porte cet identifiant, ou celui de Windows si c'est vide.
    Real(String),
    /// Une voix de synthèse, pour les essais : ils n'ouvrent jamais le vrai micro.
    Fake,
}

/// Un micro branché. Deux micros s'appellent souvent pareil : le nom se lit, l'identifiant retrouve.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Micro {
    pub id: String,
    pub name: String,
}

/// Le jeu doit donner signe de vie plus souvent que cela, sinon le micro se ferme de lui-même.
const PULSE: Duration = Duration::from_millis(700);
/// Un micro qui ne donne rien du tout pendant ce temps est coupé quelque part.
const MUTE: usize = RATE as usize * 3 / 2;
/// Trames au bout desquelles le micro se ferme quoi qu'il arrive : une minute sans reprendre son souffle, c'est une touche
/// coincée ou un livre posé sur le clavier.
const LONGEST: usize = 60 * 1000 / VOICE_MS;

struct Shared {
    /// Le numéro de l'appui en cours ; zéro quand la touche est relâchée.
    turn: AtomicU32,
    /// Le dernier appui dont le fil du micro a fini de s'occuper.
    over: AtomicU32,
    pulse: Mutex<Instant>,
    patience: Duration,
    /// Le micro écoute, là, maintenant.
    open: AtomicBool,
    loud: AtomicU32,
    trouble: Mutex<Option<&'static str>>,
    /// Rien tant que personne n'a regardé.
    list: Mutex<Option<Vec<Micro>>>,
}

/// Pourquoi l'on s'arrête : parce que la touche est relâchée, ou pour une raison à dire.
type Stop = Option<&'static str>;

impl Shared {
    fn new(patience: Duration) -> Self {
        Self {
            turn: AtomicU32::new(0),
            over: AtomicU32::new(0),
            pulse: Mutex::new(Instant::now()),
            patience,
            open: AtomicBool::new(false),
            loud: AtomicU32::new(0),
            trouble: Mutex::new(None),
            list: Mutex::new(None),
        }
    }
    /// Cet appui-là dure encore.
    fn mine(&self, turn: u32) -> bool {
        self.turn.load(SeqCst) == turn
    }
    fn go_on(&self, turn: u32) -> Result<(), Stop> {
        match () {
            _ if !self.mine(turn) => Err(None),
            _ if !self.pulse.lock().is_ok_and(|p| p.elapsed() < self.patience) => Err(Some(FROZE)),
            _ => Ok(()),
        }
    }
    fn complain(&self, what: &'static str) {
        if let Ok(mut t) = self.trouble.lock() {
            *t = Some(what);
        }
    }
}

/// Le témoin : allumé tant que ceci existe, et éteint quoi qu'il soit arrivé entre-temps.
struct Lit<'a>(&'a Shared);

impl<'a> Lit<'a> {
    fn new(me: &'a Shared) -> Self {
        me.open.store(true, SeqCst);
        Self(me)
    }
}

impl Drop for Lit<'_> {
    fn drop(&mut self) {
        self.0.loud.store(0, Relaxed);
        self.0.open.store(false, SeqCst);
    }
}

type Say = Box<dyn Fn(Voice) + Send>;

enum Order {
    Talk(u32, Source, Say),
    Look,
}

pub struct Mic {
    orders: Option<Sender<Order>>,
    /// Le numéro du dernier appui.
    last: u32,
    me: Arc<Shared>,
}

impl Default for Mic {
    fn default() -> Self {
        Self::patient(PULSE)
    }
}

impl Mic {
    fn patient(patience: Duration) -> Self {
        Self { orders: None, last: 0, me: Arc::new(Shared::new(patience)) }
    }
    fn order(&mut self, what: Order) {
        // Le fil ne naît que pour qui s'en sert.
        let me = &self.me;
        let orders = self.orders.get_or_insert_with(|| {
            let ((tx, rx), me) = (channel(), me.clone());
            if let Err(e) = thread::Builder::new().name("micro".into()).spawn(move || work(&rx, &me)) {
                bevy::log::warn!("micro : {e}");
            }
            tx
        });
        if orders.send(what).is_err() {
            // Pas de fil, pas de micro. Le prochain appui en demandera un autre.
            self.orders = None;
            self.me.complain(SULKS);
            self.me.over.store(self.last, SeqCst);
        }
    }
    /// La touche vient d'être enfoncée.
    pub fn press(&mut self, from: Source, say: impl Fn(Voice) + Send + 'static) {
        self.last = self.last.wrapping_add(1).max(1);
        self.hold();
        self.me.turn.store(self.last, SeqCst);
        self.order(Order::Talk(self.last, from, Box::new(say)));
    }
    /// À chaque image, tant qu'elle l'est.
    pub fn hold(&self) {
        if let Ok(mut p) = self.me.pulse.lock() {
            *p = Instant::now();
        }
    }
    pub fn release(&self) {
        self.me.turn.store(0, SeqCst);
    }
    /// Le micro écoute, que l'on tienne encore la touche ou non.
    pub fn open(&self) -> bool {
        self.me.open.load(SeqCst)
    }
    /// Le dernier appui n'aura plus rien : le micro s'est refermé, ou ne s'est jamais ouvert.
    pub fn over(&self) -> bool {
        self.me.over.load(SeqCst) == self.last
    }
    /// La force de notre propre voix.
    pub fn loud(&self) -> f32 {
        if self.open() { f32::from_bits(self.me.loud.load(Relaxed)) } else { 0.0 }
    }
    /// Ce qui ne va pas, une seule fois.
    pub fn trouble(&self) -> Option<&'static str> {
        self.me.trouble.lock().ok()?.take()
    }
    /// Fait la liste des micros branchés, sans en ouvrir aucun. Elle arrive quand elle peut.
    pub fn look(&mut self) {
        self.order(Order::Look);
    }
    pub fn list(&self) -> Option<Vec<Micro>> {
        self.me.list.lock().ok()?.clone()
    }
}

const NONE: &str = "Aucun micro. Branchez-en un, ou choisissez-le dans Réglages, Voix.";
const DENIED: &str = "Windows refuse le micro. Cela se change dans ses Paramètres : Confidentialité, Microphone.";
const SULKS: &str = "Le micro ne répond pas. Un autre programme le garde peut-être pour lui.";
const SILENT: &str = "Le micro ne donne que du silence. Est-il coupé, ou interdit dans les Paramètres de Windows ?";
const LOST: &str = "Le micro vient de se débrancher.";
const OTHER: &str = "Le micro choisi dans les réglages n'est pas branché : c'est celui de Windows qui écoute.";
const FROZE: &str = "Le jeu s'est figé un instant : le micro s'est fermé. Appuyez de nouveau pour parler.";
const LONG: &str = "Une minute sans lâcher la touche : le micro s'est fermé. Appuyez de nouveau pour parler.";

/// Ce que dit Windows, en français et sans le numéro de l'erreur.
fn explain(e: &str) -> &'static str {
    let e = e.to_lowercase();
    let any = |all: &[&str]| all.iter().any(|w| e.contains(w));
    match () {
        // Le numéro d'abord : la phrase, elle, est dans la langue de Windows.
        _ if any(&["80070005", "denied", "refus", "permission"]) => DENIED,
        _ if any(&["no longer available", "88890004", "80070490"]) => NONE,
        _ => SULKS,
    }
}

fn work(orders: &Receiver<Order>, me: &Shared) {
    let mut nth = 0u16;
    while let Ok(order) = orders.recv() {
        let (turn, stop) = match order {
            Order::Look => (0, safely(|| look(me))),
            Order::Talk(turn, Source::Fake, say) => (turn, safely(|| capture(&mut Fake, turn, me, &say, &mut nth))),
            Order::Talk(turn, Source::Real(wanted), say) => {
                (turn, safely(|| capture(&mut Real { wanted, found: None }, turn, me, &say, &mut nth)))
            }
        };
        if let Some(why) = stop {
            me.complain(why);
        }
        if turn != 0 {
            me.over.store(turn, SeqCst);
        }
    }
}

/// Une carte son retirée au mauvais moment fait paniquer jusqu'à sa bibliothèque : cela ne doit emporter ni ce fil, ni le jeu.
fn safely(f: impl FnOnce() -> Result<(), Stop>) -> Stop {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(Err(Some(SULKS))).err().flatten()
}

/// Ce que fait un micro, dans l'ordre. Chaque étape peut durer : un casque sans fil met parfois des secondes à se réveiller.
trait Card {
    type Flow;
    fn find(&mut self, me: &Shared) -> Result<(), &'static str>;
    /// Prépare le flux, et dit sa cadence. Rien n'est encore écouté.
    fn build(&mut self, to: SyncSender<Vec<f32>>) -> Result<(Self::Flow, u32), &'static str>;
    fn play(&mut self, flow: &Self::Flow) -> Result<(), &'static str>;
}

/// Ouvre le micro pour cet appui, et lui seul. Entre deux étapes, on vérifie qu'il dure encore.
fn capture(card: &mut impl Card, turn: u32, me: &Shared, say: &dyn Fn(Voice), nth: &mut u16) -> Result<(), Stop> {
    me.go_on(turn)?;
    card.find(me)?;
    me.go_on(turn)?;
    let (to, from) = sync_channel(64);
    // Déclaré avant le flux, donc éteint après sa fermeture.
    let _lit;
    let (flow, rate) = card.build(to)?;
    me.go_on(turn)?;
    _lit = Lit::new(me);
    card.play(&flow)?;
    Err(talk(&from, rate, turn, me, say, nth))
}

/// Le seul chemin vers les vrais micros. Aucun essai ne le prend, pas même pour en faire la liste.
fn card() -> cpal::Host {
    if cfg!(test) {
        panic!("un essai ne touche jamais aux vrais micros");
    }
    cpal::default_host()
}

struct Real {
    wanted: String,
    found: Option<(cpal::Device, cpal::SupportedStreamConfig)>,
}

impl Card for Real {
    type Flow = cpal::Stream;

    fn find(&mut self, me: &Shared) -> Result<(), &'static str> {
        let host = card();
        let wanted = Some(&self.wanted).filter(|w| !w.is_empty());
        let mine = wanted.and_then(|w| host.input_devices().ok()?.find(|d| id(d).as_ref() == Some(w)));
        let lost = wanted.is_some() && mine.is_none();
        let device = mine.or_else(|| host.default_input_device()).ok_or(NONE)?;
        if lost {
            me.complain(OTHER);
        }
        let how = device.default_input_config().map_err(|e| explain(&e.to_string()))?;
        self.found = Some((device, how));
        Ok(())
    }

    fn build(&mut self, to: SyncSender<Vec<f32>>) -> Result<(cpal::Stream, u32), &'static str> {
        let (device, how) = self.found.as_ref().ok_or(NONE)?;
        let set = how.config();
        let stream = match how.sample_format() {
            SampleFormat::F32 => listen::<f32>(device, &set, to),
            SampleFormat::I16 => listen::<i16>(device, &set, to),
            SampleFormat::I32 => listen::<i32>(device, &set, to),
            SampleFormat::U8 => listen::<u8>(device, &set, to),
            _ => return Err(SULKS),
        };
        Ok((stream.map_err(|e| explain(&e.to_string()))?, how.sample_rate()))
    }

    fn play(&mut self, flow: &cpal::Stream) -> Result<(), &'static str> {
        flow.play().map_err(|e| explain(&e.to_string()))
    }
}

fn listen<T: SizedSample>(
    d: &cpal::Device,
    set: &cpal::StreamConfig,
    tx: SyncSender<Vec<f32>>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    f32: FromSample<T>,
{
    let wide = (set.channels as usize).max(1);
    let hear = move |data: &[T], _: &cpal::InputCallbackInfo| {
        let mono = data.chunks_exact(wide).map(|c| c.iter().map(|s| f32::from_sample_(*s)).sum::<f32>() / wide as f32).collect();
        // Personne ne lit assez vite : ce morceau-là est perdu, plutôt que d'attendre ici.
        let _ = tx.try_send(mono);
    };
    d.build_input_stream(set, hear, |e| bevy::log::warn!("micro : {e}"), None)
}

fn look(me: &Shared) -> Result<(), Stop> {
    let all = card().input_devices();
    let all = all.map_or(vec![], |all| all.filter_map(|d| Some((id(&d)?, full(&d.description().ok()?)))).collect());
    if let Ok(mut list) = me.list.lock() {
        *list = Some(told_apart(all));
    }
    Ok(())
}

fn id(d: &cpal::Device) -> Option<String> {
    d.id().ok().map(|id| id.to_string())
}

/// « Microphone » tout court ne dit pas lequel : Windows donne aussi le nom entier, à côté.
fn full(d: &cpal::DeviceDescription) -> String {
    let more = d.extended().iter().find(|l| l.len() > d.name().len() && l.starts_with(d.name()));
    more.map_or(d.name(), String::as_str).trim().to_string()
}

/// Chaque micro une seule fois ; et quand deux portent le même nom, un numéro les distingue.
fn told_apart(all: Vec<(String, String)>) -> Vec<Micro> {
    let mut out: Vec<Micro> = vec![];
    let mut names: Vec<String> = vec![];
    for (id, name) in all {
        if out.iter().any(|m| m.id == id) {
            continue;
        }
        let twins = names.iter().filter(|n| **n == name).count();
        names.push(name.clone());
        out.push(Micro { id, name: if twins == 0 { name } else { format!("{name} ({})", twins + 1) } });
    }
    out
}

/// Envoie ce qui arrive du micro tant que cet appui dure, puis dit que c'est fini.
fn talk(rx: &Receiver<Vec<f32>>, rate: u32, turn: u32, me: &Shared, say: &dyn Fn(Voice), nth: &mut u16) -> Stop {
    let Some(mut packer) = Packer::new() else { return Some(SULKS) };
    let (mut slow, mut level) = (Resampler::new(rate), Leveler::new());
    let mut wait: Vec<f32> = Vec::with_capacity(FRAME * 4);
    let (mut still, mut frames, mut sent, mut last) = (0, 0, false, Instant::now());
    let mut send = |sound: Vec<u8>| {
        say(Voice { nth: *nth, sound });
        *nth = nth.wrapping_add(1);
    };
    let stop = loop {
        if let Err(stop) = me.go_on(turn) {
            break stop;
        }
        if frames >= LONGEST {
            break Some(LONG);
        }
        match rx.recv_timeout(Duration::from_millis(10)) {
            Ok(block) => {
                last = Instant::now();
                still = if block.iter().all(|s| *s == 0.0) { still + block.len() } else { 0 };
                block.into_iter().for_each(|x| slow.push(if x.is_finite() { x } else { 0.0 }, &mut wait));
            }
            // Débranché en pleine phrase, il se tait sans prévenir.
            Err(RecvTimeoutError::Timeout) if frames > 0 && last.elapsed() > Duration::from_secs(1) => break Some(LOST),
            Err(RecvTimeoutError::Timeout) if last.elapsed() > Duration::from_secs(3) => break Some(SULKS),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break Some(LOST),
        }
        if still > MUTE {
            // On le dit, et l'on continue : il va peut-être se réveiller.
            still = 0;
            me.complain(SILENT);
        }
        while wait.len() >= FRAME && me.mine(turn) {
            let mut pcm: Pcm = [0.0; FRAME];
            pcm.iter_mut().zip(wait.drain(..FRAME)).for_each(|(to, x)| *to = x);
            frames += 1;
            level.even(&mut pcm);
            me.loud.store(loudness(&pcm).to_bits(), Relaxed);
            if let Some(sound) = packer.pack(&pcm) {
                send(sound);
                sent = true;
            }
        }
    };
    // La fin se perd aussi, parfois : elle est dite deux fois.
    if sent {
        send(vec![]);
        send(vec![]);
    }
    stop
}

struct Fake;

impl Card for Fake {
    type Flow = ();
    fn find(&mut self, _: &Shared) -> Result<(), &'static str> {
        Ok(())
    }
    fn build(&mut self, to: SyncSender<Vec<f32>>) -> Result<((), u32), &'static str> {
        thread::spawn(move || pretend(&to));
        Ok(((), RATE))
    }
    fn play(&mut self, (): &()) -> Result<(), &'static str> {
        Ok(())
    }
}

/// Une voix d'essai : un « aaa » de six dixièmes au début de chaque seconde de l'horloge, puis le silence. Deux jeux sur la
/// même machine peuvent ainsi mesurer le temps que met la voix à passer de l'un à l'autre.
fn pretend(tx: &SyncSender<Vec<f32>>) {
    const BLOCK: usize = FRAME / 2;
    let clock = SystemTime::UNIX_EPOCH.elapsed().map_or(0.0, |d| d.as_secs_f64() % 1000.0);
    let start = Instant::now();
    for k in 0.. {
        let block = (0..BLOCK).map(|n| hum(clock + (k * BLOCK + n) as f64 / f64::from(RATE))).collect();
        let due = Duration::from_secs_f64((k + 1) as f64 * BLOCK as f64 / f64::from(RATE));
        thread::sleep(due.saturating_sub(start.elapsed()));
        if tx.send(block).is_err() {
            return;
        }
    }
}

/// Secondes de voix dans chaque seconde de `pretend`.
const HUM: f64 = 0.6;

fn hum(t: f64) -> f32 {
    let part = t.fract();
    if part >= HUM {
        // Une pièce n'est jamais tout à fait muette.
        return ((t * 7919.0).fract() as f32 - 0.5) * 0.001;
    }
    let wave = |hz: f64, loud: f64| (std::f64::consts::TAU * (hz * t).fract()).sin() * loud;
    ((wave(140.0, 1.0) + wave(280.0, 0.7) + wave(700.0, 0.6) + wave(1120.0, 0.35)) * 0.11) as f32
}

/// Jamais le vrai micro : la voix est de synthèse, ou sort d'une carte son en carton. Et jamais l'horloge : une machine à la
/// peine met le temps qu'il lui faut, sauf à attendre vingt secondes pour rien.
#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    const AGES: Duration = Duration::from_secs(3600);
    const ENOUGH: Duration = Duration::from_secs(20);

    fn during(turn: u32) -> Shared {
        let me = Shared::new(AGES);
        me.turn.store(turn, SeqCst);
        me
    }

    /// Tant de trames de son, toutes déjà arrivées.
    fn heard(frames: usize, loud: f32) -> (Sender<Vec<f32>>, Receiver<Vec<f32>>) {
        let (tx, rx) = channel();
        (0..frames).for_each(|k| tx.send((0..FRAME).map(|n| hum((k * FRAME + n) as f64 / 48_000.0 % HUM) * loud).collect()).unwrap());
        (tx, rx)
    }

    fn wait(what: &str, done: impl Fn() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < ENOUGH, "jamais arrivé : {what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn nothing_leaves_once_the_key_is_up() {
        // Dix trames attendent déjà ; la touche se relâche pendant que la quatrième part.
        let (me, (_tx, rx)) = (during(1), heard(10, 1.0));
        let said = RefCell::new(vec![]);
        let say = |v: Voice| {
            said.borrow_mut().push(v);
            if said.borrow().len() == 4 {
                me.turn.store(0, SeqCst);
            }
        };
        let mut nth = 65_533;
        assert_eq!(talk(&rx, RATE, 1, &me, &say, &mut nth), None);
        let said = said.into_inner();
        assert_eq!(said.iter().map(|v| v.nth).collect::<Vec<_>>(), [65_533, 65_534, 65_535, 0, 1, 2]);
        assert!(said.iter().all(Voice::sane) && said[..4].iter().all(|v| !v.sound.is_empty()));
        assert!(said[4..].iter().all(|v| v.sound.is_empty()), "la fin est dite, deux fois");
        assert_eq!(nth, 3, "la phrase suivante continue la même numérotation");
    }

    /// Le vrai fil, d'un bout à l'autre, avec la voix de synthèse.
    #[test]
    fn a_whole_phrase_and_then_another() {
        let mut mic = Mic::patient(AGES);
        let (tx, rx) = channel();
        assert!(!mic.open());
        for _ in 0..2 {
            let tx = tx.clone();
            mic.press(Source::Fake, move |v| drop(tx.send(v)));
            let first: Vec<Voice> = (0..5).map(|_| rx.recv_timeout(ENOUGH).unwrap()).collect();
            assert!(first.iter().all(|v| !v.sound.is_empty()) && mic.open() && !mic.over());
            mic.release();
            wait("la fin", || mic.over());
            assert!(!mic.open() && mic.loud() == 0.0 && mic.trouble().is_none());
            let rest: Vec<Voice> = rx.try_iter().collect();
            assert!(rest.len() >= 2 && rest[rest.len() - 2..].iter().all(|v| v.sound.is_empty()));
        }
    }

    /// Le jeu se fige avec la touche enfoncée : le micro se ferme sans l'attendre, le témoin s'éteint, et l'on sait pourquoi.
    #[test]
    fn a_frozen_game_closes_the_microphone() {
        let mut mic = Mic::patient(Duration::from_millis(300));
        mic.press(Source::Fake, drop);
        wait("la fermeture", || mic.over());
        assert!(!mic.open());
        assert_eq!(mic.trouble(), Some(FROZE));
        mic.hold();
        thread::sleep(Duration::from_millis(30));
        assert!(!mic.open(), "le jeu repart, le micro non : il faut appuyer de nouveau");
    }

    #[test]
    fn a_stuck_key_does_not_talk_forever() {
        let (me, (_tx, rx)) = (during(1), heard(LONGEST + 50, 1.0));
        let count = RefCell::new(0);
        assert_eq!(talk(&rx, RATE, 1, &me, &|_| *count.borrow_mut() += 1, &mut 0), Some(LONG));
        assert_eq!(count.into_inner(), LONGEST + 2);
    }

    /// Une carte son en carton. Pendant l'étape `slow`, la touche est relâchée, puis enfoncée de nouveau pour quelqu'un d'autre.
    struct Paper<'a> {
        me: &'a Shared,
        slow: &'static str,
        did: Vec<&'static str>,
        rx: Option<SyncSender<Vec<f32>>>,
    }

    impl Paper<'_> {
        fn step(&mut self, name: &'static str) {
            self.did.push(name);
            if self.slow == name {
                self.me.turn.store(2, SeqCst);
            }
        }
    }

    impl Card for Paper<'_> {
        type Flow = ();
        fn find(&mut self, _: &Shared) -> Result<(), &'static str> {
            self.step("find");
            Ok(())
        }
        fn build(&mut self, to: SyncSender<Vec<f32>>) -> Result<((), u32), &'static str> {
            to.send(vec![0.1; FRAME * 3]).unwrap();
            self.rx = Some(to);
            self.step("build");
            assert!(!self.me.open.load(SeqCst), "rien n'écoute encore");
            Ok(((), RATE))
        }
        fn play(&mut self, (): &()) -> Result<(), &'static str> {
            assert!(self.me.open.load(SeqCst), "le témoin est allumé avant le micro, jamais après");
            self.step("play");
            Ok(())
        }
    }

    #[test]
    fn an_order_that_dragged_on_is_not_for_the_next_press() {
        for (slow, did) in [("find", &["find"][..]), ("build", &["find", "build"]), ("play", &["find", "build", "play"])] {
            let me = during(1);
            let mut card = Paper { me: &me, slow, did: vec![], rx: None };
            let said = |_: Voice| panic!("ceci n'était pas pour eux");
            assert_eq!(capture(&mut card, 1, &me, &said, &mut 0), Err(None), "{slow}");
            assert_eq!(card.did, did, "rien ne s'ouvre après coup");
            assert!(!me.open.load(SeqCst));
        }
        // Relâchée avant même que l'on n'arrive ici : on ne cherche pas de micro.
        let me = during(0);
        let mut card = Paper { me: &me, slow: "", did: vec![], rx: None };
        assert_eq!(capture(&mut card, 1, &me, &drop, &mut 0), Err(None));
        assert!(card.did.is_empty());
        // Et tenue jusqu'au bout, elle parle.
        let me = during(1);
        let mut card = Paper { me: &me, slow: "", did: vec![], rx: None };
        let count = RefCell::new(0);
        let say = |_: Voice| {
            *count.borrow_mut() += 1;
            assert!(me.open.load(SeqCst));
            me.turn.store(0, SeqCst);
        };
        assert_eq!(capture(&mut card, 1, &me, &say, &mut 0), Err(None));
        assert_eq!(count.into_inner(), 3, "une trame, et deux fois la fin");
    }

    #[test]
    fn a_microphone_unplugged_midway_is_told() {
        let (me, (tx, rx)) = (during(1), heard(2, 1.0));
        drop(tx);
        let said = RefCell::new(0);
        assert_eq!(talk(&rx, RATE, 1, &me, &|_| *said.borrow_mut() += 1, &mut 0), Some(LOST));
        assert_eq!(said.into_inner(), 4, "deux trames, et deux fois la fin");
    }

    /// Un micro muet le dit, et reste ouvert : le témoin aussi.
    #[test]
    fn silence_is_told_and_the_light_stays_on() {
        let (me, (tx, rx)) = (during(1), heard(100, 0.0));
        drop(tx);
        let _lit = Lit::new(&me);
        let told_while_open = RefCell::new(false);
        let say = |_: Voice| {
            let told = me.trouble.lock().unwrap().take();
            if told == Some(SILENT) {
                *told_while_open.borrow_mut() = me.open.load(SeqCst);
            }
        };
        assert_eq!(talk(&rx, RATE, 1, &me, &say, &mut 0), Some(LOST));
        assert!(told_while_open.into_inner());
    }

    #[test]
    fn a_library_that_panics_only_closes_the_microphone() {
        let me = during(1);
        let stop = safely(|| {
            let _lit = Lit::new(&me);
            panic!("« could not open property store »")
        });
        assert_eq!(stop, Some(SULKS));
        assert!(!me.open.load(SeqCst));
    }

    #[test]
    fn microphones_are_told_apart() {
        let all =
            [("a", "Microphone (USB)"), ("b", "Casque"), ("c", "Microphone (USB)"), ("a", "Microphone (USB)"), ("d", "Microphone (USB)")];
        let all = told_apart(all.map(|(id, name)| (id.into(), name.into())).into());
        let names: Vec<_> = all.iter().map(|m| (m.id.as_str(), m.name.as_str())).collect();
        assert_eq!(names, [("a", "Microphone (USB)"), ("b", "Casque"), ("c", "Microphone (USB) (2)"), ("d", "Microphone (USB) (3)")]);
        let windows = cpal::DeviceDescriptionBuilder::new("Microphone").add_extended_line("Microphone (Realtek(R) Audio)").build();
        assert_eq!(full(&windows), "Microphone (Realtek(R) Audio)");
        let linux = cpal::DeviceDescriptionBuilder::new("Casque").add_extended_line("Autre chose").build();
        assert_eq!(full(&linux), "Casque");
    }

    #[test]
    fn windows_is_translated() {
        assert_eq!(explain("Accès refusé. (0x80070005)"), DENIED);
        assert_eq!(explain("The requested device is no longer available. For example, it has been unplugged."), NONE);
        assert_eq!(explain("AUDCLNT_E_DEVICE_IN_USE"), SULKS);
    }
}
