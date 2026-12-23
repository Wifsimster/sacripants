// Partagé par toutes les matières : le ciel du moment, les cartes de l'île et la lumière.
// Porté de Petit Peuple (GLSL) ; une « tuile » de là-bas vaut quatre mètres ici.

import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::{view, globals, lights},
    view_transformations::position_world_to_clip,
    shadows::fetch_directional_shadow,
};

struct Sky {
    sun: vec4<f32>,       // vers la lumière, part de nuit
    sun_col: vec4<f32>,   // couleur, force des ombres
    top: vec4<f32>,       // lumière d'en haut, hauteur de l'herbe
    gnd: vec4<f32>,       // lumière d'en bas, ombres des nuages
    haze: vec4<f32>,      // couleur, densité
    zenith: vec4<f32>,    // le haut du ciel, étoiles
    wind: vec4<f32>,      // x, z, force, rafales
    grass_a: vec4<f32>,   // couleur, recul de l'œil (1 d'ordinaire)
    grass_b: vec4<f32>,
    grass_c: vec4<f32>,
    sand: vec4<f32>,
    earth: vec4<f32>,
    shallow: vec4<f32>,
    deep: vec4<f32>,
    moon: vec4<f32>,      // vers la lune, clin d'œil
    ring: vec4<f32>,      // le milieu de l'anneau ouvert, sa force
    beast: vec4<f32>,     // l'ombre sous l'eau : x, z, cap, force (négative : il monte à la verticale)
    gate: vec4<f32>,      // la dernière onde sur son voile : son instant, sa place ; puis ce qu'il prend de courant
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var tiled: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var shape_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var clamped: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var ways_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var glow_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var cobble_map: texture_2d<f32>;

const TILE: f32 = 0.25;
const HALF: f32 = 200.0;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
}

fn lin(c: vec3<f32>) -> vec3<f32> { return c * c * (c * 0.305306 + 0.682171) + c * 0.012523; }
fn map_at(p: vec2<f32>) -> vec2<f32> { return (p + HALF) / (2.0 * HALF); }
fn noise(p: vec2<f32>) -> vec4<f32> { return textureSample(noise_map, tiled, p); }
fn noise0(p: vec2<f32>) -> vec4<f32> { return textureSampleLevel(noise_map, tiled, p, 0.0); }
fn dots(p: vec2<f32>) -> f32 { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }

// La couleur du ciel à cette hauteur, sans soleil ni nuages.
fn sky_at(up: f32) -> vec3<f32> { return mix(sky.haze.rgb, sky.zenith.rgb, 1.0 - exp(-max(up, 0.0) * 4.2)); }

fn shadow_at(P: vec3<f32>, N: vec3<f32>, frag: vec2<f32>) -> f32 {
    if (lights.n_directional_lights == 0u) { return 1.0; }
    let z = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), vec4(P, 1.0));
    return mix(1.0, fetch_directional_shadow(0u, vec4(P, 1.0), N, z, frag), sky.sun_col.w);
}

// L'ombre de nuages que personne ne voit passer.
fn cloud_at(p: vec2<f32>) -> f32 {
    let q = p * TILE * 0.021 - sky.wind.xy * globals.time * 0.006;
    let n = noise0(q).r * 0.65 + noise0(q * 2.3 + 0.37).g * 0.35;
    return 1.0 - sky.gnd.w * smoothstep(0.5, 0.72, n);
}

// Ce que l'anneau laisse aux lampes quand il compose : de moins en moins. Elles peinent, mais ne clignotent jamais : la moitié de
// l'île, ou toute la grotte, en dépend.
fn power() -> f32 {
    return 1.0 - sky.gate.w * (0.76 + 0.05 * sin(globals.time * 5.0) + 0.04 * sin(globals.time * 3.1));
}

// Lampes, fenêtres et feux, peints d'en haut dans une seule carte.
fn lamps_at(P: vec3<f32>, N: vec3<f32>, ground: f32) -> vec3<f32> {
    let fall = exp(-max(0.0, P.y - ground - 3.0) * 0.22);
    // Sous le chapiteau du casino, le lustre reste allumé en plein jour.
    let night = max(sky.sun.w, 0.42 * (1.0 - smoothstep(6.5, 8.6, distance(P.xz, HALL))));
    return textureSampleLevel(glow_map, clamped, map_at(P.xz), 0.0).rgb * 3.3 * night * fall * (0.82 + 0.18 * abs(N.y)) * power();
}

