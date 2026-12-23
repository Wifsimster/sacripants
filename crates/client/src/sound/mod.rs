//! Les sons. Presque tous sont calculés au démarrage, en arrière-plan, pendant que le titre s'affiche ; les pas, la mer
//! et le casino sont de vrais enregistrements.

mod air;
mod bips;
mod choir;
mod groove;
mod menace;
mod music;
mod noises;
mod radio;
mod react;
mod synth;
mod takes;

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

use bevy::audio::{SpatialScale, Volume};
use bevy::prelude::*;

pub use air::ground;
pub use bips::{Beep, Jingle};
pub use menace::{Menace, Score};
pub use music::Tune;
pub use noises::{MOTIF, Noise};

use crate::menu::Menu;
use crate::settings::Settings;

/// Un bruit à jouer. Sans endroit, on l'entend comme si l'on tenait la source.
#[derive(Message, Clone, Copy)]
pub struct Play {
    pub noise: Noise,
    pub at: Option<Vec3>,
    pub loud: f32,
    /// Vitesse, donc hauteur.
    pub speed: f32,
    /// Dans tant de secondes.
    pub after: f32,
}

impl Play {
    pub fn new(noise: Noise) -> Self {
        Self { noise, at: None, loud: 1.0, speed: 1.0, after: 0.0 }
    }
    pub fn at(noise: Noise, at: Vec3) -> Self {
        Self { at: Some(at), ..Self::new(noise) }
    }
    pub fn loud(self, loud: f32) -> Self {
        Self { loud, ..self }
    }
    pub fn speed(self, speed: f32) -> Self {
        Self { speed, ..self }
    }
    pub fn after(self, after: f32) -> Self {
        Self { after, ..self }
    }
}

/// Fait taire ce bruit s'il court encore : un air que l'on interrompt.
#[derive(Message, Clone, Copy)]
pub struct Cut(pub Noise);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Key {
    Noise(Noise),
    Tune(Tune),
}

/// Ce qui est prêt, et ce qui arrive encore des ateliers.
#[derive(Resource)]
struct Bank {
    waits: Mutex<mpsc::Receiver<(Key, Vec<Vec<u8>>)>>,
    /// Une ou plusieurs prises de chaque son : le même pas deux fois de suite sonne faux.
    ready: HashMap<Key, Vec<Handle<AudioSource>>>,
    since: Instant,
}

impl Bank {
    fn one(&self, key: Key) -> Option<&Handle<AudioSource>> {
        self.ready.get(&key)?.first()
    }
}

/// Un bruit en cours, pour ne pas en empiler trop.
#[derive(Component)]
struct Voice;

/// Lequel, pour pouvoir le couper.
#[derive(Component)]
struct Of(Noise);

/// Un bruit que l'on a coupé : ce qu'il en reste.
#[derive(Component)]
struct Dying(f32);

/// Au-delà, les bruits se couvrent les uns les autres.
const VOICES: usize = 30;
/// Les oreilles sont à la caméra : jusqu'à huit mètres, un bruit ordinaire garde toute sa force.
const NEAR: f32 = 0.12;
/// Un coup de canon s'entend de partout.
const FAR: f32 = 0.036;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Play>()
            .add_message::<Cut>()
            .add_systems(Startup, bake)
            .add_systems(PostUpdate, (stock, silence, emit).chain().before(TransformSystems::Propagate));
        react::plug(app);
        air::plug(app);
        radio::plug(app);
        bips::plug(app);
        menace::plug(app);
    }
}

/// De la puissance réglée (0 à 10) à l'amplitude : l'oreille compte en rapports, pas en différences.
pub fn gain(level: u8) -> f32 {
    (level as f32 / 10.0).powf(1.7)
}

