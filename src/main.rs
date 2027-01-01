//! Heart of the Titan in the browser. The page around it (web/) has the menus, the touch controls, the sound and the
//! connections. This program has the rules and draws the inside of the Titan.

mod beasts;
mod catalog;
mod creatures;
mod game;
mod grain;
mod hud;
mod library;
mod moving;
mod props;
mod shapes;
mod sparks;
mod story;
mod world;

use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    camera::{Hdr, visibility::NoFrustumCulling},
    core_pipeline::{
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::{DebandDither, Tonemapping},
    },
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, ShadowFilteringMethod},
    log::LogPlugin,
    post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
    mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        RenderApp,
        extract_component::ExtractComponent,
        render_resource::{
            AsBindGroup, Extent3d, PrimitiveTopology, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
            TextureDimension, TextureFormat, VertexFormat,
        },
    },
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

macro_rules! shaders {
    ($($name:ident $id:literal [$($part:literal),*];)*) => {
        $(const $name: Handle<Shader> = uuid_handle!($id);)*

        fn load_shaders(app: &mut App) {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            $(
                let source = concat!($(include_str!(concat!("look/", $part, ".wesl")),)*);
                let _ = shaders.insert($name.id(), Shader::from_wesl(source, concat!("look/", stringify!($name), ".wesl")));
            )*
        }
    };
}

shaders! {
    SOLID "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0001" ["common", "body", "solid"];
    GROUND "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0002" ["common", "body", "ground"];
    PART "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0003" ["common", "body", "library", "part"];
    PART_SHADOW "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0004" ["shadow-begin", "library", "shadow-end"];
    SPARK "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0005" ["common", "shapes", "spark"];
    MOTE "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0006" ["common", "shapes", "mote"];
    WARP "6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0007" ["warp"];
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Solid {
    #[uniform(0)]
    mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    grain: Handle<Image>,
    #[texture(3)]
    map: Handle<Image>,
}
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Ground {
    #[uniform(0)]
    mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    grain: Handle<Image>,
    #[texture(3)]
    map: Handle<Image>,
}
/// Everything that moves. Its mesh has only the numbers of corners, and the rest comes from the sheets.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Parts {
    #[uniform(0)]
    mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    grain: Handle<Image>,
    #[texture(3)]
    map: Handle<Image>,
    #[texture(4, sample_type = "u_int", visibility(vertex))]
    models: Handle<Image>,
    #[texture(5, sample_type = "u_int", visibility(vertex))]
    parts: Handle<Image>,
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
struct Spark {}
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Motes {
    #[uniform(0)]
    clock: Vec4,
    #[texture(1, sample_type = "u_int", visibility(vertex))]
    motes: Handle<Image>,
}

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
    pub grade: Vec4,
    pub push: [Vec4; 4],
    pub lamp_at: [Vec4; 12],
    pub lamp_color: [Vec4; 12],
}

/// Which corner a vertex is.
const NUMBER: MeshVertexAttribute = MeshVertexAttribute::new("Corner_Number", 988_540_917, VertexFormat::Uint32);

/// A mesh with only the numbers of its corners.
fn mesh_of_numbers(numbers: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(NUMBER, numbers)
}

fn only_numbers(d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef) -> Result<(), SpecializedMeshPipelineError> {
    d.vertex.buffers = vec![layout.0.get_layout(&[NUMBER.at_shader_location(0)])?];
    Ok(())
}

impl Material for Solid {
    fn fragment_shader() -> ShaderRef {
        SOLID.into()
    }
    fn vertex_shader() -> ShaderRef {
        SOLID.into()
    }
    fn enable_prepass() -> bool {
        false
    }
}

