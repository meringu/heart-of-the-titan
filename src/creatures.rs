//! The heroes: models made of a few parts, and how the parts move.

use crate::shapes::*;
use bevy::{math::Affine3A, prelude::*};
use sim::Kind;
use std::f32::consts::{PI, TAU};

/// What a creature is doing, for its pose.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub time: f32,
    /// Distance walked, which moves the legs.
    pub steps: f32,
    /// 0 standing to 1 at full speed.
    pub speed: f32,
    /// 0 to 1 through an attack, or 0 for none.
    pub swing: f32,
    /// 1 at the moment of casting, falling to 0.
    pub cast: f32,
    pub storm: f32,
    pub dash: bool,
    /// Knocked out.
    pub down: bool,
    /// Rolling as a ball.
    pub curl: bool,
}

/// The clay for one frame.
#[derive(Default)]
pub struct Stage {
    pub corners: Vec<Corner>,
}

impl Stage {
    /// `tint` colours the part by its alpha.
    pub fn draw(&mut self, clay: &Clay, at: Affine3A, tint: Paint) {
        let normals = at.matrix3.inverse().transpose();
        self.corners.extend(clay.corners.iter().map(|c| Corner {
            at: at.transform_point3(c.at),
            normal: (normals * c.normal).normalize_or_zero(),
            paint: tinted(c.paint, tint),
            sway: 0.0,
        }));
    }
}

fn tinted(paint: Paint, tint: Paint) -> Paint {
    if tint[3] > 0.0 { mix(paint, [tint[0], tint[1], tint[2], paint[3].max(tint[3] * GLOW)], tint[3]) } else { paint }
}

/// Colours of a skin from dark to light: for the coloured parts, and for the grey and pale ones.
struct Skin {
    strong: [Paint; 3],
    pale: [Paint; 3],
    /// Lies on what faces up.
    top: Paint,
}

const SKINS: [Skin; 2] = [
    // Moss: the Titan's shell.
    Skin { strong: [rgb(0x2c4426), rgb(0x7a9636), rgb(0xd4dc74)], pale: [rgb(0x3a2c26), rgb(0x94785a), rgb(0xe4d4ac)], top: rgb(0x6cb444) },
    // Gilded: gold and bone.
    Skin { strong: [rgb(0x6a3a10), rgb(0xe0a02c), rgb(0xffe48a)], pale: [rgb(0x46302c), rgb(0xd8c09a), rgb(0xfff6e0)], top: rgb(0xf0ae30) },
];

/// A paint in the colours of a skin. Eyes and glowing parts keep theirs, which tell the forms apart.
fn dressed(paint: Paint, normal: Vec3, skin: &Skin) -> Paint {
    let [r, g, b, glow] = paint;
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    if glow > 0.3 || high < 0.02 {
        return paint;
    }
    // Square roots bring linear light close to what eyes see.
    let light = (0.3 * r + 0.55 * g + 0.15 * b).sqrt();
    let ramp = |c: &[Paint; 3]| if light < 0.5 { mix(c[0], c[1], (light - 0.12) / 0.38) } else { mix(c[1], c[2], (light - 0.5) / 0.4) };
    let colour = ((1.0 - low / high) * 2.2 - 0.9).clamp(0.0, 1.0);
    let top = ((normal.y - 0.45) / 0.45).clamp(0.0, 1.0) * (0.85 - 0.45 * colour);
    let new = mix(mix(ramp(&skin.pale), ramp(&skin.strong), colour), skin.top, top);
    [new[0], new[1], new[2], glow]
}

/// How much a full tint glows by itself.
const GLOW: f32 = 0.35;

pub fn bone(at: Vec3, turn: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(turn, at)
}

pub fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
pub fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

pub fn eyes(x: f32, y: f32, z: f32, r: f32) -> Clay {
    let ink = rgb(0x1d1424);
    ball(vec3(r, r * 1.25, r * 0.6), 1, ink)
        .and(ball(Vec3::splat(r * 0.34), 0, glow(0xffffff, 0.9)).at(r * 0.25, r * 0.5, r * 0.5))
        .at(x, y, z)
        .and(
            ball(vec3(r, r * 1.25, r * 0.6), 1, ink)
                .and(ball(Vec3::splat(r * 0.34), 0, glow(0xffffff, 0.9)).at(r * 0.25, r * 0.5, r * 0.5))
                .at(-x, y, z),
        )
}

/// A flat piece seen from both sides, spread from its first point.
pub fn sheet(edge: &[Vec3], paint: Paint) -> Clay {
    let mut out = Clay::default();
    for w in edge[1..].windows(2) {
        out.tri(edge[0], w[0], w[1], paint);
        out.tri(edge[0], w[1], w[0], paint);
    }
    out
}

/// A needle with a light tip, standing on `at` and pointing along `way`.
pub fn needle(at: Vec3, way: Vec3, r: f32, low: Paint, tip: Paint) -> Clay {
    let q = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    let ring = |h: f32, r: f32| [0.0, 1.0, 2.0].map(|i: f32| at + way * h + q * vec3((i * TAU / 3.0).sin() * r, 0.0, (i * TAU / 3.0).cos() * r));
    let (a, b) = (ring(0.0, r), ring(0.62, r * 0.55));
    let mut out = Clay::default();
    for i in 0..3 {
        let j = (i + 1) % 3;
        out.quad(a[i], a[j], b[j], b[i], low);
        out.tri(b[i], b[j], at + way, tip);
    }
    out
}

/// `count` directions spread evenly over a ball.
pub fn spread(count: usize) -> impl Iterator<Item = Vec3> {
    (0..count).map(move |n| {
        let y = 1.0 - 2.0 * (n as f32 + 0.5) / count as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), n as f32 * 2.399_963);
        vec3(a.sin() * r, y, a.cos() * r)
    })
}

/// A closed ring on the ground plane, thick on one side and thin on the other.
pub fn hoop(radius: f32, thick: f32, thin: f32, sides: usize, paint: Paint) -> Clay {
    let points: Vec<_> = (0..=sides)
        .map(|n| {
            let a = n as f32 / sides as f32 * TAU;
            (vec3(a.sin(), 0.0, a.cos()) * radius, thin + (thick - thin) * (0.5 + 0.5 * a.cos()))
        })
        .collect();
    tube(&points, 5, paint)
}