/// Lance les ateliers. Pour une photo, le silence suffit.
fn bake(mut commands: Commands, menu: Res<Menu>) {
    let (send, waits) = mpsc::channel();
    commands.insert_resource(Bank { waits: Mutex::new(waits), ready: HashMap::new(), since: Instant::now() });
    if menu.photo {
        return;
    }
    // L'air du titre d'abord, puis l'interface, puis le reste.
    let mut jobs: VecDeque<Key> = VecDeque::from([Key::Tune(Tune::Day)]);
    jobs.extend([Noise::Tick, Noise::Click, Noise::Open, Noise::Close].map(Key::Noise));
    let rest: Vec<Key> = Noise::ALL.iter().map(|n| Key::Noise(*n)).chain(Tune::ALL.map(Key::Tune)).filter(|k| !jobs.contains(k)).collect();
    jobs.extend(rest);
    let jobs = Arc::new(Mutex::new(jobs));
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
    for _ in 0..hands {
        let (jobs, send) = (jobs.clone(), send.clone());
        std::thread::spawn(move || {
            loop {
                let job = jobs.lock().ok().and_then(|mut j| j.pop_front());
                let Some(key) = job else { return };
                let bytes = match key {
                    Key::Noise(n) => n.takes(),
                    Key::Tune(t) => vec![t.make()],
                };
                // Plus personne n'écoute : le jeu se ferme.
                if send.send((key, bytes)).is_err() {
                    return;
                }
            }
        });
    }
}

/// Range ce qui sort des ateliers.
fn stock(mut bank: ResMut<Bank>, mut sources: ResMut<Assets<AudioSource>>) {
    let done: Vec<_> = bank.waits.lock().map(|w| w.try_iter().collect()).unwrap_or_default();
    for (key, takes) in done {
        bank.ready.insert(key, takes.into_iter().map(|bytes| sources.add(AudioSource { bytes: bytes.into() })).collect());
        if bank.ready.len() == Noise::ALL.len() + Tune::ALL.len() {
            info!("sons prêts en {:.1} s", bank.since.elapsed().as_secs_f32());
        }
    }
}

/// Ceux qui portent loin.
fn scale(noise: Noise) -> f32 {
    use Noise::*;
    match noise {
        Bell | Cannon | Boom | Rocket | Sneeze | Vortex | Bong | Clunk | Rise | Motif | Ufo | Vworp | Cheer | Horn | Dragon | Burst => FAR,
        Jaws | Belch | Barrel | Swell | Fizzle | Nails | Ding | Dong | Dawn => FAR,
        _ => NEAR,
    }
}

/// Les oreilles, à un mètre l'une de l'autre, et croisées : ce rodio-là joue plus fort du côté le plus éloigné du son. Un
/// essai le mesure, et dira quand il ne faudra plus les croiser.
pub fn ears() -> SpatialListener {
    SpatialListener { left_ear_offset: Vec3::X * 0.5, right_ear_offset: Vec3::X * -0.5 }
}

/// Fait entendre tout ce qui a été demandé pendant cette image.
fn emit(
    mut commands: Commands,
    time: Res<Time>,
    (bank, set, menu): (Res<Bank>, Res<Settings>, Res<Menu>),
    mut asked: MessageReader<Play>,
    mut later: Local<Vec<(f32, Play)>>,
    mut last: Local<HashMap<Noise, (f32, usize)>>,
    ears: Query<&GlobalTransform, With<Camera3d>>,
    voices: Query<(), With<Voice>>,
) {
    let now = time.elapsed_secs();
    for p in asked.read() {
        later.push((now + p.after, *p));
    }
    let mut room = VOICES.saturating_sub(voices.iter().count());
    let master = gain(set.sounds);
    let ear = ears.iter().next().map_or(Vec3::ZERO, |e| e.translation());
    later.retain(|(when, p)| {
        if *when > now {
            return true;
        }
        let far = scale(p.noise);
        let reach = p.at.map_or(0.0, |at| at.distance(ear) * far);
        // Trop loin, trop vite ou trop nombreux : personne ne l'aurait distingué.
        let hush = menu.photo || master == 0.0 || reach > 6.5 || room == 0;
        let (when, take) = last.get(&p.noise).copied().unwrap_or((-1.0, 0));
        if hush || now - when < 0.045 {
            return false;
        }
        let Some(all) = bank.ready.get(&Key::Noise(p.noise)).filter(|a| !a.is_empty()) else { return false };
        // Jamais deux fois de suite la même prise.
        let step = 1 + (now * 997.0) as usize % (all.len() - 1).max(1);
        let take = (take + step) % all.len();
        let source = &all[take];
        last.insert(p.noise, (now, take));
        room -= 1;
        debug!("{:?} {:.2}", p.noise, p.loud);
        let e = speak(&mut commands, source.clone(), p.at, p.loud * master, p.speed, far);
        commands.entity(e).insert(Of(p.noise));
        false
    });
}

