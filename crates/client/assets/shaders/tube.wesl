// Un vieux tube et le meuble autour : la borne, le Minitel, ou l'ordinateur de 1997.
// Toutes les longueurs sont en hauteurs de fenêtre, depuis son milieu, vers la droite et vers le bas.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Glass {
    rect: vec4<f32>,   // milieu du tube, moitié de sa largeur, moitié de sa hauteur
    canvas: vec4<f32>, // taille de la toile, pixels d'écran par point, meuble (0 borne, 1 Minitel, 2 ordinateur)
    tone: vec4<f32>,   // temps, allumage de 0 à 1, bombé, force du balayage
    light: vec4<f32>,  // couleur moyenne de la toile : c'est elle qui éclaire le meuble ; et force du halo
}
@group(1) @binding(0) var<uniform> glass: Glass;
@group(1) @binding(1) var canvas: texture_2d<f32>;
@group(1) @binding(2) var smp: sampler;

fn rbox(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2(0.0))) - r;
}
fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.11369));
    let r = q + dot(q, q.yx + 19.19);
    return fract((r.x + r.y) * r.x);
}
fn srgb(c: u32) -> vec3<f32> {
    let v = vec3(f32((c >> 16u) & 255u), f32((c >> 8u) & 255u), f32(c & 255u)) / 255.0;
    return pow(v, vec3(2.2));
}
fn over(a: vec3<f32>, b: vec3<f32>, k: f32) -> vec3<f32> {
    return mix(a, b, clamp(k, 0.0, 1.0));
}
/// 1 sous `lo`, 0 au-dessus de `hi`.
fn fall(lo: f32, hi: f32, x: f32) -> f32 {
    return 1.0 - smoothstep(lo, hi, x);
}
/// 1 dedans, 0 dehors, sans escalier.
fn inside(d: f32, aa: f32) -> f32 {
    return 1.0 - smoothstep(-aa, aa, d);
}

// ------------------------------------------------------------ l'image

/// Des points nets, sans qu'aucun soit plus large que son voisin.
fn sharp(uv: vec2<f32>) -> vec3<f32> {
    let k = max(glass.canvas.z, 1.0);
    let t = uv * glass.canvas.xy;
    let c = fract(t) - 0.5;
    let r = 0.5 - 0.5 / k;
    let f = (c - clamp(c, vec2(-r), vec2(r))) * k + 0.5;
    return textureSampleLevel(canvas, smp, (floor(t) + f) / glass.canvas.xy, 0.0).rgb;
}
fn soft(uv: vec2<f32>, wide: f32, taps: i32) -> vec3<f32> {
    var sum = vec3(0.0);
    for (var k = 0; k < taps; k++) {
        let a = f32(k) * 2.39996;
        let at = vec2(cos(a), sin(a)) * sqrt((f32(k) + 0.5) / f32(taps)) * wide;
        sum += textureSampleLevel(canvas, smp, uv + at / glass.canvas.xy, 0.0).rgb;
    }
    return sum / f32(taps);
}

fn screen(q: vec2<f32>, b: vec2<f32>, aa: f32) -> vec3<f32> {
    let u = q / b;
    var w = u + u * u.yx * u.yx * glass.tone.z;
    let on = glass.tone.y;
    // À l'allumage, une ligne, puis une image.
    w.y /= max(0.004, smoothstep(0.1, 0.75, on));
    w.x /= max(0.05, smoothstep(0.0, 0.3, on));
    let uv = w * 0.5 + 0.5;
    let lit = inside(rbox(w * b, b, 0.012), aa * 1.2);
    var c = sharp(clamp(uv, vec2(0.0), vec2(1.0)));
    // Ce que la lumière déborde dans le verre.
    let halo = soft(uv, 2.6, 14);
    c = max(c, halo * glass.light.w) + halo * halo * glass.light.w * 0.6;
    let line = 0.5 + 0.5 * cos(uv.y * glass.canvas.y * 6.28318);
    c *= 1.0 - glass.tone.w * line * (1.0 - 0.45 * dot(c, vec3(0.3, 0.5, 0.2)));
    c *= 1.0 + 0.018 * sin(uv.y * 5.0 - glass.tone.x * 2.6);
    c += vec3(1.0) * (1.0 - smoothstep(0.55, 0.95, on)) * 0.8;
    c *= lit;
    // Le verre : plus sombre dans les coins, avec le reflet d'une fenêtre qui n'existe pas.
    let far = dot(u * u, vec2(0.5));
    c *= 1.0 - 0.34 * far * far;
    c += srgb(0x0c0a14u) * 0.5;
    let shine = smoothstep(0.0, 0.5, -u.y - u.x * 0.35 - 0.42) * fall(0.6, 1.3, length(u - vec2(-0.55, -0.75)));
    return c + vec3(0.8, 0.9, 1.0) * shine * 0.022;
}