/// A bell that hangs from the origin, with a glowing band.
pub fn bell_clay(metal: Paint, band: Paint) -> Clay {
    lathe(&[(-0.66, 0.44), (-0.58, 0.40), (-0.36, 0.30), (-0.14, 0.24), (-0.05, 0.13), (-0.04, 0.0)], 9, metal)
        .and(lathe(&[(-0.52, 0.392), (-0.44, 0.358)], 9, band))
        .and(lathe(&[(-0.06, 0.05), (0.04, 0.05)], 5, shade(metal, 0.7)))
        .and(ball(Vec3::splat(0.10), 0, band).at(0.0, -0.70, 0.0))
}

/// A lantern that hangs from the origin.
pub fn lamp_clay(light: Paint) -> Clay {
    let frame = rgb(0x4a3a56);
    lathe(&[(-0.17, 0.13), (-0.10, 0.08), (0.0, 0.03)], 6, frame)
        .and(lathe(&[(-0.42, 0.11), (-0.29, 0.19), (-0.17, 0.12)], 6, light))
        .and(lathe(&[(-0.47, 0.13), (-0.41, 0.13)], 6, frame))
}

/// Models of heroes hold one set of parts for each form.
pub struct Models {
    ember: [[Clay; 6]; 3],
    cairn: [[Clay; 5]; 3],
    fern: [[Clay; 6]; 3],
    gale: [[Clay; 7]; 3],
    rill: [[Clay; 7]; 3],
    knell: [[Clay; 6]; 3],
    wisp: [[Clay; 7]; 3],
    thorn: [[Clay; 5]; 3],
    star: Clay,
    pub meteor: Clay,
    pub sprout: Clay,
}

impl Default for Models {
    fn default() -> Self {
        Models {
            ember: [0, 1, 2].map(ember),
            cairn: [0, 1, 2].map(cairn),
            fern: [0, 1, 2].map(fern),
            gale: [0, 1, 2].map(gale),
            rill: [0, 1, 2].map(rill),
            knell: [0, 1, 2].map(knell),
            wisp: [0, 1, 2].map(wisp),
            thorn: [0, 1, 2].map(thorn),
            star: lathe(&[(-0.09, 0.0), (0.0, 0.07), (0.09, 0.0)], 4, glow(0xffe27a, 1.8)),
            meteor: ball(Vec3::splat(0.75), 1, rgb(0x5a3040)).rough(0.12, 3).top(glow(0xff7a30, 2.0), -2.0).rough(0.05, 5),
            sprout: leaf(0.5, 0.26, 0.1, glow(0x9df07a, 0.5)).turn(rx(-1.1)),
        }
    }
}

fn ember(form: usize) -> [Clay; 6] {
    let (cream, dark) = (rgb(0xffe6c8), rgb(0x4a2632));
    // Torch is a red fox, Sparks a golden one with three tail flames, Coal a dark one with embers in its fur.
    let fur = rgb([0xe8703a, 0xf2a838, 0x6a4450][form]);
    let scarf = [rgb(0xffc24a), rgb(0xe0483a), glow(0xff5a28, 1.4)][form];
    let torso = ball(vec3(0.33, 0.40, 0.29), 1, fur)
        .and(ball(vec3(0.23, 0.30, 0.16), 1, cream).at(0.0, -0.02, 0.17))
        // A scarf.
        .and(lathe(&[(0.24, 0.27), (0.31, 0.31), (0.38, 0.24)], 8, scarf));
    let head = ball(vec3(0.42, 0.34, 0.36), 1, fur)
        .and(ball(vec3(0.33, 0.20, 0.20), 1, cream).at(0.0, -0.10, 0.20))
        .and(lathe(&[(0.0, 0.17), (0.26, 0.045)], 6, cream).turn(rx(PI / 2.0)).at(0.0, -0.10, 0.28))
        .and(ball(Vec3::splat(0.055), 0, dark).at(0.0, -0.07, 0.56))
        .and(
            lathe(&[(0.0, 0.17), (0.24, 0.10)], 4, fur)
                .and(lathe(&[(0.24, 0.10), (0.44, 0.0)], 4, dark))
                .and(lathe(&[(0.04, 0.10), (0.28, 0.0)], 3, rgb(0xffb9a0)).at(0.0, 0.0, 0.09))
                .turn(rz(-0.34))
                .at(0.24, 0.20, -0.02)
                .both(),
        )
        .and(eyes(0.17, 0.03, 0.315, 0.062));
    let tail = tube(
        &[(Vec3::ZERO, 0.08), (vec3(0.0, 0.08, -0.25), 0.17), (vec3(0.0, 0.32, -0.50), 0.25), (vec3(0.0, 0.62, -0.60), 0.20)],
        7,
        fur,
    )
    .and(match form {
        0 => tail_flame().at(0.0, 0.72, -0.60),
        1 => (-1..=1).fold(Clay::default(), |c, n| {
            let small = tail_flame().put(Affine3A::from_scale(Vec3::splat(0.72)));
            c.and(small.at(0.0, 0.32, 0.0).turn(rz(-0.75 * n as f32)).at(0.0, 0.42, -0.62))
        }),
        _ => ball(vec3(0.27, 0.29, 0.27), 1, rgb(0x3a2834)).rough(0.05, 7).at(0.0, 0.74, -0.60).and(
            spread(9).fold(Clay::default(), |c, d| c.and(ball(Vec3::splat(0.085), 0, glow(0xff5a20, 2.4)).at(d.x * 0.24, 0.74 + d.y * 0.26, d.z * 0.24 - 0.60))),
        ),
    });
    let foot = ball(vec3(0.13, 0.10, 0.19), 1, dark).at(0.0, 0.08, 0.04);
    let arm = tube(&[(Vec3::ZERO, 0.08), (vec3(0.0, -0.16, 0.06), 0.085)], 6, fur)
        .and(ball(Vec3::splat(0.10), 1, dark).at(0.0, -0.22, 0.09));
    let flame = ball(Vec3::splat(0.13), 1, glow(0xffa040, 2.2)).and(lathe(&[(0.04, 0.10), (0.34, 0.0)], 5, glow(0xffdf80, 3.0)));
    [torso, head, tail, foot, arm, flame]
}

fn tail_flame() -> Clay {
    ball(vec3(0.21, 0.26, 0.21), 1, glow(0xff9a3c, 1.6))
        .rough(0.03, 2)
        .and(lathe(&[(0.0, 0.15), (0.42, 0.0)], 5, glow(0xffd76a, 2.6)).at(0.0, 0.08, 0.0))
}

