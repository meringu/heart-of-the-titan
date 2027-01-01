//! The creatures and bosses: a few parts each, and how the parts move.

use crate::{creatures::*, library::Stage, shapes::*};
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
    /// 0 to 1, how far a Clam stands open.
    pub open: f32,
    /// 0 to 1, how full a Pilferer's pouch is.
    pub full: f32,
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
        Foe::Webber => 1.05,
        Foe::Clam => 0.75,
        Foe::Angler => 1.55,
        Foe::Kite => 1.20,
        Foe::Pilferer => 0.80,
        Foe::Moulter => 0.90,
        Foe::Egg => 0.90,
        Foe::Drummer => 1.10,
        Foe::Sweeper => 1.90,
        Foe::Nest => 1.35,
        Foe::Hermit => 2.6,
        Foe::RootMother => 3.3,
        Foe::Choir => 3.3,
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
        Foe::Webber | Foe::Clam => RUST,
        Foe::Angler | Foe::Kite => TEAL,
        Foe::Pilferer => PLUM,
        Foe::Moulter | Foe::Egg => HUSK,
        Foe::Drummer => BLOOD,
        Foe::Sweeper => IVORY,
        Foe::Nest => STRAW,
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
const HUSK: Paint = rgb(0xf0e2c0);
const STRAW: Paint = rgb(0xe8c468);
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
    let (back, rim, hot) = (point(0.6, -1.5), point(1.42, 0.2), point(1.0, 0.45));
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

/// Rings joined up like `lathe`, open at both ends.
fn open(rings: &[(f32, f32)], sides: usize, paint: Paint) -> Clay {
    let mut out = lathe(rings, sides, paint);
    let caps = sides * 6;
    // The ends are the last six corners of each side.
    let side = out.corners.len() / sides;
    if out.corners.len() == sides * (rings.len() - 1) * 6 + caps {
        let mut n = 0;
        out.corners.retain(|_| {
            n += 1;
            (n - 1) % side < side - 6
        });
    }
    out
}

/// A row of rings whose stripes take turns in colour, open at both ends.
fn striped(rings: &[(f32, f32)], sides: usize, paints: [Paint; 2]) -> Clay {
    rings.windows(2).enumerate().fold(Clay::default(), |c, (n, w)| c.and(open(w, sides, paints[n % 2])))
}

/// Half a clam: a ribbed fan that spreads from the hinge at the origin to +z, `deep` high.
fn fan(deep: f32, out: [Paint; 2], inside: Paint) -> Clay {
    const RIBS: usize = 11;
    let point = |n: usize, k: f32, deep: f32| {
        let a = (n as f32 / RIBS as f32 - 0.5) * 2.7;
        let long = 1.12 * a.cos().max(0.0).powf(0.42) * if n % 2 == 0 { 1.0 } else { 0.94 };
        let high = deep * (k.powf(0.7) * PI * 0.93).sin() * (0.35 + 0.65 * a.cos().max(0.0)) * if n % 2 == 0 { 1.0 } else { 0.88 };
        vec3(a.sin() * long * k * 0.78, high, a.cos() * long * k)
    };
    let mut clay = Clay::default();
    for n in 0..RIBS {
        for w in [0.0f32, 0.30, 0.68, 1.0].windows(2) {
            let paint = shade(out[n % 2], 0.85 + 0.2 * w[0]);
            clay.quad(point(n, w[0], deep), point(n, w[1], deep), point(n + 1, w[1], deep), point(n + 1, w[0], deep), paint);
        }
        for w in [0.0f32, 0.55, 1.0].windows(2) {
            let low = deep * 0.75;
            clay.quad(point(n + 1, w[0], low), point(n + 1, w[1], low), point(n, w[1], low), point(n, w[0], low), inside);
        }
    }
    clay
}

/// Sticks laid round a hollow, higher and wider than they are tidy.
fn straw(count: usize, low: f32, high: f32, wide: impl Fn(f32) -> f32) -> Clay {
    let mut dice = Dice(4_711);
    let mut clay = Clay::default();
    for n in 0..count {
        let (a, k) = (n as f32 * 2.399_963, dice.range(0.0, 1.0));
        let r = wide(k);
        let at = vec3(a.sin() * r, low + (high - low) * k, a.cos() * r);
        let along = vec3(a.cos(), dice.range(-0.45, 0.45), -a.sin()) * dice.range(0.30, 0.52);
        let away = vec3(a.sin(), 0.1, a.cos()) * 0.14;
        clay = clay.and(tube(&[(at - along, 0.055), (at + along + away, 0.02)], 3, shade(STRAW, dice.range(0.55, 1.15))));
    }
    clay
}

/// A long curved blade from 0.35 to 1.45 along +z, sharp towards -x, seen from both sides.
fn cleaver() -> Clay {
    let spine = [(0.02, 0.36), (0.10, 0.66), (0.10, 1.00), (-0.02, 1.28), (-0.26, 1.50)];
    let edge = [(-0.10, 0.36), (-0.12, 0.66), (-0.13, 1.00), (-0.19, 1.24), (-0.26, 1.50)];
    let mut out = Clay::default();
    let p = |(x, z): (f32, f32), y: f32| vec3(x, y, z);
    for n in 0..4 {
        let (a, b, c, d) = (spine[n], spine[n + 1], edge[n + 1], edge[n]);
        for (y, paint) in [(0.035f32, FROST), (-0.035, shade(FROST, 0.7))] {
            let q = [p(a, y), p(b, y), p(c, 0.0), p(d, 0.0)];
            if y > 0.0 { out.quad(q[3], q[2], q[1], q[0], paint) } else { out.quad(q[0], q[1], q[2], q[3], paint) }
        }
        out.quad(p(b, -0.035), p(a, -0.035), p(a, 0.035), p(b, 0.035), IVORY);
        // The sharp side glows.
        let (e, f) = (p(d, 0.012), p(c, 0.012));
        let wide = Vec3::X * 0.045;
        out.quad(e - wide, f - wide, f + wide, e + wide, HOT);
    }
    out
}

