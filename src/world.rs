//! The inside of the Titan: ground, walls, pillars and everything that grows on them, made for each room from its discs.

use crate::{Mood, library::Grain, shapes::*};
use bevy::{math::Affine3A, prelude::*};
use sim::{V, rooms::Room};
use std::f32::consts::TAU;

/// The rules' axes to the picture's: `y` becomes -z, away from the camera.
pub fn place(v: V) -> Vec3 {
    let p = vec3(v.x as f32 / 1000.0, 0.0, -v.y as f32 / 1000.0);
    p.with_y(bumps(p.x, p.z))
}

/// Gentle unevenness, too small to matter to anyone walking.
fn bumps(x: f32, z: f32) -> f32 {
    0.05 * (x * 0.9 + z * 0.4).sin() + 0.04 * (z * 1.1 - x * 0.6).sin()
}

struct Look {
    floor: [Paint; 3],
    wall: [Paint; 2],
    rim: Paint,
    pillar: Paint,
    /// Light of glowing things.
    lamp: Paint,
}

const LOOKS: [Look; 4] = [
    Look {
        floor: [rgb(0x7a7468), rgb(0x5f7a58), rgb(0x6c6478)],
        wall: [rgb(0x8f8078), rgb(0x584e62)],
        rim: rgb(0x6a8a58),
        pillar: rgb(0x9a8c80),
        lamp: rgb(0x7fe8c8),
    },
    Look {
        floor: [rgb(0x8f92bd), rgb(0xa99cc4), rgb(0x6f7cab)],
        wall: [rgb(0xc9b6cf), rgb(0x7f78a8)],
        rim: rgb(0xe6d6e4),
        pillar: rgb(0xd8c8dc),
        lamp: rgb(0xbfe0ff),
    },
    Look {
        floor: [rgb(0x7c6c4c), rgb(0x68704a), rgb(0x8a6c50)],
        wall: [rgb(0x9a5a48), rgb(0x5e3a3c)],
        rim: rgb(0xc88a58),
        pillar: rgb(0xb0785c),
        lamp: rgb(0xa8d850),
    },
    Look {
        floor: [rgb(0x57344a), rgb(0x68384a), rgb(0x3f2a48)],
        wall: [rgb(0x96404e), rgb(0x4c2238)],
        rim: rgb(0xa8485a),
        pillar: rgb(0xb04452),
        lamp: rgb(0xff7a5a),
    },
];

/// Light for a world, `wake` from 0 to 1.
pub fn mood(world: usize, wake: f32) -> Mood {
    let v = |hex: u32, k: f32, a: f32| {
        let c = rgb(hex);
        vec4(c[0] * k, c[1] * k, c[2] * k, a)
    };
    let (sun, sky, low, haze, vein) = match world {
        0 => (v(0xffdca8, 0.80, 1.0), v(0x7fa0c0, 0.26, 1.0), v(0x4a3a54, 0.30, 1.0), v(0x12141e, 0.8, 0.45), v(0xff9a4a, 1.0, 0.34)),
        1 => (v(0xdfe4ff, 0.78, 1.0), v(0x8f98e0, 0.32, 1.0), v(0x5a4080, 0.36, 1.0), v(0x1a1638, 0.8, 0.70), v(0xc08aff, 1.0, 0.65)),
        2 => (v(0xffe0a8, 0.78, 1.0), v(0x98a070, 0.24, 1.0), v(0x6a3428, 0.36, 1.0), v(0x1a1a08, 0.8, 1.20), v(0xe8c040, 1.0, 0.55)),
        _ => (v(0xffd0c0, 0.80, 1.0), v(0x9070b0, 0.28, 1.0), v(0x702848, 0.36, 1.0), v(0x22060f, 0.9, 1.00), v(0xff4a50, 1.0, 0.70)),
    };
    // Awake, everything turns towards red.
    let red = vec4(1.0 + 0.12 * wake, 1.0 - 0.12 * wake, 1.0 - 0.12 * wake, 1.0);
    let (mist, grade) = [
        (0.38, vec4(1.04, 1.01, 0.93, 1.14)),
        (0.80, vec4(0.94, 0.99, 1.10, 1.12)),
        (0.45, vec4(1.02, 1.05, 0.88, 1.12)),
        (0.32, vec4(1.08, 0.95, 0.97, 1.16)),
    ][world.min(3)];
    Mood {
        sun: (sun * red).with_w(mist),
        sky: (sky * red).with_w(0.0),
        low: low.with_w(Grain::of(world) as u8 as f32),
        haze,
        vein,
        grade: grade * vec4(1.0 + 0.07 * wake, 1.0 - 0.05 * wake, 1.0 - 0.05 * wake, 1.0 + 0.10 * wake),
        ..default()
    }
}