fn cairn(form: usize) -> [Clay; 5] {
    // Boulder is mossy, Anvil has iron fists, Rampart a wall on its shoulders.
    let stone = rgb([0x8f8799, 0x77707e, 0xb8a68c][form]);
    let moss = rgb([0x62a05e, 0x8a6a4a, 0x7fae5a][form]);
    let vein = [glow(0x58e6e0, 2.2), glow(0xff9440, 2.2), glow(0xffe070, 1.8)][form];
    let mut torso = ball(vec3(0.62, 0.55, 0.50), 1, stone)
        .rough(0.05, 11)
        .top(moss, 0.62)
        .and(block(vec3(0.07, 0.42, 0.05), vein).turn(rz(0.5)).at(0.08, 0.02, 0.47))
        .and(block(vec3(0.06, 0.26, 0.05), vein).turn(rz(-0.7)).at(-0.12, 0.05, 0.46));
    let head = ball(vec3(0.32, 0.26, 0.28), 1, shade(stone, 1.12))
        .rough(0.03, 21)
        .top(moss, 0.7)
        .and(block(vec3(0.10, 0.05, 0.04), vein).at(0.12, 0.0, 0.26).both())
        // A sapling grows on it.
        .and(tube(&[(vec3(0.05, 0.2, 0.0), 0.03), (vec3(0.08, 0.44, 0.0), 0.02)], 4, rgb(0x6b4a3c)))
        .and(leaf(0.26, 0.17, 0.06, rgb(0x9fd65f)).turn(ry(0.9)).at(0.08, 0.43, 0.0))
        .and(leaf(0.24, 0.16, 0.06, rgb(0x86c457)).turn(ry(-2.0)).at(0.08, 0.42, 0.0));
    if form == 2 {
        for n in 0..7 {
            let a = (n as f32 - 3.0) * 0.72 + PI;
            let merlon = block(vec3(0.24, 0.34, 0.15), shade(stone, if n % 2 == 0 { 1.15 } else { 1.0 }));
            torso.add(&merlon, bone(vec3(a.sin() * 0.60, 0.42, a.cos() * 0.50), ry(a)));
        }
    }
    let iron = rgb(0x4c5468);
    let fist = if form == 1 {
        block(vec3(0.62, 0.22, 0.50), shade(iron, 1.25))
            .at(0.0, 0.17, 0.0)
            .and(block(vec3(0.36, 0.20, 0.32), iron))
            .and(block(vec3(0.52, 0.16, 0.44), iron).at(0.0, -0.17, 0.0))
            .and(block(vec3(0.64, 0.05, 0.52), vein).at(0.0, 0.07, 0.0))
    } else {
        ball(vec3(0.27, 0.25, 0.27), 1, shade(stone, 0.92))
        .rough(0.035, 31)
        .and(lathe(&[(0.16, 0.20), (0.24, 0.18)], 7, vein).turn(rx(0.3)).at(0.0, 0.02, -0.02))
    };
    let foot = ball(vec3(0.22, 0.17, 0.26), 1, shade(stone, 0.8)).rough(0.03, 41).at(0.0, 0.13, 0.03);
    let shoulder = ball(Vec3::splat(0.23), 1, shade(stone, 1.05)).rough(0.03, 51).top(moss, 0.6);
    [torso, head, fist, foot, shoulder]
}

fn fern(form: usize) -> [Clay; 6] {
    // Sower has a pink bud, Briar red thorns, Orchard apples.
    let (skin, wood) = (rgb(0xd7e8a4), rgb(0x7a5240));
    let leafy = rgb([0x4faa62, 0x2f7a5e, 0x7fae3a][form]);
    let light = [glow(0xb8ff7a, 2.0), glow(0xff5a6a, 2.0), glow(0xffb040, 2.0)][form];
    let torso = lathe(&[(-0.38, 0.38), (-0.30, 0.42), (0.05, 0.28), (0.30, 0.14)], 9, rgb(0x3f8f6a))
        .and((0..7).fold(Clay::default(), |c, n| {
            c.and(leaf(0.40, 0.24, 0.24, leafy).turn(ry(n as f32 / 7.0 * TAU)).at(0.0, 0.04, 0.0))
        }));
    let head = ball(vec3(0.34, 0.32, 0.32), 1, skin)
        .and(eyes(0.13, -0.02, 0.285, 0.058))
        .and(ball(vec3(0.05, 0.03, 0.03), 0, rgb(0xff9f9a)).at(0.21, -0.11, 0.25).both());
    // A hat of fronds with a bud on top.
    let mut hat = lathe(&[(0.10, 0.42), (0.20, 0.36), (0.38, 0.12), (0.46, 0.05)], 9, shade(leafy, 0.9));
    for n in 0..9 {
        let c = if n % 2 == 0 { shade(leafy, 1.3) } else { leafy };
        hat = hat.and(leaf(0.66, 0.30, 0.22, c).turn(ry(n as f32 / 9.0 * TAU)).at(0.0, 0.20, 0.0));
    }
    for n in 0..6 {
        let a = (n as f32 + 0.5) / 6.0 * TAU;
        let way = vec3(a.sin(), 0.0, a.cos());
        match form {
            1 => hat = hat.and(needle(way * 0.30 + Vec3::Y * 0.22, way * 0.30 + Vec3::Y * 0.30, 0.07, rgb(0x8a2a48), glow(0xff5a6a, 0.8))),
            2 if n % 2 == 0 => hat = hat.and(ball(Vec3::splat(0.13), 1, glow(0xf0502e, 0.35)).at(way.x * 0.40, 0.30, way.z * 0.40)),
            _ => {}
        }
    }
    hat = hat.and(ball(vec3(0.10, 0.14, 0.10), 1, glow([0xffa6d0, 0xd02850, 0xffc050][form], 0.9)).at(0.0, 0.52, 0.0));
    let foot = ball(vec3(0.11, 0.09, 0.15), 1, wood).at(0.0, 0.07, 0.03);
    let staff = tube(&[(vec3(0.0, -0.55, 0.0), 0.035), (vec3(0.03, 0.2, 0.0), 0.04), (vec3(-0.02, 0.62, 0.0), 0.03)], 5, wood)
        .and((0..4).fold(Clay::default(), |c, n| {
            c.and(leaf(0.24, 0.15, -0.10, rgb(0x8fd06a)).turn(ry(n as f32 * TAU / 4.0)).at(-0.02, 0.60, 0.0))
        }))
        .and(ball(vec3(0.12, 0.15, 0.12), 1, light).at(-0.02, 0.78, 0.0));
    let hand = ball(Vec3::splat(0.09), 1, skin);
    [torso, head, hat, foot, staff, hand]
}