impl Material for Ground {
    fn fragment_shader() -> ShaderRef {
        GROUND.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

impl Material for Parts {
    fn fragment_shader() -> ShaderRef {
        PART.into()
    }
    fn vertex_shader() -> ShaderRef {
        PART.into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        PART_SHADOW.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        only_numbers(descriptor, layout)
    }
}

impl Material for Spark {
    fn fragment_shader() -> ShaderRef {
        SPARK.into()
    }
    fn vertex_shader() -> ShaderRef {
        SPARK.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

impl Material for Motes {
    fn fragment_shader() -> ShaderRef {
        MOTE.into()
    }
    fn vertex_shader() -> ShaderRef {
        MOTE.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        only_numbers(descriptor, layout)
    }
}

/// Bends the finished picture where a shock runs through it. Only the best quality has it.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Warp {
    waves: [Vec4; 4],
    more: Vec4,
}

impl FullscreenMaterial for Warp {
    fn fragment_shader() -> ShaderRef {
        WARP.into()
    }
}

const STAGE: Handle<Mesh> = uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0011");
const SPARKS: Handle<Mesh> = uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0012");
/// The sheets in moving.rs, in their order.
const SHEETS: [Handle<Image>; 3] = [
    uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0021"),
    uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0022"),
    uuid_handle!("6c1a7e52-0a34-4d8e-9f0c-2a3e6b1c0023"),
];

#[derive(Resource)]
struct Moving {
    stage: Handle<Mesh>,
    sparks: Handle<Mesh>,
    still: Handle<Mesh>,
    floor: Handle<Mesh>,
    motes: Handle<Mesh>,
    ground: Handle<Ground>,
    solid: Handle<Solid>,
    parts: Handle<Parts>,
    flying: Handle<Motes>,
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
    app.add_plugins((
        MaterialPlugin::<Solid>::default(),
        MaterialPlugin::<Ground>::default(),
        MaterialPlugin::<Parts>::default(),
        MaterialPlugin::<Spark>::default(),
        MaterialPlugin::<Motes>::default(),
        FullscreenMaterialPlugin::<Warp>::default(),
    ));
    load_shaders(&mut app);
    moving::load(&mut app, [STAGE.id(), SPARKS.id()], SHEETS.map(|s| s.id()));
    app.add_systems(Startup, setup).add_systems(Update, (frame, quality)).run();
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut solids: ResMut<Assets<Solid>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut parts: ResMut<Assets<Parts>>,
    mut sparks: ResMut<Assets<Spark>>,
    mut motes: ResMut<Assets<Motes>>,
) {
    let sizes = [(library::WIDE, library::ROWS), (library::WIDE, library::PART_ROWS), (sparks::MOTES_WIDE * 3, sparks::MOTE_ROWS)];
    for (sheet, (width, height)) in SHEETS.iter().zip(sizes) {
        let size = Extent3d { width, height, depth_or_array_layers: 1 };
        let empty = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba32Uint, RenderAssetUsages::RENDER_WORLD);
        let _ = images.insert(sheet.id(), empty);
    }
    let (grain, map) = (images.add(grain::details()), images.add(grain::map()));
    let mood = Mood::default();
    let moving = Moving {
        stage: STAGE,
        sparks: SPARKS,
        still: meshes.add(shapes::mesh_of(&[], 3)),
        floor: meshes.add(shapes::mesh_of(&[], 3)),
        motes: meshes.add(mesh_of_numbers(vec![0; 3])),
        ground: grounds.add(Ground { mood, grain: grain.clone(), map: map.clone() }),
        solid: solids.add(Solid { mood, grain: grain.clone(), map: map.clone() }),
        parts: parts.add(Parts { mood, grain, map, models: SHEETS[0].clone(), parts: SHEETS[1].clone() }),
        flying: motes.add(Motes { clock: Vec4::ZERO, motes: SHEETS[2].clone() }),
    };
    commands.spawn((Mesh3d(moving.stage.clone()), MeshMaterial3d(moving.parts.clone()), NoFrustumCulling));
    commands.spawn((Mesh3d(moving.still.clone()), MeshMaterial3d(moving.solid.clone()), NoFrustumCulling));
    commands.spawn((Mesh3d(moving.floor.clone()), MeshMaterial3d(moving.ground.clone()), NoFrustumCulling));
    commands.spawn((Mesh3d(moving.sparks.clone()), MeshMaterial3d(sparks.add(Spark {})), NoFrustumCulling, NotShadowCaster));
    commands.spawn((Mesh3d(moving.motes.clone()), MeshMaterial3d(moving.flying.clone()), NoFrustumCulling, NotShadowCaster));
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
    mut last: Local<(f64, u32)>,
    moving: Res<Moving>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<(&mut Transform, Option<&mut Warp>), With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut solids: ResMut<Assets<Solid>>,
    mut parts: ResMut<Assets<Parts>>,
    mut motes: ResMut<Assets<Motes>>,
    mut clear: ResMut<ClearColor>,
) {
    let aspect = (window.width() / window.height().max(1.0)).clamp(0.2, 5.0);
    GAME.with_borrow_mut(|g| {
        let time = frame_time();
        let dt = ((time - last.0).max(0.0) / 1000.0) as f32;
        last.0 = time;
        if dt < 0.2 {
            g.ms += (dt * 1000.0 - g.ms) * 0.05;
        }
        g.frame(time as u64, dt.min(0.1), aspect);
        *camera.0 = Transform::from_translation(g.eye.0).looking_at(g.eye.1, Vec3::Y);
        if let Some(warp) = &mut camera.1 {
            warp.waves = g.bends();
            warp.more = vec4(aspect, g.parting(), 0.0, 0.0);
        }
        g.stage.send();
        g.sparks.send();
        let mut stage = |out: &mut Vec<u8>| out.extend_from_slice(&g.stage.corners);
        let mut sparks = |out: &mut Vec<u8>| out.extend_from_slice(&g.sparks.bytes);
        let [stage, sparks] = moving::fill([&mut stage, &mut sparks], [24576, 3072], g.place.is_some());
        if let Some(room) = stage {
            let _ = meshes.insert(moving.stage.id(), mesh_of_numbers(vec![0; room]));
        }
        if let Some(room) = sparks {
            let _ = meshes.insert(moving.sparks.id(), sparks::mesh_for(room));
        }
        if last.1 != g.sparks.most {
            last.1 = g.sparks.most;
            let _ = meshes.insert(moving.motes.id(), mesh_of_numbers((0..last.1 * 6).collect()));
        }
        if let Some((floor, still)) = g.place.take() {
            let _ = meshes.insert(moving.floor.id(), floor.mesh());
            let _ = meshes.insert(moving.still.id(), still.mesh());
        }
        let mut mood = g.mood;
        mood.sky.w = g.quality as f32;
        for (i, (at, radius, paint)) in g.lamps.iter().enumerate() {
            mood.lamp_at[i] = at.extend(*radius);
            mood.lamp_color[i] = Vec4::from(*paint);
        }
        let h = mood.haze * mood.grade;
        clear.0 = Color::linear_rgb(h.x, h.y, h.z);
        if let Some(mut m) = solids.get_mut(&moving.solid) {
            m.mood = mood;
        }
        if let Some(mut m) = grounds.get_mut(&moving.ground) {
            m.mood = mood;
        }
        if let Some(mut m) = parts.get_mut(&moving.parts) {
            m.mood = mood;
        }
        if let Some(mut m) = motes.get_mut(&moving.flying) {
            m.clock.x = g.sparks.clock;
        }
    });
}

/// The camera's part of the quality: shocks that bend the picture, then bloom, then smooth edges. The page chooses.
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
    if want.0 >= 3 {
        camera.insert(Warp::default());
    } else {
        camera.remove::<Warp>();
    }
    camera.insert(if want.0 >= 1 { Msaa::Sample4 } else { Msaa::Off });
}
