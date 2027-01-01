//! Surfaces, made when the game starts. They repeat without a seam.

use crate::shapes::Dice;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};
use std::f32::consts::TAU;

/// Random numbers at whole points, repeating after `n` of them in each direction.
struct Lattice {
    n: [i32; 2],
    v: Vec<f32>,
}

impl Lattice {
    fn new(n: i32, seed: u32) -> Self {
        Self::long(n, n, seed)
    }

    fn long(x: i32, y: i32, seed: u32) -> Self {
        let mut d = Dice(seed.wrapping_mul(2_654_435_761) | 1);
        d.unit();
        Lattice { n: [x, y], v: (0..x * y).map(|_| d.unit()).collect() }
    }

    fn get(&self, x: i32, y: i32) -> f32 {
        self.v[(y.rem_euclid(self.n[1]) * self.n[0] + x.rem_euclid(self.n[0])) as usize]
    }

    /// Smooth noise. `p` goes from 0 to 1 over the picture.
    fn at(&self, p: Vec2) -> f32 {
        let q = p * vec2(self.n[0] as f32, self.n[1] as f32);
        let (i, f) = (q.floor().as_ivec2(), q - q.floor());
        let u = f * f * (3.0 - 2.0 * f);
        let row = |y: i32| {
            let (a, b) = (self.get(i.x, y), self.get(i.x + 1, y));
            a + (b - a) * u.x
        };
        row(i.y) + (row(i.y + 1) - row(i.y)) * u.y
    }
}

/// Points strewn over a grid: gives the distances to the nearest and the second nearest, and a number of the nearest.
struct Cells(Lattice, Lattice);

impl Cells {
    fn new(n: i32, seed: u32) -> Self {
        Cells(Lattice::new(n, seed), Lattice::new(n, seed + 77))
    }

    fn at(&self, p: Vec2) -> (f32, f32, f32) {
        let q = p * self.0.n[0] as f32;
        let i = q.floor().as_ivec2();
        let mut out = (9.0, 9.0, 0.0);
        for y in i.y - 1..=i.y + 1 {
            for x in i.x - 1..=i.x + 1 {
                let (a, b) = (self.0.get(x, y), self.1.get(x, y));
                let d = q.distance(vec2(x as f32 + 0.15 + 0.7 * a, y as f32 + 0.15 + 0.7 * b));
                if d < out.0 {
                    out = (d, out.0, a);
                } else if d < out.1 {
                    out.1 = d;
                }
            }
        }
        out
    }
}

fn step(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

/// Adds the smaller copies of a picture behind it.
fn with_copies(mut level: Vec<[f32; 4]>, mut n: usize, out: &mut Vec<u8>) {
    loop {
        out.extend(level.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)));
        if n == 1 {
            return;
        }
        let half = n / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [level[y * n + x], level[y * n + x + 1], level[(y + 1) * n + x], level[(y + 1) * n + x + 1]];
                std::array::from_fn(|k| four.iter().map(|p| p[k]).sum::<f32>() / 4.0)
            })
            .collect();
        n = half;
    }
}

fn image(n: u32, layers: u32, data: Vec<u8>) -> Image {
    let size = Extent3d { width: n, height: n, depth_or_array_layers: layers };
    let mut out = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    out.texture_descriptor.mip_level_count = n.ilog2() + 1;
    out.data = Some(data);
    out.sampler = sampler();
    if layers > 1 {
        out.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    }
    out
}

/// One more than there are surfaces. WebGL takes six square layers for the sides of a cube and then shows nothing.
const LAYERS: u32 = 7;

