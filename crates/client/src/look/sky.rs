//! Ce que l'heure fait de la lumière. Les couleurs viennent de Petit Peuple.

use bevy::prelude::*;
use world::noise::{mix, smooth};

use super::{Grade, Sky};

/// Où en est la journée : 0 l'aube, 0,72 la tombée de la nuit, 1 l'aube suivante.
#[derive(Resource)]
pub struct Hour {
    pub phase: f32,
    /// La lune a cligné de l'œil jusqu'à cet instant.
    pub wink: f32,
    /// Le milieu de l'anneau ouvert le plus proche, et la force de sa lueur.
    pub ring: Vec4,
    /// La dernière onde sur son voile, à l'heure des shaders, puis sa place ; et ce que l'anneau vole aux lampes, de 0 à 1.
    pub gate: Vec4,
    /// L'heure qu'une scène impose au ciel. À redire à chaque image : sans quoi, le soleil retourne où il devrait être.
    pub staged: Option<f32>,
}

pub const NIGHT: f32 = 0.72;

/// Une couleur de la palette, en lumière.
fn tone(hex: u32, k: f32) -> Vec3 {
    let c = Srgba::rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    LinearRgba::from(c).to_vec3() * k
}

struct Tone {
    at: f32,
    sun: Vec3,
    sky: Vec3,
    ground: Vec3,
    haze: Vec3,
    zenith: Vec3,
    tint: Vec3,
    warm: Vec3,
    exposure: f32,
}

fn hours() -> [Tone; 9] {
    let night = |at| Tone {
        at,
        sun: tone(0x9db8ff, 0.72),
        sky: tone(0x5570c8, 0.6),
        ground: tone(0x2c3560, 0.55),
        haze: tone(0x2c3c78, 0.62),
        zenith: tone(0x0d1642, 0.8),
        tint: vec3(0.86, 0.94, 1.22),
        warm: vec3(1.04, 1.0, 0.98),
        exposure: 1.18,
    };
    let dawn = |at| Tone {
        at,
        sun: tone(0xffb58a, 1.5),
        sky: tone(0xb9aee0, 0.62),
        ground: tone(0x8a7a78, 0.4),
        haze: tone(0xf5c8b0, 0.85),
        zenith: tone(0x6f86c9, 0.62),
        tint: vec3(0.96, 0.94, 1.12),
        warm: vec3(1.05, 1.0, 0.95),
        exposure: 0.86,
    };
    [
        dawn(0.0),
        Tone {
            at: 0.08,
            sun: tone(0xffe0b2, 2.3),
            sky: tone(0xa9cdf2, 0.72),
            ground: tone(0x9fae7c, 0.42),
            haze: tone(0xd2ebf8, 1.05),
            zenith: tone(0x4794e4, 0.95),
            tint: vec3(0.94, 0.97, 1.1),
            warm: vec3(1.03, 1.0, 0.95),
            exposure: 0.76,
        },
        Tone {
            at: 0.3,
            sun: tone(0xfff0d4, 2.7),
            sky: tone(0xa5d0ff, 0.8),
            ground: tone(0xa9b884, 0.46),
            haze: tone(0xbfe6fb, 1.2),
            zenith: tone(0x2f86ea, 1.05),
            tint: vec3(0.93, 0.98, 1.1),
            warm: vec3(1.02, 1.0, 0.96),
            exposure: 0.7,
        },
        Tone {
            at: 0.52,
            sun: tone(0xffe2ac, 2.65),
            sky: tone(0xaed0f6, 0.74),
            ground: tone(0xb0ac7c, 0.44),
            haze: tone(0xd2e8f4, 1.15),
            zenith: tone(0x3f8ce2, 1.0),
            tint: vec3(0.94, 0.96, 1.12),
            warm: vec3(1.04, 1.0, 0.94),
            exposure: 0.72,
        },
        Tone {
            at: 0.62,
            sun: tone(0xffbf74, 2.55),
            sky: tone(0xb4b8ec, 0.68),
            ground: tone(0xb8946e, 0.44),
            haze: tone(0xf9cf9c, 0.92),
            zenith: tone(0x6c7fc4, 0.7),
            tint: vec3(0.96, 0.92, 1.16),
            warm: vec3(1.07, 1.0, 0.9),
            exposure: 0.78,
        },
        Tone {
            at: 0.69,
            sun: tone(0xff8456, 1.5),
            sky: tone(0x9486d0, 0.6),
            ground: tone(0x7a5a6a, 0.38),
            haze: tone(0xee8f72, 0.75),
            zenith: tone(0x4c4a94, 0.55),
            tint: vec3(0.96, 0.9, 1.2),
            warm: vec3(1.07, 0.98, 0.94),
            exposure: 0.92,
        },
        night(NIGHT + 0.045),
        night(0.93),
        dawn(1.0),
    ]
}

