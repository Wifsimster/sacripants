//! Au large, quelque chose rôde. Personne n'écoute jamais le chef de la police.
//!
//! La première fois, ce n'est qu'un carton. Ensuite il approche, passe dessous, tourne, se tait, avale tout rond, et recrache
//! sur le ponton avec une chaussette en moins. Une fusée dans les mains, et c'est lui qui s'en va.

use world::Island;
use world::glam::{Vec2, Vec3, vec2, vec3};
use world::island::DEEP;

use super::{Egg, Scene};
use crate::play::{Game, Later, Player, flat};
use crate::*;

// Les temps de la scène, dans l'ordre où ils peuvent venir.
/// Un aileron arrive droit sur la baigneuse ou le baigneur…
pub const FAKE: u8 = 0;
/// … en carton, tenu par deux farceurs.
pub const JOKE: u8 = 1;
/// Le vrai : le baril au loin, l'ombre dessous, puis l'aileron qui tourne.
pub const RISE: u8 = 2;
/// Plus rien. Plus un bruit.
pub const HUSH: u8 = 3;
pub const GULP: u8 = 4;
pub const BURP: u8 = 5;
/// Au bout du ponton, il rend ce qu'il n'a pas aimé.
pub const SPIT: u8 = 6;
/// Il a avalé la fusée avec.
pub const BALLOON: u8 = 7;
/// Bredouille, il s'en retourne.
pub const AWAY: u8 = 8;
/// Ce que dure chaque temps, en secondes.
pub const LASTS: [f32; 9] = [6.5, 4.5, 15.0, 1.4, 2.2, 3.0, 6.0, 9.0, 3.0];

/// Dans la montée : l'instant où l'ombre arrive dessous, puis celui où l'aileron perce.
pub const UNDER: f32 = 6.0;
pub const SEEN: f32 = 9.0;
/// Quand la fusée part, dans son ventre.
pub const POP: f32 = 1.7;

/// La bouée qui sonne, au bout de son domaine : on la voit et on l'entend du ponton.
pub const BUOY: Vec3 = vec3(-16.0, 0.0, 123.0);

/// Au-delà de ces distances de la plage et du bout du ponton, on est chez lui. Il lui faut la place de tourner.
const HIS: [f32; 2] = [24.0, 18.0];
/// En deçà de celles-ci, on lui a échappé : il ne va ni sur le sable, ni entre les pieux.
const OURS: [f32; 2] = [20.0, 14.0];
/// Le répit : après un repas ou une scène coupée, après une fusée, et entre le carton et le vrai.
const REST: f32 = 26.0;
const FLAT: f32 = 70.0;
const BREATH: f32 = 5.0;

#[derive(Default)]
pub(crate) struct Shark {
    next: f32,
    /// Venu au moins une fois aujourd'hui, et si c'était du carton.
    last: Option<bool>,
    meals: usize,
    /// La fusée ne paie qu'une fois par jour.
    popped: bool,
}

/// Vers le large, à plat : dos au village, en contournant les îlots.
pub fn seaward(island: &Island, at: Vec3) -> Vec2 {
    let away = vec2(at.x, at.z).normalize_or(Vec2::Y);
    let clear = |d: &Vec2| (1..=4).all(|k| island.inland(at.x + d.x * 15.0 * k as f32, at.z + d.y * 15.0 * k as f32) < -8.0);
    [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6].map(|a| Vec2::from_angle(a).rotate(away)).into_iter().find(clear).unwrap_or(away)
}

/// Où il sort la tête pour rendre quelqu'un, face au bout du ponton.
pub fn mouth(island: &Island) -> Vec3 {
    island.spot("ponton").at.with_y(0.0) + vec3(0.0, 0.0, 10.0)
}

/// Où en est l'aileron de carton par rapport à sa victime : droit dessus, puis il s'arrête à deux brasses.
pub fn hoax(sea: Vec2, age: f32) -> Vec3 {
    let left = (1.0 - age / LASTS[FAKE as usize]).clamp(0.0, 1.0);
    let side = sea.perp() * (age * 2.6).sin() * 3.0 * left;
    let p = sea * (3.6 + 34.0 * left) + side;
    vec3(p.x, 0.0, p.y)
}

