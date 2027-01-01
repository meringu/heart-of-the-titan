//! What stands in rooms, helps the heroes or marks a door.

use crate::{catalog::SPIRIT_COLORS, creatures::*, library::Stage, shapes::*};
use bevy::{math::Affine3A, prelude::*};
use std::f32::consts::{PI, TAU};

/// What floats in a door and shows what is behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orb {
    /// A gift of this spirit, in the order of `SPIRITS`.
    Spirit(u8),
    Relic,
    Marrow,
    Life,
    Improve,
    Elite,
    Rest,
    Shop,
    Event,
    Boss,
    /// A hero's own art.
    Art,
    // What a room asks for beside the fight.
    Hold,
    Nests,
    Light,
    Hunt,
    Quiet,
    /// The fog hides what is behind.
    Hidden,
}

pub struct Props {
    grub: [Clay; 3],
    queen: [Clay; 2],
    lantern: [Clay; 2],
    bell: [Clay; 3],
    fire: [Clay; 2],
    merchant: [Clay; 4],
    shrines: Vec<Vec<Clay>>,
    nerve: [Clay; 2],
    /// The frame and both leaves for each world.
    doors: [[Clay; 3]; 4],
    /// The dark behind a door, and the light around it, which is white and takes the door's colour.
    gate: [Clay; 2],
    orbs: Vec<Clay>,
    bearer: [Clay; 3],
    /// What shows between the pieces of a plate.
    below: Clay,
    /// The pieces of a few plates, each with its middle.
    plates: [Vec<(Vec3, Clay)>; 4],
    walls: [Clay; 4],
    bush: [Clay; 2],
    doll: [Clay; 2],
    /// Her body with its arms, and a foot.
    climber: [Clay; 2],
    rope: [Clay; 2],
    omen: [Clay; 2],
    /// The place where a spirit waits, then each of them.
    spirits: Vec<Clay>,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            grub: grub(),
            queen: queen(),
            lantern: lantern(),
            bell: bell(),
            fire: fire(),
            merchant: merchant(),
            shrines: (0..32).map(|n| if n < 16 { shrine(n) } else { later_shrine(n) }).collect(),
            nerve: nerve(),
            doors: [0, 1, 2, 3].map(door),
            gate: gate(),
            orbs: (0..24).map(orb).collect(),
            bearer: bearer(),
            below: lathe(&[(0.01, 0.93), (0.03, 0.93)], 10, INK),
            plates: [1, 2, 3, 4].map(plate),
            walls: [1, 2, 3, 4].map(wall_stone),
            bush: bush(),
            doll: doll(),
            climber: walker(),
            rope: rope_end(),
            omen: omen(),
            spirits: waiting(),
        }
    }
}

const PLAIN: Paint = [0.0; 4];
const INK: Paint = rgb(0x241420);
const WOOD: Paint = rgb(0x8a5c40);
const STONE: Paint = rgb(0x9a90a0);
const MOSS: Paint = rgb(0x6aa84e);
const BONE: Paint = rgb(0xf6e8cc);
const GOLD: Paint = glow(0xf0b440, 0.35);
const FLAME: Paint = glow(0xff8a30, 2.0);
const LAMP: Paint = glow(0xffd070, 2.2);
const ACID: Paint = glow(0xb8ee3a, 1.1);
const WATER: Paint = glow(0x58c8ff, 0.7);

fn at(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_translation(vec3(x, y, z))
}
fn size(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_scale(vec3(x, y, z))
}
fn even(k: f32) -> Affine3A {
    Affine3A::from_scale(Vec3::splat(k))
}

/// `count` pieces put together, each made from its number.
fn many(count: usize, make: impl Fn(usize) -> Clay) -> Clay {
    (0..count).fold(Clay::default(), |c, n| c.and(make(n)))
}

/// A flat shape that faces +z with some thickness. Every edge must be visible from `centre`.
fn cut(edge: &[(f32, f32)], centre: (f32, f32), thick: f32, paint: Paint) -> Clay {
    let p = |(x, y): (f32, f32), z: f32| vec3(x, y, z * thick / 2.0);
    let mut out = Clay::default();
    for i in 0..edge.len() {
        let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
        // Round the way of a clock would face backwards.
        let (a, b) = if (a.0 - centre.0) * (b.1 - centre.1) - (a.1 - centre.1) * (b.0 - centre.0) > 0.0 { (a, b) } else { (b, a) };
        out.tri(p(centre, 1.6), p(a, 1.0), p(b, 1.0), paint);
        out.tri(p(centre, -1.6), p(b, -1.0), p(a, -1.0), shade(paint, 0.8));
        out.quad(p(a, -1.0), p(b, -1.0), p(b, 1.0), p(a, 1.0), shade(paint, 0.7));
    }
    out
}

/// A round surface on the ground.
fn pool(r: f32, h: f32, paint: Paint) -> Clay {
    lathe(&[(h - 0.03, r), (h, r)], 11, paint)
}

/// A ring of rough stones.
fn stones(count: usize, r: f32, big: f32, paint: Paint) -> Clay {
    many(count, |n| {
        let a = n as f32 / count as f32 * TAU;
        let k = big * [1.0, 0.8, 1.15][n % 3];
        ball(vec3(k, k * 0.75, k), 1, shade(paint, [1.0, 0.85, 1.12][n % 3])).rough(k * 0.12, n as u32 + 1).at(a.sin() * r, k * 0.45, a.cos() * r)
    })
}

fn heart_edge(k: f32) -> [(f32, f32); 12] {
    [
        (0.0, -0.42), (0.24, -0.16), (0.40, 0.06), (0.40, 0.24), (0.28, 0.36), (0.12, 0.35), (0.0, 0.22), (-0.12, 0.35), (-0.28, 0.36), (-0.40, 0.24), (-0.40, 0.06),
        (-0.24, -0.16),
    ]
    .map(|(x, y)| (x * k, y * k))
}

fn house(k: f32) -> Clay {
    let (wall, roof, beam) = (rgb(0xf0dcb4), rgb(0xb8503a), rgb(0x5a3a34));
    let mut out = block(vec3(1.0, 0.80, 0.84), wall).at(0.0, 0.40, 0.0);
    for (a, b, z) in [(-0.5, 0.5, 0.42), (0.5, -0.5, -0.42)] {
        out.tri(vec3(a, 0.80, z), vec3(b, 0.80, z), vec3(0.0, 1.30, z), wall);
    }
    for x in [0.66f32, -0.66] {
        let (a, b, c, d) = (vec3(x, 0.68, 0.54), vec3(x, 0.68, -0.54), vec3(0.0, 1.38, -0.54), vec3(0.0, 1.38, 0.54));
        out.quad(a, b, c, d, roof);
        out.quad(d, c, b, a, shade(roof, 0.6));
    }
    out.and(block(vec3(0.30, 0.52, 0.05), beam).at(-0.18, 0.27, 0.43))
        .and(ball(Vec3::splat(0.03), 0, GOLD).at(-0.08, 0.27, 0.47))
        .and(block(vec3(0.27, 0.27, 0.04), LAMP).at(0.24, 0.44, 0.43))
        .and(block(vec3(0.04, 0.29, 0.06), beam).at(0.24, 0.44, 0.43))
        .and(block(vec3(0.29, 0.04, 0.06), beam).at(0.24, 0.44, 0.43))
        .and(block(vec3(0.20, 0.50, 0.20), STONE).at(0.32, 1.22, -0.16))
        .put(even(k))
}

fn pack(paint: Paint) -> Clay {
    ball(vec3(0.26, 0.32, 0.19), 1, paint)
        .and(block(vec3(0.34, 0.14, 0.12), shade(paint, 0.75)).at(0.0, -0.06, 0.17))
        .and(ball(vec3(0.27, 0.12, 0.21), 1, shade(paint, 1.25)).at(0.0, 0.22, 0.02))
        .and(tube(&[(vec3(-0.30, 0.0, 0.0), 0.10), (vec3(0.30, 0.0, 0.0), 0.10)], 7, rgb(0xd8c49a)).at(0.0, 0.38, 0.0))
        .and(block(vec3(0.04, 0.24, 0.22), INK).at(0.14, 0.38, 0.0).both())
}

fn flame(k: f32) -> Clay {
    lathe(&[(0.0, 0.16), (0.16, 0.22), (0.38, 0.12), (0.68, 0.0)], 6, FLAME).and(lathe(&[(0.10, 0.0), (0.18, 0.235), (0.30, 0.14), (0.42, 0.0)], 5, LAMP)).put(even(k))
}

// ---- helpers ----

fn grub() -> [Clay; 3] {
    let (cream, rose) = (glow(0xfff0d0, 0.55), glow(0xf0a0e4, 0.6));
    let head = ball(vec3(0.19, 0.18, 0.17), 1, cream)
        .and(eyes(0.085, 0.03, 0.135, 0.042))
        .and(ball(vec3(0.035, 0.025, 0.02), 0, rose).at(0.13, -0.05, 0.11).both())
        .and(tube(&[(vec3(0.06, 0.14, 0.02), 0.012), (vec3(0.11, 0.27, 0.05), 0.010)], 3, rose).and(ball(Vec3::splat(0.04), 0, rose).at(0.11, 0.29, 0.05)).both());
    let part = ball(vec3(0.17, 0.15, 0.14), 0, cream);
    [head, part, ball(vec3(0.155, 0.14, 0.12), 0, rose)]
}

fn queen() -> [Clay; 2] {
    let (cream, rose) = (glow(0xfff0d0, 0.5), glow(0xf0a0e4, 0.6));
    let body = ball(vec3(0.27, 0.27, 0.25), 1, cream)
        .and(eyes(0.12, 0.03, 0.20, 0.06))
        .and(ball(vec3(0.05, 0.035, 0.03), 0, rose).at(0.19, -0.07, 0.16).both())
        .at(0.0, 0.78, 0.12)
        .and(ball(vec3(0.31, 0.28, 0.27), 1, rose).at(0.0, 0.48, 0.0))
        .and(ball(vec3(0.38, 0.29, 0.36), 1, cream).at(0.0, 0.27, -0.24))
        .and(ball(vec3(0.27, 0.20, 0.25), 1, rose).at(0.0, 0.20, -0.62))
        .and(lathe(&[(1.00, 0.15), (1.08, 0.17)], 7, GOLD).at(0.0, 0.0, 0.08))
        .and(many(5, |n| {
            let a = n as f32 / 5.0 * TAU;
            needle(vec3(a.sin() * 0.14, 1.06, a.cos() * 0.14 + 0.08), vec3(a.sin() * 0.05, 0.18, a.cos() * 0.05), 0.055, GOLD, GOLD)
        }));
    let wing = leaf(0.75, 0.34, -0.05, glow(0xffffff, 0.5));
    [body, wing]
}

fn lantern() -> [Clay; 2] {
    let post = tube(&[(vec3(0.0, 0.0, 0.0), 0.05), (vec3(0.03, 0.8, 0.0), 0.045), (vec3(0.02, 1.25, 0.05), 0.04), (vec3(0.02, 1.38, 0.24), 0.03), (vec3(0.02, 1.28, 0.36), 0.02)], 5, WOOD)
        .and(stones(4, 0.10, 0.10, STONE));
    [post, lamp_clay(LAMP).put(even(1.35))]
}

fn bell() -> [Clay; 3] {
    let leg = |x: f32, z: f32| tube(&[(vec3(x, 0.0, z), 0.05), (vec3(x * 0.88, 1.42, 0.0), 0.045)], 5, WOOD);
    let frame = leg(0.62, 0.28)
        .and(leg(0.62, -0.28))
        .both()
        .and(tube(&[(vec3(-0.68, 1.36, 0.0), 0.06), (vec3(0.68, 1.36, 0.0), 0.06)], 6, shade(WOOD, 0.8)));
    [
        frame,
        bell_clay(rgb(0xe09a3e), glow(0xffe08a, 1.4)).put(even(1.15)),
        bell_clay(rgb(0x565c70), glow(0xff7a3a, 2.0)).put(even(1.15)),
    ]
}

fn fire() -> [Clay; 2] {
    let base = stones(8, 0.40, 0.13, STONE)
        .and(pool(0.34, 0.04, rgb(0x3a2630)))
        .and(many(4, |n| {
            tube(&[(vec3(0.0, 0.06, 0.34), 0.055), (vec3(0.0, 0.30, 0.02), 0.045)], 5, shade(WOOD, [0.7, 0.9][n % 2])).turn(ry(n as f32 * TAU / 4.0 + 0.4))
        }))
        // Two blankets with pillows, a pack, and sticks to hang a pot from.
        .and(block(vec3(0.46, 0.09, 0.92), rgb(0x4f7fb8)).at(0.0, 0.05, 0.0).and(block(vec3(0.47, 0.10, 0.12), rgb(0xf0dcb4)).at(0.0, 0.055, 0.26)).and(ball(vec3(0.20, 0.08, 0.12), 1, BONE).at(0.0, 0.13, -0.34)).turn(ry(-0.5)).at(-0.86, 0.0, 0.10))
        .and(block(vec3(0.46, 0.09, 0.86), rgb(0xc8584a)).at(0.0, 0.05, 0.0).and(ball(vec3(0.20, 0.08, 0.12), 1, BONE).at(0.0, 0.13, -0.32)).turn(ry(0.7)).at(0.72, 0.0, 0.52))
        .and(pack(rgb(0x7a8f4a)).turn(ry(-0.6)).at(0.68, 0.30, -0.52))
        .and(tube(&[(vec3(-0.45, 0.0, -0.34), 0.03), (vec3(-0.05, 0.86, -0.06), 0.03)], 4, WOOD))
        .and(tube(&[(vec3(0.42, 0.0, -0.40), 0.03), (vec3(0.02, 0.90, -0.04), 0.03)], 4, WOOD));
    [base, flame(0.85)]
}