/// A layer for each `Grain`: which way the surface leans, its height, and how much it shines.
pub fn details() -> Image {
    const N: usize = 256;
    let noise = [4, 9, 18, 40].map(|n| Lattice::new(n, n as u32));
    let rough = |p: Vec2| noise[1].at(p) * 0.45 + noise[2].at(p) * 0.3 + noise[3].at(p) * 0.25;
    let (plates, chips, bubbles, pores) = (Cells::new(5, 3), Cells::new(13, 8), Cells::new(9, 21), Cells::new(26, 34));
    let (hair, strands, threads) = (Lattice::long(64, 16, 5), Lattice::long(28, 4, 6), Lattice::long(64, 8, 9));
    // Height and shine at a point.
    let surface = |layer: u32, p: Vec2| -> (f32, f32) {
        let warp = vec2(noise[1].at(p), noise[1].at(p + 0.37)) - 0.5;
        match layer {
            // Short hair that lies in waves.
            0 => {
                let q = vec2(p.x + 0.05 * (p.y * TAU * 2.0).sin(), p.y);
                (hair.at(q) * 0.55 + noise[3].at(p) * 0.25 + noise[1].at(p) * 0.2, 0.15)
            }
            // Plates with cracks between them.
            1 => {
                let (a, b, tone) = plates.at(p + warp * 0.05);
                let (c, d, _) = chips.at(p + warp * 0.04);
                let crack = step(0.0, 0.13, b - a);
                (crack * (0.55 + 0.2 * tone) + 0.12 * step(0.0, 0.1, d - c) + 0.2 * rough(p), 0.25 + 0.2 * crack)
            }
            // Wet skin over bubbles.
            2 => {
                let (a, _, tone) = bubbles.at(p + warp * 0.06);
                ((1.0 - a * a * 1.3).max(0.0) * (0.6 + 0.3 * tone) + 0.15 * noise[3].at(p), 0.75)
            }
            // Folds that wind like a gut.
            3 => {
                let q = p + warp * 0.16;
                let fold = ((q.y * 7.0 + 0.5 * (q.x * TAU * 2.0).sin()) * TAU).sin() * 0.5 + 0.5;
                let (a, _, _) = pores.at(p);
                (fold.powf(0.6) * 0.75 + 0.2 * noise[2].at(p) - 0.18 * step(0.3, 0.05, a), 0.8)
            }
            // Strands of muscle.
            4 => {
                let q = vec2(p.x + warp.x * 0.05, p.y);
                let strand = (q.x * TAU * 14.0 + 2.0 * noise[0].at(p)).sin() * 0.5 + 0.5;
                (strand.sqrt() * 0.5 + strands.at(q) * 0.3 + threads.at(q) * 0.2, 0.55)
            }
            // Rough stone.
            _ => {
                let (a, b, _) = chips.at(p + warp * 0.08);
                (rough(p) * 0.8 + 0.2 * step(0.0, 0.25, b - a), 0.1)
            }
        }
    };
    let mut data = vec![];
    for layer in 0..LAYERS {
        let points: Vec<(f32, f32)> =
            (0..N * N).map(|i| surface(layer, vec2((i % N) as f32, (i / N) as f32) / N as f32)).collect();
        let h = |x: usize, y: usize| points[y % N * N + x % N].0;
        let level = (0..N * N)
            .map(|i| {
                let (x, y) = (i % N, i / N);
                let lean = vec2(h(x + N - 1, y) - h(x + 1, y), h(x, y + N - 1) - h(x, y + 1)) * 3.5;
                let lean = lean / (1.0 + lean.length_squared()).sqrt();
                [lean.x * 0.5 + 0.5, lean.y * 0.5 + 0.5, points[i].0, points[i].1]
            })
            .collect();
        with_copies(level, N, &mut data);
    }
    image(N as u32, LAYERS, data)
}

/// What lies in and on the ground: wide veins, thin veins, where it is wet, and soft clouds.
pub fn map() -> Image {
    const N: usize = 512;
    let noise = [3, 4, 5, 9, 11, 24].map(|n| Lattice::new(n, n as u32 + 200));
    let level = (0..N * N)
        .map(|i| {
            let p = vec2((i % N) as f32, (i / N) as f32) / N as f32;
            let warp = vec2(noise[2].at(p), noise[2].at(p + 0.43)) * 0.24;
            let wide = (noise[1].at(p + warp) - 0.5).abs();
            let thin = (noise[3].at(p + warp * 1.3) - 0.5).abs();
            let wet = noise[2].at(p) * 0.5 + noise[3].at(p) * 0.35 + noise[5].at(p) * 0.15;
            let cloud = noise[0].at(p + warp * 0.5) * 0.5 + noise[4].at(p + warp * 0.3) * 0.33 + noise[5].at(p) * 0.17;
            // Distances, which stay sharp when they are enlarged.
            [1.0 - wide * 5.0, 1.0 - thin * 5.0, wet, cloud]
        })
        .collect();
    let mut data = vec![];
    with_copies(level, N, &mut data);
    image(N as u32, 1, data)
}
