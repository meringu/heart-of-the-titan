//! The creatures and bosses: a few parts each, and how the parts move.

use crate::{creatures::*, shapes::*};
use bevy::{math::Affine3A, prelude::*};
use sim::foes::{FOES, Foe};
use std::f32::consts::{PI, TAU};

/// What a creature is doing, for its pose.
#[derive(Clone, Copy, Default)]
pub struct BeastPose {
    pub time: f32,
    /// Distance walked.
    pub steps: f32,
    /// 0 to 1.
    pub speed: f32,
    /// 0 to 1, how far the warning before an attack has come; 0 when not attacking.
    pub warn: f32,
    /// 1 at the moment of the attack, falling to 0.
    pub strike: f32,
    /// Running in a straight line.
    pub rush: bool,
    /// 0 to 1, the height in a jump. The caller moves the root up.
    pub air: f32,
    /// The Titan's heartbeat, 1 at a beat falling to 0.
    pub beat: f32,
    /// Bosses: 0, 1, 2 as they lose health.
    pub phase: u8,
}

/// The parts of every kind, in the order of `Foe`.
pub struct Beasts {
    parts: Vec<Vec<Clay>>,
}

impl Default for Beasts {
    fn default() -> Self {
        Beasts { parts: FOES.iter().map(|f| parts(*f)).collect() }
    }
}

/// Height of a kind above the ground, for its health bar.
pub fn height(kind: Foe) -> f32 {
    match kind {
        Foe::Mite => 0.55,
        Foe::Spitter => 1.15,
        Foe::Tusker => 0.95,
        Foe::Puffcap => 1.05,
        Foe::Digger => 0.75,
        Foe::Barnacle => 0.95,
        Foe::Drifter => 1.25,
        Foe::Whistler => 1.15,
        Foe::Clinger => 0.80,
        Foe::Bellow => 1.20,
        Foe::Gnat => 0.85,
        Foe::Veil => 1.35,
        Foe::Leech => 0.65,
        Foe::Blister => 0.95,
        Foe::Slinger => 1.25,
        Foe::Stonebelly => 1.55,
        Foe::Brooder => 1.10,
        Foe::Maggot => 0.45,
        Foe::Lasher => 1.20,
        Foe::Cell => 0.95,
        Foe::Half => 0.70,
        Foe::Clot => 1.15,
        Foe::Lancer => 1.35,
        Foe::Pulser => 1.05,
        Foe::Caller => 1.55,
        Foe::Volley => 1.20,
        Foe::Antibody => 1.65,
        Foe::Hermit => 2.6,
        Foe::RootMother => 3.3,
        Foe::Choir => 3.0,
        Foe::Eel => 2.0,
        Foe::Gullet => 1.3,
        Foe::Glutton => 3.4,
        Foe::Warden => 3.2,
        Foe::TheHeart => 4.4,
    }
}

/// Its main colour, for bursts when it dies.
pub fn color(kind: Foe) -> Paint {
    match kind {
        Foe::Mite | Foe::Spitter | Foe::Tusker | Foe::Puffcap | Foe::Barnacle | Foe::Hermit | Foe::RootMother => RUST,
        Foe::Digger => BROWN,
        Foe::Drifter | Foe::Whistler | Foe::Clinger | Foe::Bellow | Foe::Gnat | Foe::Veil | Foe::Choir | Foe::Eel => TEAL,
        Foe::Leech | Foe::Slinger | Foe::Stonebelly | Foe::Brooder | Foe::Lasher | Foe::Gullet | Foe::Glutton => PLUM,
        Foe::Blister => ACID,
        Foe::Maggot => PINK,
        Foe::Clot | Foe::TheHeart => BLOOD,
        Foe::Cell | Foe::Half | Foe::Lancer | Foe::Pulser | Foe::Caller | Foe::Volley | Foe::Warden => IVORY,
        Foe::Antibody => FROST,
    }
}

/// Eyes, mouths and cores of everything hostile.
const HOT: Paint = glow(0xff5a20, 2.4);
const INK: Paint = rgb(0x241420);
const BONE: Paint = rgb(0xf4e2bc);
// The Shell.
const RUST: Paint = rgb(0xa82a40);
const BROWN: Paint = rgb(0x5e2638);
// The Lungs.
const TEAL: Paint = rgb(0x17606c);
const DEEP: Paint = rgb(0x173a5a);
const CORAL: Paint = rgb(0xf07a86);
const MIST: Paint = glow(0xdff0ff, 0.25);
// The Gut.
const PLUM: Paint = rgb(0x7038b0);
const PINK: Paint = rgb(0xe08ae8);
const ACID: Paint = glow(0xc4f03a, 1.3);
// The Heart.
const IVORY: Paint = rgb(0xf8e8dc);
const WINE: Paint = rgb(0x4e1a48);
const BLOOD: Paint = rgb(0xff5c70);
const FROST: Paint = rgb(0xcfe4ff);

// ---- small shapes ----

/// Eight triangles, for eyes and lights.
fn gem(r: f32, paint: Paint) -> Clay {
    lathe(&[(-r, 0.0), (0.0, r), (r, 0.0)], 4, paint)
}

/// A flat round piece that faces up, `h` above the origin.
fn disc(h: f32, r: f32, paint: Paint) -> Clay {
    let mut out = Clay::default();
    let edge = |n: i32| vec3((n as f32 / 7.0 * TAU).sin() * r, h, (n as f32 / 7.0 * TAU).cos() * r);
    (1..6).for_each(|n| out.tri(edge(0), edge(n), edge(n + 1), paint));
    out
}

/// A pair of slanted glowing eyes in dark sockets. They look up a little, towards the camera.
fn glare(x: f32, y: f32, z: f32, r: f32) -> Clay {
    const EDGE: [(f32, f32); 5] = [(-1.1, -0.25), (-0.3, -0.85), (0.8, -0.65), (1.35, 0.1), (1.2, 0.85)];
    let point = |k: f32, z: f32| EDGE.map(|(x, y)| vec3(x * k * r, y * k * r, z * r));
    let (back, rim, hot) = (point(0.6, -1.5), point(1.5, 0.2), point(1.0, 0.45));
    let mut out = Clay::default();
    for i in 0..5 {
        let j = (i + 1) % 5;
        out.quad(back[i], back[j], rim[j], rim[i], INK);
    }
    for i in 1..4 {
        out.tri(rim[0], rim[i], rim[i + 1], INK);
        out.tri(hot[0], hot[i], hot[i + 1], HOT);
    }
    out.turn(rx(-0.55)).at(x, y + r * 0.45, z + r * 0.4).both()
}

/// Turns something that stands along +y towards +z.
fn ahead(clay: Clay) -> Clay {
    clay.turn(rx(PI / 2.0))
}

/// `count` copies around the y axis; the clay faces +z.
fn around(count: usize, from: f32, clay: &Clay) -> Clay {
    let mut out = Clay::default();
    for n in 0..count {
        out.add(clay, Affine3A::from_quat(ry(from + n as f32 / count as f32 * TAU)));
    }
    out
}

