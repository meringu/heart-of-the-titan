//! Heart of the Titan in the browser. The page around it (web/) has the menus, the touch controls, the sound and the
//! connections. This program has the rules and draws the inside of the Titan.

mod beasts;
mod catalog;
mod creatures;
mod game;
mod hud;
mod moving;
mod props;
mod shapes;
mod sparks;
mod story;
mod world;

use bevy::{
    asset::uuid_handle,
    camera::{Hdr, visibility::NoFrustumCulling},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, ShadowFilteringMethod},
    log::LogPlugin,
    post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    window::PrimaryWindow,
};
use game::{Game, Order};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    /// Shared with the page, which also needs it while the page is hidden and nothing is drawn.
    static GAME: RefCell<Game> = RefCell::new(Game::default());
}

fn now() -> u64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0, |p| p.now() as u64)
}

/// When this frame began, in milliseconds. The browser counts it evenly, while the moment at which the drawing gets its
/// turn moves to and fro, and with it everything that walks.
fn frame_time() -> f64 {
    let timeline = web_sys::window().and_then(|w| w.document()).map(|d| d.timeline());
    timeline.and_then(|t| t.current_time()).unwrap_or(now() as f64)
}

/// An order from the page, as JSON. Returns what was wrong with it, if anything.
#[wasm_bindgen]
pub fn order(json: &str) -> Option<String> {
    match serde_json::from_str::<Order>(json) {
        Ok(o) => GAME.with_borrow_mut(|g| g.order(o, now())),
        Err(e) => return Some(e.to_string()),
    }
    None
}

/// The numbers the page shows, as JSON.
#[wasm_bindgen]
pub fn hud() -> String {
    GAME.with_borrow_mut(|g| serde_json::to_string(&g.hud()).unwrap_or_default())
}

/// Every hero, gift, relic, creature and event with its text, as JSON.
#[wasm_bindgen]
pub fn catalog() -> String {
    catalog::all().to_string()
}

/// The setup of the daily run for a day, counted from 1 January 1970, as JSON.
#[wasm_bindgen]
pub fn daily(day: u32) -> String {
    serde_json::to_string(&sim::feats::daily(day)).unwrap_or_default()
}

/// The run so far, to go on with later. Empty when there is none.
#[wasm_bindgen]
pub fn save() -> Vec<u8> {
    GAME.with_borrow(|g| g.session.as_ref().filter(|s| !s.sim().over()).map(|s| s.save()).unwrap_or_default())
}

/// Goes on with a saved run. Returns whether that worked.
#[wasm_bindgen]
pub fn load(bytes: &[u8], me: u8) -> bool {
    GAME.with_borrow_mut(|g| g.load(bytes, me, now()))
}

/// Hands over the saved run before coming back to it among friends, in case nobody else has more of it.
#[wasm_bindgen]
pub fn remember(bytes: Vec<u8>) {
    GAME.with_borrow_mut(|g| g.saved = bytes);
}

/// A message from another phone.
#[wasm_bindgen]
pub fn receive(from: u8, bytes: &[u8]) {
    GAME.with_borrow_mut(|g| {
        if let Some(s) = &mut g.session {
            s.receive(from, bytes, now());
        }
    });
}

/// The next messages for other phones: the seat, then the message.
#[wasm_bindgen]
pub fn outbox() -> Vec<js_sys::Uint8Array> {
    let all = GAME.with_borrow_mut(|g| g.session.as_mut().map(|s| s.take_messages()).unwrap_or_default());
    all.into_iter()
        .map(|(to, mut bytes)| {
            bytes.insert(0, to);
            js_sys::Uint8Array::from(bytes.as_slice())
        })
        .collect()
}

