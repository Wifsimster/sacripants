struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) dir: vec3<f32>,
}

@vertex
fn vertex(@location(0) position: vec3<f32>) -> Out {
    var out: Out;
    out.dir = position;
    out.clip = position_world_to_clip(view.world_position.xyz + position * 1500.0);
    return out;
}

// Des bulles rondes, de plus en plus fines : ce qui fait mousser un nuage de dessin animé.
// Les facteurs sont des septièmes : un tour d'horizon vaut sept carreaux, et chaque couche doit s'y raccorder.
fn froth(p: vec2<f32>) -> f32 {
    let a = 1.0 - noise0(p).a;
    let b = 1.0 - noise0(p * (15.0 / 7.0) + 0.31).a;
    let c = 1.0 - noise0(p * (32.0 / 7.0) + 0.73).a;
    return a * 0.56 + b * 0.29 + c * 0.15;
}

struct Cloud {
    cover: f32,
    // De 0, le dessous à l'ombre, à 1, la crête au soleil.
    light: f32,
}

// Les grands nuages de beau temps, assis sur l'horizon comme des montagnes.
fn bank(turn: f32, up: f32, at: vec2<f32>, seed: f32) -> Cloud {
    var out: Cloud;
    let drift = globals.time * 0.00035;
    let u = turn + drift + seed;
    let foot = 0.022 + seed * 0.06;
    // De grosses masses rondes : le bruit, lu flou.
    let mass = textureSampleLevel(noise_map, tiled, vec2(u * 3.0, seed + 0.11), 3.0).r * 0.62 + textureSampleLevel(noise_map, tiled, vec2(u * 6.0, seed + 0.57), 3.0).g * 0.38;
    let tall = smoothstep(0.33 + seed * 0.1, 0.7, mass) * (0.32 - seed * 0.36);
    let p = vec2(u * 7.0, up * 1.15);
    let f = froth(p);
    // Une crête bosselée, une base plate.
    let rise = clamp((up - foot) / max(tall, 0.02), 0.0, 1.0);
    let edge = foot + tall + (f - 0.72) * min(tall, 0.09) * 1.5 - up;
    out.cover = smoothstep(0.0, 0.006, edge) * smoothstep(foot - 0.01, foot + 0.004 + 0.02 * f, up) * smoothstep(0.004, 0.02, tall);
    let toward = froth(p + at * 0.03);
    out.light = clamp(0.3 + rise * 0.45 + (f - toward) * 2.6 + (f - 0.62) * 0.8, 0.0, 1.0);
    return out;
}

