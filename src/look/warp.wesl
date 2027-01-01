import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Warp {
    /// Waves that bend the picture: their middle, how far they have come, and how strong they are.
    waves: array<vec4<f32>, 4>,
    /// Width divided by height, how strongly colours part, and the time.
    more: vec4<f32>,
}
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> warp: Warp;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var bend = vec2<f32>(0.0);
    let wide = vec2<f32>(warp.more.x, 1.0);
    for (var i = 0u; i < 4u; i++) {
        let w = warp.waves[i];
        let away = (in.uv - w.xy) * wide;
        let d = length(away);
        let ring = (d - w.z) / 0.055;
        bend += away / (d + 0.001) / wide * w.w * exp(-ring * ring) * ring;
    }
    let apart = (in.uv - 0.5) * warp.more.y + bend * 0.35;
    let uv = in.uv - bend;
    let red = textureSampleLevel(screen, screen_sampler, uv - apart, 0.0).r;
    let middle = textureSampleLevel(screen, screen_sampler, uv, 0.0);
    let blue = textureSampleLevel(screen, screen_sampler, uv + apart, 0.0).b;
    return vec4<f32>(red, middle.g, blue, middle.a);
}
