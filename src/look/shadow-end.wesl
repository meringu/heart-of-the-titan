/// The shadows of the parts.
@vertex
fn vertex(@location(0) corner: u32) -> VertexOutput {
    var out: VertexOutput;
    let number = corner & 0xfffffu;
    if (number == 0u) {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let d = model_dot(number);
    let place = crumbled(part_of(corner), number, corner_at(d), unpack4x8snorm(d.z).xyz);
    out.world_position = vec4<f32>(place.xyz, 1.0);
    out.position = view.clip_from_world * out.world_position;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    // What is nearer to the light than the map begins still casts a shadow.
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
    return out;
}
