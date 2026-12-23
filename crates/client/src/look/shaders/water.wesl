struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) @interpolate(flat) lake: f32,
}

@vertex
fn vertex(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>) -> Out {
    var out: Out;
    out.pos = position;
    out.lake = uv.x;
    out.clip = position_world_to_clip(position);
    return out;
}

/// Combien l'ombre de la bête couvre ce point : un fuseau qui ondule, deux longues nageoires.
fn beast_at(p: vec2<f32>) -> f32 {
    let force = sky.beast.w;
    let to = p - sky.beast.xy;
    if (force < 0.0) {
        let r = 1.0 - 4.4 * force;
        return -force * smoothstep(r, r * 0.45, length(to));
    }
    let ahead = vec2(sin(sky.beast.z), cos(sky.beast.z));
    let f = dot(to, ahead);
    let along = clamp((f + 8.5) / 16.0, 0.0, 1.0);
    let l = abs(dot(to, vec2(ahead.y, -ahead.x)) + sin(globals.time * 4.6 + f * 0.36) * 0.9 * (1.0 - along) * (1.0 - along));
    let nose = smoothstep(0.58, 1.0, along);
    let trunk = 2.0 * sqrt(smoothstep(0.0, 0.62, along)) * sqrt(1.0 - nose * nose) - l;
    let fins = min(min(3.6 - 0.95 * l - f, f - 1.2 + 0.75 * l), 5.8 - l);
    let ends = step(-8.5, f) * step(f, 7.5);
    return force * max(smoothstep(-0.5, 0.45, trunk) * ends, smoothstep(-0.4, 0.4, fins));
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let P = in.pos;
    let p = P.xz * TILE;
    let uv = map_at(P.xz);
    let edge = max(abs(uv - 0.5) - 0.5, vec2(0.0)) * 2.0 * HALF;
    let shape = textureSampleLevel(shape_map, clamped, uv, 0.0);
    let coast = (select(shape.r, -shape.b, in.lake > 0.5) - length(edge)) * TILE;
    let t = globals.time;
    let n1 = noise(p * 0.11 + vec2(t * 0.008, t * 0.005)).r;
    let n2 = noise(p * 0.27 - vec2(t * 0.013, -t * 0.009)).g;
    let swash = sin(t * 0.55 + n1 * 5.0) * 0.09 * (1.0 - in.lake * 0.8);
    let d = -coast + swash - 0.06;

    let e = vec2(0.012, 0.0);
    let qa = p * 0.19 + vec2(t * 0.017, t * 0.011);
    let qb = p * 0.43 + vec2(-t * 0.021, t * 0.016);
    let h0 = noise(qa).r + noise(qb).g * 0.6;
    let hx = noise(qa + e.xy).r + noise(qb + e.xy).g * 0.6;
    let hz = noise(qa + e.yx).r + noise(qb + e.yx).g * 0.6;
    let far_eye = distance(view.world_position.xyz, P);
    // Au loin, les vagues se fondent en grands plis au lieu de grésiller.
    let away = smoothstep(25.0, 260.0, far_eye);
    let calm = (1.0 - 0.6 * in.lake) * mix(1.0, 0.16, away);
    let q3 = p * 1.7 + vec2(t * 0.045, -t * 0.03);
    let chop = (vec2(noise(q3).r, noise(q3 + 0.5).r) - 0.5) * 0.12 * (1.0 - smoothstep(8.0, 60.0, far_eye)) * (1.0 - 0.5 * in.lake);
    let N = normalize(vec3((h0 - hx) * 2.4 * calm + chop.x, 1.0, (h0 - hz) * 2.4 * calm + chop.y));
    let lace = noise(p * 0.34 + vec2(t * 0.014, 0.0)).a;
    let sparkle = noise(p * 1.9 + vec2(t * 0.05, -t * 0.03)).b;
    if (d < 0.0) { discard; }

    let deep = 1.0 - exp(-d * 0.62);
    let far = smoothstep(2.5, 11.0, d + (n1 - 0.5) * 3.0);
    var body = mix(sky.shallow.rgb, sky.deep.rgb, smoothstep(0.0, 0.95, deep));
    body = mix(body, sky.deep.rgb * 0.72, far);
    body *= 0.93 + 0.18 * smoothstep(0.45, 0.7, n1) * (1.0 - deep * 0.4);
    // De larges courants, plus clairs ou plus sombres.
    let stream = noise(p * vec2(0.021, 0.034) + vec2(t * 0.0011, 0.0)).g;
    body *= 0.84 + 0.36 * smoothstep(0.3, 0.7, stream) * (0.4 + 0.6 * far);
    if (sky.beast.w != 0.0) {
        body *= 1.0 - 0.8 * beast_at(P.xz + N.xz * 1.8) * (1.0 - in.lake);
    }

    let V = normalize(view.world_position.xyz - P);
    let sh = shadow_at(P, vec3(0.0, 1.0, 0.0), in.clip.xy) * cloud_at(P.xz);
    let light = sky.sun_col.rgb * sh * 0.62 + sky.top.rgb * 0.85;
    var c = body * light;
    let fres = pow(1.0 - clamp(dot(N, V), 0.0, 1.0), 4.0);
    let mirror = sky_at(reflect(-V, N).y);
    c = mix(c, mirror * 0.95, clamp(fres * 0.8 + 0.04, 0.0, mix(0.72, 0.5, away)));
    let H = normalize(V + sky.sun.xyz);
    let spec = smoothstep(0.35, 0.75, pow(clamp(dot(N, H), 0.0, 1.0), 260.0)) * 0.8;
    let spark = step(0.8, sparkle) * pow(clamp(dot(N, H), 0.0, 1.0), 22.0);
    c += sky.sun_col.rgb * sh * (spec + spark * 0.5) * calm;
    c += lamps_at(P, N, P.y) * (0.35 + 0.5 * n2) * mix(vec3(1.0), body * 2.0, 0.5);

    // L'écume : un trait qui respire au bord, et deux rouleaux qui arrivent et s'effacent.
    let brim = smoothstep(0.13 + 0.06 * n2, 0.05, d);
    var wave = 0.0;
    for (var k = 0; k < 2; k++) {
        let f = fract(t * 0.085 + f32(k) * 0.5 + n1 * 0.25);
        let at = mix(1.55, 0.1, f);
        let band = smoothstep(0.1, 0.0, abs(d - at)) * smoothstep(0.0, 0.25, f) * (1.0 - f * 0.35);
        wave = max(wave, band * smoothstep(0.7, 0.34, lace));
    }
    // Des moutons, au large : un trait d'écume naît sur une crête, s'étire et s'éteint.
    let life = noise(p * 0.06 + vec2(t * 0.006, 3.0)).r;
    let ridge = noise(p * vec2(0.16, 0.5) + vec2(t * 0.02, t * 0.008)).g;
    let sheep = smoothstep(0.735, 0.76, ridge + (life - 0.5) * 0.3) * smoothstep(1.6, 3.0, d) * (1.0 - in.lake) * (1.0 - smoothstep(60.0, 260.0, far_eye)) * smoothstep(0.62, 0.4, lace);
    let foam = clamp(brim + wave * 0.85 * (1.0 - in.lake) + sheep * 0.8, 0.0, 1.0);
    c = mix(c, vec3(0.95, 0.98, 1.0) * (sky.sun_col.rgb * sh * 0.55 + sky.top.rgb * 0.9), foam);
    var a = clamp(mix(0.3, 1.0, smoothstep(0.0, 0.62, deep)) + foam + fres * 0.4, 0.0, 1.0);
    a *= smoothstep(0.0, 0.035, d);
    return vec4(hazed(c, P), a);
}