/// A snail that carries its shop where others have a shell.
fn merchant() -> [Clay; 4] {
    let (skin, belly, cream, red) = (rgb(0xe0a860), rgb(0xf6dca4), rgb(0xfff0d4), rgb(0xd0504a));
    let mut body = tube(
        &[(vec3(0.0, 0.10, -1.10), 0.04), (vec3(0.0, 0.17, -0.70), 0.22), (vec3(0.0, 0.20, 0.0), 0.32), (vec3(0.0, 0.24, 0.55), 0.28), (vec3(0.0, 0.52, 0.86), 0.22)],
        8,
        skin,
    )
    .and(lathe(&[(0.0, 0.46), (0.07, 0.40)], 10, belly).put(size(1.0, 1.0, 2.0)).at(0.0, 0.0, -0.10));
    // The stall: a crate, a counter and a striped roof on posts.
    body = body
        .and(block(vec3(1.10, 0.52, 0.82), WOOD).at(0.0, 0.66, -0.22))
        .and(many(3, |n| block(vec3(1.12, 0.04, 0.84), shade(WOOD, 0.65)).at(0.0, 0.50 + 0.16 * n as f32, -0.22)))
        .and(block(vec3(1.26, 0.07, 1.16), shade(WOOD, 1.25)).at(0.0, 0.94, -0.12))
        .and(many(4, |n| {
            let (x, z) = ([-0.55, 0.55][n % 2], [-0.62, -0.06][n / 2]);
            lathe(&[(0.94, 0.035), (1.60, 0.035)], 4, shade(WOOD, 0.8)).at(x, 0.0, z)
        }));
    let roof = many(6, |n| {
        let x = (n as f32 - 2.5) * 0.235;
        let c = if n % 2 == 0 { red } else { cream };
        let mut strip = Clay::default();
        let (l, r) = (x - 0.1175, x + 0.1175);
        for (za, ya, zb, yb) in [(0.02f32, 1.56f32, -0.40f32, 1.80f32), (-0.40, 1.80, -0.90, 1.56)] {
            let q = [vec3(l, ya, za), vec3(r, ya, za), vec3(r, yb, zb), vec3(l, yb, zb)];
            strip.quad(q[0], q[1], q[2], q[3], c);
            strip.quad(q[3], q[2], q[1], q[0], shade(c, 0.6));
        }
        strip.and(sheet(&[vec3(x, 1.38, 0.03), vec3(r, 1.46, 0.025), vec3(r, 1.56, 0.02), vec3(l, 1.56, 0.02), vec3(l, 1.46, 0.025)], shade(c, 0.9)))
    });
    // Things for sale.
    let goods = ball(vec3(0.12, 0.14, 0.12), 1, glow(0x5ad0ff, 0.9))
        .and(lathe(&[(0.12, 0.04), (0.22, 0.05)], 5, BONE))
        .at(-0.42, 1.11, 0.26)
        .and(ball(vec3(0.12, 0.14, 0.12), 1, glow(0xff6a8a, 0.9)).and(lathe(&[(0.12, 0.04), (0.22, 0.05)], 5, BONE)).at(-0.14, 1.11, 0.32))
        .and(lathe(&[(0.0, 0.10), (0.05, 0.11), (0.09, 0.04), (0.22, 0.04), (0.30, 0.13), (0.38, 0.14)], 7, GOLD).at(0.15, 0.98, 0.26))
        .and(ball(Vec3::splat(0.12), 0, glow(0xb48aff, 1.0)).at(0.44, 1.10, 0.28))
        .and(tube(&[(vec3(-0.5, 0.0, 0.0), 0.10), (vec3(0.5, 0.0, 0.0), 0.10)], 7, rgb(0x4f8a8a)).at(0.0, 1.06, -0.48));
    let head = ball(vec3(0.27, 0.24, 0.25), 1, skin)
        .and(ball(vec3(0.20, 0.12, 0.10), 1, belly).at(0.0, -0.07, 0.18))
        // A smile.
        .and(tube(&[(vec3(-0.09, -0.05, 0.275), 0.012), (vec3(0.0, -0.09, 0.29), 0.018), (vec3(0.09, -0.05, 0.275), 0.012)], 3, INK))
        // A hat with a feather.
        .and(lathe(&[(0.18, 0.24), (0.21, 0.23), (0.23, 0.15), (0.38, 0.12), (0.40, 0.0)], 8, rgb(0x4f5aa8)).turn(rx(-0.15)))
        .and(leaf(0.36, 0.13, -0.05, red).turn(rx(-1.0)).turn(ry(2.4)).at(0.10, 0.26, -0.02));
    let stalk = tube(&[(Vec3::ZERO, 0.055), (vec3(0.05, 0.26, 0.08), 0.045)], 5, skin)
        .and(ball(Vec3::splat(0.11), 1, cream).at(0.06, 0.33, 0.10))
        .and(ball(vec3(0.06, 0.07, 0.04), 1, INK).at(0.06, 0.35, 0.185))
        .and(ball(Vec3::splat(0.022), 0, glow(0xffffff, 1.0)).at(0.08, 0.385, 0.215));
    [body.and(roof).and(goods), head, stalk, lamp_clay(LAMP)]
}

fn nerve() -> [Clay; 2] {
    let pink = glow(0xff9ae0, 1.0);
    let points: Vec<_> = (0..=30)
        .map(|n| {
            let a = n as f32 / 30.0 * TAU;
            let r = 0.30 + 0.13 * (3.0 * a).cos();
            (vec3((2.0 * a).sin() * r, (3.0 * a).sin() * 0.22, (2.0 * a).cos() * r), 0.095)
        })
        .collect();
    let knot = tube(&points, 5, pink).and(ball(Vec3::splat(0.17), 1, glow(0xfff0fa, 2.0)));
    let strands = many(5, |n| {
        let k = n as f32;
        tube(
            &[(vec3(0.0, 0.62, 0.18), 0.06), (vec3(0.0, 0.40, 0.50), 0.055), (vec3(0.06, 0.12, 0.72), 0.07), (vec3(-0.04, 0.02, 1.05), 0.02)],
            5,
            rgb([0xb05a9a, 0x8a4a8c][n % 2]),
        )
        .turn(ry(k / 5.0 * TAU + 0.3))
    });
    [knot, strands]
}

// ---- doors ----

/// Points along an arch from the left foot to the right one.
fn arch(wide: f32, high: f32, steps: usize) -> Vec<Vec3> {
    let straight = high - wide;
    let mut out = vec![vec3(-wide, 0.0, 0.0), vec3(-wide, straight * 0.5, 0.0)];
    out.extend((0..=steps).map(|n| {
        let a = PI * (1.0 - n as f32 / steps as f32);
        vec3(a.cos() * wide, straight + a.sin() * wide, 0.0)
    }));
    out.extend([vec3(wide, straight * 0.5, 0.0), vec3(wide, 0.0, 0.0)]);
    out
}

const HINGE: f32 = 0.84;

/// The frame, the right leaf and the left leaf.
fn door(world: usize) -> [Clay; 3] {
    let rope = |wide: f32, high: f32, z: f32, r: f32, paint: Paint| {
        let points: Vec<_> = arch(wide, high, 6).into_iter().map(|p| (p + Vec3::Z * z, r)).collect();
        tube(&points, 6, paint)
    };
    let (frame, skin) = match world {
        0 => {
            let points = arch(1.08, 2.50, 5);
            let blocks = points.windows(2).enumerate().fold(Clay::default(), |c, (n, w)| {
                let d = w[1] - w[0];
                let turn = Quat::from_rotation_arc(Vec3::Y, d.normalize());
                let big = block(vec3([0.40, 0.46][n % 2], d.length() * 1.04, [0.56, 0.48][n % 2]), shade(STONE, [1.0, 0.85, 1.12][n % 3])).rough(0.035, n as u32 + 3);
                c.and(big.put(bone((w[0] + w[1]) / 2.0, turn)))
            });
            (blocks.top(MOSS, 0.55), rgb(0x6a5a6a))
        }
        1 => {
            let ribs = rope(1.02, 2.44, 0.18, 0.10, BONE).and(rope(1.12, 2.58, 0.0, 0.13, rgb(0xf0c8d8))).and(rope(1.02, 2.44, -0.18, 0.10, BONE));
            let spines = many(5, |n| {
                let a = PI * (0.18 + 0.16 * n as f32);
                needle(vec3(a.cos() * 1.12, 1.46 + a.sin() * 1.12, 0.0), vec3(a.cos(), a.sin(), 0.0) * 0.34, 0.10, rgb(0xf0c8d8), BONE)
            });
            (ribs.and(spines), rgb(0xc08aae))
        }
        2 => {
            let lips = rope(1.12, 2.54, 0.0, 0.21, rgb(0xa8486a)).and(rope(0.96, 2.36, 0.14, 0.10, rgb(0xe08a9a)));
            let teeth = many(7, |n| {
                let a = PI * (0.08 + 0.14 * n as f32);
                needle(vec3(a.cos() * 0.98, 1.40 + a.sin() * 0.96, 0.12), vec3(a.cos(), a.sin(), -0.1) * -0.28, 0.09, BONE, BONE)
            });
            (lips.and(teeth), rgb(0x7a3450))
        }
        _ => {
            let muscle = rope(1.02, 2.44, 0.12, 0.12, rgb(0xd8505a)).and(rope(1.14, 2.58, 0.0, 0.16, rgb(0x8a2a50))).and(rope(1.02, 2.44, -0.14, 0.11, rgb(0xb83a4c)));
            let studs = many(9, |n| {
                let p = arch(1.14, 2.58, 6)[n + 1];
                lathe(&[(-0.10, 0.0), (0.0, 0.10), (0.10, 0.0)], 4, glow(0xffb060, 1.4)).at(p.x, p.y + 0.06, p.z + 0.16)
            });
            (muscle.and(studs), rgb(0x6a1c34))
        }
    };
    let leaf = |side: f32| {
        // Measured from the hinge towards the middle.
        let edge: Vec<Vec3> = [(0.45, 0.8), (0.0, 0.02), (HINGE, 0.02), (HINGE, 0.7), (HINGE, 1.5), (HINGE, 2.30), (0.40, 2.14), (0.10, 1.76), (0.0, 1.30), (0.0, 0.02)]
            .into_iter()
            .map(|(x, y)| vec3(-side * x, y, if x == 0.45 { 0.10 } else { 0.0 }))
            .collect();
        let vein = |a: (f32, f32), b: (f32, f32)| tube(&[(vec3(-side * a.0, a.1, 0.05), 0.05), (vec3(-side * b.0, b.1, 0.09), 0.02)], 4, shade(skin, 1.5));
        sheet(&edge, skin).and(vein((0.02, 0.5), (0.74, 0.8))).and(vein((0.05, 1.1), (0.74, 1.3))).and(vein((0.05, 0.2), (0.7, 0.3)))
    };
    [frame, leaf(1.0), leaf(-1.0)]
}

fn gate() -> [Clay; 2] {
    let inside = arch(0.90, 2.32, 6);
    let mut dark = Clay::default();
    for w in inside.windows(2) {
        dark.tri(vec3(0.0, 1.1, 0.0), w[1], w[0], rgb(0x140a18));
    }
    dark.tri(vec3(0.0, 1.1, 0.0), inside[0], inside[inside.len() - 1], rgb(0x140a18));
    let rim: Vec<_> = inside.iter().map(|p| (*p, 0.045)).collect();
    [dark, tube(&rim, 5, glow(0xffffff, 1.6))]
}

// ---- signs in doors ----

fn skull(paint: Paint, horn: f32) -> Clay {
    ball(vec3(0.27, 0.25, 0.22), 1, paint)
        .at(0.0, 0.05, 0.0)
        .and(block(vec3(0.27, 0.17, 0.20), paint).at(0.0, -0.20, 0.05))
        .and(many(3, |n| block(vec3(0.03, 0.10, 0.02), INK).at(0.08 * (n as f32 - 1.0), -0.25, 0.16)))
        .and(ball(vec3(0.085, 0.09, 0.05), 0, INK).at(0.115, 0.02, 0.19).both())
        .and(ball(Vec3::splat(0.045), 0, glow(0xff5a20, 2.6)).at(0.115, 0.02, 0.235).both())
        .and(tube(&[(vec3(0.20, 0.14, 0.0), 0.08), (vec3(0.20 + 0.20 * horn, 0.22, 0.0), 0.06), (vec3(0.20 + 0.24 * horn, 0.28 + 0.22 * horn, 0.0), 0.01)], 5, shade(paint, 0.8)).both())
}

/// 0 to 7 are the spirits, then the rest of `Orb` in order.
fn orb(n: usize) -> Clay {
    let c = |k: f32| glow(SPIRIT_COLORS[n.min(7)], k);
    match n {
        0 => lathe(&[(-0.36, 0.0), (-0.24, 0.20), (-0.06, 0.25), (0.14, 0.15), (0.42, 0.0)], 7, c(1.3))
            .and(lathe(&[(-0.10, 0.0), (0.0, 0.11), (0.26, 0.0)], 5, c(1.3)).at(0.20, -0.10, 0.04).both())
            .and(ball(vec3(0.12, 0.16, 0.10), 0, glow(0xfff0a0, 1.8)).at(0.0, -0.10, 0.18)),
        1 => many(6, |k| {
            let arm = block(vec3(0.085, 0.40, 0.09), c(0.8)).at(0.0, 0.20, 0.0).and(block(vec3(0.06, 0.18, 0.08), c(1.2)).at(0.0, 0.09, 0.0).turn(rz(-0.9)).at(0.0, 0.20, 0.0).both());
            arm.turn(rz(k as f32 * TAU / 6.0))
        })
        .and(ball(Vec3::splat(0.10), 0, glow(0xffffff, 1.0))),
        2 => cut(&[(0.16, 0.42), (-0.24, -0.04), (-0.03, -0.06), (-0.12, -0.44), (0.26, 0.08), (0.05, 0.10)], (0.0, 0.02), 0.16, c(1.0)),
        3 => lathe(&[(-0.02, 0.10), (-0.04, 0.36), (0.08, 0.34), (0.24, 0.20), (0.30, 0.0)], 9, c(0.6))
            .and(lathe(&[(-0.38, 0.13), (-0.10, 0.09), (0.0, 0.11)], 7, BONE))
            .and(many(5, |k| {
                let a = k as f32 / 5.0 * TAU;
                ball(vec3(0.07, 0.04, 0.07), 0, glow(0xf4ffc0, 0.9)).at(a.sin() * 0.22, 0.19, a.cos() * 0.22)
            })),
        4 => tube(&[(vec3(0.0, -0.24, 0.0), 0.10), (vec3(0.0, 0.0, 0.0), 0.075), (vec3(0.0, 0.24, 0.0), 0.10)], 7, c(0.5))
            .and(ball(Vec3::splat(0.13), 1, c(0.5)).at(0.10, 0.28, 0.0).both())
            .and(ball(Vec3::splat(0.13), 1, c(0.5)).at(0.10, -0.28, 0.0).both())
            .turn(rz(-0.7)),
        5 => lathe(&[(-0.34, 0.0), (-0.28, 0.16), (-0.12, 0.27), (0.04, 0.22), (0.22, 0.10), (0.42, 0.0)], 8, c(0.9))
            .and(ball(vec3(0.05, 0.09, 0.03), 0, glow(0xffffff, 1.0)).at(-0.10, -0.02, 0.22)),
        6 => many(4, |k| {
            let a = k as f32 * 0.62 - 0.9;
            ball(vec3(0.17, 0.16, 0.16) * (1.0 - 0.10 * k as f32), 1, if k % 2 == 0 { c(0.6) } else { glow(0xffd8f4, 0.6) }).at(a.sin() * -0.32, -0.12 + (1.0 - a.cos()) * 0.55, 0.05 - 0.05 * k as f32)
        })
        .and(eyes(0.07, 0.04, 0.13, 0.04).at(0.25, 0.10, 0.06)),
        7 => {
            let points: Vec<_> = (0..=10)
                .map(|k| {
                    let a = 0.9 + k as f32 / 10.0 * 4.5;
                    (vec3(a.sin() * -0.30, a.cos() * 0.30, 0.0), 0.012 + 0.125 * (k as f32 / 10.0 * PI).sin())
                })
                .collect();
            tube(&points, 6, c(1.0)).and(bell_clay(c(0.7), glow(0xf0e8ff, 1.2)).put(even(0.42)).at(0.06, 0.16, 0.0))
        }
        // Relic: a pendant.
        8 => hoop(0.27, 0.05, 0.05, 12, GOLD)
            .turn(rx(PI / 2.0))
            .and(lathe(&[(-0.20, 0.0), (0.0, 0.17), (0.12, 0.12), (0.13, 0.0)], 6, glow(0x6af0e0, 1.1)))
            .and(many(4, |k| lathe(&[(0.28, 0.06), (0.40, 0.0)], 4, GOLD).turn(rz(k as f32 * TAU / 4.0 + PI / 4.0)))),
        // Marrow: coins.
        9 => many(3, |k| {
            let coin = lathe(&[(-0.04, 0.22), (0.04, 0.22)], 10, glow(0xf0d8a0, 0.4)).and(lathe(&[(-0.055, 0.13), (0.055, 0.13)], 8, GOLD));
            coin.turn(rx(PI / 2.0 - 0.2)).at([-0.17, 0.17, 0.0][k], [-0.14, -0.14, 0.16][k], [0.0, 0.03, 0.06][k])
        }),
        // Life: a green heart.
        10 => cut(&heart_edge(0.95), (0.0, 0.05), 0.20, glow(0x6ae080, 0.8)),
        // Improve: two arrows up.
        11 => {
            let arrow = cut(&[(0.0, 0.24), (0.34, -0.08), (0.34, -0.24), (0.0, 0.06), (-0.34, -0.24), (-0.34, -0.08)], (0.0, 0.14), 0.13, glow(0xfff0b0, 0.9));
            arrow.clone().at(0.0, 0.18, 0.0).and(arrow.at(0.0, -0.16, 0.0))
        }
        12 => skull(rgb(0xf4d8b8), 1.0),
        13 => flame(0.85).at(0.0, -0.16, 0.0).and(many(3, |k| tube(&[(vec3(0.0, -0.30, 0.26), 0.06), (vec3(0.0, -0.12, -0.06), 0.05)], 5, WOOD).turn(ry(k as f32 * TAU / 3.0)))),
        // Shop: a full purse.
        14 => lathe(&[(-0.34, 0.16), (-0.26, 0.29), (-0.06, 0.31), (0.12, 0.15), (0.16, 0.12), (0.30, 0.20)], 8, rgb(0xb8703a))
            .and(lathe(&[(0.09, 0.165), (0.16, 0.155)], 8, GOLD))
            .and(lathe(&[(-0.03, 0.15), (0.03, 0.15)], 9, GOLD).turn(rx(PI / 2.0 - 0.15)).at(0.0, -0.10, 0.29)),
        // Event: something unknown.
        15 => tube(
            &[(vec3(-0.20, 0.16, 0.0), 0.06), (vec3(-0.14, 0.33, 0.0), 0.075), (vec3(0.03, 0.39, 0.0), 0.08), (vec3(0.19, 0.28, 0.0), 0.08), (vec3(0.17, 0.11, 0.0), 0.08), (vec3(0.02, 0.0, 0.0), 0.075), (vec3(0.0, -0.14, 0.0), 0.06)],
            6,
            glow(0xc0b0ff, 1.0),
        )
        .and(ball(Vec3::splat(0.10), 1, glow(0xe8e0ff, 1.3)).at(0.0, -0.31, 0.0)),
        // Art: a hand print in a ring of light.
        17 => {
            let c = glow(0x3ce8d0, 1.0);
            let finger = |x: f32, y: f32, long: f32, a: f32| {
                lathe(&[(0.0, 0.055), (long * 0.8, 0.065), (long, 0.02)], 6, c).put(size(1.0, 1.0, 0.8)).turn(rz(a)).at(x, y, 0.0)
            };
            cut(&[(-0.17, -0.02), (-0.15, -0.26), (-0.06, -0.36), (0.10, -0.36), (0.18, -0.24), (0.18, -0.02), (0.0, 0.04)], (0.0, -0.16), 0.11, c)
                .and(finger(-0.14, -0.04, 0.30, 0.22))
                .and(finger(-0.045, 0.0, 0.38, 0.06))
                .and(finger(0.055, 0.0, 0.36, -0.08))
                .and(finger(0.145, -0.04, 0.27, -0.26))
                .and(finger(-0.13, -0.20, 0.26, 1.05))
                .and(many(3, |k| lathe(&[(-0.05, 0.0), (0.0, 0.05), (0.05, 0.0)], 4, glow(0xffffff, 1.2)).at([-0.34, 0.36, 0.30][k], [0.26, 0.20, -0.22][k], 0.0)))
        }
        // Hold: a flag in a circle.
        18 => hoop(0.36, 0.05, 0.07, 14, GOLD)
            .put(size(1.0, 1.0, 0.75))
            .at(0.0, -0.28, 0.0)
            .and(tube(&[(vec3(-0.10, -0.30, 0.0), 0.04), (vec3(-0.10, 0.42, 0.0), 0.035)], 6, BONE))
            .and(cut(&[(-0.08, 0.42), (0.36, 0.25), (-0.08, 0.06)], (0.05, 0.24), 0.07, glow(0xffc840, 0.8))),
        // Nests: a hot hole between sticks.
        19 => lathe(&[(-0.24, 0.20), (-0.10, 0.33), (0.06, 0.32), (0.07, 0.21)], 9, rgb(0x9a6238))
            .and(lathe(&[(0.04, 0.22), (0.085, 0.20)], 9, FLAME))
            .and(many(10, |k| {
                let a = k as f32 * 2.4;
                let (at, along) = (vec3(a.sin() * 0.33, -0.12 + 0.17 * (k % 3) as f32 * 0.6, a.cos() * 0.33), vec3(a.cos(), 0.35 - 0.7 * (k % 2) as f32, -a.sin()) * 0.20);
                tube(&[(at - along, 0.035), (at + along, 0.015)], 3, rgb(0xf0cc70))
            }))
            .turn(rx(0.35)),
        // Light: a lantern to walk with.
        20 => lamp_clay(LAMP).put(even(1.55)).at(0.0, 0.42, 0.0).and(hoop(0.10, 0.025, 0.03, 8, GOLD).turn(rx(PI / 2.0)).at(0.0, 0.46, 0.0)),
        // Hunt: a sight.
        21 => hoop(0.29, 0.05, 0.06, 14, BONE)
            .turn(rx(PI / 2.0))
            .and(many(4, |k| lathe(&[(0.17, 0.0), (0.42, 0.075)], 4, BONE).turn(rz(k as f32 * TAU / 4.0))))
            .and(ball(Vec3::splat(0.11), 1, FLAME)),
        // Quiet: a closed eye.
        22 => {
            let lid = |k: f32| vec3((k - 0.5) * 0.80, 0.10 - 0.26 * (k * PI).sin(), 0.0);
            let c = glow(0xa8b8ff, 1.0);
            tube(&[(lid(0.0), 0.03), (lid(0.2), 0.06), (lid(0.5), 0.07), (lid(0.8), 0.06), (lid(1.0), 0.03)], 6, c).and(many(5, |k| {
                let k = 0.1 + 0.2 * k as f32;
                needle(lid(k), vec3((k - 0.5) * 0.35, -0.22, 0.0), 0.045, c, c)
            }))
        }
        // Hidden: the sign of the unknown in fog.
        23 => orb(15).and(many(5, |k| {
            let (x, y, r) = [(-0.30, -0.24, 0.16), (0.28, -0.26, 0.17), (-0.04, -0.36, 0.17), (0.36, 0.02, 0.10), (-0.38, 0.02, 0.09)][k];
            ball(vec3(r * 1.2, r * 0.85, r), 1, rgb(0xb8b4c8)).at(x, y, 0.06)
        })),
        _ => skull(glow(0xe03a3a, 0.35), 1.35)
            .and(many(5, |k| {
                let x = k as f32 * 0.11 - 0.22;
                needle(vec3(x, 0.24 - x * x, 0.02), vec3(x * 0.6, 0.26 - x.abs() * 0.3, 0.0), 0.06, GOLD, GOLD)
            }))
            .put(even(1.12)),
    }
}