/// Est-il dans son ventre, ou tout comme ?
pub(super) fn swallowed(step: u8, age: f32) -> bool {
    matches!(step, GULP | BURP) || step == BALLOON && age < POP
}

/// Dans l'eau, à plus de tant de mètres de la plage et du ponton : ni sur les planches, ni sous la montagne.
fn out(g: &Game, p: &Player, [beach, pier]: [f32; 2]) -> bool {
    p.info.online
        && (DEEP..0.5).contains(&p.at.y)
        && g.island.inland(p.at.x, p.at.z) < -beach
        && flat(p.at).distance(flat(g.island.spot("ponton").at)) > pier
}

fn shout(g: &mut Game, at: Vec3, text: &str) {
    g.tell(To::All, Event::Shout { at: at.to_array(), text: text.into() });
}

pub(super) fn start(g: &mut Game, id: PlayerId) {
    let Some(at) = g.player(id).map(|p| p.at) else { return };
    // Le carton d'abord ; puis une fois sur trois, jamais deux de suite.
    let fake = match g.eggs.shark.last {
        None => true,
        Some(true) => false,
        Some(false) => g.dice.index(3) == 0,
    };
    g.eggs.shark.last = Some(fake);
    g.stage_egg(Egg::Shark, if fake { FAKE } else { RISE }, id, at);
}

/// Ce que l'on crie autour de la baignade, tant que la scène dure.
fn voices(g: &mut Game, s: Scene, at: Vec3) {
    let now = |t: f32| g.tick.saturating_sub(s.since) == (t / STEP).round() as u32;
    if s.step == JOKE {
        for (when, text) in [(0.7, "On vous a eu ! C'est du CARTON !"), (2.5, "Et la musique, c'est ma sœur ! Au tuba !")] {
            if now(when) {
                return shout(g, at + Vec3::Y * 1.2, text);
            }
        }
    }
    let (alarm, calm) = (now(SEEN + 0.7), now(SEEN + 2.6));
    if s.step != RISE || !(alarm || calm) {
        return;
    }
    // De la plage, on voit mieux que dans l'eau. Mais à plus de 34 m de l'œil, une bulle s'éteint.
    let sea = seaward(&g.island, at);
    let far = (-g.island.inland(at.x, at.z)).min(20.0);
    let beach = at + vec3(-sea.x, 0.0, -sea.y) * far + Vec3::Y * 3.0;
    if alarm {
        return shout(g, beach, "REQUIN ! Tout le monde DEHORS !");
    }
    // Assez loin pour que les deux bulles, vues du large, ne se cachent pas.
    let along = sea.perp() * 11.0;
    shout(g, beach + vec3(along.x, -0.8, along.y), "Mais non, mais non ! Restez ! L'eau est si bonne !");
}

pub(super) fn mind(g: &mut Game) {
    let Some((s, age)) = g.scene(Egg::Shark) else {
        // Un défi annoncé couperait la scène : autant attendre.
        if g.tick.is_multiple_of(8) && g.now > g.eggs.shark.next && g.herald.is_none() {
            let prey = |p: &&Player| p.stance == Stance::Swim && out(g, p, HIS);
            if let Some(id) = g.players.iter().find(prey).map(|p| p.info.id) {
                start(g, id);
            }
        }
        return;
    };
    // Dit à chaque pas : même si un défi ou un départ coupe la scène, il laisse souffler.
    g.eggs.shark.next = g.now + REST;
    let Some((me, caught)) = g.player(s.who).map(|p| (p.at.with_y(0.0), out(g, p, OURS))) else { return };
    // Il suit sa victime ; une fois la bouche ouverte, la scène ne bouge plus. Un défi peut encore l'en tirer.
    let at = if s.step < GULP { me } else { Vec3::from(s.at) };
    let inside = me.distance(at) < 25.0;
    let over = age >= LASTS[usize::from(s.step)];
    let next = |g: &mut Game, step| g.stage_egg(Egg::Shark, step, s.who, at);
    voices(g, s, at);
    match s.step {
        FAKE if over || !caught => {
            let kids = at + hoax(seaward(&g.island, Vec3::from(s.at)), age);
            g.stage_egg(Egg::Shark, JOKE, s.who, kids);
        }
        RISE | HUSH if !caught => {
            next(g, AWAY);
            if s.step == HUSH || age > SEEN {
                g.wink(s.who, secret::FIN);
                g.tell(To::One(s.who), Event::Notice("Il fait demi-tour. Le sable, il n'aime pas : ça gratte.".into()));
            }
        }
        GULP | BURP if !inside => {
            next(g, AWAY);
            g.wake(s.who);
        }
        BALLOON if inside && age >= POP && age - STEP < POP => pop(g, s.who, at),
        _ if !over => {}
        RISE => next(g, HUSH),
        HUSH => gulp(g, at),
        GULP => {
            let held = g.player(s.who).and_then(|p| p.info.hold);
            match held.filter(|h| g.prop(*h).is_some_and(|p| p.item == Item::Rocket)) {
                Some(rocket) => {
                    g.vanish(rocket, 60.0);
                    next(g, BALLOON);
                }
                None => next(g, BURP),
            }
        }
        BURP => spit(g, s.who),
        _ => {
            if s.step == JOKE {
                g.tell(To::All, Event::Notice("Le maire : « Vous voyez ? Du carton. La plage reste ouverte ! »".into()));
            }
            g.fold_egg(Egg::Shark);
            match s.step {
                JOKE => g.eggs.shark.next = g.now + BREATH,
                BALLOON => g.eggs.shark.next = g.now + FLAT,
                _ => {}
            }
        }
    }
}