/// Ce que le cadre reflète de l'image, près de son bord.
fn spill(q: vec2<f32>, b: vec2<f32>) -> vec3<f32> {
    let u = q / b;
    let edge = clamp(u, vec2(-0.96), vec2(0.96));
    let back = edge * 2.0 - u;
    return soft(clamp(back * 0.5 + 0.5, vec2(0.02), vec2(0.98)), 30.0, 48) * smoothstep(0.2, 0.8, glass.tone.y);
}

/// Le cadre du tube : un biseau qui descend vers le verre.
fn bezel(base: vec3<f32>, face: vec3<f32>, q: vec2<f32>, b: vec2<f32>, wide: f32, aa: f32) -> vec3<f32> {
    let d = rbox(q, b, 0.022);
    let out = rbox(q, b + wide, 0.022 + wide * 0.9);
    var c = base;
    // Son ombre sur le meuble.
    c *= 1.0 - 0.5 * exp(-max(out, 0.0) * 60.0);
    let deep = clamp(1.0 - d / wide, 0.0, 1.0);
    let dir = normalize(q / (b + wide) + vec2(0.0001));
    // La lumière vient d'en haut : le bas du biseau l'attrape.
    var f = face * (0.75 + 0.55 * dir.y * deep);
    f *= 1.0 - 0.65 * deep * deep;
    f += spill(q, b) * (0.10 + 0.42 * deep * deep);
    f += face * 0.9 * exp(-abs(out + 0.0028) * 700.0) * (0.5 - 0.5 * dir.y);
    return over(c, f, inside(out, aa));
}

// ------------------------------------------------------------ les meubles

fn arcade(p: vec2<f32>, q: vec2<f32>, b: vec2<f32>, aa: f32) -> vec3<f32> {
    let t = glass.tone.x;
    let half = b.x + 0.215;
    // La salle : le noir, et les autres machines qui clignotent, floues.
    var c = mix(srgb(0x150a26u), srgb(0x070411u), smoothstep(-0.5, 0.5, p.y));
    for (var k = 0; k < 18; k++) {
        let f = f32(k);
        let side = select(-1.0, 1.0, k % 2 == 0);
        let at = vec2(side * (half + 0.03 + hash(vec2(f, 3.0)) * 0.42), hash(vec2(f, 7.0)) * 1.05 - 0.52);
        let r = 0.018 + 0.04 * hash(vec2(f, 11.0));
        var tint = srgb(0xff3f8eu);
        if (k % 3 == 1) { tint = srgb(0x36c8ffu); }
        if (k % 3 == 2) { tint = srgb(0xffb12eu); }
        let blink = 0.55 + 0.45 * sin(t * (0.6 + hash(vec2(f, 5.0)) * 1.7) + f);
        let d = length(p - at) - r;
        c += tint * (0.24 * inside(d, 0.006) + 0.10 * exp(-max(d, 0.0) * 26.0)) * blink;
    }
    // Le flanc de la borne et son baguette lumineuse.
    let side = abs(p.x) - half;
    let near = exp(-max(rbox(q, b, 0.02), 0.0) * 5.0);
    var panel = mix(srgb(0x2b1463u), srgb(0x170a3bu), smoothstep(-0.45, 0.5, p.y));
    // Trois rayures filent vers le bas, comme sur toutes les bornes de 1987.
    let s = abs(p.x) + p.y * 0.42;
    var bands = array<vec3<f32>, 4>(srgb(0xff4d6du), srgb(0xff9a3cu), srgb(0xffd84du), srgb(0x2ec4d6u));
    for (var k = 0; k < 4; k++) {
        let at = 0.665 + f32(k) * 0.034;
        panel = over(panel, bands[k] * 0.62, inside(abs(s - at) - 0.0135, aa));
    }
    // Un semis d'étoiles, imprimé un peu de travers.
    let cell = floor(p / 0.052);
    let dot_at = (cell + 0.3 + 0.4 * vec2(hash(cell), hash(cell + 31.0))) * 0.052;
    let star = p - dot_at;
    let size = 0.0045 * step(0.62, hash(cell + 77.0));
    let shape = abs(star.x) + abs(star.y) + 3.0 * min(abs(star.x), abs(star.y)) - size;
    panel = over(panel, srgb(0xd8c8ffu) * 0.5, inside(shape, aa) * step(0.001, size));
    panel *= 0.42 + 0.75 * near;
    panel += glass.light.rgb * near * 0.10;
    let trim = 1.0 - abs(side - 0.007) / 0.007;
    c *= 1.0 - 0.6 * exp(-max(side, 0.0) * 30.0);
    c = over(c, panel, inside(side, aa));
    c = over(c, srgb(0xff5fa8u) * (0.5 + 0.9 * trim), inside(abs(side - 0.007) - 0.007, aa));
    c += srgb(0xff5fa8u) * 0.10 * exp(-abs(side - 0.007) * 34.0);
    c = bezel(c, srgb(0x221d2cu), q, b, 0.026, aa);

    // L'enseigne, éclairée par-derrière.
    let sign = vec2(p.x, p.y + 0.5 - 0.030);
    let lamp = rbox(sign, vec2(half - 0.012, 0.0265), 0.008);
    let rays = 0.5 + 0.5 * cos(atan2(sign.y + 0.10, sign.x) * 56.0);
    var glow = mix(srgb(0xffd23au), srgb(0xff5a4au), smoothstep(0.0, 0.62, abs(p.x)));
    glow = mix(glow, srgb(0xfff0b0u), 0.30 * smoothstep(0.35, 0.65, rays));
    glow *= 0.78 + 0.34 * exp(-sign.y * sign.y * 2600.0) + 0.012 * sin(t * 31.0);
    let board = select(0.0, 1.0, abs(p.x) < half);
    c = over(c, srgb(0x120a1cu), board * inside(p.y + 0.5 - 0.0595, aa));
    c += srgb(0xffb44au) * 0.16 * board * exp(-max(p.y + 0.5 - 0.0595, 0.0) * 42.0);
    c = over(c, glow, inside(lamp, aa) * board);

    // Le pupitre, tout en bas.
    let desk = p.y - (0.5 - 0.0455);
    var wood = srgb(0x1d1230u) * (1.15 - 6.0 * max(desk, 0.0)) + glass.light.rgb * 0.06 * exp(-max(desk, 0.0) * 50.0);
    wood += srgb(0x8f6fd0u) * 0.8 * exp(-abs(desk - 0.0012) * 900.0);
    return over(c, wood, board * inside(-desk, aa));
}