// Et ceux qui passent au-dessus des têtes.
fn flock(q: vec2<f32>, at: vec2<f32>) -> Cloud {
    var out: Cloud;
    let t = globals.time * 0.0016;
    let p = q * 0.05 + vec2(t, t * 0.4);
    let mass = textureSampleLevel(noise_map, tiled, p, 2.0).r * 0.7 + textureSampleLevel(noise_map, tiled, p * 2.3 + 0.2, 2.0).g * 0.3;
    let f = froth(q * 0.17 + vec2(t * 3.4, t * 1.36));
    let body = mass - 0.52 + (f - 0.6) * 0.34;
    out.cover = smoothstep(0.0, 0.03, body);
    let toward = froth(q * 0.17 + vec2(t * 3.4, t * 1.36) + at * 0.035);
    out.light = clamp(0.62 + (f - toward) * 2.4 - smoothstep(0.02, 0.2, body) * 0.22, 0.0, 1.0);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = normalize(in.dir);
    let up = max(d.y, 0.0);
    let s = dot(d, sky.sun.xyz);
    let day = 1.0 - smoothstep(0.4, 0.8, sky.sun.w);
    // Un bleu qui se creuse vite, puis une bande claire posée sur la mer.
    var c = sky_at(up);
    let flat_sun = normalize(sky.sun.xz + vec2(1e-4, 0.0));
    let side = dot(normalize(d.xz + vec2(1e-5, 0.0)), flat_sun);
    c += sky.sun_col.rgb * (0.05 + 0.1 * pow(clamp(side * 0.5 + 0.5, 0.0, 1.0), 3.0)) * exp(-up * 13.0) * day;
    // Le soleil, un disque franc et son halo.
    let glow = sky.sun_col.rgb * (pow(max(s, 0.0), 900.0) * 1.2 + pow(max(s, 0.0), 40.0) * 0.16 + pow(max(s, 0.0), 5.0) * 0.07);
    c += glow * day;
    c = mix(c, vec3(1.0, 0.93, 0.7) * 3.2, smoothstep(0.99885, 0.99915, s) * day);

    // Les nuages : la crête prend le soleil, le ventre garde le bleu du ciel.
    let lit_top = sky.sun_col.rgb * 0.5 + sky.top.rgb * 0.62;
    let lit_low = mix(sky.haze.rgb, sky.zenith.rgb, 0.38) * 0.82 + sky.sun_col.rgb * 0.05;
    let shine = sky.sun_col.rgb * pow(max(s, 0.0), 12.0) * 0.35 * day;
    let turn = atan2(d.x, d.z) / 6.2831853;
    let across = vec2(d.z * flat_sun.x - d.x * flat_sun.y, sky.sun.y + 0.2);
    var cover = 0.0;
    if (up < 0.5) {
        for (var k = 1; k >= 0; k--) {
            let b = bank(turn, up, across, f32(k) * 0.37);
            let far = 0.3 + 0.3 * f32(k);
            var puff = mix(lit_low, lit_top, smoothstep(0.1, 0.9, b.light)) + shine;
            puff = mix(puff, sky.haze.rgb, far * exp(-up * 7.0));
            c = mix(c, puff, b.cover * 0.97);
            cover = max(cover, b.cover);
        }
    }
    if (up > 0.02) {
        let b = flock(d.xz / (up + 0.16), sky.sun.xz);
        let there = b.cover * smoothstep(0.1, 0.34, up);
        c = mix(c, mix(lit_low, lit_top, smoothstep(0.05, 0.85, b.light)) + shine, there * 0.95);
        cover = max(cover, there);
    }

    // Les étoiles, et la lune qui a un visage.
    if (sky.zenith.w > 0.0) {
        let g = d * 130.0;
        let cell = floor(g);
        let r = fract(sin(dot(cell, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
        let pin = 1.0 - smoothstep(0.1, 0.42, length(fract(g) - 0.5));
        let blink = 0.6 + 0.4 * sin(globals.time * (1.0 + r * 3.0) + r * 90.0);
        c += vec3(0.8, 0.88, 1.0) * step(0.984, r) * pin * blink * sky.zenith.w * smoothstep(0.02, 0.25, up) * (1.0 - cover) * 1.6;
        let m = normalize(sky.moon.xyz);
        let side = normalize(cross(vec3(0.0, 1.0, 0.0), m));
        let high = cross(m, side);
        let f = vec2(dot(d, side), dot(d, high)) / 0.062;
        let l = length(f);
        if (dot(d, m) > 0.0 && l < 4.0) {
            c += vec3(0.62, 0.72, 1.0) * 0.12 * exp(-max(l - 1.0, 0.0) * 2.2) * sky.zenith.w;
            let disc = 1.0 - smoothstep(0.96, 1.0, l);
            var face = vec3(1.0, 0.95, 0.78) * (1.15 - 0.22 * l);
            let craters = smoothstep(0.24, 0.2, length(f - vec2(0.5, 0.52))) + smoothstep(0.15, 0.11, length(f - vec2(-0.62, 0.42))) + smoothstep(0.13, 0.09, length(f - vec2(0.1, -0.78)));
            face *= 1.0 - 0.1 * clamp(craters, 0.0, 1.0);
            let shut = sky.moon.w;
            let left = length((f - vec2(-0.3, 0.14)) * vec2(1.0, 0.72));
            let right = length((f - vec2(0.3, 0.14 - 0.02 * shut)) * vec2(mix(1.0, 0.65, shut), mix(0.72, 5.0, shut)));
            let smile = smoothstep(0.06, 0.03, abs(length(f - vec2(0.0, -0.08)) - 0.4)) * smoothstep(-0.18, -0.26, f.y);
            let ink = clamp(smoothstep(0.12, 0.09, left) + smoothstep(0.12, 0.09, right) + smile, 0.0, 1.0);
            face = mix(face, vec3(0.32, 0.24, 0.28), ink);
            let cheeks = smoothstep(0.2, 0.05, length(f - vec2(-0.52, -0.14))) + smoothstep(0.2, 0.05, length(f - vec2(0.52, -0.14)));
            face = mix(face, vec3(1.0, 0.6, 0.5), cheeks * 0.45);
            c = mix(c, face * 1.25, disc * sky.zenith.w);
        }
    }
    return vec4(c, 1.0);
}
