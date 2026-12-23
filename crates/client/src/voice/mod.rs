//! Se parler de vive voix, entre gens qui sont tout près. On tient une touche, on parle ; on la lâche, le micro est fermé.
//!
//! `mic` écoute et envoie, `throat` fait entendre, `codec` fait tenir la voix dans des trames. Ici : qui parle, à qui, d'où.

pub mod codec;
mod mic;
pub mod throat;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use bevy::audio::{AddAudioSource, PlaybackMode};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use game::talk::{RELAY, carries};
use game::{BodyId, MAX_PLAYERS, PlayerId, PlayerInfo, Stage};
use net::{Mouth, Status, Voices};

use crate::cast::Shown;
use crate::controls::{Controls, Deed};
use crate::hud::{Hud, Regions, Slot, decide, panel, shown};
use crate::labels::{BEHIND, Bubbles, lens};
use crate::menu::{Menu, Page};
use crate::party::Party;
use crate::script::Script;
use crate::settings::Settings;
use crate::sound::gain;
use crate::stroll::{Focus, Hero};
use crate::ui::{Fonts, PAPER, PLUM, RED, hex, row};
use mic::{Mic, Micro, Source};
use throat::{Knobs, Throat, pan};

/// Une voix passe au-dessus de la musique et des vagues.
const BOOST: f32 = 2.6;
/// La force d'une voix ordinaire, une fois égalisée.
const PLAIN: f32 = 0.13;

pub struct VoicePlugin;

impl Plugin for VoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Talk>()
            .add_audio_source::<Throat>()
            .add_systems(Update, (speak, listen, witness).chain().after(decide))
            .add_systems(PostUpdate, (icons, bars).chain().after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Layout));
    }
}

#[derive(Resource, Default)]
pub struct Talk {
    mic: Mic,
    /// La touche est tenue, et le micro demandé.
    on: bool,
    /// On s'essaie dans les réglages : rien ne part.
    trial: bool,
    /// Ce qui a empêché le dernier essai : la page des voix cache le coin où le jeu le dirait.
    pub wrong: Option<&'static str>,
    /// Quelqu'un est assez près pour que cela vaille la peine d'envoyer. Le fil du micro y regarde à chaque trame.
    near: Arc<AtomicBool>,
    /// On joue pour de bon, et non dans un essai : on a le droit de regarder quels micros sont branchés.
    real: bool,
    voices: Option<Voices>,
    /// Ce qui règle la voix de chacun, et à qui elle est : une place peut changer de main.
    throats: [Option<(u64, Arc<Knobs>)>; MAX_PLAYERS],
    /// La bouche de chacun, de 0 à 1.
    open: [f32; MAX_PLAYERS],
    me: PlayerId,
    /// Ceux que l'on a mis en sourdine, d'après leur `tag` : ni un autre nom, ni une autre place, ni un aller-retour ne leur
    /// rend la parole, et qui prend leur place n'a rien fait.
    hushed: BTreeSet<u64>,
}

/// Où l'on en est cette image-ci, pour le micro.
struct Moment {
    /// La touche est enfoncée, et vient tout juste de l'être.
    down: bool,
    hit: bool,
    /// La fenêtre du jeu est celle que l'on regarde.
    front: bool,
    /// On joue, ou l'on s'essaie dans les réglages.
    play: bool,
    trial: bool,
    /// Les voix sont permises dans les réglages.
    talks: bool,
    alone: bool,
    /// La liaison avec l'hôte est coupée, et se cherche.
    cut: bool,
}

