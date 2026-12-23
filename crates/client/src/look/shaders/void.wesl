// Ce qu'il y a dans la pierre noire : un trou plein d'étoiles. Et derrière, un couloir de lumières que l'on remonte.
// L'étiquette dit lequel (huit bits), et où l'on en est, de 0 à 1 (seize bits).
struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) local: vec3<f32>,
    @location(2) @interpolate(flat) right: vec3<f32>,
    @location(3) @interpolate(flat) up: vec3<f32>,
    @location(4) @interpolate(flat) ahead: vec3<f32>,
    @location(5) @interpolate(flat) what: vec2<f32>,
}

@vertex
fn vertex(@builtin(instance_index) k: u32, @location(0) position: vec3<f32>) -> Out {
    var out: Out;
    let m = mesh_functions::get_world_from_local(k);
    let tag = mesh_functions::get_tag(k);
    out.pos = (m * vec4(position, 1.0)).xyz;
    out.local = position;
    out.right = normalize(m[0].xyz);
    out.up = normalize(m[1].xyz);
    out.ahead = normalize(m[2].xyz);
    out.what = vec2(f32(tag >> 24u), f32(tag & 0xffffu) / 65535.0);
    out.clip = position_world_to_clip(out.pos);
    return out;
}

fn tint_of(k: f32) -> vec3<f32> {
    // Cinq couleurs, pas une de plus : c'est un vitrail, pas une huile sur une flaque.
    let c = array<vec3<f32>, 5>(vec3(1.0, 0.09, 0.36), vec3(1.0, 0.33, 0.05), vec3(1.0, 0.72, 0.13), vec3(0.05, 0.72, 0.66), vec3(0.13, 0.17, 1.0));
    let x = fract(k) * 5.0;
    let i = i32(floor(x));
    return mix(c[i % 5], c[(i + 1) % 5], smoothstep(0.25, 0.75, fract(x)));
}

// Un ciel dans lequel on avance : cinq nappes d'étoiles qui s'ouvrent l'une après l'autre.
fn depths(q: vec2<f32>, t: f32) -> vec3<f32> {
    let a = noise0(q * 0.11 + vec2(t * 0.004, 0.0)).r;
    let b = noise0(q * 0.19 + vec2(0.4, -t * 0.003)).g;
    let mist = smoothstep(0.42, 0.8, a);
    var c = vec3(0.004, 0.005, 0.022) + vec3(0.10, 0.03, 0.30) * mist * 0.7 + vec3(0.02, 0.17, 0.26) * smoothstep(0.5, 0.85, b) * 0.7;
    c += vec3(0.75, 0.20, 0.24) * pow(mist * smoothstep(0.4, 0.8, b), 2.0) * 0.6;
    for (var i = 0; i < 5; i++) {
        let z = fract(f32(i) * 0.2 + t * 0.03);
        let g = q * mix(19.0, 1.6, sqrt(z)) + f32(i) * 17.31;
        let cell = floor(g);
        let r = fract(sin(dot(cell, vec2(12.9898, 78.233)) + f32(i) * 3.7) * 43758.5453);
        let p = fract(g) - 0.5 - (vec2(fract(r * 13.7), fract(r * 71.3)) - 0.5) * 0.55;
        let big = fract(r * 7.9);
        let d = length(p);
        let there = step(0.5, r) * smoothstep(0.0, 0.25, z) * (1.0 - smoothstep(0.8, 1.0, z)) * (0.75 + 0.25 * sin(t * (1.0 + big * 2.0) + r * 90.0));
        let dot_ = pow(smoothstep(0.03 + 0.07 * big, 0.0, d), 1.6) * 5.0;
        // Les plus grosses scintillent en croix.
        let cross_ = smoothstep(0.24, 0.0, d) * smoothstep(0.012, 0.0, abs(p.x * p.y) * 3.0) * smoothstep(0.7, 1.0, big) * 1.6;
        c += mix(vec3(0.72, 0.84, 1.0), vec3(1.0, 0.82, 0.5), fract(r * 31.1)) * (dot_ + cross_) * there;
    }
    return c;
}

