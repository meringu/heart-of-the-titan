/// Particles. The game only says how each begins. Where it is now follows from the time, so thousands cost it nothing.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> clock: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var motes: texture_2d<u32>;

/// What the air takes of the speed in a second.
const DRAG: f32 = 1.6;

@vertex
fn vertex(@location(0) corner: u32) -> Flat {
    var out: Flat;
    out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let n = corner / 6u;
    let at = vec2<i32>(i32(n % 340u) * 3, i32(n / 340u));
    let a = bitcast<vec4<f32>>(textureLoad(motes, at, 0));
    let b = bitcast<vec4<f32>>(textureLoad(motes, at + vec2<i32>(1, 0), 0));
    let age = clock.x - a.w;
    if (b.w <= 0.0 || age < 0.0 || age >= b.w) { return out; }
    let c = textureLoad(motes, at + vec2<i32>(2, 0), 0);
    let size = bitcast<f32>(c.z);
    let last = unpack2x16float(c.w);
    // Slowed by the air and pulled by its weight.
    let slow = exp(-DRAG * age);
    let gone = (1.0 - slow) / DRAG;
    var p = a.xyz + b.xyz * gone;
    p.y -= last.x * (age - gone) / DRAG;
    p.y = max(p.y, 0.05);
    let v = b.xyz * slow - vec3<f32>(0.0, last.x * gone, 0.0);
    let shape = last.y;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let q = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let uv = q[corner % 6u];
    var x = right * size;
    var y = up * size;
    let speed = length(v);
    if (shape > 5.5) {
        // Petals turn and tumble.
        let t = age * 3.0 + b.w * 20.0;
        x = (right * cos(t) + up * sin(t)) * size * sin(t * 0.7);
        y = (up * cos(t) - right * sin(t)) * size;
    } else if (shape < 0.5 && size < 0.32 && speed > 1.2) {
        // Fast ones are drawn out into streaks.
        let flat_way = right * dot(v, right) + up * dot(v, up);
        let way = normalize(flat_way + up * 0.0001);
        let long = 1.0 + min(length(flat_way) * 0.28, 2.6);
        x = cross(way, view.world_from_view[2].xyz) * size / sqrt(long);
        y = way * size * long;
    }
    let t = age / b.w;
    let fade = (1.0 - t) * min(t * 12.0, 1.0);
    out.position = position_world_to_clip(p + x * uv.x + y * uv.y);
    out.uv = uv;
    out.kind = vec2<f32>(shape, 0.0);
    out.color = vec4<f32>(unpack2x16float(c.x), unpack2x16float(c.y)) * fade;
    return out;
}
