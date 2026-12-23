//! Les sons. Presque tous sont calculés au démarrage, en arrière-plan, pendant que le titre s'affiche ; les pas, la mer
//! et le casino sont de vrais enregistrements.

mod air;
mod bips;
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
pub use music::Tune;
pub use noises::Noise;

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
            .add_systems(Startup, bake)
            .add_systems(PostUpdate, (stock, emit).chain().before(TransformSystems::Propagate));
        react::plug(app);
        air::plug(app);
        radio::plug(app);
        bips::plug(app);
    }
}

/// De la puissance réglée (0 à 10) à l'amplitude : l'oreille compte en rapports, pas en différences.
fn gain(level: u8) -> f32 {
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
        Bell | Cannon | Boom | Rocket | Sneeze | Vortex | Bong | Clunk | Ufo | Vworp | Cheer | Horn | Dragon | Burst => FAR,
        _ => NEAR,
    }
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
        speak(&mut commands, source.clone(), p.at, p.loud * master, p.speed, far);
        false
    });
}

fn speak(commands: &mut Commands, source: Handle<AudioSource>, at: Option<Vec3>, loud: f32, speed: f32, far: f32) {
    let mut how = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(speed);
    if at.is_some() {
        how = how.with_spatial(true).with_spatial_scale(SpatialScale::new(far));
    }
    commands.spawn((Voice, AudioPlayer(source), how, Transform::from_translation(at.unwrap_or_default())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_follows_the_ear() {
        assert_eq!((gain(0), gain(10)), (0.0, 1.0));
        assert!((1..=10).all(|k| gain(k) > gain(k - 1)));
    }
}