/// D'un coup, par-dessous. À plusieurs dans l'eau, il choisit au dernier moment.
fn gulp(g: &mut Game, near: Vec3) {
    let bathers: Vec<_> =
        g.players.iter().filter(|p| out(g, p, OURS) && p.at.distance(near) < 30.0).map(|p| (p.info.id, p.at.with_y(0.0))).collect();
    let Some(&(id, at)) = bathers.get(g.dice.index(bathers.len().max(1))) else { return };
    if let Some(friend) = g.player(id).and_then(|p| p.info.carry) {
        g.release(friend);
    }
    // Il l'arrache aussi des mains de qui le porte.
    if let Some(by) = g.player_mut(id).and_then(|p| p.info.by.take())
        && let Some(q) = g.player_mut(by)
    {
        q.info.carry = None;
    }
    g.stage_egg(Egg::Shark, GULP, id, at);
    g.fling(id, vec3(0.0, 11.0, 0.0), 0.3, None);
    g.stun(id, LASTS[GULP as usize] + LASTS[BURP as usize]);
}

fn spit(g: &mut Game, id: PlayerId) {
    let from = mouth(&g.island);
    g.stage_egg(Egg::Shark, SPIT, id, from);
    g.teleport(id, from + vec3(0.0, 2.6, -2.0), 0.0);
    g.fling(id, vec3(0.0, 9.5, -17.0), 1.1, None);
    g.wink(id, secret::FIN);
    g.tell(To::One(id), Event::Notice("Recraché sur le ponton. Il a gardé une chaussette.".into()));
    // Au bout du ponton, quelqu'un a tout vu, même en dormant. Il fait d'abord crisser son ardoise.
    const FIRMIN: [&str; 4] = [
        "Mon ardoise dit que je chasse le requin le mardi. Quel jour sommes-nous ? Dommage.",
        "Il avale TOUT. Donnez-lui une fusée, pour voir… Moi, je n'ai rien dit.",
        "Il a gobé mon réveil, l'an dernier. Depuis, il est ponctuel.",
        "Quarante ans que je l'évite. C'est un métier.",
    ];
    let line = FIRMIN[g.eggs.shark.meals % FIRMIN.len()];
    g.eggs.shark.meals += 1;
    g.soon(3.6, Later::Say { who: Who::Firmin.body(), text: line.into() });
}

/// Une fusée, dans un ventre fermé : il rend tout, puis se dégonfle.
fn pop(g: &mut Game, id: PlayerId, at: Vec3) {
    let home = seaward(&g.island, at) * -4.0;
    g.teleport(id, at + Vec3::Y * 2.4, home.x.atan2(home.y));
    g.fling(id, vec3(home.x, 9.0, home.y), 0.8, None);
    g.wink(id, secret::FIN);
    if !std::mem::replace(&mut g.eggs.shark.popped, true) {
        g.reward(id, 120, "Un requin gonflable");
    }
    g.tell(To::All, Event::Notice("Le requin est parti par le haut. Il reviendra, une fois dégonflé.".into()));
}