fn gale(form: usize) -> [Clay; 7] {
    // Talon is blue with big golden claws, Feather white and red, Cyclone violet with a ring of wind.
    let (pale, gold) = (rgb(0xe9e4f5), rgb(0xffc45a));
    let blue = rgb([0x3f4fa8, 0xd9dcf0, 0x6a3fa0][form]);
    let wind = [glow(0x8fe8ff, 1.2), glow(0xff5a5a, 0.8), glow(0x7affd0, 1.3)][form];
    let torso = ball(vec3(0.27, 0.40, 0.26), 1, blue)
        .and(ball(vec3(0.19, 0.30, 0.14), 1, pale).at(0.0, -0.03, 0.15))
        .and(lathe(&[(0.20, 0.24), (0.30, 0.27), (0.36, 0.20)], 8, wind));
    let head = ball(vec3(0.33, 0.29, 0.30), 1, blue)
        // A pale mask like a barn owl's.
        .and(ball(vec3(0.27, 0.23, 0.10), 1, pale).at(0.0, -0.02, 0.23))
        .and(lathe(&[(0.0, 0.07), (0.20, 0.0)], 4, gold).turn(rx(PI / 2.0 + 0.4)).at(0.0, -0.05, 0.30))
        .and(eyes(0.125, 0.02, 0.315, 0.058))
        .and(leaf(0.52, 0.13, -0.10, blue).turn(rx(-0.7) * ry(PI)).turn(ry(-0.35)).at(0.12, 0.18, -0.02).both());
    let mut wing = Clay::default();
    for n in 0..4 {
        let k = n as f32;
        let c = if n == 0 { wind } else { shade(blue, 1.2 - 0.15 * k) };
        wing = wing.and(leaf(0.95 - 0.13 * k, 0.24, 0.10, c).turn(ry(PI / 2.0 + 0.30 * k)));
    }
    // Tilted, so they show from the front as well as from above.
    let wing = wing.turn(rx(-0.75));
    let tail = (-1..=1).fold(Clay::default(), |c, n| {
        c.and(leaf(0.62 - 0.1 * (n as f32).abs(), 0.16, 0.16, if n == 0 { pale } else { blue }).turn(ry(PI + 0.35 * n as f32)))
    });
    let mut foot = ball(vec3(0.06, 0.05, 0.10), 0, gold);
    if form == 0 {
        for x in [-0.07, 0.0, 0.07] {
            foot = foot.and(needle(vec3(x, 0.0, 0.05), vec3(x * 0.8, -0.05, 0.20), 0.035, gold, gold));
        }
    }
    let left = wing.mirrored();
    let ring = if form == 2 { hoop(0.62, 0.06, 0.012, 14, wind) } else { Clay::default() };
    [torso, head, wing, tail, foot, left, ring]
}

fn rill(form: usize) -> [Clay; 7] {
    // Stream is plain, Tide wears a shell, Spring a water lily.
    let (fur, cream, dark) = (rgb([0x9a6242, 0x6a5a68, 0xb0825a][form]), rgb(0xf8e6c8), rgb(0x35222c));
    let water = [glow(0x45c4ff, 1.1), glow(0x3f7dff, 1.3), glow(0x5cf0bc, 1.0)][form];
    let torso = ball(vec3(0.31, 0.42, 0.28), 1, fur)
        .and(ball(vec3(0.22, 0.33, 0.15), 1, cream).at(0.0, -0.03, 0.16))
        .and(lathe(&[(0.22, 0.27), (0.29, 0.31), (0.36, 0.24)], 8, water));
    let mut head = ball(vec3(0.39, 0.31, 0.35), 1, fur)
        .and(ball(vec3(0.27, 0.17, 0.20), 1, cream).at(0.0, -0.10, 0.22))
        .and(ball(vec3(0.075, 0.055, 0.05), 0, dark).at(0.0, -0.01, 0.42))
        .and(ball(vec3(0.10, 0.10, 0.06), 1, fur).and(ball(vec3(0.06, 0.06, 0.05), 0, cream).at(0.0, 0.0, 0.03)).at(0.31, 0.20, 0.0).both())
        .and(eyes(0.18, 0.05, 0.285, 0.062));
    for side in [-1.0, 1.0] {
        for k in [-0.12, 0.10] {
            head = head.and(tube(&[(vec3(side * 0.18, -0.10, 0.36), 0.013), (vec3(side * 0.44, -0.10 + k, 0.36), 0.006)], 3, cream));
        }
    }
    if form == 1 {
        for n in -2..=2 {
            let c = if n % 2 == 0 { rgb(0xfff0e4) } else { rgb(0xffa892) };
            head = head.and(leaf(0.42, 0.20, -0.06, c).turn(rx(-1.0)).turn(rz(-0.48 * n as f32)).at(0.0, 0.24, -0.02));
        }
    }
    if form == 2 {
        head = head.and(lathe(&[(0.0, 0.26), (0.04, 0.24)], 8, rgb(0x3f9a5a)).at(0.0, 0.27, -0.02));
        for n in 0..6 {
            head = head.and(leaf(0.25, 0.15, -0.10, rgb(0xffb4d4)).turn(rx(-0.5)).turn(ry(n as f32 / 6.0 * TAU)).at(0.0, 0.31, -0.02));
        }
        head = head.and(ball(Vec3::splat(0.07), 0, glow(0xffe070, 1.2)).at(0.0, 0.36, -0.02));
    }
    let tail = tube(
        &[(Vec3::ZERO, 0.17), (vec3(0.0, -0.17, -0.26), 0.17), (vec3(0.0, -0.19, -0.58), 0.13), (vec3(0.0, -0.03, -0.90), 0.05)],
        7,
        fur,
    );
    let foot = ball(vec3(0.15, 0.08, 0.20), 1, dark).at(0.0, 0.07, 0.05);
    let arm = tube(&[(Vec3::ZERO, 0.085), (vec3(0.0, -0.18, 0.06), 0.08)], 6, fur).and(ball(Vec3::splat(0.095), 1, dark).at(0.0, -0.23, 0.09));
    let drop = ball(Vec3::splat(0.19), 1, water).and(ball(Vec3::splat(0.06), 0, glow(0xffffff, 1.0)).at(0.07, 0.12, 0.10));
    // A ribbon of water swims around it.
    let foam = glow(0xf0fcff, 0.9);
    let ring = hoop(0.60, 0.085, 0.015, 14, water)
        .and(ball(Vec3::splat(0.10), 0, foam).at(0.0, 0.05, 0.60))
        .and(ball(Vec3::splat(0.075), 0, foam).at(0.20, 0.07, 0.58));
    [torso, head, tail, foot, arm, drop, ring]
}

