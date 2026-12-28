//! Short scenes: how the hero ended up inside the Titan, the two endings, and the memories. One small country with the Titan, the
//! village and the well is seen from many sides, so everything stays where it is from shot to shot.

mod memories;

use crate::{
    Mood,
    beasts::{BeastPose, Beasts},
    catalog::SPIRIT_COLORS,
    creatures::*,
    props::Props,
    shapes::*,
    sparks::{Shape, Sparks, cover, light},
};
use bevy::{math::Affine3A, prelude::*};
use sim::{Kind, foes::Foe};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tale {
    Opening,
    /// The heart was stopped.
    Stopped,
    /// The song was sung to its end.
    Sang,
    /// What happened to the Titan: one shot for each memory.
    Memory,
}

/// Where the camera is and what light there is.
pub struct View {
    pub eye: Vec3,
    pub at: Vec3,
    pub mood: Mood,
    pub lamps: Vec<(Vec3, f32, Paint)>,
    pub shake: f32,
}

// The Titan lies with its head to +x, its shell around the origin. The village lies beside its head.
const LONG: f32 = 3.4;
const WIDE: f32 = 2.7;
const HIGH: f32 = 2.5;
const HEAD: Vec3 = vec3(4.75, 0.50, 0.0);
const WELL: (f32, f32) = (2.42, 1.42);
/// How big a house is beside the Titan.
const HOUSE: f32 = 0.34;
/// How big heroes are beside houses.
const FOLK: f32 = 0.34;

/// Houses: x, z, turn and kind.
const VILLAGE: [(f32, f32, f32, usize); 10] = [
    (5.20, 2.30, 0.10, 0),
    (4.20, 2.72, -0.15, 1),
    (6.12, 2.78, 0.22, 2),
    (3.52, 3.70, 0.30, 0),
    (4.66, 3.66, -0.05, 2),
    (5.68, 3.86, 0.12, 1),
    (6.76, 3.74, -0.25, 0),
    (4.06, 4.76, 0.15, 1),
    (5.24, 4.90, -0.18, 0),
    (6.34, 4.98, 0.08, 2),
];
/// The houses whose roofs fall in this winter. They get new boards later.
const FALLEN: [usize; 2] = [4, 1];

const INK: Paint = rgb(0x241420);
const WOOD: Paint = rgb(0x8a5c40);
const STONE: Paint = rgb(0x9a90a0);
const SNOW: Paint = rgb(0xeef2fa);
const BONE: Paint = rgb(0xf4e2bc);
const PLATE: Paint = rgb(0xc4b49c);
const PANE: Paint = glow(0xffc860, 1.3);
const LAMP: Paint = glow(0xffd070, 2.2);
const PLAIN: Paint = [0.0; 4];

fn at(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_translation(vec3(x, y, z))
}
fn even(k: f32) -> Affine3A {
    Affine3A::from_scale(Vec3::splat(k))
}
fn size(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_scale(vec3(x, y, z))
}
fn many(count: usize, make: impl Fn(usize) -> Clay) -> Clay {
    (0..count).fold(Clay::default(), |c, n| c.and(make(n)))
}
/// Places something 1 long along +y between two points.
fn span(a: Vec3, b: Vec3, wide: f32) -> Affine3A {
    let d = b - a;
    Affine3A::from_scale_rotation_translation(vec3(wide, d.length(), wide), Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), a)
}
/// A number from 0 to 1 that belongs to `n`.
fn odd(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}
/// Paints each triangle by its middle and its normal.
fn painted(mut clay: Clay, paint: impl Fn(Vec3, Vec3, Paint) -> Paint) -> Clay {
    for t in clay.corners.chunks_mut(3) {
        let c = paint((t[0].at + t[1].at + t[2].at) / 3.0, t[0].normal, t[0].paint);
        t.iter_mut().for_each(|v| v.paint = c);
    }
    clay
}

// ---- the country ----

/// Height of the shell over the ground it lies on, and how close to the middle of a plate a place is, from 0 to 1.
fn dome(x: f32, z: f32) -> (f32, f32) {
    let (u, v) = (x / LONG, z / WIDE);
    let r = (u * u + v * v).sqrt();
    if r >= 1.0 {
        return (0.0, 0.0);
    }
    let (mut near, mut next) = (9.0f32, 9.0f32);
    let mut see = |a: f32, b: f32| {
        let d = ((u - a).powi(2) + (v - b).powi(2)).sqrt();
        if d < near {
            next = near;
            near = d;
        } else if d < next {
            next = d;
        }
    };
    plates().for_each(|p| see(p.x, p.y));
    let plate = ((next - near) / 0.10).clamp(0.0, 1.0);
    (swell(r) - 0.12 * (1.0 - ease(plate)) * (1.0 - r * 0.6), plate)
}

/// Height of the shell without its plates, at a part of the way to its edge.
fn swell(r: f32) -> f32 {
    HIGH * (1.0 - r.min(1.0).powf(2.3)).powf(0.62)
}

/// The middles of the plates: a row along the back, one at each side, and small ones around the edge.
fn plates() -> impl Iterator<Item = Vec2> {
    const INNER: [(f32, f32); 13] = [(-0.70, 0.0), (-0.36, 0.0), (0.0, 0.0), (0.36, 0.0), (0.70, 0.0), (-0.56, 0.48), (-0.19, 0.56), (0.19, 0.56), (0.56, 0.48), (-0.56, -0.48), (-0.19, -0.56), (0.19, -0.56), (0.56, -0.48)];
    INNER.into_iter().map(Vec2::from).chain((0..18).map(|n| Vec2::from_angle((n as f32 + 0.5) / 18.0 * TAU) * 0.97))
}

/// The plates of the shell, each with a dark seam around it. `paint` gets the place, the normal and whether it is seam.
fn plated(paint: impl Fn(Vec3, Vec3, bool) -> Paint) -> Clay {
    let all: Vec<Vec2> = plates().collect();
    let mut out = Clay::default();
    for middle in &all {
        // What is nearer to this middle than to any other.
        let mut edge: Vec<Vec2> = (0..72).map(|n| Vec2::from_angle(n as f32 / 72.0 * TAU)).collect();
        for other in all.iter().filter(|o| *o != middle) {
            let (way, half) = (*other - *middle, (*other + *middle) / 2.0);
            let side = |p: Vec2| (p - half).dot(way);
            let old = std::mem::take(&mut edge);
            for (i, a) in old.iter().enumerate() {
                let b = old[(i + 1) % old.len()];
                let (da, db) = (side(*a), side(b));
                if da <= 0.0 {
                    edge.push(*a);
                }
                if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                    edge.push(a.lerp(b, da / (da - db)));
                }
            }
        }
        // Long sides are split, so they follow the curve.
        let edge: Vec<Vec2> = (0..edge.len())
            .flat_map(|i| {
                let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
                let parts = (a.distance(b) / 0.11).ceil().max(1.0) as usize;
                (0..parts).map(move |k| a.lerp(b, k as f32 / parts as f32))
            })
            .collect();
        let centre = edge.iter().sum::<Vec2>() / edge.len() as f32;
        let small = middle.length() > 0.9;
        // How much of the plate each ring holds, and how deep it lies.
        let rings: &[(f32, f32)] = if small { &[(1.0, 0.10), (0.86, 0.06), (0.74, 0.0), (0.0, 0.0)] } else { &[(1.0, 0.15), (0.93, 0.13), (0.83, 0.0), (0.45, -0.04), (0.0, -0.05)] };
        let point = |n: usize, i: usize| {
            let p = centre + (edge[i % edge.len()] - centre) * rings[n].0;
            vec3(p.x * LONG, swell(p.length()) - rings[n].1 * (1.0 - p.length() * 0.5), p.y * WIDE)
        };
        for n in 0..rings.len() - 1 {
            for i in 0..edge.len() {
                let (a, b, c, d) = (point(n, i), point(n, i + 1), point(n + 1, i + 1), point(n + 1, i));
                let from = out.corners.len();
                out.tri(c, b, a, PLAIN);
                out.tri(d, c, a, PLAIN);
                for t in out.corners[from..].chunks_mut(3) {
                    let c = paint((t[0].at + t[1].at + t[2].at) / 3.0, t[0].normal, n == 0);
                    t.iter_mut().for_each(|v| v.paint = c);
                }
            }
        }
    }
    out
}

/// Height of the ground. `gone` is after the Titan has left.
fn land(x: f32, z: f32, gone: bool) -> f32 {
    // Low hills in the distance, but not in front of the village where the camera is.
    let far = (vec2(x - 2.5, z - 1.5).length() - 8.0).max(0.0) * (1.0 - 0.9 * ease((z - 5.0) / 5.0));
    let waves = 0.05 * (x * 0.9 + 0.4).sin() * (z * 0.8).cos() + (0.10 * far * (1.0 + 0.7 * (x * 0.42 + z * 0.23).sin() * (z * 0.37 - x * 0.2).cos())).min(1.9);
    let r = vec2(x / LONG, z / WIDE).length();
    if gone {
        // Room for the hollow.
        return waves - 0.45 * ease((1.04 - r) * 8.0);
    }
    let out = (r - 1.0) * 3.0;
    waves + 0.38 * (-out.max(0.0) * 1.8).exp()
}

/// The country as a wheel of triangles that get bigger towards its edge.
fn country(paint: impl Fn(Vec3, Vec3) -> Paint, height: impl Fn(f32, f32) -> f32) -> Clay {
    const SIDES: usize = 60;
    let rings: Vec<f32> = (0..34).map(|n| 0.34 * n as f32 + 0.0095 * (n as f32).powi(2)).chain([26.0, 34.0, 60.0]).collect();
    let point = |i: usize, n: usize| {
        let a = (i as f32 + 0.5 * (n % 2) as f32) / SIDES as f32 * TAU;
        let (x, z) = (2.5 + a.cos() * rings[n], 1.5 + a.sin() * rings[n]);
        vec3(x, height(x, z), z)
    };
    let mut out = Clay::default();
    for n in 1..rings.len() {
        for i in 0..SIDES {
            let j = i + 1;
            let (a, b, c, d) = (point(i, n - 1), point(j, n - 1), point(j, n), point(i, n));
            out.tri(a, b, d, PLAIN);
            out.tri(b, c, d, PLAIN);
        }
    }
    painted(out, |p, n, _| paint(p, n))
}

/// Where the Titan lay: bare earth inside a low rim of snow.
fn hollow() -> Clay {
    let rings = [(-0.45, 1.17), (0.0, 1.15), (0.09, 1.06), (0.13, 1.01), (0.0, 0.94), (-0.12, 0.84), (-0.20, 0.66), (-0.25, 0.42), (-0.27, 0.20)];
    let shape = lathe(&rings, 40, PLAIN).put(size(LONG, 1.0, WIDE));
    painted(shape, |p, _, _| {
        let r = vec2(p.x / LONG, p.z / WIDE).length();
        let c = if r > 0.96 { SNOW } else if r > 0.835 { rgb(0x7c7450) } else if r > 0.42 { rgb(0x7a5e4a) } else { rgb(0x684e42) };
        shade(c, 0.97 + 0.06 * odd((p.x * 2.0).round() + p.z.round() * 5.0))
    })
}

const MEADOW: [Paint; 4] = [rgb(0x5f9a4c), rgb(0x74a654), rgb(0x528c4a), rgb(0x8fae5c)];

fn meadow(p: Vec3) -> Paint {
    // Fields around the village.
    let n = ((p.x * 0.55 + 0.2).floor() * 3.0 + (p.z * 0.7).floor() * 5.0).abs() as usize;
    shade(MEADOW[n % 4], 0.92 + 0.16 * odd(p.x + p.z * 7.0))
}

fn snowy(p: Vec3, n: Vec3) -> Paint {
    let k = 0.93 + 0.09 * odd(p.x * 3.0 + p.z * 7.0);
    if n.y > 0.80 { shade(SNOW, k) } else { shade(rgb(0xb4bcd0), k) }
}

