/// The light of the place: each world has its own, and it changes as the Titan wakes.
struct Mood {
    sun: vec4<f32>,
    sky: vec4<f32>,
    low: vec4<f32>,
    /// What everything far away fades to.
    haze: vec4<f32>,
    /// The colour of the veins, and how many there are.
    vein: vec4<f32>,
    /// The heartbeat from 0 to 1, how awake the Titan is, and seconds since the last beat.
    beat: vec4<f32>,
    /// Where the heroes are. Light is best there.
    focus: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mood: Mood;

fn sunlight(world: vec4<f32>, normal: vec3<f32>, frag: vec2<f32>) -> f32 {
    let view_z = dot(vec4<f32>(
        view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z,
    ), world);
    return fetch_directional_shadow(0u, world, normal, view_z, frag);
}

/// One light from above, soft light from the walls, and a bright edge where a surface turns away from the camera.
fn lit(base: vec3<f32>, world: vec4<f32>, normal: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
    let n = normalize(normal);
    let to_sun = lights.directional_lights[0].direction_to_light;
    let to_eye = normalize(view.world_position - world.xyz);
    let direct = clamp(dot(n, to_sun) * 0.85 + 0.15, 0.0, 1.0) * sunlight(world, n, frag);
    let ambient = mix(mood.low.rgb, mood.sky.rgb, n.y * 0.5 + 0.5);
    let edge = pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 3.0);
    let fill = mood.sky.rgb * 0.9 * max(dot(n, to_eye), 0.0);
    return base * (mood.sun.rgb * direct + ambient + fill) + edge * mood.vein.rgb * 0.13 * (0.3 + base);
}

/// The far parts of a room lie in the dark.
fn haze(color: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let d = length((world.xz - mood.focus.xz) * vec2<f32>(1.0, 0.8));
    return mix(color, mood.haze.rgb, smoothstep(9.0, 24.0, d) * 0.85);
}
