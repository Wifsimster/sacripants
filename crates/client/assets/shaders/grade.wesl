// La dernière touche : exposition, teinte des ombres et des lumières, couleurs repliées sans les délaver.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct Grade {
    tint: vec4<f32>,   // couleur des ombres, exposition
    warm: vec4<f32>,   // couleur des lumières, saturation
    lens: vec4<f32>,   // vignette, gris (étourdi), pénombre, temps
    trip: vec4<f32>,   // entre deux anneaux : étirement, l'eau qui se referme, le bout du tunnel, givre
}
@group(0) @binding(2) var<uniform> grade: Grade;

fn dice(k: vec3<f32>) -> f32 {
    let p = fract(k * 0.3183099 + 0.1) * 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
fn mist(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    let near = mix(mix(dice(i), dice(i + e.yxx), u.x), mix(dice(i + e.xyx), dice(i + e.yyx), u.x), u.y);
    let far = mix(mix(dice(i + e.xxy), dice(i + e.yxy), u.x), mix(dice(i + e.xyy), dice(i + e.yyy), u.x), u.y);
    return mix(near, far, u.z);
}

// Un boyau de lumière que l'on dévale. `q` : le point de l'écran, le milieu en zéro, la moitié de la hauteur en un.
fn tunnel(q: vec2<f32>, t: f32) -> vec3<f32> {
    // Il serpente : son fond n'est jamais tout à fait devant nous.
    let bend = vec2(sin(t * 2.3), cos(t * 1.7)) * 0.3;
    let p = q - bend * (1.0 - smoothstep(0.0, 1.1, length(q)));
    let r = length(p) + 0.02;
    let deep = 0.5 / r;
    let turn = deep * 0.16 + t * 0.7;
    let c = cos(turn);
    let s = sin(turn);
    let dir = vec2(p.x * c - p.y * s, p.x * s + p.y * c) / r;
    let wall = mist(vec3(dir * 1.7, deep * 1.3 + t * 5.0));
    let flow = mist(vec3(dir * 4.2 + wall, deep * 0.55 + t * 6.5));
    let thread = pow(mist(vec3(dir * 11.0, deep * 0.22 + t * 3.0)), 6.0);
    let hoop = pow(0.5 + 0.5 * sin(deep * 3.4 + t * 15.0 + wall * 2.0), 14.0);
    var k = mix(vec3(0.02, 0.05, 0.24), vec3(0.04, 0.36, 0.78), smoothstep(0.25, 0.8, wall));
    k = mix(k, vec3(0.42, 0.16, 0.62), smoothstep(0.55, 0.95, flow) * 0.75);
    k += vec3(0.4, 0.9, 1.0) * thread * 1.5 + vec3(1.0, 0.72, 0.4) * hoop * 0.32 * smoothstep(0.1, 0.5, r);
    k *= smoothstep(0.02, 0.4, r) * 0.85 + 0.35;
    return k + vec3(0.72, 0.95, 1.0) * exp(-r * 6.5) * 1.1;
}

fn fold(k: vec3<f32>) -> vec3<f32> {
    var c = k;
    let x = min(c.r, min(c.g, c.b));
    let off = select(0.04, x - 6.25 * x * x, x < 0.08);
    c -= off;
    let peak = max(c.r, max(c.g, c.b));
    let start = 0.76;
    if (peak < start) { return c; }
    let d = 1.0 - start;
    let now = 1.0 - d * d / (peak + d - start);
    c *= now / peak;
    let g = 1.0 - 1.0 / (0.15 * (peak - now) + 1.0);
    return mix(c, vec3(now), g);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(screen));
    // Le milieu en zéro, la moitié de la hauteur en un, et des bords d'eau : jamais tout à fait ronds.
    let p = (in.uv - 0.5) * vec2(2.0 * size.x / size.y, 2.0);
    let t = grade.lens.w % 1000.0;
    let stretch = grade.trip.x;
    var c = textureSample(screen, smp, in.uv).rgb;
    // Une fois l'eau refermée, il n'y a plus rien à étirer.
    if (stretch > 0.001 && (grade.trip.y < 1.0 || grade.trip.z > 0.0)) {
        // Tout file vers le fond, les couleurs chacune à son allure.
        c = vec3(0.0);
        let first = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715))));
        for (var k = 0; k < 10; k++) {
            let pull = 1.0 - stretch * (f32(k) + first) * 0.062;
            let red = textureSampleLevel(screen, smp, 0.5 + (in.uv - 0.5) * pull * (1.0 - stretch * 0.05), 0.0).r;
            let mid = textureSampleLevel(screen, smp, 0.5 + (in.uv - 0.5) * pull, 0.0).g;
            let blue = textureSampleLevel(screen, smp, 0.5 + (in.uv - 0.5) * pull * (1.0 + stretch * 0.05), 0.0).b;
            c += vec3(red, mid, blue) * 0.1;
        }
    }
    c *= grade.tint.a * (1.0 - grade.lens.z);
    let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c *= mix(grade.tint.rgb, grade.warm.rgb, smoothstep(0.0, 0.7, l));
    c = max(vec3(0.0), mix(vec3(l), c, grade.warm.a * (1.0 - grade.lens.y)));
    c = fold(c);
    let q = (in.uv - 0.5) * vec2(1.05, 1.0);
    c *= 1.0 - grade.lens.x * smoothstep(0.28, 0.85, dot(q, q) * 1.7);
    // Une fenêtre où l'on a trop soufflé : le givre recule vers les coins.
    if (grade.trip.w > 0.001) {
        let r = length(p) + 0.01;
        let bend = vec2(mist(vec3(p * 1.7, 3.0)), mist(vec3(p.yx * 1.7, 8.0))) - 0.5;
        // Des aiguilles, toutes tournées vers le milieu, qui se tordent un peu.
        let dir = p / r + bend * 0.5;
        let needle = mist(vec3(dir * 21.0, r * 1.6)) * 0.6 + mist(vec3(dir * 47.0, r * 3.1)) * 0.4;
        let ice = smoothstep(0.0, 0.5, length(p * vec2(0.62, 1.0)) - 1.78 + grade.trip.w * 0.72 + bend.x * 0.35 + (needle - 0.5) * 0.7);
        c = mix(c, vec3(0.78, 0.91, 1.0) * (0.62 + 0.55 * needle), ice * 0.82);
    }
    // L'eau se referme sur nous depuis le milieu, puis le bout du tunnel s'ouvre de la même façon.
    if (grade.trip.y > 0.0 && grade.trip.z < 1.0) {
        let r = length(p) + (mist(vec3(p * 2.3, t * 2.6)) - 0.5) * 0.3;
        let shut = grade.trip.y * 2.6;
        let open = grade.trip.z * 2.6 - 0.2;
        let inside = (1.0 - smoothstep(shut - 0.05, shut, r)) * smoothstep(open, open + 0.05, r);
        let rim = exp(-abs(r - shut) * 9.0) * (1.0 - grade.trip.y) + exp(-abs(r - open) * 9.0) * step(0.001, grade.trip.z);
        c = mix(c, min(tunnel(p, t), vec3(1.0)), inside) + vec3(0.5, 0.88, 1.0) * rim * 0.9;
    }
    let g = fract(52.9829189 * fract(dot(in.position.xy + fract(grade.lens.w) * 61.0, vec2(0.06711056, 0.00583715))));
    return vec4(max(c + (g - 0.5) / 400.0, vec3(0.0)), 1.0);
}