/// A row of rings whose stripes take turns in colour.
fn striped(rings: &[(f32, f32)], sides: usize, paints: [Paint; 2]) -> Clay {
    let mut out = Clay::default();
    for (n, w) in rings.windows(2).enumerate() {
        out = out.and(lathe(w, sides, paints[n % 2]));
    }
    out
}

/// A thin leg that points along +x: up to a knee, then down to a foot.
fn leg(reach: f32, knee: f32, drop: f32, r: f32, paint: Paint) -> Clay {
    tube(&[(Vec3::ZERO, r), (vec3(reach * 0.55, knee, 0.0), r * 0.9), (vec3(reach, -drop, 0.0), r * 0.35)], 4, paint)
}

/// A length of body from 0 to 1 along +y, thicker in the middle.
fn link(paint: Paint, belly: Paint) -> Clay {
    let mut out = lathe(&[(-0.12, 0.62), (0.15, 0.96), (0.5, 1.0), (0.85, 0.92), (1.12, 0.62)], 7, paint);
    for t in out.corners.chunks_mut(3) {
        if t[0].normal.z < -0.55 {
            t.iter_mut().for_each(|c| c.paint = belly);
        }
    }
    out
}

fn stub(r: f32, paint: Paint) -> Clay {
    ball(vec3(r, r * 0.7, r * 1.25), 0, paint).at(0.0, r * 0.55, r * 0.2)
}

fn at(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_translation(vec3(x, y, z))
}
fn size(v: Vec3) -> Affine3A {
    Affine3A::from_scale(v)
}
fn even(k: f32) -> Affine3A {
    Affine3A::from_scale(Vec3::splat(k))
}

// ---- parts ----

