@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let world = in.world_position.xyz;
    let p = world.xz;
    let frag = in.position.xy;
    let flat_normal = normalize(in.world_normal);
    let to_eye = normalize(view.world_position - world);
    // What lies deeper moves less when the camera does, so the veins look sunk into the flesh.
    let deep = to_eye.xz / max(to_eye.y, 0.35);
    let here = textureSample(map, grain_sampler, p * 0.083);
    let wide = smoothstep(0.74, 0.97, textureSample(map, grain_sampler, (p - deep * 0.34) * 0.083).r);
    let thin = smoothstep(0.86, 0.98, textureSample(map, grain_sampler, (p - deep * 0.10) * 0.083 + 0.31).g);
    let level = smoothstep(0.80, 0.96, flat_normal.y);
    let pool = smoothstep(0.50, 0.62, here.b) * level * min(mood.haze.a, 1.0);

    var s: Surface;
    s.base = in.color.rgb * (0.72 + 0.50 * here.a);
    s.normal = flat_normal;
    s.open = 1.0;
    s.thin = 0.0;
    s.shine = 0.0;
    if (fine() > 0.5) {
        let uv = unfold(world, flat_normal) * 0.27;
        let along = normalize(unfold_along(flat_normal) - flat_normal * dot(unfold_along(flat_normal), flat_normal));
        let t = textureSample(grain, grain_sampler, uv, i32(mood.low.a + 0.5));
        let lean = (t.xy * 2.0 - 1.0) * (1.0 - 0.85 * pool);
        // The floor stays calmer than the walls, so creatures and warnings stand out on it.
        s.normal = normalize(flat_normal + (along * lean.x + cross(flat_normal, along) * lean.y) * mix(0.65, 0.26, level));
        let low = mix(0.62, 0.80, level);
        s.base *= mix(low + (1.24 - low) * t.z, 0.80, pool) * mix(1.0, 0.72, pool);
        s.open = mix(0.65 + 0.4 * t.z, 1.0, pool);
        s.shine = mix(t.w * (0.35 + 0.35 * min(mood.haze.a, 1.0)), 0.97, pool);
    }
    // The lamps, with their reflections where it is wet.
    var lamps = vec3<f32>(0.0);
    var sparkle = vec3<f32>(0.0);
    let back = reflect(-to_eye, s.normal);
    for (var i = 0u; i < 12u; i++) {
        let r = mood.lamp_at[i].w;
        let away = mood.lamp_at[i].xyz - world;
        let d2 = dot(away, away);
        let fall = clamp(1.0 - d2 / (r * r + 0.0001), 0.0, 1.0);
        let way = away / sqrt(d2 + 0.01);
        lamps += mood.lamp_color[i].rgb * fall * fall * (0.55 + 0.45 * max(dot(s.normal, way), 0.0));
        if (fine() > 1.5) {
            sparkle += mood.lamp_color[i].rgb * fall * pow(max(dot(back, way), 0.0), 30.0) * s.shine * s.shine;
        }
    }
    s.lamps = lamps * (1.0 + 0.03 / (dot(s.base, vec3<f32>(0.33)) + 0.05));
    let light = lit(s, world, flat_normal, frag) + sparkle * 0.55;

    // Blood runs outwards through the veins with each beat.
    let ripple = exp(-abs(length(p - mood.focus.xz) - mood.beat.z * 16.0) * 0.45);
    let pulse = 0.16 + 0.50 * mood.beat.x + 0.95 * ripple * mood.beat.x;
    let v = max(wide * 0.75, thin * 0.40) + 0.14 * smoothstep(0.3, 0.9, textureSample(map, grain_sampler, (p - deep * 0.5) * 0.083).r);
    // `uv.x` is how far a wall has gone into the dark.
    let dark = 1.0 - smoothstep(0.0, 1.0, in.uv.x);
    let glow = mood.vein.rgb * v * mood.vein.a * pulse * (0.55 + 0.9 * mood.beat.y) * (1.0 - in.color.a) * (1.0 - 0.5 * pool);
    return vec4<f32>(mix(mood.haze.rgb * mood.grade.rgb, finish(light, glow, lamps, world, frag), dark), 1.0);
}