/// Coins that look out of a pouch.
fn many_coins() -> Clay {
    [(0.0, 0.03, 0.4), (0.08, -0.05, 1.2), (-0.08, -0.03, -0.9)]
        .into_iter()
        .fold(Clay::default(), |c, (x, z, a)| c.and(lathe(&[(-0.02, 0.085), (0.02, 0.085)], 6, glow(0xf0b440, 0.8)).turn(ry(a) * rx(1.1)).at(x, 0.50, z)))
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
            let snout = striped(&[(0.0, 0.12), (0.16, 0.09), (0.30, 0.11), (0.44, 0.21)], 7, [BROWN, RUST]).and(disc(0.44, 0.21, RUST)).and(disc(0.447, 0.16, HOT));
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
            let horn = striped(&[(0.0, 0.07), (0.22, 0.065), (0.38, 0.10), (0.50, 0.18)], 6, [DEEP, CORAL]).and(disc(0.50, 0.18, CORAL)).and(disc(0.507, 0.135, HOT));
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
                &[(-0.52, 0.02), (-0.42, 0.44), (-0.32, 0.34), (-0.20, 0.54), (-0.08, 0.38), (0.04, 0.55), (0.16, 0.38), (0.28, 0.44), (0.32, 0.01)],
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
                .and(ahead(striped(&[(-0.34, 0.01), (-0.24, 0.10), (-0.14, 0.12), (-0.05, 0.08)], 5, [CORAL, DEEP])))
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
        Foe::Webber => {
            let body = ball(vec3(0.22, 0.17, 0.24), 1, RUST).and(glare(0.095, 0.06, 0.20, 0.062));
            // The sac carries threads, wound round.
            let sac = ball(vec3(0.29, 0.27, 0.31), 1, glow(0xf4ecff, 0.35))
                .and(hoop(0.295, 0.018, 0.018, 9, rgb(0xb8a8c8)).turn(rx(0.5)))
                .and(gem(0.09, HOT).at(0.0, 0.0, -0.30));
            let long = tube(&[(Vec3::ZERO, 0.035), (vec3(0.34, 0.40, 0.0), 0.03), (vec3(0.66, -0.50, 0.0), 0.012)], 3, BROWN);
            vec![body, sac, long]
        }
        Foe::Clam => {
            let lid = fan(0.44, [RUST, BONE], CORAL);
            let bed = fan(0.26, [BROWN, rgb(0xc8a88c)], CORAL).turn(rz(PI));
            let inside = ball(vec3(0.26, 0.16, 0.24), 1, HOT);
            vec![lid, bed, inside, glare(0.15, 0.10, 0.18, 0.08)]
        }
        Foe::Angler => {
            let body = lathe(&[(-0.62, 0.02), (-0.44, 0.09), (-0.10, 0.17), (0.18, 0.19), (0.32, 0.12)], 7, TEAL)
                .put(size(vec3(0.85, 1.0, 1.35)))
                .and(dyed(ball(vec3(0.20, 0.19, 0.26), 1, TEAL), CORAL, |m| m.y < -0.04 && m.z > 0.0).at(0.0, 0.34, 0.05))
                .and(glare(0.12, 0.38, 0.23, 0.07))
                .and(needle(vec3(0.05, 0.22, 0.26), vec3(0.0, 0.10, 0.05), 0.03, BONE, BONE).both())
                // Fins at the sides, on the back and at the end.
                .and(leaf(0.42, 0.30, 0.06, CORAL).turn(rz(0.5) * ry(PI / 2.0 + 0.5)).at(0.12, 0.10, 0.0).both())
                .and(sheet(&[vec3(0.0, 0.30, -0.18), vec3(0.0, 0.44, -0.40), vec3(0.0, 0.16, -0.46), vec3(0.0, -0.14, -0.34), vec3(0.0, -0.30, -0.14)], CORAL))
                .and(leaf(0.40, 0.34, 0.0, CORAL).turn(rx(0.7) * ry(PI)).at(0.0, -0.54, 0.0));
            let rod = tube(&[(Vec3::ZERO, 0.04), (vec3(0.0, 0.52, 0.06), 0.035), (vec3(0.0, 0.82, 0.40), 0.028), (vec3(0.0, 0.80, 0.86), 0.014)], 4, DEEP);
            let thread = lathe(&[(0.0, 1.0), (1.0, 1.0)], 3, BONE);
            let hook = gem(0.095, HOT).and(tube(&[(vec3(0.0, -0.06, 0.0), 0.022), (vec3(0.0, -0.20, 0.03), 0.022), (vec3(0.0, -0.17, 0.13), 0.004)], 3, BONE));
            vec![body, rod, thread, hook]
        }
        Foe::Kite => {
            let wing = sheet(&[vec3(0.0, 0.02, 0.40), vec3(0.34, 0.03, 0.26), vec3(0.76, 0.06, -0.10), vec3(0.42, 0.02, -0.12), vec3(0.24, 0.0, -0.40), vec3(0.0, 0.0, -0.22)], TEAL)
                .and(sheet(&[vec3(0.30, 0.055, 0.22), vec3(0.76, 0.075, -0.10), vec3(0.42, 0.035, -0.10)], CORAL))
                .and(sheet(&[vec3(0.10, 0.04, -0.14), vec3(0.30, 0.035, -0.14), vec3(0.23, 0.02, -0.34)], CORAL));
            let body = wing.both().and(ball(vec3(0.13, 0.10, 0.27), 1, DEEP).at(0.0, 0.03, 0.12)).and(glare(0.075, 0.08, 0.31, 0.055));
            let seed = tube(&[(Vec3::ZERO, 0.010), (vec3(0.0, -0.16, 0.0), 0.010)], 3, BONE)
                .and(lathe(&[(-0.40, 0.0), (-0.28, 0.095), (-0.16, 0.0)], 5, HOT));
            let bow = leaf(0.18, 0.13, 0.02, CORAL).turn(ry(PI / 2.0)).both();
            vec![body, seed, lathe(&[(0.0, 1.0), (1.0, 0.8)], 3, DEEP), bow]
        }
        Foe::Pilferer => {
            let body = ball(vec3(0.17, 0.15, 0.36), 1, PLUM)
                .top(rgb(0x8c50cc), 0.8)
                .and(ahead(lathe(&[(-0.10, 0.15), (0.08, 0.15), (0.34, 0.03)], 6, PLUM)).at(0.0, 0.03, 0.32))
                .and(ball(Vec3::splat(0.045), 0, PINK).at(0.0, 0.03, 0.67))
                .and(leaf(0.24, 0.25, -0.05, PINK).turn(rx(-1.05)).turn(ry(PI - 0.6)).at(0.10, 0.12, 0.32).both())
                .and(glare(0.085, 0.10, 0.42, 0.048));
            let pouch = lathe(&[(-0.02, 0.10), (0.06, 0.25), (0.22, 0.27), (0.36, 0.15), (0.40, 0.08), (0.48, 0.13)], 7, rgb(0x78c0e0)).and(open(&[(0.365, 0.15), (0.41, 0.10)], 7, WINE));
            let coins = many_coins();
            vec![body, pouch, coins, stub(0.075, PINK), lathe(&[(0.0, 1.0), (1.0, 0.7)], 4, PINK)]
        }
        Foe::Moulter => {
            let body = ball(vec3(0.33, 0.30, 0.42), 1, PLUM)
                .and(ball(vec3(0.21, 0.19, 0.17), 1, PINK).at(0.0, 0.02, 0.36))
                .and(glare(0.095, 0.08, 0.48, 0.06))
                .and(needle(vec3(0.10, -0.07, 0.46), vec3(-0.05, -0.02, 0.17), 0.05, INK, INK).both())
                .and(block(vec3(0.05, 0.05, 0.50), ACID).at(0.0, 0.285, -0.10));
            // Half of the old skin, with a torn edge.
            let mut skin = Clay::default();
            for t in ball(vec3(0.41, 0.38, 0.49), 1, HUSK).corners.chunks(3) {
                let middle = (t[0].at + t[1].at + t[2].at) / 3.0;
                if middle.x > 0.09 && middle.y > -0.14 && middle.z < 0.20 {
                    let [a, b, c] = [t[0].at, t[1].at, t[2].at];
                    skin.tri(a, b, c, shade(HUSK, 0.86 + 0.5 * (middle.z * 9.0).sin().abs() * 0.3));
                    skin.tri(c * 0.95, b * 0.95, a * 0.95, shade(HUSK, 0.45));
                }
            }
            let ring = (0..3).fold(Clay::default(), |c, n| c.and(needle(vec3(0.20, 0.30 - 0.07 * n as f32, 0.02 - 0.18 * n as f32), vec3(0.06, 0.16, -0.05), 0.07, HUSK, HUSK)));
            let skin = skin.and(ring);
            vec![body, skin.clone(), skin.mirrored(), stub(0.12, WINE)]
        }
        Foe::Egg => {
            const RINGS: [(f32, f32); 6] = [(-0.02, 0.18), (0.10, 0.32), (0.32, 0.38), (0.56, 0.31), (0.74, 0.17), (0.82, 0.0)];
            let on = |a: f32, h: f32| {
                let k = RINGS.windows(2).find(|w| h <= w[1].0).map_or(0.0, |w| w[0].1 + (w[1].1 - w[0].1) * (h - w[0].0) / (w[1].0 - w[0].0));
                vec3(a.sin() * k, h, a.cos() * k) * vec3(1.01, 1.0, 1.01)
            };
            let line = |a: f32, r: f32, bend: f32, paint: Paint| {
                let points: Vec<_> = [0.10, 0.32, 0.50, 0.70].into_iter().enumerate().map(|(n, h)| (on(a + bend * [0.0, 0.5, -0.2, 0.3][n], h), r * [1.2, 1.0, 0.7, 0.2][n])).collect();
                tube(&points, 3, paint)
            };
            let shell = lathe(&RINGS, 9, HUSK).and((0..6).fold(Clay::default(), |c, n| c.and(line(n as f32 / 6.0 * TAU + 0.5, 0.035, if n % 2 == 0 { 0.6 } else { -0.6 }, PLUM))));
            let slime = lathe(&[(0.0, 0.47), (0.07, 0.36)], 7, PINK).rough(0.03, 3);
            let cracks = (0..3).fold(Clay::default(), |c, n| {
                let a = [0.0, 1.0, -1.1][n];
                c.and(seam(&[on(a, 0.74), on(a + 0.35, 0.58), on(a - 0.10, 0.44), on(a + 0.25, 0.26)], 0.05))
            });
            vec![shell, slime, cracks]
        }
        Foe::Drummer => {
            let body = lathe(&[(-0.26, 0.30), (0.0, 0.44), (0.22, 0.46), (0.30, 0.42)], 10, WINE)
                .and(open(&[(0.17, 0.485), (0.27, 0.485), (0.31, 0.43)], 10, BLOOD))
                .and(disc(0.312, 0.43, IVORY))
                // A mark in the middle of the skin.
                .and(disc(0.32, 0.20, BLOOD))
                .and(disc(0.328, 0.11, IVORY))
                .and(around(5, PI / 5.0, &block(vec3(0.05, 0.36, 0.03), IVORY).turn(rx(0.25)).at(0.0, 0.0, 0.435)));
            let face = glare(0.16, -0.02, 0.44, 0.085);
            let arm = tube(&[(Vec3::ZERO, 0.075), (vec3(0.16, 0.30, 0.02), 0.06), (vec3(0.02, 0.50, 0.10), 0.055)], 5, WINE).and(ball(vec3(0.15, 0.13, 0.15), 1, IVORY).at(-0.02, 0.54, 0.12));
            vec![body, face, arm.clone(), arm.mirrored(), stub(0.17, BLOOD)]
        }
        Foe::Sweeper => {
            let robe = lathe(&[(-0.78, 0.30), (-0.68, 0.31), (-0.10, 0.15), (0.24, 0.24), (0.34, 0.12)], 7, IVORY)
                .and(open(&[(-0.70, 0.325), (-0.56, 0.29)], 7, BLOOD))
                .and(open(&[(0.12, 0.225), (0.24, 0.25)], 7, WINE));
            // A tall split hood with one upright slit.
            let hood = lathe(&[(0.0, 0.17), (0.18, 0.19), (0.34, 0.14)], 6, WINE)
                .and(needle(vec3(0.07, 0.30, 0.0), vec3(0.09, 0.42, -0.06), 0.11, WINE, IVORY).both())
                .and(block(vec3(0.07, 0.26, 0.09), HOT).turn(rx(-0.25)).at(0.0, 0.18, 0.205));
            // The blade lies along +z.
            let blade = tube(&[(vec3(0.0, 0.0, -0.40), 0.035), (vec3(0.0, 0.0, 0.40), 0.035)], 5, WINE)
                .and(ball(Vec3::splat(0.085), 0, BLOOD).at(0.0, 0.0, 0.38))
                .and(cleaver());
            vec![robe, hood, blade, link(WINE, WINE)]
        }
        Foe::Nest => {
            let inside = open(&[(0.92, 0.50), (0.55, 0.40), (0.42, 0.34)], 9, INK).and(disc(0.43, 0.36, HOT));
            let wall = open(&[(0.0, 0.72), (0.30, 0.86), (0.66, 0.74), (0.92, 0.50)], 9, rgb(0x8a5a34)).rough(0.04, 7);
            let ribs = (0..7).fold(Clay::default(), |c, n| {
                let a = n as f32 / 7.0 * TAU + 0.45;
                let long = [1.0, 0.8, 1.12][n % 3];
                let rib = tube(&[(vec3(0.0, 0.10, 0.88), 0.09), (vec3(0.0, 0.62 * long, 0.98), 0.075), (vec3(0.0, 1.25 * long, 0.66), 0.012)], 5, BONE);
                c.and(rib.turn(ry(a)))
            });
            vec![wall.and(straw(24, 0.10, 0.92, |k| 0.90 - 0.36 * k * k)).and(ribs), inside, ball(vec3(0.24, 0.22, 0.22), 1, WINE).and(glare(0.11, 0.05, 0.20, 0.08))]
        }
        _ => boss_parts(kind),
    }
}

// ---- bosses ----

const STONE: Paint = rgb(0x8c8496);
const MOSS: Paint = rgb(0x6aa84e);
const BARK: Paint = rgb(0x6a3a44);
const GOLD: Paint = rgb(0xe8b04a);
/// Light that comes out where a boss is broken.
const INSIDE: Paint = glow(0xffa040, 1.5);

/// A glowing crack along points.
fn seam(points: &[Vec3], r: f32) -> Clay {
    let last = points.len() - 1;
    let points: Vec<_> = points.iter().enumerate().map(|(n, p)| (*p, if n == 0 || n == last { r * 0.2 } else { r })).collect();
    tube(&points, 4, HOT)
}

