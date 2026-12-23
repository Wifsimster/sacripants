// Fumée, étincelles, pétales, gouttes : des carrés tournés vers l'œil.
// position : le centre ; normal : coin (x, y), étirement ; uv : taille, angle ; uv_b : genre, graine.
struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) pos: vec3<f32>,
    @location(3) @interpolate(flat) kind: vec2<f32>,
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let c = cos(v.uv.y);
    let s = sin(v.uv.y);
    var q = vec2(v.normal.x, v.normal.y * v.normal.z);
    q = vec2(q.x * c - q.y * s, q.x * s + q.y * c) * v.uv.x;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let kind = v.uv_b.x;
    var P = v.position + right * q.x + up * q.y;
    if (kind > 4.5 && kind < 5.5) { P = v.position + right * q.x + vec3(0.0, 1.0, 0.0) * q.y; }
    if (kind > 6.5 && kind < 8.5) { P = v.position + vec3(q.x, 0.0, q.y); }
    // Une bouffée avancée vers l'œil ne se fait pas couper net par le sol.
    if (kind < 0.5) { P += normalize(view.world_position.xyz - P) * v.uv.x * 0.8; }
    out.uv = v.normal.xy;
    out.col = vec4(lin(v.color.rgb), v.color.a);
    out.pos = P;
    out.kind = v.uv_b;
    out.clip = position_world_to_clip(P);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let kind = i32(in.kind.x + 0.5);
    let life = in.kind.y;
    let u = in.uv;
    let r = length(u);
    let t = globals.time;
    var c = in.col.rgb;
    let light = sky.sun_col.rgb * 0.55 + sky.top.rgb * 0.9;
    var a = 0.0;
    var add = 0.0;
    if (kind == 0) {
        let n = noise0(u * 0.23 + life * 3.1 + t * 0.02).r;
        a = smoothstep(1.0, 0.1, r + (n - 0.5) * 0.9);
        c *= light * (0.75 + 0.35 * (u.y * 0.5 + 0.5));
    } else if (kind == 1) {
        a = smoothstep(1.0, 0.35, r);
        c *= light;
    } else if (kind == 2) {
        let q = vec2(u.x, u.y * 1.9);
        a = smoothstep(1.0, 0.8, length(q) + 0.25 * u.x * u.x * step(0.0, u.x));
        c *= light * (0.85 + 0.3 * u.x);
    } else if (kind == 3) {
        a = pow(clamp(1.0 - r, 0.0, 1.0), 2.0);
        c *= 5.0;
        add = 1.0;
    } else if (kind == 4) {
        // Une étoile de dessin animé.
        let k = atan2(u.y, u.x);
        let edge = 0.62 + 0.38 * cos(k * 5.0);
        a = smoothstep(edge, edge - 0.12, r * 1.05);
        c *= 1.7;
    } else if (kind == 5) {
        let y = u.y * 0.5 + 0.5;
        let n = noise0(vec2(u.x * 0.16 + life, y * 0.2 - t * 0.55)).r;
        let m = noise0(vec2(u.x * 0.36 - life, y * 0.34 - t * 0.95)).g;
        let x = u.x + (n - 0.5) * 1.3 * y;
        let w = mix(0.78, 0.02, pow(y, 0.85)) * smoothstep(-0.02, 0.16, y);
        let body = smoothstep(w, w * 0.25, abs(x)) * smoothstep(1.05, 0.55, y + (m - 0.5) * 0.8);
        let heat = clamp(body * 1.5 - y * 0.75, 0.0, 1.0);
        c = mix(vec3(1.0, 0.16, 0.02), vec3(1.0, 0.52, 0.08), smoothstep(0.1, 0.5, heat));
        c = mix(c, vec3(1.0, 0.9, 0.5), smoothstep(0.55, 1.0, heat)) * (2.2 + 3.0 * heat);
        a = clamp(body * 1.25, 0.0, 1.0);
        add = 0.55;
    } else if (kind == 6) {
        a = pow(clamp(1.0 - r, 0.0, 1.0), 2.4);
        add = 1.0;
    } else if (kind == 7) {
        a = smoothstep(0.13, 0.05, abs(r - 0.8)) + smoothstep(0.8, 0.1, r) * 0.22;
        c *= 1.6;
        add = 0.4;
    } else if (kind == 8) {
        a = smoothstep(0.16, 0.0, abs(r - 0.82)) * 0.8;
        c *= light;
    } else if (kind == 10) {
        // Une bulle de savon : un bord irisé, un reflet, et presque rien dedans.
        let rim = smoothstep(0.2, 0.0, abs(r - 0.79));
        let glint = smoothstep(0.24, 0.1, length(u - vec2(-0.32, 0.36))) + 0.5 * smoothstep(0.13, 0.05, length(u - vec2(0.36, -0.34)));
        c = mix(c, 0.62 + 0.38 * cos(vec3(0.0, 2.1, 4.2) + life * 6.28 + u.y * 2.6 + t), 0.45) * light * 1.3 + glint;
        a = clamp(rim * 0.75 + glint + smoothstep(0.9, 0.1, r) * 0.12, 0.0, 1.0);
    } else {
        // Une croche : la tête, la hampe, le crochet.
        let head = length((u - vec2(-0.2, -0.56)) * vec2(1.0, 1.32) + vec2(0.0, -0.22) * (u.x + 0.2)) - 0.33;
        let stem = max(abs(u.x - 0.07) - 0.065, abs(u.y - 0.14) - 0.7);
        let x = clamp((u.x - 0.07) / 0.55, 0.0, 1.0);
        let hook = max(abs(u.y - (0.7 - 0.75 * x * x - 0.12 * x)) - 0.17 * (1.0 - 0.75 * x), max(0.07 - u.x, u.x - 0.6));
        a = smoothstep(0.05, -0.03, min(head, min(stem, hook)));
        c *= 1.5;
    }
    a *= in.col.a;
    if (a < 0.004) { discard; }
    return vec4(c * a, a * (1.0 - add));
}