/// A tree 1 high: a fir, or a round one.
fn tree(fir: bool, snow: bool) -> Clay {
    let green = if snow { rgb(0x3f6a5a) } else { rgb(0x4a8a48) };
    let trunk = lathe(&[(-0.10, 0.06), (0.35, 0.05)], 5, WOOD);
    let crown = if fir {
        lathe(&[(0.18, 0.10), (0.22, 0.30), (0.62, 0.08)], 6, green).and(lathe(&[(0.50, 0.08), (0.54, 0.22), (1.0, 0.0)], 6, shade(green, 1.15)))
    } else if snow {
        // Bare in winter.
        many(5, |n| {
            let a = n as f32 * 1.256;
            tube(&[(vec3(0.0, 0.28 + 0.04 * n as f32, 0.0), 0.035), (vec3(a.sin() * 0.26, 0.72 + 0.05 * (n % 2) as f32, a.cos() * 0.26), 0.012)], 3, shade(WOOD, 0.8))
        })
    } else {
        ball(vec3(0.33, 0.32, 0.33), 1, shade(green, 1.25)).rough(0.03, 3).at(0.0, 0.66, 0.0)
    };
    let crown = if snow && fir { crown.top(SNOW, 0.35) } else { crown };
    trunk.and(crown)
}

/// The well in units of its own ring. `half` leaves out the front.
fn well(half: bool, snow: bool) -> Clay {
    let ring = many(12, |n| {
        let a = (n as f32 + 0.5) / 12.0 * TAU;
        if half && a.cos() > 0.1 {
            return Clay::default();
        }
        many(2, |k| block(vec3(0.54, 0.28, 0.26), shade(STONE, [1.0, 0.84, 1.12][(n + k) % 3])).turn(ry(a)).at(a.sin(), 0.10 + 0.27 * k as f32, a.cos()))
    });
    let posts = lathe(&[(0.0, 0.09), (1.75, 0.08)], 5, WOOD).at(1.02, 0.0, 0.0).both().and(tube(&[(vec3(-1.25, 1.35, 0.0), 0.08), (vec3(1.25, 1.35, 0.0), 0.08)], 6, shade(WOOD, 0.8)));
    let drum = tube(&[(vec3(-0.25, 1.35, 0.0), 0.15), (vec3(0.25, 1.35, 0.0), 0.15)], 8, rgb(0xe8cc8a)).and(tube(&[(vec3(1.25, 1.35, 0.0), 0.05), (vec3(1.25, 1.05, 0.12), 0.05), (vec3(1.45, 1.05, 0.12), 0.05)], 4, INK));
    let slope = |s: f32| {
        let board = block(vec3(2.7, 0.08, 0.95), rgb(0xb8503a));
        let board = if snow { board.and(block(vec3(2.6, 0.09, 0.88), SNOW).at(0.0, 0.08, 0.0)) } else { board };
        board.turn(rx(s * 0.60)).at(0.0, 1.86, s * 0.36)
    };
    ring.and(posts).and(drum).and(slope(1.0)).and(slope(-1.0))
}

// ---- the village ----

/// Half the width, the height of the walls, of the ridge, and the depth of the kinds of houses.
const SIZES: [(f32, f32, f32, f32); 3] = [(0.50, 0.70, 1.22, 0.90), (0.58, 0.62, 1.18, 0.78), (0.46, 0.92, 1.48, 0.94)];

struct House {
    walls: Clay,
    /// What stands above the walls, from their upper edge.
    gables: Clay,
    /// One side of the roof from its low edge, as it lies: whole, with snow, and with new boards.
    roof: [Clay; 3],
    panes: Clay,
}

fn house(kind: usize) -> House {
    let (w, wall, ridge, d) = SIZES[kind];
    let plaster = [rgb(0xf0dcb4), rgb(0xe4c8a8), rgb(0xf2e6cc)][kind];
    let tiles = [rgb(0xb8503a), rgb(0x9a5a78), rgb(0xc87838)][kind];
    let beam = rgb(0x5a3a34);
    // Walls without a lid, so a broken roof lets one look in.
    let mut walls = Clay::default();
    let h = d / 2.0;
    for (a, b) in [((-w, h), (w, h)), ((w, h), (w, -h)), ((w, -h), (-w, -h)), ((-w, -h), (-w, h))] {
        let p = |(x, z): (f32, f32), y: f32| vec3(x, y, z);
        walls.quad(p(a, -0.3), p(b, -0.3), p(b, wall), p(a, wall), plaster);
        walls.quad(p(b, 0.0), p(a, 0.0), p(a, wall), p(b, wall), shade(plaster, 0.45));
    }
    let mut gables = Clay::default();
    for z in [h, -h] {
        gables.tri(vec3(-w, 0.0, z), vec3(w, 0.0, z), vec3(0.0, ridge - wall, z), plaster);
        gables.tri(vec3(w, 0.0, z), vec3(-w, 0.0, z), vec3(0.0, ridge - wall, z), shade(plaster, 0.75));
    }
    let post = |x: f32| block(vec3(0.07, wall, 0.07), beam).at(x, wall / 2.0, h);
    let walls = walls
        .and(block(vec3(w * 2.0, 0.02, d), rgb(0x4a3438)).at(0.0, 0.01, 0.0))
        .and(post(w - 0.02).and(post(0.02 - w)))
        .and(block(vec3(w * 2.0 + 0.04, 0.07, 0.06), beam).at(0.0, wall, h))
        .and(block(vec3(0.25, 0.46, 0.05), beam).at(-w * 0.42, 0.23, h + 0.01))
        .and(ball(Vec3::splat(0.03), 0, glow(0xf0b440, 0.35)).at(-w * 0.42 + 0.07, 0.23, h + 0.04))
        .and(block(vec3(0.20, ridge + 0.23, 0.20), STONE).at(w * 0.55, (ridge + 0.23) / 2.0, -h * 0.35));
    let pane = |x: f32, y: f32| block(vec3(0.21, 0.20, 0.04), PANE).and(block(vec3(0.03, 0.22, 0.05), beam)).and(block(vec3(0.23, 0.03, 0.05), beam)).at(x, y, h + 0.012);
    let mut panes = pane(w * 0.45, wall * 0.52);
    panes = panes.and(block(vec3(0.04, 0.20, 0.20), PANE).at(w + 0.01, wall * 0.52, 0.0));
    if kind == 2 {
        gables = gables.and(pane(-0.02, ridge - wall - 0.30));
    }
    let long = ((w + 0.12).powi(2) + (ridge + 0.06 - wall).powi(2)).sqrt() + 0.03;
    let deep = d + 0.24;
    let slab = many(4, |n| {
        let l = long / 4.0;
        block(vec3(l + 0.03, 0.05, deep), shade(tiles, [1.0, 0.86, 1.06, 0.92][n])).turn(rz(-0.05)).at(l * (n as f32 + 0.5), 0.03, 0.0)
    });
    let snow = slab.clone().and(block(vec3(long - 0.05, 0.08, deep - 0.04), SNOW).at(long / 2.0 + 0.03, 0.09, 0.0));
    let boards = slab.clone().and(many(4, |n| {
        block(vec3(long * [0.62, 0.70, 0.56, 0.66][n], 0.04, 0.17), shade(rgb(0xe8bc7c), [1.0, 0.86, 1.1, 0.94][n])).turn(ry([0.05, -0.04, 0.02, -0.06][n])).at(long * [0.46, 0.55, 0.50, 0.42][n], 0.09, (n as f32 - 1.5) * 0.19)
    }));
    House { walls, gables, roof: [slab, snow, boards], panes }
}

/// A villager 0.55 of a house's units high, without arms.
fn villager(n: usize) -> Clay {
    let coat = [rgb(0xc8584a), rgb(0x4f7fb8), rgb(0xd8a040), rgb(0x5a9a70), rgb(0x9a68b0)][n % 5];
    let hat = [rgb(0x4a4460), rgb(0xe8dcc0), rgb(0x7a3a2c)][n % 3];
    lathe(&[(0.0, 0.13), (0.06, 0.14), (0.30, 0.075)], 6, coat)
        .and(ball(vec3(0.085, 0.09, 0.085), 1, rgb(0xeab890)).at(0.0, 0.38, 0.0))
        .and(ball(Vec3::splat(0.014), 0, INK).at(0.034, 0.39, 0.08).both())
        .and(lathe(&[(0.41, 0.10), (0.44, 0.09), (0.52, 0.03)], 6, hat))
}

fn arm_of(n: usize) -> Clay {
    let coat = [rgb(0xc8584a), rgb(0x4f7fb8), rgb(0xd8a040), rgb(0x5a9a70), rgb(0x9a68b0)][n % 5];
    tube(&[(Vec3::ZERO, 0.035), (vec3(0.0, -0.17, 0.0), 0.028)], 4, shade(coat, 0.85)).and(ball(Vec3::splat(0.032), 0, rgb(0xeab890)).at(0.0, -0.19, 0.0))
}

// ---- the Titan ----

#[derive(Clone, Copy, PartialEq, Eq)]
enum Season {
    Green,
    Winter,
}

struct Titan {
    /// The shell with what grows on it, in both seasons.
    shell: [Clay; 2],
    belly: Clay,
    /// The head as a mound of the hill in both seasons, and as a head with snow or moss on it.
    head: [Clay; 4],
    eye: Clay,
    /// The upper and the lower lid.
    lids: [Clay; 2],
    /// A leg folded under earth, in both seasons, and as a leg.
    knee: [Clay; 3],
    foot: Clay,
    leg: Clay,
    neck: [Clay; 4],
    tail: [Clay; 4],
}

const SKIN: Paint = rgb(0x7f8a6a);