/// Le papier peint du salon, tel qu'il était en 1982.
fn wall(p: vec2<f32>) -> vec3<f32> {
    let g = p / 0.17;
    let odd = floor(g.y) % 2.0;
    let cell = fract(vec2(g.x + odd * 0.5, g.y)) - 0.5;
    let d = length(cell * vec2(1.0, 0.82));
    var c = srgb(0x8a4b21u);
    c = over(c, srgb(0xb9672bu), inside(d - 0.44, 0.03));
    c = over(c, srgb(0x5f2f1cu), inside(d - 0.33, 0.03));
    c = over(c, srgb(0xd98c3au), inside(d - 0.21, 0.03));
    c = over(c, srgb(0x7a3a1cu), inside(d - 0.09, 0.03));
    return c;
}

fn minitel(p: vec2<f32>, q: vec2<f32>, b: vec2<f32>, aa: f32) -> vec3<f32> {
    let lamp = exp(-dot(p - vec2(-0.82, -0.42), p - vec2(-0.82, -0.42)) * 2.6);
    var c = wall(p) * (0.045 + 0.62 * lamp) * vec3(1.0, 0.86, 0.68);
    // Le napperon, au bord du meuble.
    let table = p.y - 0.462;
    c = over(c, srgb(0x3b2115u) * (0.35 + 0.8 * lamp + 0.4 * exp(-abs(table) * 90.0)), inside(-table, aa * 2.0));
    let body = vec2(p.x, p.y + 0.004);
    let shell = rbox(body, vec2(b.x + 0.255, 0.482), 0.055);
    c *= 1.0 - 0.6 * exp(-max(shell, 0.0) * 26.0);
    var beige = srgb(0xcdb994u) * (0.80 - 0.30 * p.y + 0.30 * lamp);
    // L'arête du plastique, et son grain.
    beige *= 0.86 + 0.14 * smoothstep(0.0, 0.03, -shell);
    beige += srgb(0xfff2d0u) * 0.24 * exp(-abs(shell + 0.007) * 320.0) * fall(-0.4, 0.2, p.y);
    beige *= 0.985 + 0.03 * hash(floor(p * 900.0));
    // Les ouïes, en bas à droite : ça chauffe.
    let slit = vec2(p.x - b.x - 0.127, p.y - 0.392);
    let row = abs(fract(slit.y / 0.0135) - 0.5) * 0.0135 - 0.0032;
    let holes = max(row, max(abs(slit.x) - 0.088, abs(slit.y) - 0.0405));
    beige = over(beige, srgb(0x4a3a2au), inside(holes, aa));
    c = over(c, beige, inside(shell, aa));
    // La façade brune où le tube est enfoncé.
    let plate = rbox(q, b + vec2(0.043, 0.043), 0.045);
    var brown = srgb(0x3f2f27u) * (0.95 - 0.45 * p.y);
    brown += srgb(0xffe8c8u) * 0.05 * exp(-abs(plate + 0.004) * 420.0);
    c *= 1.0 - 0.35 * exp(-max(plate, 0.0) * 120.0) * inside(shell, aa);
    c = over(c, brown, inside(plate, aa));
    return bezel(c, srgb(0x2a201bu), q, b, 0.026, aa);
}

