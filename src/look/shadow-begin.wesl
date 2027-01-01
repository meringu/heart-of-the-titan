import bevy_pbr::prepass::io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