fn titan() -> Titan {
    let shell = |season: Season| {
        let out = plated(|p, n, seam| {
            let k = 0.94 + 0.11 * odd((p.x * 2.0).round() + (p.z * 2.0).round() * 7.0);
            match season {
                Season::Green if seam => shade(rgb(0x4d7840), k),
                Season::Green => shade(mix(rgb(0x5f9448), rgb(0x86b058), p.y / HIGH), k),
                Season::Winter if seam => shade(rgb(0x5a5450), k),
                Season::Winter if n.y > 0.50 => shade(SNOW, k),
                Season::Winter => shade(rgb(0x8f9474), k),
            }
        });
        let mut dice = Dice(977);
        let mut woods = Clay::default();
        let snow = season == Season::Winter;
        let trees = [tree(true, snow), tree(false, snow)];
        let mut count = 0;
        while count < 40 {
            let (x, z) = (dice.range(-0.92, 0.92) * LONG, dice.range(-0.92, 0.92) * WIDE);
            let (y, plate) = dome(x, z);
            let big = dice.range(0.30, 0.52);
            let clear = vec2(x - WELL.0, z - WELL.1).length() > 0.75 && !(x > 0.4 && z > 0.3 && x + z < 4.6 && (z - 0.55 * x).abs() < 0.45);
            // Woods grow in the seams and here and there on a plate.
            if y > 0.35 && clear && (plate < 0.6 || count % 3 == 0) {
                woods.add(&trees[(count % 4 == 3) as usize], bone(vec3(x, y - 0.02, z), ry(count as f32)) * even(big));
                count += 1;
            }
        }
        out.and(woods)
    };
    let head = |skin: Paint, top: Paint, bare: bool| {
        let skull = ball(vec3(1.05, 0.66, 0.76), 2, skin).and(ball(vec3(0.62, 0.44, 0.54), 2, shade(skin, 1.06)).at(0.82, -0.10, 0.0));
        let skull = skull.rough(0.035, 5);
        let brow = ball(vec3(0.42, 0.15, 0.20), 1, shade(skin, 0.95)).turn(rz(-0.12)).at(0.36, 0.42, 0.52);
        let brow = brow.clone().and(brow.turn(rx(0.0)).put(size(1.0, 1.0, 1.0)).at(0.0, 0.0, -1.04));
        let head = skull.and(brow).top(top, 0.52);
        if !bare {
            return head;
        }
        // A beak, nostrils and the line of the mouth.
        let mouth = |s: f32| tube(&[(vec3(1.42, -0.16, s * 0.10), 0.035), (vec3(1.22, -0.22, s * 0.40), 0.035), (vec3(0.80, -0.24, s * 0.60), 0.035), (vec3(0.34, -0.14, s * 0.74), 0.012)], 4, rgb(0x3a3a38));
        let nose = |s: f32| ball(vec3(0.05, 0.05, 0.05), 0, rgb(0x3a3a38)).at(1.34, 0.08, s * 0.16);
        let folds = many(3, |n| tube(&(0..5).map(|k| { let a = (k as f32 - 2.0) * 0.6; (vec3(-0.55 - 0.16 * n as f32, a.cos() * 0.62 - 0.03, a.sin() * 0.70), 0.045) }).collect::<Vec<_>>(), 4, shade(skin, 0.75)));
        head.and(mouth(1.0)).and(mouth(-1.0)).and(nose(1.0)).and(nose(-1.0)).and(folds)
    };
    // Looks towards +z.
    let eye = ball(Vec3::splat(0.205), 2, glow(0xffb030, 0.9)).and(ball(vec3(0.055, 0.15, 0.03), 1, INK).at(0.0, 0.0, 0.195)).and(ball(Vec3::splat(0.03), 0, glow(0xffffff, 1.0)).at(0.06, 0.07, 0.19));
    let lid = |paint: Paint| {
        let half = |r: f32| [(0.0, r), (0.35 * r, 0.93 * r), (0.70 * r, 0.70 * r), (0.93 * r, 0.36 * r), (r, 0.0)];
        let up = lathe(&half(0.24), 12, paint);
        [up.clone(), up.turn(rx(PI)).put(even(0.985))]
    };
    let knee = |skin: Paint, top: Paint| {
        let claws = many(3, |n| ball(vec3(0.24, 0.15, 0.13), 1, if skin == SKIN { BONE } else { shade(STONE, 0.8) }).turn(ry(0.25 - 0.25 * n as f32)).at(0.82, 0.06, 0.32 * n as f32 - 0.32));
        ball(vec3(0.92, 0.62, 0.72), 2, skin).rough(0.04, 8).top(top, 0.52).and(claws)
    };
    let foot = lathe(&[(0.0, 0.60), (0.14, 0.64), (0.40, 0.52), (0.60, 0.42)], 11, SKIN)
        .rough(0.02, 4)
        .and(many(3, |n| lathe(&[(0.0, 0.17), (0.16, 0.13), (0.24, 0.0)], 6, BONE).put(size(1.5, 1.0, 1.0)).turn(ry(0.45 - 0.45 * n as f32)).at(0.58, 0.0, 0.34 * n as f32 - 0.34)));
    let green = [rgb(0x5f8c48), rgb(0x78a654)];
    let (earth, frost) = (rgb(0x9a9a80), SNOW);
    let neck = |skin: Paint, top: Paint| lathe(&[(0.0, 0.74), (0.35, 0.66), (0.70, 0.62), (1.0, 0.62)], 12, skin).rough(0.02, 6).turn(rz(-PI / 2.0)).top(top, 0.60).turn(rz(PI / 2.0));
    let tail = |skin: Paint, top: Paint| tube(&[(vec3(-3.1, 0.15, 0.0), 0.50), (vec3(-3.8, 0.12, 0.15), 0.32), (vec3(-4.5, 0.06, 0.50), 0.06)], 9, skin).top(top, 0.5);
    Titan {
        shell: [shell(Season::Green), shell(Season::Winter)],
        belly: lathe(&[(-0.42, 0.55), (-0.30, 0.85), (-0.02, 0.985), (0.06, 1.01), (0.14, 0.97)], 28, PLATE).put(size(LONG, 1.0, WIDE)),
        head: [head(green[0], green[1], false), head(earth, frost, false), head(SKIN, frost, true), head(SKIN, green[0], true)],
        eye,
        lids: lid(shade(SKIN, 0.86)),
        knee: [knee(green[0], green[1]), knee(earth, frost), knee(SKIN, frost)],
        foot,
        leg: lathe(&[(0.0, 0.42), (0.5, 0.52), (1.0, 0.66)], 10, shade(SKIN, 0.92)).rough(0.02, 7),
        neck: [neck(green[0], green[1]), neck(earth, frost), neck(SKIN, frost), neck(SKIN, green[0])],
        tail: [tail(green[0], green[1]), tail(earth, frost), tail(SKIN, frost), tail(SKIN, green[0])],
    }
}

// ---- under the ground ----

/// How deep the layer of shell lies under the well, and how thick it is.
const DEEP: f32 = 3.7;
const THICK: f32 = 0.42;

struct Under {
    /// The earth cut open, with the well's shaft and the ground on top.
    earth: Clay,
    /// The plate across the shaft with cracks, and with the hole that the hero goes through.
    plate: [Clay; 2],
    /// A piece of the inside, 4 high, that repeats downwards.
    inside: Clay,
    digger: Clay,
    pick: Clay,
    lamp: Clay,
    rope: Clay,
    seat: Clay,
}

fn under() -> Under {
    let mut dice = Dice(31);
    // The face of the earth: layers from the top down, with their lower edges.
    let layers = [(0.10, SNOW), (-0.55, rgb(0x5e4034)), (-1.60, rgb(0x9a6a44)), (-2.30, rgb(0x7c7068)), (-DEEP, rgb(0x6a4a3c))];
    let edges: Vec<f32> = (0..=10).map(|n| 1.12 + 0.95 * n as f32 + 0.02 * (n * n) as f32).collect();
    let height = |k: usize, x: f32| match k {
        0 => 0.22 + 0.05 * (x * 1.1).sin(),
        k if k == layers.len() => -DEEP,
        k => layers[k - 1].0 + 0.10 * (x * 1.3 + k as f32 * 2.0).sin(),
    };
    let mut earth = Clay::default();
    for side in [1.0f32, -1.0] {
        let mut half = Clay::default();
        for w in edges.windows(2) {
            for (k, layer) in layers.iter().enumerate() {
                let p = |x: f32, k: usize| vec3(x, height(k, side * x), if k == 0 { -0.08 } else { 0.0 });
                let paint = shade(layer.1, dice.range(0.90, 1.08));
                half.quad(p(w[0], k + 1), p(w[1], k + 1), p(w[1], k), p(w[0], k), paint);
            }
            // The snow on top runs back.
            let (l, r) = (height(0, side * w[0]), height(0, side * w[1]));
            half.quad(vec3(w[0], l, -0.08), vec3(w[1], r, -0.08), vec3(w[1], r + 0.5, -7.0), vec3(w[0], l + 0.5, -7.0), SNOW);
        }
        // Stones in the earth.
        for n in 0..13 {
            let (x, y) = (dice.range(1.5, 8.0), dice.range(-DEEP + 0.25, -0.8));
            half = half.and(ball(vec3(dice.range(0.10, 0.26), dice.range(0.08, 0.18), 0.08), 1, shade(STONE, dice.range(0.6, 1.0))).rough(0.02, n).at(x, y, 0.02));
        }
        earth = earth.and(if side > 0.0 { half } else { half.mirrored() });
    }
    // The back of the shaft: stones above, bare earth below.
    let wall = many(17, |row| {
        many(7, |n| {
            let y = 0.05 - 0.23 * row as f32;
            let a = PI / 2.0 + (n as f32 + 0.5 + 0.5 * (row % 2) as f32 - 0.25) / 7.0 * PI;
            let k = 0.8 + 0.35 * odd(row as f32 * 7.0 + n as f32);
            let paint = if row < 9 { shade(STONE, 0.75 * k) } else { shade(rgb(0x7a5240), k) };
            block(vec3(0.50, 0.225, 0.22), paint).turn(ry(a)).at(a.sin() * 1.20, y, a.cos() * 1.20)
        })
    });
    earth = earth.and(wall).and(well(true, true).at(0.0, 0.22, -0.02));
    // The layer of shell beside the shaft, in bands.
    let beside = many(2, |side| {
        many(9, |n| {
            let x = 1.10 + 0.70 + 1.35 * n as f32;
            block(vec3(1.33, THICK, 0.5), shade(PLATE, [1.0, 0.88, 1.08][n % 3]))
                .and(block(vec3(1.33, 0.07, 0.52), shade(PLATE, 0.62)).at(0.0, 0.03, 0.0))
                .and(block(vec3(1.33, 0.05, 0.52), shade(PLATE, 0.72)).at(0.0, -0.10, 0.0))
                .at(if side == 0 { x } else { -x }, -DEEP - THICK / 2.0, -0.28)
        })
    });
    earth = earth.and(beside);
    // Pieces across the shaft: x from, x to, how far down each has sunk and its tilt.
    let floor = |pieces: &[(f32, f32, f32, f32)]| {
        pieces.iter().enumerate().fold(Clay::default(), |c, (n, (a, b, down, tilt))| {
            let (w, x) = (b - a, (a + b) / 2.0);
            let piece = block(vec3(w, THICK, 1.35), shade(PLATE, [1.06, 0.92, 1.0, 0.88][n % 4])).and(block(vec3(w * 0.98, 0.07, 1.37), shade(PLATE, 0.62)).at(0.0, 0.03, 0.0)).rough(0.025, n as u32 + 1);
            c.and(piece.turn(rz(*tilt)).at(x, -DEEP - THICK / 2.0 - down, -0.62))
        })
    };
    let bits = many(5, |n| ball(vec3(0.13, 0.08, 0.10), 0, shade(PLATE, [1.0, 0.8][n % 2])).at([-0.92, -0.70, 0.78, 0.95, 0.62][n], -DEEP + 0.05, [0.05, -0.15, 0.10, -0.25, -0.45][n]));
    let cracked = floor(&[(-1.16, -0.56, 0.0, 0.0), (-0.52, -0.02, 0.03, -0.05), (0.42, 0.72, 0.06, 0.10), (0.77, 1.16, 0.0, 0.0)]).and(bits.clone());
    let broken = floor(&[(-1.18, -0.86, 0.02, -0.06), (0.88, 1.18, 0.02, 0.08)]).and(bits);
    // Below it: old shell and moss on both sides, veins that run down to the heart.
    let inside = many(2, |side| {
        let s = if side == 0 { 1.0 } else { -1.0 };
        many(9, |n| {
            let y = -(n as f32) * 0.445 - 0.2;
            let bump = 0.25 * (n as f32 * TAU / 9.0 + side as f32 * 2.0).sin();
            let paint = [rgb(0x8f8078), rgb(0x6a5e70), rgb(0x7a7468)][(n + side) % 3];
            // Only the first of them is seen from near.
            many(7, |k| {
                let (far, first) = (k as f32, k == 0);
                let stone = ball(if first { vec3(0.95, 0.40, 0.55) } else { vec3(1.20, 0.46, 0.60) }, first as u32, shade(paint, 1.0 - 0.09 * far));
                let y = y + if first { 0.0 } else { 0.16 * (far * 1.9 + n as f32).sin() };
                stone.rough(0.05, (n * 7 + k) as u32).top(rgb(0x5f7a48), 0.70).at(s * (2.35 + bump + 1.60 * far), y, -0.45 + 0.10 * far.min(3.0))
            })
        })
        .and(tube(&[(vec3(s * 1.75, 0.0, 0.0), 0.06), (vec3(s * 1.95, -1.0, 0.05), 0.075), (vec3(s * 1.62, -2.2, 0.10), 0.07), (vec3(s * 1.85, -3.1, 0.05), 0.07), (vec3(s * 1.75, -4.0, 0.0), 0.06)], 5, glow(0xd83a48, 0.9)))
    })
    .and(many(4, |n| {
        let x = (n as f32 - 1.5) * 1.5;
        tube(&[(vec3(x, 0.2, -2.6), 0.55), (vec3(x + 0.3, -2.0, -2.8), 0.62), (vec3(x, -4.2, -2.6), 0.55)], 6, shade(rgb(0x4a3444), [1.0, 0.8][n % 2]))
    }));
    let (skin, coat) = (rgb(0xe8b088), rgb(0x5a8a68));
    let digger = lathe(&[(0.0, 0.26), (0.10, 0.28), (0.52, 0.21), (0.70, 0.14)], 8, coat)
        .and(lathe(&[(0.24, 0.265), (0.32, 0.25)], 8, INK))
        .and(ball(vec3(0.20, 0.20, 0.19), 1, skin).at(0.0, 0.88, 0.02))
        .and(eyes(0.08, 0.90, 0.195, 0.035))
        .and(ball(vec3(0.17, 0.11, 0.08), 1, rgb(0x8a5a3c)).at(0.0, 0.78, 0.15))
        // A leather cap.
        .and(lathe(&[(0.94, 0.25), (0.98, 0.24), (1.10, 0.16), (1.15, 0.0)], 8, rgb(0xb07a4c)));
    let pick = tube(&[(vec3(0.0, 0.0, 0.0), 0.035), (vec3(0.0, 1.0, 0.0), 0.035)], 5, WOOD).and(tube(&[(vec3(-0.36, 0.84, 0.0), 0.012), (vec3(-0.12, 0.98, 0.0), 0.06), (vec3(0.12, 0.98, 0.0), 0.06), (vec3(0.36, 0.84, 0.0), 0.012)], 4, rgb(0x6a7084)));
    let strand = rgb(0xe8cc8a);
    Under {
        earth,
        plate: [cracked, broken],
        inside,
        digger,
        pick,
        lamp: lamp_clay(LAMP),
        rope: lathe(&[(0.0, 1.0), (1.0, 1.0)], 6, strand),
        seat: hoop(0.34, 0.045, 0.045, 12, strand),
    }
}