// Un carreau sur deux : 0 ou 1, le bord adouci.
fn stripe(x: f32, soft: f32) -> f32 {
    let u = abs(fract(x) - 0.5) * 4.0 - 1.0;
    return smoothstep(-soft, soft, u);
}

// Trois paysages l'un derrière l'autre : des rubans, une nappe à carreaux, la nuit. Puis une lumière blanche vient à notre rencontre.
fn corridor(p: vec3<f32>, f: f32) -> vec3<f32> {
    let t = globals.time;
    let far = clamp(p.z / 170.0, 0.0, 1.0);
    let side = atan2(abs(p.x), p.y - 1.0) / 3.14159265;
    let round = atan2(p.x, p.y - 1.0) / 6.2831853;
    // Le suivant arrive toujours par le fond.
    let g = f + far * 0.1;

    let lane = side * 30.0;
    let k = floor(lane);
    let u = fract(lane) - 0.5;
    let run = p.z * 0.0045 + t * RUSH_FLOW;
    let n = noise0(vec2(k * 0.173 + 0.03, run)).r;
    let m = noise0(vec2(k * 0.311 + 0.4, run * 1.6 + 0.2)).g;
    let thread = smoothstep(0.52, 0.05, abs(u));
    var ribbons = tint_of(k * 0.07 + p.z * 0.0035 + t * 0.045) * (0.10 + 3.4 * pow(smoothstep(0.36, 0.82, n), 1.7) * thread);
    ribbons += vec3(1.0, 0.93, 0.8) * pow(smoothstep(0.55, 0.9, m), 3.0) * thread * 2.4;

    let twist = round * 24.0 + sin(p.z * 0.021 - t * 0.4) * 1.6;
    let soft = 0.12 + far * 0.6;
    let knots = stripe(twist, soft) + stripe(p.z / 13.0 + t * RUSH_BEAT, soft);
    let dye = mix(vec3(0.86, 0.05, 0.06), vec3(0.04, 0.32, 0.72), smoothstep(-0.25, 0.25, sin(p.z * 0.017 + t * 0.5)));
    var cloth = mix(vec3(1.0, 0.96, 0.9), dye, knots * 0.5) * (0.78 + 0.34 * noise0(vec2(round * 2.0, p.z * 0.012 + t * 0.05)).r);

    let night = depths(vec2(round * 9.0, p.z * 0.05 + t * 0.32), t) * 1.3 + vec3(0.05, 0.42, 0.34) * pow(smoothstep(0.45, 0.8, noise0(vec2(round * 1.0, p.z * 0.002 + t * 0.02)).r), 2.0);

    var c = mix(ribbons, cloth, smoothstep(0.35, 0.39, g));
    c = mix(c, night, smoothstep(0.64, 0.69, g));
    // Au bout du couloir, toujours une lueur ; à la fin, elle nous rejoint.
    c += vec3(1.0, 0.86, 0.66) * pow(far, 5.0) * 2.2;
    let edge = mix(190.0, -40.0, smoothstep(0.84, 0.985, f));
    c = mix(c, vec3(1.25, 1.25, 1.22), smoothstep(edge - 26.0, edge + 26.0, p.z));
    // On y entre comme on ouvre les yeux.
    return c * smoothstep(0.0, 0.05, f);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    if (in.what.x > 0.5) { return vec4(corridor(in.local, in.what.y), 1.0); }
    let d = normalize(in.pos - view.world_position.xyz);
    let q = vec2(dot(d, in.right), dot(d, in.up)) / max(abs(dot(d, in.ahead)), 0.22);
    // Les étoiles naissent au milieu et gagnent les bords.
    let open = smoothstep(0.0, 1.0, in.what.y * 2.2 - length(in.local.xy - vec2(0.0, 2.4)) * 0.42);
    return vec4(depths(q * 1.3, globals.time) * open, 1.0);
}
