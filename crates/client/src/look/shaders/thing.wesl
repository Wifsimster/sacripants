struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) own: vec3<f32>,
    @location(4) sway_glow: vec2<f32>,
    @location(5) snow: f32,
    @location(6) local: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let m = mesh_functions::get_world_from_local(v.instance_index);
    let tag = mesh_functions::get_tag(v.instance_index);
    var own = v.position;
    // La gerbe de l'anneau bouillonne : des paquets d'eau filent vers sa tête, et l'emportent en lambeaux.
    if (v.uv.y > 0.7 && v.uv.y < 0.9 && own.z > 0.05) {
        let t = globals.time;
        let along = (own.z - 0.1) / 0.9;
        let a = noise0(own.xy * 0.13 + vec2(0.0, along * 0.45 - t * 0.9)).r - 0.5;
        let b = noise0(own.yx * 0.29 + vec2(t * 0.6, along * 0.8 - t * 1.7)).g - 0.5;
        own += vec3(own.xy * (a * 1.1 + b * 0.45) * (0.25 + along), (a + b * 0.6) * 0.3 * along);
    }
    var P = (m * vec4(own, 1.0)).xyz;
    let size = length(m[0].xyz);
    let seed = fract(m[3].x * 0.137 + m[3].z * 0.291);
    let sway = v.uv.x;
    if (sway > 0.0) {
        let t = globals.time;
        let gust = noise0(P.xz * TILE * 0.09 - sky.wind.xy * t * 0.05).r;
        let k = sky.wind.z * (0.35 + sky.wind.w * smoothstep(0.35, 0.75, gust));
        let beat = sin(t * 1.7 + seed * 40.0 + P.y * 0.2) * 0.5 + 0.5;
        let push = sky.wind.xy * sway * k * (0.55 + beat * 0.6);
        let f = v.position * 23.0 + seed * 17.0;
        let flutter = vec3(sin(t * 3.1 + f.x), sin(t * 2.7 + f.y) * 0.6, cos(t * 3.3 + f.z)) * sway * (0.018 + 0.03 * k);
        P += (vec3(push.x, 0.0, push.y) * 0.8 + flutter) * size;
    }
    out.nrm = normalize(mesh_functions::mesh_normal_local_to_world(v.normal, v.instance_index));
    out.pos = P;
    out.own = v.position * size * TILE + seed * 7.3;
    out.local = v.position;
    var tint = vec3(1.0);
    let which = v.uv_b.x;
    let raw = select(tag & 0xffffu, tag >> 16u, which > 0.75);
    if (which > 0.25) {
        tint = vec3(f32(raw >> 11u) / 31.0, f32((raw >> 5u) & 63u) / 63.0, f32(raw & 31u) / 31.0);
    }
    out.col = vec4(lin(v.color.rgb) * lin(tint), v.color.a);
    out.sway_glow = v.uv;
    // La neige ne tient que sur ce qui est posé là, pas sur ceux qui passent.
    out.snow = v.uv_b.y * textureSampleLevel(glow_map, clamped, map_at(m[3].xz), 0.0).a;
    out.clip = position_world_to_clip(P);
    return out;
}

// Le relief d'une eau debout : des vagues qui se tordent l'une l'autre, et l'onde de ce qui vient de la traverser.
fn swell(p: vec2<f32>) -> f32 {
    let t = globals.time;
    var q = p;
    var calm = 0.5;
    var k = 1.15;
    for (var i = 0; i < 6; i++) {
        let turn = f32(i) * 2.4;
        let way = vec2(cos(turn), sin(turn));
        let w = dot(q, way) * k + t * (0.5 + 0.22 * f32(i));
        calm += sin(w) * 0.3 / k;
        q += vec2(way.y, -way.x) * cos(w) * 0.75 / k;
        k *= 1.55;
    }
    let age = t - sky.gate.x;
    if (age < 0.0 || age > 5.0) { return calm; }
    let d = distance(p, sky.gate.yz);
    let front = 1.0 - smoothstep(age * 2.6, age * 2.6 + 0.7, d);
    return calm + sin(d * 7.0 - age * 13.0) * exp(-age * 1.1) * front * 0.42;
}