// ---- event places ----

/// One of the two spirits that argue: of fire, and of night.
fn spirit(first: bool) -> Clay {
    let (paint, tail) = if first { (glow(0xff9a4a, 0.7), glow(0xffd880, 1.6)) } else { (glow(0x9d8cff, 0.7), glow(0xd8f0ff, 1.6)) };
    lathe(&[(-0.62, 0.0), (-0.40, 0.12), (-0.15, 0.27), (0.08, 0.32), (0.26, 0.22), (0.36, 0.0)], 8, paint)
        .and(needle(vec3(0.0, 0.26, -0.05), vec3(0.0, 0.34, -0.20), 0.13, paint, tail))
        .and(ball(Vec3::splat(0.08), 0, tail).at(0.36, -0.05, 0.10).both())
        .and(eyes(0.12, 0.06, 0.27, 0.06))
}

/// The hand of whoever takes the toll.
fn toll_hand() -> Clay {
    let skin = rgb(0x8ac0a0);
    tube(&[(vec3(0.0, -0.10, 0.0), 0.13), (vec3(0.0, 0.42, 0.0), 0.11)], 7, skin)
        .and(ball(vec3(0.21, 0.09, 0.20), 1, skin).turn(rx(0.5)).at(0.0, 0.50, 0.03))
        .and(many(4, |n| {
            let k = n as f32 - 1.5;
            tube(&[(vec3(k * 0.10, 0.52, 0.10), 0.05), (vec3(k * 0.15, 0.54, 0.30), 0.045), (vec3(k * 0.15, 0.66, 0.38), 0.03)], 5, skin)
        }))
        .and(tube(&[(vec3(0.16, 0.50, 0.0), 0.05), (vec3(0.32, 0.60, 0.08), 0.035)], 5, skin))
}

/// The climber whose lamp broke. Her hips are at the origin.
fn climber(sits: bool) -> Clay {
    let dark = rgb(0x4a4460);
    let leg = if sits {
        tube(&[(vec3(0.12, 0.04, 0.0), 0.11), (vec3(0.13, 0.05, 0.34), 0.10), (vec3(0.13, -0.32, 0.38), 0.075)], 6, dark).and(ball(vec3(0.09, 0.07, 0.14), 0, rgb(0x5a3a34)).at(0.13, -0.38, 0.43))
    } else {
        tube(&[(vec3(0.12, 0.04, 0.0), 0.11), (vec3(0.13, -0.36, 0.0), 0.08)], 6, dark).and(ball(vec3(0.09, 0.07, 0.14), 0, rgb(0x5a3a34)).at(0.13, -0.38, 0.04))
    };
    climber_body().and(leg.both())
}

fn climber_body() -> Clay {
    let (coat, scarf, skin, hair) = (rgb(0xf0b040), rgb(0x2f8f98), rgb(0xe8b088), rgb(0x7a3a2c));
    lathe(&[(-0.06, 0.24), (0.06, 0.25), (0.34, 0.20), (0.50, 0.13)], 8, coat)
        .and(lathe(&[(0.44, 0.17), (0.50, 0.19), (0.57, 0.15)], 8, scarf))
        .and(ball(vec3(0.19, 0.19, 0.18), 1, skin).at(0.0, 0.70, 0.03))
        .and(eyes(0.075, 0.70, 0.185, 0.035))
        .and(ball(vec3(0.215, 0.19, 0.19), 1, hair).at(0.0, 0.77, -0.045))
        .and(tube(&[(vec3(0.0, 0.76, -0.20), 0.08), (vec3(0.08, 0.50, -0.27), 0.075), (vec3(0.12, 0.26, -0.27), 0.03)], 6, hair))
}

/// The climber on her way: her feet are apart, because they walk.
fn walker() -> [Clay; 2] {
    let coat = rgb(0xf0b040);
    let arm = tube(&[(vec3(0.15, 0.42, 0.0), 0.075), (vec3(0.27, 0.24, 0.05), 0.06), (vec3(0.24, 0.10, 0.14), 0.05)], 5, coat).both();
    let body = climber_body().and(arm).and(pack(rgb(0xc8584a)).put(even(0.62)).turn(ry(PI)).at(0.0, 0.28, -0.30));
    [body.at(0.0, 0.44, 0.0), tube(&[(vec3(0.0, 0.42, 0.0), 0.10), (vec3(0.0, 0.10, 0.0), 0.08)], 6, rgb(0x4a4460)).and(ball(vec3(0.09, 0.07, 0.14), 0, rgb(0x5a3a34)).at(0.0, 0.06, 0.04))]
}

/// The end of the well's rope, and the broken shell under it.
fn rope_end() -> [Clay; 2] {
    let (strand, shell) = (rgb(0xe8cc8a), rgb(0xc4b49c));
    let line = lathe(&[(0.62, 0.05), (9.0, 0.05)], 6, strand)
        .and(many(14, |n| lathe(&[(-0.03, 0.062), (0.03, 0.062)], 6, shade(strand, 0.72)).at(0.0, 0.95 + 0.58 * n as f32, 0.0)))
        // The loop that the hero sat in.
        .and(hoop(0.27, 0.05, 0.05, 11, strand).turn(rx(PI / 2.0)).at(0.0, 0.36, 0.0));
    let heap = many(13, |n| {
        let (a, k) = (n as f32 * 2.399_963, (n as f32 / 13.0).sqrt());
        let big = [0.46, 0.36, 0.52, 0.30][n % 4];
        let piece = lathe(&[(-0.06, big), (0.05, big * 0.94), (0.08, big * 0.5)], 5, shade(shell, [1.0, 0.84, 1.10][n % 3])).and(lathe(&[(-0.02, big * 1.01), (0.02, big)], 5, shade(shell, 0.62))).rough(0.03, n as u32 + 2);
        piece.turn(rx(0.35 + 0.35 * (n as f32 * 1.7).sin()) * rz(0.4 * (n as f32 * 2.9).cos())).turn(ry(a)).at(a.sin() * k * 0.98, 0.24 * (1.0 - k) + 0.10, a.cos() * k * 0.80)
    });
    [heap.and(stones(6, 1.12, 0.09, rgb(0x9a6a44))), line]
}

/// A standing stone with an eye cut into it.
fn omen() -> [Clay; 2] {
    let stone = rgb(0x8a8298);
    let slab = lathe(&[(-0.05, 0.62), (0.30, 0.60), (1.30, 0.50), (1.75, 0.34), (1.92, 0.10)], 7, stone).put(size(1.0, 1.0, 0.52)).rough(0.05, 12).top(MOSS, 0.62);
    let line = |points: &[(f32, f32)], r: f32, paint: Paint| tube(&points.iter().map(|(x, y)| (vec3(*x, *y, 0.0), r)).collect::<Vec<_>>(), 4, paint);
    // Dark cuts, with a faint light in them.
    let light = glow(0xffb040, 0.9);
    let lids = [(-0.36, 0.0), (-0.20, 0.17), (0.0, 0.23), (0.20, 0.17), (0.36, 0.0)];
    let low = lids.map(|(x, y)| (x, -y * 0.8));
    let eye = line(&lids, 0.036, light).and(line(&low, 0.036, light)).and(hoop(0.125, 0.034, 0.034, 10, light).turn(rx(PI / 2.0))).and(ball(vec3(0.05, 0.09, 0.03), 0, light));
    let rays = many(5, |n| line(&[(0.0, 0.30), (0.0, 0.42)], 0.024, light).turn(rz((n as f32 - 2.0) * 0.42)));
    let marks = many(3, |n| line(&[(-0.20 + 0.03 * n as f32, -0.36 - 0.13 * n as f32), (0.20 - 0.03 * n as f32, -0.36 - 0.13 * n as f32)], 0.018, rgb(0x3a3044)));
    let back = lathe(&[(0.0, 0.42), (0.02, 0.40)], 12, rgb(0x5a5068)).turn(rx(PI / 2.0)).put(size(1.0, 0.72, 1.0)).at(0.0, 0.0, -0.02);
    [slab.and(stones(8, 0.92, 0.15, stone)).and(pool(0.80, 0.04, rgb(0x5a5068))).and(back.and(marks).turn(rx(-0.12)).at(0.0, 1.10, 0.33)), eye.and(rays).turn(rx(-0.12)).at(0.0, 1.10, 0.34)]
}

/// The place where a spirit waits, then the eight of them with open arms.
fn waiting() -> Vec<Clay> {
    let place = pool(0.92, 0.05, rgb(0x6a6078)).and(stones(9, 1.0, 0.14, STONE)).and(lathe(&[(0.0, 0.40), (0.22, 0.34), (0.26, 0.36)], 8, shade(STONE, 1.1)).at(0.0, 0.0, 0.42));
    let spirit = |n: usize| {
        let c = glow(SPIRIT_COLORS[n], 0.6);
        let light = mix(c, glow(0xffffff, 1.2), 0.55);
        lathe(&[(-0.78, 0.0), (-0.50, 0.12), (-0.22, 0.27), (0.02, 0.24), (0.10, 0.19)], 9, c)
            .and(ball(vec3(0.31, 0.29, 0.28), 1, c).at(0.0, 0.32, 0.02))
            .and(eyes(0.115, 0.34, 0.265, 0.055))
            .and(ball(vec3(0.045, 0.03, 0.02), 0, light).at(0.19, 0.24, 0.23).both())
            .and(tube(&[(vec3(0.20, 0.0, 0.05), 0.07), (vec3(0.42, -0.10, 0.20), 0.06), (vec3(0.36, -0.14, 0.44), 0.045)], 5, c).and(ball(Vec3::splat(0.065), 0, light).at(0.34, -0.13, 0.47)).both())
            .and(crest(n, c, light).put(even(1.35)).at(0.0, 0.32, 0.0))
    };
    std::iter::once(place).chain((0..8).map(spirit)).collect()
}

/// The print of a boot that points to +z.
fn print(paint: Paint) -> Clay {
    lathe(&[(0.0, 0.10), (0.015, 0.09)], 8, paint).put(size(1.0, 1.0, 1.6)).at(0.0, 0.0, 0.07).and(lathe(&[(0.0, 0.075), (0.015, 0.065)], 7, paint).at(0.0, 0.0, -0.17))
}

/// Where the feet stood in an old fight: x, z and turn.
const STEPS: [(f32, f32, f32); 10] = [
    (-0.95, 0.62, 1.9),
    (-0.72, 0.30, 1.7),
    (-0.42, 0.52, 1.5),
    (-0.12, 0.20, 1.2),
    (0.30, 0.42, 0.7),
    (0.62, 0.10, -0.1),
    (0.72, -0.34, -1.2),
    (0.28, -0.42, -2.0),
    (-0.08, -0.72, -2.6),
    (-0.50, -0.42, 2.7),
];