struct Shape {
    chambers: Vec<(Vec2, f32)>,
    pillars: Vec<(Vec2, f32)>,
}

impl Shape {
    fn new(room: &Room) -> Self {
        let f = |d: &sim::rooms::Disc| (vec2(d.at.x as f32, -d.at.y as f32) / 1000.0, d.r as f32 / 1000.0);
        Shape { chambers: room.chambers.iter().map(f).collect(), pillars: room.pillars.iter().map(f).collect() }
    }

    /// Distance to the wall: above zero inside.
    fn depth(&self, p: Vec2) -> f32 {
        self.chambers.iter().map(|(c, r)| r - p.distance(*c)).fold(f32::MIN, f32::max)
    }

    /// Which way the nearest wall faces.
    fn inward(&self, p: Vec2) -> Vec2 {
        let (c, _) = self.chambers.iter().max_by(|a, b| (a.1 - p.distance(a.0)).total_cmp(&(b.1 - p.distance(b.0)))).unwrap();
        (*c - p).normalize_or(Vec2::Y)
    }

    fn pillar(&self, p: Vec2) -> f32 {
        self.pillars.iter().map(|(c, r)| p.distance(*c) - r).fold(f32::MAX, f32::min)
    }

    /// Height of the ground and the walls. Walls towards the camera stay low, so nobody hides behind them.
    fn height(&self, p: Vec2) -> f32 {
        self.height_at(p, self.depth(p))
    }

    fn height_at(&self, p: Vec2, d: f32) -> f32 {
        let floor = bumps(p.x, p.y);
        if d > 0.15 {
            return floor;
        }
        let out = 0.15 - d;
        let far = ((self.inward(p).y + 0.35) / 0.9).clamp(0.0, 1.0);
        let top = 0.55 + 2.3 * far;
        let folds = 0.35 * (p.x * 1.3 + (p.y * 0.8).sin()).sin() + 0.25 * (p.y * 1.7 - p.x * 0.6).sin();
        let rise = 1.0 - (-out * 1.9).exp();
        floor + rise * (top + folds * (0.3 + far)) + out * 0.10 * far - (1.0 - far) * (out - 1.0).max(0.0) * 0.30
    }
}

/// The ground with the walls, and everything that stands on it.
pub fn build(room: &Room, world: usize, seed: u32, doors: &[Vec3]) -> (Clay, Clay) {
    let look = &LOOKS[world.min(3)];
    let shape = Shape::new(room);
    let mut dice = Dice(seed.wrapping_mul(2_654_435_761) | 1);
    let (props, lamps) = dress(&shape, world, look, &mut dice, doors, place(room.start));
    (ground(&shape, look, &lamps, &mut dice), props)
}