// Le voile de l'anneau, fait d'eau et de lumière.
fn veil(p: vec2<f32>, V: vec3<f32>) -> vec3<f32> {
    let e = 0.03;
    let h = swell(p);
    let n = normalize(vec3(h - swell(p + vec2(e, 0.0)), h - swell(p + vec2(0.0, e)), e * 1.3));
    let r = length(p);
    var c = mix(vec3(0.006, 0.05, 0.26), vec3(0.02, 0.27, 0.8), smoothstep(0.2, 1.0, h));
    // Ce qui penche accroche la lumière ; ce qui penche vers nous la renvoie d'un coup.
    c += vec3(0.1, 0.5, 0.95) * pow(1.0 - n.z, 1.5) * 1.5;
    let lamp = normalize(vec3(-0.35, 0.6, 0.72));
    c += vec3(0.75, 0.95, 1.0) * pow(clamp(dot(n, lamp), 0.0, 1.0), 18.0) * 0.4;
    c += vec3(0.85, 1.0, 1.0) * pow(clamp(dot(reflect(-V, n), lamp), 0.0, 1.0), 40.0) * 0.9;
    c += vec3(0.08, 0.36, 0.85) * pow(clamp(1.0 - r * 0.45, 0.0, 1.0), 2.0) * 0.5;
    return c * 1.3 + vec3(0.2, 0.6, 1.0) * smoothstep(1.7, 2.12, r) * 1.5;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let N = normalize(in.nrm);
    var albedo = in.col.rgb;
    // Des coups de pinceau : rien ici n'est d'une seule couleur.
    var w = abs(N) + 0.001;
    w /= w.x + w.y + w.z;
    let n = noise(in.own.zy * 0.55).r * w.x + noise(in.own.xz * 0.55).r * w.y + noise(in.own.xy * 0.55).r * w.z;
    let fine = noise((in.own.xy + in.own.z) * 2.1).b;
    let leaf = clamp(in.sway_glow.x * 8.0, 0.0, 1.0);
    // Un feuillage collé à l'œil s'efface : il ne cache jamais ce qu'on fait.
    if (leaf > 0.0 && dots(in.clip.xy) > smoothstep(2.6, 7.0, distance(view.world_position.xyz, in.pos) / max(sky.grass_a.w, 1.0))) { discard; }
    // Sauf dans la chambre blanche, où personne n'a jamais rien touché.
    let clean = beyond(in.pos) == 2;
    albedo *= mix(0.78 + 0.36 * n + 0.08 * fine, 1.0, select(leaf * 0.7, 0.9, clean));
    if (in.snow > 0.0) {
        albedo = mix(albedo, vec3(0.88, 0.93, 1.0), smoothstep(0.28, 0.62, N.y + (n - 0.5) * 0.35) * in.snow);
    }
    var c = lit(albedo, N, in.pos, in.col.a, leaf, in.clip.xy);
    let glow = i32(in.sway_glow.y * 5.0 + 0.5);
    let night = sky.sun.w * power();
    if (glow == 1) {
        let V = normalize(view.world_position.xyz - in.pos);
        c += sky.top.rgb * 0.5 * (0.2 + pow(1.0 - clamp(dot(N, V), 0.0, 1.0), 2.0)) * (1.0 - night);
        c = mix(c, vec3(1.0, 0.52, 0.16) * (2.1 + 0.5 * n), smoothstep(0.25, 0.7, night));
    } else if (glow == 2) {
        c = in.col.rgb * 3.4;
    } else if (glow == 3) {
        c = mix(c, vec3(1.0, 0.56, 0.2) * 4.5, smoothstep(0.15, 0.6, night));
    } else if (glow == 4) {
        // L'œil, vu du voile : la même face des deux côtés.
        let V = normalize(view.world_position.xyz - in.pos);
        let side = normalize(cross(vec3(0.0, 1.0, 0.0), N));
        if (in.local.z < 0.05) {
            c = veil(in.local.xy, vec3(dot(V, side), V.y, abs(dot(V, N))));
        } else {
            let q = in.local.xy * 0.3 + vec2(0.0, in.local.z * 0.5 - globals.time * 1.3);
            let foam = noise0(q).r * 0.55 + noise0(q * 2.9 + 0.3).g * 0.45;
            // La tête part en écume, et le bout s'effiloche.
            if (foam < in.local.z * in.local.z * 0.44) { discard; }
            c = mix(vec3(0.02, 0.2, 0.75), vec3(0.62, 0.9, 1.0) * 2.3, smoothstep(0.34, 0.66, foam + in.local.z * 0.12));
            c += vec3(0.3, 0.7, 1.0) * pow(1.0 - abs(dot(V, N)), 2.0) * 1.3;
        }
    } else if (glow == 5) {
        // Une mèche peignée brille en travers, comme une couronne posée sur la tête.
        let V = normalize(view.world_position.xyz - in.pos);
        let T = normalize(vec3(0.0, 1.0, 0.0) - N * N.y + vec3(1e-4, 0.0, 0.0));
        let H = normalize(V + normalize(sky.sun.xyz + vec3(0.0, 0.9, 0.0)));
        let along = dot(T, H) + (n - 0.5) * 0.12;
        let band = smoothstep(0.93, 1.0, sqrt(max(0.0, 1.0 - along * along))) * smoothstep(0.1, 0.5, dot(N, H));
        c += (albedo * 1.7 + 0.09) * (sky.sun_col.rgb * 0.34 + sky.top.rgb * 0.4) * band * in.col.a;
    }
    return vec4(hazed(c, in.pos), 1.0);
}
