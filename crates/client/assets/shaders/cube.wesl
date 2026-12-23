// Le cube, tenu au-dessus de la nappe du port : vingt-six petits cubes arrondis, cherchés rayon par rayon.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Cube {
    eye: vec4<f32>,
    right: vec4<f32>,  // à l'échelle de l'écran, comme `up`
    up: vec4<f32>,
    ahead: vec4<f32>,
    view: mat4x4<f32>, // du cube au monde
    slice: vec4<f32>,  // la tranche qui tourne : axe, étage, angle, et 1 s'il y en a une
    more: vec4<f32>,   // temps, gommette visée (ou -1), fête en secondes, nuit de 0 à 1
    paint: array<vec4<u32>, 14>,
}
@group(1) @binding(0) var<uniform> cube: Cube;

const HALF: f32 = 0.482;
const ROUND: f32 = 0.085;
const TABLE: f32 = -2.95;
const LAMP: vec3<f32> = vec3(-0.42, 0.80, 0.43);

fn srgb(c: u32) -> vec3<f32> {
    let v = vec3(f32((c >> 16u) & 255u), f32((c >> 8u) & 255u), f32(c & 255u)) / 255.0;
    return pow(v, vec3(2.2));
}
/// 1 sous `lo`, 0 au-dessus de `hi`.
fn fall(lo: f32, hi: f32, x: f32) -> f32 {
    return 1.0 - smoothstep(lo, hi, x);
}
fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.11369));
    let r = q + dot(q, q.yx + 19.19);
    return fract((r.x + r.y) * r.x);
}

// ------------------------------------------------------------ la forme

/// Le repère de la tranche : elle a déjà tourné, on revient où elle était.
fn unspun(p: vec3<f32>) -> vec3<f32> {
    let s = sin(-cube.slice.z);
    let c = cos(-cube.slice.z);
    if (cube.slice.x < 0.5) { return vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z); }
    if (cube.slice.x < 1.5) { return vec3(c * p.x + s * p.z, p.y, c * p.z - s * p.x); }
    return vec3(c * p.x - s * p.y, s * p.x + c * p.y, p.z);
}

/// Le petit cube le plus proche, parmi ceux qui bougent ou ceux qui restent.
fn nearest(p: vec3<f32>, moving: bool) -> vec3<f32> {
    var c = clamp(round(p), vec3(-1.0), vec3(1.0));
    if (cube.slice.w < 0.5) { return c; }
    let a = i32(cube.slice.x + 0.5);
    let l = cube.slice.y;
    if (moving) {
        c[a] = l;
    } else if (abs(c[a] - l) < 0.5) {
        c[a] = select(0.0, select(-1.0, 1.0, p[a] > 0.0), abs(l) < 0.5);
    }
    return c;
}
fn brick(p: vec3<f32>) -> f32 {
    let q = abs(p) - (HALF - ROUND);
    return min(max(q.x, max(q.y, q.z)), 0.0) + length(max(q, vec3(0.0))) - ROUND;
}
fn shape(p: vec3<f32>) -> f32 {
    let d = brick(p - nearest(p, false));
    if (cube.slice.w < 0.5) { return d; }
    let r = unspun(p);
    return min(d, brick(r - nearest(r, true)));
}

struct Hit {
    t: f32,
    // Au plus près, en largeurs d'écran : de quoi dessiner le trait autour.
    miss: f32,
}
fn march(start: vec3<f32>, dir: vec3<f32>) -> Hit {
    var out = Hit(-1.0, 1e3);
    let b = dot(start, dir);
    let h = b * b - dot(start, start) + 7.6;
    if (h < 0.0) { return out; }
    var t = max(0.0, -b - sqrt(h));
    let end = -b + sqrt(h);
    for (var k = 0; k < 72; k++) {
        let d = shape(start + dir * t);
        if (d < 0.0009 * t) {
            out.t = t;
            out.miss = 0.0;
            return out;
        }
        out.miss = min(out.miss, d / t);
        t += d;
        if (t > end) { break; }
    }
    return out;
}

// ------------------------------------------------------------ les couleurs

fn dye(k: u32) -> vec3<f32> {
    switch k {
        case 0u: { return srgb(0xf0302eu); }
        case 1u: { return srgb(0xff8a1cu); }
        case 2u: { return srgb(0xfdf8eeu); }
        case 3u: { return srgb(0xffd21fu); }
        case 4u: { return srgb(0x25b34fu); }
        default: { return srgb(0x2a6fe8u); }
    }
}