fn at(phase: f32) -> Tone {
    let all = hours();
    let k = (1..all.len() - 1).find(|k| all[*k].at >= phase).unwrap_or(all.len() - 1);
    let (a, b) = (&all[k - 1], &all[k]);
    let f = smooth(a.at, b.at, phase);
    Tone {
        at: phase,
        sun: a.sun.lerp(b.sun, f),
        sky: a.sky.lerp(b.sky, f),
        ground: a.ground.lerp(b.ground, f),
        haze: a.haze.lerp(b.haze, f),
        zenith: a.zenith.lerp(b.zenith, f),
        tint: a.tint.lerp(b.tint, f),
        warm: a.warm.lerp(b.warm, f),
        exposure: mix(a.exposure, b.exposure, f),
    }
}

/// 0 le jour, 1 au cœur de la nuit.
pub fn darkness(phase: f32) -> f32 {
    smooth(NIGHT - 0.05, NIGHT + 0.03, phase).min(1.0 - smooth(0.95, 1.0, phase))
}

/// Du ciel rouge au petit matin : la dernière minute d'une journée de fête, puis toute la nuit.
pub fn evening(phase: f32) -> bool {
    (NIGHT - 0.09..0.97).contains(&phase)
}

/// Vers le soleil, ou vers la lune la nuit ; et la part de lumière qui en vient.
fn sun(phase: f32) -> (Vec3, f32) {
    let from = |yaw: f32, up: f32| vec3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
    let (turn, back) = (NIGHT + 0.012, 0.968);
    if phase > turn && phase < back {
        return (from(0.55, 0.62), smooth(turn, turn + 0.03, phase).min(1.0 - smooth(back - 0.02, back, phase)));
    }
    let day = if phase >= back { phase - 1.0 } else { phase };
    let f = ((day + 0.032) / (turn + 0.032)).clamp(0.0, 1.0);
    let there = smooth(back - 1.0, back - 1.0 + 0.03, day).min(1.0 - smooth(turn - 0.03, turn, day));
    (from(mix(1.75, -1.75, f), 0.3 + (f * std::f32::consts::PI).sin() * 0.66), there)
}

/// Le ciel, l'étalonnage de l'image et la couleur du soleil pour une heure donnée.
pub fn light(phase: f32, wink: bool) -> (Sky, Grade) {
    let phase = phase.rem_euclid(1.0);
    let h = at(phase);
    let (dir, there) = sun(phase);
    let dark = darkness(phase);
    // Le sol renvoie à peu près la moitié de la lumière, sinon un pré au soleil éblouirait.
    let soil = |hex, k| tone(hex, k).extend(0.0);
    let sky = Sky {
        sun: dir.extend(dark),
        sun_col: (h.sun * there).extend(0.96),
        top: h.sky.extend(0.46),
        gnd: h.ground.extend(0.3 * (1.0 - dark * 0.6)),
        haze: h.haze.extend(0.0021),
        zenith: h.zenith.extend(smooth(0.3, 0.9, dark)),
        wind: vec4(0.86, 0.5, 0.46, 1.1),
        grass_a: soil(0x92b350, 0.5),
        grass_b: soil(0x699e4a, 0.5),
        grass_c: soil(0xc2bf66, 0.5),
        sand: soil(0xf2daa4, 0.6),
        earth: soil(0xd2ac7a, 0.7),
        shallow: soil(0x5bd0c4, 0.8),
        deep: tone(0x1477b4, 1.0).lerp(tone(0x22405e, 1.0), dark * 0.6).extend(0.0),
        moon: vec3(0.40, 0.52, -0.76).normalize().extend(if wink { 1.0 } else { 0.0 }),
        ring: Vec4::ZERO,
        beast: Vec4::ZERO,
        gate: Vec4::ZERO,
    };
    let grade = Grade {
        tint: h.tint.extend(h.exposure),
        warm: h.warm.extend(1.05 - dark * 0.12),
        lens: vec4(0.24, 0.0, 0.0, 0.0),
        trip: Vec4::ZERO,
    };
    (sky, grade)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_never_jumps() {
        let mut before = light(0.0, false).0;
        for k in 1..=2000 {
            let now = light(k as f32 / 2000.0 % 1.0, false).0;
            // La direction change d'un coup au passage du soleil à la lune, mais sans lumière à ce moment-là.
            assert!((now.sun_col - before.sun_col).length() < 0.12, "saut de lumière à {k}");
            assert!((now.top - before.top).length() < 0.05);
            if (now.sun.xyz() - before.sun.xyz()).length() > 0.2 {
                assert!(now.sun_col.xyz().length() < 0.15, "le soleil saute en pleine lumière à {k}");
            }
            before = now;
        }
    }
}
