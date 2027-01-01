//! What changes with every frame. The engine would make a new buffer for a mesh or a picture each time it changes, and
//! phones stutter when buffers come and go. So these keep theirs for as long as everything fits, and are written straight
//! into it.

use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        mesh::allocator::MeshAllocator,
        render_asset::RenderAssets,
        render_resource::{Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect},
        renderer::RenderQueue,
        texture::GpuImage,
    },
};
use half::f16;
use std::cell::RefCell;

/// The sizes of a corner in both buffers: a number for the stage, and for a spark what sparks::mesh_for has.
const SIZES: [usize; 2] = [4, 28];

#[derive(Default)]
struct Pack {
    bytes: Vec<u8>,
    /// How many corners the buffer has.
    room: usize,
    /// How many corners were drawn last. Fewer now, and the rest has to be emptied.
    drawn: usize,
}

/// Textures of numbers, with 16 bytes to a dot.
#[derive(Clone, Copy)]
pub enum Sheet {
    /// The corners of all models.
    Models,
    /// Where the parts of this frame stand.
    Parts,
    /// The particles.
    Motes,
}
const DOT: usize = 16;

/// Bytes on their way to a sheet, and the dot they begin at.
#[derive(Default)]
struct Mail {
    letters: Vec<(u32, usize)>,
    bytes: Vec<u8>,
}

thread_local! {
    /// The stage and the sparks. Filled by the game, and read when the frame is drawn, on the same thread.
    static PACKS: RefCell<[Pack; 2]> = RefCell::default();
    static MAIL: RefCell<[Mail; 3]> = RefCell::default();
}

/// Writes `bytes` into a sheet from a dot on, when the next frame is drawn.
pub fn send(sheet: Sheet, from: u32, bytes: &[u8]) {
    MAIL.with_borrow_mut(|m| {
        let m = &mut m[sheet as usize];
        // Only the newest places of the parts matter.
        if matches!(sheet, Sheet::Parts) {
            m.letters.clear();
            m.bytes.clear();
        }
        if !bytes.is_empty() {
            m.letters.push((from, bytes.len()));
            m.bytes.extend_from_slice(bytes);
        }
    });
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
            let n = p.bytes.len() / SIZES[i];
            if n > p.room || p.room == 0 || (fresh && p.room > steps[i].max(n * 2)) {
                p.room = n.max(1).next_multiple_of(steps[i]);
                p.drawn = 0;
                out[i] = Some(p.room);
            }
            p.bytes.resize(n.max(p.drawn) * SIZES[i], 0);
            p.drawn = n;
        }
    });
    out
}

pub fn halves(paint: [f32; 4]) -> [u8; 8] {
    let mut out = [0; 8];
    for (to, c) in out.as_chunks_mut().0.iter_mut().zip(paint) {
        *to = f16::from_f32(c).to_le_bytes();
    }
    out
}

/// A corner of a spark. `a` and `b` are its two pairs of numbers.
pub fn corner(out: &mut Vec<u8>, at: Vec3, a: [u8; 4], b: [u8; 4], paint: [u8; 8]) {
    let mut c = [0; SIZES[1]];
    c[0..4].copy_from_slice(&at.x.to_le_bytes());
    c[4..8].copy_from_slice(&at.y.to_le_bytes());
    c[8..12].copy_from_slice(&at.z.to_le_bytes());
    c[12..16].copy_from_slice(&a);
    c[16..20].copy_from_slice(&b);
    c[20..28].copy_from_slice(&paint);
    out.extend_from_slice(&c);
}

/// The meshes of the stage and the sparks, and the sheets.
#[derive(Resource)]
struct Targets([AssetId<Mesh>; 2], [AssetId<Image>; 3]);

pub fn load(app: &mut App, meshes: [AssetId<Mesh>; 2], sheets: [AssetId<Image>; 3]) {
    let render = app.sub_app_mut(RenderApp);
    render.insert_resource(Targets(meshes, sheets));
    render.add_systems(Render, write.in_set(RenderSystems::PrepareResources));
}

fn write(targets: Res<Targets>, buffers: Res<MeshAllocator>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    PACKS.with_borrow(|packs| {
        for (i, (p, id)) in packs.iter().zip(&targets.0).enumerate() {
            if let Some(s) = buffers.mesh_vertex_slice(id)
                && s.range.len() == p.room
                && !p.bytes.is_empty()
            {
                queue.write_buffer(s.buffer, s.range.start as u64 * SIZES[i] as u64, &p.bytes);
            }
        }
    });
    MAIL.with_borrow_mut(|mail| {
        for (m, id) in mail.iter_mut().zip(&targets.1) {
            let Some(image) = images.get(*id) else { continue };
            let wide = image.texture_descriptor.size.width;
            let mut bytes = &m.bytes[..];
            for (from, len) in &m.letters {
                let (mut from, mut left) = (*from, (len / DOT) as u32);
                while left > 0 {
                    let x = from % wide;
                    // The rest of this row, or as many whole rows as there are.
                    let (w, h) = if x > 0 || left < wide { (left.min(wide - x), 1) } else { (wide, left / wide) };
                    let (now, later) = bytes.split_at((w * h) as usize * DOT);
                    queue.write_texture(
                        TexelCopyTextureInfo {
                            texture: &image.texture,
                            mip_level: 0,
                            origin: Origin3d { x, y: from / wide, z: 0 },
                            aspect: TextureAspect::All,
                        },
                        now,
                        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * DOT as u32), rows_per_image: None },
                        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    );
                    bytes = later;
                    (from, left) = (from + w * h, left - w * h);
                }
            }
            m.letters.clear();
            m.bytes.clear();
        }
    });
}
