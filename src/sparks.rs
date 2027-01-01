//! Light, rings, bars and ribbons: flat shapes that are drawn over the scene in one go. And particles.

use crate::{
    moving::{self, Sheet},
    shapes::{self, Dice, Paint},
};
use bevy::{
    asset::RenderAssetUsages, mesh::VertexAttributeValues, prelude::*, render::render_resource::PrimitiveTopology,
};
use half::f16;

#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Shape {
    Glow,
    /// With its width.
    Ring(f32),
    /// With its width divided by its height.
    Bar(f32),
    Disc,
    /// With how far it has faded.
    Slash(f32),
    Dashes(f32),
    Petal,
    Arrow,
    /// A warning on the ground, with how far it has come.
    Warning(f32),
    /// The same as a strip.
    Strip(f32),
    /// A ring with two gaps, with its width.
    Gaps(f32),
    /// With a number that makes each one different.
    Puddle(f32),
    Zap(f32),
    /// Bright at its top, fading towards its bottom.
    Ribbon,
    /// Light that falls into the room, with a number that makes each one different.
    Shaft(f32),
    /// A torn mark on the ground, the same.
    Mark(f32),
    /// Soft shade under a thing.
    Shade,
}

impl Shape {
    fn code(self) -> [f32; 2] {
        match self {
            Shape::Glow => [0.0, 0.0],
            Shape::Ring(k) => [1.0, k],
            Shape::Bar(k) => [2.0, k],
            Shape::Disc => [3.0, 0.0],
            Shape::Slash(k) => [4.0, k],
            Shape::Dashes(k) => [5.0, k],
            Shape::Petal => [6.0, 0.0],
            Shape::Arrow => [7.0, 0.0],
            Shape::Warning(k) => [8.0, k],
            Shape::Strip(k) => [9.0, k],
            Shape::Gaps(k) => [10.0, k],
            Shape::Puddle(k) => [11.0, k],
            Shape::Zap(k) => [12.0, k],
            Shape::Ribbon => [13.0, 0.0],
            Shape::Shaft(k) => [14.0, k],
            Shape::Mark(k) => [15.0, k],
            Shape::Shade => [16.0, 0.0],
        }
    }
}

/// Most particles at once, for each quality of the picture.
const MOST: [u32; 4] = [340, 680, 2040, 4080];
/// Particles in a row of their texture, with three dots each, and rows.
pub const MOTES_WIDE: u32 = 340;
pub const MOTE_ROWS: u32 = 12;

pub struct Sparks {
    /// The corners as moving.rs has them.
    pub bytes: Vec<u8>,
    /// The particles that began in this frame, 48 bytes each, and the place of the next one.
    born: Vec<u8>,
    next: u32,
    /// How many there can be. The mesh has to have as many.
    pub most: u32,
    /// Seconds, standing still when the game does.
    pub clock: f32,
    pub right: Vec3,
    pub up: Vec3,
    pub eye: Vec3,
}

impl Default for Sparks {
    /// Nothing flies any more.
    fn default() -> Self {
        moving::send(Sheet::Motes, 0, &vec![0; (MOTES_WIDE * MOTE_ROWS) as usize * 48]);
        Sparks { bytes: vec![], born: vec![], next: 0, most: MOST[2], clock: 0.0, right: Vec3::X, up: Vec3::Y, eye: Vec3::Z }
    }
}

/// Light of a colour, `k` times as strong. It adds to what is behind it.
pub fn light(p: Paint, k: f32) -> Paint {
    [p[0] * k, p[1] * k, p[2] * k, 0.0]
}

/// A colour that covers what is behind it by `k`.
pub fn cover(p: Paint, k: f32) -> Paint {
    [p[0] * k, p[1] * k, p[2] * k, k]
}

impl Sparks {
    pub fn quad(&mut self, at: Vec3, right: Vec3, up: Vec3, shape: Shape, paint: Paint) {
        const UV: [[f32; 2]; 6] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let (paint, code) = (moving::halves(paint), pair(shape.code()));
        for uv in UV {
            moving::corner(&mut self.bytes, at + right * uv[0] + up * uv[1], pair(uv), code, paint);
        }
    }

    /// Facing the camera.
    pub fn facing(&mut self, at: Vec3, size: f32, shape: Shape, paint: Paint) {
        self.quad(at, self.right * size, self.up * size, shape, paint);
    }

    /// Lying on the ground, with its top towards `ahead`.
    pub fn lying(&mut self, at: Vec3, size: f32, ahead: Vec3, shape: Shape, paint: Paint) {
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        self.quad(at, right * size, ahead.normalize_or(Vec3::NEG_Z) * size, shape, paint);
    }

