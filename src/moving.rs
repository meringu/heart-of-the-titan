//! The two meshes that change with every frame: everything that moves, and the sparks. The engine would make a new buffer
//! for a mesh each time it changes, and phones stutter when buffers come and go. So both keep theirs for as long as the
//! corners fit, and are written straight into it.

use crate::shapes::Corner;
use bevy::{
    prelude::*,
    render::{Render, RenderApp, RenderSystems, mesh::allocator::MeshAllocator, renderer::RenderQueue},
};
use half::f16;
use std::cell::RefCell;

/// The size of a corner in the buffer: what a mesh with these attributes has, in the order of their numbers.
const SIZE: usize = 28;

#[derive(Default)]
pub struct Pack {
    pub bytes: Vec<u8>,
    /// How many corners the buffer has.
    room: usize,
    /// How many corners were drawn last. Fewer now, and the rest has to be emptied.
    drawn: usize,
}

thread_local! {
    /// The stage and the sparks. Filled by the game, and read when the frame is drawn, on the same thread.
    static PACKS: RefCell<[Pack; 2]> = RefCell::default();
}

type Fill<'a> = &'a mut dyn FnMut(&mut Vec<u8>);

/// Sets what both show in this frame. Gives the sizes of the meshes that have to be made anew, because they are too small,
/// or because the room is another one and they are much too big.
pub fn fill(fill: [Fill; 2], steps: [usize; 2], fresh: bool) -> [Option<usize>; 2] {
    let mut out = [None; 2];
    PACKS.with_borrow_mut(|packs| {
        for (i, (p, fill)) in packs.iter_mut().zip(fill).enumerate() {
            p.bytes.clear();
            fill(&mut p.bytes);
            let n = p.bytes.len() / SIZE;
            if n > p.room || p.room == 0 || (fresh && p.room > steps[i].max(n * 2)) {
                p.room = n.max(1).next_multiple_of(steps[i]);
                p.drawn = 0;
                out[i] = Some(p.room);
            }
            p.bytes.resize(n.max(p.drawn) * SIZE, 0);
            p.drawn = n;
        }
    });
    out
}

/// Adds a corner of a solid thing.
pub fn pack(corners: &[Corner], out: &mut Vec<u8>) {
    out.reserve(corners.len() * SIZE);
    let (mut normal, mut small_normal) = (Vec3::ZERO, [0; 4]);
    let (mut paint, mut small_paint) = ([0.0; 4], [0; 8]);
    for c in corners {
        // Flat triangles repeat themselves, so each is worked out once.
        if c.normal != normal {
            normal = c.normal;
            let v = (normal * 127.0).round();
            small_normal = [v.x as i8 as u8, v.y as i8 as u8, v.z as i8 as u8, 0];
        }
        if c.paint != paint {
            paint = c.paint;
            small_paint = halves(paint);
        }
        let sway = if c.sway == 0.0 { [0; 2] } else { f16::from_f32(c.sway).to_le_bytes() };
        corner(out, c.at, small_normal, [sway[0], sway[1], 0, 0], small_paint);
    }
}

pub fn halves(paint: [f32; 4]) -> [u8; 8] {
    let mut out = [0; 8];
    for (to, c) in out.as_chunks_mut().0.iter_mut().zip(paint) {
        *to = f16::from_f32(c).to_le_bytes();
    }
    out
}

/// `a` and `b` are the normal and the first pair of a solid corner, or both pairs of a spark.
pub fn corner(out: &mut Vec<u8>, at: Vec3, a: [u8; 4], b: [u8; 4], paint: [u8; 8]) {
    let mut c = [0; SIZE];
    c[0..4].copy_from_slice(&at.x.to_le_bytes());
    c[4..8].copy_from_slice(&at.y.to_le_bytes());
    c[8..12].copy_from_slice(&at.z.to_le_bytes());
    c[12..16].copy_from_slice(&a);
    c[16..20].copy_from_slice(&b);
    c[20..28].copy_from_slice(&paint);
    out.extend_from_slice(&c);
}

/// The meshes of the stage and the sparks.
#[derive(Resource)]
struct Targets([AssetId<Mesh>; 2]);

pub fn load(app: &mut App, meshes: [AssetId<Mesh>; 2]) {
    let render = app.sub_app_mut(RenderApp);
    render.insert_resource(Targets(meshes));
    render.add_systems(Render, write.in_set(RenderSystems::PrepareResources));
}

fn write(targets: Res<Targets>, buffers: Res<MeshAllocator>, queue: Res<RenderQueue>) {
    PACKS.with_borrow(|packs| {
        for (p, id) in packs.iter().zip(&targets.0) {
            if let Some(s) = buffers.mesh_vertex_slice(id)
                && s.range.len() == p.room
                && !p.bytes.is_empty()
            {
                queue.write_buffer(s.buffer, s.range.start as u64 * SIZE as u64, &p.bytes);
            }
        }
    });
}
