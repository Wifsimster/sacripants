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

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = normalize(in.dir);
    let up = max(d.y, 0.0);
    var c = mix(sky.haze.rgb, sky.zenith.rgb, smoothstep(0.0, 0.55, pow(up, 0.75)));
    let s = dot(d, sky.sun.xyz);
    let day = 1.0 - smoothstep(0.4, 0.8, sky.sun.w);
    // Le soleil, un disque franc et son halo.
    let glow = sky.sun_col.rgb * (pow(max(s, 0.0), 900.0) * 1.2 + pow(max(s, 0.0), 40.0) * 0.16 + pow(max(s, 0.0), 5.0) * 0.07);
    c += glow * day;
    c = mix(c, vec3(1.0, 0.93, 0.7) * 3.2, smoothstep(0.99885, 0.99915, s) * day);

    // Des nuages peints, en deux couches qui glissent.
    let q = d.xz / (up + 0.16);
    let t = globals.time * 0.0016;
    let a = noise0(q * 0.055 + vec2(t, t * 0.4)).r * 0.62 + noise0(q * 0.16 + vec2(t * 1.6, 0.2)).g * 0.38;
    let b = noise0((q + sky.sun.xz * 0.35) * 0.055 + vec2(t, t * 0.4)).r * 0.62 + noise0((q + sky.sun.xz * 0.35) * 0.16 + vec2(t * 1.6, 0.2)).g * 0.38;
    let cover = smoothstep(0.47, 0.58, a) * smoothstep(0.01, 0.13, up);
    let lightness = clamp(0.62 + (a - b) * 3.2, 0.25, 1.1);
    let puff = sky.top.rgb * 1.1 + sky.sun_col.rgb * 0.38 * lightness;
    c = mix(c, puff, cover * 0.86);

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