/// Paints the triangles that `which` picks by their middle.
fn dyed(mut clay: Clay, paint: Paint, which: impl Fn(Vec3) -> bool) -> Clay {
    for t in clay.corners.chunks_mut(3) {
        if which((t[0].at + t[1].at + t[2].at) / 3.0) {
            t.iter_mut().for_each(|c| c.paint = paint);
        }
    }
    clay
}

/// The surface of the Titan's heart in a direction: wide shoulders, a blunt point below.
fn heart_skin(d: Vec3) -> Vec3 {
    let low = (-d.y).max(0.0);
    let lobe = 0.24 * d.x.abs() * d.y.max(0.0);
    vec3(d.x * (1.72 - 0.75 * low), d.y * 1.72 + lobe, d.z * (1.55 - 0.55 * low)) + vec3(0.28 * low * low, 0.0, 0.0)
}

fn boss_parts(kind: Foe) -> Vec<Clay> {
    match kind {
        Foe::Hermit => {
            let body = ball(vec3(0.95, 0.48, 0.78), 1, RUST)
                .top(rgb(0xc8465a), 0.8)
                .at(0.0, 0.0, 0.42)
                .and(ball(vec3(0.62, 0.26, 0.40), 1, BONE).at(0.0, -0.16, 0.86))
                .and(around(5, 0.0, &needle(vec3(0.0, 0.28, 0.36), vec3(0.0, 0.10, 0.10), 0.09, BONE, BONE)).at(0.0, 0.0, 0.62))
                .and((-2..=2).fold(Clay::default(), |c, n| {
                    let x = n as f32;
                    c.and(needle(vec3(x * 0.13, -0.16, 1.18), vec3(x * 0.04, -0.22, 0.16), 0.06, BONE, HOT))
                }));
            let dome = lathe(&[(-0.10, 1.10), (0.35, 1.18), (0.90, 1.00), (1.35, 0.62), (1.62, 0.20), (1.66, 0.0)], 11, INSIDE).rough(0.05, 3);
            let dome = dyed(dome, rgb(0x5a2a34), |m| (m.x * 31.0 + m.y * 17.0 + m.z * 23.0).sin() > -0.45);
            // Plates of the Titan's shell. Two groups break off.
            let mut plates = [Clay::default(), Clay::default(), Clay::default()];
            let mut k = 0;
            for (count, h, r, tilt, wide) in [(9, 0.30, 1.22, 1.42, 0.47), (7, 0.92, 1.05, 0.86, 0.50), (4, 1.42, 0.58, 0.42, 0.46), (1, 1.66, 0.0, 0.0, 0.40)] {
                for n in 0..count {
                    let a = (n as f32 + 0.5 * (count % 2) as f32) / count as f32 * TAU;
                    let stone = shade(STONE, [1.0, 0.86, 1.12][k % 3]);
                    let plate = lathe(&[(-0.06, wide * 0.9), (0.04, wide), (0.15, wide * 0.80), (0.22, wide * 0.35)], 6, stone).rough(0.03, k as u32 + 1);
                    let place = bone(vec3(a.sin() * r, h, a.cos() * r), ry(a) * rx(tilt));
                    let mut placed = Clay::default();
                    placed.add(&plate, place);
                    let group = [0, 2, 0, 1, 0, 2, 1][k % 7];
                    plates[group].add(&placed.top(shade(MOSS, [1.0, 0.85][k % 2]), 0.62), Affine3A::IDENTITY);
                    k += 1;
                }
            }
            let [mut stay, first, second] = plates;
            // What grew on it.
            for (x, y, z, r, c) in [(-0.55, 1.62, 0.10, 0.30, 0x6fbf5a), (-0.30, 1.86, -0.18, 0.24, 0x8fd06a), (0.62, 1.40, -0.40, 0.22, 0x5aa850)] {
                stay = stay.and(ball(vec3(r, r * 0.8, r), 1, rgb(c)).rough(0.03, 2).at(x, y, z));
            }
            for (x, z, h) in [(0.30, 0.35, 0.34), (0.48, 0.18, 0.24)] {
                stay = stay
                    .and(lathe(&[(0.0, 0.05), (h, 0.04)], 5, BONE).at(x, 1.62, z))
                    .and(lathe(&[(0.0, 0.17), (0.06, 0.15), (0.14, 0.0)], 7, glow(0x7fe8c8, 1.0)).at(x, 1.60 + h, z));
            }
            let palm = ball(vec3(0.36, 0.26, 0.44), 1, RUST)
                .top(rgb(0xc8465a), 0.7)
                .and(tube(&[(vec3(0.16, -0.05, 0.25), 0.21), (vec3(0.30, -0.05, 0.62), 0.15), (vec3(0.12, -0.02, 0.98), 0.03)], 6, RUST))
                .and((0..3).fold(Clay::default(), |c, n| c.and(needle(vec3(0.16, 0.0, 0.52 + 0.14 * n as f32), vec3(-0.14, 0.0, 0.02), 0.055, BONE, BONE))));
            let finger = tube(&[(Vec3::ZERO, 0.17), (vec3(-0.20, 0.02, 0.34), 0.13), (vec3(-0.02, 0.0, 0.72), 0.02)], 6, rgb(0xc8465a));
            let limb = lathe(&[(-0.05, 0.75), (0.2, 1.0), (0.8, 0.9), (1.05, 0.65)], 6, BROWN);
            let shin = leg(1.0, 0.42, 0.62, 0.15, RUST);
            let eye = tube(&[(Vec3::ZERO, 0.07), (vec3(0.04, 0.36, 0.06), 0.05)], 5, RUST)
                .and(ball(Vec3::splat(0.17), 1, INK).at(0.05, 0.48, 0.08))
                .and(ball(vec3(0.12, 0.12, 0.08), 0, HOT).at(0.05, 0.54, 0.18));
            vec![body, dome, stay, first, second, palm, finger, limb, shin, eye]
        }
        Foe::RootMother => {
            let trunk = lathe(&[(0.0, 1.05), (0.20, 0.82), (0.70, 0.56), (1.25, 0.50), (1.75, 0.64), (2.05, 0.52), (2.20, 0.20)], 9, BARK)
                .rough(0.05, 5)
                .and(around(7, 0.2, &needle(vec3(0.0, 0.30, 0.72), vec3(0.0, 1.0, -0.12), 0.20, shade(BARK, 1.35), BARK)));
            let mask = ball(vec3(0.46, 0.56, 0.17), 1, BONE)
                .and(needle(vec3(0.20, 0.36, 0.0), vec3(0.26, 0.55, 0.0), 0.13, BONE, RUST).both())
                .and(needle(vec3(0.0, 0.42, 0.02), vec3(0.0, 0.50, 0.05), 0.13, BONE, RUST))
                .and(glare(0.18, 0.06, 0.13, 0.125))
                .and(ball(vec3(0.13, 0.05, 0.05), 0, HOT).at(0.0, -0.28, 0.13))
                .and(seam(&[vec3(0.05, 0.40, 0.15), vec3(-0.02, 0.24, 0.18), vec3(0.04, 0.10, 0.19)], 0.02));
            let cracks = (0..5).fold(Clay::default(), |c, n| {
                let a = (n as f32 - 2.0) * 0.62;
                let on = |h: f32, r: f32, b: f32| vec3((a + b).sin() * r, h, (a + b).cos() * r);
                c.and(seam(&[on(0.30, 0.84, 0.0), on(0.62, 0.64, 0.14), on(0.92, 0.58, -0.04), on(1.18, 0.54, 0.10)], 0.06))
            });
            let core = ball(vec3(0.34, 0.46, 0.20), 1, INSIDE)
                .and((0..7).fold(Clay::default(), |c, n| {
                    let a = n as f32 / 7.0 * TAU;
                    let d = vec3(a.sin(), a.cos() * 1.2, 0.0);
                    c.and(needle(d * 0.32, d * 0.24 + Vec3::Z * 0.30, 0.15, BARK, shade(BARK, 1.4)))
                }))
                .at(0.0, 0.72, 0.56);
            let root = tube(
                &[
                    (vec3(0.0, 0.42, 0.40), 0.25),
                    (vec3(0.0, 0.62, 0.92), 0.21),
                    (vec3(0.05, 0.24, 1.38), 0.17),
                    (vec3(-0.08, 0.10, 1.75), 0.12),
                    (vec3(0.10, 0.34, 2.10), 0.02),
                ],
                6,
                BARK,
            )
            .top(shade(BARK, 1.35), 0.55);
            let mut branch = tube(&[(Vec3::ZERO, 0.15), (vec3(0.0, 0.42, 0.34), 0.11), (vec3(0.06, 0.62, 0.80), 0.04)], 5, BARK);
            for (x, y, z, r, c) in [(0.05, 0.70, 0.82, 0.32, 0xd03a56), (-0.20, 0.62, 0.50, 0.25, 0xe85a6a), (0.24, 0.52, 0.56, 0.24, 0xb02a4c)] {
                branch = branch.and(ball(vec3(r, r * 0.72, r), 1, rgb(c)).rough(0.04, 3).at(x, y, z));
            }
            let arm = tube(&[(Vec3::ZERO, 0.19), (vec3(0.42, 0.06, 0.10), 0.16), (vec3(0.78, -0.18, 0.42), 0.13), (vec3(0.86, -0.12, 0.78), 0.10)], 6, BARK)
                .and((-1..=1).fold(Clay::default(), |c, n| {
                    let k = n as f32;
                    c.and(needle(vec3(0.86 + 0.07 * k, -0.12, 0.76), vec3(0.18 * k - 0.05, -0.10, 0.44), 0.075, BARK, BONE))
                }));
            vec![trunk, mask, cracks, core, root, branch, arm.clone(), arm.mirrored()]
        }
        Foe::Choir => {
            // One lung that breathes for all three.
            let lung = striped(
                &[(0.0, 1.18), (0.14, 1.30), (0.30, 1.08), (0.44, 1.18), (0.58, 0.88), (0.70, 0.92), (0.86, 0.01)],
                12,
                [TEAL, CORAL],
            )
            .and(around(12, 0.13, &lathe(&[(0.0, 0.07), (0.20, 0.0)], 4, HOT).turn(rx(1.2)).at(0.0, 0.30, 1.04)));
            let singer = lathe(&[(0.0, 0.40), (0.55, 0.34), (0.98, 0.27), (1.14, 0.18)], 8, DEEP)
                .and(lathe(&[(0.86, 0.36), (1.00, 0.35), (1.10, 0.24)], 8, CORAL))
                .and(ball(vec3(0.36, 0.42, 0.34), 1, TEAL).at(0.0, 1.38, -0.04))
                .and(needle(vec3(0.0, 1.68, -0.12), vec3(0.0, 0.34, -0.26), 0.18, TEAL, CORAL));
            let face = ball(vec3(0.27, 0.34, 0.14), 1, BONE).and(glare(0.115, 0.10, 0.09, 0.068)).and(ball(vec3(0.125, 0.155, 0.05), 1, INK).at(0.0, -0.13, 0.11));
            let mouth = ball(vec3(0.085, 0.11, 0.05), 0, HOT);
            let pipes = (-3..=3).fold(Clay::default(), |c, n| {
                let k = n as f32;
                let long = 0.62 - 0.07 * k.abs();
                c.and(lathe(&[(0.24, 0.045), (long, 0.06), (long + 0.03, 0.035)], 5, GOLD).turn(rz(-0.36 * k)))
            });
            let cloth = sheet(
                &[Vec3::ZERO, vec3(0.30, 0.22, 0.10), vec3(0.85, 0.10, 0.24), vec3(1.00, -0.42, 0.34), vec3(0.72, -0.34, 0.26), vec3(0.58, -0.72, 0.24), vec3(0.34, -0.50, 0.14), vec3(0.16, -0.80, 0.08)],
                MIST,
            );
            let cracks = (0..4).fold(Clay::default(), |c, n| {
                let a = n as f32 * 1.4 - 0.6;
                let on = |h: f32, r: f32, b: f32| vec3((a + b).sin() * r, h, (a + b).cos() * r);
                c.and(seam(&[on(0.18, 1.29, 0.0), on(0.44, 1.21, 0.16), on(0.70, 0.95, 0.02)], 0.06))
            });
            vec![lung, singer, face, mouth, pipes, cloth.clone(), cloth.mirrored(), hoop(1.0, 0.05, 0.05, 18, glow(0xe8d8ff, 1.2)), cracks]
        }
        Foe::Eel => {
            let head = ball(vec3(0.46, 0.30, 0.74), 1, TEAL)
                .top(rgb(0x2a8a94), 0.8)
                .and(glare(0.27, 0.16, 0.36, 0.125))
                .and((0..4).fold(Clay::default(), |c, n| {
                    let k = n as f32;
                    c.and(needle(vec3(0.33 - 0.07 * k, -0.08, 0.28 + 0.13 * k), vec3(0.02, -0.24, 0.05), 0.055, BONE, BONE).both())
                }))
                .and((-1..=1).fold(Clay::default(), |c, n| {
                    c.and(leaf(0.95, 0.34, -0.12, CORAL).turn(rx(-0.45)).turn(ry(PI + 0.55 * n as f32)).at(0.0, 0.20, -0.10))
                }))
                .and(tube(&[(vec3(0.26, -0.02, 0.56), 0.035), (vec3(0.60, 0.10, 0.50), 0.03), (vec3(0.86, -0.06, 0.06), 0.008)], 4, CORAL).both());
            let jaw = ball(vec3(0.38, 0.13, 0.62), 1, CORAL)
                .at(0.0, 0.0, 0.36)
                .and((0..4).fold(Clay::default(), |c, n| {
                    let k = n as f32;
                    c.and(needle(vec3(0.29 - 0.05 * k, 0.06, 0.34 + 0.15 * k), vec3(0.0, 0.22, 0.04), 0.05, BONE, BONE).both())
                }));
            let throat = ball(vec3(0.27, 0.16, 0.34), 1, HOT);
            let fin = leaf(0.50, 0.32, -0.08, CORAL);
            let tail = leaf(0.95, 0.60, 0.0, CORAL).turn(rz(PI / 2.0)).and(leaf(0.75, 0.42, 0.0, MIST));
            let open = dyed(link(DEEP, CORAL), INSIDE, |m| (0.2..0.85).contains(&m.y) && m.z > 0.1);
            vec![head, jaw, throat, link(TEAL, CORAL), link(DEEP, CORAL), open, fin.turn(rx(-0.7)), tail]
        }
        Foe::Gullet => {
            let lips = open(&[(0.0, 1.46), (0.28, 1.54), (0.60, 1.36), (0.74, 1.10)], 13, PLUM)
                .rough(0.04, 6)
                .top(rgb(0x8c50cc), 0.72)
                .and(open(&[(0.735, 1.105), (0.62, 0.92), (0.34, 0.80)], 13, rgb(0xc04a90)))
                .and(open(&[(0.34, 0.80), (0.08, 0.70)], 13, WINE))
                .and(glare(0.36, 0.54, 1.40, 0.17))
                .and((0..9).fold(Clay::default(), |c, n| {
                    let a = 0.75 + n as f32 * 0.6;
                    c.and(ball(Vec3::splat([0.16, 0.10, 0.13][n % 3]), 0, ACID).at(a.sin() * 1.48, [0.36, 0.20, 0.50][n % 3], a.cos() * 1.48))
                }));
            // The floor breaks where it comes up.
            let mut slabs = Clay::default();
            for n in 0..11 {
                let a = n as f32 / 11.0 * TAU + 0.2;
                let slab = block(vec3(0.62, 0.14, 0.48), shade(rgb(0xb09a58), [1.0, 0.82, 1.12][n % 3])).rough(0.05, n as u32 + 1);
                slabs.add(&slab, bone(vec3(a.sin() * 1.68, 0.10, a.cos() * 1.68), ry(a) * rx(-0.55) * rz(0.15)));
            }
            let tooth = tube(&[(vec3(0.0, -0.10, 0.0), 0.17), (vec3(0.0, 0.30, 0.03), 0.13), (vec3(0.0, 0.62, -0.10), 0.01)], 5, BONE);
            let tip = ball(vec3(0.24, 0.12, 0.26), 1, PINK).and(ball(Vec3::splat(0.12), 0, ACID).at(0.0, 0.08, 0.04));
            let cracks = (0..7).fold(Clay::default(), |c, n| {
                let a = n as f32 * 0.9 + 0.45;
                let on = |h: f32, r: f32, b: f32| vec3((a + b).sin() * r, h, (a + b).cos() * r);
                c.and(seam(&[on(0.05, 1.50, 0.0), on(0.30, 1.56, 0.10), on(0.56, 1.42, -0.04), on(0.74, 1.14, 0.05)], 0.06))
            });
            vec![lips, slabs, tooth, disc(0.0, 0.76, HOT), link(PINK, PINK), tip, cracks]
        }
        Foe::Glutton => {
            let skin = ball(vec3(1.62, 1.14, 1.50), 2, PLUM).rough(0.03, 4).top(rgb(0x8c50cc), 0.86);
            let mut body = dyed(skin, PINK, |m| m.z > 0.75 && m.y < -0.05)
                .and(ball(vec3(0.42, 0.36, 0.38), 1, PLUM).at(0.62, 0.92, 0.78).both())
                .and(glare(0.62, 0.98, 1.03, 0.20))
                .and(ball(vec3(1.02, 0.38, 0.30), 1, INK).at(0.0, 0.20, 1.22));
            for n in 0..6 {
                let x = n as f32 * 0.32 - 0.80;
                body = body.and(needle(vec3(x, 0.52, 1.50 - 0.22 * x * x), vec3(0.0, -0.26, 0.05), 0.11, BONE, BONE));
            }
            let jaw = ball(vec3(1.12, 0.25, 0.46), 1, PLUM).and((0..5).fold(Clay::default(), |c, n| {
                let x = n as f32 * 0.38 - 0.76;
                c.and(needle(vec3(x, 0.12, 0.30 - 0.16 * x * x), vec3(0.0, 0.36, 0.02), 0.13, BONE, BONE))
            }));
            let throat = ball(vec3(0.72, 0.26, 0.12), 1, HOT);
            let arm = tube(&[(Vec3::ZERO, 0.30), (vec3(0.40, -0.40, 0.25), 0.24), (vec3(0.42, -0.86, 0.55), 0.20)], 6, PLUM)
                .and(around(3, -0.7, &needle(vec3(0.0, 0.0, 0.12), vec3(0.0, -0.10, 0.26), 0.09, BONE, BONE)).at(0.42, -0.94, 0.58));
            // What it ate last: a house, a ship and a cart.
            let wall = rgb(0xf0dcb4);
            let roof = rgb(0xb8503a);
            let gable = |z: f32| [vec3(-0.44, 0.62, z), vec3(0.44, 0.62, z), vec3(0.0, 1.06, z)];
            let mut house = block(vec3(0.80, 0.90, 0.72), wall).at(0.0, 0.18, 0.0);
            let ([a, b, c], [d, e, f]) = (gable(0.36), gable(-0.36));
            house.tri(a, b, c, wall);
            house.tri(e, d, f, wall);
            let (far, near) = (0.46, -0.46);
            let slope = |x: f32| [vec3(x, 0.54, far), vec3(x, 0.54, near), vec3(0.0, 1.12, near), vec3(0.0, 1.12, far)];
            for x in [0.54, -0.54] {
                let [a, b, c, d] = slope(x);
                house.quad(a, b, c, d, roof);
                house.quad(d, c, b, a, roof);
            }
            let house = house
                .and(block(vec3(0.24, 0.28, 0.04), glow(0xffd88a, 1.6)).at(0.16, 0.36, 0.37))
                .and(block(vec3(0.24, 0.50, 0.04), rgb(0x5a3a34)).at(-0.18, 0.18, 0.37))
                .and(block(vec3(0.17, 0.42, 0.17), STONE).at(0.24, 1.02, -0.16));
            let wood = rgb(0x8a5c40);
            let sail = [vec3(0.06, 1.62, 0.02), vec3(0.62, 1.50, 0.16), vec3(0.74, 1.05, 0.26), vec3(0.48, 0.98, 0.20), vec3(0.60, 0.62, 0.24), vec3(0.06, 0.66, 0.02)];
            let mast = lathe(&[(-0.4, 0.10), (1.85, 0.05)], 6, wood)
                .and(tube(&[(vec3(-0.50, 1.55, -0.05), 0.045), (vec3(0.72, 1.60, 0.12), 0.045)], 4, wood))
                .and(sheet(&sail, rgb(0xf4ead0)))
                .and(sheet(&[vec3(-0.05, 1.54, 0.0), vec3(-0.46, 1.50, 0.02), vec3(-0.40, 1.10, 0.06), vec3(-0.24, 1.18, 0.05), vec3(-0.05, 0.90, 0.0)], rgb(0xe4d4b0)))
                .and(sheet(&[vec3(0.0, 1.88, 0.0), vec3(0.0, 1.66, 0.0), vec3(-0.40, 1.74, 0.06)], RUST));
            let wheel = hoop(0.36, 0.06, 0.06, 10, wood)
                .and((0..3).fold(Clay::default(), |c, n| {
                    let d = vec3((n as f32 * PI / 3.0).sin(), 0.0, (n as f32 * PI / 3.0).cos()) * 0.34;
                    c.and(tube(&[(-d, 0.035), (d, 0.035)], 4, wood))
                }))
                .and(lathe(&[(-0.10, 0.09), (0.10, 0.09)], 6, rgb(0x4a3a44)));
            let cart = block(vec3(0.70, 0.36, 1.0), rgb(0xa8744c))
                .and(block(vec3(0.56, 0.05, 0.86), rgb(0x4a2c30)).at(0.0, 0.17, 0.0))
                .and(wheel.turn(rz(PI / 2.0)).at(0.44, -0.10, 0.10).both());
            let on = |d: Vec3| d.normalize() * vec3(1.64, 1.16, 1.52);
            let mut cracks = Clay::default();
            for n in 0..6 {
                let a = n as f32 * 0.80 + 0.95;
                cracks = cracks.and(seam(&[on(vec3(a.sin(), -0.25, a.cos())), on(vec3((a + 0.16).sin(), 0.15, (a + 0.16).cos())), on(vec3(a.sin(), 0.60, a.cos()))], 0.07));
                cracks = cracks.and(ball(Vec3::splat(0.20), 0, ACID).put(Affine3A::from_translation(on(vec3((a + 0.4).sin(), 0.35, (a + 0.4).cos())))));
            }
            let foot = ball(vec3(0.42, 0.22, 0.55), 1, WINE).at(0.0, 0.18, 0.15);
            vec![body, jaw, throat, arm.clone(), arm.mirrored(), house, mast, cart, cracks, foot]
        }
        Foe::Warden => {
            let torso = lathe(&[(-0.55, 0.40), (-0.25, 0.46), (0.25, 0.70), (0.52, 0.62), (0.66, 0.28)], 8, IVORY)
                .and(lathe(&[(-0.30, 0.475), (-0.18, 0.50)], 8, GOLD))
                .and(lathe(&[(0.44, 0.66), (0.54, 0.64)], 8, GOLD))
                .and(around(7, 0.0, &leaf(0.80, 0.52, 0.0, WINE).turn(rx(1.30)).at(0.0, -0.32, 0.34)))
                // A keyhole on the chest.
                .and(ahead(disc(0.0, 0.15, HOT)).at(0.0, 0.12, 0.03).and(block(vec3(0.12, 0.30, 0.05), HOT).at(0.0, -0.06, 0.0)).turn(rx(-0.62)).at(0.0, 0.40, 0.67));
            let helm = lathe(&[(-0.26, 0.24), (0.0, 0.34), (0.26, 0.30), (0.36, 0.16)], 8, IVORY)
                .and(glare(0.13, 0.04, 0.27, 0.095))
                .and(needle(vec3(0.0, -0.20, 0.27), vec3(0.0, 0.26, 0.08), 0.06, GOLD, GOLD))
                .and(lathe(&[(0.20, 0.335), (0.30, 0.31)], 8, GOLD))
                .and(around(5, PI / 5.0, &needle(vec3(0.0, 0.26, 0.26), vec3(0.0, 0.46, 0.10), 0.10, GOLD, GOLD)));
            let shoulder = ball(vec3(0.36, 0.30, 0.38), 1, IVORY).and(lathe(&[(-0.10, 0.375), (0.0, 0.38)], 8, GOLD)).and(needle(vec3(0.14, 0.22, 0.0), vec3(0.22, 0.36, 0.0), 0.12, GOLD, GOLD));
            let boot = tube(&[(vec3(0.0, 0.95, 0.0), 0.17), (vec3(0.0, 0.30, 0.03), 0.16)], 6, WINE)
                .and(lathe(&[(0.0, 0.26), (0.34, 0.19), (0.44, 0.22)], 7, IVORY))
                .and(ball(vec3(0.20, 0.15, 0.34), 1, IVORY).at(0.0, 0.12, 0.16));
            // The shield is a door. One half breaks away.
            let plank = |x: f32, top: f32, c: f32| block(vec3(0.27, top + 0.80, 0.12), shade(rgb(0x8a5060), c)).at(x, (top - 0.80) / 2.0, 0.0);
            let left = plank(-0.42, 0.62, 0.9)
                .and(plank(-0.14, 0.88, 1.1))
                .and(block(vec3(0.62, 0.12, 0.17), GOLD).at(-0.28, 0.40, 0.0))
                .and(block(vec3(0.62, 0.12, 0.17), GOLD).at(-0.28, -0.45, 0.0))
                .and(block(vec3(0.10, 1.40, 0.18), IVORY).at(-0.58, -0.10, 0.0))
                .and(ahead(hoop(0.13, 0.03, 0.03, 8, GOLD)).at(-0.10, -0.02, 0.12));
            let right = left.mirrored();
            let mut key = lathe(&[(-1.15, 0.06), (1.75, 0.06)], 6, GOLD)
                .and(ahead(hoop(0.26, 0.06, 0.06, 10, GOLD)).at(0.0, -1.40, 0.0))
                .and(lathe(&[(1.00, 0.10), (1.08, 0.10)], 6, IVORY))
                .and(lathe(&[(1.72, 0.11), (1.80, 0.13), (2.20, 0.0)], 5, HOT));
            for (y, long) in [(1.62, 0.50), (1.42, 0.34), (1.22, 0.50)] {
                key = key.and(block(vec3(long, 0.13, 0.10), GOLD).at(long / 2.0, y, 0.0)).and(block(vec3(0.05, 0.15, 0.12), HOT).at(long, y, 0.0));
            }
            let cape = sheet(
                &[vec3(0.0, 0.0, 0.0), vec3(0.50, 0.0, 0.02), vec3(0.72, -0.95, -0.34), vec3(0.52, -1.50, -0.52), vec3(0.24, -1.34, -0.50), vec3(0.0, -1.62, -0.56), vec3(-0.24, -1.34, -0.50), vec3(-0.52, -1.50, -0.52), vec3(-0.72, -0.95, -0.34), vec3(-0.50, 0.0, 0.02)],
                rgb(0x8a2060),
            );
            let cracks = seam(&[vec3(0.34, 0.50, 0.54), vec3(0.22, 0.24, 0.66), vec3(0.38, 0.02, 0.50), vec3(0.24, -0.22, 0.46)], 0.05)
                .and(seam(&[vec3(-0.44, 0.44, 0.48), vec3(-0.30, 0.20, 0.62), vec3(-0.42, -0.10, 0.40)], 0.05))
                .and(seam(&[vec3(-0.20, 0.45, -0.60), vec3(0.05, 0.22, -0.72), vec3(-0.10, -0.10, -0.56)], 0.05));
            let limb = lathe(&[(-0.05, 0.75), (0.2, 1.0), (0.8, 0.85), (1.0, 1.0), (1.12, 0.7)], 6, WINE);
            vec![torso, helm, shoulder, boot, left, right, key, cape, cracks, limb]
        }
        _ => {
            // Cut from one ball: the front opens in two halves.
            let red = rgb(0xf2485e);
            let mut pieces = [Clay::default(), Clay::default(), Clay::default()];
            for t in ball(Vec3::ONE, 3, red).corners.chunks(3) {
                let middle = ((t[0].at + t[1].at + t[2].at) / 3.0).normalize();
                let front = middle.z > 0.2 && vec2(middle.x / 0.46, (middle.y - 0.28) / 0.62).length() < 1.0;
                let [a, b, c] = [0, 1, 2].map(|i| heart_skin(t[i].at));
                let paint = shade(red, 0.80 + 0.28 * (middle.y * 0.5 + 0.5) + 0.10 * (middle * 5.0).element_sum().sin());
                let piece = &mut pieces[if !front { 0 } else if middle.x > 0.0 { 1 } else { 2 }];
                piece.tri(a, b, c, if front { shade(paint, 1.18) } else { paint });
                if front {
                    // Halves have a thickness.
                    let [a, b, c] = [a, b, c].map(|v| v * 0.93);
                    piece.tri(c, b, a, WINE);
                }
            }
            let [body, right, left] = pieces.map(|c| c.rough(0.035, 5));
            let vein = |a: f32, from: f32, to: f32, bend: f32| {
                let points: Vec<_> = (0..=5)
                    .map(|n| {
                        let k = n as f32 / 5.0;
                        let (h, b) = (from + (to - from) * k, a + bend * (k * 3.0).sin());
                        let r = (1.0 - h * h).max(0.0).sqrt();
                        (heart_skin(vec3(b.sin() * r, h, b.cos() * r)) * 1.015, 0.075 * (1.0 - 0.75 * k))
                    })
                    .collect();
                tube(&points, 4, glow(0xffb060, 1.1))
            };
            let veins = [(0.95, 0.85, -0.55, 0.3), (-0.95, 0.85, -0.5, -0.35), (1.9, 0.8, -0.4, 0.3), (-2.0, 0.8, -0.6, 0.3), (3.0, 0.85, -0.5, 0.4), (1.25, 0.35, -0.75, -0.3), (-1.35, 0.4, -0.8, 0.3)]
                .into_iter()
                .fold(Clay::default(), |c, (a, from, to, bend)| c.and(vein(a, from, to, bend)));
            let pale = rgb(0xffb0a4);
            let pipe = |points: &[(Vec3, f32)], paint: Paint| {
                let (end, r) = points[points.len() - 1];
                let before = points[points.len() - 2].0;
                let way = (end - before).normalize();
                tube(points, 9, paint).and(tube(&[(end - way * 0.10, r * 1.16), (end + way * 0.04, r * 1.16)], 9, shade(pale, 1.1)))
            };
            // The great vessels on top; two lead back into the Titan.
            let vessels = pipe(&[(vec3(0.15, 1.2, -0.1), 0.52), (vec3(0.18, 2.05, -0.15), 0.46), (vec3(0.02, 2.55, -0.62), 0.42), (vec3(-0.35, 2.35, -1.30), 0.38)], pale)
                .and(pipe(&[(vec3(-0.75, 1.0, 0.1), 0.36), (vec3(-0.92, 1.9, 0.05), 0.32), (vec3(-1.25, 2.35, -0.05), 0.30)], rgb(0x9a5ac0)))
                .and(pipe(&[(vec3(0.85, 1.2, -0.2), 0.32), (vec3(1.05, 1.95, -0.25), 0.28), (vec3(1.45, 2.25, -0.40), 0.26)], rgb(0x9a5ac0)))
                .and(pipe(&[(vec3(0.32, 1.9, 0.0), 0.20), (vec3(0.46, 2.65, 0.10), 0.18)], pale));
            // An artery runs down to the ground.
            let artery = tube(&ARTERY, 7, rgb(0x9a3a8a)).and(lathe(&[(0.0, 0.62), (0.10, 0.50), (0.34, 0.30)], 8, rgb(0x642660)).at(0.0, 0.0, ARTERY[4].0.z)).and((-1..=1).fold(
                Clay::default(),
                |c, n| {
                    let d = ry(n as f32 * 0.8) * vec3(0.0, 0.0, 0.62);
                    c.and(needle(vec3(0.0, 0.08, ARTERY[4].0.z), d, 0.16, rgb(0x642660), rgb(0x642660)))
                },
            ));
            let rib = tube(
                &[(vec3(1.35, 0.0, 0.0), 0.20), (vec3(2.10, 0.75, 0.0), 0.22), (vec3(2.28, 1.80, 0.0), 0.19), (vec3(1.85, 2.85, 0.0), 0.14), (vec3(1.20, 3.35, 0.05), 0.03)],
                6,
                IVORY,
            );
            let core = ball(vec3(1.0, 1.15, 0.80), 1, WINE)
                .and(ball(vec3(0.42, 0.62, 0.42), 1, glow(0xffd890, 2.2)).at(0.0, 0.36, 0.72))
                .and(spread(26).filter(|d| d.z > 0.35).fold(Clay::default(), |c, d| {
                    c.and(needle(d * vec3(0.32, 0.48, 0.30) + vec3(0.0, 0.36, 0.72), d * 0.42, 0.10, HOT, glow(0xffe8b0, 2.4)))
                }));
            vec![body, right, left, veins, vessels, artery, rib, core, ball(Vec3::splat(0.38), 1, INSIDE)]
        }
    }
}