/// The hull of a boat along x, 1.2 to each side.
fn hull(paint: Paint) -> Clay {
    // Along, half as wide, the edge and the keel.
    let stations = [(-1.10f32, 0.30f32, 0.52f32, 0.10f32), (-0.55, 0.46, 0.44, 0.0), (0.15, 0.48, 0.44, 0.0), (0.75, 0.32, 0.54, 0.05), (1.25, 0.02, 0.76, 0.30)];
    let mut out = Clay::default();
    let ring = |(x, w, high, low): (f32, f32, f32, f32), side: f32| [vec3(x, high, w * side), vec3(x, (high + low) / 2.0, w * 0.85 * side), vec3(x, low, w * 0.12 * side)];
    let mut skin = |q: [Vec3; 4], paint: Paint| {
        out.quad(q[0], q[1], q[2], q[3], paint);
        out.quad(q[3], q[2], q[1], q[0], paint);
    };
    for side in [1.0f32, -1.0] {
        for w in stations.windows(2) {
            let (a, b) = (ring(w[0], side), ring(w[1], side));
            skin([a[0], b[0], b[1], a[1]], paint);
            skin([a[1], b[1], b[2], a[2]], shade(paint, 0.7));
        }
    }
    let (l, r) = (ring(stations[0], 1.0), ring(stations[0], -1.0));
    skin([l[0], r[0], r[1], l[1]], shade(paint, 0.85));
    skin([l[1], r[1], r[2], l[2]], shade(paint, 0.6));
    for side in [1.0f32, -1.0] {
        let rim: Vec<_> = stations.iter().map(|s| (ring(*s, side)[0], 0.04)).collect();
        out = out.and(tube(&rim, 4, BONE));
    }
    out
}

/// The places of the events that came after the first 16.
fn later_shrine(event: usize) -> Vec<Clay> {
    let slab = |w: f32, h: f32, paint: Paint| block(vec3(w, h, 0.34), paint).rough(0.06, event as u32 + 2).at(0.0, h / 2.0, 0.0);
    let rope = rgb(0xe8cc8a);
    match event {
        // The egg hatches, on the scarf that kept it warm.
        16 => {
            let shell = glow(0xbdf0e4, 0.5);
            let spots = |r: f32, y: f32| many(5, move |n| ball(Vec3::splat(0.06), 0, rgb(0x4a8a90)).at((n as f32 * 1.256).sin() * r, y + 0.05 * (n % 2) as f32, (n as f32 * 1.256).cos() * r));
            let scarf = many(3, |n| hoop(0.62 - 0.13 * n as f32, 0.17, 0.17, 12, [rgb(0xd8584a), rgb(0xf0d8a8), rgb(0xd8584a)][n]).at(0.0, 0.12 + 0.03 * n as f32, 0.0))
                .and(sheet(&[vec3(0.50, 0.10, 0.45), vec3(0.95, 0.05, 0.80), vec3(1.15, 0.05, 0.60), vec3(0.72, 0.10, 0.25)], rgb(0xf0d8a8)));
            let teeth = many(8, |n| {
                let a = n as f32 / 8.0 * TAU;
                needle(vec3(a.sin() * 0.37, 0.48, a.cos() * 0.37), vec3(a.sin() * 0.03, 0.16, a.cos() * 0.03), 0.12, shell, shell)
            });
            let low = lathe(&[(0.10, 0.18), (0.24, 0.35), (0.42, 0.41), (0.52, 0.39)], 10, shell).and(teeth).and(spots(0.38, 0.32));
            let piece = |x: f32, z: f32, a: f32| lathe(&[(0.0, 0.15), (0.06, 0.09), (0.08, 0.0)], 5, shell).turn(rx(a)).at(x, 0.10, z);
            let yellow = rgb(0xffd850);
            let bird = ball(vec3(0.33, 0.33, 0.31), 1, yellow)
                .and(eyes(0.13, 0.06, 0.27, 0.065))
                .and(lathe(&[(0.0, 0.08), (0.16, 0.0)], 4, rgb(0xff8a30)).turn(rx(PI / 2.0)).at(0.0, -0.03, 0.27))
                .and(leaf(0.26, 0.20, -0.04, shade(yellow, 0.85)).turn(ry(1.1)).turn(rz(0.5)).at(0.26, -0.06, 0.0).both())
                // The top of the egg is its hat.
                .and(lathe(&[(0.22, 0.27), (0.34, 0.20), (0.44, 0.08), (0.46, 0.0)], 9, shell).and(spots(0.19, 0.32)).turn(rz(-0.22) * rx(-0.12)));
            vec![scarf.and(low).and(piece(-0.75, 0.55, 0.4)).and(piece(0.30, 0.85, -0.5)).and(piece(-0.42, 0.88, 0.2)), bird]
        }
        // The other end of the rope.
        17 => {
            let (rock, iron) = (rgb(0xa89cac), rgb(0x565c70));
            let pillar = tube(&[(vec3(-0.75, 0.0, -0.45), 0.46), (vec3(-0.70, 0.9, -0.50), 0.36), (vec3(-0.45, 1.65, -0.45), 0.32), (vec3(0.05, 2.00, -0.35), 0.24), (vec3(0.32, 1.98, -0.28), 0.08)], 7, rock)
                .rough(0.05, 5)
                .top(MOSS, 0.75)
                .and(stones(5, 0.62, 0.17, rock).at(-0.55, 0.0, -0.30));
            let hook = tube(&[(vec3(0.10, 1.92, -0.12), 0.07), (vec3(0.12, 1.74, 0.02), 0.065), (vec3(0.12, 1.60, 0.14), 0.065), (vec3(0.12, 1.76, 0.30), 0.03)], 5, iron);
            let bag = lathe(&[(-1.42, 0.16), (-1.34, 0.30), (-1.08, 0.31), (-0.88, 0.13), (-0.84, 0.10), (-0.74, 0.19)], 8, rgb(0xc8784a))
                .and(lathe(&[(-0.90, 0.145), (-0.83, 0.135)], 8, rope))
                .and(block(vec3(0.20, 0.18, 0.04), rgb(0xe8b060)).turn(rz(0.12)).at(0.02, -1.18, 0.30));
            let line = hoop(0.10, 0.05, 0.05, 8, rope).turn(rz(PI / 2.0)).and(lathe(&[(-0.86, 0.05), (-0.05, 0.05)], 5, rope));
            vec![pillar.and(hook), line.and(bag)]
        }
        // Someone knocks back.
        18 => {
            let paint = rgb(0xb0a0b4);
            let wall = many(7, |n| {
                let (x, w, h) = [(-0.92, 0.55, 1.35), (0.92, 0.55, 1.45), (-0.62, 0.50, 1.85), (0.62, 0.52, 1.80), (0.0, 0.90, 0.42), (-0.22, 0.60, 2.15), (0.28, 0.55, 2.05)][n];
                slab(w, h, shade(paint, [0.9, 0.84, 1.0, 1.08, 0.92, 0.95, 1.04][n])).at(x, 0.0, if n > 4 { -0.24 } else { -0.05 * (n % 2) as f32 })
            })
            .top(MOSS, 0.7)
            .at(0.0, 0.0, -0.35);
            let stone = ball(vec3(0.44, 0.46, 0.22), 1, shade(paint, 1.25)).rough(0.05, 9);
            let ring = hoop(1.0, 0.055, 0.055, 14, glow(0xffe8a8, 1.3)).turn(rx(PI / 2.0));
            vec![wall.and(stones(3, 0.24, 0.09, paint).at(0.15, 0.0, 0.25)), stone, ring]
        }
        // They are back: on one stone, side by side.
        19 => vec![
            pool(0.95, 0.05, rgb(0x8a78a8)).and(ball(vec3(0.95, 0.20, 0.50), 1, STONE).rough(0.05, 4).at(0.0, 0.10, -0.05)).and(many(6, |n| {
                let a = n as f32 / 6.0 * TAU + 0.3;
                ball(Vec3::splat(0.07), 0, if n % 2 == 0 { glow(0xffd880, 1.6) } else { glow(0xd8f0ff, 1.6) }).at(a.sin() * 0.95, 0.09, a.cos() * 0.95)
            })),
            spirit(true),
            spirit(false),
        ],
        // The toll, again.
        20 => {
            let floor = many(7, |n| {
                let a = n as f32 / 7.0 * TAU + 0.2;
                let k = [1.0, 0.8, 1.15][n % 3];
                block(vec3(0.62 * k, 0.12, 0.46), shade(STONE, [1.0, 0.86, 1.12][n % 3])).rough(0.04, n as u32 + 1).turn(rx(-0.55)).at(0.0, 0.18, 0.80).turn(ry(a))
            });
            vec![pool(0.72, 0.03, INK).and(floor).and(stones(5, 1.12, 0.10, STONE)), toll_hand().put(even(1.75))]
        }
        // The climber with the lamp.
        21 => {
            let bag = pack(rgb(0xc8584a)).put(even(1.35)).turn(ry(-0.35)).at(0.62, 0.44, 0.10).and(lathe(&[(0.0, 0.09), (0.26, 0.09), (0.32, 0.04)], 6, GOLD).turn(rz(-0.5)).at(0.88, 0.72, -0.02));
            let arm = |side: f32, hand: Vec3| tube(&[(vec3(side * 0.15, 0.42, 0.0), 0.075), (vec3(side * 0.30, 0.32, 0.10), 0.06), (hand, 0.05)], 5, rgb(0xf0b040)).and(ball(Vec3::splat(0.065), 0, rgb(0xe8b088)).at(hand.x, hand.y, hand.z));
            let her = climber(false).and(arm(-1.0, vec3(-0.44, 0.56, 0.22))).and(arm(1.0, vec3(0.38, 0.12, 0.10))).turn(ry(-0.1));
            vec![bag.and(her.at(-0.20, 0.44, 0.0)).and(stones(4, 1.05, 0.12, STONE)), lamp_clay(LAMP)]
        }
        // A climber in the dark: nothing here glows.
        22 => {
            let ledge = block(vec3(1.90, 0.58, 0.80), STONE).rough(0.07, 3).top(MOSS, 0.8).at(0.0, 0.29, -0.35).and(slab(1.5, 1.35, shade(STONE, 0.8)).at(-0.1, 0.0, -0.80)).and(stones(4, 0.90, 0.13, STONE));
            let arm = tube(&[(vec3(0.15, 0.42, 0.0), 0.075), (vec3(0.24, 0.24, 0.12), 0.06), (vec3(0.12, 0.14, 0.28), 0.05)], 5, rgb(0xf0b040)).both();
            let glass = rgb(0x9ab0b8);
            let lamp = lamp_clay(rgb(0x3a3446))
                .put(even(1.1))
                .turn(rz(1.25))
                .at(0.40, 0.76, -0.12)
                .and(many(6, |n| needle(vec3(0.42 + 0.09 * n as f32, 0.60, 0.02 - 0.09 * (n % 3) as f32), vec3(0.08, 0.05, 0.10 - 0.07 * (n % 3) as f32), 0.05, glass, glass)));
            vec![ledge.and(lamp), climber(true).and(arm)]
        }
        // A loose scale.
        23 => {
            let shell = rgb(0xc4b49c);
            let shape = [(0.0, 0.12), (0.70, 0.12), (1.14, -0.10), (1.20, -0.95), (0.98, -1.45), (0.55, -1.72), (0.10, -1.45), (-0.10, -0.80)];
            // Rings of growth, from the corner that holds.
            let scale = many(5, |n| {
                let k = 1.0 - 0.18 * n as f32;
                cut(&shape.map(|(x, y)| (x * k, y * k)), (0.52 * k, -0.78 * k), 0.10 + 0.07 * n as f32, shade(shell, [0.62, 1.08][n % 2]))
            });
            let wall = slab(0.62, 2.15, STONE).at(-0.86, 0.0, 0.0).and(slab(0.60, 1.95, shade(STONE, 0.9)).at(0.86, 0.0, 0.0)).and(slab(1.7, 0.42, shade(STONE, 1.08)).at(0.0, 1.90, 0.0)).and(slab(1.4, 2.0, rgb(0x3a2c40)).at(0.0, 0.0, -0.22));
            vec![wall.top(MOSS, 0.6).at(0.0, 0.0, -0.40).and(stones(3, 0.55, 0.11, shell).at(0.2, 0.0, 0.35)), scale.and(ball(Vec3::splat(0.09), 0, shade(STONE, 0.6)).at(0.05, 0.0, 0.10))]
        }
        // Rain through the roof.
        24 => {
            let roof = tube(&[(vec3(-1.10, 0.0, -0.55), 0.27), (vec3(-0.98, 1.15, -0.60), 0.20), (vec3(-0.50, 1.80, -0.55), 0.20), (vec3(0.45, 1.85, -0.55), 0.20), (vec3(0.98, 1.20, -0.60), 0.20), (vec3(1.10, 0.0, -0.55), 0.27)], 7, STONE).rough(0.05, 8).top(MOSS, 0.6);
            let pools = many(RAIN.len(), |n| {
                let (x, z, r) = RAIN[n];
                pool(r, 0.05, shade(STONE, 0.75)).and(pool(r * 0.86, 0.07, WATER)).and(pool(r * 0.45, 0.075, glow(0xa8ecff, 0.9))).at(x, 0.0, z)
            });
            vec![roof.and(pools), lathe(&[(-0.09, 0.0), (-0.04, 0.045), (0.26, 0.0)], 5, glow(0xc8f4ff, 1.0)), hoop(1.0, 0.09, 0.09, 12, glow(0xe8fcff, 0.9))]
        }
        // The feather room.
        25 => {
            let paints = [rgb(0xfffcf4), rgb(0x3f74c8), rgb(0xf08aa8), rgb(0xfffcf4), rgb(0xf4c860)];
            let feather = |n: usize, k: f32| leaf(0.84 * k, 0.32 * k, 0.12, paints[n % 5]).and(tube(&[(vec3(0.0, 0.02, -0.12 * k), 0.012), (vec3(0.0, 0.035, 0.55 * k), 0.010)], 3, BONE));
            let heap = ball(vec3(1.15, 0.36, 0.95), 1, rgb(0xe8e0f4)).rough(0.05, 2).and(many(44, |n| {
                let a = n as f32 * 2.399_963;
                let r = (n as f32 / 44.0).sqrt() * 1.12;
                let h = 0.40 * (1.0 - (r / 1.25).powi(2)).max(0.0).sqrt();
                feather(n, 1.0).turn(rx(0.12 + 0.35 * r)).turn(rz(0.3 * (n as f32 * 1.7).sin())).turn(ry(a + 0.9 * (n as f32 * 2.3).sin())).at(a.sin() * r, h + 0.03, a.cos() * r * 0.88)
            }));
            vec![heap.put(size(0.86, 1.0, 0.86)), feather(0, 0.85), feather(1, 0.85), feather(2, 0.85)]
        }
        // A pipe out of tune.
        26 => {
            let (wall, bone) = (rgb(0xc4a8cc), rgb(0xf4e4c8));
            let back = many(8, |n| {
                let (x, y) = ((n % 4) as f32 * 0.58 - 0.87, 0.42 + 0.75 * (n / 4) as f32);
                ball(vec3(0.42, 0.50, 0.26), 1, shade(wall, [0.85, 1.0, 0.92][n % 3])).rough(0.05, n as u32 + 1).at(x, y, 0.0)
            })
            .at(0.0, 0.0, -0.40);
            let pipe = tube(&[(vec3(-0.95, 0.98, -0.25), 0.17), (vec3(-0.55, 1.00, 0.0), 0.19), (vec3(0.55, 1.00, 0.0), 0.19), (vec3(0.95, 1.02, 0.02), 0.22), (vec3(1.20, 1.04, 0.04), 0.34)], 9, bone)
                .and(ball(vec3(0.03, 0.27, 0.27), 1, INK).at(1.20, 1.04, 0.04))
                .and(many(4, |n| hoop(0.195, 0.03, 0.03, 9, rgb(0x8a6a9a)).turn(rz(PI / 2.0)).at([-0.60, -0.02, 0.28, 0.68][n], 1.0, 0.0)));
            let holes = many(PIPE.len(), |n| {
                let wrong = n == PIPE_WRONG;
                let (a, r) = if wrong { (0.45, 0.10) } else { (0.85, 0.065) };
                lathe(&[(0.17, r * 1.4), (0.215, r * 1.3)], 7, if wrong { glow(0xff7a3a, 1.2) } else { rgb(0x8a6a9a) }).and(lathe(&[(0.18, r * 0.9), (0.225, r * 0.85)], 7, INK)).turn(rx(a)).at(PIPE[n], 1.0, 0.0)
            });
            vec![back.and(pipe).and(holes), ball(Vec3::splat(0.10), 0, glow(0xe8f0ff, 0.9)), ball(vec3(0.13, 0.08, 0.10), 0, glow(0xff8a4a, 1.4))]
        }
        // The sunken boat.
        27 => {
            let pool = pool(1.20, 0.05, rgb(0x2a6a78)).and(many(3, |n| hoop(0.45 + 0.27 * n as f32, 0.018, 0.018, 14, glow(0x7ad0d0, 0.5)).at(0.05, 0.055, 0.05)));
            let boat = hull(rgb(0xe0604a))
                .and(block(vec3(0.16, 0.05, 0.84), WOOD).at(-0.50, 0.36, 0.0))
                .and(block(vec3(0.16, 0.05, 0.84), WOOD).at(0.22, 0.36, 0.0))
                .and(tube(&[(vec3(-0.12, 0.05, 0.0), 0.055), (vec3(-0.12, 1.45, 0.0), 0.035)], 5, WOOD))
                .and(tube(&[(vec3(-0.12, 1.20, 0.0), 0.03), (vec3(-0.72, 0.95, 0.0), 0.025)], 4, WOOD))
                // The board with its name, worn away.
                .and(block(vec3(0.42, 0.13, 0.03), BONE).and(many(3, |n| block(vec3(0.07, 0.035, 0.035), INK).turn(rz([0.3, -0.2, 0.1][n])).at(0.12 * n as f32 - 0.12, 0.0, 0.0))).turn(ry(0.28)).at(0.62, 0.42, 0.40));
            // The nets lie on the water.
            let knot = |i: usize, j: usize| {
                let (u, v) = (i as f32 / 5.0, j as f32 / 4.0);
                vec3(-0.75 + 1.05 * u - 0.12 * v, 0.48 * (1.0 - v).powi(2) + 0.08, 0.16 + 0.82 * v + 0.05 * (i as f32 * 2.0).sin() * v)
            };
            let cord = |points: Vec<Vec3>| tube(&points.into_iter().map(|p| (p, 0.014)).collect::<Vec<_>>(), 3, rope);
            let net = many(6, |i| cord((0..5).map(|j| knot(i, j)).collect())).and(many(4, |j| cord((0..6).map(|i| knot(i, j + 1)).collect()))).and(many(4, |n| ball(Vec3::splat(0.075), 1, rgb(0xff7a4a)).at(knot(n + 1, 4).x, 0.10, knot(n + 1, 4).z)));
            vec![pool.and(boat.turn(rx(-0.20) * rz(0.10)).at(0.0, 0.02, -0.28)).and(net).and(stones(5, 1.22, 0.13, rgb(0xa88a58)))]
        }
        // A pot on the fire.
        28 => {
            let (iron, soup) = (rgb(0x4a5068), rgb(0xf09a3c));
            let pot = lathe(&[(0.36, 0.20), (0.44, 0.40), (0.66, 0.47), (0.84, 0.40), (0.88, 0.45), (0.92, 0.44)], 10, iron)
                .and(lathe(&[(0.90, 0.38), (0.935, 0.37)], 10, soup))
                .and(many(5, |n| ball(vec3(0.075, 0.04, 0.075), 0, [rgb(0xe85a3a), rgb(0x8fd05a), rgb(0xfff0c8)][n % 3]).at((n as f32 * 2.4).sin() * 0.21, 0.945, (n as f32 * 2.4).cos() * 0.21)))
                .and(tube(&[(vec3(0.10, 0.88, -0.08), 0.03), (vec3(0.42, 1.28, -0.30), 0.03)], 5, WOOD));
            let logs = many(4, |n| tube(&[(vec3(0.0, 0.07, 0.10), 0.08), (vec3(0.0, 0.10, 0.58), 0.08)], 6, WOOD).turn(ry(n as f32 * TAU / 4.0 + 0.5))).and(stones(8, 0.68, 0.14, rgb(0xb0a8b8))).and(stones(3, 0.32, 0.17, rgb(0x8a8298)).put(size(1.0, 1.7, 1.0)));
            let bowl = lathe(&[(0.0, 0.09), (0.10, 0.18), (0.12, 0.17)], 8, BONE).and(lathe(&[(0.10, 0.14), (0.125, 0.13)], 8, WOOD));
            let seat = lathe(&[(0.0, 0.25), (0.30, 0.24)], 9, WOOD).and(lathe(&[(0.29, 0.21), (0.32, 0.20)], 9, rgb(0xd8a870)));
            vec![pot.and(logs).and(bowl.at(0.62, 0.0, 0.78)).and(seat.at(-0.95, 0.0, 0.42)), flame(0.62), ball(Vec3::splat(0.12), 1, rgb(0xf4ecdc))]
        }
        // The beating wall.
        29 => {
            let (flesh, vein) = (rgb(0xd87a90), glow(0xff7a90, 0.9));
            let wall = many(7, |n| {
                let x = (n as f32 - 3.0) * 0.36;
                let high = [1.62, 1.95, 1.80, 2.05, 1.85, 1.98, 1.55][n];
                tube(&[(vec3(x * 1.05, 0.0, 0.10), 0.27), (vec3(x, 0.5, 0.0), 0.22), (vec3(x, high - 0.25, -0.05), 0.22), (vec3(x, high, -0.10), 0.12)], 7, shade(flesh, [0.62, 0.80, 0.70][n % 3]))
            })
            .at(0.0, 0.0, -0.45);
            let pipes = many(6, |n| {
                let side = [1.0, -1.0][n % 2];
                let (x, y) = [(0.98, 1.72), (1.12, 0.92), (0.80, 0.10)][n / 2];
                tube(&[(vec3(side * 0.35, 0.98, -0.20), 0.08), (vec3(side * (0.40 + x * 0.36), 0.98 + (y - 0.98) * 0.62, -0.19), 0.055), (vec3(side * x, y, -0.22), 0.02)], 5, vein)
            });
            let bulge = ball(vec3(0.58, 0.58, 0.30), 2, flesh).and(many(2, |n| {
                let r = 0.62 - 0.36 * n as f32;
                hoop(r * 0.58, 0.04, 0.04, 14, vein).turn(rx(PI / 2.0)).at(0.0, 0.0, 0.30 * (1.0 - r * r).sqrt())
            }));
            let wall = wall.and(pipes);
            vec![wall, bulge]
        }
        // Eight masks.
        30 => {
            let rack = tube(&[(vec3(-1.42, 1.62, -0.30), 0.06), (vec3(1.42, 1.62, -0.30), 0.06)], 6, WOOD).and(tube(&[(vec3(1.36, 0.0, -0.45), 0.09), (vec3(1.36, 1.72, -0.30), 0.06)], 6, WOOD).both()).and(stones(3, 0.18, 0.12, STONE).at(1.36, 0.0, -0.40).both());
            let masks = many(8, |n| {
                let x = (n as f32 - 3.5) * 0.345;
                let y = 1.06;
                lathe(&[(1.30, 0.012), (1.60, 0.012)], 3, rope).at(x, 0.0, -0.28).and(mask(n).turn(rx(-0.45)).at(x, y, -0.18))
            });
            vec![rack.and(masks)]
        }
        // Footprints.
        _ => {
            let dust = rgb(0xd8ccb4);
            let ground = lathe(&[(0.0, 1.32), (0.03, 1.26)], 12, dust).rough(0.03, 6).put(size(1.0, 1.0, 0.84)).and(stones(5, 1.25, 0.10, STONE));
            let prints = many(STEPS.len(), |n| {
                let (x, z, a) = STEPS[n];
                print(rgb(0x4a3a4c)).turn(ry(a)).at(x, 0.055, z)
            });
            // Where a foot slid round.
            let slide = tube(&(0..6).map(|n| { let a = 0.2 + n as f32 * 0.34; (vec3(0.10 + a.sin() * 0.88, 0.035, -0.12 + a.cos() * 0.62), 0.035 * (n as f32 / 5.0 * PI).sin() + 0.008) }).collect::<Vec<_>>(), 4, rgb(0x9a8a80));
            vec![ground.and(prints).and(slide), print(glow(0xffe08a, 1.5))]
        }
    }
}

