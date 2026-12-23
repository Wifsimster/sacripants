struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) col: vec3<f32>,
    @location(2) up: f32,
}

// position : le pied ; normal : travers, hauteur, numéro du brin ; uv.x : graine.
@vertex
fn vertex(@location(0) foot3: vec3<f32>, @location(1) blade: vec3<f32>, @location(2) uv: vec2<f32>) -> Out {
    var out: Out;
    let s = uv.x;
    let eye = distance(view.world_position.xyz, foot3);
    let near = 1.0 - smoothstep(uv.y * 0.72, uv.y, eye + fract(s * 91.7) * 8.0);
    let tall = sky.top.w * (0.5 + 0.8 * fract(s * 7.31)) * near;
    let a = s * 6.2831853 * 13.0 + blade.z * 2.1;
    let dir = vec2(cos(a), sin(a));
    let foot = foot3.xz + vec2(cos(a * 1.7), sin(a * 2.3)) * 0.16 * blade.z;
    let up = blade.y;
    let t = globals.time;
    let gust = noise0(foot * TILE * 0.09 - sky.wind.xy * t * 0.05).r;
    let k = sky.wind.z * (0.3 + sky.wind.w * smoothstep(0.35, 0.75, gust));
    var bend = dir * 0.35 + sky.wind.xy * k * 1.5 + vec2(sin(t * 2.3 + s * 50.0), cos(t * 1.9 + s * 70.0)) * 0.08;
    // Autour de la pierre noire, elle se couche comme si quelque chose s'était posé là. Le vent n'y peut rien.
    let away = foot - STONE.xz;
    let bow = 1.0 - smoothstep(4.0, 7.5, length(away) + fract(s * 17.3) * 1.2);
    bend = mix(bend, normalize(away + vec2(1e-4, 0.0)) * 1.75 + dir * 0.22, bow);
    var P = vec3(foot.x, foot3.y - 0.03, foot.y);
    let across = vec2(-dir.y, dir.x) * blade.x * 0.045 * near;
    P += vec3(across.x, 0.0, across.y);
    P += vec3(bend.x * up * up, up * (1.0 - 0.15 * dot(bend, bend)), bend.y * up * up) * tall;
    let shape = textureSampleLevel(shape_map, clamped, map_at(foot), 0.0);
    var base = meadow(foot);
    base = mix(base, base * vec3(0.72, 0.78, 0.62), smoothstep(0.1, 0.9, shape.a) * 0.8);
    var tip = base * 1.42 + vec3(0.012, 0.016, 0.0);
    tip = mix(tip, sky.grass_c.rgb * 1.35, step(0.8, fract(s * 31.7)) * 0.7);
    out.col = mix(base * 0.96, tip, up);
    out.pos = P;
    out.up = up;
    out.clip = position_world_to_clip(P);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let c = lit(in.col, vec3(0.0, 1.0, 0.0), in.pos, mix(0.86, 1.0, in.up), 0.25, in.clip.xy);
    return vec4(hazed(c, in.pos), 1.0);
}