// Les mailles de lumière qui dansent au fond d'une piscine.
fn ripples(p: vec2<f32>) -> f32 {
    let t = globals.time;
    let a = noise0(p + vec2(t * 0.019, -t * 0.013)).r;
    let b = noise0(p * 1.31 + vec2(-t * 0.016, t * 0.021) + 0.41).g;
    return pow(clamp(1.0 - abs(a - b) * 5.5, 0.0, 1.0), 4.0);
}

// L'anneau ouvert éclaire autour de lui comme une piscine la nuit.
fn ring_at(P: vec3<f32>, N: vec3<f32>) -> vec3<f32> {
    if (sky.ring.w <= 0.0) { return vec3(0.0); }
    let d = sky.ring.xyz - P;
    let r = length(d);
    let mesh = ripples((P.xz + P.y * vec2(0.6, 0.8)) * 0.085);
    let near = clamp((dot(N, d / r) + 0.35) / 1.35, 0.0, 1.0) / (1.0 + r * r * 0.13);
    return (vec3(0.1, 0.44, 0.95) * 4.2 + vec3(0.5, 0.95, 1.1) * mesh * 5.5) * sky.ring.w * near;
}

// La pièce qui n'existe pas n'a qu'une lampe : le mur où l'on signe.
fn room_lit(albedo: vec3<f32>, N: vec3<f32>, P: vec3<f32>, ao: f32) -> vec3<f32> {
    let d = NOWHERE + vec3(0.0, 3.0, 6.4) - P;
    let r = length(d);
    var light = mix(vec3(0.16, 0.1, 0.3), vec3(0.34, 0.3, 0.66), N.y * 0.5 + 0.5);
    light += vec3(1.0, 0.6, 0.28) * clamp((dot(N, d / r) + 0.4) / 1.4, 0.0, 1.0) * 2.6 / (1.0 + r * r * 0.05);
    return albedo * (light + ring_at(P, N)) * mix(1.0, ao, 0.6);
}

// Sous terre, plus de soleil : seulement la lueur des cristaux.
fn cave_lit(albedo: vec3<f32>, N: vec3<f32>, P: vec3<f32>, ao: f32) -> vec3<f32> {
    if (P.x > 0.0) { return room_lit(albedo, N, P, ao); }
    var light = mix(vec3(0.05, 0.035, 0.09), vec3(0.11, 0.1, 0.24), N.y * 0.5 + 0.5);
    for (var k = 0; k < 8; k++) {
        let c = CRYSTALS[k];
        let d = c.xyz + vec3(0.0, c.w * 0.9, 0.0) - P;
        let r = length(d);
        let pulse = 0.88 + 0.12 * sin(globals.time * 1.3 + f32(k) * 2.1);
        light += CRYSTAL_GLOW[k] * c.w * pulse * clamp((dot(N, d / r) + 0.35) / 1.35, 0.0, 1.0) * 1.5 / (1.0 + r * r * 0.11);
    }
    light *= power();
    light += ring_at(P, N);
    let V = normalize(view.world_position.xyz - P);
    light += vec3(0.10, 0.09, 0.2) * pow(1.0 - clamp(dot(N, V), 0.0, 1.0), 3.0);
    return albedo * light * mix(1.0, ao, 0.7);
}

// De l'autre côté de la pierre noire : 1, le couloir ; 2, la chambre ; 0, partout ailleurs.
fn beyond(P: vec3<f32>) -> i32 {
    if (P.y > -20.0) { return 0; }
    if (abs(P.x - ROOM.x) < 7.0 && abs(P.z - ROOM.z) < 7.0) { return 2; }
    if (abs(P.x - RUSH.x) < 12.0 && P.z > RUSH.z - 20.0 && P.z < RUSH.z + 175.0) { return 1; }
    return 0;
}