/// Pools of rain: x, z and radius.
const RAIN: [(f32, f32, f32); 6] = [(-0.62, 0.0, 0.36), (0.22, -0.12, 0.27), (0.80, 0.18, 0.31), (-0.12, 0.52, 0.33), (0.52, 0.78, 0.25), (-0.80, 0.72, 0.22)];

/// The holes of the pipe, and the one with the wrong note.
const PIPE: [f32; 5] = [-0.42, -0.20, 0.13, 0.44, 0.56];
const PIPE_WRONG: usize = 2;

/// The mask of a spirit, in the order of `SPIRITS`.
fn mask(n: usize) -> Clay {
    let c = glow(SPIRIT_COLORS[n], 0.45);
    let light = mix(c, glow(0xffffff, 0.5), 0.45);
    ball(vec3(0.155, 0.215, 0.07), 1, c)
        .and(ball(vec3(0.042, 0.052, 0.03), 0, INK).at(0.065, 0.03, 0.062).both())
        .and(block(vec3(0.03, 0.10, 0.04), light).at(0.0, -0.03, 0.07))
        .and(match n {
            4 => many(3, |k| block(vec3(0.035, 0.05, 0.03), INK).at(0.06 * k as f32 - 0.06, -0.15, 0.075)),
            5 => ball(vec3(0.03, 0.05, 0.02), 0, light).at(0.075, -0.08, 0.08),
            _ => Clay::default(),
        })
        .and(crest(n, c, light))
}

/// What a spirit wears on its head.
fn crest(n: usize, c: Paint, light: Paint) -> Clay {
    let up = |x: f32, y: f32, long: f32| needle(vec3(x, y, 0.0), vec3(x * 0.8, long, 0.0), 0.06, c, light);
    match n {
        0 => up(0.0, 0.16, 0.30).and(up(0.09, 0.12, 0.20).both()),
        1 => many(3, |k| block(vec3(0.05, 0.22, 0.05), light).at(0.0, 0.30, 0.0).turn(rz((k as f32 - 1.0) * 0.55))),
        2 => cut(&[(0.06, 0.20), (-0.09, 0.0), (0.0, -0.01), (-0.05, -0.18), (0.10, 0.04), (0.02, 0.05)], (0.0, 0.02), 0.06, light).at(0.0, 0.30, 0.0),
        3 => lathe(&[(0.0, 0.20), (0.07, 0.19), (0.16, 0.0)], 8, c).and(many(3, |k| ball(Vec3::splat(0.035), 0, light).at(0.09 * k as f32 - 0.09, 0.09, 0.11))).at(0.0, 0.14, 0.0),
        4 => ball(Vec3::splat(0.065), 1, c).at(0.13, 0.22, 0.0).both(),
        5 => lathe(&[(0.10, 0.13), (0.22, 0.07), (0.36, 0.0)], 7, c),
        6 => tube(&[(vec3(0.05, 0.16, 0.0), 0.018), (vec3(0.10, 0.32, 0.03), 0.014)], 3, c).and(ball(Vec3::splat(0.05), 0, light).at(0.10, 0.34, 0.03)).both(),
        _ => tube(&(0..7).map(|k| { let a = (k as f32 / 6.0 - 0.5) * 3.4; (vec3(a.sin() * 0.14, 0.32 - a.cos() * 0.12, 0.0), 0.012 + 0.045 * (k as f32 / 6.0 * PI).sin()) }).collect::<Vec<_>>(), 5, light),
    }
}

/// A figure of straw on a stick: the stick, and what sways on it, from its foot.
fn doll() -> [Clay; 2] {
    let (straw, dark, rope) = (rgb(0xf0cc68), rgb(0xc89a48), rgb(0x8a5a3c));
    let blue = rgb(0x3f7fd0);
    let foot = many(5, |n| tube(&[(vec3(0.0, 0.05, 0.12), 0.05), (vec3(0.0, 0.04, 0.42), 0.035)], 4, WOOD).turn(ry(n as f32 * TAU / 5.0)));
    // Ends of straw stick out where a rope is tied.
    let brush = |count: usize, r: f32, long: f32| {
        many(count, move |n| {
            let a = n as f32 / count as f32 * TAU;
            needle(vec3(a.sin() * r * 0.6, 0.0, a.cos() * r * 0.6), vec3(a.sin() * r, long * [1.0, 0.8][n % 2], a.cos() * r), 0.055, dark, straw)
        })
    };
    let tie = |r: f32| lathe(&[(-0.035, r), (0.035, r)], 8, rope);
    let arm = tube(&[(Vec3::ZERO, 0.11), (vec3(0.0, 0.42, 0.0), 0.10)], 7, straw).and(tie(0.115).at(0.0, 0.36, 0.0)).and(brush(6, 0.09, 0.20).at(0.0, 0.40, 0.0)).turn(rz(-PI / 2.0 + 0.10)).at(0.12, 0.86, 0.0);
    let cross = |x: f32, y: f32| many(2, |n| block(vec3(0.035, 0.13, 0.03), INK).turn(rz(PI / 4.0 + n as f32 * PI / 2.0))).at(x, y, 0.245);
    let head = ball(vec3(0.27, 0.26, 0.25), 1, rgb(0xf8dc92))
        // A painted face: crosses for eyes, red cheeks and a smile.
        .and(cross(0.10, 0.04).and(cross(-0.10, 0.04)))
        .and(ball(vec3(0.05, 0.04, 0.02), 0, rgb(0xf06a50)).at(0.17, -0.06, 0.20).both())
        .and(tube(&[(vec3(-0.09, -0.08, 0.235), 0.014), (vec3(0.0, -0.125, 0.235), 0.018), (vec3(0.09, -0.08, 0.235), 0.014)], 3, rgb(0xd0402c)))
        .and(tie(0.13).at(0.0, 0.25, 0.0))
        .and(brush(7, 0.12, 0.24).at(0.0, 0.25, 0.0))
        .turn(rx(-0.38))
        .at(0.0, 1.22, 0.02);
    let figure = lathe(&[(0.0, 0.045), (0.50, 0.045)], 5, WOOD)
        .and(lathe(&[(0.50, 0.24), (0.66, 0.17), (0.92, 0.22), (1.02, 0.12)], 8, straw))
        .and(brush(10, 0.24, 0.26).turn(rx(PI)).at(0.0, 0.58, 0.0))
        .and(tie(0.185).at(0.0, 0.67, 0.0))
        .and(arm.both())
        .and(lathe(&[(0.95, 0.19), (1.02, 0.21), (1.08, 0.15)], 8, blue))
        .and(sheet(&[vec3(0.02, 1.00, 0.19), vec3(0.16, 0.98, 0.17), vec3(0.20, 0.72, 0.24), vec3(0.08, 0.70, 0.25)], blue))
        .and(head);
    [foot, figure]
}