fn computer(p: vec2<f32>, q: vec2<f32>, b: vec2<f32>, aa: f32) -> vec3<f32> {
    // Une chambre, le soir, un poster quelque part.
    var c = mix(srgb(0x1d2b4cu), srgb(0x0d1226u), smoothstep(-0.5, 0.45, p.y));
    let moon = p - vec2(0.80, -0.30);
    let pane = rbox(moon, vec2(0.13, 0.17), 0.006);
    let bars = min(abs(moon.x), abs(moon.y)) - 0.004;
    var night = mix(srgb(0x3a5fa8u), srgb(0x7f9fdcu), fall(-0.2, 0.2, moon.y));
    night += srgb(0xfff4c8u) * inside(length(moon - vec2(0.05, -0.08)) - 0.022, 0.003);
    c = over(c, night * 0.55, inside(pane, 0.004) * (1.0 - inside(bars, 0.003)));
    c += srgb(0x6f8fd0u) * 0.05 * exp(-max(pane, 0.0) * 9.0);
    let desk = p.y - 0.455;
    c = over(c, srgb(0x6a4428u) * (0.35 + 0.5 * exp(-abs(desk) * 60.0)), inside(-desk, aa * 2.0));
    c += glass.light.rgb * 0.05 * exp(-max(rbox(q, b, 0.05), 0.0) * 4.0);

    let shell = rbox(p - vec2(glass.rect.x, 0.0), vec2(b.x + 0.062, 0.492), 0.030);
    c *= 1.0 - 0.6 * exp(-max(shell, 0.0) * 26.0);
    var beige = srgb(0xcfc9b4u) * (0.86 - 0.26 * p.y);
    beige *= 0.84 + 0.16 * smoothstep(0.0, 0.022, -shell);
    beige += vec3(1.0) * 0.20 * exp(-abs(shell + 0.006) * 360.0) * fall(-0.4, 0.2, p.y);
    beige *= 0.985 + 0.03 * hash(floor(p * 900.0));
    // Le voyant vert, et deux boutons que personne n'a jamais compris.
    let at = p - vec2(glass.rect.x + b.x - 0.015, 0.467);
    beige = over(beige, srgb(0x9d9782u), inside(rbox(at, vec2(0.022, 0.0085), 0.004), aa));
    beige = over(beige, srgb(0xe6e1d0u), inside(rbox(at + vec2(0.0, 0.0012), vec2(0.020, 0.0062), 0.003), aa));
    let led = length(at + vec2(0.042, 0.0)) - 0.0042;
    beige = over(beige, srgb(0x55ff66u) * 1.2, inside(led, aa));
    beige += srgb(0x30ff50u) * 0.25 * exp(-max(led, 0.0) * 160.0);
    for (var k = 0; k < 2; k++) {
        let knob = length(at + vec2(0.075 + f32(k) * 0.028, 0.0)) - 0.0075;
        beige = over(beige, srgb(0xa9a38eu), inside(knob, aa));
        beige = over(beige, srgb(0xdad4c2u), inside(knob + 0.002, aa));
    }
    c = over(c, beige, inside(shell, aa));
    let dip = rbox(q, b + 0.030, 0.034);
    c *= 1.0 - 0.28 * exp(-abs(dip) * 260.0) * inside(shell, aa);
    return bezel(c, srgb(0xa8a28eu), q, b, 0.026, aa);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = (in.uv - 0.5) * in.size / in.size.y;
    let aa = 0.75 / in.size.y;
    let b = glass.rect.zw;
    let q = p - glass.rect.xy;
    let d = rbox(q, b, 0.022);
    var c: vec3<f32>;
    if (d < -aa) {
        c = screen(q, b, aa);
    } else {
        if (glass.canvas.w < 0.5) {
            c = arcade(p, q, b, aa);
        } else if (glass.canvas.w < 1.5) {
            c = minitel(p, q, b, aa);
        } else {
            c = computer(p, q, b, aa);
        }
        c = over(c, screen(q, b, aa), inside(d, aa));
    }
    // Un peu de grain contre les paliers.
    let g = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715))));
    return vec4(max(c + (g - 0.5) / 400.0, vec3(0.0)), 1.0);
}