fn parts(kind: Foe) -> Vec<Clay> {
    match kind {
        Foe::Mite => {
            let body = ball(vec3(0.29, 0.20, 0.33), 1, RUST)
                .top(rgb(0xc8465a), 0.75)
                .and(block(vec3(0.05, 0.05, 0.46), BONE).turn(rx(-0.05)).at(0.0, 0.19, -0.04))
                .and(glare(0.12, 0.08, 0.28, 0.065));
            let jaw = needle(vec3(0.0, 0.0, 0.0), vec3(-0.10, 0.0, 0.26), 0.055, BONE, BONE);
            vec![body, jaw.clone(), jaw.mirrored(), leg(0.36, 0.10, 0.22, 0.035, BROWN)]
        }
        Foe::Spitter => {
            let body = lathe(&[(-0.34, 0.15), (-0.18, 0.34), (0.06, 0.36), (0.28, 0.22), (0.36, 0.14)], 8, RUST)
                .and(lathe(&[(-0.21, 0.335), (-0.12, 0.352)], 8, BONE))
                .and(glare(0.15, 0.10, 0.33, 0.065));
            let snout = striped(&[(0.0, 0.12), (0.16, 0.09), (0.30, 0.11), (0.44, 0.21)], 7, [BROWN, RUST]).and(disc(0.445, 0.155, HOT));
            vec![body, snout, stub(0.13, BROWN)]
        }
        Foe::Tusker => {
            let body = ball(vec3(0.48, 0.38, 0.54), 1, RUST)
                .top(rgb(0xc03e52), 0.8)
                .at(0.0, 0.0, -0.10)
                .and(block(vec3(0.04, 0.05, 0.80), INK).at(0.0, 0.36, -0.16))
                // The hard front.
                .and(ball(vec3(0.54, 0.36, 0.17), 1, BONE).rough(0.02, 3).at(0.0, 0.0, 0.42))
                .and(glare(0.19, 0.12, 0.57, 0.075));
            let tusk = tube(&[(Vec3::ZERO, 0.10), (vec3(0.14, -0.02, 0.26), 0.085), (vec3(0.10, 0.10, 0.50), 0.05)], 5, BONE)
                .and(needle(vec3(0.10, 0.09, 0.48), vec3(-0.06, 0.10, 0.18), 0.052, HOT, HOT))
                .at(0.30, -0.10, 0.50);
            vec![body.and(tusk.both()), leg(0.40, 0.08, 0.36, 0.07, BROWN)]
        }
        Foe::Puffcap => {
            let stem = ball(vec3(0.25, 0.30, 0.25), 1, BONE).and(glare(0.11, 0.04, 0.23, 0.065));
            let mut cap = lathe(&[(-0.02, 0.16), (-0.05, 0.50), (0.09, 0.47), (0.26, 0.29), (0.33, 0.0)], 9, RUST);
            for (a, r, h, k) in [(0.3, 0.36, 0.20, 0.11), (1.9, 0.38, 0.18, 0.09), (3.3, 0.34, 0.21, 0.11), (4.8, 0.38, 0.18, 0.10), (0.0, 0.02, 0.33, 0.12)] {
                cap = cap.and(ball(vec3(k, 0.05, k), 0, glow(0xc8ffb0, 0.8)).at(f32::sin(a) * r, h, f32::cos(a) * r));
            }
            vec![stem, cap, stub(0.11, BROWN)]
        }
        Foe::Digger => {
            let body = ball(vec3(0.36, 0.29, 0.46), 1, BROWN)
                .top(rgb(0x7e3a48), 0.8)
                .and(ahead(lathe(&[(0.0, 0.20), (0.24, 0.10)], 6, CORAL)).at(0.0, -0.02, 0.34))
                .and((0..6).fold(Clay::default(), |c, n| {
                    let a = n as f32 / 6.0 * TAU;
                    c.and(needle(vec3(0.0, -0.02, 0.56), vec3(a.sin() * 0.17, a.cos() * 0.17, 0.07), 0.04, HOT, HOT))
                }))
                .and(gem(0.08, HOT).at(0.0, -0.02, 0.60));
            let claw = ball(vec3(0.15, 0.09, 0.15), 0, rgb(0x7e3a48)).and((-1..=1).fold(Clay::default(), |c, n| {
                let x = n as f32;
                c.and(needle(vec3(x * 0.09, 0.0, 0.08), vec3(x * 0.08, -0.02, 0.32), 0.05, BONE, BONE))
            }));
            vec![body, claw]
        }
        Foe::Barnacle => {
            let shell = lathe(&[(0.0, 0.54), (0.16, 0.50), (0.60, 0.29), (0.56, 0.21), (0.34, 0.15)], 8, rgb(0xd0b494))
                .and(around(8, 0.39, &lathe(&[(0.0, 0.10), (0.62, 0.05), (0.72, 0.0)], 3, RUST).turn(rx(-0.42)).at(0.0, 0.0, 0.50)));
            let feather = leaf(0.52, 0.15, 0.10, CORAL).turn(rx(-1.05));
            vec![shell, feather, gem(0.17, HOT)]
        }
        Foe::Drifter => {
            let body = ball(vec3(0.38, 0.34, 0.38), 1, TEAL)
                .and(lathe(&[(-0.20, 0.33), (-0.10, 0.385), (-0.02, 0.38)], 9, HOT))
                .and(around(6, 0.5, &needle(vec3(0.0, 0.14, 0.32), vec3(0.0, 0.10, 0.20), 0.06, CORAL, CORAL)))
                .and(needle(vec3(0.0, 0.31, 0.0), vec3(0.0, 0.20, 0.0), 0.07, CORAL, CORAL))
                .and(glare(0.14, 0.09, 0.32, 0.07));
            let string = tube(&[(Vec3::ZERO, 0.045), (vec3(0.05, -0.20, 0.0), 0.035), (vec3(-0.03, -0.42, 0.0), 0.012)], 3, CORAL);
            vec![body, string]
        }
        Foe::Whistler => {
            let body = ball(vec3(0.29, 0.34, 0.27), 1, TEAL)
                .and(ball(vec3(0.20, 0.24, 0.12), 0, CORAL).at(0.0, -0.08, 0.18))
                .and(glare(0.13, 0.08, 0.23, 0.06))
                .and(leaf(0.50, 0.26, 0.05, DEEP).turn(ry(PI)).at(0.0, -0.10, -0.18));
            let horn = striped(&[(0.0, 0.07), (0.22, 0.065), (0.38, 0.10), (0.50, 0.18)], 6, [DEEP, CORAL]).and(disc(0.505, 0.13, HOT));
            vec![body, horn, stub(0.09, CORAL)]
        }
        Foe::Clinger => {
            let body = ball(vec3(0.28, 0.17, 0.33), 1, TEAL)
                .top(rgb(0x2c8a8c), 0.8)
                .and(around(3, 0.0, &ball(vec3(0.06, 0.04, 0.09), 0, CORAL).at(0.0, 0.15, 0.10)))
                .and(ball(Vec3::splat(0.12), 0, TEAL).at(0.17, 0.13, 0.22).both())
                .and(glare(0.17, 0.15, 0.31, 0.075));
            let limb = tube(&[(Vec3::ZERO, 0.06), (vec3(0.26, 0.26, 0.0), 0.05), (vec3(0.44, -0.20, 0.0), 0.04)], 4, TEAL)
                .and(ball(vec3(0.12, 0.05, 0.12), 0, CORAL).at(0.46, -0.20, 0.0));
            vec![body, limb]
        }
        Foe::Bellow => {
            let bag = ahead(striped(
                &[(-0.52, 0.12), (-0.42, 0.44), (-0.32, 0.34), (-0.20, 0.54), (-0.08, 0.38), (0.04, 0.55), (0.16, 0.38), (0.28, 0.44)],
                9,
                [TEAL, rgb(0x2f8c92)],
            ));
            let head = ahead(
                lathe(&[(0.0, 0.34), (0.12, 0.32), (0.30, 0.46), (0.33, 0.40), (0.14, 0.24)], 9, CORAL).and(disc(0.14, 0.24, HOT)),
            )
            .and(glare(0.17, 0.42, 0.20, 0.08));
            vec![bag, head, stub(0.16, DEEP)]
        }
        Foe::Gnat => {
            let body = ball(vec3(0.12, 0.11, 0.13), 0, TEAL)
                .and(ahead(striped(&[(-0.34, 0.02), (-0.24, 0.10), (-0.14, 0.12), (-0.05, 0.08)], 5, [CORAL, DEEP])))
                .and(needle(vec3(0.0, -0.02, 0.10), vec3(0.0, -0.08, 0.20), 0.03, BONE, BONE))
                .and(gem(0.075, HOT).at(0.08, 0.05, 0.09).both());
            let wing = sheet(&[Vec3::ZERO, vec3(0.14, 0.0, 0.10), vec3(0.36, 0.0, 0.02), vec3(0.32, 0.0, -0.13), vec3(0.10, 0.0, -0.09)], MIST);
            vec![body, wing.clone(), wing.mirrored()]
        }
        Foe::Veil => {
            let body = lathe(&[(-0.50, 0.40), (-0.36, 0.33), (0.10, 0.20), (0.24, 0.24)], 9, TEAL)
                .and(around(9, 0.0, &needle(vec3(0.0, -0.44, 0.35), vec3(0.0, -0.10, 0.10), 0.12, TEAL, CORAL)))
                .and(ball(vec3(0.26, 0.28, 0.26), 1, DEEP).at(0.0, 0.38, 0.0))
                .and(needle(vec3(0.0, 0.58, -0.04), vec3(0.0, 0.22, -0.26), 0.12, DEEP, CORAL))
                .and(ball(vec3(0.18, 0.18, 0.08), 0, INK).at(0.0, 0.36, 0.21))
                .and(gem(0.07, HOT).at(0.085, 0.42, 0.28).both());
            let cloth = sheet(
                &[Vec3::ZERO, vec3(0.26, 0.26, 0.10), vec3(0.72, 0.10, 0.16), vec3(0.76, -0.34, 0.24), vec3(0.54, -0.24, 0.16), vec3(0.40, -0.52, 0.14), vec3(0.24, -0.34, 0.06), vec3(0.10, -0.54, 0.02)],
                MIST,
            );
            let ring = hoop(0.60, 0.05, 0.05, 12, glow(0xe8d8ff, 1.0));
            vec![body, cloth.clone(), cloth.mirrored(), ring]
        }
        Foe::Leech => {
            let head = ahead(lathe(&[(-0.16, 0.16), (0.0, 0.24), (0.16, 0.25), (0.20, 0.21), (0.10, 0.15)], 8, PLUM).and(disc(0.10, 0.155, HOT)))
                .and((0..6).fold(Clay::default(), |c, n| {
                    let a = (n as f32 + 0.5) / 6.0 * TAU;
                    let rim = vec3(a.sin(), a.cos(), 0.0);
                    c.and(needle(rim * 0.21 + Vec3::Z * 0.18, rim * -0.09 + Vec3::Z * 0.09, 0.045, BONE, BONE))
                }))
                .and(gem(0.055, HOT).at(0.12, 0.22, 0.02).both());
            vec![head, link(PLUM, PINK)]
        }
        Foe::Blister => {
            let mut body = ball(vec3(0.42, 0.36, 0.42), 1, PLUM).rough(0.03, 4).and(glare(0.15, 0.02, 0.39, 0.075));
            for (d, r) in [
                (vec3(0.2, 0.85, 0.1), 0.18),
                (vec3(-0.7, 0.55, 0.2), 0.13),
                (vec3(-0.25, 0.7, -0.6), 0.15),
                (vec3(0.75, 0.35, -0.4), 0.14),
                (vec3(0.65, 0.5, 0.45), 0.09),
                (vec3(-0.5, 0.0, -0.8), 0.12),
            ] {
                body = body.and(ball(Vec3::splat(r), 0, ACID).put(Affine3A::from_translation(d.normalize() * vec3(0.38, 0.33, 0.38))));
            }
            vec![body, stub(0.13, WINE)]
        }
        Foe::Slinger => {
            let body = ball(vec3(0.33, 0.24, 0.34), 1, PLUM)
                .top(rgb(0x8c50cc), 0.8)
                .and(glare(0.13, 0.05, 0.31, 0.07))
                .and(needle(vec3(0.10, -0.10, 0.28), vec3(-0.05, -0.02, 0.18), 0.05, BONE, BONE).both());
            // A tail that ends in a spoon.
            let arm = tube(
                &[(Vec3::ZERO, 0.11), (vec3(0.0, 0.26, -0.16), 0.09), (vec3(0.0, 0.56, -0.16), 0.07), (vec3(0.0, 0.72, -0.02), 0.06)],
                5,
                PLUM,
            )
            .and(lathe(&[(-0.10, 0.06), (0.0, 0.18), (0.05, 0.19), (0.0, 0.13)], 7, PINK).turn(rx(0.2)).at(0.0, 0.82, 0.05));
            vec![body, arm, ball(Vec3::splat(0.16), 1, ACID), leg(0.40, 0.10, 0.26, 0.05, WINE)]
        }
        Foe::Stonebelly => {
            let stone = rgb(0x9a90a0);
            let mut body = ball(vec3(0.60, 0.56, 0.52), 1, PLUM).top(rgb(0x8c50cc), 0.8);
            for (x, y, r, k) in [(0.0, -0.06, 0.27, 1.0), (0.30, 0.10, 0.19, 0.85), (-0.29, 0.12, 0.20, 1.1), (0.27, -0.24, 0.18, 1.1), (-0.27, -0.23, 0.19, 0.85)] {
                body = body.and(ball(vec3(r, r, 0.13), 0, shade(stone, k)).rough(0.02, 5).at(x, y, 0.47 - 0.3 * f32::abs(x)));
            }
            let head = ball(vec3(0.27, 0.21, 0.24), 1, PLUM)
                .and(block(vec3(0.36, 0.11, 0.18), PINK).at(0.0, -0.13, 0.13))
                .and(needle(vec3(0.12, -0.10, 0.20), vec3(0.02, 0.18, 0.03), 0.045, BONE, BONE).both())
                .and(glare(0.11, 0.04, 0.21, 0.065));
            let arm = tube(&[(Vec3::ZERO, 0.17), (vec3(0.12, -0.28, 0.06), 0.13)], 6, PLUM)
                .and(ball(vec3(0.22, 0.21, 0.23), 1, stone).rough(0.03, 8).at(0.14, -0.44, 0.10));
            vec![body, head, arm.clone(), arm.mirrored(), stub(0.21, WINE)]
        }
        Foe::Brooder => {
            let egg = glow(0xffe6b0, 0.55);
            let mut body = ball(vec3(0.46, 0.33, 0.50), 1, PLUM)
                .and(lathe(&[(0.10, 0.43), (0.24, 0.50), (0.28, 0.42)], 9, WINE).at(0.0, 0.0, -0.08))
                .and(ball(vec3(0.22, 0.20, 0.20), 1, PINK).at(0.0, 0.12, 0.48))
                .and(ahead(lathe(&[(0.0, 0.09), (0.18, 0.0)], 4, BONE)).at(0.0, 0.06, 0.62))
                .and(glare(0.10, 0.17, 0.62, 0.055));
            for n in 0..6 {
                let a = n as f32 / 6.0 * TAU;
                body = body.and(ball(vec3(0.135, 0.18, 0.135), 0, egg).at(a.sin() * 0.25, 0.30, a.cos() * 0.25 - 0.08));
            }
            vec![body, ball(vec3(0.17, 0.23, 0.17), 0, egg), stub(0.15, WINE)]
        }
        Foe::Maggot => {
            let head = ball(vec3(0.19, 0.17, 0.17), 0, PINK)
                .and(ahead(lathe(&[(0.10, 0.13), (0.19, 0.14), (0.15, 0.10)], 6, WINE).and(disc(0.155, 0.11, HOT))).turn(rx(-0.35)))
                .and(needle(vec3(0.10, 0.0, 0.14), vec3(-0.03, 0.0, 0.16), 0.04, INK, INK).both())
                .and(gem(0.05, HOT).at(0.10, 0.14, 0.05).both());
            vec![head, link(PINK, PINK), link(WINE, WINE)]
        }
        Foe::Lasher => {
            let head = ball(vec3(0.17, 0.14, 0.24), 1, PLUM)
                .and(needle(vec3(0.0, 0.03, 0.18), vec3(0.0, 0.02, 0.34), 0.08, BONE, HOT))
                .and(ball(vec3(0.27, 0.20, 0.05), 0, PINK).turn(rx(-0.35)).at(0.0, 0.0, -0.13))
                .and(glare(0.10, 0.07, 0.15, 0.05));
            vec![head, link(PLUM, PINK), link(PINK, PLUM)]
        }
        Foe::Cell => {
            let body = ball(vec3(0.36, 0.38, 0.44), 1, IVORY)
                .rough(0.02, 7)
                .at(0.17, 0.0, 0.0)
                .both()
                // Two cores, for the two it will become.
                .and(ball(vec3(0.17, 0.10, 0.19), 0, rgb(0x8a62c8)).at(0.18, 0.33, -0.04).both())
                .and(block(vec3(0.03, 0.05, 0.50), WINE).at(0.0, 0.28, -0.06))
                .and(glare(0.17, 0.05, 0.40, 0.08));
            vec![body]
        }
        Foe::Half => {
            let body = ball(vec3(0.31, 0.32, 0.33), 1, IVORY)
                .rough(0.02, 9)
                .and(ball(vec3(0.15, 0.09, 0.16), 0, rgb(0x8a62c8)).at(0.02, 0.28, -0.04))
                .and(ball(vec3(0.13, 0.12, 0.06), 0, INK).at(0.0, 0.04, 0.29))
                .and(gem(0.085, HOT).at(0.0, 0.04, 0.34))
                // The torn side.
                .and((-1..=1).fold(Clay::default(), |c, n| {
                    c.and(needle(vec3(-0.24, 0.08 * n as f32, 0.12 * n as f32), vec3(-0.16, 0.05, 0.0), 0.09, rgb(0x8a62c8), IVORY))
                }));
            vec![body]
        }
        Foe::Clot => {
            let red = lathe(&[(-0.07, 0.20), (0.0, 0.29), (0.07, 0.24), (0.03, 0.10)], 7, BLOOD);
            let mut body = Clay::default();
            for (x, y, z, a, b) in [(0.0, 0.10, 0.0, 0.1, 0.0), (0.20, 0.26, -0.10, 0.4, 0.5), (-0.22, 0.30, -0.06, 0.3, -0.5), (0.02, 0.42, 0.10, 0.5, 0.1), (-0.02, 0.60, -0.10, -0.2, 0.2)] {
                body.add(&red, bone(vec3(x, y, z), rx(a) * rz(-b)) * even(1.15));
            }
            // Threads hold it together.
            for (a, b) in [(0.5, 0.1), (-0.4, -0.6)] {
                body = body.and(hoop(0.43, 0.04, 0.04, 8, IVORY).turn(rx(a) * rz(b)).at(0.0, 0.34, 0.0));
            }
            let body = body.and(glare(0.13, 0.34, 0.40, 0.075));
            let plate = lathe(&[(-0.04, 0.12), (0.0, 0.17), (0.04, 0.12)], 6, glow(0xff8a90, 0.5));
            vec![body, plate, stub(0.15, WINE)]
        }
        Foe::Lancer => {
            let body = lathe(&[(-0.30, 0.10), (-0.12, 0.24), (0.14, 0.27), (0.26, 0.14)], 7, IVORY)
                .and(lathe(&[(-0.16, 0.232), (-0.08, 0.255)], 7, WINE))
                .and(leaf(0.62, 0.42, 0.42, BLOOD).turn(ry(PI)).at(0.0, 0.20, -0.10));
            let head = lathe(&[(-0.14, 0.13), (0.0, 0.20), (0.14, 0.15), (0.24, 0.0)], 6, IVORY)
                .and(block(vec3(0.26, 0.055, 0.10), HOT).at(0.0, 0.02, 0.15))
                .and(leaf(0.46, 0.18, 0.10, BLOOD).turn(rx(-0.8) * ry(PI)).at(0.0, 0.14, 0.0));
            let lance = ahead(
                lathe(&[(-0.45, 0.03), (0.10, 0.045), (0.12, 0.15), (0.20, 0.08), (0.85, 0.045)], 6, IVORY)
                    .and(lathe(&[(0.85, 0.055), (1.15, 0.0)], 4, HOT)),
            );
            vec![body, head, lance, tube(&[(Vec3::ZERO, 0.07), (vec3(0.0, -0.36, 0.0), 0.05)], 4, WINE).and(stub(0.10, IVORY).at(0.0, -0.42, 0.03))]
        }
        Foe::Pulser => {
            let nozzle = tube(&[(Vec3::ZERO, 0.06), (vec3(0.0, 0.20, 0.0), 0.12)], 5, WINE).and(disc(0.203, 0.085, HOT));
            let body = ball(vec3(0.33, 0.32, 0.33), 1, IVORY)
                .and(around(9, 0.0, &ahead(nozzle).at(0.0, 0.0, 0.27)))
                .and(lathe(&[(0.0, 0.17), (0.12, 0.13), (0.10, 0.09)], 7, WINE).and(disc(0.10, 0.09, HOT)).at(0.0, 0.27, 0.0))
                .and(glare(0.12, 0.17, 0.27, 0.055));
            vec![body, leg(0.34, 0.05, 0.42, 0.055, WINE)]
        }
        Foe::Caller => {
            let robe = lathe(&[(-0.55, 0.40), (-0.48, 0.42), (-0.05, 0.22), (0.22, 0.17)], 8, WINE)
                .and(lathe(&[(-0.50, 0.425), (-0.38, 0.375)], 8, IVORY))
                .and(ball(vec3(0.20, 0.19, 0.19), 1, IVORY).at(0.0, 0.28, 0.02))
                .and(glare(0.09, 0.28, 0.17, 0.05));
            // The horn curls back from the head and opens to the front.
            let horn = tube(
                &[
                    (vec3(0.0, 0.38, -0.02), 0.08),
                    (vec3(0.0, 0.50, -0.20), 0.10),
                    (vec3(0.0, 0.74, -0.24), 0.13),
                    (vec3(0.0, 0.92, -0.06), 0.17),
                ],
                7,
                IVORY,
            )
            .and(lathe(&[(0.0, 0.17), (0.20, 0.32), (0.22, 0.27), (0.06, 0.12)], 8, IVORY).and(disc(0.09, 0.15, HOT)).turn(rx(1.05)).at(0.0, 0.92, -0.06));
            let arm = tube(&[(Vec3::ZERO, 0.07), (vec3(0.10, -0.20, 0.10), 0.10)], 5, WINE).and(ball(Vec3::splat(0.075), 0, IVORY).at(0.11, -0.24, 0.13));
            vec![robe, horn, arm.clone(), arm.mirrored()]
        }
        Foe::Volley => {
            let body = ball(vec3(0.30, 0.34, 0.30), 1, IVORY)
                .and(lathe(&[(-0.10, 0.315), (0.0, 0.32)], 9, WINE))
                .and(glare(0.13, 0.04, 0.26, 0.065));
            let quill = lathe(&[(0.0, 0.05), (0.42, 0.07), (0.56, 0.10)], 5, WINE).and(lathe(&[(0.52, 0.11), (0.78, 0.0)], 5, HOT));
            vec![body, quill, stub(0.12, WINE)]
        }
        Foe::Antibody => {
            // A white Y that hops on its one foot.
            let blue = glow(0x7ab8ff, 0.9);
            let stem = lathe(&[(-0.70, 0.06), (-0.62, 0.17), (-0.30, 0.13), (0.0, 0.20), (0.18, 0.26), (0.34, 0.16)], 7, FROST)
                .and(lathe(&[(-0.34, 0.15), (-0.27, 0.15)], 7, blue))
                .and(ball(vec3(0.21, 0.13, 0.08), 0, INK).at(0.0, 0.14, 0.21))
                .and(block(vec3(0.30, 0.07, 0.06), HOT).at(0.0, 0.15, 0.28));
            let arm = tube(&[(Vec3::ZERO, 0.15), (vec3(0.24, 0.26, 0.0), 0.14), (vec3(0.42, 0.56, 0.04), 0.17)], 6, FROST)
                .and(tube(&[(vec3(0.26, 0.30, 0.0), 0.165), (vec3(0.31, 0.38, 0.01), 0.17)], 6, blue))
                .and(needle(vec3(0.32, 0.56, 0.04), vec3(-0.05, 0.30, 0.10), 0.09, FROST, HOT))
                .and(needle(vec3(0.52, 0.52, 0.04), vec3(0.10, 0.26, 0.10), 0.09, FROST, HOT));
            let shield = ahead(lathe(&[(-0.03, 0.30), (0.02, 0.32), (0.07, 0.20), (0.10, 0.0)], 8, rgb(0xf6faff))).and(ahead(gem(0.07, blue)).at(0.0, 0.0, 0.10));
            vec![stem, arm.clone(), arm.mirrored(), shield]
        }
        _ => boss_parts(kind),
    }
}

