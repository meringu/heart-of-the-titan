@fragment
fn fragment(in: Body) -> @location(0) vec4<f32> {
    return body_fragment(in);
}

@vertex
fn vertex(@location(0) corner: u32) -> Body {
    var out: Body;
    let number = corner & 0xfffffu;
    if (number == 0u) {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let d = model_dot(number);
    let more = unpack4x8unorm(d.y);
    let skin = unpack4x8snorm(d.z).xyz;
    let paint = vec3<f32>(f32(d.w & 2047u) / 2047.0, f32((d.w >> 11u) & 2047u) / 2047.0, f32(d.w >> 22u) / 1023.0);
    var color = vec4<f32>(paint * paint * 2.0, unpack4x8unorm(d.z).w * 4.0);
    let p = part_of(corner);
    let at = corner_at(d);
    let place = crumbled(p, number, at, skin);
    let n = turned(p, skin);
    // A full tint glows a little by itself.
    color = mix(color, vec4<f32>(p.tint.rgb, max(color.a, p.tint.a * 0.35)), p.tint.a);
    color = mix(color, vec4<f32>(1.0, 0.42, 0.12, 2.2), place.w * 0.85);
    out.world = place.xyz;
    out.position = position_world_to_clip(place.xyz);
    out.normal = vec4<f32>(n, more.w * 0.8);
    out.skin = vec4<f32>(unfold(at, skin) * 1.1, p.grain, more.z);
    let along = unfold_along(skin);
    out.along = normalize(vec3<f32>(dot(p.rows[0].xyz, along), dot(p.rows[1].xyz, along), dot(p.rows[2].xyz, along)) + vec3<f32>(0.00001));
    out.color = color;
    out.lamps = lamplight(place.xyz, n, more.w * 0.8);
    out.ills = vec4<f32>(p.ills.yzw, 0.0);
    return out;
}