/// La couleur d'un point touché. `eye` : d'où l'on regarde, dans le repère du cube.
fn plastic(at: vec3<f32>, dir: vec3<f32>, t: f32, pixel: f32) -> vec3<f32> {
    var p = at;
    var moving = false;
    if (cube.slice.w > 0.5) {
        let r = unspun(at);
        if (brick(r - nearest(r, true)) < brick(at - nearest(at, false))) {
            p = r;
            moving = true;
        }
    }
    let cell = nearest(p, moving);
    let l = p - cell;
    let q = max(abs(l) - (HALF - ROUND), vec3(0.0));
    var n = normalize(sign(l) * (q + vec3(1e-5)));
    // Quelle face regarde-t-on ?
    var a = 0;
    let m = abs(l);
    if (m.y > m.x && m.y >= m.z) { a = 1; } else if (m.z > m.x) { a = 2; }
    let side = sign(l[a]);
    let u = (a + 1) % 3;
    let v = (a + 2) % 3;
    var tint = srgb(0x1b1026u);
    var gloss = 0.25;
    if (cell[a] * side > 0.5) {
        let k = u32(a * 2 + select(0, 1, side < 0.0)) * 9u + u32(cell[u] + 1.0) * 3u + u32(cell[v] + 1.0);
        let e = abs(vec2(l[u], l[v])) - (0.405 - 0.10);
        let d = min(max(e.x, e.y), 0.0) + length(max(e, vec2(0.0))) - 0.10;
        let soft = pixel * t * 0.9 / max(0.15, abs(dot(n, dir)));
        let on = 1.0 - smoothstep(-soft, soft, d);
        var c = dye(cube.paint[k / 4u][k % 4u]);
        if (i32(k) == i32(cube.more.y)) {
            c = mix(c, vec3(1.0), 0.15 + 0.07 * sin(cube.more.x * 7.0)) * 1.06;
        }
        // La gommette est posée dessus : son bord accroche la lumière.
        let rim = smoothstep(-0.045, 0.0, d) * on;
        if (rim > 0.0) {
            var out = vec3(0.0);
            out[u] = sign(l[u]) * max(e.x, 0.0);
            out[v] = sign(l[v]) * max(e.y, 0.0);
            let push = select(vec3(0.0), normalize(out + vec3(1e-6)), dot(out, out) > 1e-7);
            n = normalize(n + push * rim * 0.42);
        }
        tint = mix(tint, c, on);
        gloss = mix(gloss, 1.0, on);
    }
    if (moving) {
        // La normale suit la tranche.
        let s = sin(cube.slice.z);
        let co = cos(cube.slice.z);
        if (cube.slice.x < 0.5) { n = vec3(n.x, co * n.y - s * n.z, s * n.y + co * n.z); }
        else if (cube.slice.x < 1.5) { n = vec3(co * n.x + s * n.z, n.y, co * n.z - s * n.x); }
        else { n = vec3(co * n.x - s * n.y, s * n.x + co * n.y, n.z); }
    }
    let w = (cube.view * vec4(n, 0.0)).xyz;
    let ray = (cube.view * vec4(dir, 0.0)).xyz;
    let lamp = normalize(LAMP);
    let lit = smoothstep(-0.15, 0.85, dot(w, lamp));
    // Les ombres tirent vers le violet, comme partout sur l'île.
    var c = tint * mix(vec3(0.40, 0.34, 0.56), vec3(1.06, 1.02, 0.94), lit);
    c += tint * vec3(0.30, 0.13, 0.10) * fall(-0.9, 0.1, w.y) * 0.6;
    let r = reflect(ray, w);
    let spot = pow(max(dot(r, lamp), 0.0), 42.0);
    c += vec3(1.0, 0.96, 0.86) * smoothstep(0.25, 0.75, spot) * 0.26 * gloss;
    // Deux bandes de lumière glissent sur le plastique quand on le tourne.
    let slant = r.x * 0.55 + r.y * 0.9 + r.z * 0.12;
    c += vec3(0.9, 0.95, 1.0) * 0.085 * gloss * (fall(0.13, 0.16, abs(slant - 0.52)) + 0.6 * fall(0.03, 0.05, abs(slant - 0.22)));
    let edge = pow(1.0 - max(dot(-ray, w), 0.0), 3.0);
    return c + vec3(0.55, 0.5, 0.85) * edge * 0.16;
}

// ------------------------------------------------------------ la table

/// Une rayure sur deux, adoucie à la taille du point.
fn stripe(x: f32, wide: f32) -> f32 {
    let w = max(wide, 0.0008);
    let f = abs(fract(x) - 0.5) - 0.25;
    return mix(smoothstep(-w, w, f), 0.5, smoothstep(0.22, 0.75, w));
}

