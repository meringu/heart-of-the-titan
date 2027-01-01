/// The light of the place: each world has its own, and it changes as the Titan wakes.
struct Mood {
    /// The alpha is how thick the mist is.
    sun: vec4<f32>,
    /// The alpha is the quality of the picture, from 0 to 3.
    sky: vec4<f32>,
    /// The alpha is the surface of the ground, as a layer of `grain`.
    low: vec4<f32>,
    /// What everything far away fades to. The alpha is how wet the ground is.
    haze: vec4<f32>,
    /// The colour of the veins, and how many there are.
    vein: vec4<f32>,
    /// The heartbeat from 0 to 1, how awake the Titan is, and seconds since the last beat.
    beat: vec4<f32>,
    /// Where the heroes are. Light is best there.
    focus: vec4<f32>,
    /// A tint for the finished picture, and how strong its colours are.
    grade: vec4<f32>,
    /// Who pushes the plants aside, and how far around.
    push: array<vec4<f32>, 4>,
    /// Lights, with their radius.
    lamp_at: array<vec4<f32>, 12>,
    lamp_color: array<vec4<f32>, 12>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mood: Mood;
/// Surfaces from grain.rs: how the surface leans, its height, and how much it shines.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grain: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var grain_sampler: sampler;
/// Wide veins, thin veins, where it is wet, and soft clouds.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var map: texture_2d<f32>;

struct Body {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    /// With how thin the thing is here.
    @location(1) normal: vec4<f32>,
    /// Where on the surface texture this is, its layer, and how much light gets here past the rest of the thing.
    @location(2) skin: vec4<f32>,
    /// The direction in which the texture runs to the right.
    @location(3) along: vec3<f32>,
    @location(4) color: vec4<f32>,
    /// The light of the lamps.
    @location(5) lamps: vec3<f32>,
    /// Frost, burning and venom.
    @location(6) ills: vec4<f32>,
}

fn fine() -> f32 {
    return mood.sky.a;
}

/// Lamps light what faces them, and shine through what is thin.
fn lamplight(p: vec3<f32>, n: vec3<f32>, thin: f32) -> vec3<f32> {
    var out = vec3<f32>(0.0);
    for (var i = 0u; i < 12u; i++) {
        let r = mood.lamp_at[i].w;
        let away = mood.lamp_at[i].xyz - p;
        let d2 = dot(away, away);
        let fall = clamp(1.0 - d2 / (r * r + 0.0001), 0.0, 1.0);
        let d = sqrt(d2 + 0.01);
        let face = dot(n, away) / d;
        // Whoever carries a light isn't dazzled by it.
        let near = 0.25 + 0.55 * smoothstep(0.12, 0.45, d / (r + 0.001));
        out += mood.lamp_color[i].rgb * fall * fall * near * (0.30 + 0.70 * max(face, 0.0) + 0.8 * thin * max(-face, 0.0));
    }
    return out;
}

/// Which two directions a flat piece with this normal spreads in most.
fn unfold(p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let a = abs(n);
    if (a.y >= a.x && a.y >= a.z) { return p.xz; }
    if (a.x >= a.z) { return p.zy; }
    return p.xy;
}
fn unfold_along(n: vec3<f32>) -> vec3<f32> {
    let a = abs(n);
    if (a.x > a.y && a.x >= a.z) { return vec3<f32>(0.0, 0.0, 1.0); }
    return vec3<f32>(1.0, 0.0, 0.0);
}

fn sunlight(world: vec4<f32>, normal: vec3<f32>, frag: vec2<f32>) -> f32 {
    let view_z = dot(vec4<f32>(
        view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z,
    ), world);
    return fetch_directional_shadow(0u, world, normal, view_z, frag);
}

/// What a shiny surface mirrors: the light of the place, with its dark ceiling and glowing walls.
fn mirrored(way: vec3<f32>) -> vec3<f32> {
    let up = way.y * 0.5 + 0.5;
    let walls = exp(-abs(way.y - 0.25) * 5.0);
    return mix(mood.low.rgb, mood.sky.rgb * 1.3, up) + mood.vein.rgb * walls * (0.10 + 0.12 * mood.beat.x);
}

struct Surface {
    base: vec3<f32>,
    normal: vec3<f32>,
    /// How much light from everywhere gets here.
    open: f32,
    shine: f32,
    thin: f32,
    lamps: vec3<f32>,
}

/// One light from above, soft light from the walls, lamps, and a bright edge where a surface turns away from the camera.
fn lit(s: Surface, world: vec3<f32>, flat_normal: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
    let n = s.normal;
    let to_sun = lights.directional_lights[0].direction_to_light;
    let to_eye = normalize(view.world_position - world);
    let sun = sunlight(vec4<f32>(world, 1.0), flat_normal, frag);
    let face = dot(n, to_sun);
    let direct = clamp(face * 0.85 + 0.15, 0.0, 1.0) * sun + s.thin * max(-face, 0.0) * 0.55;
    let ambient = mix(mood.low.rgb, mood.sky.rgb, n.y * 0.5 + 0.5);
    let edge = pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 3.0);
    let fill = mood.sky.rgb * 0.9 * max(dot(n, to_eye), 0.0);
    var out = s.base * (mood.sun.rgb * direct + (ambient + fill) * s.open + s.lamps) + edge * mood.vein.rgb * 0.13 * (0.3 + s.base);
    if (fine() > 0.5) {
        let half_way = normalize(to_sun + to_eye);
        let gleam = pow(max(dot(n, half_way), 0.0), 12.0 + 50.0 * s.shine) * sun;
        out += s.shine * s.shine * (mood.sun.rgb * gleam * 0.5 + (mirrored(reflect(-to_eye, n)) * (0.04 + 0.5 * edge) + s.lamps * edge * 0.25) * s.open);
    }
    return out;
}