impl Talk {
    /// La touche ouvre le micro, et rien d'autre ne le garde ouvert. Rend ce qu'il y a à en dire.
    fn follow(&mut self, m: &Moment, from: Source, mouth: Option<Mouth>) -> Option<&'static str> {
        // Un essai le reste jusqu'au bout : changer de page ne l'envoie pas aux voisins, ni l'inverse.
        let place = match (self.on, self.trial) {
            (false, _) => m.play || m.trial,
            (true, true) => m.trial,
            (true, false) => m.play,
        };
        let held = m.down && m.front && place;
        if self.on {
            let over = self.mic.over();
            let cut = m.cut && !self.trial;
            if held && m.talks && !cut && !over {
                self.mic.hold();
            } else {
                self.mic.release();
                self.on = false;
                if held && cut && !over {
                    return Some("La liaison vient de se couper : le micro est fermé.");
                }
            }
        } else if held && m.hit {
            let no = match () {
                _ if !m.talks => Some("Les voix sont coupées dans les réglages."),
                _ if m.trial => None,
                _ if m.cut => Some("La liaison est coupée : le micro reste fermé."),
                _ if m.alone => Some("Personne d'autre sur l'île : le micro reste fermé."),
                _ => None,
            };
            if no.is_some() {
                return no;
            }
            let (mouth, near) = (mouth.filter(|_| !m.trial), self.near.clone());
            self.mic.press(from, move |v| {
                if let Some(mouth) = mouth.as_ref().filter(|_| near.load(Relaxed)) {
                    mouth.say(v);
                }
            });
            (self.on, self.trial) = (true, m.trial);
        }
        self.mic.trouble()
    }

    pub fn hushes(&self, tag: u64) -> bool {
        self.hushed.contains(&tag)
    }
    pub fn hush(&mut self, tag: u64) {
        if !self.hushed.remove(&tag) {
            self.hushed.insert(tag);
        }
    }
    /// Celui qui tient cette place est en sourdine : ni sa voix, ni ses messages, ni ses bulles.
    pub fn mutes(&self, party: &Party, who: PlayerId) -> bool {
        party.state.as_ref().and_then(|s| s.player(who)).is_some_and(|p| self.hushes(p.tag))
    }
    /// La forme et l'ouverture de la bouche de qui parle au micro, comme `face.rs` les attend.
    pub fn lips(&self, id: BodyId, t: f32) -> Option<(&'static str, f32)> {
        let open = *self.open.get(id as usize)?;
        let small = if (t * 5.5 + id as f32).fract() < 0.5 { "mouth:o" } else { "mouth:i" };
        match open {
            ..0.06 => None,
            ..0.2 => Some(("mouth:flat", 1.0)),
            _ => Some((if open > 0.62 { "mouth:a" } else { small }, 0.45 + 0.6 * open)),
        }
    }
    /// La liste des micros, pour les réglages : demandée ici, elle arrive quand elle peut.
    pub fn look(&mut self) {
        if self.real {
            self.mic.look();
        }
    }
    /// Passe au micro suivant dans les réglages, et regarde si l'on n'en a pas branché un autre entre-temps.
    pub fn turn(&mut self, set: &mut Settings) {
        let next = after(self.mic.list().as_deref().unwrap_or_default(), &set.mic).cloned();
        (set.mic, set.mic_name) = next.map(|m| (m.id, m.name)).unwrap_or_default();
        self.look();
    }
    /// Le micro choisi, en toutes lettres.
    pub fn chosen(&self, set: &Settings) -> String {
        named(self.mic.list().as_deref(), set)
    }
}

/// Celui de Windows, puis chacun de ceux qui sont branchés, puis de nouveau celui de Windows. Il revient aussi quand celui
/// que l'on avait n'est plus dans la liste.
fn after<'a>(list: &'a [Micro], id: &str) -> Option<&'a Micro> {
    if id.is_empty() { list.first() } else { list.iter().position(|m| m.id == id).and_then(|k| list.get(k + 1)) }
}

fn named(list: Option<&[Micro]>, set: &Settings) -> String {
    match list {
        _ if set.mic.is_empty() => "Celui de Windows".into(),
        None => set.mic_name.clone(),
        Some(list) => match list.iter().find(|m| m.id == set.mic) {
            Some(m) => m.name.clone(),
            None => format!("{} (débranché)", set.mic_name),
        },
    }
}

/// Les autres joueurs présents.
pub fn friends(party: &Party) -> impl Iterator<Item = &PlayerInfo> {
    party.state.iter().flat_map(|s| &s.players).filter(|p| p.online && p.id != party.me)
}

/// Mètres jusqu'à cette personne. À la remise des prix, tout le monde est assis ensemble.
fn far(party: &Party, shown: &Shown, hero: &Hero, who: PlayerId) -> f32 {
    if matches!(party.stage(), Some(Stage::Ceremony(_))) {
        return 4.0;
    }
    shown.0.get(&(who as BodyId)).map_or(f32::INFINITY, |at| at.distance(hero.walker.at))
}