/// The way of an artery from the heart to the ground, in the plane that it is turned in.
const ARTERY: [(Vec3, f32); 5] = [
    (vec3(0.0, 2.55, 0.95), 0.26),
    (vec3(0.0, 2.95, 1.75), 0.27),
    (vec3(0.0, 2.10, 2.42), 0.25),
    (vec3(0.0, 0.95, 2.58), 0.25),
    (vec3(0.0, 0.0, 2.75), 0.30),
];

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
    pub fn all(&self) -> impl Iterator<Item = &Clay> {
        self.parts.iter().flatten()
    }

    pub fn draw(&self, s: &mut Stage, kind: Foe, root: Affine3A, p: BeastPose, flash: Paint) {
        let r = &mut Rig { s, parts: &self.parts[kind as usize], tint: heat(flash, p.warn * if kind.boss() { 0.45 } else { 1.0 }) };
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
            Foe::Webber => {
                let body = root * bone(vec3(shake, 0.52 + hop(8.0, 0.04) - 0.08 * w + 0.03 * breath, 0.0), rx(0.30 * w - 0.30 * hit));
                r.put(0, body * at(0.0, 0.0, 0.10));
                // It throws over its head.
                let sac = body * bone(vec3(0.0, 0.16, -0.26), rx(0.25 + 1.1 * w));
                r.put(1, sac * even(0.95 + 0.30 * w - 0.35 * hit + 0.03 * breath));
                r.legs(2, root * at(0.0, 0.50, 0.04), &p, &[0.50, 1.20, 1.90, 2.60], 0.10, 8.0);
            }
            Foe::Clam => {
                let wide = ease(p.open.max(p.warn));
                let hinge = root * bone(vec3(0.0, 0.24, -0.56), rx(-0.06));
                r.put(1, hinge);
                r.put(2, hinge * at(0.0, 0.0, 0.52) * size(vec3(1.0, 0.45 + 0.55 * wide + 0.3 * hit, 1.0)));
                r.put(0, hinge * bone(vec3(shake, 0.03, 0.0), rx(-0.05 - 0.98 * wide + 0.015 * breath)));
                if wide > 0.1 {
                    r.put(3, hinge * at(0.0, 0.08 * wide, 0.56));
                }
            }
            Foe::Angler => {
                let sway = (t * 2.3 + p.steps * 2.0).sin();
                let body = root * bone(vec3(shake, 0.82 + 0.05 * (t * 1.7).sin(), -0.10 * w), rx(0.20 + 0.15 * p.speed + 0.25 * hit) * ry(sway * 0.14) * rz(sway * 0.05));
                r.put(0, body * even(1.25));
                // The rod goes back and whips forward.
                let place = bone(vec3(0.0, 0.58, 0.10), rx(0.05 * breath - 0.85 * w + 0.65 * hit));
                r.put(1, body * place);
                let tip = (body * place).transform_point3(vec3(0.0, 0.80, 0.86));
                let back = root.inverse().transform_point3(tip);
                let hang = back + vec3(0.10 * sway, -0.62 + 0.20 * w, 0.75 * hit - 0.25 * w);
                r.span(2, root, hang, back, 0.014);
                r.put(3, root * bone(hang, ry(t * 1.4)) * even(1.0 + 0.7 * w + 0.3 * hit));
            }
            Foe::Kite => {
                let bank = (t * 1.9).sin();
                let body = root * bone(vec3(0.0, 1.0 + 0.07 * (t * 2.6).sin(), 0.0), rz(0.20 * bank) * rx(0.10 + 0.05 * breath));
                r.put(0, body);
                for (n, (x, z)) in [(0.0, -0.02), (0.30, 0.0), (-0.30, 0.0)].into_iter().enumerate() {
                    // The middle seed falls and grows again.
                    let k = if n == 0 { 1.0 - hit } else { 1.0 };
                    if k > 0.1 {
                        r.put(1, body * bone(vec3(x, 0.0, z), rz(-0.25 * bank) * rx(0.25 + 0.1 * (t * 3.0 + x * 9.0).sin())) * even(k));
                    }
                }
                let tail = |k: f32| vec3((t * 3.4 - k * 1.1).sin() * 0.09 * k, 0.02 - 0.05 * k, -0.18 - 0.23 * k);
                for n in 0..4 {
                    let k = n as f32;
                    r.span(2, body, tail(k), tail(k + 1.0), 0.026);
                    if n % 2 == 1 {
                        r.put(3, body * bone(tail(k + 1.0), ry((t * 3.4 - k).sin() * 0.4)));
                    }
                }
            }
            Foe::Pilferer => {
                let run = p.steps * 9.0;
                let body = root * bone(vec3(shake, 0.21 + hop(9.0, 0.07), 0.18 * hit - 0.10 * w), rx(0.16 * run.sin() * p.speed - 0.25 * w + 0.15 * hit) * ry((run * 0.5).sin() * 0.10 * p.speed));
                r.put(0, body);
                let swell = 0.55 + 0.75 * p.full;
                let pouch = body * bone(vec3(0.0, 0.10, -0.12), rx(-0.18) * rz((run * 0.5).sin() * 0.14 * p.speed)) * size(vec3(swell, 0.65 + 0.55 * p.full, swell));
                r.put(1, pouch);
                if p.full > 0.3 {
                    r.put(2, pouch);
                }
                for (n, (x, z)) in [(0.14, 0.20), (-0.14, 0.20), (-0.15, -0.20), (0.15, -0.20)].into_iter().enumerate() {
                    let a = run + if n < 2 { 0.0 } else { PI * 0.8 };
                    r.put(3, root * at(x, a.cos().max(0.0) * 0.07 * p.speed, z + a.sin() * 0.12 * p.speed));
                }
                let tail = |k: f32| vec3((t * 4.0 + run * 0.5 - k).sin() * 0.05 * k, 0.02 + 0.03 * k, -0.32 - 0.17 * k);
                for n in 0..3 {
                    let k = n as f32;
                    r.span(4, body, tail(k), tail(k + 1.0), 0.045 - 0.012 * k);
                }
            }
            Foe::Moulter => {
                r.feet(3, root, &p, 0.20, 0.08, 6.0);
                let body = root * bone(vec3(shake, 0.36 + hop(6.0, 0.05), 0.16 * hit - 0.06 * w), rx(lean * 0.8) * rz((p.steps * 3.0).sin() * 0.09 * p.speed));
                r.put(0, body * squash(0.03 * breath - 0.08 * w + 0.10 * hit));
                let apart = 0.10 + 0.03 * breath + 0.38 * w;
                r.put(1, body * bone(vec3(0.02, 0.0, -0.02), rz(-apart)));
                r.put(2, body * bone(vec3(-0.02, 0.0, -0.02), rz(apart)));
            }
            Foe::Egg => {
                // It rocks now and then, and at last all the time.
                let late = p.warn * p.warn;
                let rock = (t * 17.0).sin() * (0.03 * (t * 1.3).sin().max(0.0) + 0.17 * late);
                r.put(1, root * size(vec3(1.0 + 0.03 * breath, 1.0, 1.0 + 0.03 * breath)));
                let egg = root * bone(vec3(0.0, 0.03, 0.0), rz(rock) * rx((t * 13.0).cos() * 0.10 * late)) * size(vec3(1.0 + 0.10 * late, 1.0, 1.0 + 0.10 * late));
                r.put(0, egg);
                if p.warn > 0.35 {
                    r.put(2, egg);
                }
            }
            Foe::Drummer => {
                r.feet(4, root, &p, 0.24, 0.10, 5.0);
                // Tilted, so that the skin shows.
                let body = root * bone(vec3(shake, 0.46 + hop(5.0, 0.05), 0.0), rx(0.28 - 0.18 * w + 0.12 * hit) * rz((p.steps * 2.5).sin() * 0.10 * p.speed));
                r.put(0, body * squash(0.08 * hit - 0.03 * p.beat));
                r.put(1, body);
                for side in [0, 1] {
                    let s = if side == 0 { 1.0 } else { -1.0 };
                    let up = 0.08 * (t * 3.0 + s).sin() + 0.35 * w;
                    r.put(2 + side, body * bone(vec3(s * 0.44, 0.10 + 0.24 * w - 0.10 * hit, 0.0), rz(s * (0.10 - up + 0.55 * hit))));
                }
            }
            Foe::Sweeper => {
                let body = root * bone(vec3(shake, 0.80 + 0.03 * breath, 0.0), rx(0.10 * p.speed) * ry(-0.40 * w + 0.35 * hit) * rz((p.steps * 3.0).sin() * 0.05 * p.speed));
                r.put(0, body);
                r.put(1, body * bone(vec3(0.0, 0.33, 0.02), rx(-0.10)));
                // Across from one side to the other, then back to rest.
                let (rest, back) = (0.75, 2.05);
                let turn = if hit > 0.0 {
                    let k = 1.0 - hit;
                    if k < 0.5 { back - 3.6 * ease(k / 0.5) } else { back - 3.6 + (rest - back + 3.6) * ease((k - 0.5) / 0.5) }
                } else {
                    rest + (back - rest) * w + 0.04 * breath
                };
                let hand = ry(turn) * vec3(0.0, 0.02 + 0.16 * w, 0.40);
                r.span(3, body, vec3(0.20, 0.20, 0.0), hand, 0.055);
                r.span(3, body, vec3(-0.20, 0.20, 0.0), hand * vec3(0.8, 1.0, 0.8), 0.055);
                r.put(2, body * bone(hand - Vec3::Y * 0.02, ry(turn) * rx(0.16 * (1.0 - w) * (1.0 - hit))));
            }
            Foe::Nest => {
                let jolt = (t * 43.0).sin() * 0.07 * hit;
                let body = root * bone(vec3(jolt, 0.0, 0.0), rz(jolt)) * squash(0.012 * breath - 0.10 * hit);
                r.put(0, body);
                r.put(1, body * size(vec3(1.0 + 0.1 * hit, 1.0, 1.0 + 0.1 * hit)));
                // Something looks out.
                let look = (t * 0.7).sin();
                r.put(2, body * bone(vec3(0.06 * look, 0.60 + 0.06 * breath + 0.10 * hit, 0.02), ry(look * 0.4) * rx(-0.3)));
            }
            _ => boss(r, kind, root, &p),
        }
    }
}