fn shrine(event: usize) -> Vec<Clay> {
    let slab = |w: f32, h: f32, paint: Paint| block(vec3(w, h, 0.34), paint).rough(0.06, event as u32 + 2).at(0.0, h / 2.0, 0.0);
    match event {
        // A drip of gold.
        0 => {
            let sap = glow(0xffb830, 1.2);
            let wall = slab(1.5, 1.75, STONE)
                .top(MOSS, 0.6)
                .and(slab(0.7, 1.1, shade(STONE, 0.85)).turn(ry(0.5)).at(0.85, 0.0, 0.05))
                .and(slab(0.6, 0.8, shade(STONE, 1.1)).turn(ry(-0.5)).at(-0.85, 0.0, 0.10))
                .at(0.0, 0.0, -0.35)
                .and(tube(&[(vec3(-0.22, 1.62, -0.16), 0.03), (vec3(0.08, 1.35, -0.14), 0.08), (vec3(-0.06, 1.08, -0.12), 0.10), (vec3(0.05, 0.80, -0.12), 0.05)], 5, sap))
                .and(lathe(&[(-0.34, 0.0), (-0.10, 0.07), (0.05, 0.11)], 6, sap).at(-0.02, 1.0, -0.04))
                .and(pool(0.52, 0.06, sap).at(0.0, 0.0, 0.28))
                .and(stones(7, 0.62, 0.14, STONE).at(0.0, 0.0, 0.28));
            vec![wall, lathe(&[(-0.09, 0.0), (-0.03, 0.08), (0.10, 0.0)], 6, sap)]
        }
        // Bird's nest.
        1 => {
            let twig = |n: usize| {
                let mut d = Dice(n as u32 * 977 + 5);
                (0..6).for_each(|_| _ = d.unit());
                let a = d.range(0.0, TAU);
                let r = d.range(0.62, 0.84);
                let p = vec3(a.sin() * r, d.range(0.18, 0.44), a.cos() * r);
                let along = vec3(a.cos(), d.range(-0.25, 0.35), -a.sin()) * d.range(0.30, 0.46);
                tube(&[(p - along, 0.035), (p + along + vec3(a.sin(), 0.0, a.cos()) * 0.12, 0.02)], 3, shade(rgb(0xa87848), d.range(0.7, 1.25)))
            };
            let nest = lathe(&[(0.0, 0.62), (0.22, 0.86), (0.42, 0.80), (0.30, 0.52), (0.16, 0.0)], 11, rgb(0x7a5438))
                .rough(0.04, 3)
                .and(many(26, twig))
                .and(leaf(0.55, 0.16, 0.05, rgb(0xe8f0ff)).turn(ry(2.2)).turn(rz(0.3)).at(-0.30, 0.42, 0.45))
                .and(leaf(0.45, 0.13, 0.05, rgb(0x6a9ad0)).turn(ry(0.6)).at(0.50, 0.46, 0.20));
            let egg = lathe(&[(-0.26, 0.0), (-0.20, 0.17), (-0.02, 0.25), (0.16, 0.19), (0.30, 0.08), (0.34, 0.0)], 9, glow(0xbdf0e4, 0.6))
                .and(many(6, |n| {
                    let a = n as f32 * 2.4;
                    let h = [0.02, 0.12, -0.08][n % 3];
                    ball(Vec3::splat(0.045), 0, rgb(0x4a8a90)).at(a.sin() * 0.22, h, a.cos() * 0.22)
                }));
            vec![nest, egg]
        }
        // Daylight.
        2 => {
            let sky = lathe(&[(-0.02, 0.72), (0.0, 0.72)], 9, glow(0x7fcaff, 0.8)).turn(rx(PI / 2.0));
            let cloud = ball(vec3(0.20, 0.12, 0.05), 1, glow(0xffffff, 1.0)).and(ball(vec3(0.14, 0.09, 0.05), 1, glow(0xffffff, 1.0)).at(0.20, -0.04, 0.0));
            let hole = many(10, |n| {
                let a = n as f32 / 10.0 * TAU;
                let k = [0.27, 0.34, 0.30][n % 3];
                ball(vec3(k, k * 0.9, 0.26), 1, shade(STONE, [1.0, 0.85, 1.1][n % 3])).rough(0.05, n as u32 + 1).at(a.cos() * 0.90, a.sin() * 0.90, 0.0)
            });
            let place = hole.turn(rx(-0.45)).top(MOSS, 0.86).turn(rx(0.45)).and(sky).and(ball(Vec3::splat(0.17), 1, glow(0xfff2a0, 1.8)).at(0.30, 0.28, 0.02)).and(cloud.at(-0.24, -0.08, 0.05));
            let place = place.turn(rx(-0.45)).at(0.0, 1.02, -0.45);
            // The patch of sun on the floor.
            let sun = pool(0.62, 0.035, glow(0xffe89a, 0.8)).put(size(1.0, 1.0, 0.75)).at(0.0, 0.0, 0.72);
            let grass = many(7, |n| leaf(0.30, 0.09, 0.05, rgb(0x8fd05a)).turn(rx(-1.1)).turn(ry(n as f32 * 1.3)).at((n as f32 * 1.7).sin() * 0.40, 0.03, 0.72 + (n as f32 * 2.3).cos() * 0.26));
            vec![place.and(sun).and(grass)]
        }
        // The first climbers.
        3 => {
            let coil = many(4, |n| hoop(0.34 - 0.02 * n as f32, 0.055, 0.055, 11, shade(rgb(0xe8cc8a), [1.0, 0.85][n % 2])).at(0.03 * (n % 2) as f32, 0.06 + 0.09 * n as f32, 0.0));
            let axe = tube(&[(Vec3::ZERO, 0.035), (vec3(0.0, 1.0, 0.0), 0.035)], 5, WOOD).and(needle(vec3(0.0, 0.95, 0.0), vec3(0.34, -0.06, 0.0), 0.06, STONE, BONE)).and(block(vec3(0.20, 0.09, 0.07), STONE).at(-0.08, 0.95, 0.0));
            let place = pack(rgb(0xc8584a))
                .put(even(1.35))
                .turn(rx(-0.15) * ry(0.3))
                .at(-0.45, 0.42, -0.15)
                .and(pack(rgb(0x4f7fb8)).put(even(1.2)).turn(rz(-1.25)).turn(ry(-0.4)).at(0.45, 0.28, -0.35))
                .and(coil.at(0.28, 0.0, 0.50))
                .and(tube(&[(vec3(0.0, 0.05, 0.60), 0.05), (vec3(-0.35, 0.05, 0.75), 0.05), (vec3(-0.62, 0.05, 0.55), 0.05), (vec3(-0.90, 0.05, 0.72), 0.04)], 5, rgb(0xe8cc8a)))
                .and(axe.turn(rz(0.35)).at(0.95, 0.0, -0.10));
            vec![place]
        }
        // A held breath: leaves that hang in the air.
        4 => {
            let base = stones(6, 0.70, 0.17, rgb(0xb8a8cc)).and(pool(0.60, 0.05, rgb(0xd8d0f0)));
            let leaves = many(18, |n| {
                let k = n as f32;
                let (a, r) = (k * 0.75, 0.78 - 0.024 * k);
                let c = [rgb(0xf0a8b8), rgb(0x3f8a90), rgb(0xf4e4c0)][n % 3];
                leaf(0.44, 0.24, 0.06, c).turn(rz(k) * rx(-0.4)).turn(ry(a + 1.2)).at(a.sin() * r, 0.28 + 0.095 * k, a.cos() * r)
            });
            vec![base.and(leaves), ball(Vec3::splat(0.26), 1, glow(0xe8f4ff, 1.1)).at(0.0, 1.0, 0.0)]
        }
        // Hanging lights.
        5 => {
            let branch = |s: f32| tube(&[(vec3(s * 0.95, 0.0, -0.35), 0.14), (vec3(s * 0.90, 0.9, -0.35), 0.10), (vec3(s * 0.60, 1.60, -0.20), 0.08), (vec3(0.0, 1.92, 0.0), 0.05)], 6, rgb(0x6a5a80));
            let bar = branch(1.0).and(branch(-1.0)).and(tube(&[(vec3(-0.40, 1.72, -0.10), 0.04), (vec3(-0.20, 1.85, 0.45), 0.02)], 4, rgb(0x6a5a80)));
            let light = glow(0xffe8a0, 1.8);
            let string = |n: usize| {
                let k = n as f32;
                let (x, z) = ((k - 8.0) * 0.092, (k * 2.1).sin() * 0.28);
                let top = 1.88 - x * x * 0.6;
                let long = 0.45 + 0.35 * (k * 1.7).sin().abs() + 0.25 * (n % 2) as f32;
                tube(&[(vec3(x, top, z * 0.3), 0.008), (vec3(x, top - long, z), 0.008)], 3, rgb(0xd8d0f0)).and(ball(vec3(0.075, 0.09, 0.075), 0, [glow(0xffb0e0, 1.6), light, light][n % 3]).at(x, top - long - 0.05, z))
            };
            let mut even_ones = Clay::default();
            let mut odd = Clay::default();
            for n in 0..17 {
                let half = if n % 2 == 0 { &mut even_ones } else { &mut odd };
                half.add(&string(n), Affine3A::IDENTITY);
            }
            vec![bar, even_ones, odd]
        }
        // Someone breathing behind the wall.
        6 => {
            let wall = many(9, |n| {
                let a = n as f32 / 9.0 * TAU;
                ball(vec3(0.34, 0.30, 0.24), 1, [rgb(0xd8b0cc), rgb(0xc09abc), rgb(0xe8c8dc)][n % 3]).rough(0.03, n as u32 + 1).at(a.cos() * 0.82, 0.98 + a.sin() * 0.78, 0.0)
            })
            .and(block(vec3(1.7, 0.30, 0.42), rgb(0xa884ac)).rough(0.05, 2).at(0.0, 0.13, 0.0));
            // A thin place in it, with a seam.
            let skin = ball(vec3(0.66, 0.66, 0.30), 2, glow(0xf0a0b8, 0.35))
                .and(tube(&[(vec3(-0.05, 0.50, 0.22), 0.02), (vec3(0.04, 0.2, 0.31), 0.035), (vec3(-0.04, -0.15, 0.32), 0.035), (vec3(0.03, -0.48, 0.23), 0.02)], 4, glow(0xffe0a0, 1.3)))
                .and(many(4, |n| tube(&[(vec3(-0.13, 0.34 - 0.22 * n as f32, 0.28), 0.02), (vec3(0.13, 0.30 - 0.22 * n as f32, 0.28), 0.02)], 3, rgb(0x6a4a72)).at(0.0, 0.0, 0.035)));
            vec![wall.at(0.0, 0.0, -0.3), skin]
        }
        // A whale's rib.
        7 => {
            let ivory = rgb(0xf8ecd4);
            let rib = tube(
                &[(vec3(-1.45, 0.16, 0.35), 0.17), (vec3(-0.95, 0.24, -0.10), 0.20), (vec3(-0.20, 0.30, -0.32), 0.20), (vec3(0.55, 0.28, -0.20), 0.17), (vec3(1.10, 0.20, 0.20), 0.12), (vec3(1.40, 0.10, 0.62), 0.04)],
                8,
                ivory,
            )
            .and(ball(vec3(0.24, 0.22, 0.28), 1, ivory).at(-1.48, 0.18, 0.40))
            // Carvings.
            .and(many(7, |n| {
                let x = n as f32 * 0.16 - 0.70;
                block(vec3(0.035, 0.04, 0.17), rgb(0x8a5a4a)).turn(ry([0.4, -0.4, 0.0][n % 3])).at(x, 0.485 - 0.02 * (x + 0.2).abs(), -0.24)
            }));
            let more = tube(&[(vec3(0.20, 0.0, 0.70), 0.13), (vec3(0.28, 0.62, 0.66), 0.11), (vec3(0.10, 1.05, 0.42), 0.03)], 7, shade(ivory, 0.92))
                .and(tube(&[(vec3(-0.55, 0.0, 0.62), 0.11), (vec3(-0.60, 0.40, 0.60), 0.09), (vec3(-0.48, 0.66, 0.46), 0.03)], 6, shade(ivory, 0.88)))
                .at(0.0, 0.0, -0.95);
            vec![rib.and(more)]
        }
        // The swallowed house.
        8 => vec![
            house(1.25).turn(rz(-0.08)).at(0.0, -0.02, -0.15).and(stones(5, 0.95, 0.15, rgb(0xa88a58))).and(pool(1.0, 0.03, rgb(0x6a5a2c))),
            lamp_clay(LAMP),
        ],
        // Acid bath.
        9 => vec![
            pool(0.90, 0.10, ACID)
                .and(stones(11, 0.98, 0.20, rgb(0x8a6a50)))
                .and(ball(vec3(0.15, 0.11, 0.13), 0, glow(0xf4ffff, 1.6)).at(0.18, 0.14, 0.25))
                .and(tube(&[(vec3(-0.75, 0.08, -0.45), 0.07), (vec3(-0.45, 0.45, -0.55), 0.06), (vec3(-0.35, 0.72, -0.40), 0.015)], 5, BONE)),
            ball(Vec3::splat(0.13), 0, glow(0xe0ff80, 1.2)),
        ],
        // The small heart.
        10 => {
            let vein = tube(&[(vec3(-0.70, 0.0, -0.40), 0.36), (vec3(-0.62, 0.7, -0.45), 0.27), (vec3(-0.45, 1.4, -0.50), 0.25), (vec3(-0.65, 2.1, -0.60), 0.27)], 8, rgb(0xa03a78))
                .and(tube(&[(vec3(-0.55, 0.95, -0.30), 0.10), (vec3(-0.15, 1.05, -0.05), 0.08), (vec3(0.15, 0.98, 0.10), 0.05)], 6, rgb(0xd0588a)))
                .and(tube(&[(vec3(-0.55, 0.45, -0.30), 0.09), (vec3(-0.05, 0.22, 0.05), 0.07), (vec3(0.30, 0.45, 0.15), 0.04)], 6, rgb(0xd0588a)))
                .and(tube(&[(vec3(0.72, 0.0, 0.0), 0.13), (vec3(0.62, 0.35, 0.05), 0.09), (vec3(0.42, 0.50, 0.12), 0.04)], 6, rgb(0xa03a78)));
            let heart = cut(&heart_edge(0.72), (0.0, 0.05), 0.26, glow(0xff5a78, 1.2)).and(tube(&[(vec3(0.03, 0.18, 0.0), 0.05), (vec3(0.08, 0.38, 0.0), 0.04)], 5, rgb(0xffb0a4)));
            vec![vein, heart]
        }
        // A guard asleep.
        11 => {
            let (frost, blue) = (rgb(0xcfe4ff), rgb(0x6a8ac8));
            let niche = tube(&arch(0.92, 2.15, 6).iter().map(|p| (*p, 0.17)).collect::<Vec<_>>(), 6, rgb(0xb8485a))
                .and(block(vec3(1.9, 0.14, 0.9), rgb(0x8a3048)).at(0.0, 0.05, 0.10))
                .at(0.0, 0.0, -0.30);
            let lid = |x: f32| tube(&[(vec3(x - 0.07, 0.03, 0.0), 0.012), (vec3(x, -0.01, 0.02), 0.02), (vec3(x + 0.07, 0.03, 0.0), 0.012)], 3, INK);
            let guard = lathe(&[(0.0, 0.10), (0.10, 0.19), (0.42, 0.15), (0.80, 0.24), (1.02, 0.30), (1.24, 0.18)], 7, frost)
                .and(lathe(&[(0.40, 0.17), (0.48, 0.175)], 7, blue))
                .and(lid(0.12).and(lid(-0.12)).turn(rx(-0.4)).at(0.0, 1.06, 0.29))
                // Its arms hang down while it sleeps.
                .and(tube(&[(vec3(0.20, 1.02, 0.0), 0.15), (vec3(0.50, 0.95, 0.12), 0.14), (vec3(0.56, 0.52, 0.30), 0.16)], 6, frost).and(tube(&[(vec3(0.53, 0.80, 0.18), 0.165), (vec3(0.55, 0.70, 0.22), 0.165)], 6, blue)).both());
            let shield = lathe(&[(-0.04, 0.36), (0.03, 0.38), (0.09, 0.22), (0.12, 0.0)], 8, rgb(0xf6faff)).and(ball(Vec3::splat(0.08), 0, glow(0x7ab8ff, 1.0)).at(0.0, 0.12, 0.0)).turn(rx(1.15)).at(0.52, 0.36, 0.68);
            vec![niche.and(shield), guard, ball(Vec3::splat(0.07), 0, glow(0xe8f4ff, 0.9))]
        }
        // Two spirits: one of fire, one of night.
        12 => {
            let circle = stones(9, 0.95, 0.13, STONE);
            vec![circle, spirit(true), spirit(false)]
        }
        // The toll.
        13 => {
            let planks = many(9, |n| {
                let k = n as f32 - 4.0;
                block(vec3(0.24, 0.07, 0.78), shade(rgb(0xb07a4c), [1.0, 0.8, 1.15][n % 3])).turn(rz(-0.085 * k)).at(k * 0.27, 0.52 - 0.022 * k * k, -0.35)
            });
            let rails = [0.02f32, -0.72].into_iter().fold(Clay::default(), |c, z| {
                let points: Vec<_> = (0..5).map(|n| (vec3((n as f32 - 2.0) * 0.54, 0.98 - 0.09 * (n as f32 - 2.0).powi(2), z), 0.035)).collect();
                c.and(tube(&points, 4, WOOD)).and(many(3, |n| lathe(&[(0.05, 0.045), (0.95, 0.04)], 4, shade(WOOD, 0.8)).at((n as f32 - 1.0) * 1.0, -0.10 * (n as f32 - 1.0).abs(), z)))
            });
            let water = block(vec3(1.2, 0.03, 2.1), rgb(0x1c1428)).at(0.0, 0.02, 0.05);
            // Someone below holds up a hand.
            vec![planks.and(rails).and(water), toll_hand()]
        }
        // A clean spring.
        14 => vec![
            pool(0.72, 0.14, WATER)
                .and(pool(0.44, 0.15, glow(0xa8ecff, 0.9)))
                .and(stones(10, 0.84, 0.20, rgb(0xb0a8b8)).top(MOSS, 0.85))
                .and(slab(0.80, 1.15, STONE).top(MOSS, 0.6).at(0.0, 0.0, -0.92))
                .and(tube(&[(vec3(0.0, 0.92, -0.72), 0.09), (vec3(0.0, 0.85, -0.52), 0.09), (vec3(0.0, 0.45, -0.42), 0.075), (vec3(0.0, 0.14, -0.40), 0.10)], 6, glow(0xc8f4ff, 0.8)))
                .and(many(3, |n| leaf(0.45, 0.12, 0.10, rgb(0x7ac860)).turn(rx(-1.0)).turn(ry(n as f32 - 1.0)).at(-0.78, 0.10, -0.25))),
            lathe(&[(-0.02, 0.10), (0.02, 0.10)], 7, glow(0xffd860, 1.8)),
        ],
        // Marks on the wall.
        _ => {
            let mark = |x: f32, y: f32, c: Paint| block(vec3(0.045, 0.24, 0.05), c).turn(rz(((x * 13.0 + y * 7.0).sin()) * 0.10)).at(x, y, 0.17);
            let cut = rgb(0x3a2c40);
            let rows = many(5, |g| {
                let (x, y) = ([-0.62, -0.05, 0.52][g % 3], [1.42, 0.98][g / 3]);
                many(4, |n| mark(x - 0.15 + 0.10 * n as f32, y, cut)).and(block(vec3(0.46, 0.045, 0.06), cut).turn(rz(0.42)).at(x, y, 0.175))
            });
            let last = many(3, |n| mark(0.40 + 0.11 * n as f32, 0.98, if n == 2 { glow(0xffd070, 1.8) } else { cut }));
            let wall = slab(1.95, 1.80, STONE).rough(0.02, 3).top(MOSS, 0.6);
            let place = wall.and(rows.and(last).at(0.0, 0.0, 0.05)).turn(rx(-0.18)).at(0.0, 0.0, -0.30);
            let candle = lathe(&[(0.0, 0.07), (0.20, 0.06)], 6, BONE).at(0.0, 0.05, 0.0).and(pool(0.14, 0.05, BONE));
            vec![place.and(candle.at(0.62, 0.0, 0.45)).and(tube(&[(vec3(-0.45, 0.05, 0.50), 0.045), (vec3(-0.12, 0.05, 0.62), 0.045)], 5, WOOD)).and(needle(vec3(-0.12, 0.05, 0.62), vec3(0.24, 0.0, 0.08), 0.05, STONE, BONE)), flame(0.28)]
        }
    }
}