/// Ceux à qui l'hôte fait suivre notre voix en ce moment : un peu plus loin que ce qu'ils entendent vraiment.
fn ears<'a>(party: &'a Party, shown: &Shown, hero: &Hero) -> impl Iterator<Item = &'a PlayerInfo> {
    friends(party).filter(|p| far(party, shown, hero, p.id) < RELAY)
}

fn speak(
    time: Res<Time>,
    (party, menu, focus, set, controls): (Res<Party>, Res<Menu>, Res<Focus>, Res<Settings>, Res<Controls>),
    (there, hero): (Res<Shown>, Res<Hero>),
    (script, window): (Option<Res<Script>>, Query<&Window, With<PrimaryWindow>>),
    (mut talk, mut hud): (ResMut<Talk>, ResMut<Hud>),
) {
    talk.real = script.is_none();
    talk.near.store(ears(&party, &there, &hero).next().is_some(), Relaxed);
    let moment = Moment {
        down: controls.down(Deed::Talk),
        hit: controls.hit(Deed::Talk),
        // Un essai se joue dans une fenêtre que personne ne regarde.
        front: script.is_some() || window.single().is_ok_and(|w| w.focused),
        // La carte et le carnet n'empêchent pas de parler ; un écran, si : on y tape des lettres.
        play: shown(&menu, &party) && !focus.pointer && !controls.writing,
        trial: menu.page == Page::Voices,
        talks: set.talks,
        alone: friends(&party).next().is_none(),
        cut: party.status == Some(Status::Reconnecting),
    };
    // Un essai n'ouvre jamais le vrai micro de la machine.
    let from = if script.is_some() { Source::Fake } else { Source::Real(set.mic.clone()) };
    if moment.hit || !moment.trial {
        talk.wrong = None;
    }
    if let Some(what) = talk.follow(&moment, from, party.mouth()) {
        hud.say(what, time.elapsed_secs());
        talk.wrong = moment.trial.then_some(what);
    }
}

/// La voix de cette place, qui joue.
#[derive(Component)]
struct Playing(PlayerId);

/// Place chaque voix là où est celui qui parle, et la fait taire quand il est trop loin.
fn listen(
    mut commands: Commands,
    time: Res<Time>,
    (party, shown, hero, set): (Res<Party>, Res<Shown>, Res<Hero>, Res<Settings>),
    script: Option<Res<Script>>,
    (mut talk, mut throats): (ResMut<Talk>, ResMut<Assets<Throat>>),
    ears: Query<&GlobalTransform, With<Camera3d>>,
    playing: Query<(Entity, &Playing)>,
) {
    let talk = &mut *talk;
    let link = party.voices();
    let same = match (&link, &talk.voices) {
        (Some(a), Some(b)) => a.same(b),
        (a, b) => a.is_none() && b.is_none(),
    };
    if !same {
        // Une autre partie, d'autres gens.
        playing.iter().for_each(|(e, _)| commands.entity(e).despawn());
        (talk.throats, talk.open) = default();
        talk.voices = link;
    }
    talk.me = party.me;
    let ear = ears.iter().next();
    let mut loud = [0.0; MAX_PLAYERS];
    for (who, loud) in loud.iter_mut().enumerate() {
        let id = who as PlayerId;
        if id == party.me {
            *loud = talk.mic.loud();
            continue;
        }
        let friend = friends(&party).find(|p| p.id == id);
        let Some((voices, tag)) = talk.voices.as_ref().zip(friend.map(|p| p.tag)) else {
            if let Some((_, k)) = &talk.throats[who] {
                k.set(Vec2::ZERO);
            }
            continue;
        };
        if talk.throats[who].as_ref().is_some_and(|t| t.0 != tag) {
            // Quelqu'un d'autre a pris la place : sa voix ne finit pas la phrase du précédent.
            playing.iter().filter(|p| p.1.0 == id).for_each(|(e, _)| commands.entity(e).despawn());
            talk.throats[who] = None;
        }
        // Une voix ne naît qu'au premier mot, et reste ensuite à l'écoute.
        if talk.throats[who].is_none() && voices.talks(id) {
            let knobs = Arc::new(Knobs::default());
            let throat = Throat { voices: voices.clone(), who: id, knobs: knobs.clone(), probe: script.is_some() };
            let how = PlaybackSettings { mode: PlaybackMode::Once, ..default() };
            commands.spawn((Playing(id), AudioPlayer(throats.add(throat)), how));
            talk.throats[who] = Some((tag, knobs));
        }
        let Some((_, knobs)) = &talk.throats[who] else { continue };
        let there = shown.0.get(&(id as BodyId)).copied();
        let side = ear.zip(there).map_or(0.0, |(ear, at)| ear.right().dot((at - ear.translation()).normalize_or_zero()));
        let open = set.talks && !talk.hushes(tag);
        let force = if open { carries(far(&party, &shown, &hero, id)) * gain(set.voices) * BOOST } else { 0.0 };
        knobs.set(pan(force, side));
        *loud = if voices.talks(id) { knobs.loud() } else { 0.0 };
    }
    let dt = time.delta_secs();
    for (open, loud) in talk.open.iter_mut().zip(loud) {
        let want = (loud / PLAIN).min(1.0);
        *open += (want - *open) * (1.0 - (-if want > *open { 30.0 } else { 14.0 } * dt).exp());
    }
}