fn knell(form: usize) -> [Clay; 6] {
    let shell = rgb([0x1f7f7a, 0x4a56b8, 0x9a3448][form]);
    let (metal, band) = [
        (rgb(0xe09a3e), glow(0xffe08a, 1.4)),
        (rgb(0xdfe8f6), glow(0x9fe4ff, 1.5)),
        (rgb(0x565c70), glow(0xff7a3a, 2.0)),
    ][form];
    let (belly, dark, horn) = (rgb(0xe8c89a), rgb(0x2a2236), rgb(0xf2d8a4));
    let case = ball(vec3(0.27, 0.45, 0.27), 1, shell).turn(rz(0.12)).at(0.17, 0.0, -0.13).both();
    let torso = ball(vec3(0.37, 0.40, 0.30), 1, belly)
        .and(lathe(&[(-0.14, 0.36), (-0.10, 0.36)], 8, shade(belly, 0.7)).at(0.0, 0.0, 0.02))
        .and(case)
        // The pole that the bell hangs from.
        .and(tube(
            &[(vec3(0.0, -0.1, -0.36), 0.045), (vec3(0.0, 0.62, -0.44), 0.05), (vec3(0.0, 1.02, -0.52), 0.045), (vec3(0.0, 1.06, -0.76), 0.035)],
            5,
            rgb(0x7a5240),
        ));
    let head = ball(vec3(0.34, 0.28, 0.30), 1, shell)
        .and(ball(vec3(0.26, 0.17, 0.14), 1, belly).at(0.0, -0.08, 0.20))
        .and(eyes(0.16, -0.03, 0.30, 0.062))
        .and(tube(&[(vec3(0.0, 0.14, 0.18), 0.10), (vec3(0.0, 0.36, 0.36), 0.075), (vec3(0.0, 0.56, 0.36), 0.05)], 6, horn))
        .and(needle(vec3(0.0, 0.52, 0.36), vec3(0.17, 0.20, 0.0), 0.05, horn, horn).both())
        .and(tube(&[(vec3(0.20, 0.16, 0.12), 0.02), (vec3(0.42, 0.30, 0.20), 0.02)], 3, dark).and(ball(Vec3::splat(0.055), 0, band).at(0.44, 0.31, 0.21)).both());
    let foot = ball(vec3(0.15, 0.10, 0.19), 1, dark).at(0.0, 0.08, 0.04);
    let arm = tube(&[(Vec3::ZERO, 0.08), (vec3(0.0, -0.18, 0.08), 0.075)], 5, dark).and(ball(Vec3::splat(0.10), 1, shell).at(0.0, -0.22, 0.10));
    let sound = hoop(0.62, 0.035, 0.035, 14, band);
    [torso, head, foot, arm, bell_clay(metal, band), sound]
}

fn wisp(form: usize) -> [Clay; 7] {
    // Moth is round and pale, Hawk Moth has long narrow wings, Death's-head a skull on its back.
    let wool = rgb([0xf6e8d2, 0xd8b27c, 0x54466e][form]);
    let (upper, lower) = [(rgb(0xe8c49a), rgb(0xf4dcb4)), (rgb(0x6f8a4a), rgb(0xf08aa0)), (rgb(0x463a66), rgb(0xe0a83c))][form];
    let light = [glow(0xffd66a, 2.6), glow(0xdff4ff, 2.8), glow(0xb48aff, 2.6)][form];
    let mut torso = ball(vec3(0.21, 0.34, 0.21), 1, wool)
        .rough(0.015, 4)
        .and(lathe(&[(0.10, 0.22), (0.20, 0.30), (0.31, 0.27), (0.36, 0.15)], 8, shade(wool, 1.12)).rough(0.03, 6));
    if form == 2 {
        let skull = rgb(0xf4e8cc);
        torso = torso
            .and(ball(vec3(0.15, 0.15, 0.07), 1, skull).at(0.0, 0.10, -0.24))
            .and(ball(vec3(0.04, 0.05, 0.03), 0, rgb(0x2a1a30)).at(0.055, 0.10, -0.31).both());
    }
    let mut head = ball(vec3(0.31, 0.27, 0.28), 1, wool).and(eyes(0.16, 0.0, 0.225, 0.085));
    let feeler = leaf(0.56, 0.20, -0.10, shade(upper, if form == 0 { 0.6 } else { 1.0 })).turn(rx(-0.75)).turn(ry(PI - 0.75)).at(0.10, 0.20, 0.06);
    head = head.and(feeler.both());
    let wing = |edge: [(f32, f32); 6], paint: Paint, h: f32| sheet(&edge.map(|(x, z)| vec3(x, h, z)), paint);
    let (front, hind) = if form == 1 {
        (
            [(0.0, 0.05), (0.55, 0.34), (1.18, 0.12), (0.95, -0.06), (0.45, -0.16), (0.0, -0.12)],
            [(0.0, -0.05), (0.42, -0.10), (0.56, -0.34), (0.45, -0.42), (0.30, -0.44), (0.0, -0.20)],
        )
    } else {
        (
            [(0.0, 0.05), (0.40, 0.48), (0.86, 0.52), (0.98, 0.20), (0.72, -0.10), (0.0, -0.12)],
            [(0.0, -0.05), (0.62, -0.06), (0.74, -0.40), (0.48, -0.66), (0.18, -0.52), (0.0, -0.20)],
        )
    };
    let mut wing = wing(front, upper, 0.0).and(wing(hind, lower, -0.03));
    if form != 1 {
        wing = wing
            .and(lathe(&[(-0.02, 0.15), (0.02, 0.15)], 7, shade(upper, 0.45)).at(0.64, 0.0, 0.22))
            .and(lathe(&[(-0.035, 0.075), (0.035, 0.075)], 6, light).at(0.64, 0.0, 0.22));
    } else {
        wing = wing.and(sheet(&[vec3(0.2, 0.012, 0.10), vec3(0.62, 0.012, 0.27), vec3(1.0, 0.012, 0.12), vec3(0.6, 0.012, 0.12)], rgb(0xf3e2b0)));
    }
    let wing = wing.turn(rx(0.35));
    let hand = ball(Vec3::splat(0.07), 0, wool).and(tube(&[(vec3(0.0, 0.0, -0.10), 0.02), (vec3(0.0, 0.10, 0.28), 0.018)], 4, rgb(0x6b4a3c)));
    let spark = ball(Vec3::splat(0.07), 0, light);
    let left = wing.mirrored();
    [torso, head, wing, left, hand, lamp_clay(light), spark]
}