// ---- things on the ground ----

/// The body, a foot and the pole.
fn bearer() -> [Clay; 3] {
    let (coat, hood, beard, skin) = (rgb(0x3f78c8), rgb(0xe0503c), rgb(0xfff6e8), rgb(0xf0b890));
    let body = lathe(&[(0.10, 0.25), (0.16, 0.26), (0.40, 0.19), (0.54, 0.13)], 8, coat)
        .and(lathe(&[(0.09, 0.27), (0.15, 0.27)], 8, rgb(0xf0d890)))
        .and(ball(vec3(0.175, 0.17, 0.165), 1, skin).at(0.0, 0.66, 0.04))
        .and(eyes(0.07, 0.68, 0.175, 0.03))
        .and(ball(Vec3::splat(0.045), 0, rgb(0xf09070)).at(0.0, 0.64, 0.21))
        .and(ball(vec3(0.16, 0.17, 0.09), 1, beard).at(0.0, 0.52, 0.17))
        .and(needle(vec3(0.0, 0.45, 0.19), vec3(0.0, -0.22, 0.04), 0.11, beard, beard))
        // A cap that hangs over, with a bobble.
        .and(lathe(&[(0.70, 0.19), (0.76, 0.20)], 8, beard))
        .and(tube(&[(vec3(0.0, 0.76, 0.02), 0.175), (vec3(0.0, 0.90, -0.04), 0.11), (vec3(0.0, 0.92, -0.18), 0.05)], 7, hood))
        .and(ball(Vec3::splat(0.06), 1, beard).at(0.0, 0.90, -0.23))
        .and(tube(&[(vec3(0.15, 0.47, 0.03), 0.07), (vec3(0.23, 0.37, 0.13), 0.055), (vec3(0.27, 0.45, 0.25), 0.05)], 5, coat).and(ball(Vec3::splat(0.06), 0, skin).at(0.27, 0.47, 0.27)).both())
        .and(pack(rgb(0xa86c40)).put(even(0.62)).turn(ry(PI)).at(0.0, 0.42, -0.24));
    let foot = ball(vec3(0.085, 0.075, 0.13), 0, rgb(0x5a3a34)).at(0.0, 0.07, 0.03);
    let pole = tube(&[(vec3(0.0, -0.45, 0.0), 0.035), (vec3(0.0, 0.95, 0.0), 0.03), (vec3(0.0, 1.10, 0.10), 0.028), (vec3(0.0, 1.10, 0.28), 0.02)], 5, WOOD);
    [body, foot, pole]
}

/// The pieces of a plate of radius 1.
fn plate(seed: u32) -> Vec<(Vec3, Clay)> {
    const SIDES: usize = 5;
    let mut dice = Dice(seed * 7_919);
    let paint = rgb(0xc4b49c);
    let point = |a: f32, r: f32| vec3(a.sin() * r, 0.0, a.cos() * r);
    let turn = seed as f32 * 1.3;
    let inner: Vec<Vec3> = (0..SIDES).map(|n| point(turn + (n as f32 + dice.range(-0.22, 0.22)) * TAU / SIDES as f32, dice.range(0.30, 0.50))).collect();
    let outer: Vec<Vec3> = (0..SIDES * 2).map(|n| point(turn + (n as f32 + dice.range(-0.2, 0.2)) * TAU / (2 * SIDES) as f32, dice.range(0.90, 1.0))).collect();
    let mut pieces = vec![inner.clone()];
    for n in 0..SIDES {
        let m = (n + 1) % SIDES;
        pieces.push(vec![inner[n], outer[2 * n], outer[2 * n + 1], outer[(2 * n + 2) % (2 * SIDES)], inner[m]]);
    }
    let piece = |(n, edge): (usize, &Vec<Vec3>)| {
        let middle = edge.iter().sum::<Vec3>() / edge.len() as f32;
        let paint = shade(paint, [1.0, 0.92, 1.08, 0.97, 0.88, 1.04][n % 6]);
        let mut clay = Clay::default();
        let (low, high) = (|p: Vec3| p - middle + Vec3::Y * 0.02, |p: Vec3| (p - middle) * 0.93 + Vec3::Y * 0.09);
        for i in 0..edge.len() {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            clay.quad(low(a), low(b), high(b), high(a), shade(paint, 0.62));
            clay.tri(high(a), high(b), Vec3::Y * 0.10, paint);
        }
        (middle, clay)
    };
    pieces.iter().enumerate().map(piece).collect()
}

/// A stone of the wall that Cairn raises.
fn wall_stone(seed: u32) -> Clay {
    let mut dice = Dice(seed * 6_301);
    let stone = rgb([0x8f8799, 0x9a92a2, 0x847c90, 0x948a94][seed as usize % 4]);
    let lean = dice.range(-0.07, 0.07);
    let high = dice.range(0.84, 0.98);
    lathe(&[(-0.05, 0.36), (0.20, 0.38), (high * 0.72, 0.30), (high, 0.17)], 6, stone)
        .put(size(1.0, 1.0, 0.80))
        .rough(0.05, seed)
        .top(rgb(0x62a05e), 0.62)
        .turn(ry(seed as f32 * 1.1) * rz(lean))
        .and(tube(&[(vec3(-0.12, 0.12, 0.31), 0.03), (vec3(0.03, 0.34, 0.31), 0.035), (vec3(-0.03, 0.52, 0.28), 0.03), (vec3(0.08, 0.70, 0.22), 0.01)], 3, glow(0x58e6e0, 1.8)))
        .and(stones(4, 0.36, 0.11, shade(stone, 0.8)))
}

/// A thorn bush of radius 1: its middle and one stem.
fn bush() -> [Clay; 2] {
    let (green, dark, thorn) = (rgb(0x4f9a4a), rgb(0x2c5c40), rgb(0xffe0a8));
    let middle = many(3, |n| {
        let a = n as f32 * 2.1;
        ball(vec3(0.38, 0.34, 0.36), 1, if n % 2 == 0 { dark } else { shade(green, 0.8) }).rough(0.06, n as u32).at(a.sin() * 0.21, 0.24, a.cos() * 0.21)
    });
    let points = [vec3(0.0, 0.05, 0.10), vec3(0.03, 0.62, 0.34), vec3(0.0, 0.66, 0.72), vec3(0.06, 0.22, 0.98)];
    let stem = tube(&[(points[0], 0.085), (points[1], 0.075), (points[2], 0.055), (points[3], 0.015)], 4, green).and(many(6, |n| {
        let k = 0.4 + n as f32 * 0.44;
        let (i, f) = (k as usize, k.fract());
        let p = points[i].lerp(points[i + 1], f);
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        needle(p, vec3(0.17 * side, 0.12, 0.04), 0.05, thorn, thorn)
    }));
    [middle, stem]
}

impl Props {
    pub fn all(&self) -> impl Iterator<Item = &Clay> {
        let few: [&[Clay]; 20] = [
            &self.grub, &self.queen, &self.lantern, &self.bell, &self.fire, &self.merchant, &self.nerve, &self.gate, &self.orbs,
            &self.bearer, &self.walls, &self.bush, &self.doll, &self.climber, &self.rope, &self.omen, &self.spirits,
            &self.doors[0], &self.doors[1], &self.doors[2],
        ];
        (few.into_iter().flatten())
            .chain(&self.doors[3])
            .chain(self.shrines.iter().flatten())
            .chain(self.plates.iter().flatten().map(|p| &p.1))
            .chain([&self.below])
    }

    /// An old climber who carries a light through the room. `steps` is the distance walked, `hurt` is 1 at a hit and
    /// falls to 0.
    pub fn bearer(&self, s: &mut Stage, root: Affine3A, time: f32, steps: f32, hurt: f32) {
        let flash = [1.0, 0.35, 0.25, 0.7 * hurt];
        let [body, foot, pole] = &self.bearer;
        let a = steps * 7.0;
        for side in [1.0f32, -1.0] {
            let a = if side > 0.0 { a } else { a + PI };
            s.draw(foot, root * at(side * 0.11, a.cos().max(0.0) * 0.09, a.sin() * 0.13), flash);
        }
        // He waddles, and ducks when something hits him.
        let duck = 1.0 - 0.22 * hurt;
        let trunk = root * bone(vec3(0.0, a.cos().abs() * 0.04, 0.0), rz(a.sin() * 0.08) * rx(0.08 + 0.25 * hurt)) * size(2.0 - duck, duck + 0.012 * (time * 2.0).sin(), 2.0 - duck);
        s.draw(body, trunk, flash);
        let staff = trunk * bone(vec3(0.29, 0.48, 0.28), rx(0.05 + 0.10 * a.sin()) * rz(-0.06));
        s.draw(pole, staff, flash);
        s.draw(&self.lantern[1], staff * bone(vec3(0.0, 1.08, 0.28), rz((time * 2.6).sin() * 0.14) * rx(0.20 * a.cos())), PLAIN);
    }

    /// A loose plate of shell with radius `size`. `crack` is 0 while it is whole and 1 when it falls.
    pub fn plate(&self, s: &mut Stage, root: Affine3A, size: f32, crack: f32, seed: u32) {
        let wide = |k: f32| Affine3A::from_scale(vec3(size * k, 1.0, size * k));
        s.draw(&self.below, root * wide(1.0), [1.0, 0.32, 0.08, crack.min(1.0)]);
        for (n, (middle, piece)) in self.plates[seed as usize % self.plates.len()].iter().enumerate() {
            // Every piece shakes in its own way.
            let shake = |a: f32| (crack * 160.0 + n as f32 * a).sin() * crack;
            let place = *middle * size * (1.0 + 0.05 * crack) + vec3(shake(1.7) * 0.018, -0.03 * crack * crack, shake(2.9) * 0.018);
            s.draw(piece, root * bone(place, rx(shake(2.3) * 0.035) * rz(shake(3.7) * 0.035)) * wide(0.985 - 0.17 * crack), PLAIN);
        }
    }

    /// The climber with the yellow coat on her way. `steps` is the distance walked.
    pub fn climber(&self, s: &mut Stage, root: Affine3A, time: f32, steps: f32) {
        let a = steps * 6.0;
        for side in [1.0f32, -1.0] {
            let a = if side > 0.0 { a } else { a + PI };
            s.draw(&self.climber[1], root * bone(vec3(side * 0.12, a.cos().max(0.0) * 0.07, a.sin() * 0.13), rx(-0.35 * a.sin())), PLAIN);
        }
        s.draw(&self.climber[0], root * bone(vec3(0.0, a.cos().abs() * 0.04 + 0.008 * (time * 2.0).sin(), 0.0), rz(a.sin() * 0.05) * rx(0.06)), PLAIN);
    }

    /// The end of the rope that the hero came down on, over a heap of broken shell.
    pub fn rope(&self, s: &mut Stage, root: Affine3A, time: f32) {
        s.draw(&self.rope[0], root, PLAIN);
        // It hangs from far above.
        let swing = rz(0.018 * (time * 1.1).sin()) * rx(0.014 * (time * 0.9).cos());
        s.draw(&self.rope[1], root * bone(Vec3::Y * 9.0, swing) * at(0.0, -9.0, 0.0), PLAIN);
    }

    /// The stone where a run gets an omen.
    pub fn omen(&self, s: &mut Stage, root: Affine3A, time: f32) {
        s.draw(&self.omen[0], root, PLAIN);
        let faint = 0.45 + 0.35 * (time * 1.3).sin();
        s.draw(&self.omen[1], root, [0.45, 0.28, 0.16, 0.6 * (1.0 - faint)]);
    }

    /// The first spirit, by its number in `SPIRITS`, with its gift.
    pub fn spirit(&self, s: &mut Stage, root: Affine3A, time: f32, spirit: u8) {
        let n = (spirit as usize).min(7);
        s.draw(&self.spirits[0], root, PLAIN);
        let bob = 0.05 * (time * 1.8).sin();
        s.draw(&self.spirits[n + 1], root * bone(vec3(0.0, 1.05 + bob, -0.22), rx(-0.16) * rz(0.04 * (time * 1.1).sin())), PLAIN);
        s.draw(&self.orbs[n], root * bone(vec3(0.0, 0.72 + 0.04 * (time * 2.3).sin(), 0.48), rx(-0.45) * ry(0.35 * (time * 0.9).sin())) * even(0.62), PLAIN);
    }

    /// A straw figure that creatures attack. `hurt` is 1 at a hit and falls to 0.
    pub fn doll(&self, s: &mut Stage, root: Affine3A, time: f32, hurt: f32) {
        let flash = [1.0, 0.95, 0.8, 0.5 * hurt];
        s.draw(&self.doll[0], root, flash);
        let sway = 0.05 * (time * 2.2).sin() + 0.38 * hurt * (time * 21.0).sin();
        s.draw(&self.doll[1], root * bone(Vec3::ZERO, rz(sway) * rx(-0.22 * hurt)), flash);
    }