// ------------------------------------------------------------ ce qui se voit

/// Une barre qui danse avec cette voix ; sans numéro, avec la nôtre.
#[derive(Component)]
struct Bar(Option<PlayerId>, usize);

/// Quatre barres : le même signe partout pour dire « ça parle ».
pub fn wave(p: &mut ChildSpawnerCommands, who: Option<PlayerId>, tall: f32, color: u32) {
    p.spawn((Node { height: px(tall), ..row(tall * 0.13) }, Pickable::IGNORE)).with_children(|p| {
        for k in 0..4 {
            let round = BorderRadius::all(px(tall * 0.1));
            let node = Node { width: px(tall * 0.2), height: percent(20), border_radius: round, ..default() };
            p.spawn((Bar(who, k), node, BackgroundColor(hex(color)), Pickable::IGNORE));
        }
    });
}

fn bars(time: Res<Time>, talk: Res<Talk>, mut all: Query<(&Bar, &mut Node)>) {
    let t = time.elapsed_secs();
    for (Bar(who, k), mut node) in &mut all {
        let open = talk.open[who.unwrap_or(talk.me) as usize % MAX_PLAYERS];
        let dance = 0.62 + 0.38 * (t * (9.0 + *k as f32 * 2.3) + *k as f32 * 1.9).sin();
        let tall = percent((20.0 + 80.0 * open * dance).round());
        if node.height != tall {
            node.height = tall;
        }
    }
}

/// Ce que dit le témoin. Il ne regarde pas la touche mais le micro lui-même : tant que celui-ci écoute, c'est écrit.
fn light(on: bool, open: bool, trial: bool, near: &[&str]) -> Option<String> {
    (on || open).then(|| match near {
        _ if !open => "Le micro s'ouvre…".to_string(),
        _ if trial => "Micro ouvert, pour essayer : rien n'est envoyé".into(),
        [] => "Micro ouvert, mais personne n'est assez près : rien n'est envoyé".into(),
        [one] => format!("Micro ouvert : {one} peut vous entendre"),
        [a, b] => format!("Micro ouvert : {a} et {b} peuvent vous entendre"),
        _ => format!("Micro ouvert : {} joueurs peuvent vous entendre", near.len()),
    })
}

/// Tant que le micro est ouvert, c'est écrit en bas de l'écran, avec ceux à qui la voix parvient.
fn witness(
    mut commands: Commands,
    (party, shown, hero, fonts, talk): (Res<Party>, Res<Shown>, Res<Hero>, Res<Fonts>, Res<Talk>),
    mut regions: ResMut<Regions>,
) {
    let near: Vec<&str> = ears(&party, &shown, &hero).map(|p| p.name.as_str()).collect();
    let live = talk.mic.open();
    let text = light(talk.on, live, talk.trial, &near);
    regions.keep(&mut commands, Slot::Micro, text.clone(), |commands, _| {
        let strip = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            bottom: px(7),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        };
        let pill = Node { padding: UiRect::axes(px(20), px(4)), ..row(14.0) };
        commands
            .spawn((strip, GlobalZIndex(4), Pickable::IGNORE))
            .with_children(|p| {
                p.spawn(panel(pill, if live { RED } else { PLUM }, 20.0)).with_children(|p| {
                    wave(p, None, 26.0, 0xffffff);
                    p.spawn(fonts.label(text.as_deref().unwrap_or(""), 24.0, 0xffffff));
                });
            })
            .id()
    });
}

/// Le signe au-dessus de la tête de qui parle ; en gris s'il parle pour rien.
#[derive(Component)]
struct Pip(PlayerId, bool);