macro_rules! look {
    ($name:ident, $handle:ident, $id:literal, $file:literal, [$($part:literal),*], $alpha:expr, $shadows:literal, $vertex:literal) => {
        const $handle: Handle<Shader> = uuid_handle!($id);

        impl Material for $name {
            fn fragment_shader() -> ShaderRef {
                $handle.into()
            }
            fn vertex_shader() -> ShaderRef {
                if $vertex { $handle.into() } else { ShaderRef::Default }
            }
            fn alpha_mode(&self) -> AlphaMode {
                $alpha
            }
            fn enable_prepass() -> bool {
                false
            }
            fn enable_shadows() -> bool {
                $shadows
            }
        }

        impl $name {
            fn load(app: &mut App) {
                app.add_plugins(MaterialPlugin::<$name>::default());
                let source = concat!($(include_str!($part),)* include_str!($file));
                let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
                let _ = shaders.insert($handle.id(), Shader::from_wesl(source, $file));
            }
        }
    };
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
struct Solid {
    #[uniform(0)]
    mood: Mood,
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
struct Ground {
    #[uniform(0)]
    mood: Mood,
    #[uniform(1)]
    lamps: Lamps,
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
struct Spark {}

/// The light of the place, as body.wesl has it.
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct Mood {
    pub sun: Vec4,
    pub sky: Vec4,
    pub low: Vec4,
    pub haze: Vec4,
    pub vein: Vec4,
    pub beat: Vec4,
    pub focus: Vec4,
}

#[derive(ShaderType, Clone, Copy, Default)]
struct Lamps {
    at: [Vec4; 12],
    color: [Vec4; 12],
}

look!(Solid, SOLID, "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0001", "look/solid.wesl", ["look/common.wesl", "look/body.wesl"], AlphaMode::Opaque, true, true);
look!(Ground, GROUND, "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0002", "look/ground.wesl", ["look/common.wesl", "look/body.wesl"], AlphaMode::Opaque, false, false);
look!(Spark, SPARK, "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0005", "look/spark.wesl", ["look/common.wesl"], AlphaMode::Add, false, false);

const STAGE: Handle<Mesh> = uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0011");
const SPARKS: Handle<Mesh> = uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0012");

#[derive(Resource)]
struct Moving {
    stage: Handle<Mesh>,
    sparks: Handle<Mesh>,
    still: Handle<Mesh>,
    floor: Handle<Mesh>,
    ground: Handle<Ground>,
    solid: Handle<Solid>,
}

unsafe extern "C" {
    /// Sets up what the program needs before it starts. The linker makes this.
    fn __wasm_call_ctors();
}

fn main() {
    // Without this call the linker puts it in front of every call from the page, hundreds of times for each frame.
    // SAFETY: called once, before anything else runs.
    unsafe { __wasm_call_ctors() };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#game".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    ..default()
                }),
                ..default()
            })
            .set(LogPlugin { level: bevy::log::Level::WARN, filter: String::new(), ..default() }),
    )
    .insert_resource(ClearColor(Color::srgb(0.05, 0.03, 0.06)))
    .insert_resource(DirectionalLightShadowMap { size: 2048 });
    Solid::load(&mut app);
    Ground::load(&mut app);
    Spark::load(&mut app);
    moving::load(&mut app, [STAGE.id(), SPARKS.id()]);
    app.add_systems(Startup, setup).add_systems(Update, (frame, quality)).run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut solids: ResMut<Assets<Solid>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut sparks: ResMut<Assets<Spark>>,
) {
    let moving = Moving {
        stage: STAGE,
        sparks: SPARKS,
        still: meshes.add(shapes::mesh_of(&[], 3)),
        floor: meshes.add(shapes::mesh_of(&[], 3)),
        ground: grounds.add(Ground::default()),
        solid: solids.add(Solid::default()),
    };
    for mesh in [&moving.stage, &moving.still] {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(moving.solid.clone()), NoFrustumCulling));
    }
    commands.spawn((Mesh3d(moving.floor.clone()), MeshMaterial3d(moving.ground.clone()), NoFrustumCulling));
    commands.spawn((
        Mesh3d(moving.sparks.clone()),
        MeshMaterial3d(sparks.add(Spark {})),
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.insert_resource(moving);
    commands.spawn((
        DirectionalLight { shadow_maps_enabled: true, shadow_normal_bias: 1.2, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 1.0, maximum_distance: 46.0, ..default() }.build(),
        Transform::from_xyz(-5.0, 9.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: game::FOV, near: 0.3, far: 300.0, ..default() }),
        // The shaders have their own curve. This one only dithers.
        Tonemapping::Linear,
        DebandDither::Enabled,
        ShadowFilteringMethod::Gaussian,
        Msaa::Sample4,
    ));
}

