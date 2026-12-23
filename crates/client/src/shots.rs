//! Mode de vérification : prend des photos de l'île et s'en va.
//! `sacripants --shots "place:0,18,180,20,14,0.3; port:..."` : nom, x, z, lacet, tangage, distance, heure.
//! Une photo nommée `face...` ou `dos...` aligne un enfant par coiffure, pour juger les modèles ; `mine...`, un par humeur.

use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use game::Looks;
use world::island::CAVE;

use crate::eye::Eye;
use crate::face::{Face, Mood};
use crate::look::{Hour, Land};
use crate::menu::{Menu, Page};
use crate::rig::{Figure, Wears};
use crate::stroll::Hero;

#[derive(Clone, Debug)]
pub struct Shot {
    name: String,
    at: Vec2,
    yaw: f32,
    pitch: f32,
    far: f32,
    phase: f32,
}

pub fn asked() -> Option<Vec<Shot>> {
    let args: Vec<String> = std::env::args().collect();
    let list = args.get(args.iter().position(|a| a == "--shots")? + 1)?;
    let shots = list.split(';').filter_map(|s| {
        let (name, rest) = s.trim().split_once(':')?;
        let v: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let [x, z, yaw, pitch, far, phase] = v[..] else { return None };
        Some(Shot { name: name.into(), at: vec2(x, z), yaw: yaw.to_radians(), pitch: pitch.to_radians(), far, phase })
    });
    Some(shots.collect())
}

pub struct ShotsPlugin(pub Vec<Shot>);

/// Un enfant aligné pour la photo.
#[derive(Component)]
struct Posing;

#[derive(Resource)]
struct Todo {
    list: Vec<Shot>,
    k: usize,
    /// Secondes depuis l'arrivée sur place ; négatif avant.
    wait: f32,
    spent: Vec<f32>,
}

impl Plugin for ShotsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Todo { list: self.0.clone(), k: 0, wait: -1.0, spent: vec![] }).add_systems(Update, take);
    }
}

fn take(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut todo: ResMut<Todo>,
    mut eye: ResMut<Eye>,
    mut hour: ResMut<Hour>,
    land: Res<Land>,
    mut hero: ResMut<Hero>,
    posing: Query<Entity, With<Posing>>,
    photos: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(shot) = todo.list.get(todo.k).cloned() else {
        todo.wait += time.delta_secs();
        if todo.wait > 1.5 && photos.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if todo.wait < 0.0 {
        // On pose l'enfant là, et l'œil derrière.
        let mut y = land.0.ground(shot.at.x, shot.at.y).max(land.0.water(shot.at.x, shot.at.y).map_or(-99.0, |w| w - 0.8));
        if shot.name.starts_with("grotte") {
            y = CAVE.y + 0.5;
        }
        hero.walker.at = vec3(shot.at.x, y + 0.1, shot.at.y);
        hero.walker.yaw = shot.yaw + std::f32::consts::PI;
        (eye.yaw, eye.pitch, eye.far, eye.now) = (shot.yaw, shot.pitch, shot.far, shot.far);
        hour.phase = shot.phase;
        let turned = if shot.name.starts_with("dos") { std::f32::consts::PI } else { 0.0 };
        let mine = shot.name.strip_prefix("mine").map(|n| n.parse().unwrap_or(0));
        let row = turned > 0.0 || mine.is_some() || shot.name.starts_with("face");
        commands.entity(hero.body).insert(if row { Visibility::Hidden } else { Visibility::Inherited });
        for e in &posing {
            commands.entity(e).despawn();
        }
        if row {
            for k in 0..8u8 {
                let at = hero.walker.at + Quat::from_rotation_y(shot.yaw) * vec3((k as f32 - 3.5) * 0.95, 0.0, -0.9);
                let looks = Looks { skin: k % 6, hair: k, hair_color: k, cloth: k, torso: k % 3, beard: false, child: true };
                let mut f = Figure::new(true, k as f32 / 8.0);
                f.pack = true;
                let place =
                    Transform::from_xyz(at.x, land.0.ground(at.x, at.z), at.z).with_rotation(Quat::from_rotation_y(shot.yaw + turned));
                let mut e = commands.spawn((Posing, Wears(looks), f, place, Visibility::default()));
                if let Some(n) = mine {
                    e.insert(Face::plays(Mood::ALL[(k as usize + 8 * n) % Mood::ALL.len()]));
                }
            }
        }
        todo.wait = 0.0;
        todo.spent.clear();
        return;
    }
    todo.wait += time.delta_secs();
    if todo.wait > 1.0 {
        todo.spent.push(time.delta_secs());
    }
    let need = if todo.k == 0 { 5.0 } else { 2.2 };
    if todo.wait > need {
        let ms = todo.spent.iter().sum::<f32>() / todo.spent.len().max(1) as f32 * 1000.0;
        info!("photo {} : {ms:.2} ms par image", shot.name);
        std::fs::create_dir_all("captures").ok();
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("captures/{}.png", shot.name)));
        todo.k += 1;
        todo.wait = if todo.k < todo.list.len() { -1.0 } else { 0.0 };
    }
}

/// `--pages` : photographie chaque page du menu, puis l'arrivée dans le jeu.
pub struct PagesPlugin;

impl Plugin for PagesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, leaf);
    }
}

fn leaf(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut menu: ResMut<Menu>,
    mut at: Local<(usize, f32, bool)>,
    mut exit: MessageWriter<AppExit>,
) {
    let all = [Page::Title, Page::Join, Page::Me, Page::Book, Page::Settings, Page::Title, Page::Play, Page::Pause];
    let (k, spent, shot) = &mut *at;
    *spent += time.delta_secs();
    let ready = if *k == 0 { 6.0 } else { 2.4 };
    if *spent > ready && !*shot {
        *shot = true;
        std::fs::create_dir_all("captures").ok();
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("captures/page{k}-{:?}.png", menu.page)));
    }
    // La page ne tourne qu'une fois la photo prise.
    if *spent > ready + 0.4 {
        (*k, *spent, *shot) = (*k + 1, 0.0, false);
        match all.get(*k) {
            Some(p) => menu.page = *p,
            None => {
                exit.write(AppExit::Success);
            }
        }
    }
}