fn boss_parts(_: Foe) -> Vec<Clay> {
    vec![]
}

// ---- movement ----

/// Draws the parts of one creature.
struct Rig<'a> {
    s: &'a mut Stage,
    parts: &'a [Clay],
    tint: Paint,
}

impl Rig<'_> {
    fn put(&mut self, n: usize, at: Affine3A) {
        self.s.draw(&self.parts[n], at, self.tint);
    }

    /// Stretches a part that is one unit long along +y from `a` to `b`.
    fn span(&mut self, n: usize, root: Affine3A, a: Vec3, b: Vec3, wide: f32) {
        let d = b - a;
        // Turned so that the part's -z side stays below.
        let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(d).normalize_or(Vec3::Z);
        let turn = Mat3A::from_cols((side * wide).into(), d.into(), (up * wide).into());
        self.put(n, root * Affine3A { matrix3: turn, translation: a.into() });
    }

    /// Two feet under a body.
    fn feet(&mut self, n: usize, root: Affine3A, p: &BeastPose, apart: f32, back: f32, rate: f32) {
        for side in [-1.0, 1.0] {
            let a = p.steps * rate + if side > 0.0 { PI } else { 0.0 };
            let (reach, lift) = (a.sin() * 0.55 / rate * p.speed, a.cos().max(0.0) * 0.4 / rate * p.speed);
            self.put(n, root * at(side * apart, lift - 0.12 * p.air, back + reach));
        }
    }

    /// Legs on both sides at these angles from the front; they step in turns and spread in a jump.
    fn legs(&mut self, n: usize, body: Affine3A, p: &BeastPose, angles: &[f32], from: f32, rate: f32) {
        for (k, angle) in angles.iter().enumerate() {
            for side in [1.0, -1.0] {
                let a = p.steps * rate + if (k % 2 == 0) == (side > 0.0) { 0.0 } else { PI };
                let step = a.sin() * 0.35 * p.speed;
                let lift = a.cos().max(0.0) * 0.35 * p.speed + 0.7 * p.air;
                let turn = side * (angle + step);
                let way = ry(turn - PI / 2.0);
                self.put(n, body * bone(ry(turn) * Vec3::Z * from, way * rz(lift)));
            }
        }
    }
}