fn thorn(form: usize) -> [Clay; 5] {
    // Quill has long pale needles, Burr short green hooks, Urchin a few very long violet ones.
    let (skin, dark) = (rgb(0xf4d8b0), rgb(0x3a2430));
    let coat = rgb([0x7a4a34, 0x4a7a3a, 0x4a2f74][form]);
    let tip = [rgb(0xfff0d0), rgb(0xd8f078), glow(0xff8af0, 0.6)][form];
    let (count, long, thick) = [(64, 0.36, 0.075), (60, 0.26, 0.095), (46, 0.54, 0.075)][form];
    let quills = |all: bool| {
        spread(count).filter(|d| all || (d.z < 0.42 + d.y * 0.25 && d.y > -0.75)).fold(Clay::default(), |c, d| {
            // They lie back a little, unless it is rolled up.
            let way = if all { d } else { (d + vec3(0.0, 0.10, -0.30)).normalize() };
            let mut one = needle(d * 0.36, way * long, thick, coat, tip);
            if form == 1 {
                one = one.and(ball(Vec3::splat(0.05), 0, tip).put(Affine3A::from_translation(d * 0.36 + way * long)));
            }
            c.and(one)
        })
    };
    let coat_ball = ball(vec3(0.40, 0.42, 0.38), 1, coat);
    let torso = coat_ball
        .clone()
        .and(ball(vec3(0.29, 0.36, 0.22), 1, skin).at(0.0, -0.06, 0.22))
        .and(quills(false));
    let head = ball(vec3(0.30, 0.26, 0.27), 1, skin)
        .and(lathe(&[(0.0, 0.17), (0.24, 0.05)], 6, skin).turn(rx(PI / 2.0 - 0.15)).at(0.0, -0.05, 0.18))
        .and(ball(Vec3::splat(0.065), 0, dark).at(0.0, -0.01, 0.44))
        .and(ball(vec3(0.10, 0.11, 0.05), 1, shade(coat, 1.3)).at(0.25, 0.18, 0.03).both())
        .and(eyes(0.14, 0.04, 0.225, 0.06))
        // A fringe of needles.
        .and((0..9).fold(Clay::default(), |c, n| {
            let a = (n as f32 - 4.0) * 0.36;
            let from = vec3(a.sin() * 0.24, a.cos() * 0.20 + 0.02, -0.04);
            c.and(needle(from, vec3(a.sin() * 0.55, a.cos() * 0.75, -0.55) * long, thick, coat, tip))
        }));
    let foot = ball(vec3(0.13, 0.09, 0.18), 1, dark).at(0.0, 0.08, 0.05);
    let arm = tube(&[(Vec3::ZERO, 0.075), (vec3(0.0, -0.14, 0.09), 0.07)], 5, skin).and(ball(Vec3::splat(0.08), 0, dark).at(0.0, -0.17, 0.11));
    [torso, head, foot, arm, coat_ball.and(quills(true))]
}

impl Models {
    pub fn hero(&self, s: &mut Stage, kind: Kind, form: u8, root: Affine3A, p: Pose, flash: Paint) {
        self.hero_in(s, kind, form, 0, root, p, flash);
    }

    /// `skin` 0 is the hero's own look, 1 moss and stone, 2 gold and bone.
    #[allow(clippy::too_many_arguments)]
    pub fn hero_in(&self, s: &mut Stage, kind: Kind, form: u8, skin: u8, root: Affine3A, p: Pose, flash: Paint) {
        let Some(skin) = (skin as usize).checked_sub(1).map(|n| &SKINS[n.min(1)]) else {
            return self.stand(s, kind, form, root, p, flash);
        };
        let from = s.corners.len();
        self.stand(s, kind, form, root, p, [0.0; 4]);
        for c in &mut s.corners[from..] {
            c.paint = tinted(dressed(c.paint, c.normal, skin), flash);
        }
    }

    fn stand(&self, s: &mut Stage, kind: Kind, form: u8, root: Affine3A, p: Pose, flash: Paint) {
        let n = form.min(2) as usize;
        if p.down {
            // On its back, a little smaller, with stars going round above.
            let lying = root * Affine3A::from_scale(Vec3::splat(0.78)) * bone(vec3(0.0, 0.40, 0.0), rz(0.12) * rx(-1.42) * ry(0.35));
            self.act(s, kind, n, lying * Affine3A::from_translation(vec3(0.0, -0.65, 0.0)), Pose { time: p.time * 0.4, ..default() }, flash);
            for k in 0..3 {
                let a = p.time * 2.6 + k as f32 * TAU / 3.0;
                s.draw(&self.star, root * bone(vec3(a.sin() * 0.36, 0.92, a.cos() * 0.26 - 0.40), ry(a)), [0.0; 4]);
            }
        } else {
            self.act(s, kind, n, root, p, flash);
        }
    }

    fn act(&self, s: &mut Stage, kind: Kind, n: usize, root: Affine3A, p: Pose, flash: Paint) {
        match kind {
            Kind::Ember => self.pose_ember(s, &self.ember[n], root, p, flash),
            Kind::Cairn => self.pose_cairn(s, &self.cairn[n], root, p, flash),
            Kind::Fern => self.pose_fern(s, &self.fern[n], root, p, flash),
            Kind::Gale => self.pose_gale(s, &self.gale[n], root, p, flash),
            Kind::Rill => self.pose_rill(s, &self.rill[n], root, p, flash),
            Kind::Knell => self.pose_knell(s, &self.knell[n], root, p, flash),
            Kind::Wisp => self.pose_wisp(s, &self.wisp[n], root, p, flash),
            Kind::Thorn => self.pose_thorn(s, &self.thorn[n], root, p, flash),
        }
    }

    fn feet(&self, s: &mut Stage, clay: &Clay, root: Affine3A, p: Pose, apart: f32, tint: Paint) {
        for side in [-1.0, 1.0] {
            let a = p.steps * 3.4 + if side > 0.0 { PI } else { 0.0 };
            let (reach, lift) = (a.sin() * 0.24 * p.speed, a.cos().max(0.0) * 0.17 * p.speed);
            s.draw(clay, root * bone(vec3(side * apart, lift, reach), rx(-a.cos().max(0.0) * 0.5 * p.speed)), tint);
        }
    }