fn ground(shape: &Shape, look: &Look, lamps: &[(Vec3, f32, Paint)], dice: &mut Dice) -> Clay {
    const STEP: f32 = 0.62;
    const BEYOND: f32 = 7.0;
    let low = shape.chambers.iter().fold(Vec2::MAX, |m, (c, r)| m.min(*c - *r)) - BEYOND;
    let high = shape.chambers.iter().fold(Vec2::MIN, |m, (c, r)| m.max(*c + *r)) + BEYOND;
    let (cols, rows) = (((high.x - low.x) / STEP) as usize, ((high.y - low.y) / STEP) as usize);
    let points: Vec<(Vec3, f32)> = (0..=rows)
        .flat_map(|j| (0..=cols).map(move |i| (i, j)))
        .map(|(i, j)| {
            let mut p = low + vec2(i as f32, j as f32) * STEP;
            let mut d = Dice((i * 131 + j * 1_717 + 5) as u32 | 1);
            d.unit();
            p += vec2(d.range(-0.2, 0.2), d.range(-0.2, 0.2));
            let depth = shape.depth(p);
            // Too far out to be a corner of anything.
            let y = if depth < -BEYOND - 2.0 * STEP { 0.0 } else { shape.height_at(p, depth) };
            (vec3(p.x, y, p.y), depth)
        })
        .collect();
    let tone = dice.range(0.0, 50.0);
    let mut out = Clay::default();
    for j in 0..rows {
        for i in 0..cols {
            let n = |i: usize, j: usize| points[j * (cols + 1) + i];
            let (a, b, c, d) = (n(i, j), n(i, j + 1), n(i + 1, j + 1), n(i + 1, j));
            if [a, b, c, d].iter().all(|p| p.1 < -BEYOND) {
                continue;
            }
            let faces = if (i + j) % 2 == 0 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] };
            for f in faces {
                let mid = (f[0].0 + f[1].0 + f[2].0) / 3.0;
                let depth = (f[0].1 + f[1].1 + f[2].1) / 3.0;
                let paint = ground_paint(shape, look, mid, depth, tone, lamps, dice);
                out.tri(f[0].0, f[1].0, f[2].0, paint);
                // The wall fades into the dark behind it.
                let n = out.corners.len();
                if n >= 3 {
                    for (c, p) in out.corners[n - 3..].iter_mut().zip(f) {
                        c.sway = ((-p.1 - 0.9) / 3.6).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }
    out
}

/// The alpha says how much of the veins is covered.
fn ground_paint(shape: &Shape, look: &Look, p: Vec3, depth: f32, tone: f32, lamps: &[(Vec3, f32, Paint)], dice: &mut Dice) -> Paint {
    let (x, z) = (p.x, p.z);
    let mut veins = 0.0;
    let mut c = mix(look.floor[0], look.floor[1], 0.5 + 0.7 * (x * 0.38 + tone + (z * 0.31).sin() * 1.7).sin());
    c = mix(c, look.floor[2], (0.5 * (z * 0.52 - x * 0.27 + tone * 0.7).sin()).max(0.0) * 1.3);
    if depth < 0.55 {
        // A rim where the wall begins, then the wall itself.
        let k = ((0.55 - depth) / 0.5).clamp(0.0, 1.0);
        c = mix(c, look.rim, k * 0.75);
    }
    if depth < -0.12 {
        let stripe = 0.5 + 0.5 * (p.y * 5.0 + (x + z) * 0.8).sin();
        c = mix(look.wall[0], look.wall[1], stripe * 0.6 + dice.range(0.0, 0.35));
        veins = 0.45;
    }
    // Contact shade at the foot of walls and pillars.
    if depth > -0.12 {
        c = shade(c, 0.62 + 0.38 * (depth / 1.3).clamp(0.0, 1.0));
        c = shade(c, 0.5 + 0.5 * (shape.pillar(vec2(x, z)) / 1.0).clamp(0.0, 1.0));
    }
    let base = c;
    for (at, r, light) in lamps {
        let near = (1.0 - at.distance(p) / r).max(0.0);
        let k = near * near;
        for n in 0..3 {
            c[n] += (base[n] * 2.6 + 0.02) * light[n] * k;
        }
    }
    let c = shade(c, dice.range(0.90, 1.08));
    [c[0], c[1], c[2], veins]
}

type Lamp = (Vec3, f32, Paint);

/// Pillars, plants, bones and lights, and where the lights are.
fn dress(shape: &Shape, world: usize, look: &Look, dice: &mut Dice, doors: &[Vec3], start: Vec3) -> (Clay, Vec<Lamp>) {
    let mut out = Clay::default();
    let mut lamps: Vec<Lamp> = vec![];
    let on = |p: Vec2| vec3(p.x, shape.height(p), p.y);
    for (n, (c, r)) in shape.pillars.iter().enumerate() {
        let model = pillar(world, *r, look, dice).dimmed();
        out.add(&model, at(vec3(c.x, bumps(c.x, c.y), c.y), dice.range(0.0, TAU), 1.0));
        // Something grows and glows at the foot of every other one.
        for _ in 0..3 {
            let d = dice.flat().xz();
            let p = *c + d * (r + dice.range(0.02, 0.2));
            out.add(&small_light(world, look, dice), at(on(p), 0.0, dice.range(0.8, 1.4)));
        }
        if n % 2 == 0 {
            lamps.push((vec3(c.x, 0.4, c.y), r + 2.6, look.lamp));
        }
    }
    // Along the walls.
    for (c, r) in &shape.chambers {
        let steps = (r * TAU / 0.9) as u32;
        for n in 0..steps {
            let a = (n as f32 + dice.range(-0.3, 0.3)) / steps as f32 * TAU;
            let d = vec2(a.sin(), a.cos());
            let edge = *c + d * *r;
            if shape.depth(edge) > 0.25 || doors.iter().any(|p| p.xz().distance(edge) < 2.3) {
                continue;
            }
            // Towards the camera only low things.
            let near = d.y > 0.25;
            let turn = (-d.x).atan2(-d.y);
            match (dice.unit() * 10.0) as u32 {
                0 | 1 => {
                    let p = edge + d * 0.35;
                    out.add(&small_light(world, look, dice), at(on(p) - Vec3::Y * 0.05, turn, dice.range(1.3, 2.1)));
                    if lamps.len() < 16 {
                        lamps.push((on(p) + Vec3::Y * 0.3 - vec3(d.x, 0.0, d.y) * 0.5, 3.2, look.lamp));
                    }
                }
                2..=5 if !near => {
                    let p = edge + d * dice.range(0.3, 0.7);
                    let size = dice.range(0.8, 1.35);
                    out.add(&wall_piece(world, look, dice).dimmed(), at(on(p) - Vec3::Y * 0.25, turn, size));
                }
                6 | 7 => {
                    let p = edge - d * dice.range(0.0, 0.35);
                    out.add(&tuft(world, look, dice), at(on(p), turn, dice.range(0.9, 1.5)));
                }
                _ => {}
            }
        }
    }
    // On the floor, flat and small, so nothing looks like a creature or a warning.
    for (c, r) in &shape.chambers {
        for _ in 0..(r * r * 0.9) as u32 {
            let p = *c + dice.flat().xz() * r * dice.unit().sqrt();
            if shape.depth(p) < 0.5 || shape.pillar(p) < 0.2 || p.distance(start.xz()) < 1.5 {
                continue;
            }
            let model = if dice.unit() < 0.7 { tuft(world, look, dice) } else { pebble(world, look, dice) };
            out.add(&model, at(on(p), dice.range(0.0, TAU), dice.range(0.6, 1.0)));
        }
    }
    (out, lamps)
}

fn at(p: Vec3, turn: f32, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(turn), p)
}

fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

fn pillar(world: usize, r: f32, look: &Look, dice: &mut Dice) -> Clay {
    let c = look.pillar;
    let mut out = match world {
        // A stack of old shell plates with moss on top.
        0 => {
            let mut out = Clay::default();
            let (mut y, mut k) = (-0.1, 1.0);
            for n in 0..4 {
                let h = dice.range(0.32, 0.5);
                let plate = lathe(&[(0.0, r * k * 0.94), (h * 0.55, r * k), (h, r * k * 0.86), (h, 0.0)], 9, shade(c, 0.85 + 0.07 * n as f32));
                let shift = dice.flat() * 0.07 * r;
                out.add(&plate.rough(0.05 * r, dice.0), Affine3A::from_rotation_translation(ry(n as f32), shift + Vec3::Y * y));
                (y, k) = (y + h * 0.92, k * 0.88);
            }
            out.top(rgb(0x6fa04c), 0.82)
        }
        // A pale stalk that branches, like the inside of a sponge.
        1 => {
            let mut out = lathe(&[(-0.1, r * 1.0), (0.25, r * 0.82), (0.8, r * 0.60), (1.5, r * 0.62), (1.9, r * 0.40), (2.0, 0.0)], 10, c).rough(0.05, dice.0);
            for n in 0..7 {
                let a = n as f32 / 7.0 * TAU;
                let s = dice.range(0.20, 0.34) * r;
                let knob = ball(Vec3::splat(s), 1, shade(c, dice.range(0.9, 1.1)));
                out.add(&knob, Affine3A::from_translation(vec3(a.sin() * r * 0.62, dice.range(0.9, 1.7), a.cos() * r * 0.62)));
            }
            out
        }
        // A boil of old meals: bricks, bones and a mast.
        2 => {
            let mut out = lathe(&[(-0.1, r), (0.45, r * 0.96), (0.95, r * 0.70), (1.25, r * 0.30), (1.3, 0.0)], 10, c).rough(0.07 * r.min(1.4), dice.0);
            for _ in 0..5 {
                let d = dice.flat() * r * 0.8;
                let brick = block(vec3(0.42, 0.24, 0.26), mix(rgb(0xc89a70), rgb(0x8a8078), dice.unit()));
                let turn = Quat::from_euler(EulerRot::YXZ, dice.range(0.0, 6.0), dice.range(-0.5, 0.5), dice.range(-0.5, 0.5));
                out.add(&brick, Affine3A::from_rotation_translation(turn, d.with_y(dice.range(0.35, 0.8))));
            }
            if r > 1.0 {
                let mast = tube(&[(Vec3::ZERO, 0.10), (vec3(0.35, 1.5, 0.1), 0.08)], 6, rgb(0x7a5a40));
                out = out.and(mast.at(0.0, 0.8, 0.0));
            }
            out
        }
        // Twisted muscle.
        _ => {
            let mut out = Clay::default();
            for n in 0..6 {
                let a = n as f32 / 6.0 * TAU;
                let p = |h: f32, k: f32| {
                    let a = a + h * 0.8;
                    vec3(a.sin() * r * k, h, a.cos() * r * k)
                };
                let strand = tube(
                    &[(p(-0.1, 0.72), r * 0.36), (p(0.6, 0.52), r * 0.30), (p(1.3, 0.44), r * 0.27), (p(1.9, 0.50), r * 0.20)],
                    6,
                    shade(c, if n % 2 == 0 { 1.05 } else { 0.8 }),
                );
                out = out.and(strand);
            }
            out.and(lathe(&[(1.75, r * 0.6), (1.95, r * 0.45), (2.0, 0.0)], 8, glow(0xff5a50, 0.9)))
        }
    };
    out = out.ground_shade(-0.1, 1.6, 0.55);
    out
}

/// Things that stand against the far walls.
fn wall_piece(world: usize, look: &Look, dice: &mut Dice) -> Clay {
    match world {
        // Ferns and hanging roots.
        0 if dice.unit() < 0.5 => (0..7).fold(Clay::default(), |c, n| {
            let green = mix(rgb(0x4f8a4a), rgb(0x9ac05a), dice.unit());
            let droop = dice.range(0.2, 0.5);
            c.and(leaf(dice.range(0.7, 1.2), 0.24, droop, green).turn(ry(n as f32 / 7.0 * TAU) * rx(-0.7)))
        })
        .sway(0.2, 0.4),
        0 => {
            let h = dice.range(0.9, 1.7);
            lathe(&[(0.0, 0.42), (h * 0.7, 0.22), (h, 0.0)], 5, look.pillar).rough(0.08, dice.0).top(look.rim, 0.75)
        }
        // Ribs, and clusters of small bubbles.
        1 if dice.unit() < 0.55 => {
            let s = dice.range(0.8, 1.2);
            tube(&[(vec3(0.0, 0.0, -0.3), 0.26), (vec3(0.0, 1.4 * s, -0.25), 0.20), (vec3(0.0, 2.3 * s, 0.35), 0.13), (vec3(0.0, 2.7 * s, 1.1), 0.04)], 6, rgb(0xf0e4e8))
        }
        1 => (0..7).fold(Clay::default(), |c, _| {
            let r = dice.range(0.16, 0.36);
            let p = dice.flat() * 0.4;
            c.and(ball(Vec3::splat(r), 1, glow(0xd8c8f0, 0.10)).at(p.x, dice.range(0.1, 0.8), p.z))
        }),
        // Bones and broken timber.
        2 if dice.unit() < 0.5 => {
            let bone = rgb(0xe8dcb8);
            let s = dice.range(0.7, 1.2);
            tube(&[(vec3(0.0, 0.0, 0.0), 0.12), (vec3(0.2, 1.2 * s, 0.1), 0.09), (vec3(0.0, 1.9 * s, 0.6), 0.03)], 5, bone)
                .and(tube(&[(vec3(0.4, 0.0, -0.1), 0.10), (vec3(0.65, 0.9 * s, 0.1), 0.08), (vec3(0.5, 1.4 * s, 0.5), 0.03)], 5, bone))
        }
        2 => {
            let wood = rgb(0x8a6444);
            let mut out = Clay::default();
            for n in 0..3 {
                let turn = Quat::from_euler(EulerRot::ZXY, dice.range(-0.5, 0.5), dice.range(-0.4, 0.3), 0.0);
                let plank = block(vec3(0.24, dice.range(1.0, 1.8), 0.07), shade(wood, dice.range(0.75, 1.1)));
                out.add(&plank.at(0.0, 0.6, 0.0), Affine3A::from_rotation_translation(turn, vec3(n as f32 * 0.32 - 0.3, 0.0, 0.0)));
            }
            out
        }
        // Arteries that climb the wall.
        _ => {
            let side = dice.range(-0.5, 0.5);
            let c = if dice.unit() < 0.4 { glow(0xff5548, 0.6) } else { shade(look.wall[0], 1.1) };
            tube(&[(vec3(side, -0.1, 0.7), 0.20), (vec3(0.0, 0.5, 0.2), 0.24), (vec3(-side, 1.6, -0.2), 0.20), (vec3(side * 0.5, 2.8, -0.8), 0.16)], 6, c)
        }
    }
}

fn small_light(world: usize, look: &Look, dice: &mut Dice) -> Clay {
    let l = look.lamp;
    let bright = [l[0], l[1], l[2], 0.9];
    match world {
        // Mushrooms.
        0 => lathe(&[(0.0, 0.05), (0.24, 0.04)], 5, rgb(0xe8dccc))
            .and(lathe(&[(0.20, 0.16), (0.25, 0.17), (0.34, 0.09), (0.37, 0.0)], 7, bright))
            .turn(Quat::from_rotation_z(dice.range(-0.25, 0.25))),
        // Buds on threads.
        1 => tube(&[(Vec3::ZERO, 0.03), (vec3(0.06, 0.35, 0.0), 0.02), (vec3(0.0, 0.5, 0.05), 0.02)], 4, rgb(0xd8c8dc))
            .and(ball(vec3(0.09, 0.12, 0.09), 1, bright).at(0.0, 0.58, 0.05))
            .sway(0.0, 0.5),
        // Blisters.
        2 => ball(vec3(0.20, 0.15, 0.20), 1, bright).at(0.0, 0.04, 0.0).and(ball(vec3(0.11, 0.09, 0.11), 1, bright).at(0.24, 0.02, 0.06)),
        _ => ball(vec3(0.13, 0.17, 0.13), 1, bright).at(0.0, 0.10, 0.0).and(lathe(&[(-0.05, 0.24), (0.06, 0.18)], 7, look.pillar)),
    }
}

fn tuft(world: usize, look: &Look, dice: &mut Dice) -> Clay {
    let paint = match world {
        0 => mix(rgb(0x5f9a4c), rgb(0xa8b860), dice.unit()),
        1 => mix(rgb(0xb8aee0), rgb(0xe0d0ec), dice.unit()),
        2 => mix(rgb(0x9a9a40), rgb(0xc0a850), dice.unit()),
        _ => mix(rgb(0xa03a48), rgb(0xc85058), dice.unit()),
    };
    let mut out = Clay::default();
    for _ in 0..3 {
        let (d, h) = (dice.flat(), dice.range(0.10, 0.28));
        let across = vec3(-d.z, 0.0, d.x) * if world == 1 { 0.02 } else { 0.04 };
        let (root, tip) = (d * 0.05, d * 0.15 + Vec3::Y * h);
        out.tri(root - across, root + across, tip, paint);
        out.tri(root + across, root - across, tip, paint);
    }
    // Lit like the ground under it, not like a wall.
    out.corners.iter_mut().for_each(|c| c.normal = vec3(c.normal.x * 0.3, 1.0, c.normal.z * 0.3).normalize());
    let _ = look;
    out.sway(0.0, 1.0)
}

fn pebble(world: usize, look: &Look, dice: &mut Dice) -> Clay {
    let r = dice.range(0.07, 0.17);
    match world {
        2 if dice.unit() < 0.4 => tube(&[(vec3(-0.2, 0.04, 0.0), 0.05), (vec3(0.2, 0.05, 0.05), 0.045)], 5, rgb(0xd8ccaa)),
        _ => ball(vec3(r, r * 0.6, r), 0, shade(look.wall[0], dice.range(0.6, 0.9))).rough(0.02, dice.0).at(0.0, 0.02, 0.0),
    }
}