/// Mist that lies on the ground and drifts.
fn mist(p: vec3<f32>) -> f32 {
    if (mood.sun.a <= 0.0 || fine() < 0.5) { return 0.0; }
    let t = globals.time;
    let a = textureSampleLevel(map, grain_sampler, p.xz * 0.045 + vec2<f32>(t * 0.008, t * 0.005), 1.0).a;
    let b = textureSampleLevel(map, grain_sampler, p.zx * 0.085 - vec2<f32>(t * 0.011, 0.3), 1.0).a;
    return mood.sun.a * exp(-max(p.y, 0.0) * 2.4) * smoothstep(0.38, 0.75, a * 0.6 + b * 0.4);
}

fn graded(c: vec3<f32>) -> vec3<f32> {
    let grey = dot(c, vec3<f32>(0.25, 0.60, 0.15));
    return max(mix(vec3<f32>(grey), c, mood.grade.a) * mood.grade.rgb, vec3<f32>(0.0));
}

/// The last steps for everything solid: mist, the dark of the far parts, and the colours of the world.
fn finish(light: vec3<f32>, glow: vec3<f32>, lamps: vec3<f32>, world: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
    let fog = mist(world);
    let misty = mix(light, (mood.sky.rgb + mood.low.rgb) * 0.30 + mood.haze.rgb * 0.6 + mood.vein.rgb * 0.035 + lamps * 0.30, fog);
    let d = length((world.xz - mood.focus.xz) * vec2<f32>(1.0, 0.8));
    let corner = (frag - view.viewport.xy) / view.viewport.zw - 0.5;
    let edges = 1.0 - 0.55 * smoothstep(0.18, 0.62, dot(corner, corner) * 1.3);
    // The far parts end in the colour behind everything, so no line shows where the ground stops.
    let near = mix(graded(film(misty)) * edges, mood.haze.rgb * mood.grade.rgb, smoothstep(5.5, 17.0, d) * 0.88);
    return near + graded(glow) * edges * (1.0 - 0.6 * fog);
}

/// The fragment shader of everything but the ground.
fn body_fragment(in: Body) -> vec4<f32> {
    let n = normalize(in.normal.xyz);
    var s: Surface;
    s.base = in.color.rgb;
    s.normal = n;
    s.open = in.skin.w;
    s.thin = in.normal.w;
    s.lamps = in.lamps;
    s.shine = 0.0;
    var glow = in.color.rgb * in.color.a;
    if (fine() > 0.5) {
        let t = textureSample(grain, grain_sampler, in.skin.xy, i32(in.skin.z + 0.5));
        let along = normalize(in.along - n * dot(in.along, n));
        let lean = t.xy * 2.0 - 1.0;
        let soft = 1.0 - min(in.color.a, 1.0);
        s.normal = normalize(n + (along * lean.x + cross(n, along) * lean.y) * 0.55 * soft);
        s.base *= mix(1.0, 0.66 + 0.62 * t.z, soft);
        s.shine = t.w * soft;
        // Frost grows from the top, and gathers in the low places.
        let frost = smoothstep(1.02 - in.ills.x * 1.15, 1.30 - in.ills.x * 1.15, n.y * 0.35 + 0.35 + t.z * 0.4);
        s.base = mix(s.base, vec3<f32>(0.20, 0.46, 0.72) * (0.55 + 0.8 * t.z), frost * 0.8);
        s.shine = mix(s.shine, 0.95, frost);
        // Fire glows in the cracks, and venom runs down in drops.
        let crack = smoothstep(0.46, 0.16, t.z + 0.10 * sin(globals.time * 7.0 + in.world.y * 9.0));
        glow += vec3<f32>(1.9, 0.42, 0.05) * crack * in.ills.y;
        let drip = smoothstep(0.45, 0.75, t.z + 0.25 * sin(in.world.y * 8.0 + globals.time * 3.0)) * in.ills.z;
        s.base = mix(s.base, vec3<f32>(0.20, 0.42, 0.04), drip * 0.8);
        glow += vec3<f32>(0.22, 0.50, 0.03) * drip;
        s.shine = mix(s.shine, 0.9, drip);
    }
    let light = lit(s, in.world, n, in.position.xy);
    return vec4<f32>(finish(light * (1.0 - min(in.color.a, 1.0) * 0.6), glow, in.lamps, in.world, in.position.xy), 1.0);
}