fn icons(
    mut commands: Commands,
    (party, talk, shown, bubbles, ui): (Res<Party>, Res<Talk>, Res<Shown>, Res<Bubbles>, Res<UiScale>),
    (menu, set): (Res<Menu>, Res<Settings>),
    cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut pips: Query<(Entity, &Pip, &mut Node, &mut Visibility)>,
) {
    let Some(lens) = lens(&cam, &ui, &window) else { return };
    let voices = talk.voices.as_ref();
    let speaks = |id: PlayerId| if id == party.me { talk.mic.open() } else { voices.is_some_and(|v| v.talks(id)) };
    let online = party.state.iter().flat_map(|s| &s.players).filter(|p| p.online && !menu.photo);
    let mut all: Vec<_> = online.filter(|p| speaks(p.id)).map(|p| (p.id, talk.hushes(p.tag) || !set.talks)).collect();
    for (e, pip, mut node, mut seen) in &mut pips {
        let Some(k) = all.iter().position(|a| *a == (pip.0, pip.1)) else {
            commands.entity(e).despawn();
            continue;
        };
        all.swap_remove(k);
        // Au-dessus du nom ; et la bulle, quand il y en a une, dit déjà qui parle.
        let id = pip.0 as BodyId;
        let at = shown.0.get(&id).map(|p| *p + Vec3::Y * 1.62).filter(|_| !bubbles.shows(id));
        let near = at.filter(|a| lens.at.translation().distance(*a) < 40.0);
        let want = near.and_then(|a| lens.see(a)).map_or(Visibility::Hidden, |p| {
            let up = if pip.0 == party.me { 6.0 } else { 38.0 };
            (node.left, node.bottom) = (px(p.x - 60.0), px(lens.size.y - p.y + up));
            Visibility::Inherited
        });
        seen.set_if_neq(want);
    }
    for (id, hushed) in all {
        let node = Node { position_type: PositionType::Absolute, width: px(120), justify_content: JustifyContent::Center, ..default() };
        commands.spawn((Pip(id, hushed), node, BEHIND, Visibility::Hidden, Pickable::IGNORE)).with_children(|p| {
            let pill = Node { padding: UiRect::axes(px(12), px(5)), ..default() };
            p.spawn(panel(pill, PAPER, 18.0)).with_children(|p| wave(p, Some(id), 24.0, if hushed { 0xb9aeb8 } else { RED }));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une partie où Milo s'en va, Zoé prend sa place, et Milo revient sous un autre nom.
    #[test]
    fn a_hushed_friend_stays_so_but_a_newcomer_does_not_pay_for_it() {
        let mut g = game::Game::new(Arc::new(world::Island::new()), 1);
        let mut p = Party::default();
        let mut talk = Talk::default();
        g.join("Lila", default(), [1; 16]).unwrap();
        let milo = g.join("Milo", default(), [2; 16]).unwrap();
        p.state = Some(g.state());
        assert!(!talk.mutes(&p, milo));
        talk.hush(p.state.as_ref().unwrap().player(milo).unwrap().tag);
        assert!(talk.mutes(&p, milo) && !talk.mutes(&p, 0) && !talk.mutes(&p, 7));
        g.leave(milo);
        assert_eq!(g.join("Zoé", default(), [3; 16]), Ok(milo));
        let back = g.join("Malin", default(), [2; 16]).unwrap();
        p.state = Some(g.state());
        assert!(!talk.mutes(&p, milo), "Zoé n'a rien fait");
        assert!(back != milo && talk.mutes(&p, back), "un autre nom et une autre place ne suffisent pas");
        talk.hush(p.state.as_ref().unwrap().player(back).unwrap().tag);
        assert!(!talk.mutes(&p, back), "la même case rend la parole");
    }

    fn moment() -> Moment {
        Moment { down: true, hit: true, front: true, play: true, trial: false, talks: true, alone: false, cut: false }
    }

    /// Ce qui arrive à un micro ouvert quand on change ceci. Vrai s'il reste ouvert, et ce qui en est dit.
    fn then(trial: bool, change: impl Fn(&mut Moment)) -> (bool, Option<&'static str>) {
        let mut talk = Talk::default();
        let mut m = Moment { play: !trial, trial, ..moment() };
        assert_eq!(talk.follow(&m, Source::Fake, None), None);
        assert!(talk.on && talk.trial == trial);
        m.hit = false;
        change(&mut m);
        let said = talk.follow(&m, Source::Fake, None);
        // La touche toujours enfoncée ne le rouvre pas : il faut appuyer de nouveau.
        let on = talk.on;
        talk.follow(&Moment { play: !trial, trial, hit: false, ..moment() }, Source::Fake, None);
        assert_eq!(talk.on, on);
        (on, said)
    }

    #[test]
    fn only_a_held_key_in_front_of_ones_eyes_keeps_the_microphone_open() {
        for trial in [false, true] {
            assert_eq!(then(trial, |_| {}), (true, None));
            assert_eq!(then(trial, |m| m.down = false), (false, None));
            assert_eq!(then(trial, |m| m.front = false), (false, None), "la fenêtre n'est plus devant");
            assert_eq!(then(trial, |m| m.talks = false), (false, None));
            // D'une page à l'autre sans lâcher la touche : un essai ne part pas chez les voisins, une phrase ne devient pas un essai.
            assert_eq!(then(trial, |m| (m.play, m.trial) = (m.trial, m.play)), (false, None));
        }
        let (on, said) = then(false, |m| m.cut = true);
        assert!(!on && said.unwrap().contains("se couper"), "{said:?}");
        assert_eq!(then(true, |m| m.cut = true), (true, None), "un essai n'a besoin de personne");
    }

    #[test]
    fn some_presses_open_nothing_and_say_why() {
        type Change = fn(&mut Moment);
        let cases: [(Change, Option<&str>); 6] = [
            (|m| m.talks = false, Some("réglages")),
            (|m| m.cut = true, Some("coupée")),
            (|m| m.alone = true, Some("Personne")),
            (|m| m.front = false, None),
            (|m| m.play = false, None),
            (|m| m.hit = false, None),
        ];
        for (change, why) in cases {
            let (mut talk, mut m) = (Talk::default(), moment());
            change(&mut m);
            let said = talk.follow(&m, Source::Fake, None);
            assert!(!talk.on && !talk.mic.open());
            assert_eq!(said.is_some(), why.is_some(), "{said:?}");
            assert!(why.is_none_or(|w| said.unwrap().contains(w)), "{said:?}");
        }
    }

    /// Le micro s'est refermé tout seul alors que la touche est toujours tenue : on ne fait pas semblant.
    #[test]
    fn the_light_follows_the_microphone_and_not_the_key() {
        assert_eq!(light(false, false, false, &[]), None);
        assert!(light(true, false, false, &["Milo"]).unwrap().contains("s'ouvre"));
        assert!(light(false, true, false, &["Milo"]).unwrap().contains("Milo peut vous entendre"), "touche lâchée, micro pas encore fermé");
        assert!(light(true, true, false, &[]).unwrap().contains("rien n'est envoyé"));
        assert!(light(true, true, true, &["Milo"]).unwrap().contains("rien n'est envoyé"));
        assert!(light(true, true, false, &["Milo", "Zoé", "Lila"]).unwrap().contains("3 joueurs"));
    }

    #[test]
    fn one_always_finds_the_way_back_to_the_microphone_of_windows() {
        let list = ["a", "b"].map(|id| Micro { id: id.into(), name: format!("Micro {id}") });
        let next = |id: &str| after(&list, id).map_or("", |m| m.id.as_str());
        assert_eq!((next(""), next("a"), next("b")), ("a", "b", ""));
        assert_eq!((next("débranché depuis"), after(&[], "a"), after(&[], "")), ("", None, None));
        let mut set = Settings::default();
        assert_eq!(named(Some(&list), &set), "Celui de Windows");
        (set.mic, set.mic_name) = ("b".into(), "Mon beau casque".into());
        assert_eq!(named(None, &set), "Mon beau casque");
        assert_eq!(named(Some(&list), &set), "Micro b");
        assert_eq!(named(Some(&list[..1]), &set), "Mon beau casque (débranché)");
    }

    #[test]
    fn lips_follow_the_voice() {
        let mut talk = Talk::default();
        assert_eq!(talk.lips(0, 1.0), None);
        talk.open[2] = 0.9;
        assert_eq!(talk.lips(2, 1.0).unwrap().0, "mouth:a");
        assert!(talk.lips(500, 1.0).is_none(), "un mouton n'a pas de micro");
    }
}
