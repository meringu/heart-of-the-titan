/// The things that stand still in a room. `uv.x` is how far the wind moves a point, and `uv.y` how much light it lacks.
@fragment
fn fragment(in: Body) -> @location(0) vec4<f32> {
    return body_fragment(in);
}

@vertex
fn vertex(vertex_in: Vertex) -> Body {
    var out: Body;
    let v = decompress_vertex(vertex_in, vertex_in.instance_index);
    var world = v.position;
    let t = globals.time;
    let gust = sin(t * 1.3 + world.x * 0.5 + world.z * 0.35) + 0.5 * sin(t * 3.1 + world.x * 1.7 - world.z);
    world.x += v.uv.x * gust * 0.10;
    world.z += v.uv.x * gust * 0.05;
    if (v.uv.x > 0.0) {
        // Plants bend away from whoever walks through them.
        for (var i = 0u; i < 4u; i++) {
            let away = v.position.xz - mood.push[i].xz;
            let d = length(away);
            let k = clamp(1.0 - d / (mood.push[i].w + 0.001), 0.0, 1.0);
            let bend = k * min(v.uv.x * 2.2, 0.5);
            world.x += away.x / (d + 0.05) * bend;
            world.z += away.y / (d + 0.05) * bend;
            world.y -= bend * 0.5;
        }
    }
    let n = v.normal;
    let thin = select(0.0, 0.7, v.uv.x > 0.0);
    out.world = world;
    out.position = position_world_to_clip(world);
    out.normal = vec4<f32>(n, thin);
    out.skin = vec4<f32>(unfold(v.position, n) * 0.55, mood.low.a, 1.0 - v.uv.y);
    out.along = unfold_along(n);
    out.color = v.color;
    out.lamps = lamplight(world, n, thin);
    out.ills = vec4<f32>(0.0);
    return out;
}