    fn pose_ember(&self, s: &mut Stage, parts: &[Clay; 6], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, tail, foot, arm, flame] = parts;
        let breath = (p.time * 2.6).sin();
        let bob = (p.steps * 6.8).sin().abs() * 0.07 * p.speed + breath * 0.012;
        self.feet(s, foot, root, p, 0.16, f);
        let throw = (p.swing * PI).sin();
        let body = root * bone(vec3(0.0, 0.50 + bob, 0.0), rx(0.22 * p.speed - 0.35 * p.cast + 0.2 * throw));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.58, 0.05), rx(-0.18 * p.speed - 0.12 * throw) * rz(breath * 0.03)), f);
        let wag = (p.time * 3.0 + p.steps * 3.0).sin();
        s.draw(tail, body * bone(vec3(0.0, -0.18, -0.24), ry(wag * 0.25) * rx(0.25 * p.speed)), f);
        for side in [-1.0f32, 1.0] {
            let swing = (p.steps * 3.4).sin() * 0.7 * p.speed * side;
            let raise = if side > 0.0 { throw * 2.4 } else { 0.0 } + p.cast * 2.6;
            s.draw(arm, body * bone(vec3(side * 0.30, 0.14, 0.04), rz(side * 0.35) * rx(-0.25 - raise + swing)), f);
        }
        if p.cast > 0.05 || throw > 0.05 {
            let size = Affine3A::from_scale(Vec3::splat(p.cast.max(throw * 0.8)));
            s.draw(flame, body * bone(vec3(0.12, 0.62, 0.46), Quat::IDENTITY) * size, [0.0; 4]);
        }
    }

    fn pose_cairn(&self, s: &mut Stage, parts: &[Clay; 5], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, fist, foot, shoulder] = parts;
        let breath = (p.time * 1.7).sin();
        let bob = (p.steps * 6.0).sin().abs() * 0.05 * p.speed + breath * 0.02;
        self.feet(s, foot, root, p, 0.30, f);
        let hit = (p.swing * PI).sin();
        let lean = 0.15 * p.speed + if p.dash { 0.5 } else { 0.0 } + 0.25 * hit - 0.2 * p.cast;
        let body = root * bone(vec3(0.0, 0.78 + bob, 0.0), rx(lean) * rz((p.steps * 3.0).sin() * 0.06 * p.speed));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.58 + breath * 0.02, 0.12), rx(-lean * 0.6)), f);
        for side in [-1.0f32, 1.0] {
            s.draw(shoulder, body * bone(vec3(side * 0.60, 0.26, 0.0), Quat::IDENTITY), f);
            // The fists float beside it.
            let stride = (p.steps * 3.0).sin() * side * 0.28 * p.speed;
            let punch = if side > 0.0 { hit } else { 0.0 };
            let at = vec3(
                side * (0.80 - 0.45 * punch),
                -0.22 + breath * 0.04 * side + p.cast * 0.9 + if p.dash { 0.2 } else { 0.0 },
                0.16 + stride + punch * 0.85 + if p.dash { 0.5 } else { 0.0 },
            );
            s.draw(fist, body * bone(at, rx(-punch * 1.2)), f);
        }
    }

    fn pose_fern(&self, s: &mut Stage, parts: &[Clay; 6], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, hat, foot, staff, hand] = parts;
        let breath = (p.time * 2.2).sin();
        let bob = (p.steps * 6.4).sin().abs() * 0.08 * p.speed + breath * 0.015;
        self.feet(s, foot, root, p, 0.14, f);
        let throw = (p.swing * PI).sin();
        let body = root * bone(vec3(0.0, 0.50 + bob, 0.0), rx(0.12 * p.speed + 0.12 * throw) * rz((p.steps * 3.2).sin() * 0.07 * p.speed));
        s.draw(torso, body, f);
        let neck = body * bone(vec3(0.0, 0.50, 0.03), rx(-0.08 * p.speed));
        s.draw(head, neck, f);
        s.draw(hat, neck * bone(vec3(0.0, 0.12 + p.cast * 0.1, -0.03), ry(p.time * 0.15 + p.cast * 2.0) * rx(-0.12)), f);
        let raise = 0.25 * throw + 0.45 * p.cast;
        let grip = vec3(0.42, 0.06 + raise, 0.18 + 0.25 * throw);
        s.draw(staff, body * bone(grip, rx(0.7 * throw) * rz(-0.12)), f);
        s.draw(hand, body * bone(grip, Quat::IDENTITY), f);
        s.draw(hand, body * bone(vec3(-0.36, 0.02 + p.cast * 0.5, 0.12), Quat::IDENTITY), f);
    }

    fn pose_gale(&self, s: &mut Stage, parts: &[Clay; 7], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, wing, tail, foot, left, ring] = parts;
        // It hovers and hardly touches the ground.
        let hover = 0.20 + (p.time * 2.4).sin() * 0.05;
        let spin = p.storm * p.time * 17.0;
        let cut = (p.swing * PI).sin();
        let lean = 0.38 * p.speed + if p.dash { 0.9 } else { 0.0 } + 0.3 * cut;
        let body = root * bone(vec3(0.0, 0.55 + hover, 0.0), ry(spin + cut * 1.1) * rx(lean));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.52, 0.06), rx(-lean * 0.8)), f);
        s.draw(tail, body * bone(vec3(0.0, -0.28, -0.12), rx(0.5 - lean * 0.4)), f);
        let rate = 4.0 + 7.0 * p.speed;
        let flap = if p.storm > 0.0 { 0.1 } else { (p.time * rate).sin() * 0.45 };
        let fold = if p.dash { 1.0 } else { 0.0 };
        s.draw(wing, body * bone(vec3(0.20, 0.16, -0.06), rz(flap + 0.15 + cut * 0.6) * ry(fold)), f);
        s.draw(left, body * bone(vec3(-0.20, 0.16, -0.06), rz(-flap - 0.15 - cut * 0.6) * ry(-fold)), f);
        for side in [-1.0, 1.0] {
            s.draw(foot, body * bone(vec3(side * 0.11, -0.42, 0.04), rx(0.5)), f);
        }
        s.draw(ring, root * bone(vec3(0.0, 0.42 + hover, 0.0), ry(p.time * 5.0) * rx(0.16)), [0.0; 4]);
    }

    fn pose_rill(&self, s: &mut Stage, parts: &[Clay; 7], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, tail, foot, arm, drop, ring] = parts;
        let breath = (p.time * 2.4).sin();
        let bob = (p.steps * 6.6).sin().abs() * 0.07 * p.speed + breath * 0.014;
        self.feet(s, foot, root, p, 0.17, f);
        let throw = (p.swing * PI).sin();
        let waddle = (p.steps * 3.3).sin() * p.speed;
        let body = root * bone(vec3(0.0, 0.50 + bob, 0.0), rx(0.20 * p.speed - 0.30 * p.cast + 0.22 * throw) * rz(waddle * 0.09));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.58, 0.05), rx(-0.16 * p.speed - 0.12 * throw) * rz(-waddle * 0.06 + breath * 0.03)), f);
        s.draw(tail, body * bone(vec3(0.0, -0.18, -0.16), ry((p.time * 2.0 + p.steps * 2.5).sin() * 0.28)), f);
        for side in [-1.0f32, 1.0] {
            let raise = if side > 0.0 { 0.9 + throw * 1.4 } else { 0.0 } + p.cast * 2.2;
            let swing = if side > 0.0 { 0.0 } else { -waddle * 0.7 };
            s.draw(arm, body * bone(vec3(side * 0.29, 0.13, 0.05), rz(side * 0.35) * rx(-0.25 - raise + swing)), f);
        }
        let size = Affine3A::from_scale(Vec3::splat(1.0 + 0.7 * p.cast + 0.08 * (p.time * 5.0).sin()));
        s.draw(drop, body * bone(vec3(0.44, 0.34 + 0.05 * breath + 0.4 * p.cast, 0.30 + 0.35 * throw), ry(p.time)) * size, [0.0; 4]);
        let turn = ry(p.time * 2.2 + p.cast * 5.0) * rx(0.22);
        s.draw(ring, root * bone(vec3(0.0, 0.42 + bob + 0.3 * p.cast, 0.0), turn) * Affine3A::from_scale(Vec3::splat(1.0 + 0.5 * p.cast)), [0.0; 4]);
    }

    fn pose_knell(&self, s: &mut Stage, parts: &[Clay; 6], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, foot, arm, bell, sound] = parts;
        let breath = (p.time * 1.9).sin();
        let bob = (p.steps * 6.0).sin().abs() * 0.05 * p.speed + breath * 0.014;
        self.feet(s, foot, root, p, 0.20, f);
        let hit = (p.swing * PI).sin();
        let lean = 0.16 * p.speed + if p.dash { 0.4 } else { 0.0 } + 0.32 * hit - 0.25 * p.cast;
        let body = root * bone(vec3(0.0, 0.50 + bob, 0.0), rx(lean) * rz((p.steps * 3.0).sin() * 0.08 * p.speed));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.52, 0.10), rx(-lean * 0.6)), f);
        for side in [-1.0f32, 1.0] {
            let swing = (p.steps * 3.0).sin() * 0.6 * p.speed * side;
            s.draw(arm, body * bone(vec3(side * 0.36, 0.14, 0.06), rz(side * 0.5) * rx(-0.3 + swing - 2.2 * p.cast - 0.8 * hit)), f);
        }
        // The bell swings with every step and hard with every blow.
        let ring = (p.time * 14.0).sin() * (hit.max(p.cast)) * 0.6 + (p.steps * 3.0).sin() * 0.22 * p.speed + breath * 0.05;
        s.draw(bell, body * bone(vec3(0.0, 1.03, -0.74), rz(ring) * rx(-lean)), f);
        let loud = p.swing.max(1.0 - p.cast);
        if hit > 0.02 || p.cast > 0.02 {
            s.draw(sound, root * bone(vec3(0.0, 0.8, 0.0), ry(p.time)) * Affine3A::from_scale(Vec3::splat(0.7 + loud * 1.6)), [0.0; 4]);
        }
    }

    fn pose_wisp(&self, s: &mut Stage, parts: &[Clay; 7], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, wing, left, hand, lamp, spark] = parts;
        let hover = 0.26 + (p.time * 2.8).sin() * 0.06;
        let throw = (p.swing * PI).sin();
        let lean = 0.34 * p.speed + if p.dash { 0.6 } else { 0.0 } - 0.3 * p.cast + 0.15 * throw;
        let body = root * bone(vec3(0.0, 0.52 + hover, 0.0), rx(lean));
        s.draw(torso, body, f);
        s.draw(head, body * bone(vec3(0.0, 0.48, 0.05), rx(-lean * 0.7)), f);
        let flap = (p.time * (7.0 + 9.0 * p.speed)).sin() * 0.38 + 0.12 + 0.4 * p.cast;
        s.draw(wing, body * bone(vec3(0.10, 0.12, -0.14), ry(0.15) * rz(flap)), f);
        s.draw(left, body * bone(vec3(-0.10, 0.12, -0.14), ry(-0.15) * rz(-flap)), f);
        let grip = body * bone(vec3(0.24, 0.06 + 0.22 * throw + 0.5 * p.cast, 0.28 + 0.12 * throw), Quat::IDENTITY);
        s.draw(hand, grip, f);
        // The lantern hangs straight down however the moth leans.
        let sway = (p.time * 2.3).sin() * 0.12 - 0.4 * throw;
        s.draw(lamp, grip * bone(vec3(0.0, 0.10, 0.28), rx(-lean + sway) * rz(sway * 0.6)), [0.0; 4]);
        s.draw(hand, body * bone(vec3(-0.20, -0.02, 0.18), rx(1.4)) * Affine3A::from_scale(vec3(1.0, 1.0, 0.4)), f);
        for k in 0..3 {
            let a = p.time * 1.7 + k as f32 * TAU / 3.0;
            let far = 0.62 + 0.12 * (p.time * 2.0 + k as f32 * 2.0).sin() + 0.5 * p.cast;
            s.draw(spark, root * bone(vec3(a.sin() * far, 0.75 + 0.2 * (a * 1.3).cos(), a.cos() * far), Quat::IDENTITY), [0.0; 4]);
        }
    }

    fn pose_thorn(&self, s: &mut Stage, parts: &[Clay; 5], root: Affine3A, p: Pose, f: Paint) {
        let [torso, head, foot, arm, rolled] = parts;
        if p.curl {
            s.draw(rolled, root * bone(vec3(0.0, 0.58, 0.0), rx(p.time * 17.0)), f);
            return;
        }
        let breath = (p.time * 2.8).sin();
        let bob = (p.steps * 7.0).sin().abs() * 0.07 * p.speed + breath * 0.012;
        self.feet(s, foot, root, p, 0.16, f);
        let shot = (p.swing * PI).sin();
        let lean = 0.24 * p.speed + 0.40 * shot + 0.5 * p.cast;
        // Every shot makes the needles stand up.
        let bristle = 1.0 + 0.10 * shot + 0.22 * p.cast;
        let body = root * bone(vec3(0.0, 0.50 + bob, 0.0), rx(lean) * rz((p.steps * 3.5).sin() * 0.07 * p.speed));
        s.draw(torso, body * Affine3A::from_scale(Vec3::splat(bristle)), f);
        s.draw(head, body * bone(vec3(0.0, 0.46, 0.16), rx(-lean * 0.7) * rz(breath * 0.03)), f);
        for side in [-1.0f32, 1.0] {
            let swing = (p.steps * 3.4).sin() * 0.6 * p.speed * side;
            s.draw(arm, body * bone(vec3(side * 0.28, 0.12, 0.20), rz(side * 0.4) * rx(-0.4 + swing - 0.8 * shot)), f);
        }
    }
}