fn boss(r: &mut Rig, kind: Foe, root: Affine3A, p: &BeastPose) {
    let t = p.time;
    let breath = (t * 1.6).sin();
    let (w, hit) = (ease(p.warn), p.strike);
    let shake = (t * 41.0).sin() * 0.04 * w;
    let rush = if p.rush { 1.0 } else { 0.0 };
    match kind {
        Foe::Hermit => {
            let bob = (p.steps * 3.4).sin().abs() * 0.06 * p.speed + 0.025 * breath;
            let low = -0.18 * rush;
            let body = root * bone(vec3(shake, 0.72 + bob + low, 0.0), rx(-0.16 * w + 0.12 * hit) * rz((p.steps * 1.7).sin() * 0.04 * p.speed));
            r.put(0, body);
            let shell = body * bone(vec3(0.0, 0.10, -0.38), rx(-0.20) * rz(0.02 * breath));
            r.put(1, shell);
            r.put(2, shell);
            for n in p.phase as usize..2 {
                r.put(3 + n, shell);
            }
            r.legs(8, root * at(0.0, 0.62 + low, 0.15), p, &[1.05, 1.65, 2.25], 0.62, 3.4);
            for side in [-1.0f32, 1.0] {
                // One claw is bigger.
                let big = if side > 0.0 { 1.30 } else { 0.92 };
                let idle = (t * 1.3 + side).sin() * 0.05;
                let hand = vec3(side * (1.05 - 0.25 * rush), 0.02 + idle + 1.05 * w - 0.45 * hit, 1.18 - 0.35 * w + 0.45 * hit + 0.3 * rush);
                let elbow = vec3(side * 1.18, 0.12 + 0.55 * w, 0.62);
                r.span(7, body, vec3(side * 0.66, 0.0, 0.55), elbow, 0.17);
                r.span(7, body, elbow, hand, 0.16 * big);
                let flip = if side > 0.0 { rz(0.0) } else { rz(PI) };
                let palm = body * bone(hand, ry(-side * 0.30) * rx(-0.55 * w + 0.35 * hit) * flip) * even(big);
                r.put(5, palm);
                r.put(6, palm * bone(vec3(-0.10, 0.0, 0.26), ry(-0.15 - 0.75 * w + 0.15 * breath * (1.0 - w))));
                let look = (t * 0.9 + side * 0.7).sin() * 0.14;
                r.put(9, body * bone(vec3(side * 0.30, 0.34, 0.95), rz(-side * 0.22 + look) * rx(0.10 + 0.3 * hit - 0.3 * w)));
            }
        }
        Foe::RootMother => {
            let sway = (t * 0.9).sin() * 0.04;
            let body = root * bone(vec3(shake, 0.0, 0.0), rz(sway) * rx(-0.10 * w + 0.16 * hit));
            r.put(0, body);
            r.put(1, body * bone(vec3(0.0, 1.62, 0.60), rx(-0.38 - 0.15 * w + 0.25 * hit) * rz(-sway * 1.5)));
            if p.phase > 0 {
                r.put(2, body);
            }
            if p.phase > 1 {
                r.put(3, body * at(0.0, 0.0, 0.03 * breath));
            }
            for n in 0..9 {
                let k = n as f32;
                let a = (k + 0.5) / 9.0 * TAU;
                let wave = (t * 1.3 + k * 1.9).sin();
                let lift = 0.05 * wave.max(0.0) + 0.42 * w * (0.7 + 0.3 * (k * 2.3).sin()) - 0.05 * hit;
                r.put(4, root * bone(Vec3::ZERO, ry(a + 0.05 * wave) * rx(-lift)) * size(vec3(1.0, 1.0, 0.94 + 0.06 * wave + 0.12 * hit)));
            }
            for n in 0..7 {
                // The crown thins out.
                if p.phase == 0 || (p.phase == 1 && n % 3 != 1) || n % 2 == 0 {
                    let k = n as f32;
                    let wave = (t * 1.1 + k * 1.3).sin() * 0.06;
                    r.put(5, body * bone(vec3(0.0, 2.05, -0.12), ry(0.85 + k * (TAU - 1.7) / 6.0) * rx(wave + 0.18 * hit - 0.20 * w)));
                }
            }
            for side in [0, 1] {
                let s = if side == 0 { 1.0 } else { -1.0 };
                let turn = rz(s * (0.95 * w - 0.35 * hit + 0.06 * breath)) * rx(-0.75 * w + 0.45 * hit);
                r.put(6 + side, body * bone(vec3(s * 0.44, 1.32, 0.10), turn));
            }
        }
        Foe::Choir => {
            let lung = 0.05 * breath + 0.16 * w - 0.16 * hit;
            r.put(0, root * size(vec3(1.0 + 0.4 * lung, 1.0 + lung, 1.0 + 0.4 * lung)));
            if p.phase > 0 {
                r.put(8, root * size(vec3(1.0 + 0.4 * lung, 1.0 + lung, 1.0 + 0.4 * lung)));
            }
            for (n, (x, z, turn, big)) in [(0.0, 0.52, 0.0, 1.08), (0.66, -0.30, 0.32, 1.42), (-0.66, -0.30, -0.32, 1.32)].into_iter().enumerate() {
                let k = n as f32;
                // They sing in turns, and all at once before a blow.
                let song = (t * 1.5 + k * TAU / 3.0).sin().max(0.0) * (1.0 - w);
                let open = song.max(w).max(hit);
                let lean = rx(-0.20 * open + 0.16 * p.speed + 0.25 * hit) * rz((t * 1.1 + k * 2.0).sin() * 0.06);
                let body = root * bone(vec3(x + shake, 0.50 * (1.0 + lung), z), ry(turn) * lean) * even(big);
                r.put(1, body);
                let head = body * bone(vec3(0.0, 1.40, 0.24), rx(-0.42 - 0.22 * open));
                r.put(2, head);
                r.put(3, head * at(0.0, -0.13, 0.125) * even(0.45 + 1.0 * open));
                if n >= p.phase as usize {
                    r.put(4, body * bone(vec3(0.0, 1.44, -0.16), rx(-0.30)) * even(1.0 + 0.10 * open));
                }
                for side in [0, 1] {
                    let s = if side == 0 { 1.0 } else { -1.0 };
                    let up = 0.75 * w + 0.35 * song - 0.35;
                    r.put(5 + side, body * bone(vec3(s * 0.24, 0.95, 0.04), rz(s * up) * ry(s * (0.55 - 0.3 * w))) * even(0.80 + 0.22 * w));
                }
            }
            if hit > 0.05 {
                r.put(7, root * at(0.0, 0.9, 0.0) * even(2.4 - 1.2 * hit));
            }
        }
        Foe::Eel => {
            // Only the head's place is known: the body follows behind in a wave.
            let wild = (1.0 + 0.7 * w) * (1.0 - 0.6 * rush);
            let spine = |n: usize| {
                let d = n as f32 * 0.46;
                let wave = d * 1.25 - t * 2.6 - p.steps * 0.9;
                let near = (d / 1.4).min(1.0);
                vec3(
                    wave.sin() * (0.10 + 0.17 * d) * near * wild,
                    1.10 + 0.20 * (d * 0.9 - t * 1.7).sin() * near + 0.55 * w * (1.0 - d * 0.35).max(0.0) - 0.07 * d,
                    -d * (1.0 - 0.10 * w) - 0.45 * w + 0.50 * hit,
                )
            };
            const LINKS: usize = 12;
            for n in 0..LINKS {
                let k = n as f32 / LINKS as f32;
                let wide = 0.40 * (1.0 - k * k * 0.85) + 0.04 * (n as f32 * 1.1 - t * 4.0).sin() * (1.0 - k);
                let (a, b) = (spine(n), spine(n + 1));
                let broken = match p.phase {
                    0 => false,
                    1 => n % 4 == 2,
                    _ => n % 2 == 0,
                };
                r.span(if broken { 5 } else { 3 + n % 2 }, root, a, b, wide);
                let way = Quat::from_rotation_arc(Vec3::NEG_Z, (b - a).normalize());
                if n % 2 == 1 {
                    // Fins on the back lie along the body.
                    r.put(6, root * bone(a.lerp(b, 0.3) + Vec3::Y * wide * 0.75, way * ry(PI)) * even(1.05 - 0.6 * k));
                }
                if n == 1 || n == 5 {
                    let row = (t * 2.6 - n as f32).sin() * 0.3;
                    for side in [-1.0f32, 1.0] {
                        r.put(6, root * bone(a + way * vec3(side * wide * 0.8, 0.0, 0.0), way * rz(side * row) * ry(PI - side * 0.95) * rx(0.7)) * even(if n == 1 { 1.7 } else { 1.1 }));
                    }
                }
            }
            r.put(7, root * bone(spine(LINKS), Quat::from_rotation_arc(Vec3::Z, (spine(LINKS) - spine(LINKS - 1)).normalize())));
            let open = 0.10 + 0.04 * breath + 0.72 * w - 0.1 * hit;
            let head = root * bone(spine(0) + vec3(shake, 0.04, 0.30), rx(-0.20 * w + 0.15 * hit));
            r.put(0, head * bone(Vec3::ZERO, rx(-open * 0.45)));
            r.put(1, head * bone(vec3(0.0, -0.16, -0.10), rx(open * 0.75)));
            r.put(2, head * at(0.0, -0.10, 0.16) * even(0.7 + 0.6 * w));
        }
        Foe::Gullet => {
            let up = 0.10 * w - 0.12 * hit + 0.02 * breath;
            let lips = root * size(vec3(1.0 + 0.5 * up, 1.0 + 1.6 * up, 1.0 + 0.5 * up));
            r.put(1, root * size(vec3(1.0 + 0.6 * up, 1.0, 1.0 + 0.6 * up)));
            r.put(0, lips);
            r.put(3, root * at(0.0, 0.10 + 0.05 * breath, 0.0) * even(1.0 + 0.12 * w));
            if p.phase > 0 {
                r.put(6, lips);
            }
            // Two rows of teeth fold out before a bite and snap shut in it.
            let bite = 0.30 + 0.07 * breath - 0.95 * w + 0.55 * hit;
            for n in 0..11 {
                if p.phase > 1 && n % 4 == 2 {
                    continue;
                }
                let a = ry(n as f32 / 11.0 * TAU + 0.28);
                r.put(2, lips * bone(a * vec3(0.0, 0.66, 1.16), a * rx(-bite)));
            }
            for n in 0..8 {
                let a = ry(n as f32 / 8.0 * TAU);
                r.put(2, root * bone(a * vec3(0.0, 0.34, 0.84), a * rx(-bite - 0.30)) * even(0.62));
            }
            // The tongue tastes the air.
            let curl = |k: f32| {
                let wave = (t * 1.9 - k * 0.9).sin() * 0.16 * k * 0.4;
                vec3(wave, 0.12 + 0.36 * k - 0.045 * k * k + 0.20 * w * k - 0.15 * hit * k, -0.20 + 0.10 * k + 0.075 * k * k * (1.0 - 0.6 * w))
            };
            for n in 0..4 {
                r.span(4, root, curl(n as f32), curl(n as f32 + 1.0), 0.24 - 0.025 * n as f32);
            }
            r.put(5, root * bone(curl(4.0), rx(0.5 - 0.7 * w)));
        }
        Foe::Glutton => {
            let stride = (p.steps * 1.9).sin();
            let bob = stride.abs() * 0.08 * p.speed;
            for side in [-1.0f32, 1.0] {
                let a = p.steps * 1.9 + if side > 0.0 { PI } else { 0.0 };
                r.put(9, root * at(side * 0.92, a.cos().max(0.0) * 0.18 * p.speed, 0.55 + a.sin() * 0.28 * p.speed));
            }
            let fat = 0.025 * breath + 0.08 * w - 0.14 * p.air - 0.10 * hit;
            let lean = rx(-0.16 * w + 0.16 * hit - 0.10 * p.air) * rz(stride * 0.05 * p.speed);
            let body = root * bone(vec3(shake, 1.14 + bob, 0.0), lean) * size(vec3(1.0 + 0.5 * fat, 1.0 - 0.6 * fat, 1.0 + 0.5 * fat));
            r.put(0, body);
            let open = 0.04 * breath + 0.34 * w + 0.22 * p.air;
            r.put(2, body * at(0.0, 0.16 - 0.5 * open, 1.52 - 0.12 * open) * size(vec3(0.85 + 0.3 * w, 0.75 + 2.2 * open, 1.0)));
            r.put(1, body * bone(vec3(0.0, -0.12 - open, 1.22), rx(0.4 * open)));
            let arm = -0.6 * w - 0.8 * p.air + 0.3 * hit;
            r.put(3, body * bone(vec3(1.22, 0.12, 0.62), rx(arm + 0.12 * stride * p.speed)));
            r.put(4, body * bone(vec3(-1.22, 0.12, 0.62), rx(arm - 0.12 * stride * p.speed)));
            // Its meal rattles.
            let rattle = 0.03 * (t * 2.1).sin() + stride * 0.05 * p.speed + shake;
            r.put(5, body * bone(vec3(-0.52, 0.86, -0.30), ry(0.55) * rz(0.30 + rattle) * rx(-0.12)) * even(1.15));
            r.put(6, body * bone(vec3(0.38, 0.95, -0.45), rz(-0.24 - rattle * 1.4 - 0.16 * p.phase as f32) * rx(-0.16)));
            r.put(7, body * bone(vec3(1.02, 0.52, -0.62), ry(0.9) * rx(-0.75 + rattle)));
            if p.phase > 0 {
                r.put(8, body * even(if p.phase > 1 { 1.02 + 0.015 * breath } else { 1.0 }));
            }
        }
        Foe::Warden => {
            let stride = p.steps * 2.3;
            let bob = stride.sin().abs() * 0.07 * p.speed + 0.02 * breath;
            for side in [-1.0f32, 1.0] {
                let a = stride + if side > 0.0 { PI } else { 0.0 };
                r.put(3, root * bone(vec3(side * 0.30, a.cos().max(0.0) * 0.20 * p.speed, a.sin() * 0.36 * p.speed - 0.25 * side * w), rx(-0.25 * a.cos().max(0.0) * p.speed)));
            }
            let lean = rx(0.10 * p.speed + 0.28 * rush - 0.14 * w + 0.28 * hit) * ry(0.45 * w - 0.40 * hit);
            let body = root * bone(vec3(shake, 1.55 + bob - 0.12 * w, 0.0), lean);
            r.put(0, body);
            r.put(1, body * bone(vec3(0.0, 0.90, 0.10), rx(-0.22 - 0.2 * rush) * ry(-0.4 * w + 0.35 * hit)));
            r.put(7, body * bone(vec3(0.0, 0.52, -0.52), rx(0.10 + 0.05 * breath + 0.35 * p.speed + 0.4 * rush)));
            if p.phase > 0 {
                r.put(8, body);
            }
            r.put(2, body * at(0.70, 0.42, 0.0));
            r.put(2, body * bone(vec3(-0.70, 0.42, 0.0), ry(PI)));
            // The key: carried upright, drawn back and levelled, then thrust.
            let level = w.max(hit).max(rush);
            let hand = vec3(-0.98, -0.02 + 0.05 * breath + 0.22 * level, 0.34 - 0.85 * w + 0.85 * hit + 0.35 * rush);
            r.span(9, body, vec3(-0.74, 0.36, 0.0), hand, 0.15);
            r.put(6, body * bone(hand, ry(0.35 * w * (1.0 - hit)) * rx(0.12 + 1.38 * level) * rz(0.16 * (1.0 - level))));
            // The door: whole, then half, then gone.
            let guard = vec3(0.72, -0.10 + 0.10 * rush, 0.72 + 0.12 * rush - 0.15 * w);
            r.span(9, body, vec3(0.74, 0.36, 0.0), guard - Vec3::Z * 0.06, 0.15);
            let door = body * bone(guard, ry(0.35 - 0.3 * rush) * rx(-0.16)) * even(0.95);
            if p.phase < 2 {
                r.put(4, door);
            }
            if p.phase < 1 {
                r.put(5, door);
            }
        }
        _ => {
            // Two chambers squeeze one after the other.
            let beat = p.beat * p.beat;
            let calm = 0.012 * breath;
            let pump = 0.10 * beat + calm + 0.08 * w - 0.10 * hit;
            let middle = root * at(shake, 1.78, 0.0);
            let body = middle * size(vec3(1.0 + pump, 1.0 - 0.35 * pump, 1.0 + pump));
            r.put(0, body);
            r.put(3, body);
            r.put(4, body * size(vec3(1.0, 1.0 + 0.25 * pump, 1.0)));
            // The crack in front opens as it loses health, and before every blow.
            let open = [0.02, 0.24, 0.50][p.phase.min(2) as usize] + 0.12 * w + 0.03 * beat;
            r.put(7, body * even(1.0 + 0.05 * beat));
            r.put(1, body * bone(vec3(0.0, 0.0, 0.02 + 0.10 * open), ry(open)));
            r.put(2, body * bone(vec3(0.0, 0.0, 0.02 + 0.10 * open), ry(-open)));
            for (n, a) in [0.95f32, -0.95, 1.95, -1.95, 2.85].into_iter().enumerate() {
                let turn = root * bone(Vec3::ZERO, ry(a));
                r.put(5, turn);
                // Each beat sends light down to the ground.
                let k = ((1.0 - p.beat) * 1.25 - 0.04 * n as f32).clamp(0.0, 1.0);
                if p.beat > 0.02 && k > 0.0 {
                    let f = k * 3.999;
                    let (i, f) = (f as usize, f.fract());
                    r.put(8, turn * bone(ARTERY[i].0.lerp(ARTERY[i + 1].0, f), Quat::IDENTITY) * even(0.95));
                }
            }
            // Ribs hold it. They break off one pair after the other.
            for (n, z) in [0.62f32, -0.25, -1.10].into_iter().enumerate() {
                let bend = 1.0 - 0.10 * z.abs();
                let broken = if n < p.phase as usize { 0.42 } else { 1.0 };
                for side in [0.0, PI] {
                    r.put(6, root * bone(vec3(0.0, 0.0, z * 1.15), ry(side)) * size(vec3(bend, broken * bend, 1.0)));
                }
            }
        }
    }
}
