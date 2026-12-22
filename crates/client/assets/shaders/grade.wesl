// La dernière touche : exposition, teinte des ombres et des lumières, couleurs repliées sans les délaver.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct Grade {
    tint: vec4<f32>,   // couleur des ombres, exposition
    warm: vec4<f32>,   // couleur des lumières, saturation
    lens: vec4<f32>,   // vignette, gris (étourdi), voile, temps
}
@group(0) @binding(2) var<uniform> grade: Grade;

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
    var c = textureSample(screen, smp, in.uv).rgb;
    c *= grade.tint.a;
    let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c *= mix(grade.tint.rgb, grade.warm.rgb, smoothstep(0.0, 0.7, l));
    c = max(vec3(0.0), mix(vec3(l), c, grade.warm.a * (1.0 - grade.lens.y)));
    c = fold(c);
    let q = (in.uv - 0.5) * vec2(1.05, 1.0);
    c *= 1.0 - grade.lens.x * smoothstep(0.28, 0.85, dot(q, q) * 1.7);
    let g = fract(52.9829189 * fract(dot(in.position.xy + fract(grade.lens.w) * 61.0, vec2(0.06711056, 0.00583715))));
    return vec4(max(c + (g - 0.5) / 400.0, vec3(0.0)), 1.0);
}