// ---- all of it ----

pub struct Story {
    beasts: Beasts,
    /// The country in green, in winter, and in winter without the Titan.
    lands: [Clay; 3],
    titan: Titan,
    houses: [House; 3],
    folk: Vec<(Clay, Clay)>,
    well: [Clay; 2],
    /// Marks of the Titan's feet.
    print: Clay,
    under: Under,
    /// The place around the heart.
    chamber: Clay,
    /// A crack in the shell, close up, and a bird: its body and a wing.
    crack: Clay,
    bird: [Clay; 2],
    moon: Clay,
    old: memories::Old,
}

/// How strongly the ground jolts, from 1 to 0, at `t`.
fn jolt(t: f32, first: f32, every: f32) -> f32 {
    if t < first { 0.0 } else { (-((t - first) % every) * 3.2).exp() }
}

/// Two thumps of the heart, `every` seconds.
fn thump(t: f32, every: f32) -> f32 {
    let t = t.rem_euclid(every);
    let one = |a: f32, k: f32| if t < a { 0.0 } else { (-(t - a) * 6.0).exp() * k };
    one(0.0, 1.0).max(one(0.24, 0.65))
}

fn mood(sun: (u32, f32), sky: (u32, f32), low: (u32, f32), haze: (u32, f32), edge: u32) -> Mood {
    let v = |(hex, k): (u32, f32)| {
        let c = rgb(hex);
        vec4(c[0] * k, c[1] * k, c[2] * k, 0.0)
    };
    Mood { sun: v(sun), sky: v(sky), low: v(low), haze: v(haze), vein: v((edge, 1.0)), beat: Vec4::ZERO, focus: Vec4::W }
}

/// One shot while it is drawn.
struct Shot<'a> {
    s: &'a mut Stage,
    sparks: &'a mut Sparks,
    /// From the country to the picture.
    root: Affine3A,
    k: f32,
    view: View,
    aspect: f32,
    t: f32,
}

impl Shot<'_> {
    /// The winter sky over the well.
    fn daylight(&mut self) {
        self.sparks.quad(vec3(0.0, 11.0, -7.2), Vec3::X * 40.0, Vec3::Y * 10.9, Shape::Bar(3.7), cover(rgb(0x9aa8c8), 0.95));
    }

    /// Looks at `at` from a direction, so that `wide` by `high` units around it fit above the text.
    fn look(&mut self, to: Vec3, turn: f32, pitch: f32, wide: f32, high: f32) {
        let half = (crate::game::FOV / 2.0).tan();
        let far = (wide / self.aspect).max(high / 0.70) / (2.0 * half);
        let ahead = -vec3(turn.sin() * pitch.cos(), pitch.sin(), turn.cos() * pitch.cos());
        let right = ahead.cross(Vec3::Y).normalize();
        let up = right.cross(ahead);
        let at = to - up * 0.15 * 2.0 * half * far;
        self.view.at = at;
        self.view.eye = at - ahead * far;
        self.sparks.eye = self.view.eye;
        self.sparks.right = right;
        self.sparks.up = up;
        self.view.mood.focus = to.extend(1.0);
    }

    fn put(&mut self, clay: &Clay, place: Affine3A) {
        self.s.draw(clay, self.root * place, PLAIN);
    }

    /// A place in the picture.
    fn to(&self, p: Vec3) -> Vec3 {
        self.root.transform_point3(p)
    }

    fn glow(&mut self, p: Vec3, size: f32, paint: Paint, k: f32) {
        self.sparks.facing(p, size, Shape::Glow, light(paint, k));
    }

    /// Far behind the picture, `x` and `y` in half screens from its middle.
    fn sky(&self, x: f32, y: f32) -> (Vec3, f32) {
        const FAR: f32 = 150.0;
        let half = (crate::game::FOV / 2.0).tan() * FAR;
        let ahead = (self.view.at - self.view.eye).normalize();
        (self.view.eye + ahead * FAR + self.sparks.right * half * self.aspect * x + self.sparks.up * half * y, half)
    }

    /// Adds the light of a lamp to everything drawn since corner `from`.
    fn lit(&mut self, from: usize, p: Vec3, reach: f32, paint: Paint, k: f32) {
        for t in self.s.corners[from..].chunks_mut(3) {
            let way = p - t[0].at;
            let d = way.length();
            let near = (1.0 - d / reach).max(0.0);
            if near > 0.0 {
                let g = near * near * k * (0.25 + 0.75 * (way / d.max(0.01)).dot(t[0].normal).max(0.0));
                for c in t {
                    for i in 0..3 {
                        c.paint[i] *= 1.0 + g * paint[i];
                    }
                }
            }
        }
    }

    /// Smoke from a chimney, in units of the picture.
    fn smoke(&mut self, p: Vec3, k: f32, lean: f32, paint: Paint) {
        for n in 0..7 {
            let a = (self.t * 0.10 + n as f32 / 7.0 + odd(p.x)).fract();
            let q = p + vec3(lean * a * a * 2.2 + 0.10 * (a * 9.0 + p.x).sin(), a * 2.6, 0.0) * k;
            self.sparks.facing(q, k * (0.16 + 0.42 * a), Shape::Glow, cover(paint, 0.75 * (1.0 - a) * (a * 8.0).min(1.0)));
        }
    }

    fn snowfall(&mut self, count: usize, wide: f32, high: f32, deep: f32, size: f32, middle: Vec3) {
        for n in 0..count {
            let k = n as f32;
            let fall = self.t * (0.75 + 0.5 * odd(k + 0.3));
            let y = high - (odd(k) * high + fall).rem_euclid(high);
            let x = (odd(k + 0.7) - 0.5) * wide + 0.35 * (self.t * 0.9 + k).sin();
            let z = (odd(k + 0.9) - 0.5) * deep;
            self.sparks.facing(middle + vec3(x, y, z), size * (0.7 + 0.6 * odd(k + 0.1)), Shape::Bar(1.0), cover(SNOW, 0.9));
        }
    }

    fn stars(&mut self, count: usize, k: f32) {
        for n in 0..count {
            let a = n as f32;
            let (p, half) = self.sky(odd(a) * 2.2 - 1.1, 0.12 + odd(a + 0.4) * 0.95);
            let blink = 0.7 + 0.3 * (self.t * 1.7 + a * 2.4).sin();
            self.glow(p, half * (0.007 + 0.009 * odd(a + 0.8)), rgb(0xe0e8ff), 2.2 * k * blink);
        }
    }

    /// Birds that circle over a place.
    fn flock(&mut self, bird: &[Clay; 2], count: usize, middle: Vec3, wide: f32, k: f32) {
        for n in 0..count {
            let a = self.t * 0.35 + n as f32 * 2.1;
            let r = wide * (0.7 + 0.3 * odd(n as f32));
            let p = middle + vec3(a.cos() * r, 0.12 * wide * (a * 1.7 + n as f32).sin(), a.sin() * r * 0.7);
            fly(self.s, bird, bone(p, ry(-a) * rz(0.2)) * even(k), self.t * 9.0 + n as f32);
        }
    }
}

/// A bird that flies towards +z.
fn fly(s: &mut Stage, bird: &[Clay; 2], root: Affine3A, flap: f32) {
    s.draw(&bird[0], root, PLAIN);
    let up = 0.15 + 0.7 * flap.sin();
    s.draw(&bird[1], root * bone(vec3(0.08, 0.05, 0.0), rz(up)), PLAIN);
    s.draw(&bird[1], root * bone(vec3(-0.08, 0.05, 0.0), rz(-up) * ry(PI)), PLAIN);
}

/// How the Titan walks.
#[derive(Clone, Copy, Default)]
struct Stroll {
    /// Moss grows on it instead of snow.
    green: bool,
    open: f32,
    /// How deep the head hangs.
    nod: f32,
    /// How far it has lain down, from 0 to 1.
    sink: f32,
}

/// How the village and the Titan look in a shot.
#[derive(Clone, Copy)]
struct Look {
    season: Season,
    /// Its skin shows.
    bare: bool,
    /// Houses with broken roofs lie open by 0 to 1, or are mended with new boards.
    fallen: [f32; 2],
    mended: bool,
    /// Whether light burns in the windows.
    evening: bool,
    /// How far the eyes are open.
    open: f32,
    /// How many of the houses stand.
    built: f32,
}

impl Story {
    pub fn new() -> Self {
        let boot = lathe(&[(0.0, 0.66), (0.05, 0.60), (0.03, 0.55)], 14, rgb(0xd8dcea)).and(lathe(&[(0.0, 0.57), (0.045, 0.55)], 14, rgb(0x6a5a50)));
        let print = boot.and(many(3, |n| {
            lathe(&[(0.0, 0.17), (0.045, 0.14)], 7, rgb(0x6a5a50)).put(size(1.6, 1.0, 1.0)).turn(ry(0.45 - 0.45 * n as f32)).at(0.78, 0.0, 0.40 * n as f32 - 0.40)
        }));
        let floor = lathe(&[(-0.4, 16.0), (0.0, 15.0)], 40, PLAIN).and(country(|_, _| PLAIN, |x, z| 0.06 + 0.05 * ((x * 1.7).sin() + (z * 1.9).cos())).at(-2.5, 0.0, -1.5));
        let floor = painted(floor, |p, _, _| shade([rgb(0x68384a), rgb(0x57344a), rgb(0x7a3c50)][(odd((p.x * 1.1).floor() + (p.z * 1.3).floor() * 9.0) * 3.0) as usize % 3], 0.95 + 0.1 * odd(p.x)));
        let walls = many(11, |n| {
            let a = (n as f32 / 10.0 - 0.5) * 3.4 + PI;
            let r = 8.6 + 0.5 * (n % 2) as f32;
            let foot = vec3(a.sin() * r, 0.0, a.cos() * r);
            tube(&[(foot, 1.35), (foot * 0.96 + Vec3::Y * 2.6, 0.85), (foot * 0.86 + Vec3::Y * 5.4, 0.75), (foot * 0.60 + Vec3::Y * 8.5, 0.9)], 7, [rgb(0x96404e), rgb(0x7a3048)][n % 2])
        });
        let blue = rgb(0x4a78c0);
        let body = ball(vec3(0.12, 0.11, 0.22), 1, blue)
            .and(ball(vec3(0.115, 0.11, 0.115), 1, shade(blue, 1.15)).at(0.0, 0.07, 0.19))
            .and(ball(vec3(0.10, 0.08, 0.17), 1, rgb(0xf4c888)).at(0.0, -0.045, 0.04))
            .and(lathe(&[(0.0, 0.035), (0.11, 0.0)], 4, rgb(0xf0a030)).turn(rx(PI / 2.0)).at(0.0, 0.06, 0.28))
            .and(ball(Vec3::splat(0.022), 0, INK).at(0.075, 0.10, 0.265).both())
            .and(sheet(&[vec3(0.0, 0.0, -0.15), vec3(0.09, 0.03, -0.42), vec3(-0.09, 0.03, -0.42)], shade(blue, 0.8)));
        let wing = sheet(&[Vec3::ZERO.with_z(0.09), vec3(0.24, 0.02, 0.10), vec3(0.46, 0.0, -0.06), vec3(0.20, 0.0, -0.12), vec3(0.0, 0.0, -0.10)], shade(blue, 0.85));
        // The shell close up: a wide crack between two plates.
        let moss = rgb(0x7aa84c);
        let plates = many(30, |n| {
            let (x, z) = ((n % 5) as f32 - 2.0, (n / 5) as f32 - 4.0);
            let side = if x < 0.0 || (x == 0.0 && z < 0.0) { -1.0 } else { 1.0 };
            let big = [1.0, 0.84, 1.1][(n * 2) % 3];
            lathe(&[(-0.6, 2.3 * big), (0.05, 2.1 * big), (0.34, 1.7 * big), (0.42, 1.2 * big), (0.50, 0.0)], 9, shade(PLATE, [0.92, 1.05, 0.85][n % 3]))
                .rough(0.07, n as u32 + 3)
                .turn(rz(-0.08 * x) * rx(0.07 * z))
                .at(side * (2.75 * x.abs() + if x == 0.0 { 2.7 } else { 0.35 }), -0.15 - 0.20 * x.abs() - 0.12 * z * z, z * 3.4 - 0.4)
        });
        let grass = many(46, |n| {
            let a = odd(n as f32) * 9.0 - 4.5;
            let z = odd(n as f32 + 0.5) * 7.0 - 4.2;
            let c = [moss, rgb(0x9cc45a), rgb(0x5f8a48)][n % 3];
            let tuft = many(3, |k| leaf(0.42, 0.12, 0.10, c).turn(rx(-1.1)).turn(ry(k as f32 * 2.1 + a)));
            let flower = if n % 4 == 0 { ball(vec3(0.09, 0.07, 0.09), 0, [rgb(0xfff4e0), rgb(0xf4b0d0), rgb(0xffe060)][n % 3]).at(0.0, 0.42, 0.0) } else { Clay::default() };
            tuft.and(flower).at(a + 0.75 * a.signum(), 0.26 - 0.05 * a.abs(), z)
        });
        let crack = painted(plates, |p, n, c| if n.y > 0.75 && odd(p.x * 2.0 + p.z) > 0.45 { shade(moss, 0.9 + 0.2 * odd(p.z)) } else { c }).and(grass).and(ball(vec3(26.0, 12.0, 24.0), 3, rgb(0x3a2c34)).at(0.0, -12.55, -0.4));
        Story {
            beasts: Beasts::default(),
            lands: [country(|p, _| meadow(p), |x, z| land(x, z, false)), country(snowy, |x, z| land(x, z, false)), country(snowy, |x, z| land(x, z, true)).and(hollow())],
            titan: titan(),
            houses: [0, 1, 2].map(house),
            folk: (0..5).map(|n| (villager(n), arm_of(n))).collect(),
            well: [well(false, false), well(false, true)],
            old: memories::Old::new(&print),
            print,
            under: under(),
            chamber: floor.and(walls),
            crack,
            bird: [body, wing],
            moon: ball(Vec3::ONE, 2, glow(0xf4f0e0, 1.0)),
        }
    }