fn speak(commands: &mut Commands, source: Handle<AudioSource>, at: Option<Vec3>, loud: f32, speed: f32, far: f32) -> Entity {
    let mut how = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(speed);
    if at.is_some() {
        how = how.with_spatial(true).with_spatial_scale(SpatialScale::new(far));
    }
    commands.spawn((Voice, AudioPlayer(source), how, Transform::from_translation(at.unwrap_or_default()))).id()
}

/// Un air que l'on coupe s'en va en un tiers de seconde : plus sec, il claquerait.
fn silence(
    mut commands: Commands,
    time: Res<Time>,
    mut cuts: MessageReader<Cut>,
    voices: Query<(Entity, &Of)>,
    mut dying: Query<(Entity, &mut Dying, Option<&mut AudioSink>, Option<&mut SpatialAudioSink>)>,
) {
    for Cut(noise) in cuts.read() {
        for (e, _) in voices.iter().filter(|v| v.1.0 == *noise) {
            commands.entity(e).insert(Dying(1.0));
        }
    }
    for (e, mut left, sink, placed) in &mut dying {
        let was = left.0;
        left.0 -= time.delta_secs() * 3.0;
        if left.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let fade = |v: Volume| Volume::Linear(v.to_linear() * left.0 / was);
        if let Some(mut sink) = sink {
            let v = fade(sink.volume());
            sink.set_volume(v);
        }
        if let Some(mut sink) = placed {
            let v = fade(sink.volume());
            sink.set_volume(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'énergie qui sort à gauche et à droite pour un son posé là, donné à rodio comme Bevy le fait. Rien ne se joue.
    fn sides(ears: &SpatialListener, at: Vec3, far: f32) -> Vec2 {
        use rodio::source::{SineWave, Source};
        let two = std::num::NonZero::new(2).unwrap();
        let (mixer, out) = rodio::mixer::mixer(two, std::num::NonZero::new(48_000).unwrap());
        let place = |v: Vec3| -> [f32; 3] { (v * far).into() };
        let player = rodio::SpatialPlayer::connect_new(&mixer, place(at), place(ears.left_ear_offset), place(ears.right_ear_offset));
        player.append(SineWave::new(440.0).take_duration(std::time::Duration::from_millis(200)));
        let all: Vec<f32> = out.take(9600).collect();
        assert_eq!(all.len(), 9600);
        let side = |k: usize| all.iter().skip(k).step_by(2).map(|s| s * s).sum::<f32>();
        vec2(side(0), side(1))
    }

    /// On regarde vers -Z : la gauche est vers -X.
    #[test]
    fn a_sound_on_the_left_is_heard_on_the_left() {
        for far in [NEAR, FAR, 0.075] {
            for d in [1.0, 4.0, 12.0, 30.0] {
                for ahead in [0.0, -3.0, 3.0] {
                    let heard = |x: f32| sides(&ears(), vec3(x, 0.0, ahead), far);
                    let (left, right) = (heard(-d), heard(d));
                    assert!(left.x > left.y * 1.2, "à {d} m à gauche : {left}");
                    assert!(right.y > right.x * 1.2, "à {d} m à droite : {right}");
                }
            }
            let front = sides(&ears(), vec3(0.0, 0.0, -5.0), far);
            assert!((front.x / front.y - 1.0).abs() < 0.01, "en face : {front}");
        }
        // Avec des oreilles à l'endroit, c'est l'inverse. Le jour où ceci échoue, rodio s'est corrigé : on décroise.
        let plain = sides(&SpatialListener::new(1.0), vec3(-4.0, 0.0, 0.0), NEAR);
        println!("oreilles à l'endroit, son à gauche : {plain} ; croisées : {}", sides(&ears(), vec3(-4.0, 0.0, 0.0), NEAR));
        assert!(plain.y > plain.x * 1.2, "{plain}");
    }

    #[test]
    fn volume_follows_the_ear() {
        assert_eq!((gain(0), gain(10)), (0.0, 1.0));
        assert!((1..=10).all(|k| gain(k) > gain(k - 1)));
    }
}
