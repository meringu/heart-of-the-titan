//! Light, rings, bars and particles: flat shapes that are drawn over the scene in one go.

use crate::shapes::{self, Dice, Paint};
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
        }
    }
}

struct Mote {
    at: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    size: f32,
    paint: Paint,
    fall: f32,
    shape: Shape,
}

#[derive(Default)]
pub struct Sparks {
    at: Vec<[f32; 3]>,
    paint: Vec<[f16; 4]>,
    uv: Vec<[f16; 2]>,
    code: Vec<[f16; 2]>,
    motes: Vec<Mote>,
    pub right: Vec3,
    pub up: Vec3,
    pub eye: Vec3,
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
        let (paint, code) = (paint.map(f16::from_f32), shape.code().map(f16::from_f32));
        for uv in UV {
            self.at.push((at + right * uv[0] + up * uv[1]).into());
            self.uv.push(uv.map(f16::from_f32));
            self.code.push(code);
            self.paint.push(paint);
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

    #[allow(clippy::too_many_arguments)]
    pub fn mote(&mut self, at: Vec3, vel: Vec3, life: f32, size: f32, paint: Paint, fall: f32, shape: Shape) {
        if self.motes.len() < 500 {
            self.motes.push(Mote { at, vel, age: 0.0, life, size, paint, fall, shape });
        }
    }

    pub fn burst(&mut self, dice: &mut Dice, at: Vec3, n: u32, speed: f32, size: f32, paint: Paint) {
        for _ in 0..n {
            let v = (dice.flat() + Vec3::Y * dice.range(0.1, 1.3)) * dice.range(0.4, 1.0) * speed;
            let (life, size) = (dice.range(0.3, 0.8), size * dice.range(0.6, 1.3));
            self.mote(at, v, life, size, paint, 5.0, Shape::Glow);
        }
    }

    /// Takes back what was drawn in this frame.
    pub fn forget(&mut self) {
        self.at.clear();
        self.paint.clear();
        self.uv.clear();
        self.code.clear();
    }

    pub fn step(&mut self, dt: f32) {
        self.forget();
        for m in &mut self.motes {
            m.age += dt;
            m.vel.y -= m.fall * dt;
            m.vel *= 1.0 - (1.6 * dt).min(0.5);
            m.at += m.vel * dt;
            if m.at.y < 0.05 {
                m.at.y = 0.05;
                m.vel.y = 0.0;
            }
        }
        self.motes.retain(|m| m.age < m.life);
    }

    pub fn draw_motes(&mut self) {
        let motes = std::mem::take(&mut self.motes);
        for m in &motes {
            let t = m.age / m.life;
            let k = (1.0 - t) * (t * 12.0).min(1.0);
            let paint = m.paint.map(|c| c * k);
            if let Shape::Petal = m.shape {
                let a = m.age * 3.0 + m.life * 20.0;
                let (r, u) = (self.right * a.cos() + self.up * a.sin(), self.up * a.cos() - self.right * a.sin());
                self.quad(m.at, r * m.size * (a * 0.7).sin(), u * m.size, m.shape, paint);
            } else {
                self.facing(m.at, m.size, m.shape, paint);
            }
        }
        self.motes = motes;
    }

    pub fn mesh(&self) -> Mesh {
        let room = self.at.len().max(1).next_multiple_of(1536);
        let mut at = Vec::with_capacity(room);
        at.extend_from_slice(&self.at);
        at.resize(room, [0.0; 3]);
        let grow = |v: &[[f16; 2]]| {
            let mut out = Vec::with_capacity(room);
            out.extend_from_slice(v);
            out.resize(room, [f16::ZERO; 2]);
            VertexAttributeValues::Float16x2(out)
        };
        let mut paint = Vec::with_capacity(room);
        paint.extend_from_slice(&self.paint);
        paint.resize(room, [f16::ZERO; 4]);
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
            .with_inserted_attribute(shapes::UV, grow(&self.uv))
            .with_inserted_attribute(shapes::UV_B, grow(&self.code))
            .with_inserted_attribute(shapes::COLOR, VertexAttributeValues::Float16x4(paint))
    }
}
