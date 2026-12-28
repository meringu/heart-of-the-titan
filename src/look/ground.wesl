struct Lamps {
    /// Position and radius.
    at: array<vec4<f32>, 12>,
    color: array<vec4<f32>, 12>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> lamps: Lamps;

/// Lines where a warped noise crosses its middle, like veins under skin.
fn veins(p: vec2<f32>) -> vec2<f32> {
    let warp = vec2<f32>(noise(p * 0.45 + 3.0), noise(p * 0.45 + 17.0)) * 2.4;
    let a = abs(noise(p * 0.30 + warp) - 0.5);
    let b = abs(noise(p * 0.85 + warp * 1.7 + 9.0) - 0.5);
    let wide = smoothstep(0.045, 0.0, a);
    let fine = smoothstep(0.030, 0.0, b) * 0.45;
    return vec2<f32>(max(wide, fine), a);
}

/// Puddles: layers of noise turned against each other, so no squares show.
fn pools(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80);
    let r = vec2<f32>(p.x * 0.28 + p.y * 0.96, p.y * 0.28 - p.x * 0.96);
    let h = noise(p * 0.40 + 4.0) * 0.55 + noise(q * 0.90 + 11.0) * 0.30 + noise(r * 2.1 + 23.0) * 0.15;
    return smoothstep(0.42, 0.66, h);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xz;
    // Large soft patches and a fine grain, so the flat triangles don't look like plastic.
    let patch_tone = noise(p * 0.55) * 0.30 + noise(p * 2.3) * 0.16 + noise(p * 11.0) * 0.12;
    // Shiny where it is wet, on the heights of the walls.
    let base = in.color.rgb * (0.60 + patch_tone);
    var color = lit(base, in.world_position, in.world_normal, in.position.xy);
    let n = normalize(in.world_normal);
    let half_way = normalize(lights.directional_lights[0].direction_to_light + normalize(view.world_position - in.world_position.xyz));
    let wet = pow(max(dot(n, half_way), 0.0), 40.0) * mood.haze.a * pools(p) * smoothstep(0.75, 0.97, n.y);
    color += mood.sun.rgb * wet * 0.34;
    for (var i = 0u; i < 12u; i++) {
        let r = lamps.at[i].w;
        let away = lamps.at[i].xyz - in.world_position.xyz;
        let d2 = dot(away, away);
        let fall = clamp(1.0 - d2 / (r * r + 0.0001), 0.0, 1.0);
        color += (base + 0.03) * lamps.color[i].rgb * fall * fall;
    }
    // Blood runs outwards through the veins with each beat.
    let v = veins(p);
    let ripple = exp(-abs(length(p - mood.focus.xz) - mood.beat.z * 16.0) * 0.45);
    let glow = v.x * mood.vein.a * (0.16 + 0.50 * mood.beat.x + 0.95 * ripple * mood.beat.x);
    // `uv.x` is how far a wall has gone into the dark.
    let dark = 1.0 - smoothstep(0.0, 1.0, in.uv.x);
    var out = mix(mood.haze.rgb, haze(film(color), in.world_position.xyz), dark);
    out += mood.vein.rgb * glow * (0.55 + 0.9 * mood.beat.y) * (1.0 - in.color.a) * dark;
    return vec4<f32>(out, 1.0);
}