fn table(eye: vec3<f32>, dir: vec3<f32>, pixel: f32) -> vec3<f32> {
    let t = (TABLE - eye.y) / min(dir.y, -0.02);
    let p = eye + dir * t;
    // Plus loin que le cube, la nappe devient floue.
    let blur = pixel * t / max(0.05, -dir.y) + max(0.0, t - 13.0) * 0.022;
    let side = pixel * t + max(0.0, t - 13.0) * 0.016;
    let turn = vec2(p.x * 0.94 + p.z * 0.34, p.z * 0.94 - p.x * 0.34) / 1.9;
    let s = stripe(turn.x, side / 1.9) + stripe(turn.y, blur / 1.9);
    let cream = srgb(0xfff3dau);
    let red = srgb(0xd8393cu);
    var c = mix(cream, red, s * 0.5);
    // Le fil du tissu.
    let near = 1.0 - smoothstep(9.0, 16.0, t);
    c *= 1.0 - 0.055 * near * (0.5 + 0.5 * sin(turn.x * 150.0)) - 0.055 * near * (0.5 + 0.5 * sin(turn.y * 150.0));
    // Une flaque de lumière, et l'ombre du cube.
    c *= 0.34 + 0.74 * exp(-dot(p.xz - vec2(0.4, -0.6), p.xz - vec2(0.4, -0.6)) * 0.012);
    let lamp = normalize(LAMP);
    var shade = 1.0;
    let b = dot(p, lamp);
    if (b * b - dot(p, p) + 14.0 > 0.0) {
        let o = (vec4(p, 0.0) * cube.view).xyz;
        let l = (vec4(lamp, 0.0) * cube.view).xyz;
        var k = 0.9;
        for (var n = 0; n < 26; n++) {
            let d = shape(o + l * k);
            shade = min(shade, 5.5 * d / k);
            k += clamp(d, 0.06, 0.8);
            if (shade < 0.004 || k > 8.5) { break; }
        }
        shade = clamp(shade, 0.0, 1.0);
        shade = shade * shade * (3.0 - 2.0 * shade);
    }
    let under = exp(-dot(p.xz, p.xz) * 0.16);
    c *= mix(vec3(0.33, 0.24, 0.42), vec3(1.0), shade);
    c *= 1.0 - 0.38 * under;
    // Une gerbe de rayons quand c'est rangé.
    if (cube.more.z > 0.0) {
        let a = atan2(p.z, p.x);
        let fade = smoothstep(0.0, 0.3, cube.more.z) * fall(3.0, 7.0, cube.more.z);
        let ray = smoothstep(0.35, 0.75, sin(a * 11.0 + cube.more.x * 0.8)) * exp(-length(p.xz) * 0.13);
        c += srgb(0xffc22eu) * ray * fade * 0.55;
    }
    return c;
}

/// Des confettis, qui tombent en se balançant.
fn confetti(at: vec2<f32>, party: f32) -> vec4<f32> {
    var out = vec4(0.0);
    for (var k = 0; k < 72; k++) {
        let f = f32(k);
        let born = hash(vec2(f, 1.0)) * 1.3;
        let age = party - born;
        if (age < 0.0) { continue; }
        let speed = 0.34 + 0.40 * hash(vec2(f, 2.0));
        let home = (hash(vec2(f, 3.0)) * 2.0 - 1.0) * 1.75;
        let c = vec2(home + 0.09 * sin(age * 2.6 + f), 1.12 - age * speed);
        let turn = age * (1.5 + 3.0 * hash(vec2(f, 4.0))) + f;
        let d = at - c;
        var q = vec2(d.x * cos(turn) + d.y * sin(turn), d.y * cos(turn) - d.x * sin(turn));
        // Il se présente de face, puis de profil.
        q.y /= 0.25 + 0.75 * abs(cos(age * 4.0 + f * 2.0));
        let e = max(abs(q.x) - 0.020, abs(q.y) - 0.012);
        let on = 1.0 - smoothstep(-0.0015, 0.0015, e);
        if (on > 0.0) {
            out = mix(out, vec4(dye(u32(k) % 6u) * (0.75 + 0.35 * abs(sin(age * 4.0 + f))), 1.0), on);
        }
    }
    return out;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - 0.5) * vec2(2.0, -2.0) * vec2(in.size.x / in.size.y, 1.0);
    let ray = cube.ahead.xyz + cube.right.xyz * at.x + cube.up.xyz * at.y;
    let dir = normalize(ray);
    let pixel = 2.0 * length(cube.up.xyz) / in.size.y;
    var c = table(cube.eye.xyz, dir, pixel);

    // On amène l'œil dans le repère du cube plutôt que l'inverse.
    let o = (vec4(cube.eye.xyz, 0.0) * cube.view).xyz;
    let d = (vec4(dir, 0.0) * cube.view).xyz;
    let hit = march(o, d);
    // Un trait autour, comme tout ce qui vit sur l'île.
    let line = 0.0052;
    c = mix(c, srgb(0x2a0b36u), 1.0 - smoothstep(line - pixel, line + pixel, hit.miss));
    if (hit.t > 0.0) {
        c = plastic(o + d * hit.t, d, hit.t, pixel);
    }
    c = mix(c, c * vec3(0.52, 0.50, 0.86), cube.more.w * 0.75);
    let edge = (in.uv - 0.5) * vec2(1.05, 1.0);
    c *= 1.0 - 0.62 * smoothstep(0.16, 0.85, dot(edge, edge) * 1.7);
    if (cube.more.z > 0.0 && cube.more.z < 7.0) {
        let bits = confetti(at, cube.more.z);
        c = mix(c, bits.rgb, bits.a);
    }
    let g = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715))));
    return vec4(max(c + (g - 0.5) / 400.0, vec3(0.0)), 1.0);
}
