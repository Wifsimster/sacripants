struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
}

@vertex
fn vertex(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>) -> Out {
    var out: Out;
    out.pos = position;
    out.nrm = normal;
    out.clip = position_world_to_clip(position);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let P = in.pos;
    let p = P.xz * TILE;
    var N = normalize(in.nrm);
    let shape = textureSample(shape_map, clamped, map_at(P.xz));
    let ways = textureSample(ways_map, clamped, map_at(P.xz));
    let coast = shape.r * TILE;
    let n1 = noise(p * 0.31).r;
    let n2 = noise(p * 1.7).b;
    let n3 = noise(p * 0.9 + 0.5).g;
    let drift = noise(p * 0.09 + 0.2).g;
    let sandy = smoothstep(0.4, 0.6, shape.g + (n1 - 0.5) * 0.42 + (drift - 0.5) * 0.4 + (n2 - 0.5) * 0.16);

    var grass = meadow(P.xz);
    grass = mix(grass, grass * vec3(0.72, 0.78, 0.62), smoothstep(0.1, 0.9, shape.a) * 0.8);
    var sand = sky.sand.rgb * (0.86 + 0.2 * n1 + 0.1 * n2);
    let ripple = sin(coast * 26.0 + n1 * 9.0) * 0.5 + 0.5;
    sand *= 1.0 - 0.05 * ripple * smoothstep(0.9, 0.2, coast);
    var c = mix(grass, sand, sandy);

    let wear = smoothstep(0.35, 0.75, ways.g + (n1 - 0.5) * 0.5) * 0.75;
    let earth = sky.earth.rgb * (0.84 + 0.26 * n3 + 0.08 * n2);
    c = mix(c, mix(earth, c, 0.35), wear * (1.0 - sandy));

    // La roche affleure là où c'est raide, en strates.
    let rock_edge = smoothstep(0.38, 0.62, ways.b + (n3 - 0.5) * 0.55);
    let strata = noise(vec2(P.y * 0.16 + n1 * 0.4, p.x * 0.03 + p.y * 0.03)).r;
    var rock = mix(vec3(0.27, 0.255, 0.24), vec3(0.47, 0.44, 0.4), smoothstep(0.3, 0.7, strata)) * (0.8 + 0.34 * n3);
    rock = mix(rock, grass * 0.8, smoothstep(0.72, 0.9, N.y) * 0.6);
    c = mix(c, rock, rock_edge);

    // Les chemins : terre battue au bord effiloché, pavés au village.
    let street = ways.r;
    let paved = smoothstep(0.35, 0.65, ways.a + (n1 - 0.5) * 0.3);
    let ragged = street + (n3 - 0.5) * mix(0.34, 0.1, paved) + (n2 - 0.5) * 0.1;
    let way = smoothstep(0.44, 0.56, ragged);
    let q = P.xz * 0.25;
    let stone = textureSample(cobble_map, tiled, q);
    let e = vec2(1.0 / 256.0, 0.0);
    let hx = smoothstep(0.0, 0.3, textureSample(cobble_map, tiled, q + e.xy).r) - smoothstep(0.0, 0.3, textureSample(cobble_map, tiled, q - e.xy).r);
    let hz = smoothstep(0.0, 0.3, textureSample(cobble_map, tiled, q + e.yx).r) - smoothstep(0.0, 0.3, textureSample(cobble_map, tiled, q - e.yx).r);
    if (way > 0.0 || street > 0.3) {
        var dirt = earth * (1.02 + 0.12 * n1);
        dirt = mix(dirt, dirt * 1.22, smoothstep(0.72, 0.9, n2) * 0.6);
        let joint = smoothstep(0.05, 0.2, stone.r);
        var slab = mix(vec3(0.2, 0.165, 0.125), mix(vec3(0.36, 0.33, 0.285), vec3(0.5, 0.46, 0.4), stone.g), joint);
        slab *= 0.86 + 0.22 * n1;
        slab = mix(slab, grass * 0.7, (1.0 - joint) * smoothstep(0.75, 0.5, street) * 0.8);
        c = mix(c, mix(dirt, slab, paved), way);
        c *= 1.0 - 0.22 * smoothstep(0.36, 0.47, ragged) * smoothstep(0.6, 0.5, ragged);
        N = normalize(N - vec3(hx, 0.0, hz) * 0.5 * way * paved);
    }

    // La neige couvre tout, sauf les parois et la trace des pas sur les chemins.
    let amount = textureSample(glow_map, clamped, map_at(P.xz)).a;
    var glint = 0.0;
    if (amount > 0.01) {
        let line = amount * 1.7 - (1.0 - n1) * 0.55 - way * 0.4 - wear * 0.25;
        let snow = smoothstep(0.2, 0.55, line) * smoothstep(0.5, 0.78, N.y + (n3 - 0.5) * 0.16);
        let dune = noise(p * vec2(0.6, 1.1) + 0.7).g;
        c = mix(c, vec3(0.84, 0.9, 0.98) * (0.93 + 0.1 * dune), snow);
        glint = snow * step(0.985, noise(P.xz * 0.9).b);
        N = normalize(mix(N, normalize(N + vec3(n3 - 0.5, 0.0, dune - 0.5) * 0.22), snow));
    }

    // Le rivage : sable mouillé, puis le fond de l'eau.
    let wet = smoothstep(0.55, 0.02, coast + (n1 - 0.5) * 0.12);
    c *= mix(vec3(1.0), vec3(0.68, 0.64, 0.6), wet * smoothstep(-0.3, 0.1, coast));
    let under = max(-P.y * 0.16, select(0.0, shape.b * 0.1, shape.b > 0.0));
    if (under > 0.0) {
        let deep = clamp(under, 0.0, 1.0);
        c = mix(c, sky.sand.rgb, 0.6) * mix(vec3(0.82, 0.92, 0.86), vec3(0.3, 0.66, 0.66), smoothstep(0.02, 0.4, deep));
        let k = p * 0.42;
        let t = globals.time * 0.045;
        let caustic = min(noise(k + vec2(t, t * 0.7)).a, noise(k * 1.13 - vec2(t * 0.8, t)).a);
        c *= 1.0 + pow(1.0 - caustic, 6.0) * 1.1 * (1.0 - deep);
    }
    let ao = mix(1.0, 0.82, smoothstep(0.2, 1.0, shape.a));
    var o = lit(c, N, P, ao, 0.0, in.clip.xy);
    let V = normalize(view.world_position.xyz - P);
    let H = normalize(V + sky.sun.xyz);
    o += sky.sun_col.rgb * glint * pow(clamp(dot(N, H), 0.0, 1.0), 6.0) * 0.9;
    o += sky.sun_col.rgb * wet * 0.25 * pow(clamp(dot(N, H), 0.0, 1.0), 60.0) * 1.5;
    return vec4(hazed(o, P), 1.0);
}