#[allow(clippy::too_many_arguments)]
fn frame(
    mut last: Local<f64>,
    moving: Res<Moving>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut solids: ResMut<Assets<Solid>>,
    mut clear: ResMut<ClearColor>,
) {
    let aspect = (window.width() / window.height().max(1.0)).clamp(0.2, 5.0);
    GAME.with_borrow_mut(|g| {
        let time = frame_time();
        let dt = ((time - *last).max(0.0) / 1000.0) as f32;
        *last = time;
        if dt < 0.2 {
            g.ms += (dt * 1000.0 - g.ms) * 0.05;
        }
        g.frame(time as u64, dt.min(0.1), aspect);
        **camera = Transform::from_translation(g.eye.0).looking_at(g.eye.1, Vec3::Y);
        let mut stage = |out: &mut Vec<u8>| moving::pack(&g.stage.corners, out);
        let mut sparks = |out: &mut Vec<u8>| out.extend_from_slice(&g.sparks.bytes);
        let [stage, sparks] = moving::fill([&mut stage, &mut sparks], [6144, 1536], g.place.is_some());
        if let Some(room) = stage {
            let _ = meshes.insert(moving.stage.id(), shapes::mesh_of(&[], room));
        }
        if let Some(room) = sparks {
            let _ = meshes.insert(moving.sparks.id(), sparks::mesh_for(room));
        }
        if let Some((floor, still)) = g.place.take() {
            let _ = meshes.insert(moving.floor.id(), floor.mesh());
            let _ = meshes.insert(moving.still.id(), still.mesh());
        }
        let h = g.mood.haze;
        clear.0 = Color::linear_rgb(h.x, h.y, h.z);
        if let Some(mut m) = solids.get_mut(&moving.solid) {
            m.mood = g.mood;
        }
        if let Some(mut m) = grounds.get_mut(&moving.ground) {
            m.mood = g.mood;
            for (i, (at, radius, paint)) in g.lamps.iter().enumerate() {
                m.lamps.at[i] = at.extend(*radius);
                m.lamps.color[i] = Vec4::from(*paint);
            }
        }
    });
}

/// Three levels: with bloom, without, and without smooth edges too. The page chooses.
fn quality(
    mut commands: Commands,
    mut last: Local<Option<(u8, f32)>>,
    camera: Single<Entity, With<Camera3d>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let want = GAME.with_borrow(|g| (g.quality, g.ratio));
    if *last == Some(want) {
        return;
    }
    *last = Some(want);
    window.resolution.set_scale_factor_override(Some(want.1));
    let mut camera = commands.entity(*camera);
    if want.0 >= 2 {
        camera.insert((
            Hdr,
            Bloom {
                intensity: 0.12,
                low_frequency_boost: 0.45,
                low_frequency_boost_curvature: 0.9,
                high_pass_frequency: 1.0,
                prefilter: BloomPrefilter { threshold: 1.0, threshold_softness: 0.25 },
                composite_mode: BloomCompositeMode::Additive,
                max_mip_dimension: 256,
                ..default()
            },
        ));
    } else {
        camera.remove::<(Hdr, Bloom)>();
    }
    camera.insert(if want.0 >= 1 { Msaa::Sample4 } else { Msaa::Off });
}
