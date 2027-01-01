/// Shapes that the game puts in their places. `uv_b.x` is the shape and `uv_b.y` its setting.
@vertex
fn vertex(vertex_in: Vertex) -> Flat {
    var out: Flat;
    let v = decompress_vertex(vertex_in, vertex_in.instance_index);
    out.position = position_world_to_clip(v.position);
    out.uv = v.uv;
    out.kind = v.uv_b;
    out.color = v.color;
    return out;
}