/// Bodies turn hot while a blow is coming.
fn heat(flash: Paint, warn: f32) -> Paint {
    if flash[3] > 0.0 || warn <= 0.0 { flash } else { [1.0, 0.13, 0.03, 0.42 * warn] }
}

/// A swelling that keeps the volume: wider when flatter.
fn squash(k: f32) -> Affine3A {
    size(vec3(1.0 + k * 0.5, 1.0 - k, 1.0 + k * 0.5))
}

impl Beasts {
    pub fn draw(&self, s: &mut Stage, kind: Foe, root: Affine3A, p: BeastPose, flash: Paint) {
        let r = &mut Rig { s, parts: &self.parts[kind as usize], tint: heat(flash, p.warn) };
        let t = p.time;
        let breath = (t * 2.4).sin();
        let (w, hit) = (ease(p.warn), p.strike);
        let shake = (t * 47.0).sin() * 0.03 * w;
        // Lean back while winding up, forward in the blow.
        let lean = hit * 0.45 - w * 0.45 + 0.12 * p.speed;
        let hop = |rate: f32, high: f32| (p.steps * rate).sin().abs() * high * p.speed;
        match kind {
            Foe::Mite => {
                let body = root * bone(vec3(shake, 0.24 + hop(9.0, 0.05) + 0.10 * w, 0.18 * hit - 0.08 * w), rx(lean * 1.2));
                r.put(0, body);
                let open = 0.15 + 0.9 * w - 0.4 * hit + 0.1 * breath;
                r.put(1, body * bone(vec3(0.13, -0.03, 0.27), ry(open)));
                r.put(2, body * bone(vec3(-0.13, -0.03, 0.27), ry(-open)));
                r.legs(3, root * at(0.0, 0.22, 0.0), &p, &[0.75, 1.57, 2.4], 0.12, 9.0);
            }
            Foe::Spitter => {
                r.feet(2, root, &p, 0.17, 0.02, 7.0);
                let body = root * bone(vec3(shake, 0.44 + hop(7.0, 0.07), 0.0), rx(lean * 0.6) * rz((p.steps * 3.5).sin() * 0.1 * p.speed));
                r.put(0, body * squash(-0.10 * w + 0.12 * hit + breath * 0.02) * even(1.0 + 0.16 * w));
                r.put(1, body * bone(vec3(0.0, 0.30, 0.04), rx(0.85 - 0.35 * w + 0.35 * hit)) * size(vec3(1.0 + 0.4 * w, 1.0 - 0.25 * w + 0.35 * hit, 1.0 + 0.4 * w)));
            }
            Foe::Tusker => {
                let low = if p.rush { 0.22 } else { 0.20 * w };
                let body = root * bone(vec3(shake, 0.42 + hop(8.0, 0.05), -0.22 * w), rx(low + 0.03 * breath));
                r.put(0, body);
                r.legs(1, root * at(0.0, 0.38, -0.08 - 0.15 * w), &p, &[0.9, 1.6, 2.35], 0.28, 8.0);
            }
            Foe::Puffcap => {
                r.feet(2, root, &p, 0.13, 0.03, 8.0);
                let body = root * bone(vec3(shake, 0.40 + hop(8.0, 0.06), 0.0), rz((p.steps * 4.0).sin() * 0.12 * p.speed) * rx(-0.15 * w));
                r.put(0, body);
                let swell = squash(0.30 * w - 0.35 * hit + breath * 0.03);
                r.put(1, body * bone(vec3(0.0, 0.18 + 0.12 * hit, -0.02), rx(-0.48)) * swell);
            }
            Foe::Digger => {
                let body = root * bone(vec3(shake, 0.29 + hop(7.0, 0.04), 0.0), rx(lean * 1.3) * ry((p.steps * 3.5).sin() * 0.14 * p.speed));
                r.put(0, body);
                for side in [-1.0f32, 1.0] {
                    let dig = (p.steps * 7.0).sin() * side * p.speed;
                    let up = 1.1 * w - 0.4 * hit + 0.25 * dig.max(0.0);
                    r.put(1, body * bone(vec3(side * 0.36, -0.10 + 0.30 * w, 0.20 + 0.10 * dig), ry(side * 0.35) * rx(-up)));
                }
            }
            Foe::Barnacle => {
                r.put(0, root * squash(-0.10 * w + 0.12 * hit + 0.015 * breath));
                r.put(2, root * at(0.0, 0.40 + 0.24 * w, 0.0) * even(0.85 + 0.75 * w + 0.4 * hit + 0.05 * breath));
                for n in 0..5 {
                    let a = n as f32 / 5.0 * TAU + 0.3;
                    let wave = (t * 1.8 + n as f32 * 1.3).sin() * 0.14;
                    r.put(1, root * bone(vec3(a.sin() * 0.14, 0.46, a.cos() * 0.14), ry(a) * rx(0.15 + wave + 0.75 * w)) * even(1.0 - 0.35 * w + 0.3 * hit));
                }
            }
            Foe::Drifter => {
                let body = root * bone(vec3(shake * 2.0, 0.78 + 0.07 * (t * 1.9).sin(), 0.0), rx(0.25 * p.speed));
                r.put(0, body * even(1.0 + 0.45 * w + 0.03 * breath));
                for n in 0..5 {
                    let a = n as f32 / 5.0 * TAU;
                    let trail = (t * 2.6 + n as f32 * 1.9).sin() * 0.22;
                    r.put(1, body * bone(vec3(a.sin() * 0.2, -0.24, a.cos() * 0.2), rx(0.5 * p.speed + trail) * rz(trail * 0.7)));
                }
            }
            Foe::Whistler => {
                r.feet(2, root, &p, 0.13, 0.03, 8.0);
                let body = root * bone(vec3(shake, 0.44 + hop(8.0, 0.09), 0.0), rx(lean * 0.7));
                r.put(0, body * squash(-0.14 * w + 0.12 * hit + 0.02 * breath));
                for n in -1..=1 {
                    let k = n as f32;
                    let blow = 1.0 + 0.30 * w - 0.15 * hit + 0.05 * (t * 5.0 + k).sin();
                    r.put(1, body * bone(vec3(k * 0.13, 0.24, 0.02), ry(k * 0.75) * rx(0.80 - 0.25 * w)) * even(blow));
                }
            }
            Foe::Clinger => {
                let low = 0.26 - 0.12 * w + hop(7.0, 0.04);
                let body = root * bone(vec3(shake, low, 0.0), rx(-0.10 - 0.25 * w + 0.3 * p.air));
                r.put(0, body);
                for (k, a) in [0.75f32, 2.35].into_iter().enumerate() {
                    for side in [1.0f32, -1.0] {
                        let phase = p.steps * 6.0 + if (k == 0) == (side > 0.0) { 0.0 } else { PI };
                        let turn = side * (a + 0.4 * phase.sin() * p.speed);
                        let bend = 0.35 * phase.cos().max(0.0) * p.speed + 0.35 * w - 0.35 * p.air;
                        r.put(1, body * bone(ry(turn) * Vec3::Z * 0.14 + Vec3::Y * 0.02, ry(turn - PI / 2.0) * rz(bend)) * size(vec3(1.0 - 0.2 * w + 0.4 * p.air, 1.0, 1.0)));
                    }
                }
            }
            Foe::Bellow => {
                for z in [0.24, -0.24] {
                    let q = BeastPose { steps: p.steps + z * 2.0, ..p };
                    r.feet(2, root, &q, 0.30, z, 5.0);
                }
                let puff = 0.35 * w - 0.35 * hit + 0.06 * breath;
                let body = root * bone(vec3(shake, 0.60 + hop(5.0, 0.04), 0.0), rx(-0.25 * w + 0.12 * hit));
                r.put(0, body * at(0.0, 0.0, -0.05 - 0.10 * w) * size(vec3(1.0 + 0.4 * puff, 1.0 + 0.4 * puff, 1.0 + puff)));
                r.put(1, body * at(0.0, 0.0, 0.22 + 0.12 * puff) * size(vec3(1.0 - 0.25 * w + 0.3 * hit, 1.0 - 0.25 * w + 0.3 * hit, 1.0)));
            }
            Foe::Gnat => {
                let dart = vec3((t * 5.3).sin() * 0.05, 0.62 + (t * 7.0).sin() * 0.05 + 0.10 * w - 0.25 * hit, 0.20 * hit - 0.12 * w);
                let body = root * bone(dart, rx(0.2 + lean)) * even(1.3);
                r.put(0, body);
                let flap = (t * 46.0).sin() * 0.7;
                r.put(1, body * bone(vec3(0.05, 0.08, -0.03), rz(flap + 0.25)));
                r.put(2, body * bone(vec3(-0.05, 0.08, -0.03), rz(-flap - 0.25)));
            }
            Foe::Veil => {
                let body = root * bone(vec3(shake, 0.62 + 0.04 * breath + 0.12 * w, 0.0), rx(0.18 * p.speed - 0.15 * w));
                r.put(0, body);
                let open = 0.55 * w + 0.12 * (t * 1.7).sin() - 0.45;
                r.put(1, body * bone(vec3(0.16, 0.12, 0.0), rz(open) * ry(0.35 - 0.3 * w)) * even(1.0 + 0.25 * w));
                r.put(2, body * bone(vec3(-0.16, 0.12, 0.0), rz(-open) * ry(-0.35 + 0.3 * w)) * even(1.0 + 0.25 * w));
                if hit > 0.05 {
                    r.put(3, root * at(0.0, 0.55, 0.0) * even(1.9 - hit));
                }
            }
            Foe::Leech => {
                let mut spine = [Vec3::ZERO; 5];
                for (n, v) in spine.iter_mut().enumerate() {
                    let k = n as f32;
                    let wave = p.steps * 6.0 - k * 1.5;
                    let rear = (0.42 * w * (1.0 - k * 0.45)).max(0.0);
                    *v = vec3(
                        (t * 1.6 + k * 1.1).sin() * 0.05 + shake,
                        0.21 - k * 0.022 + wave.sin().max(0.0) * 0.16 * p.speed + rear,
                        0.24 - k * 0.24 + 0.22 * hit * (1.0 - k * 0.25) - 0.10 * w,
                    );
                }
                for n in 0..4 {
                    r.span(1, root, spine[n], spine[n + 1], [0.22, 0.215, 0.17, 0.11][n]);
                }
                r.put(0, root * bone(spine[0] + Vec3::Z * 0.06, rx(-0.5 * w + 0.15 * breath)) * even(1.0 + 0.25 * w));
            }
            Foe::Blister => {
                r.feet(1, root, &p, 0.22, 0.05, 6.0);
                let wobble = 0.05 * (t * 4.0).sin() + (p.steps * 12.0).sin() * 0.06 * p.speed;
                let body = root * bone(vec3(shake, 0.44 + hop(6.0, 0.06), 0.15 * hit), rx(lean * 0.8));
                r.put(0, body * squash(wobble - 0.12 * w + 0.18 * hit) * even(1.0 + 0.12 * w));
            }
            Foe::Slinger => {
                let body = root * bone(vec3(shake, 0.34 + hop(7.0, 0.04), 0.0), rx(-0.20 * w + 0.15 * hit));
                r.put(0, body);
                r.legs(3, root * at(0.0, 0.28, 0.0), &p, &[0.95, 2.1], 0.20, 7.0);
                let arm = body * bone(vec3(0.0, 0.08, -0.22), rx(-0.75 * w + 1.35 * hit + 0.06 * breath));
                r.put(1, arm);
                if hit < 0.05 {
                    r.put(2, arm * at(0.0, 0.92, 0.06) * even(0.8 + 0.5 * w + 0.04 * breath));
                }
            }
            Foe::Stonebelly => {
                r.feet(4, root, &p, 0.30, 0.05, 4.5);
                let low = 0.72 + hop(4.5, 0.06) - 0.14 * w + 0.02 * breath;
                let body = root * bone(vec3(shake, low, 0.0), rx(0.30 * w - 0.25 * p.air + 0.2 * hit) * rz((p.steps * 2.25).sin() * 0.08 * p.speed));
                r.put(0, body);
                r.put(1, body * bone(vec3(0.0, 0.47, 0.24), rx(-0.25 * w)));
                let raise = 0.3 * breath * 0.2 - 0.9 * w - 2.3 * p.air + 0.6 * hit;
                let swing = (p.steps * 2.25).sin() * 0.4 * p.speed;
                r.put(2, body * bone(vec3(0.54, 0.20, 0.02), rx(raise + swing) * rz(0.15 + 0.4 * p.air)));
                r.put(3, body * bone(vec3(-0.54, 0.20, 0.02), rx(raise - swing) * rz(-0.15 - 0.4 * p.air)));
            }
            Foe::Brooder => {
                r.feet(2, root, &p, 0.24, 0.05, 5.0);
                let body = root * bone(vec3(shake, 0.42 + hop(5.0, 0.05) - 0.06 * w, 0.0), rx(0.10 * w) * rz((p.steps * 2.5).sin() * 0.1 * p.speed));
                r.put(0, body * squash(0.10 * w - 0.12 * hit));
                // The top egg is about to hatch.
                r.put(1, body * bone(vec3(0.0, 0.42 + 0.20 * w, -0.08), rz(shake * 12.0)) * even(1.0 + 0.45 * w + 0.03 * breath));
            }
            Foe::Maggot => {
                let wave = p.steps * 9.0 + t * 2.0;
                let y = |k: f32| 0.13 + (wave - k * 2.0).sin().max(0.0) * 0.10 * (0.2 + p.speed);
                let head = vec3(shake, y(0.0) + 0.14 * w, 0.15 + 0.14 * hit - 0.06 * w);
                let (mid, tail) = (vec3(0.0, y(1.0), -0.04), vec3(0.03, y(2.0) - 0.02, -0.26));
                r.span(1, root, head, mid, 0.145);
                r.span(2, root, mid.lerp(head, 0.15), mid.lerp(tail, 0.25), 0.15);
                r.span(1, root, mid.lerp(tail, 0.2), tail, 0.115);
                r.put(0, root * bone(head, rx(-0.5 * w)));
            }
            Foe::Lasher => {
                // Upright like a cobra; stretched out flat in a run.
                let flat = if p.rush { 1.0 } else { 0.55 * hit };
                let mut spine = [Vec3::ZERO; 7];
                for (n, v) in spine.iter_mut().enumerate() {
                    let k = n as f32;
                    let up = [
                        vec3(0.0, 0.95 + 0.06 * w, 0.18 - 0.42 * w),
                        vec3(0.0, 0.72, 0.02 - 0.34 * w),
                        vec3(0.0, 0.42, 0.02 - 0.12 * w),
                        vec3(0.0, 0.15, -0.08),
                        vec3(0.20, 0.13, -0.28),
                        vec3(-0.02, 0.12, -0.50),
                        vec3(-0.22, 0.08, -0.66),
                    ][n];
                    let along = vec3((t * 22.0 + k * 1.2).sin() * 0.09, 0.22, 0.75 - k * 0.27);
                    let sway = vec3((t * 2.2 + p.steps * 4.0 - k * 0.6).sin() * 0.07 * (1.0 - k / 8.0) + shake, 0.0, 0.0);
                    *v = (up + sway).lerp(along, flat);
                }
                for n in 0..6 {
                    r.span(1 + n % 2, root, spine[n], spine[n + 1], [0.10, 0.125, 0.145, 0.145, 0.12, 0.08][n]);
                }
                r.put(0, root * bone(spine[0] + vec3(0.0, 0.02, 0.05), rx(0.15 - 0.4 * w * (1.0 - flat))));
            }
            Foe::Cell | Foe::Half => {
                let big = if kind == Foe::Cell { 1.0 } else { 0.8 };
                let wobble = 0.06 * (t * 3.1).sin() + (p.steps * 7.0).sin() * 0.10 * p.speed;
                let body = root * bone(vec3(shake, 0.38 * big + hop(3.5, 0.10), 0.20 * hit - 0.10 * w), rx(lean * 0.8));
                r.put(0, body * squash(wobble + 0.20 * w - 0.22 * hit));
            }
            Foe::Clot => {
                r.feet(2, root, &p, 0.20, 0.03, 5.0);
                let body = root * bone(vec3(shake, 0.22 + hop(5.0, 0.05), 0.0), rx(-0.1 * w) * rz((p.steps * 2.5).sin() * 0.1 * p.speed));
                r.put(0, body * squash(0.03 * breath - 0.06 * w));
                for n in 0..4 {
                    let a = t * (1.1 + 3.0 * w) + n as f32 * TAU / 4.0;
                    let far = 0.66 - 0.14 * w + 0.7 * hit;
                    r.put(1, root * bone(vec3(a.sin() * far, 0.55 + 0.08 * (a * 2.0).sin(), a.cos() * far), ry(a) * rx(PI / 2.0)));
                }
            }
            Foe::Lancer => {
                let run = if p.rush { 1.0 } else { 0.0 };
                let body = root * bone(vec3(shake, 0.72 + hop(8.0, 0.07) - 0.08 * w, -0.14 * w), rx(0.45 * run + 0.12 * p.speed - 0.18 * w));
                for side in [-1.0f32, 1.0] {
                    let a = (p.steps * 5.0).sin() * side * 0.8 * p.speed + side * 0.35 * w;
                    r.put(3, root * bone(vec3(side * 0.11, 0.50, -0.14 * w), rx(a)));
                }
                r.put(0, body);
                r.put(1, body * bone(vec3(0.0, 0.40, 0.03), rx(-0.35 * run)));
                let aim = 0.30 * (1.0 - w) * (1.0 - run);
                r.put(2, body * bone(vec3(0.27, 0.05, 0.12 - 0.38 * w + 0.25 * hit), rx(-aim - 0.35 * run)));
            }
            Foe::Pulser => {
                let pump = 0.12 * p.beat + 0.22 * w - 0.20 * hit;
                let body = root * bone(vec3(shake, 0.52 + hop(6.0, 0.05), 0.0), ry((t * 0.9).sin() * 0.15));
                r.put(0, body * even(1.0 + pump));
                r.legs(1, root * at(0.0, 0.42, 0.0), &p, &[0.6, 1.57, 2.55], 0.14, 6.0);
            }
            Foe::Caller => {
                let body = root * bone(vec3(shake, 0.56 + 0.02 * breath, 0.0), rx(0.10 * p.speed - 0.28 * w + 0.35 * hit) * rz((p.steps * 3.0).sin() * 0.09 * p.speed));
                r.put(0, body);
                r.put(1, body * size(vec3(1.0 + 0.22 * w, 1.0 + 0.10 * w, 1.0 + 0.22 * w)));
                r.put(2, body * bone(vec3(0.18, 0.14, 0.04), rx(-2.2 * w) * rz(0.35 + 0.05 * breath)));
                r.put(3, body * bone(vec3(-0.18, 0.14, 0.04), rx(-2.2 * w) * rz(-0.35 - 0.05 * breath)));
            }
            Foe::Volley => {
                r.feet(2, root, &p, 0.15, 0.03, 7.0);
                let body = root * bone(vec3(shake, 0.44 + hop(7.0, 0.07), -0.08 * w), rx(lean * 0.5));
                r.put(0, body);
                for n in -2..=2 {
                    let k = n as f32;
                    // The fan folds down to aim.
                    let turn = rz(-k * 0.42 * (1.0 - 0.3 * w)) * rx(-0.15 + 0.95 * w + 0.5 * hit);
                    r.put(1, body * bone(vec3(k * 0.07, 0.14, -0.16), turn) * size(vec3(1.0, 1.0 - 0.45 * hit, 1.0)));
                }
            }
            Foe::Antibody => {
                let bounce = (p.steps * 3.2).sin().abs() * 0.22 * p.speed;
                let body = root * bone(vec3(shake, 0.72 + bounce - 0.12 * w + 0.02 * breath, 0.0), rx(0.15 * p.speed - 0.25 * w + 0.25 * hit + 0.3 * p.air));
                r.put(0, body * size(vec3(1.0, 1.0 - 0.10 * w + 0.12 * p.air, 1.0)));
                let grab = -0.35 * w + 0.9 * p.air + 0.6 * hit;
                r.put(1, body * bone(vec3(0.10, 0.12, 0.0), rx(grab) * rz(0.06 * breath - 0.2 * w)));
                r.put(2, body * bone(vec3(-0.10, 0.12, 0.0), rx(grab) * rz(-0.06 * breath + 0.2 * w)));
                r.put(3, body * bone(vec3(0.30, -0.12, 0.26), ry(0.35)));
            }
            _ => boss(r, kind, root, &p),
        }
    }
}

fn boss(_: &mut Rig, _: Foe, _: Affine3A, _: &BeastPose) {}