// Le couloir éclaire de partout et change d'avis ; dans la chambre, la lumière vient du sol.
fn beyond_lit(albedo: vec3<f32>, N: vec3<f32>, P: vec3<f32>, ao: f32, where_: i32) -> vec3<f32> {
    let V = normalize(view.world_position.xyz - P);
    let rim = pow(1.0 - clamp(dot(N, V), 0.0, 1.0), 3.0);
    if (where_ == 1) {
        let t = globals.time * 0.5;
        let left = vec3(0.95, 0.42, 0.55) + 0.25 * vec3(sin(t), sin(t + 2.1), sin(t + 4.2));
        let right = vec3(0.35, 0.6, 0.95) + 0.25 * vec3(sin(t + 3.0), sin(t + 5.1), sin(t + 1.2));
        let light = mix(right, left, N.x * 0.5 + 0.5) * 0.75 + vec3(1.0, 0.85, 0.65) * clamp(N.z, 0.0, 1.0) * 0.55 + vec3(0.25) * (N.y * 0.5 + 0.5);
        return albedo * light * mix(1.0, ao, 0.6) + vec3(0.9, 0.8, 1.0) * rim * 0.16;
    }
    let key = clamp(dot(N, vec3(-0.36, 0.72, -0.6)) * 0.6 + 0.4, 0.0, 1.0);
    let low = exp(-max(P.y - ROOM.y, 0.0) * 0.55);
    var light = vec3(0.93, 0.96, 0.98) + vec3(0.30, 0.28, 0.26) * key + vec3(0.42, 0.44, 0.44) * low * clamp(0.55 - N.y, 0.0, 1.0);
    // Les dalles, elles, sont la lampe.
    if (N.y > 0.9 && P.y < ROOM.y + 0.04) { light = vec3(1.72, 1.75, 1.75) - 0.009 * dot(P.xz - ROOM.xz, P.xz - ROOM.xz); }
    return albedo * light * mix(1.0, ao, 0.85) + vec3(0.8, 0.9, 0.95) * rim * 0.05;
}

fn lit(albedo: vec3<f32>, N: vec3<f32>, P: vec3<f32>, ao: f32, leaf: f32, frag: vec2<f32>) -> vec3<f32> {
    let where_ = beyond(P);
    if (where_ > 0) { return beyond_lit(albedo, N, P, ao, where_); }
    if (P.y < -20.0) { return cave_lit(albedo, N, P, ao); }
    let L = sky.sun.xyz;
    let V = normalize(view.world_position.xyz - P);
    let ndl = dot(N, L);
    let wrap = mix(0.16, 0.55, leaf);
    let dif = clamp((ndl + wrap) / (1.0 + wrap), 0.0, 1.0);
    var sh = 0.0;
    if (dif > 0.0 || leaf > 0.0) { sh = shadow_at(P, N, frag) * cloud_at(P.xz); }
    let sun = sky.sun_col.rgb * sh;
    var light = sun * dif;
    // La lumière traverse les feuilles placées à contre-jour.
    let through = pow(clamp(dot(-V, L) * 0.5 + 0.5, 0.0, 1.0), 3.0);
    light += sun * leaf * through * 0.55 * vec3(1.0, 0.95, 0.55);
    var amb = mix(sky.gnd.rgb, sky.top.rgb, N.y * 0.5 + 0.5);
    amb += sky.sun_col.rgb * 0.07 * clamp(-ndl * 0.5 + 0.5, 0.0, 1.0);
    // Le cœur d'un feuillage n'est jamais noir : la lumière y rebondit, verte et tiède.
    let open = mix(mix(ao * ao, 1.0, 0.12), mix(ao, 1.0, 0.4), leaf);
    amb += sky.sun_col.rgb * vec3(0.11, 0.13, 0.05) * leaf * (1.0 - ao * 0.6);
    light = light * mix(1.0, ao, 0.45) + amb * open;
    light += (lamps_at(P, N, P.y) + ring_at(P, N)) * mix(0.55, 1.0, ao);
    // Un liseré de ciel détache les formes du sol.
    let rim = pow(1.0 - clamp(dot(N, V), 0.0, 1.0), 3.5);
    light += (sky.top.rgb * 0.55 + sun * 0.18) * rim * ao;
    return albedo * light;
}

fn hazed(c: vec3<f32>, P: vec3<f32>) -> vec3<f32> {
    let d = length(view.world_position.xyz - P);
    if (beyond(P) > 0) { return c; }
    if (P.y < -20.0) { return mix(c, vec3(0.05, 0.04, 0.12), 0.5 * (1.0 - exp(-d * 0.018)) * step(P.x, 0.0)); }
    let f = 1.0 - exp(-max(0.0, d - 24.0) * sky.haze.w);
    return clamp(mix(c, sky.haze.rgb, clamp(f, 0.0, 0.92)), vec3(0.0), vec3(40.0));
}

// La couleur d'un pré : de grands lavis, des taches, puis un grain fin.
fn meadow(q: vec2<f32>) -> vec3<f32> {
    let p = q * TILE;
    let a = noise0(p * 0.041).r;
    let b = noise0(p * 0.13 + 0.3).g;
    let c = noise0(p * 0.47).r;
    var g = mix(sky.grass_a.rgb, sky.grass_b.rgb, smoothstep(0.38, 0.62, a));
    g = mix(g, sky.grass_c.rgb, smoothstep(0.54, 0.74, b) * 0.6);
    return g * (0.9 + 0.2 * c);
}