    /// One stone of a wall, about 0.4 in radius.
    pub fn wall_stone(&self, s: &mut Stage, root: Affine3A, seed: u32) {
        s.draw(&self.walls[seed as usize % self.walls.len()], root, PLAIN);
    }

    /// A thorn bush with radius `size`.
    pub fn bush(&self, s: &mut Stage, root: Affine3A, time: f32, size: f32) {
        let root = root * Affine3A::from_scale(vec3(size, size.min(1.0), size));
        s.draw(&self.bush[0], root, PLAIN);
        for n in 0..6 {
            let k = n as f32;
            let place = Affine3A::from_quat(ry(k * TAU / 6.0 + 0.2) * rx(0.05 * (time * 1.7 + k * 2.1).sin()));
            s.draw(&self.bush[1], root * place * even(0.86 + 0.07 * (k * 1.9).sin()), PLAIN);
        }
    }

    /// A small friend that fights for a hero.
    pub fn grub(&self, s: &mut Stage, root: Affine3A, time: f32) {
        let wave = |k: f32| (time * 9.0 - k * 1.3).sin().max(0.0) * 0.07;
        let [head, part, ring] = &self.grub;
        s.draw(part, root * at(0.0, 0.12 + wave(3.0), -0.32) * even(0.75), PLAIN);
        s.draw(ring, root * at(0.0, 0.14 + wave(2.0), -0.18), PLAIN);
        s.draw(part, root * at(0.0, 0.15 + wave(1.0), -0.03), PLAIN);
        s.draw(head, root * bone(vec3(0.0, 0.23 + wave(0.0), 0.15), rx(-0.2) * rz((time * 4.0).sin() * 0.08)), PLAIN);
    }

    pub fn queen(&self, s: &mut Stage, root: Affine3A, time: f32) {
        let breath = (time * 2.0).sin() * 0.03;
        s.draw(&self.queen[0], root * size(1.0 + breath, 1.0 - breath, 1.0 + breath), PLAIN);
        let flap = 0.35 + (time * 11.0).sin() * 0.3;
        for side in [1.0f32, -1.0] {
            s.draw(&self.queen[1], root * bone(vec3(side * 0.16, 0.62, -0.12), rz(side * flap) * ry(side * (PI / 2.0 + 0.5))), PLAIN);
        }
    }

    /// Wisp's lantern on a crooked post.
    pub fn lantern(&self, s: &mut Stage, root: Affine3A, time: f32) {
        s.draw(&self.lantern[0], root, PLAIN);
        s.draw(&self.lantern[1], root * bone(vec3(0.02, 1.28, 0.36), rz((time * 2.4).sin() * 0.18) * rx((time * 1.9).cos() * 0.10)), PLAIN);
    }

    /// Knell's bell in its frame. `ring` is 1 at a stroke, falling to 0.
    pub fn bell(&self, s: &mut Stage, root: Affine3A, time: f32, ring: f32, iron: bool) {
        s.draw(&self.bell[0], root, PLAIN);
        let swing = (time * 9.0).sin() * 0.55 * ring;
        s.draw(&self.bell[if iron { 2 } else { 1 }], root * bone(vec3(0.0, 1.32, 0.0), rx(swing)) * even(1.0 + 0.10 * ring), PLAIN);
    }

    /// A camp fire with blankets around it.
    pub fn fire(&self, s: &mut Stage, root: Affine3A, time: f32) {
        s.draw(&self.fire[0], root, PLAIN);
        for (n, (x, z, k)) in [(0.0, 0.0, 1.0), (0.13, 0.07, 0.65), (-0.12, 0.05, 0.6)].into_iter().enumerate() {
            let f = time * (7.0 + n as f32) + n as f32 * 2.0;
            let place = bone(vec3(x, 0.10, z), ry(f * 0.3) * rz(f.sin() * 0.10));
            s.draw(&self.fire[1], root * place * size(k, k * (1.0 + 0.18 * (f * 1.3).sin()), k), PLAIN);
        }
    }

    pub fn merchant(&self, s: &mut Stage, root: Affine3A, time: f32) {
        let root = root * Affine3A::from_quat(ry(0.42));
        let [body, head, stalk, lamp] = &self.merchant;
        let breath = (time * 1.6).sin();
        s.draw(body, root * size(1.0, 1.0 + 0.008 * breath, 1.0), PLAIN);
        let neck = root * bone(vec3(0.0, 0.70 + 0.02 * breath, 0.92), rx(-0.18 + 0.05 * breath) * ry((time * 0.7).sin() * 0.25));
        s.draw(head, neck, PLAIN);
        for side in [1.0f32, -1.0] {
            let look = (time * 1.1 + side).sin() * 0.12;
            s.draw(stalk, neck * bone(vec3(side * 0.15 - 0.03, 0.10, 0.12), rz(-side * 0.42 + look)), PLAIN);
            s.draw(lamp, root * bone(vec3(side * 0.70, 1.50, 0.02), rz((time * 1.8 + side).sin() * 0.12)) * even(0.8), PLAIN);
        }
    }

    /// The place of an event, by its number in `EVENTS`.
    pub fn shrine(&self, s: &mut Stage, root: Affine3A, time: f32, event: u8) {
        let event = (event as usize).min(self.shrines.len() - 1);
        let parts = &self.shrines[event];
        s.draw(&parts[0], root, PLAIN);
        let breath = (time * 1.5).sin();
        let mut put = |n: usize, place: Affine3A| s.draw(&parts[n], root * place, PLAIN);
        match event {
            0 => {
                let fall = (time * 0.7).fract();
                put(1, at(-0.02, 0.66 - 0.60 * fall * fall, 0.06) * even(0.6 + 0.6 * (1.0 - fall)));
            }
            1 => put(1, bone(vec3(0.0, 0.50, 0.0), rz(0.22 + 0.05 * (time * 6.0).sin() * (time * 0.8).sin().max(0.0)) * rx(0.15))),
            4 => put(1, even(1.0) * at(0.0, 0.03 * breath, 0.0)),
            5 => {
                put(1, bone(Vec3::ZERO, rx(0.025 * breath)));
                put(2, bone(Vec3::ZERO, rx(-0.03 * (time * 1.2).cos())));
            }
            6 => put(1, at(0.0, 0.98, -0.28) * size(1.0, 1.0, 1.0 + 0.55 * breath)),
            8 => put(1, bone(vec3(-0.68, 0.98, 0.52), rz(0.10 * breath))),
            9 => {
                for n in 0..4 {
                    let k = (time * 0.6 + n as f32 * 0.27).fract();
                    let a = n as f32 * 1.9;
                    put(1, at(a.sin() * 0.5, 0.06 + 0.10 * k, a.cos() * 0.45) * even(k * (1.2 - 0.2 * n as f32)));
                }
            }
            10 => {
                let beat = (time * 5.5).sin().max(0.0).powi(4);
                put(1, bone(vec3(0.30, 0.80, 0.22), ry(0.15 * breath) * rx(-0.35)) * even(1.0 + 0.16 * beat));
            }
            11 => {
                put(1, size(1.0, 1.0 + 0.02 * breath, 1.0) * at(0.0, 0.10, -0.12));
                // Its breath rises.
                for n in 0..3 {
                    let k = (time * 0.3 + n as f32 / 3.0).fract();
                    put(2, at(0.30 + 0.20 * k, 1.35 + 0.65 * k, 0.30) * even(0.5 + 0.9 * k));
                }
            }
            12 => {
                for (n, side) in [(1, 1.0f32), (2, -1.0)] {
                    let bob = (time * 2.3 + side).sin() * 0.08;
                    let nag = (time * 5.0 + side * 1.5).sin().max(0.0) * 0.14;
                    put(n, bone(vec3(-side * 0.50, 1.0 + bob, 0.05), ry(side * 0.85) * rx(nag)));
                }
            }
            13 => put(1, bone(vec3(0.0, 0.08 + 0.03 * breath, 0.62), rz(0.10 * (time * 1.9).sin()))),
            14 => put(1, bone(vec3(0.18, 0.17, 0.22), rx(0.15 * breath) * rz(0.12 * (time * 1.1).cos()))),
            15 => put(1, at(0.62, 0.24, 0.45) * size(1.0, 1.0 + 0.15 * (time * 9.0).sin(), 1.0)),
            16 => {
                let hop = (time * 5.0).sin().max(0.0) * (time * 0.9).sin().max(0.0) * 0.08;
                put(1, bone(vec3(0.0, 0.62 + hop, 0.0), ry(0.30 * (time * 0.8).sin()) * rx(-0.30) * rz(0.10 * breath)));
            }
            17 => put(1, bone(vec3(0.12, 1.66, 0.14), rz(0.07 * breath) * rx(0.03 * (time * 1.1).cos()))),
            18 => {
                // Three knocks, then a pause.
                let clock = time.rem_euclid(3.2);
                let mut jolt = 0.0f32;
                for n in 0..3 {
                    let k = clock - 0.4 * n as f32;
                    if (0.0..0.9).contains(&k) {
                        jolt = jolt.max(1.0 - k * 4.0);
                        put(2, bone(vec3(0.0, 0.98, 0.02), rx(-0.2)) * size(0.45 + 0.55 * k, 0.45 + 0.55 * k, 1.0 - k));
                    }
                }
                put(1, at(0.0, 0.98, -0.22 + 0.10 * jolt.max(0.0)));
            }
            19 => {
                // They nod together.
                let nod = 0.05 + 0.16 * (time * 2.6).sin().max(0.0);
                for (n, side) in [(1, 1.0f32), (2, -1.0)] {
                    put(n, bone(vec3(-side * 0.38, 0.98 + 0.05 * breath, 0.0), ry(side * 0.10) * rx(nod - 0.15)));
                }
            }
            20 => put(1, bone(vec3(0.0, 0.04 * breath, -0.05), ry(0.12 * (time * 0.9).sin()) * rz(0.07 * (time * 1.7).sin()))),
            21 => put(1, bone(vec3(-0.68, 0.98, 0.26), rz(0.12 * breath) * rx(0.06 * (time * 1.2).cos()))),
            22 => put(1, bone(vec3(-0.22, 0.62, -0.18), rx(0.04 + 0.02 * breath) * ry(0.10 * (time * 0.6).sin()))),
            23 => put(1, bone(vec3(-0.44, 1.92, -0.12), rz(-0.34 + 0.05 * (time * 1.3).sin()) * rx(-0.06))),
            24 => {
                for (n, (x, z, r)) in RAIN.into_iter().enumerate() {
                    let k = (time * 0.9 + n as f32 * 0.37).fract();
                    if k < 0.5 {
                        put(1, at(x, 0.15 + 1.9 * (1.0 - 4.0 * k * k), z));
                    } else {
                        let k = 2.0 * k - 1.0;
                        put(2, at(x, 0.08, z) * size(r * (0.2 + 0.6 * k), 0.4 * r * (1.0 - k), r * (0.2 + 0.6 * k)));
                    }
                }
            }
            25 => {
                for n in 0..3 {
                    let k = (time * 0.13 + n as f32 / 3.0).fract();
                    let a = n as f32 * 2.2;
                    let sway = (time * 1.6 + a).sin();
                    put(n + 1, bone(vec3(a.sin() * 0.6 + 0.18 * sway, 1.65 - 1.25 * k, a.cos() * 0.5), ry(a + time * 0.4) * rz(0.5 * sway)));
                }
            }
            26 => {
                // The holes blow one after the other.
                for (n, x) in PIPE.into_iter().enumerate() {
                    let k = (time * 0.8 + n as f32 * 0.4).fract();
                    let wrong = n == PIPE_WRONG;
                    let shake = if wrong { 0.05 * (time * 31.0).sin() } else { 0.0 };
                    put(1 + wrong as usize, at(x + shake, 1.20 + 0.60 * k, 0.16 + 0.25 * k) * even((0.4 + k) * (1.0 - k) * 1.8));
                }
            }
            28 => {
                for (n, (x, z)) in [(0.0, 0.36), (0.32, 0.10), (-0.32, 0.12), (0.0, -0.30)].into_iter().enumerate() {
                    let f = time * (7.0 + n as f32) + n as f32 * 2.0;
                    put(1, bone(vec3(x, 0.08, z), rz(f.sin() * 0.10)) * size(1.0, 1.0 + 0.2 * (f * 1.3).sin(), 1.0));
                }
                for n in 0..3 {
                    let k = (time * 0.4 + n as f32 / 3.0).fract();
                    put(2, at(0.12 * (k * 5.0 + n as f32 * 2.0).sin(), 1.0 + 0.9 * k, -0.05) * even((k * PI).sin()));
                }
            }
            29 => {
                let beat = (time * 5.5).sin().max(0.0).powi(4);
                put(1, bone(vec3(0.0, 0.98, -0.24), rx(-0.18)) * size(1.0 + 0.05 * beat, 1.0 + 0.05 * beat, 1.0 + 0.75 * beat));
            }
            31 => {
                // A light goes through the steps.
                let (x, z, a) = STEPS[(time * 2.2) as usize % STEPS.len()];
                put(1, bone(vec3(x, 0.066, z), ry(a)) * size(1.04, 1.0, 1.04));
            }
            _ => {}
        }
    }

    /// A glowing knot. `beat` is 1 at a heartbeat, falling to 0.
    pub fn nerve(&self, s: &mut Stage, root: Affine3A, time: f32, beat: f32) {
        s.draw(&self.nerve[1], root, PLAIN);
        let turn = ry(time * 0.5) * rx(0.35 + 0.1 * (time * 1.3).sin());
        s.draw(&self.nerve[0], root * bone(vec3(0.0, 0.84, 0.0), turn) * even(1.0 + 0.22 * beat), [1.0, 0.9, 1.0, 0.45 * beat]);
    }

    /// An arch that faces +z. `open` goes from 0 to 1; `paint` is the light of what is behind it.
    pub fn door(&self, s: &mut Stage, root: Affine3A, time: f32, open: f32, paint: Paint, world: u8) {
        let [frame, right, left] = &self.doors[(world as usize).min(3)];
        let open = ease(open);
        s.draw(frame, root, PLAIN);
        s.draw(&self.gate[0], root * at(0.0, 0.0, -0.16), [paint[0], paint[1], paint[2], 0.04 + 0.11 * open]);
        let light = mix(rgb(0x2a1c30), paint, open * (0.90 + 0.10 * (time * 3.0).sin()));
        s.draw(&self.gate[1], root * at(0.0, 0.0, 0.10), [light[0], light[1], light[2], 0.92]);
        // Closed, the leaves breathe a little. They open away from the room.
        let turn = 0.03 + 0.02 * (time * 1.4).sin() + 1.45 * open;
        // Lower when open, so they stay hidden behind the arch.
        let low = size(1.0, 1.0 - 0.45 * open, 1.0);
        s.draw(right, root * bone(vec3(HINGE, 0.0, 0.0), ry(-turn)) * low, PLAIN);
        s.draw(left, root * bone(vec3(-HINGE, 0.0, 0.0), ry(turn)) * low, PLAIN);
    }

    /// Floats in a door. The caller places it in the middle of the arch.
    pub fn orb(&self, s: &mut Stage, root: Affine3A, time: f32, what: Orb) {
        let n = match what {
            Orb::Spirit(n) => (n as usize).min(7),
            Orb::Relic => 8,
            Orb::Marrow => 9,
            Orb::Life => 10,
            Orb::Improve => 11,
            Orb::Elite => 12,
            Orb::Rest => 13,
            Orb::Shop => 14,
            Orb::Event => 15,
            Orb::Boss => 16,
            Orb::Art => 17,
            Orb::Hold => 18,
            Orb::Nests => 19,
            Orb::Light => 20,
            Orb::Hunt => 21,
            Orb::Quiet => 22,
            Orb::Hidden => 23,
        };
        // In front of the arch, so it doesn't cover it, and tilted towards the camera.
        s.draw(&self.orbs[n], root * bone(vec3(0.0, 0.0, 0.32), rx(-0.45)) * even(1.0 + 0.04 * (time * 3.0).sin()), PLAIN);
    }
}
