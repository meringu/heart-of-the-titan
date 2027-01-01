/// All models, as library.rs packs them, and the parts of this frame.
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var models: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var parts: texture_2d<u32>;

struct Corner {
    at: vec3<f32>,
    normal: vec3<f32>,
    color: vec4<f32>,
    /// How much light gets here past the rest of the model, and how thin it is.
    open: f32,
    thin: f32,
}

fn model_dot(n: u32) -> vec4<u32> {
    return textureLoad(models, vec2<i32>(i32(n % 1024u), i32(n / 1024u)), 0);
}

fn corner_at(d: vec4<u32>) -> vec3<f32> {
    return vec3<f32>(unpack2x16float(d.x), unpack2x16float(d.y & 0xffffu).x);
}

struct Part {
    /// The rows of its matrix.
    rows: array<vec4<f32>, 3>,
    tint: vec4<f32>,
    /// How far it has fallen to pieces, frost, burning and venom.
    ills: vec4<f32>,
    grain: f32,
}

fn part_of(corner: u32) -> Part {
    let n = corner >> 20u;
    let at = vec2<i32>(i32(n % 256u) * 4, i32(n / 256u));
    var out: Part;
    for (var i = 0; i < 3; i++) {
        out.rows[i] = bitcast<vec4<f32>>(textureLoad(parts, at + vec2<i32>(i, 0), 0));
    }
    let more = textureLoad(parts, at + vec2<i32>(3, 0), 0);
    out.tint = unpack4x8unorm(more.x);
    out.ills = unpack4x8unorm(more.y);
    out.grain = f32(more.z & 255u);
    return out;
}

fn placed(p: Part, at: vec3<f32>) -> vec3<f32> {
    let v = vec4<f32>(at, 1.0);
    return vec3<f32>(dot(p.rows[0], v), dot(p.rows[1], v), dot(p.rows[2], v));
}

/// Normals turn with the matrix, and against it where it stretches.
fn turned(p: Part, n: vec3<f32>) -> vec3<f32> {
    let x = vec3<f32>(p.rows[0].x, p.rows[1].x, p.rows[2].x);
    let y = vec3<f32>(p.rows[0].y, p.rows[1].y, p.rows[2].y);
    let z = vec3<f32>(p.rows[0].z, p.rows[1].z, p.rows[2].z);
    return normalize(cross(y, z) * n.x + cross(z, x) * n.y + cross(x, y) * n.z + vec3<f32>(0.0, 0.00001, 0.0));
}

/// A part that dies breaks up: its triangles come off one after the other, shrink, and rise like ash.
/// Gives the place in the world, and how hot the piece is.
fn crumbled(p: Part, number: u32, at: vec3<f32>, normal: vec3<f32>) -> vec4<f32> {
    let here = placed(p, at);
    if (p.ills.x <= 0.0) { return vec4<f32>(here, 0.0); }
    let first = number - (number - 1u) % 3u;
    let a = corner_at(model_dot(first));
    let middle = placed(p, (a + corner_at(model_dot(first + 1u)) + corner_at(model_dot(first + 2u))) / 3.0);
    let luck = hash2(vec2<f32>(f32(first % 997u), f32(first % 613u)));
    let k = clamp((p.ills.x * 1.45 - luck) / 0.45, 0.0, 1.0);
    let drift = turned(p, normal) * 0.35 + vec3<f32>(sin(luck * 40.0) * 0.25, 0.9, cos(luck * 57.0) * 0.25);
    let hot = smoothstep(-0.5, 0.0, p.ills.x * 1.45 - luck - 0.25);
    return vec4<f32>(mix(here, middle, k) + drift * k * k * 0.9, hot);
}