    pub const fn shots(tale: Tale) -> usize {
        match tale {
            Tale::Stopped => 4,
            Tale::Sang => 5,
            Tale::Opening => 6,
            Tale::Memory => sim::events::MEMORIES.len(),
        }
    }

    /// Draws one moment. `t` is in seconds since the shot began, `aspect` the width divided by the height, and `hero`
    /// the kind, form and look of who climbs down.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, stage: &mut Stage, sparks: &mut Sparks, dice: &mut Dice, models: &Models, props: &Props, hero: (Kind, u8, u8), tale: Tale, shot: usize, t: f32, aspect: f32) -> View {
        let view = View { eye: Vec3::Z, at: Vec3::ZERO, mood: mood((0, 0.0), (0, 0.0), (0, 0.0), (0, 0.0), 0), lamps: vec![], shake: 0.0 };
        let mut c = Shot { s: stage, sparks, root: Affine3A::IDENTITY, k: 1.0, view, aspect, t };
        match (tale, shot.min(Self::shots(tale) - 1)) {
            (Tale::Opening, 0) => self.hill(&mut c),
            (Tale::Opening, 1) => self.winter(&mut c, dice),
            (Tale::Opening, 2) => self.digger(&mut c),
            (Tale::Opening, 3) => self.wakes(&mut c),
            (Tale::Opening, 4) => self.asked(&mut c, models, hero),
            (Tale::Opening, _) => self.descent(&mut c, models, hero),
            (Tale::Stopped, 0) => self.dusk(&mut c),
            (Tale::Stopped, 1) => self.home(&mut c, models, props, hero),
            (Tale::Stopped, 2) => self.nest(&mut c, props),
            (Tale::Stopped, _) => self.only_a_hill(&mut c),
            (Tale::Sang, 0) => self.sings(&mut c, models, hero, false),
            (Tale::Sang, 1) => self.sings(&mut c, models, hero, true),
            (Tale::Sang, 2) => self.walks(&mut c, false),
            (Tale::Sang, 3) => self.valley(&mut c),
            (Tale::Sang, _) => self.hush(&mut c, props),
            (Tale::Memory, n) => self.memory(&mut c, models, props, hero, n),
        }
        c.view
    }

    /// Moves the country so that `middle` is the origin, `k` times as big.
    fn frame(c: &mut Shot, middle: Vec3, k: f32) {
        c.root = Affine3A::from_scale(Vec3::splat(k)) * Affine3A::from_translation(-middle);
        c.k = k;
    }

    fn village(&self, c: &mut Shot, look: Look, gone: bool) {
        let snow = look.season == Season::Winter;
        for (n, (x, z, turn, kind)) in VILLAGE.into_iter().enumerate() {
            let h = &self.houses[kind];
            let up = ease(look.built - n as f32);
            if up <= 0.0 {
                continue;
            }
            let root = bone(vec3(x, land(x, z, gone), z), ry(turn)) * even(HOUSE) * size(1.0, up, 1.0);
            c.put(&h.walls, root);
            let dark = [0.10, 0.10, 0.16, if look.evening { 0.0 } else { 1.0 }];
            c.s.draw(&h.panes, c.root * root, dark);
            let (w, wall, ridge, _) = SIZES[kind];
            let slope = (ridge + 0.02 - wall).atan2(w + 0.10);
            let broken = FALLEN.iter().position(|f| *f == n);
            let k = broken.map_or(0.0, |b| look.fallen[b]);
            let roof = &h.roof[if broken.is_some() && look.mended { 2 } else { snow as usize }];
            c.put(&h.gables, root * at(0.0, wall, 0.0) * size(1.0, 1.0 - 0.72 * k.min(1.0), 1.0));
            for side in [0.0, PI] {
                // A broken half swings in around its low edge.
                let place = Affine3A::from_quat(ry(side)) * bone(vec3(-w - 0.10, wall - 0.06, 0.0), rz(slope - k * (slope + 0.50 + 0.08 * side)));
                // It has to fit between the walls.
                c.put(roof, root * place * size(1.0, 1.0, 1.0 - 0.26 * k.min(1.0)));
            }
        }
        if gone || look.built < 10.0 {
            return;
        }
        let (x, z) = WELL;
        c.put(&self.well[snow as usize], bone(vec3(x, dome(x, z).0 + 0.02, z), ry(0.5)) * even(0.17));
    }

    fn chimneys(&self, c: &mut Shot, houses: &[usize], paint: Paint, lean: f32) {
        for n in houses {
            let (x, z, turn, kind) = VILLAGE[*n];
            let (w, _, ridge, d) = SIZES[kind];
            let top = ry(turn) * vec3(w * 0.55, ridge + 0.25, -d * 0.175) * HOUSE;
            let p = c.to(vec3(x, land(x, z, false), z) + top);
            let k = c.k * HOUSE;
            c.smoke(p, k, lean, paint);
        }
    }

    /// A villager on the ground at a place of the country. `arms` are raised from 0 to 1.
    fn person(&self, c: &mut Shot, n: usize, p: Vec3, turn: f32, hop: f32, arms: f32) {
        let root = bone(p + Vec3::Y * hop * HOUSE, ry(turn)) * even(HOUSE);
        let (body, arm) = &self.folk[n % self.folk.len()];
        c.put(body, root);
        for side in [1.0f32, -1.0] {
            c.put(arm, root * bone(vec3(side * 0.085, 0.28, 0.0), rz(side * (0.35 + 2.3 * arms + 0.15 * (c.t * 5.0 + n as f32).sin() * arms))));
        }
    }

    /// The Titan as it lies, with the country around it.
    fn lying(&self, c: &mut Shot, look: Look, breath: f32) {
        let season = look.season as usize;
        let skin = if look.bare { 2 } else { season };
        c.put(&self.lands[season], Affine3A::IDENTITY);
        let t = &self.titan;
        c.put(&t.shell[season], size(1.0, 1.0 + 0.012 * breath, 1.0));
        c.put(&t.neck[skin], span(vec3(2.7, 0.62, 0.0), HEAD - Vec3::X * 0.35, 1.0));
        c.put(&t.tail[skin], Affine3A::IDENTITY);
        for (x, z, turn) in [(2.15, 2.30, -0.45), (2.15, -2.30, 0.45), (-2.25, 2.10, -2.5), (-2.25, -2.10, 2.5)] {
            c.put(&t.knee[skin], bone(vec3(x, 0.24, z), ry(turn)));
        }
        self.head(c, skin, at(HEAD.x, HEAD.y + 0.02 * breath, HEAD.z), look.open, look.bare);
    }

    fn head(&self, c: &mut Shot, skin: usize, place: Affine3A, open: f32, bare: bool) {
        let t = &self.titan;
        c.put(&t.head[skin], place);
        for side in [1.0f32, -1.0] {
            // An eye looks to its side and a little ahead.
            let socket = place * bone(vec3(0.44, 0.17, side * 0.60), ry(if side > 0.0 { 0.35 } else { PI - 0.35 }));
            if open > 0.01 {
                c.put(&t.eye, socket);
            }
            if !bare {
                continue;
            }
            let [up, low] = &t.lids;
            c.put(up, socket * Affine3A::from_quat(rx(-1.15 * open)));
            c.put(low, socket * Affine3A::from_quat(rx(0.55 * open)));
        }
    }

    const WHOLE: Look = Look { season: Season::Green, bare: false, fallen: [0.0; 2], mended: false, evening: true, open: 0.0, built: 10.0 };

    // ---- the opening ----

    fn hill(&self, c: &mut Shot) {
        c.view.mood = mood((0xffcf9c, 1.45), (0x8c9cd8, 0.50), (0x6a5070, 0.45), (0xeeaa88, 0.85), 0xffb070);
        Self::frame(c, vec3(2.5, 0.6, 1.5), 1.0);
        let near = 1.0 - 0.05 * ease(c.t / 12.0);
        c.look(vec3(0.0, 0.3, 0.0), 0.42 + 0.012 * c.t, 0.27, 8.6 * near, 6.9 * near);
        self.sunset(c, rgb(0xffc070), rgb(0x7a78b8));
        self.lying(c, Self::WHOLE, 0.0);
        self.village(c, Self::WHOLE, false);
        self.wood(c, false);
        self.chimneys(c, &[0, 3, 4, 6, 8], rgb(0xfff0e4), 0.5);
        c.flock(&self.bird, 4, vec3(-1.0, 3.2, 0.0), 2.0, 0.55);
    }

    /// A low sun and a darker sky above.
    fn sunset(&self, c: &mut Shot, sun: Paint, high: Paint) {
        let (p, half) = c.sky(0.0, 1.25);
        let (right, up) = (c.sparks.right * half * (c.aspect + 1.0) * 1.6, c.sparks.up * half * 1.1);
        c.sparks.quad(p, right, up, Shape::Glow, cover(high, 0.9));
        let (p, half) = c.sky(-0.55, 0.62);
        c.glow(p, half * 0.75, sun, 0.55);
        c.glow(p, half * 0.16, rgb(0xfff0c8), 1.6);
    }

    /// Trees around the place, away from everything else.
    fn wood(&self, c: &mut Shot, snow: bool) {
        let trees = [tree(true, snow), tree(false, snow)];
        for n in 0..34 {
            let k = n as f32;
            let (a, r) = (k * 2.399_963, 5.6 + 5.0 * odd(k));
            let (x, z) = (2.5 + a.cos() * r, 1.5 + a.sin() * r * 0.9);
            if (z > 0.8 && x < 9.0 && x > 2.0 && z < 9.0) || z > 7.0 {
                continue;
            }
            c.put(&trees[(n % 3 == 0) as usize], bone(vec3(x, land(x, z, false) - 0.02, z), ry(k)) * even(0.45 + 0.35 * odd(k + 0.2)));
        }
    }

    fn winter(&self, c: &mut Shot, dice: &mut Dice) {
        c.view.mood = mood((0xe4eaff, 0.85), (0x9cb2e0, 0.55), (0x5a5a80, 0.50), (0x9aa6c0, 0.85), 0xc8d8ff);
        let (x, z, ..) = VILLAGE[FALLEN[0]];
        let k = 1.0 / HOUSE * 1.5;
        Self::frame(c, vec3(x + 0.10, land(x, z, false), z + 0.20), k);
        // The first roof falls at the first jolt, the second one behind it later.
        let (first, every) = (0.7, 3.1);
        let j = jolt(c.t, first, every);
        let fall = |from: f32| {
            let k = ((c.t - from) * 1.9).clamp(0.0, 1.0);
            // It bounces a little.
            k * k + 0.10 * (k * PI).sin() * k
        };
        let look = Look { season: Season::Winter, fallen: [fall(first + 0.05), fall(first + every + 0.05)], ..Self::WHOLE };
        c.view.shake = j;
        c.look(vec3(0.0, 0.85, 0.0), 0.30 - 0.01 * c.t, 0.50, 5.6, 5.4);
        self.lying(c, look, 0.0);
        // Everything hops at a jolt.
        let hop = 0.05 * j * (c.t * 40.0).sin().abs();
        let root = c.root;
        c.root = root * at(0.0, hop * 0.3, 0.0);
        self.village(c, look, false);
        c.root = root;
        self.chimneys(c, &[3, 5, 8], rgb(0xe4e8f0), 0.8);
        // People run into the street.
        for n in 0..6 {
            let a = n as f32;
            let run = (c.t * 0.16 + odd(a) * 0.9).min(1.0);
            let from = vec2(x + [-0.30, 0.30, 0.52, 0.02, 0.70, -0.52][n], z + [0.40, 0.34, 0.50, 0.38, 0.62, 0.50][n]);
            let to = vec2(x + [-0.46, 0.14, 0.40, -0.22, 0.62, -0.38][n], z + [0.62, 0.52, 0.66, 0.74, 0.80, 0.78][n]);
            let p = from.lerp(to, ease(run));
            let moving = run < 0.98;
            let step = if moving { (c.t * 9.0 + a * 2.0).sin().abs() * 0.06 } else { 0.0 };
            let way = to - from;
            // They stop and look back at the roof.
            let turn = if moving { way.x.atan2(way.y) } else { (x - p.x).atan2(z - p.y) };
            self.person(c, n, vec3(p.x, land(p.x, p.y, false), p.y), turn, step + hop * 2.0, (0.35 + 0.65 * j).min(1.0) * if n % 2 == 0 { 1.0 } else { 0.3 });
        }
        for (n, k) in look.fallen.into_iter().enumerate() {
            let (hx, hz, ..) = VILLAGE[FALLEN[n]];
            let p = c.to(vec3(hx, land(hx, hz, false), hz)) + Vec3::Y * 1.3;
            // A cloud of dust and snow that settles.
            let since = c.t - first - 0.05 - every * n as f32;
            if since > 0.25 && since < 4.5 {
                let a = (since - 0.25) / 4.25;
                for m in 0..9 {
                    let b = m as f32 * 0.7;
                    let q = p + vec3(b.cos() * (0.5 + 1.6 * a.sqrt()), 0.25 + 0.9 * a.sqrt() * odd(b), b.sin() * (0.4 + 1.2 * a.sqrt()));
                    c.sparks.facing(q, 0.5 + 0.9 * a.sqrt(), Shape::Glow, cover(rgb(0xd8d0d4), 0.75 * (1.0 - a).powi(2)));
                }
            }
            if k > 0.0 && k < 1.0 && dice.unit() < 0.7 {
                let v = (dice.flat() + Vec3::Y * 1.4) * dice.range(0.8, 2.0);
                c.sparks.mote(p, v, 0.8, 0.10, cover(rgb(0xb8503a), 1.0), 6.0, Shape::Petal);
            }
        }
        c.snowfall(130, 12.0, 8.0, 10.0, 0.035, Vec3::ZERO);
    }

    fn digger(&self, c: &mut Shot) {
        c.view.mood = mood((0xffe8d0, 0.75), (0x7a7ca8, 0.40), (0x5a3048, 0.45), (0x2a1420, 0.9), 0xffa070);
        c.look(vec3(0.0, -2.75, 0.0), 0.10 * (c.t * 0.12).sin(), 0.14, 4.9, 7.6);
        let beat = thump(c.t + 0.1, 1.5);
        let from = c.s.corners.len();
        let u = &self.under;
        c.daylight();
        c.put(&u.earth, Affine3A::IDENTITY);
        c.put(&u.plate[0], Affine3A::IDENTITY);
        self.depths(c, -DEEP - THICK, -DEEP - 9.0);
        let red = rgb(0xff3a28);
        // It beats under the shell.
        let low = vec3(0.1, -DEEP - 2.3, -0.9);
        c.lit(from, low, 4.6, red, 9.0 + 16.0 * beat);
        // He holds his lamp over the hole and looks down.
        let man = c.s.corners.len();
        let sway = (c.t * 1.3).sin();
        let start = beat * 0.05;
        let root = bone(vec3(-0.70, -DEEP + 0.01, -0.45), ry(1.05)) * even(0.92);
        let lean = root * bone(vec3(0.0, 0.0, -start), rx(0.20 + 0.02 * sway));
        c.put(&u.digger, lean);
        let (shoulder, hand) = (vec3(0.17, 0.60, 0.05), vec3(0.20, 0.62, 0.52));
        for (a, b) in [(shoulder, hand), (vec3(-0.17, 0.60, 0.05), vec3(-0.34, 0.36, 0.14))] {
            c.put(&self.folk[3].1, lean * span(b, a, 1.7) * at(0.0, 0.95, 0.0) * size(1.0, 5.0, 1.0));
        }
        let lamp = root * bone(hand + vec3(0.0, 0.02, 0.10), rz(0.10 * sway));
        c.put(&u.lamp, lamp * even(0.75));
        c.put(&u.pick, bone(vec3(0.92, -DEEP + 0.02, -0.85), rz(-0.10) * ry(0.5)));
        let shine = c.to(lamp.transform_point3(vec3(0.0, -0.22, 0.0)));
        c.lit(from, shine + Vec3::Z * 0.25, 3.0, rgb(0xffc070), 5.0);
        c.lit(man, low + Vec3::Y * 1.6, 3.5, red, 5.0 * beat);
        c.glow(shine, 0.95, rgb(0xffc060), 0.55 + 0.05 * sway);
        c.glow(low, 3.4, red, 0.35 + 0.75 * beat);
        // Light comes up through the hole.
        let up = vec3(0.20, -DEEP + 0.75, -0.55);
        c.sparks.quad(up, Vec3::X * 0.5, Vec3::Y * 1.7, Shape::Glow, light(red, 0.35 + 0.8 * beat));
        // The rope he came down on.
        c.put(&u.rope, span(vec3(-0.30, -DEEP + 0.05, -0.80), vec3(-0.05, 1.5, -0.10), 0.035));
        // Dust falls at each beat.
        for n in 0..8 {
            let k = (c.t / 1.5 + odd(n as f32)).fract();
            let p = vec3(odd(n as f32 + 0.3) * 2.0 - 1.0, -0.8 - 2.6 * k, -0.3);
            c.sparks.facing(p, 0.022, Shape::Bar(1.0), cover(rgb(0xc09a78), 0.8 * (1.0 - k)));
        }
        c.view.shake = 0.12 * beat;
    }

    /// The inside of the Titan between two heights.
    fn depths(&self, c: &mut Shot, top: f32, bottom: f32) {
        // Always the same pieces at the same height.
        let first = ((-top - DEEP - THICK) / 4.0).floor().max(0.0) as i32;
        let mut n = first;
        while -DEEP - THICK - 4.0 * n as f32 > bottom {
            let y = -DEEP - THICK - 4.0 * n as f32;
            c.put(&self.under.inside, at(0.0, y, 0.0));
            n += 1;
        }
    }

    fn wakes(&self, c: &mut Shot) {
        c.view.mood = mood((0xf4ecff, 1.05), (0xa0b4e0, 0.52), (0x50507a, 0.50), (0x8c98b8, 0.75), 0xd0dcff);
        Self::frame(c, vec3(2.0, 0.7, 0.6), 1.0);
        let near = 1.0 - 0.10 * ease(c.t / 9.0);
        c.look(vec3(0.3, 0.2, 0.3), 0.72 - 0.006 * c.t, 0.34, 8.2 * near, 6.0 * near);
        // The lid lifts, sinks and lifts again.
        let open = 0.12 + 0.50 * ease((c.t - 0.6) / 2.2) - 0.18 * (c.t * 0.9).sin().max(0.0) * ease((c.t - 3.0) / 2.0);
        let j = jolt(c.t, 0.9, 3.4);
        let look = Look { season: Season::Winter, bare: true, fallen: [1.0; 2], open, ..Self::WHOLE };
        let from = c.s.corners.len();
        let root = c.root;
        c.root = root * at(0.0, 0.012 * j * (c.t * 45.0).sin(), 0.0);
        self.lying(c, look, 0.5 + 0.5 * (c.t * 1.1).sin());
        c.root = root;
        self.village(c, look, false);
        self.wood(c, true);
        self.chimneys(c, &[3, 5, 8], rgb(0xe4e8f0), 0.8);
        let eye = c.to(HEAD + vec3(0.52, 0.20, 0.82));
        c.lit(from, eye + vec3(0.15, 0.1, 0.35), 1.7, rgb(0xffb040), 3.0 * open);
        c.glow(eye, 1.0, rgb(0xffa830), 0.75 * open);
        // Snow slides off the edge of the shell.
        for n in 0..26 {
            let k = (c.t * 0.45 + odd(n as f32)).fract();
            let a = odd(n as f32 + 0.5) * 2.2 - 0.5;
            let (x, z) = (a.cos() * LONG * (0.96 + 0.08 * k), a.sin() * WIDE * (0.96 + 0.08 * k));
            let p = c.to(vec3(x, 0.95 * (1.0 - k * k) + 0.1, z));
            c.sparks.facing(p, 0.10 + 0.12 * k, Shape::Glow, cover(SNOW, 0.8 * (1.0 - k)));
        }
        c.snowfall(90, 13.0, 9.0, 12.0, 0.028, vec3(0.0, -0.5, 0.0));
        c.view.shake = 0.45 * j;
    }

    fn descent(&self, c: &mut Shot, models: &Models, hero: (Kind, u8, u8)) {
        c.view.mood = mood((0xffe8d0, 0.75), (0x7a7ca8, 0.40), (0x5a3048, 0.45), (0x240c16, 0.9), 0xffa070);
        // Hand under hand: a little faster and slower.
        let y = -1.35 - 0.52 * c.t - 0.05 * (c.t * 3.2).sin();
        let turn = 0.16 * (c.t * 0.35).sin();
        let ahead = 0.55 * ease(c.t / 3.0);
        c.look(vec3(0.0, y - 0.30 - ahead, 0.0), turn, 0.16, 4.7, 6.6);
        c.view.mood.focus = vec4(0.0, 0.0, 0.0, 1.0);
        let beat = thump(c.t, 1.4);
        let from = c.s.corners.len();
        let u = &self.under;
        if y > -DEEP - 9.0 {
            c.daylight();
            c.put(&u.earth, Affine3A::IDENTITY);
            c.put(&u.plate[1], Affine3A::IDENTITY);
        }
        self.depths(c, y + 7.0, y - 11.0);
        let red = rgb(0xff3a28);
        let low = vec3(0.0, y - 5.4, -0.6);
        c.lit(from, low, 6.5, red, 8.0 + 14.0 * beat);
        let body = c.s.corners.len();
        let swing = 0.07 * (c.t * 1.1).sin();
        let root = bone(vec3(swing, y, 0.0), rz(-swing * 0.6));
        let scale = 0.62;
        let pose = Pose { time: c.t, steps: c.t * 0.9, speed: 0.35, ..default() };
        models.hero_in(c.s, hero.0, hero.1, hero.2, root * Affine3A::from_quat(ry(0.35 + 0.12 * (c.t * 0.8).sin())) * even(scale), pose, PLAIN);
        // The rope runs behind the back into a loop to sit in.
        let grip = root.transform_point3(vec3(0.0, 0.55, -0.34));
        c.put(&u.rope, span(grip, vec3(0.0, (y + 12.0).max(1.55), -0.20), 0.035));
        c.put(&u.rope, span(root.transform_point3(vec3(0.0, 0.10, -0.36)), grip, 0.035));
        c.put(&u.seat, root * bone(vec3(0.0, 0.30, 0.02), rx(0.25)) * size(0.98, 1.0, 0.90));
        let lamp = root * bone(vec3(0.58, 0.12, 0.30), rz(0.18 * (c.t * 1.7).sin()));
        c.put(&u.rope, span(root.transform_point3(vec3(0.34, 0.30, 0.18)), lamp.translation.into(), 0.02));
        c.put(&u.lamp, lamp * even(0.62));
        let shine = lamp.transform_point3(vec3(0.0, -0.18, 0.0));
        c.lit(from, shine + Vec3::Z * 0.2, 3.3, rgb(0xffc070), 4.0);
        c.lit(body, vec3(0.5, y + 0.5, 1.6), 3.0, rgb(0xffd8a8), 2.0);
        c.glow(shine, 1.0, rgb(0xffc060), 0.55);
        c.glow(low, 4.6, red, 0.45 + 0.75 * beat);
        // Sparks of the heart's warmth rise past.
        for n in 0..22 {
            let k = n as f32;
            let p = vec3(odd(k) * 5.0 - 2.5, y - 5.0 + (odd(k + 0.4) * 9.0 + c.t * 0.5).rem_euclid(9.0), odd(k + 0.7) - 0.8);
            if p.y < -DEEP - THICK {
                c.glow(p, 0.06, rgb(0xff8050), 1.4 * (0.5 + 0.5 * (c.t * 2.0 + k).sin()));
            }
        }
        c.view.shake = 0.08 * beat;
    }

    // ---- the heart was stopped ----

    const LATER: Look = Look { season: Season::Winter, mended: true, ..Self::WHOLE };

    fn dusk(&self, c: &mut Shot) {
        c.view.mood = mood((0xffa090, 0.75), (0x7480c8, 0.60), (0x4a4478, 0.55), (0x5a4c7c, 0.85), 0xc8a0e0);
        Self::frame(c, vec3(2.6, 0.6, 1.7), 1.0);
        c.look(vec3(0.0, 0.2, 0.0), 0.50 + 0.008 * c.t, 0.28, 8.6, 6.9);
        self.sunset(c, rgb(0xff9070), rgb(0x34386c));
        c.stars(26, 0.6);
        self.lying(c, Self::LATER, 0.0);
        self.village(c, Self::LATER, false);
        self.wood(c, true);
        self.chimneys(c, &[0, 1, 3, 4, 5, 6, 8], rgb(0xb8b0d0), 0.05);
        self.windows(c, 0.55);
    }

    /// Light from the windows on the snow in front of the houses.
    fn windows(&self, c: &mut Shot, k: f32) {
        for (x, z, turn, kind) in VILLAGE {
            let (w, wall, _, d) = SIZES[kind];
            let p = c.to(vec3(x, land(x, z, false), z) + ry(turn) * vec3(w * 0.45, wall * 0.5, d * 0.5 + 0.12) * HOUSE);
            c.glow(p, 0.62 * c.k * HOUSE, rgb(0xffb850), k);
        }
    }

    /// The way from the well down to the village.
    fn way(k: f32) -> Vec3 {
        let points = [vec2(0.95, 0.95), vec2(1.75, 1.15), vec2(2.62, 1.12), vec2(3.35, 1.62), vec2(4.10, 2.20), vec2(4.72, 2.45), vec2(4.74, 3.20)];
        let f = k.clamp(0.0, 0.999) * (points.len() - 1) as f32;
        let (i, f) = (f as usize, f.fract());
        let p = points[i].lerp(points[i + 1], f);
        p.extend(0.0).xzy().with_y(dome(p.x, p.y).0.max(land(p.x, p.y, false)) + 0.01)
    }

    fn home(&self, c: &mut Shot, models: &Models, props: &Props, hero: (Kind, u8, u8)) {
        c.view.mood = mood((0xffb880, 1.45), (0x8c98d8, 0.55), (0x5a4a78, 0.50), (0xd89a90, 0.80), 0xffc090);
        const K: f32 = 3.2;
        let gone = 0.30 + 0.034 * c.t.min(18.0);
        let part = |back: f32| gone - back;
        let near = Self::way(part(0.10));
        Self::frame(c, vec3(3.35, 0.35, 1.95).lerp(near, 0.35), K);
        c.look(vec3(0.0, 0.15, 0.0), 0.62, 0.42, 6.6, 7.8);
        self.sunset(c, rgb(0xffb060), rgb(0x8078b0));
        self.lying(c, Self::LATER, 0.0);
        self.village(c, Self::LATER, false);
        self.chimneys(c, &[0, 1, 2, 5], rgb(0xf4dcd4), 0.2);
        let walk = |k: f32| {
            let (p, q) = (Self::way(k), Self::way(k + 0.02));
            let d = q - p;
            bone(p, ry(d.x.atan2(d.z)))
        };
        let folk = even(HOUSE * FOLK);
        let steps = c.t * 1.9;
        let pose = Pose { time: c.t, steps, speed: 0.75, ..default() };
        models.hero_in(c.s, hero.0, hero.1, hero.2, c.root * walk(part(0.0)) * folk * even(1.12), pose, PLAIN);
        props.bearer(c.s, c.root * walk(part(0.125)) * folk * even(1.45), c.t, steps, 0.0);
        props.climber(c.s, c.root * walk(part(0.225)) * folk * even(1.45), c.t, steps);
        let lamp = c.to(walk(part(0.125)).transform_point3(vec3(0.05, 0.20, 0.07)));
        c.glow(lamp, 0.55, rgb(0xffc060), 0.5);
        // People stand in their doorways, wave and count.
        for (n, house) in [1usize, 0, 2, 4, 3].into_iter().enumerate() {
            let (x, z, turn, kind) = VILLAGE[house];
            let (w, _, _, d) = SIZES[kind];
            let door = ry(turn) * vec3(-w * 0.42, 0.0, d * 0.5 + 0.10) * HOUSE;
            let wave = if n % 2 == 0 { 0.6 + 0.4 * (c.t * 1.3 + n as f32).sin().max(0.0) } else { 0.0 };
            let p = vec3(x, land(x, z, false), z) + door;
            let to = near - p;
            self.person(c, n, p, to.x.atan2(to.z).clamp(-1.9, 1.9), 0.0, wave);
        }
        self.windows(c, 0.25);
    }

    fn nest(&self, c: &mut Shot, props: &Props) {
        c.view.mood = mood((0xfff0d0, 1.55), (0x98c4e8, 0.52), (0x5a6a50, 0.50), (0xa8d0e4, 0.85), 0xfff0c0);
        c.look(vec3(0.0, 0.45, 0.0), 0.10 * (c.t * 0.2).sin(), 0.62, 4.9, 4.4);
        c.put(&self.crack, Affine3A::IDENTITY);
        props.shrine(c.s, at(0.0, -0.22, 0.25) * even(0.95), c.t, 1);
        // One bird sits, the other comes and goes.
        let look = (c.t * 1.4).sin();
        let rest = bone(vec3(-0.62, 0.38, 0.15), ry(1.0 + 0.4 * look)) * even(1.25);
        c.put(&self.bird[0], rest);
        for s in [1.0f32, -1.0] {
            c.put(&self.bird[1], rest * bone(vec3(s * 0.08, 0.04, 0.0), ry(if s > 0.0 { 1.0 } else { PI - 1.0 }) * rz(-0.35 * s)) * size(0.7, 1.0, 1.0));
        }
        let a = c.t * 0.8 + 0.6;
        let p = vec3(0.35 + a.cos() * 1.35, 1.35 + 0.25 * (a * 2.0).sin(), a.sin() * 1.0 - 0.1);
        fly(c.s, &self.bird, bone(p, ry(-a) * rz(0.35)) * even(1.25), c.t * 13.0);
        // Seeds drift through the light.
        for n in 0..18 {
            let k = n as f32;
            let x = (odd(k) * 8.0 + c.t * 0.25).rem_euclid(8.0) - 4.0;
            c.glow(vec3(x, 0.6 + 2.0 * odd(k + 0.3) + 0.15 * (c.t + k).sin(), 2.0 - 4.0 * odd(k + 0.6)), 0.05, rgb(0xfff4d0), 0.9);
        }
    }

    fn only_a_hill(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0d0, 1.55), (0x90bcec, 0.55), (0x5a6a58, 0.50), (0x9cc8e8, 0.90), 0xfff0c8);
        Self::frame(c, vec3(1.6, 0.6, 1.2), 0.86);
        c.look(vec3(0.0, 0.5, 0.0), 0.36 + 0.010 * c.t, 0.34, 9.8, 6.4);
        let look = Look { evening: false, mended: true, ..Self::WHOLE };
        self.lying(c, look, 0.0);
        self.village(c, look, false);
        self.wood(c, false);
        self.chimneys(c, &[1, 4, 6], rgb(0xffffff), 0.4);
        c.flock(&self.bird, 6, vec3(-0.5, 2.9, 0.0), 2.2, 0.55);
        for n in 0..4 {
            let k = n as f32;
            let (p, half) = c.sky((odd(k) * 2.4 + c.t * 0.012).rem_euclid(2.8) - 1.4, 0.55 + 0.30 * odd(k + 0.5));
            for m in 0..3 {
                let q = p + (c.sparks.right * (m as f32 - 1.0) * 0.16 + c.sparks.up * 0.03 * (m % 2) as f32) * half;
                c.sparks.facing(q, half * 0.17, Shape::Glow, cover(rgb(0xffffff), 0.75));
            }
        }
    }

    // ---- the song ----

    fn sings(&self, c: &mut Shot, models: &Models, hero: (Kind, u8, u8), sleeps: bool) {
        // The beat gets slower, and the light turns from red to a quiet blue.
        let calm = if sleeps { 0.35 + 0.65 * ease(c.t / 6.0) } else { 0.0 };
        let every = 1.0 + 1.9 * calm;
        let awake = mood((0xffd0c0, 0.95), (0x9a70b0, 0.42), (0x702848, 0.50), (0x2a0812, 0.95), 0xff5a60);
        let asleep = mood((0xd8ccff, 0.75), (0x7078c8, 0.50), (0x3c3070, 0.50), (0x100c26, 0.95), 0x90a0ff);
        let m = |a: Vec4, b: Vec4| a.lerp(b, calm);
        c.view.mood = Mood { sun: m(awake.sun, asleep.sun), sky: m(awake.sky, asleep.sky), low: m(awake.low, asleep.low), haze: m(awake.haze, asleep.haze), vein: m(awake.vein, asleep.vein), ..awake };
        c.look(vec3(0.0, 1.55, 0.0), 0.30 + 0.05 * (c.t * 0.2).sin(), 0.36, 7.4 - 0.4 * ease(c.t / 8.0), 7.9);
        let beat = if sleeps { thump(c.t * (1.0 - 0.45 * ease(c.t / 6.0)), 1.6) } else { thump(c.t, every) } * (1.0 - 0.45 * calm);
        c.put(&self.chamber, at(0.0, 0.0, -1.0));
        let pose = BeastPose { time: c.t * (1.0 - 0.6 * calm), beat, ..default() };
        let middle = vec3(0.25, 0.0, -1.5);
        self.beasts.draw(c.s, Foe::TheHeart, bone(middle, ry(0.15)) * even(1.0), pose, [0.30, 0.22, 0.62, 0.42 * calm]);
        c.glow(middle + Vec3::Y * 1.8, 4.4, mix(rgb(0xff4030), rgb(0x6a70ff), calm), (0.10 + 0.32 * beat) * (1.0 - 0.3 * calm));
        // The hero stands before it with raised arms, and later lets them sink.
        let who = vec3(-1.35, 0.10, 2.15);
        let face = ry(2.35);
        let voice = 0.5 + 0.5 * (c.t * 1.9).sin();
        let man = c.s.corners.len();
        let pose = Pose { time: c.t, cast: if sleeps { 0.0 } else { 0.30 + 0.12 * voice }, ..default() };
        models.hero_in(c.s, hero.0, hero.1, hero.2, bone(who, face) * even(0.92), pose, PLAIN);
        let warm = rgb(0xffe0a0);
        c.lit(man, who + vec3(-0.6, 2.2, 1.8), 5.0, warm, 1.6);
        let mouth = who + vec3(0.35, 1.35, -0.4);
        // The song goes to the heart as rings.
        let way = (middle + Vec3::Y * 1.7 - mouth).normalize();
        let side = way.cross(Vec3::Y).normalize();
        let up = side.cross(way);
        for n in 0..5 {
            let k = (c.t * 0.30 + n as f32 / 5.0).fract();
            let (r, fade) = (0.18 + 0.95 * k, (k * PI).sin() * (1.0 - 0.75 * calm));
            c.sparks.quad(mouth + way * k * 2.1, side * r, up * r, Shape::Ring(0.09), light(warm, 1.1 * fade));
        }
        c.sparks.lying(who.with_y(0.24), 1.1, Vec3::NEG_Z, Shape::Glow, light(warm, 0.45));
        // The eight spirits sing along, and settle down when it sleeps.
        for (n, hex) in SPIRIT_COLORS.into_iter().enumerate() {
            let a = n as f32 / 8.0 * TAU + c.t * (0.28 - 0.16 * calm);
            let r = 3.05;
            let p = middle + vec3(a.sin() * r, 3.1 - 1.9 * calm + 0.18 * (c.t * 1.7 + n as f32 * 1.3).sin(), a.cos() * r * 0.75);
            let paint = rgb(hex);
            c.s.draw(&self.moon, Affine3A::from_translation(p) * even(0.11), [paint[0], paint[1], paint[2], 1.0]);
            c.glow(p, 0.62 + 0.10 * voice, paint, 1.1);
            for m in 1..5 {
                let b = a - 0.09 * m as f32;
                let q = middle + vec3(b.sin() * r, p.y, b.cos() * r * 0.75);
                c.glow(q, 0.26 - 0.04 * m as f32, paint, 0.6);
            }
        }
        // The dream of the sea runs out over the ground.
        if sleeps {
            let left = 1.0 - ease(c.t / 7.0);
            for n in 0..4 {
                let k = (c.t * 0.12 + n as f32 / 4.0).fract();
                c.sparks.lying(middle.with_y(0.26), 1.5 + 5.5 * k, Vec3::NEG_Z, Shape::Ring(0.05), light(rgb(0x50b0ff), 0.9 * left * (k * PI).sin()));
            }
        }
        c.view.mood.beat = vec4(beat, 1.0 - calm, 0.0, 0.0);
    }

    /// The Titan on its feet, `gait` counts its steps and `x` is how far it has come.
    fn walking(&self, c: &mut Shot, x: f32, z: f32, gait: f32, stride: f32, how: Stroll) {
        let t = &self.titan;
        let skin = if how.green { 3 } else { 2 };
        let breath = (c.t * 0.9).sin();
        let body = bone(vec3(x, 2.05 - 1.55 * how.sink + 0.05 * breath, z), rx(0.025 * (gait * TAU).sin()) * rz(0.015 * (gait * TAU * 2.0).cos()));
        c.put(&t.shell[!how.green as usize], body);
        c.put(&t.belly, body);
        c.put(&t.tail[skin], body * at(0.25, 0.1, 0.0));
        let head = body * bone(vec3(4.55, 0.25 - how.nod + 0.06 * breath, 0.0), rz(-0.10 - 0.25 * how.nod));
        c.put(&t.neck[skin], body * span(vec3(2.6, 0.10, 0.0), vec3(4.1, 0.22 - 0.9 * how.nod, 0.0), 0.95));
        self.head(c, skin, head, how.open, true);
        for (hx, side, phase) in [(2.0, 1.0f32, 0.0f32), (-2.0, -1.0, 0.25), (2.0, -1.0, 0.5), (-2.0, 1.0, 0.75)] {
            // A quarter of the time a foot is in the air.
            let k = (gait + phase).rem_euclid(1.0);
            let (ahead, lift) = if k < 0.25 {
                let a = k / 0.25;
                (ease(a) - 0.5, (a * PI).sin().powf(0.7))
            } else {
                (0.5 - (k - 0.25) / 0.75, 0.0)
            };
            let foot = vec3(x + hx + 0.25 + ahead * stride, lift * 0.95 + land(x + hx, z + side * 2.05, true).max(-0.05), z + side * 2.05);
            let hip = body.transform_point3(vec3(hx, 0.05, side * 1.60));
            c.put(&t.leg, span(foot + Vec3::Y * 0.42, hip, 1.0));
            c.put(&t.foot, bone(foot, rz(-0.22 * lift)));
        }
    }

    /// Over the roofs: asleep in a winter's night, or by day with open eyes, on the way back from the sea.
    fn walks(&self, c: &mut Shot, day: bool) {
        c.view.mood = if day {
            mood((0xffe4b8, 1.45), (0x98b4e8, 0.55), (0x5a6250, 0.50), (0xc4d0d8, 0.85), 0xffe8c0)
        } else {
            mood((0xa8b8ff, 0.85), (0x5468b8, 0.55), (0x2c2c5c, 0.55), (0x141c3e, 0.95), 0x90a8ff)
        };
        // A house stands under the foot that is in the air.
        let house = VILLAGE[0];
        const STRIDE: f32 = 2.6;
        // The first foot is already up at the start and comes down slowly.
        let gait = 0.07 + 0.0125 * c.t;
        let x = house.0 - 2.25 + 0.30 + STRIDE * 0.75 * (gait - 0.125);
        Self::frame(c, vec3(5.2, 0.9, 1.6), 1.0);
        c.look(vec3(0.0, 0.9, 0.0), 0.62 + 0.010 * c.t, 0.24, 9.4, 7.4);
        if !day {
            c.stars(60, 1.0);
            let (p, half) = c.sky(0.62, 0.80);
            c.s.draw(&self.moon, Affine3A::from_translation(p) * even(half * 0.075), PLAIN);
            c.glow(p, half * 0.35, rgb(0xb8c8ff), 0.45);
        }
        let from = c.s.corners.len();
        c.put(if day { &self.old.wild } else { &self.lands[2] }, Affine3A::IDENTITY);
        self.walking(c, x, house.1 - 2.05, gait, STRIDE, Stroll { green: day, open: if day { 0.75 } else { 0.0 }, ..default() });
        if day {
            for n in 0..9 {
                c.put(&self.old.print, Self::step(n));
            }
            self.village(c, Look { evening: false, ..Self::WHOLE }, true);
            return self.chimneys(c, &[1, 4, 6], rgb(0xffffff), 0.3);
        }
        self.village(c, Self::LATER, true);
        let glow = c.to(vec3(house.0 + 0.1, 0.3, house.1 + 0.5));
        c.lit(from, glow, 1.6, rgb(0xffb050), 3.0);
        self.windows(c, 0.7);
        // Its breath in the cold.
        let nose = c.to(vec3(x + 6.1, 2.1, house.1 - 2.05));
        for n in 0..5 {
            let k = (c.t * 0.22 + n as f32 / 5.0).fract();
            c.sparks.facing(nose + vec3(0.9 * k, -0.35 * k, 0.1), 0.15 + 0.5 * k, Shape::Glow, cover(rgb(0x9aa8d8), 0.35 * (1.0 - k)));
        }
    }

    /// Where a footprint is: right and left in turn, away to the north, and past the village the line bends a little.
    fn step(n: usize) -> Affine3A {
        let x = 4.62 + 1.36 * n as f32;
        let z = 0.10 + if n % 2 == 1 { 1.88 } else { -1.88 } - 0.010 * (x - 4.0).powi(2);
        let y = |dx: f32, dz: f32| land(x + dx, z + dz, true);
        let tilt = rz((y(0.6, 0.0) - y(-0.6, 0.0)).atan2(1.2)) * rx((y(0.0, -0.6) - y(0.0, 0.6)).atan2(1.2));
        bone(vec3(x, y(0.0, 0.0) + 0.05, z), tilt * ry(0.02 * (x - 4.0)))
    }

    fn prints(&self, c: &mut Shot, count: usize) {
        for n in 0..count {
            c.put(&self.print, Self::step(n));
        }
    }

    fn valley(&self, c: &mut Shot) {
        c.view.mood = mood((0xffdcb0, 1.45), (0x9cb0e0, 0.55), (0x5a5070, 0.50), (0xf4c4a0, 0.88), 0xffd8a8);
        Self::frame(c, vec3(4.0, 0.0, 1.2), 0.9);
        c.look(vec3(0.3, 0.0, 0.0), -PI / 2.0 + 0.42 - 0.008 * c.t, 0.50, 7.8, 6.6);
        self.sunset(c, rgb(0xffd080), rgb(0x8aa0d8));
        c.put(&self.lands[2], Affine3A::IDENTITY);
        self.prints(c, 13);
        let look = Look { evening: false, ..Self::LATER };
        self.village(c, look, true);
        self.chimneys(c, &[1, 4, 6, 7], rgb(0xfff4ec), 0.2);
        // People come out and look.
        for n in 0..5 {
            let a = n as f32;
            let p = vec2(3.1 + 0.42 * a - 0.15 * (a * 2.0).sin(), 2.75 + 0.22 * (a * 1.7).sin());
            self.person(c, n, vec3(p.x, land(p.x, p.y, true), p.y), 2.4 + 0.3 * (c.t * 0.5 + a).sin(), 0.0, if n == 2 { 0.7 } else { 0.0 });
        }
        c.flock(&self.bird, 5, vec3(0.5, 2.2, -0.5), 1.8, 0.5);
    }

    fn hush(&self, c: &mut Shot, props: &Props) {
        c.view.mood = mood((0xffd4b8, 0.95), (0x98a4e8, 0.55), (0x504a78, 0.50), (0xc8a8b8, 0.85), 0xd8c0ff);
        const K: f32 = 1.9;
        // Beyond the village.
        let Vec3 { x, z, .. } = Self::step(3).translation.into();
        Self::frame(c, vec3(x + 0.5, land(x, z, true), z - 0.9), K);
        c.look(vec3(0.2, 0.7, 0.0), -PI / 2.0 + 0.30 + 0.006 * c.t, 0.42, 6.0, 5.4);
        self.sunset(c, rgb(0xffd090), rgb(0x8890d0));
        let from = c.s.corners.len();
        c.put(&self.lands[2], Affine3A::IDENTITY);
        self.prints(c, 13);
        // She floats over the print and sings after them.
        let p = c.to(vec3(x + 0.1, land(x, z, true), z)) + vec3(0.0, 0.85 + 0.12 * (c.t * 1.2).sin(), 0.0);
        let violet = rgb(SPIRIT_COLORS[7]);
        c.lit(from, p, 3.2, violet, 4.0);
        props.orb(c.s, bone(p + Vec3::Y * 0.2, ry(-PI / 2.0 + 0.30 + 0.25 * (c.t * 0.7).sin())) * even(0.85), c.t, crate::props::Orb::Spirit(7));
        c.glow(p + Vec3::Y * 0.2, 1.5, violet, 0.8);
        for n in 0..4 {
            let k = (c.t * 0.22 + n as f32 / 4.0).fract();
            c.sparks.facing(p + vec3(0.0, 0.2, 0.0), 0.5 + 1.9 * k, Shape::Ring(0.035), light(rgb(0xd8c8ff), 0.9 * (k * PI).sin() * (1.0 - k)));
        }
        for n in 0..9 {
            // Notes drift north along the prints.
            let k = (c.t * 0.13 + n as f32 / 9.0).fract();
            let q = p + vec3(5.5 * k, 0.35 + 0.5 * (k * 7.0 + n as f32).sin() * 0.6 + k, -1.3 * k);
            c.glow(q, 0.10, rgb(0xe8dcff), 2.0 * (k * PI).sin());
        }
    }
}