    /// A bar from `from` to `to` of a strip `width` wide. It is moved towards the camera, so nothing hides it.
    pub fn bar(&mut self, at: Vec3, width: f32, height: f32, (from, to): (f32, f32), paint: Paint) {
        let w = (to - from) * width;
        if w <= 0.001 {
            return;
        }
        let away = self.eye - at;
        let k = 1.0 - 4.0 / away.length().max(5.0);
        let at = self.eye - away * k + self.right * ((from + to) / 2.0 - 0.5) * width * k;
        self.quad(at, self.right * w * 0.5 * k, self.up * height * 0.5 * k, Shape::Bar((w / height).max(0.8)), paint);
    }

    /// A strip `width` wide through points, from where it is brightest to where it ends.
    pub fn ribbon(&mut self, points: &[Vec3], width: f32, paint: Paint) {
        let side = |n: usize| {
            let along = points[(n + 1).min(points.len() - 1)] - points[n.saturating_sub(1)];
            along.cross(self.eye - points[n]).normalize_or_zero() * width * 0.5
        };
        let (colour, code) = (moving::halves(paint), pair(Shape::Ribbon.code()));
        let share = |n: usize| 1.0 - 2.0 * n as f32 / (points.len() - 1).max(1) as f32;
        for n in 1..points.len() {
            let (a, b) = (side(n - 1), side(n));
            let (from, to) = (points[n - 1], points[n]);
            let four = [(from - a, -1.0, share(n - 1)), (from + a, 1.0, share(n - 1)), (to + b, 1.0, share(n)), (to - b, -1.0, share(n))];
            for i in [0, 1, 2, 0, 2, 3] {
                let (at, x, y) = four[i];
                moving::corner(&mut self.bytes, at, pair([x, y]), code, colour);
            }
        }
    }

    /// A particle: where it begins and how fast, seconds it lives, its size, and how it falls. It can be a glow, a disc or
    /// a petal. mote.wesl moves it.
    #[allow(clippy::too_many_arguments)]
    pub fn mote(&mut self, at: Vec3, vel: Vec3, life: f32, size: f32, paint: Paint, fall: f32, shape: Shape) {
        if self.born.len() / 48 >= self.most as usize {
            return;
        }
        for v in [at.x, at.y, at.z, self.clock, vel.x, vel.y, vel.z, life] {
            self.born.extend_from_slice(&v.to_le_bytes());
        }
        self.born.extend_from_slice(&moving::halves(paint));
        self.born.extend_from_slice(&size.to_le_bytes());
        self.born.extend_from_slice(&pair([fall, shape.code()[0]]));
    }

    /// Sparks that fly apart, more of them the better the picture is.
    pub fn burst(&mut self, dice: &mut Dice, at: Vec3, n: u32, speed: f32, size: f32, paint: Paint) {
        let (n, size) = match self.most {
            4080 => (n * 4, size * 0.66),
            2040 => (n * 2, size * 0.82),
            _ => (n, size),
        };
        for i in 0..n {
            let v = (dice.flat() + Vec3::Y * dice.range(0.1, 1.3)) * dice.range(0.4, 1.0) * speed;
            // A few stay behind as embers.
            let ember = i % 5 == 4;
            let (life, size) = (dice.range(0.3, 0.8) * if ember { 2.2 } else { 1.0 }, size * dice.range(0.5, 1.3) * if ember { 0.6 } else { 1.0 });
            self.mote(at, v, life, size, paint, if ember { 1.0 } else { 5.0 }, Shape::Glow);
        }
    }

    /// Takes back what was drawn in this frame.
    pub fn forget(&mut self) {
        self.bytes.clear();
        self.born.clear();
    }

    pub fn step(&mut self, dt: f32, quality: u8) {
        self.forget();
        self.clock += dt;
        let most = MOST[quality.min(3) as usize];
        if most != self.most {
            self.most = most;
            self.next = 0;
        }
    }

    /// Hands the new particles over to be drawn. They take the places of the oldest.
    pub fn send(&mut self) {
        let mut left = &self.born[..];
        while !left.is_empty() {
            let n = (left.len() / 48).min((self.most - self.next) as usize);
            let (now, later) = left.split_at(n * 48);
            moving::send(Sheet::Motes, self.next * 3, now);
            self.next = (self.next + n as u32) % self.most;
            left = later;
        }
        self.born.clear();
    }
}

fn pair(v: [f32; 2]) -> [u8; 4] {
    let [a, b] = v.map(|v| f16::from_f32(v).to_le_bytes());
    [a[0], a[1], b[0], b[1]]
}

/// A mesh with room for this many corners.
pub fn mesh_for(room: usize) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; room])
        .with_inserted_attribute(shapes::UV, VertexAttributeValues::Float16x2(vec![[f16::ZERO; 2]; room]))
        .with_inserted_attribute(shapes::UV_B, VertexAttributeValues::Float16x2(vec![[f16::ZERO; 2]; room]))
        .with_inserted_attribute(shapes::COLOR, VertexAttributeValues::Float16x4(vec![[f16::ZERO; 4]; room]))
}
