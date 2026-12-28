//! The memories: one picture for each piece of what happened to the Titan, from the walking gardens to the song.

use super::*;

/// What only the memories show.
pub struct Old {
    /// Open country without anyone: green, after a year without rain, and the shore of the sea.
    pub wild: Clay,
    dry: Clay,
    shore: Clay,
    water: Clay,
    boat: Clay,
    /// The garden on the Titan's back, seen from near.
    garden: Clay,
    /// Keepers and their arms, in the colours of the spirits.
    keepers: Vec<(Clay, Clay)>,
    post: Clay,
    lamp: Clay,
    broom: Clay,
    axe: Clay,
    hive: Clay,
    heap: Clay,
    snow: Clay,
    /// A footprint in green country.
    pub print: Clay,
    /// The wall inside the Titan with the marks of the days.
    cave: Clay,
}

const LIGHT: Paint = glow(0xffc860, 1.5);
/// What tints a lamp that is out.
const OUT: Paint = [0.12, 0.10, 0.16, 0.9];
/// Where the garden's lamps stand.
const LAMPS: [(f32, f32); 5] = [(-1.75, -0.9), (1.75, -1.0), (-2.5, 1.0), (2.5, 0.9), (0.0, -2.5)];

/// Height of open country.
fn plain(x: f32, z: f32) -> f32 {
    let far = (vec2(x - 2.5, z - 1.5).length() - 11.0).max(0.0);
    0.05 * (x * 0.9 + 0.4).sin() * (z * 0.8).cos() + (0.09 * far * (1.0 + 0.7 * (x * 0.42 + z * 0.23).sin() * (z * 0.37 - x * 0.2).cos())).min(1.6)
}

/// Height of the garden, which falls away to all sides.
fn mound(x: f32, z: f32) -> f32 {
    -0.020 * (x * x + z * z)
}

fn keeper(paint: Paint) -> (Clay, Clay) {
    let skin = rgb(0xeab890);
    let body = lathe(&[(0.0, 0.22), (0.08, 0.24), (0.46, 0.15), (0.64, 0.10)], 8, paint)
        .and(lathe(&[(0.30, 0.198), (0.36, 0.185)], 8, shade(paint, 0.55)))
        .and(ball(vec3(0.135, 0.14, 0.13), 1, skin).at(0.0, 0.76, 0.02))
        .and(eyes(0.052, 0.77, 0.14, 0.022))
        .and(lathe(&[(0.62, 0.15), (0.76, 0.175), (0.90, 0.13), (1.02, 0.02)], 8, shade(paint, 0.8)).at(0.0, 0.0, -0.05));
    let arm = tube(&[(Vec3::ZERO, 0.055), (vec3(0.0, -0.27, 0.0), 0.065)], 5, shade(paint, 0.88)).and(ball(Vec3::splat(0.05), 0, skin).at(0.0, -0.31, 0.0));
    (body, arm)
}

impl Old {
    /// `print` is a footprint in the snow.
    pub fn new(print: &Clay) -> Self {
        let flat = |p: Vec3| 0.92 + 0.16 * odd(p.x + p.z * 7.0);
        let seams: Vec<Vec2> = plates().map(|p| p * 8.0).collect();
        let ground = country(
            |p, n| {
                let p = vec2(p.x - 2.5, p.z - 1.5);
                let mut near = [99.0f32; 2];
                for s in &seams {
                    let d = p.distance(*s);
                    if d < near[0] {
                        near = [d, near[0]];
                    } else {
                        near[1] = near[1].min(d);
                    }
                }
                let k = 0.93 + 0.14 * odd(p.x * 3.0 + p.y * 7.0);
                if p.length() > 8.8 || n.y < 0.5 { shade(PLATE, k) } else if near[1] - near[0] < 0.24 { shade(rgb(0x4d7840), k) } else { shade(mix(rgb(0x6fa04c), rgb(0x8fb85c), odd(near[0])), k) }
            },
            |x, z| mound(x - 2.5, z - 1.5),
        )
        .at(-2.5, 0.0, -1.5);
        let spot = |n: usize, least: f32| {
            let (a, r) = (n as f32 * 2.399_963, least + (7.5 - least) * odd(n as f32 + 0.2));
            let (x, z) = (a.cos() * r, a.sin() * r);
            vec3(x, mound(x, z), z)
        };
        let grass = many(90, |n| {
            let c = [rgb(0x7aa84c), rgb(0x9cc45a), rgb(0x5f8a48)][n % 3];
            let tuft = many(3, |k| leaf(0.30, 0.09, 0.08, c).turn(rx(-1.1)).turn(ry(k as f32 * 2.1 + n as f32)));
            let flower = if n % 3 == 0 { ball(vec3(0.07, 0.055, 0.07), 0, [rgb(0xfff4e0), rgb(0xf4b0d0), rgb(0xffe060), rgb(0xa8c0ff)][n / 3 % 4]).at(0.0, 0.30, 0.0) } else { Clay::default() };
            let p = spot(n, 1.6);
            tuft.and(flower).at(p.x, p.y, p.z)
        });
        let trees = [tree(true, false), tree(false, false)];
        let wood = many(13, |n| {
            // Behind and at the sides, so nobody is hidden.
            let a = PI + 0.25 + (n as f32 + 0.5) / 13.0 * (PI - 0.5);
            let r = 4.3 + 2.2 * odd(n as f32 + 0.6);
            let (x, z) = (a.cos() * r * 1.1, a.sin() * r);
            trees[n % 2].clone().put(bone(vec3(x, mound(x, z) - 0.05, z), ry(n as f32)) * even(1.7 + 0.8 * odd(n as f32)))
        });
        let beds = many(6, |n| {
            let (x, z) = (-3.4 + 0.42 * (n % 3) as f32, -0.5 - 0.9 * (n / 3) as f32);
            block(vec3(0.30, 0.08, 0.75), rgb(0x6a4a3c))
                .and(many(4, |k| ball(vec3(0.09, 0.09, 0.09), 0, [rgb(0x9cc45a), rgb(0xe0703c), rgb(0xb8d070)][n % 3]).at(0.0, 0.09, k as f32 * 0.19 - 0.28)))
                .at(x, mound(x, z) + 0.05, z)
        });
        let pole = tube(&[(vec3(0.0, -0.2, 0.0), 0.05), (vec3(0.0, 1.45, 0.0), 0.04), (vec3(0.18, 1.62, 0.0), 0.035), (vec3(0.34, 1.52, 0.0), 0.03)], 5, WOOD);
        let hull = tube(&[(vec3(-0.55, 0.12, 0.0), 0.04), (vec3(-0.35, 0.03, 0.0), 0.17), (vec3(0.25, 0.03, 0.0), 0.18), (vec3(0.62, 0.18, 0.0), 0.03)], 7, rgb(0x9a5a3c));
        let sail = sheet(&[vec3(0.03, 1.05, 0.0), vec3(-0.42, 0.34, 0.05), vec3(0.03, 0.30, 0.0)], rgb(0xf4e6cc)).and(sheet(&[vec3(0.06, 0.98, 0.0), vec3(0.50, 0.32, 0.04), vec3(0.06, 0.32, 0.0)], rgb(0xe8d2ac)));
        let stone = [rgb(0x7a5a70), rgb(0x664a64), rgb(0x8a6878)];
        let wall = many(40, |n| {
            let (i, k) = (n % 8, n / 8);
            let x = (i as f32 - 3.5) * 1.25 + 0.6 * (k % 2) as f32;
            block(vec3(1.32, 0.92, 0.7), stone[(n * 5 + k) % 3]).rough(0.05, n as u32).at(x, 0.4 + 0.88 * k as f32, -1.7 - 0.10 * odd(n as f32) + 0.045 * x * x)
        });
        // Four strokes and one across.
        let marks = many(58, |n| {
            let (group, k) = (n / 5, n % 5);
            let (x, y) = (-1.75 + 0.62 * (group % 6) as f32, 2.75 - 0.50 * (group / 6) as f32);
            let stroke = block(vec3(0.045, 0.32, 0.05), glow(0xffe8c0, 0.45));
            let stroke = if k == 4 { stroke.put(size(1.0, 1.55, 1.0)).turn(rz(1.05)).at(0.15, 0.0, 0.02) } else { stroke.turn(rz(0.10 * odd(n as f32) - 0.05)).at(0.10 * k as f32, 0.0, 0.0) };
            stroke.at(x, y, -1.22)
        });
        let floor = painted(lathe(&[(-0.4, 9.0), (0.0, 8.5), (0.04, 0.0)], 30, PLAIN).rough(0.05, 9), |p, _, _| shade(rgb(0x5a3c50), 0.9 + 0.2 * odd(p.x * 2.0 + p.z)));
        Old {
            wild: country(|p, _| shade(mix(rgb(0x5f9a4c), rgb(0x8cae58), odd((p.x * 0.4).floor() + (p.z * 0.4).floor() * 7.0)), flat(p)), plain),
            dry: country(|p, _| shade(mix(rgb(0xc8a064), rgb(0xe0bc7c), odd((p.x * 0.5).floor() + (p.z * 0.5).floor() * 7.0)), flat(p)), plain),
            shore: country(|p, _| shade(if p.y > 0.02 { rgb(0x86a858) } else if p.y > -0.35 { rgb(0xe4cc94) } else { rgb(0xb49a78) }, flat(p)), |x, z| 0.10 + 0.03 * (x + z * 1.3).sin() - 1.25 * ease((x - 3.3 - 0.4 * (z * 0.5).sin()) / 3.4)),
            water: country(|p, _| shade(rgb(0x3f88b8), 0.9 + 0.25 * odd(p.x * 2.0 + p.z * 5.0)), |x, z| 0.03 * (x * 2.1 + z).sin() * (z * 1.7).cos()),
            boat: hull.and(tube(&[(Vec3::ZERO, 0.03), (vec3(0.04, 1.12, 0.0), 0.02)], 4, WOOD)).and(sail),
            garden: ground.and(grass).and(wood).and(beds),
            keepers: SPIRIT_COLORS.into_iter().map(|c| keeper(mix(rgb(c), rgb(0xe8dcc8), 0.22))).collect(),
            post: pole,
            lamp: lamp_clay(LIGHT),
            broom: tube(&[(Vec3::ZERO, 0.02), (vec3(0.0, 0.95, 0.0), 0.02)], 4, WOOD).and(lathe(&[(-0.24, 0.13), (0.02, 0.04)], 7, rgb(0xe0b860))),
            axe: tube(&[(vec3(0.0, -0.10, 0.0), 0.022), (vec3(0.0, 0.52, 0.0), 0.022)], 4, WOOD).and(block(vec3(0.20, 0.15, 0.035), rgb(0xa8b0c4)).at(0.10, 0.45, 0.0)),
            hive: lathe(&[(0.0, 0.24), (0.12, 0.27), (0.26, 0.24), (0.40, 0.14), (0.47, 0.0)], 9, rgb(0xe8bc60)).and(ball(vec3(0.06, 0.05, 0.03), 0, INK).at(0.0, 0.09, 0.26)),
            heap: ball(vec3(0.55, 0.36, 0.45), 1, rgb(0x5a4434)).rough(0.06, 5).top(rgb(0x7a9a44), 0.6),
            snow: country(snowy, plain),
            print: painted(print.clone(), |_, _, c| if c == rgb(0xd8dcea) { rgb(0x7c8a4c) } else { c }),
            cave: wall.and(marks).and(floor),
        }
    }
}

/// How a keeper holds the arms: raised to the sides, and forward.
type Arms = [(f32, f32); 2];
const DOWN: Arms = [(0.0, 0.0); 2];

impl Story {
    pub(super) fn memory(&self, c: &mut Shot, models: &Models, props: &Props, hero: (Kind, u8, u8), n: usize) {
        match n {
            0 => self.line(c),
            1 => self.seeds(c),
            2 => self.keep(c),
            3 => self.evening(c),
            4 => self.last(c),
            5 => self.dry(c),
            6 => self.sea(c),
            7 => self.climb(c),
            8 => self.axes(c),
            9 => self.looks_back(c),
            10 => self.turns(c),
            11 => self.walks(c, true),
            12 => self.cough(c),
            13 => self.choir(c, props),
            14 => self.sisters(c),
            15 => self.shed(c),
            16 => self.alone(c),
            17 => self.lies_down(c),
            18 => self.settles(c),
            19 => self.dream(c),
            20 => self.asked(c, models, hero),
            21 => self.days(c, props),
            22 => self.ending(c, props),
            _ => self.whole(c, models, props, hero),
        }
    }

    const FRESH: Stroll = Stroll { green: true, open: 0.0, nod: 0.0, sink: 0.0 };

    /// One of the Titans, `x` ahead of the middle and turned.
    fn other(&self, c: &mut Shot, x: f32, z: f32, turn: f32, gait: f32, how: Stroll) {
        let root = c.root;
        c.root = root * bone(vec3(x, 0.0, z), ry(turn));
        self.walking(c, 0.0, 0.0, gait, 2.6, how);
        c.root = root;
    }

    /// Dust around each foot that comes down.
    fn dust(&self, c: &mut Shot, x: f32, paint: Paint) {
        for n in 0..14 {
            let k = (c.t * 0.16 + odd(n as f32)).fract();
            let side = if n % 2 == 0 { 2.2 } else { -2.2 };
            let p = c.to(vec3(x + [2.2, -2.2, 0.0][n % 3] + odd(n as f32 + 0.3) * 1.6 - 0.8, 0.15 + 0.7 * k, side + odd(n as f32 + 0.6) - 0.5));
            c.sparks.facing(p, c.k * (0.35 + 0.8 * k), Shape::Glow, cover(paint, 0.45 * (k * PI).sin()));
        }
    }

    // ---- the walking gardens ----

    fn line(&self, c: &mut Shot) {
        c.view.mood = mood((0xffcf9c, 1.45), (0x8c9cd8, 0.52), (0x5a5a68, 0.48), (0xf0b898, 0.85), 0xffb070);
        Self::frame(c, vec3(1.0, 1.6, 0.0), 0.62);
        c.look(vec3(-2.6, 0.3, 0.0), 1.24 + 0.004 * c.t, 0.24, 7.8, 7.0);
        self.sunset(c, rgb(0xffc070), rgb(0x8890c8));
        c.put(&self.old.wild, Affine3A::IDENTITY);
        let on = 0.035 * c.t * 2.6 * 0.75;
        for n in 0..4 {
            let k = n as f32;
            self.other(c, 1.0 + on - 13.5 * k, -0.5 * k, 0.03 * (k - 1.0), 0.30 + 0.035 * c.t + 0.37 * k, Self::FRESH);
        }
        c.flock(&self.bird, 5, vec3(-1.0, 3.0, 0.0), 2.4, 0.5);
    }

    fn seeds(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0cc, 1.50), (0x90bcec, 0.55), (0x5a6a50, 0.50), (0xb0d4e4, 0.88), 0xfff0c0);
        let on = 0.030 * c.t * 2.6 * 0.75;
        Self::frame(c, vec3(0.6, 2.0, 0.0), 1.0);
        c.look(vec3(0.0, 0.2, 0.0), 0.50 - 0.008 * c.t, 0.30, 9.0, 7.0);
        c.put(&self.old.wild, Affine3A::IDENTITY);
        self.other(c, on, 0.0, 0.0, 0.62 + 0.030 * c.t, Self::FRESH);
        // Where it has walked, young trees come up, the oldest the farthest behind.
        let trees = [tree(true, false), tree(false, false)];
        for n in 0..34 {
            let k = n as f32;
            let back = 2.6 + 13.0 * odd(k);
            let (x, z) = (-back, (odd(k + 0.5) - 0.5) * 6.4);
            let old = ease((back - 1.8 + c.t * 0.30) / 6.0 - 0.15 * odd(k + 0.8));
            if old > 0.02 {
                c.put(&trees[(n % 3 == 0) as usize], bone(vec3(x, plain(x, z) - 0.02, z), ry(k)) * even(0.95 * old));
            }
        }
        for n in 0..46 {
            let k = n as f32;
            let a = (c.t * 0.13 + odd(k)).fract();
            let x = on + 3.2 - 6.5 * odd(k + 0.2) - 1.8 * a;
            let z = (if n % 2 == 0 { 1.0 } else { -1.0 }) * (2.1 + 0.9 * odd(k + 0.4)) + 0.2 * (c.t + k).sin();
            let p = c.to(vec3(x, 2.6 * (1.0 - a) + 0.05, z));
            c.sparks.facing(p, 0.075, Shape::Petal, cover([rgb(0xfff0c0), rgb(0xf4c860), rgb(0xf0b0c8)][n % 3], 1.0));
        }
    }

    /// The garden with its lamps, on the back of a Titan that walks or lies.
    fn garden(&self, c: &mut Shot, lamps: [bool; 5], moves: bool) {
        if moves {
            c.root = bone(vec3(0.0, 0.05 * (c.t * 0.9).sin(), 0.0), rx(0.014 * (c.t * 0.7).sin()) * rz(0.010 * (c.t * 1.4).cos()));
        }
        c.put(&self.old.garden, Affine3A::IDENTITY);
        for (n, (x, z)) in LAMPS.into_iter().enumerate() {
            let turn = ry(if x > 0.0 { PI } else { 0.0 });
            let foot = bone(vec3(x, mound(x, z), z), turn);
            c.put(&self.old.post, foot);
            let lamp = foot * bone(vec3(0.34, 1.52, 0.0), rz(0.10 * (c.t * 1.5 + n as f32).sin()));
            c.s.draw(&self.old.lamp, c.root * lamp, if lamps[n] { PLAIN } else { OUT });
            if lamps[n] {
                let p = c.to(lamp.transform_point3(vec3(0.0, -0.3, 0.0)));
                c.glow(p, 0.85, rgb(0xffc060), 0.6);
                c.view.lamps.push((p + Vec3::Z * 0.2, 3.4, rgb(0xffb858)));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn keeper(&self, c: &mut Shot, n: usize, x: f32, z: f32, turn: f32, hop: f32, arms: Arms) -> Affine3A {
        let root = bone(vec3(x, mound(x, z) + hop, z), ry(turn));
        let (body, arm) = &self.old.keepers[n % 8];
        c.put(body, root);
        for (side, (up, ahead)) in [1.0f32, -1.0].into_iter().zip(arms) {
            c.put(arm, root * bone(vec3(side * 0.125, 0.56, 0.0), rz(side * (0.28 + 2.3 * up)) * rx(-1.6 * ahead)));
        }
        root
    }

    /// Clouds that the Titan walks past.
    fn clouds(&self, c: &mut Shot, paint: Paint) {
        for n in 0..7 {
            let k = n as f32;
            let (p, half) = c.sky((odd(k) * 3.4 - c.t * 0.030).rem_euclid(3.4) - 1.7, 0.18 + 0.75 * odd(k + 0.5));
            for m in 0..4 {
                let q = p + (c.sparks.right * (m as f32 - 1.5) * 0.17 + c.sparks.up * 0.04 * (m % 2) as f32) * half;
                c.sparks.facing(q, half * 0.20, Shape::Glow, cover(paint, 0.65));
            }
        }
    }

    fn keep(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0d0, 1.50), (0x98c4e8, 0.55), (0x5a6a50, 0.50), (0xb4d8ea, 0.88), 0xfff0c0);
        c.look(vec3(0.0, 0.55, 0.0), 0.12 * (c.t * 0.15).sin(), 0.42, 5.4, 5.2);
        self.clouds(c, rgb(0xffffff));
        self.garden(c, [false; 5], true);
        // Two sweep, one pulls weeds, one carries flowers.
        for (n, x, z, turn) in [(3usize, -0.85, 0.75, 0.5f32), (7, 1.05, 0.15, -0.7)] {
            let a = (c.t * 2.4 + n as f32).sin();
            let root = self.keeper(c, n, x, z, turn + 0.12 * a, 0.0, [(0.0, 0.55), (0.0, 0.75)]);
            c.put(&self.old.broom, root * bone(vec3(0.10 + 0.16 * a, 0.24, 0.42), rz(0.22 * a) * rx(-0.35)));
            for m in 0..5 {
                let k = (c.t * 0.75 + m as f32 / 5.0).fract();
                let p = c.to(root.transform_point3(vec3(0.3 * a + 0.5 * k, 0.05 + 0.25 * k, 0.65 + 0.2 * m as f32 * k)));
                c.sparks.facing(p, 0.05 + 0.05 * k, Shape::Petal, cover(rgb(0xc8d070), 1.0 - k));
            }
        }
        let bend = 0.5 + 0.5 * (c.t * 1.1).sin();
        let root = c.root;
        c.root = root * bone(vec3(-2.55, 0.0, -0.75), rx(0.25 * bend));
        self.keeper(c, 1, 0.0, 0.0, -0.6, 0.0, [(0.0, 0.6 + 0.3 * bend), (0.0, 0.5)]);
        c.root = root;
        let walk = (c.t * 0.16).rem_euclid(3.0);
        let person = self.keeper(c, 5, 1.9 - walk, 1.55, -PI / 2.0 + 0.3, 0.04 * (c.t * 6.0).sin().abs(), [(0.0, 0.8), (0.0, 0.8)]);
        for n in 0..5 {
            let p = c.root * person * at(0.07 * (n as f32 - 2.0), 0.66 + 0.05 * (n % 2) as f32, 0.36);
            c.s.draw(&self.moon, p * even(0.055), [[0.95, 0.4, 0.55, 1.0], [1.0, 0.8, 0.3, 1.0]][n % 2]);
        }
        c.flock(&self.bird, 3, vec3(0.0, 2.6, -2.0), 1.6, 0.8);
    }

    /// The keepers in a half circle, and how loud they sing.
    fn singers(&self, c: &mut Shot, loud: f32) {
        for n in 0..8 {
            let a = PI + (n as f32 + 0.5) / 8.0 * PI;
            let (x, z) = (a.cos() * 1.55, a.sin() * 1.05 + 0.25);
            let sway = (c.t * 1.3 + n as f32 * 0.4).sin();
            self.keeper(c, n, x, z, -x * 0.35 + 0.08 * sway, 0.02 * sway.max(0.0) * loud, [(0.10 * loud, 0.35 * loud); 2]);
        }
    }

    fn rings(&self, c: &mut Shot, p: Vec3, wide: f32, k: f32) {
        for n in 0..4 {
            let a = (c.t * 0.22 + n as f32 / 4.0).fract();
            c.sparks.lying(c.to(p) + Vec3::Y * 1.8 * a, wide * (0.3 + 0.9 * a), Vec3::NEG_Z, Shape::Ring(0.04), light(rgb(0xffe0a8), k * (a * PI).sin()));
        }
    }

    fn evening(&self, c: &mut Shot) {
        c.view.mood = mood((0xc0a8ff, 0.80), (0x6474c8, 0.58), (0x463c70, 0.55), (0x3a3a70, 0.90), 0xb0a0ff);
        c.look(vec3(0.0, 0.70, 0.0), 0.10 * (c.t * 0.15).sin(), 0.36, 5.2, 5.4);
        c.stars(50, 1.0);
        self.garden(c, [true; 5], true);
        self.singers(c, 1.0);
        self.rings(c, vec3(0.0, 0.7, -0.2), 1.9, 0.9);
        for n in 0..14 {
            let k = (c.t * 0.10 + odd(n as f32)).fract();
            let a = n as f32 * 1.7 + k;
            c.glow(vec3(a.cos() * (0.5 + k), 0.8 + 2.4 * k, a.sin() * 0.8 - 0.3), 0.09, rgb(0xffe8b0), 1.8 * (k * PI).sin());
        }
    }

    fn last(&self, c: &mut Shot) {
        c.view.mood = mood((0xffd8a4, 1.45), (0x90a8e0, 0.55), (0x5a6058, 0.50), (0xe8c4a4, 0.85), 0xffc080);
        let on = 0.035 * c.t * 2.6 * 0.75;
        Self::frame(c, vec3(0.8, 2.0, 0.0), 0.95);
        c.look(vec3(1.4, 0.4, 0.0), -1.22 - 0.004 * c.t, 0.30, 9.2, 7.4);
        self.sunset(c, rgb(0xffd080), rgb(0x90a0d8));
        c.put(&self.old.wild, Affine3A::IDENTITY);
        for n in 0..3 {
            self.other(c, on + 14.5 * n as f32, -0.8 * n as f32, 0.0, 0.10 + 0.035 * c.t + 0.4 * n as f32, Self::FRESH);
        }
        c.flock(&self.bird, 4, vec3(-0.5, 3.2, 0.0), 2.0, 0.5);
    }

    // ---- the sea ----

    fn dry(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0b8, 1.70), (0xd8c8a0, 0.50), (0x80603c, 0.50), (0xf0dcac, 0.90), 0xffe0a0);
        Self::frame(c, vec3(1.5, 1.8, 0.0), 0.80);
        c.look(vec3(1.2, 0.5, 0.0), -1.27 - 0.003 * c.t, 0.28, 8.0, 7.0);
        let (p, half) = c.sky(0.45, 0.85);
        c.glow(p, half * 0.7, rgb(0xfff0c0), 0.7);
        c.glow(p, half * 0.16, rgb(0xffffe8), 2.0);
        c.put(&self.old.dry, Affine3A::IDENTITY);
        self.other(c, 0.022 * c.t, 0.0, 0.0, 0.35 + 0.012 * c.t, Stroll { nod: 0.55, ..Self::FRESH });
        self.dust(c, 0.0, rgb(0xe8cc98));
        for n in 0..3 {
            self.other(c, 21.0 + 0.16 * c.t + 13.5 * n as f32, -1.5 - n as f32, 0.0, 0.05 * c.t + 0.3 * n as f32, Self::FRESH);
        }
        // Trees that have lost their leaves.
        let bare = tree(false, true);
        for n in 0..14 {
            let k = n as f32;
            let (x, z) = (odd(k) * 22.0 - 8.0, if n % 2 == 0 { 4.0 + 2.0 * odd(k + 0.4) } else { -4.2 - 4.0 * odd(k + 0.4) });
            c.put(&bare, bone(vec3(x, plain(x, z), z), ry(k)) * even(0.8 + 0.5 * odd(k + 0.7)));
        }
    }

    fn sea(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0d0, 1.40), (0x90c0ec, 0.58), (0x48607c, 0.50), (0xa8cce0, 0.88), 0xe0f0ff);
        Self::frame(c, vec3(3.6, 1.2, 0.8), 0.92);
        c.look(vec3(0.0, 0.2, 0.0), 0.46 + 0.006 * c.t, 0.36, 9.4, 7.0);
        c.put(&self.old.shore, Affine3A::IDENTITY);
        // The water sinks while it drinks.
        let level = -0.12 - 0.075 * c.t.min(11.0);
        c.put(&self.old.water, at(0.0, level, 0.0));
        self.other(c, -1.2, 0.0, 0.0, 0.30, Stroll { nod: 1.55, ..Self::FRESH });
        let mouth = vec3(4.9, level, 0.0);
        for n in 0..5 {
            let k = (1.0 - c.t * 0.35 + n as f32 / 5.0).rem_euclid(1.0);
            c.sparks.lying(c.to(mouth + Vec3::Y * 0.06), 0.35 + 2.6 * k, Vec3::NEG_Z, Shape::Ring(0.05), cover(rgb(0xe8f8ff), 0.7 * (1.0 - k)));
        }
        // Ships and two houses drift to its mouth.
        for n in 0..7 {
            let k = n as f32;
            let left = (1.0 - (c.t * 0.055 + odd(k + 0.2) * 0.75)).rem_euclid(1.0);
            let a = -0.9 + 0.36 * k + 0.9 * (1.0 - left);
            let p = mouth + vec3(a.cos(), 0.0, a.sin()) * (0.35 + 4.6 * left);
            let tip = rz(0.12 * (c.t * 1.8 + k).sin()) * rx(0.10 * (c.t * 1.5 + k).cos());
            let size = (left * 6.0).min(1.0);
            if n % 3 == 2 {
                let h = &self.houses[n % 2];
                let root = bone(p - Vec3::Y * 0.08, ry(k) * tip) * even(HOUSE * 1.3 * size);
                c.put(&h.walls, root);
                c.put(&h.gables, root * at(0.0, SIZES[n % 2].1, 0.0));
                self.roofs(c, n % 2, 0, root);
            } else {
                c.put(&self.old.boat, bone(p, ry(-a - 1.2) * tip) * even(0.85 * size));
            }
        }
        // What still stands on the shore.
        for (n, (x, z)) in [(2.3, 4.3), (1.2, 5.0), (0.3, 4.1)].into_iter().enumerate() {
            let root = bone(vec3(x, 0.08, z), ry(0.3 * n as f32 - 0.2)) * even(HOUSE * 1.3);
            c.put(&self.houses[n].walls, root);
            c.put(&self.houses[n].gables, root * at(0.0, SIZES[n].1, 0.0));
            self.roofs(c, n, 0, root);
        }
    }

    /// Both sides of a roof, with 1 for snow on it.
    fn roofs(&self, c: &mut Shot, kind: usize, snow: usize, root: Affine3A) {
        let (w, wall, ridge, _) = SIZES[kind];
        let slope = (ridge + 0.02 - wall).atan2(w + 0.10);
        for side in [0.0, PI] {
            c.put(&self.houses[kind].roof[snow], root * Affine3A::from_quat(ry(side)) * bone(vec3(-w - 0.10, wall - 0.06, 0.0), rz(slope)));
        }
    }

    /// Someone from the shore in the garden, with an axe.
    #[allow(clippy::too_many_arguments)]
    fn angry(&self, c: &mut Shot, n: usize, x: f32, z: f32, turn: f32, hop: f32, up: f32) {
        let root = bone(vec3(x, mound(x, z) + hop, z), ry(turn)) * even(1.75);
        let (body, arm) = &self.folk[n % self.folk.len()];
        c.put(body, root);
        c.put(arm, root * bone(vec3(-0.085, 0.28, 0.0), rz(-0.35)));
        let hold = root * bone(vec3(0.085, 0.28, 0.0), rz(0.35 + 2.2 * up) * rx(-0.4));
        c.put(arm, hold);
        c.put(&self.old.axe, hold * bone(vec3(0.0, -0.19, 0.0), rz(PI) * rx(0.5 - up)) * even(0.62));
    }

    fn climb(&self, c: &mut Shot) {
        c.view.mood = mood((0xffa880, 1.15), (0x7888c8, 0.52), (0x5a4468, 0.50), (0xb88890, 0.85), 0xff9070);
        c.look(vec3(0.0, 0.45, 0.6), 0.10 * (c.t * 0.15).sin() - 0.12, 0.40, 5.2, 5.2);
        self.sunset(c, rgb(0xff9060), rgb(0x6068a8));
        self.garden(c, [true, true, false, false, true], true);
        // They come up over the edge in front, one after the other, and go towards the lamps.
        for n in 0..9 {
            let k = n as f32;
            let way = ((c.t * 0.16 + 0.75 - 0.13 * k) * 1.1).clamp(0.0, 1.0);
            let x = -1.9 + 0.48 * k + 0.25 * (k * 2.3).sin();
            let z = 3.9 - (1.9 + 1.2 * odd(k)) * way;
            let step = if way < 1.0 { 0.05 * (c.t * 7.0 + k).sin().abs() } else { 0.0 };
            let low = -1.2 * (1.0 - ease(way * 3.0));
            self.angry(c, n, x, z, PI + 0.15 * (k * 1.9).sin(), low + step, 0.12 + 0.10 * (c.t * 1.2 + k).sin());
        }
        // Two keepers have seen them.
        self.keeper(c, 7, -0.45, -0.55, 0.1, 0.0, DOWN);
        self.keeper(c, 0, 0.55, -0.75, -0.2, 0.0, [(0.1, 0.5), (0.0, 0.0)]);
    }

    fn axes(&self, c: &mut Shot) {
        c.view.mood = mood((0xff9880, 0.95), (0x5868b0, 0.50), (0x4a3050, 0.52), (0x50344c, 0.90), 0xff7060);
        c.look(vec3(0.0, 0.50, 0.0), 0.0, 0.40, 5.6, 5.4);
        c.stars(24, 0.6);
        self.garden(c, [true, false, true, false, false], true);
        let back = 0.55 * ease(c.t / 2.5);
        for n in 0..7 {
            let k = n as f32;
            let raise = 0.45 + 0.35 * (c.t * 1.6 + k * 1.3).sin();
            self.angry(c, n, -2.1 + 0.34 * (k % 3.0) + 0.45 * back, 1.6 - 0.42 * k + 0.2 * (k * 2.0).sin(), PI / 2.0 + 0.15 * k.sin(), 0.04 * (c.t * 5.0 + k).sin().abs(), raise);
        }
        for n in 0..8 {
            let k = n as f32;
            // They back away, holding up their hands.
            let (x, z) = (0.75 + 0.42 * (k % 3.0) + back, 1.4 - 0.36 * k);
            self.keeper(c, n, x, z, -PI / 2.0 + 0.2 * (k * 1.7).sin(), 0.0, [(0.10, 0.75), (0.10, 0.70)]);
        }
        // The song breaks off.
        self.rings(c, vec3(1.2, 0.7, 0.0), 1.4, (1.0 - ease(c.t / 2.6)) * 0.9);
        // A lamp has fallen over.
        let p = vec3(0.35, 0.10, 0.85);
        c.put(&self.old.lamp, bone(p, rz(1.45) * ry(0.4)));
        c.glow(c.to(p) + vec3(0.25, 0.12, 0.0), 0.8 + 0.10 * (c.t * 9.0).sin(), rgb(0xff8840), 0.7);
        c.view.lamps.push((p + vec3(0.2, 0.4, 0.2), 2.6, rgb(0xff8040)));
    }

    // ---- the way back ----

    fn looks_back(&self, c: &mut Shot) {
        c.view.mood = mood((0xffb890, 1.20), (0x8890d0, 0.52), (0x5a4c68, 0.50), (0xd0a098, 0.82), 0xffa070);
        Self::frame(c, vec3(3.2, 1.9, 0.6), 1.35);
        c.look(vec3(0.6, 0.0, 0.0), 0.62 - 0.006 * c.t, 0.30, 7.2, 6.6);
        self.sunset(c, rgb(0xff9868), rgb(0x7078b8));
        c.put(&self.old.wild, Affine3A::IDENTITY);
        let open = ease((c.t - 0.8) / 2.0) * (1.0 - 0.8 * (-((c.t - 4.2) * 5.0).powi(2)).exp());
        // The head turns to the side where the footprints are.
        let from = c.s.corners.len();
        self.other(c, 0.0, 0.0, 0.0, 0.30, Stroll { open, ..Self::FRESH });
        let eye = c.to(vec3(5.0, 2.55, 0.85));
        c.lit(from, eye + vec3(0.2, 0.1, 0.5), 2.0, rgb(0xffb040), 2.6 * open);
        c.glow(eye, 1.0, rgb(0xffa830), 0.7 * open);
        self.trodden(c);
    }

    /// The footprints beside it, with flat houses in them.
    fn trodden(&self, c: &mut Shot) {
        for n in 0..6 {
            let k = n as f32;
            let (x, z) = (7.0 - 1.45 * k, if n % 2 == 0 { 3.6 } else { 5.2 });
            let y = plain(x, z) + 0.04;
            c.put(&self.old.print, bone(vec3(x, y, z), ry(0.05 * k)));
            for m in 0..3 {
                let a = m as f32 * 2.1 + k;
                let kind = (n + m) % 3;
                c.put(&self.houses[kind].roof[0], bone(vec3(x + 0.30 * a.cos() - 0.1, y + 0.05 + 0.02 * m as f32, z + 0.28 * a.sin()), ry(a) * rz(0.08)) * even(HOUSE * 0.8));
            }
        }
    }

    fn turns(&self, c: &mut Shot) {
        c.view.mood = mood((0xffd8a4, 1.35), (0x90a8e0, 0.55), (0x5a6058, 0.50), (0xe0c0a8, 0.85), 0xffc080);
        Self::frame(c, vec3(1.0, 1.9, 0.0), 0.78);
        c.look(vec3(1.0, 0.4, 0.0), -1.18, 0.32, 9.0, 7.2);
        self.sunset(c, rgb(0xffc080), rgb(0x8898d0));
        c.put(&self.old.wild, Affine3A::IDENTITY);
        let turn = 0.5 + 2.1 * ease(c.t / 13.0);
        self.other(c, 0.0, 0.0, -turn, 0.5 + 0.06 * c.t, Stroll { open: 0.8, ..Self::FRESH });
        self.dust(c, 0.0, rgb(0xc8c090));
        for n in 0..3 {
            self.other(c, 17.0 + 0.10 * c.t + 13.5 * n as f32, -1.0 - n as f32, 0.0, 0.05 * c.t + 0.3 * n as f32, Self::FRESH);
        }
    }

    fn cough(&self, c: &mut Shot) {
        c.view.mood = mood((0xc8ffd8, 0.85), (0x60a088, 0.48), (0x40405c, 0.50), (0x14302c, 0.92), 0x80ffc0);
        c.look(vec3(0.0, 0.9, 0.0), 0.12 * (c.t * 0.2).sin(), 0.42, 6.2, 6.2);
        // Two short ones and a rest.
        let a = c.t.rem_euclid(3.6);
        let puff = |from: f32| if a < from { 0.0 } else { (-(a - from) * 4.0).exp() };
        let j = puff(0.8).max(puff(1.4) * 0.8);
        c.put(&self.chamber, at(0.0, -0.15, -1.0));
        c.put(&self.old.water, at(0.0, 0.08 + 0.10 * j, 0.0));
        let grown = 0.75 + 0.35 * ease(c.t / 8.0);
        for (n, (foe, x, z, turn, k)) in [(Foe::Clam, -1.55, 1.35, 0.5, 1.0), (Foe::Hermit, 0.15, -1.2, 0.1, 0.75), (Foe::Leech, 1.65, 1.15, -0.7, 1.1), (Foe::Leech, 0.35, 1.9, -0.2, 0.9)].into_iter().enumerate() {
            let hop = 0.45 * j * (1.0 + 0.3 * n as f32);
            let pose = BeastPose { time: c.t + n as f32, open: 0.5 + 0.5 * (c.t * 1.1).sin(), ..default() };
            self.beasts.draw(c.s, foe, bone(vec3(x, 0.02 + hop, z), ry(turn)) * even(k * grown), pose, PLAIN);
        }
        for n in 0..30 {
            let k = n as f32;
            let r = (c.t * 0.3 + odd(k)).fract();
            c.glow(vec3(odd(k + 0.3) * 6.0 - 3.0, 0.1 + 3.0 * r, odd(k + 0.6) * 4.0 - 2.5), 0.05 + 0.05 * odd(k + 0.1), rgb(0xa0ffd8), 0.9 * (r * PI).sin());
        }
        c.view.shake = 0.9 * j;
    }

    // ---- the choir ----

    fn choir(&self, c: &mut Shot, props: &Props) {
        c.view.mood = mood((0xa8b8ff, 0.75), (0x5468b8, 0.55), (0x2c2c5c, 0.55), (0x141c3e, 0.95), 0x90a8ff);
        c.look(vec3(0.0, 0.80, 0.0), 0.10 * (c.t * 0.15).sin(), 0.36, 5.2, 5.4);
        c.stars(60, 1.0);
        self.garden(c, [false; 5], false);
        for (n, hex) in SPIRIT_COLORS.into_iter().enumerate() {
            let a = PI + (n as f32 + 0.5) / 8.0 * PI;
            let (x, z) = (a.cos() * 1.6, a.sin() * 1.1 + 0.35);
            let up = ease((c.t - 0.35 * n as f32) / 1.8);
            let p = vec3(x, 0.15 + 0.75 * up + 0.07 * (c.t * 1.4 + n as f32).sin(), z);
            let paint = rgb(hex);
            props.orb(c.s, bone(p, ry(-x * 0.3)) * even(0.55 * up.max(0.05)), c.t + n as f32, crate::props::Orb::Spirit(n as u8));
            c.glow(p, 0.85, paint, 0.6 * up);
            c.sparks.lying(vec3(x, 0.06, z), 0.7, Vec3::NEG_Z, Shape::Glow, light(paint, 0.5 * up));
        }
    }

    fn sisters(&self, c: &mut Shot) {
        c.view.mood = mood((0xe0b0d0, 0.95), (0x7080c8, 0.58), (0x50447a, 0.55), (0x685c94, 0.88), 0xd0a0e0);
        c.look(vec3(0.0, 0.85, 0.0), 0.0, 0.34, 5.3, 5.4);
        c.stars(20, 0.6);
        // A lamp is lit and put out in turn.
        let on = (c.t + 0.6).rem_euclid(3.0) < 1.7;
        self.garden(c, [on, !on, true, false, true], true);
        let t = c.t;
        let hop = |n: f32| 0.05 * (t * 5.0 + n).sin().max(0.0);
        let mad = |n: f32| 0.35 + 0.25 * (t * 4.0 + n).sin();
        self.keeper(c, 0, -0.80, -0.35, 1.0, hop(0.0), [(0.05, 0.5 + mad(0.0)), (0.35 * mad(1.0), 0.2)]);
        self.keeper(c, 1, 0.80, -0.35, -1.0, hop(2.5), [(0.35 * mad(2.0), 0.2), (0.05, 0.5 + mad(3.0))]);
        // Storm sits on a stone at the back and points at a cloud.
        let seat = vec3(0.0, 0.0, -1.55);
        c.put(&self.old.heap, bone(seat + Vec3::Y * 0.25, ry(0.4)) * size(1.1, 2.6, 1.0));
        let root = c.root;
        c.root = root * at(0.0, 1.05, -1.50);
        self.keeper(c, 2, 0.0, 0.0, 0.0, 0.0, [(0.75 + 0.05 * (c.t * 2.0).sin(), 0.0), (0.0, 0.2)]);
        c.root = root;
        for m in 0..5 {
            let q = vec3(0.65 + 0.26 * m as f32, 2.75 + 0.10 * (m % 2) as f32, -1.9);
            c.sparks.facing(q, 0.42, Shape::Glow, cover(rgb(0x8088b0), 0.8));
        }
        for n in 0..12 {
            let k = (c.t * 0.9 + odd(n as f32)).fract();
            c.sparks.facing(vec3(0.6 + 1.15 * odd(n as f32 + 0.3), 2.6 - 1.7 * k, -1.8), 0.05, Shape::Bar(0.25), cover(rgb(0xa8c8ff), 0.8 * (1.0 - k)));
        }
    }

    fn shed(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0d0, 1.50), (0x98c4e8, 0.55), (0x5a6a50, 0.50), (0xb4d8ea, 0.88), 0xfff0c0);
        c.look(vec3(0.0, 0.62, 0.0), 0.08 * (c.t * 0.15).sin(), 0.40, 5.4, 5.4);
        self.clouds(c, rgb(0xffffff));
        self.garden(c, [false; 5], true);
        // The shed. One wants its door open, the other shut.
        let root = bone(vec3(0.0, 0.0, -1.35), Quat::IDENTITY) * even(1.45);
        let h = &self.houses[1];
        c.put(&h.walls, root);
        c.put(&h.gables, root * at(0.0, SIZES[1].1, 0.0));
        self.roofs(c, 1, 0, root);
        let swing = 0.55 + 0.50 * (c.t * 1.7).sin();
        let hinge = root * bone(vec3(-SIZES[1].0 * 0.42 - 0.125, 0.0, SIZES[1].3 * 0.5 + 0.04), ry(-swing));
        let door = block(vec3(0.25, 0.46, 0.04), rgb(0xa8714a)).at(0.125, 0.23, 0.0);
        c.put(&door, hinge);
        self.keeper(c, 3, -1.15, -0.25, 2.4, 0.0, [(0.0, 0.7 + 0.3 * swing), (0.15, 0.2)]);
        self.keeper(c, 6, 0.35, -0.10, -2.4, 0.0, [(0.3 * swing, 0.3), (0.0, 1.0 - 0.3 * swing)]);
        c.put(&self.old.heap, bone(vec3(-1.95, 0.0, -0.75), ry(0.6)));
        let hive = vec3(1.30, 0.0, -0.75);
        c.put(&self.old.hive, bone(hive, ry(-0.3)));
        for n in 0..9 {
            let a = c.t * (1.6 + 0.4 * odd(n as f32)) + n as f32 * 1.3;
            let p = hive + vec3(a.cos() * 0.45, 0.45 + 0.25 * (a * 1.7).sin(), a.sin() * 0.40);
            c.sparks.facing(p, 0.035, Shape::Disc, cover(rgb(0xffc030), 1.0));
        }
        // Bone mends a crack and leaves the end of it to the birds. Blood binds an arm.
        let crack = tube(&[(vec3(-2.1, 0.0, 1.25), 0.03), (vec3(-1.6, 0.03, 1.45), 0.08), (vec3(-1.2, 0.03, 1.35), 0.08), (vec3(-0.75, 0.02, 1.55), 0.02)], 4, INK);
        c.put(&crack, at(0.0, -0.04, 0.0));
        let knock = (c.t * 3.2).sin().max(0.0);
        self.keeper(c, 4, -1.95, 0.75, 0.6, 0.0, [(0.0, 0.5 + 0.4 * knock), (0.0, 0.4)]);
        let bird = bone(vec3(-0.95, 0.10, 1.40), ry(-0.8 + 0.3 * (c.t * 1.4).sin())) * even(0.75);
        c.put(&self.bird[0], bird);
        self.keeper(c, 5, 0.85, 1.05, 0.9, 0.0, [(0.0, 0.65), (0.0, 0.75)]);
        self.keeper(c, 1, 1.50, 1.25, -1.2, 0.0, [(0.0, 0.8), (0.0, 0.0)]);
    }

    fn alone(&self, c: &mut Shot) {
        c.view.mood = mood((0xb8a8ff, 0.75), (0x5c68b8, 0.55), (0x383060, 0.55), (0x2c2c58, 0.93), 0xb098ff);
        c.look(vec3(0.0, 0.55, 0.3), 0.30 + 0.008 * c.t, 0.34, 4.6 - 0.4 * ease(c.t / 9.0), 4.6);
        c.stars(50, 0.9);
        self.garden(c, [false, false, false, true, false], false);
        // She sits by herself with her head down, away from the other seven.
        let root = c.root;
        c.root = root * bone(vec3(0.35, -0.16, 0.95), rx(0.20 + 0.02 * (c.t * 1.1).sin()));
        self.keeper(c, 7, 0.0, 0.0, 0.35, 0.0, [(0.0, 0.45), (0.0, 0.45)]);
        c.root = root;
        c.lit(0, vec3(0.6, 1.2, 1.9), 2.6, rgb(0xd0b8ff), 1.6);
        for n in 0..7 {
            let k = n as f32;
            self.keeper(c, n, -1.9 + 0.55 * k, -2.0 - 0.35 * (k * 1.3).sin().abs(), 2.9 + 0.3 * (k * 2.1).sin(), 0.0, DOWN);
        }
    }

    // ---- the Hill ----

    fn lies_down(&self, c: &mut Shot) {
        c.view.mood = mood((0xffc090, 1.25), (0x8894d4, 0.52), (0x5a5068, 0.48), (0xdca890, 0.85), 0xffa870);
        Self::frame(c, vec3(0.8, 1.2, 0.0), 0.95);
        c.look(vec3(0.0, 0.3, 0.0), 0.48 + 0.006 * c.t, 0.28, 9.2, 7.2);
        self.sunset(c, rgb(0xffb070), rgb(0x7880c0));
        c.put(&self.old.wild, Affine3A::IDENTITY);
        let sink = ease(c.t / 11.0);
        let open = 0.7 * (1.0 - ease((c.t - 7.0) / 4.0));
        self.other(c, 0.0, 0.0, 0.0, 0.40, Stroll { open, nod: 0.25 * sink, sink: 0.90 * sink, green: true });
        if c.t > 1.0 {
            self.dust(c, 0.0, rgb(0xe0c8a0));
        }
        c.flock(&self.bird, 4, vec3(0.0, 3.4, 0.0), 2.2, 0.5);
    }

    fn settles(&self, c: &mut Shot) {
        c.view.mood = mood((0xfff0d0, 1.50), (0x90bcec, 0.55), (0x5a6a58, 0.50), (0xa8cce4, 0.88), 0xfff0c8);
        Self::frame(c, vec3(3.0, 0.5, 2.0), 1.15);
        c.look(vec3(0.3, 0.3, 0.3), 0.42 + 0.008 * c.t, 0.36, 8.4, 6.6);
        let built = 1.5 + 0.85 * c.t;
        let look = Look { evening: false, built, ..Self::WHOLE };
        self.lying(c, look, 0.0);
        self.village(c, look, false);
        self.wood(c, false);
        for (n, house) in [0usize, 1, 3, 4, 6].into_iter().enumerate() {
            if built > house as f32 + 1.5 {
                self.chimneys(c, &[house], rgb(0xffffff), 0.4);
            }
            let (x, z, ..) = VILLAGE[house];
            let p = vec3(x - 0.15 + 0.08 * n as f32, 0.0, z + 0.42);
            if built > house as f32 {
                self.person(c, n, p.with_y(land(p.x, p.z, false)), 0.4 * (c.t * 0.7 + n as f32).sin(), 0.0, 0.5 + 0.5 * (c.t * 3.0 + n as f32).sin());
            }
        }
        c.flock(&self.bird, 4, vec3(-1.5, 2.9, 0.0), 2.0, 0.55);
    }

    fn dream(&self, c: &mut Shot) {
        c.view.mood = mood((0xa8b8ff, 0.80), (0x5468b8, 0.55), (0x2c2c5c, 0.55), (0x141c3e, 0.93), 0x80b0ff);
        Self::frame(c, vec3(2.8, 0.7, 1.2), 1.05);
        let j = jolt(c.t, 1.4, 3.6);
        c.look(vec3(0.0, 0.4, 0.0), 0.58 + 0.006 * c.t, 0.34, 8.6, 7.0);
        c.stars(50, 1.0);
        let fall = |from: f32| ((c.t - from) * 1.9).clamp(0.0, 1.0).powi(2);
        let look = Look { season: Season::Winter, bare: true, fallen: [fall(1.45), fall(5.05)], ..Self::WHOLE };
        let root = c.root;
        c.root = root * at(0.0, 0.015 * j * (c.t * 45.0).sin(), 0.0);
        self.lying(c, look, (c.t * 0.9).sin());
        self.village(c, look, false);
        c.root = root;
        self.wood(c, true);
        self.windows(c, 0.5);
        // The sea of the dream: waves over the shell, and small ships on them.
        let blue = rgb(0x58b8ff);
        for n in 0..4 {
            let y = 3.0 + 0.38 * n as f32;
            for m in 0..26 {
                let x = (m as f32 / 26.0 - 0.5) * 7.4;
                let p = vec3(x + 0.2, y + 0.16 * (x * 1.9 + c.t * (1.1 + 0.2 * n as f32) + n as f32 * 1.7).sin(), 0.25 * n as f32 - 0.6);
                let fade = 1.0 - (x / 3.9).powi(2);
                let p = c.to(p);
                c.glow(p, 0.26, blue, 0.55 * fade);
            }
        }
        for n in 0..3 {
            let x = -2.0 + 1.9 * n as f32 + 0.25 * c.t * 0.4;
            let p = bone(vec3(x, 4.15 + 0.16 * (x * 1.9 + c.t * 1.7 + 5.1).sin(), 0.0), rz(0.16 * (c.t * 1.2 + n as f32).cos())) * even(0.75);
            c.s.draw(&self.old.boat, c.root * p, [0.35, 0.70, 1.0, 0.75]);
        }
        c.view.shake = 0.5 * j;
    }

    /// Everyone at the well, and the hero who will go down.
    pub(super) fn asked(&self, c: &mut Shot, models: &Models, hero: (Kind, u8, u8)) {
        c.view.mood = mood((0xf0f0ff, 1.05), (0x9cb2e0, 0.55), (0x5a5a80, 0.50), (0x9aa6c0, 0.85), 0xd8e0ff);
        c.look(vec3(0.0, 0.70, 0.0), 0.10 + 0.006 * c.t, 0.30, 5.0 - 0.3 * ease(c.t / 9.0), 5.4);
        c.put(&self.old.snow, Affine3A::IDENTITY);
        // The Hill behind them.
        c.put(&self.titan.shell[1], at(-3.0, -3.2, -26.0) * even(4.2));
        c.put(&self.well[1], bone(vec3(0.0, plain(0.0, -0.9), -0.9), ry(0.12)) * even(0.72));
        for (n, (x, z, turn)) in [(-3.0, -4.0, 0.5), (3.1, -3.6, -0.45), (0.9, -6.2, 0.1), (-5.6, -2.0, 0.8)].into_iter().enumerate() {
            let root = bone(vec3(x, plain(x, z), z), ry(turn)) * even(1.7);
            let h = &self.houses[n % 3];
            c.put(&h.walls, root);
            c.put(&h.panes, root);
            c.put(&h.gables, root * at(0.0, SIZES[n % 3].1, 0.0));
            self.roofs(c, n % 3, 1, root);
        }
        let from = c.s.corners.len();
        // The hero steps out of the crowd to the well.
        let k = ease((c.t - 0.8) / 2.0);
        let place = vec2(1.15, 0.75).lerp(vec2(0.35, 0.40), k);
        let moving = (k * PI).sin();
        let pose = Pose { time: c.t, steps: k * 1.4, speed: 0.6 * moving, ..default() };
        models.hero_in(c.s, hero.0, hero.1, hero.2, bone(vec3(place.x, plain(place.x, place.y), place.y), ry(-0.95 * moving + 0.10 * k)) * even(0.70), pose, PLAIN);
        // The digger holds up his lamp.
        let man = bone(vec3(-0.75, plain(-0.75, 0.05), 0.05), ry(0.85)) * even(0.90);
        c.put(&self.under.digger, man);
        let hand = vec3(0.24, 0.60, 0.34);
        for (a, b) in [(vec3(0.17, 0.60, 0.05), hand), (vec3(-0.17, 0.60, 0.05), vec3(-0.30, 0.34, 0.12))] {
            c.put(&self.folk[3].1, man * span(b, a, 1.7) * at(0.0, 0.95, 0.0) * size(1.0, 5.0, 1.0));
        }
        let lamp = man * bone(hand + vec3(0.0, 0.02, 0.06), rz(0.12 * (c.t * 1.6).sin()));
        c.put(&self.under.lamp, lamp * even(0.75));
        let shine = lamp.transform_point3(vec3(0.0, -0.22, 0.0));
        c.glow(shine, 0.65, rgb(0xffc060), 0.6);
        c.lit(from, shine + Vec3::Z * 0.2, 1.8, rgb(0xffc070), 2.0);
        for (n, (x, z)) in [(-1.75, 0.35), (-1.45, -0.65), (1.35, -0.60), (1.75, 0.15), (-1.05, 1.15), (1.95, 0.95)].into_iter().enumerate() {
            let to = place - vec2(x, z);
            let cheer = ease((c.t - 2.6 - 0.2 * n as f32) / 0.6) * if n % 2 == 0 { 0.8 } else { 0.25 };
            let root = c.root;
            c.root = root * at(x, plain(x, z), z) * even(1.75 / HOUSE);
            self.person(c, n, Vec3::ZERO, to.x.atan2(to.y), 0.04 * cheer * (c.t * 6.0 + n as f32).sin().abs(), cheer);
            c.root = root;
        }
        c.snowfall(80, 9.0, 7.0, 8.0, 0.030, Vec3::ZERO);
    }

    // ---- the ending of the song ----

    fn cave(&self, c: &mut Shot) {
        c.view.mood = mood((0xffd8c0, 0.85), (0x8878c0, 0.45), (0x54385c, 0.52), (0x1c1020, 0.93), 0xffa080);
        c.put(&self.old.cave, Affine3A::IDENTITY);
    }

    fn hung(&self, c: &mut Shot, p: Vec3) {
        c.put(&self.under.lamp, bone(p, rz(0.06 * (c.t * 1.3).sin())));
        let shine = p - Vec3::Y * 0.3;
        c.glow(shine, 1.0, rgb(0xffc060), 0.6);
        c.view.lamps.push((shine + Vec3::Z * 0.4, 4.5, rgb(0xffb860)));
        c.lit(0, shine + Vec3::Z * 0.7, 3.6, rgb(0xffc070), 2.2);
    }

    fn days(&self, c: &mut Shot, props: &Props) {
        c.look(vec3(0.0, 1.25, 0.0), 0.14 * (c.t * 0.15).sin(), 0.22, 4.7, 5.2);
        self.cave(c);
        props.climber(c.s, bone(vec3(0.35, 0.02, 0.15), ry(0.25 + 0.15 * (c.t * 0.5).sin())) * even(1.15), c.t, 0.0);
        self.hung(c, vec3(-0.95, 1.55, 0.0));
        c.put(&self.under.rope, span(vec3(-0.95, 1.55, 0.0), vec3(-0.95, 6.0, 0.0), 0.02));
        let beat = thump(c.t, 1.8);
        c.sparks.quad(vec3(0.0, 1.8, -1.0), Vec3::X * 4.0, Vec3::Y * 3.0, Shape::Glow, light(rgb(0xff3a28), 0.12 * beat));
    }

    /// The eight spirits around a place, and how far the song has come.
    fn around(&self, c: &mut Shot, props: &Props, middle: Vec3) {
        for (n, hex) in SPIRIT_COLORS.into_iter().enumerate() {
            let a = PI * (1.04 + 0.92 * n as f32 / 7.0);
            let p = middle + vec3(a.cos() * 1.85, 0.75 - a.sin() * 1.05 + 0.08 * (c.t * 1.5 + n as f32 * 1.3).sin(), -0.35);
            props.orb(c.s, bone(p, ry(-a.cos() * 0.5)) * even(0.46), c.t + n as f32, crate::props::Orb::Spirit(n as u8));
            c.glow(p, 0.75, rgb(hex), 0.55);
        }
    }

    fn ending(&self, c: &mut Shot, props: &Props) {
        c.look(vec3(0.0, 1.25, 0.0), 0.12 * (c.t * 0.15).sin(), 0.22, 4.9, 5.2);
        self.cave(c);
        props.climber(c.s, bone(vec3(0.0, 0.02, 0.35), ry(0.10 + 0.10 * (c.t * 0.9).sin())) * even(1.15), c.t, 0.0);
        self.hung(c, vec3(1.45, 1.30, 0.55));
        self.around(c, props, Vec3::Y * 0.15);
        self.rings(c, vec3(0.0, 0.9, 0.4), 1.3, 0.8);
    }

    fn whole(&self, c: &mut Shot, models: &Models, props: &Props, hero: (Kind, u8, u8)) {
        c.look(vec3(0.0, 1.20, 0.0), 0.12 * (c.t * 0.15).sin(), 0.24, 4.9, 5.2);
        self.cave(c);
        let from = c.s.corners.len();
        let pose = Pose { time: c.t, cast: 0.25 + 0.10 * (c.t * 1.9).sin(), ..default() };
        models.hero_in(c.s, hero.0, hero.1, hero.2, bone(vec3(-0.35, 0.02, 0.45), ry(0.25)) * even(0.72), pose, PLAIN);
        props.climber(c.s, bone(vec3(0.75, 0.02, 0.30), ry(-0.35)) * even(1.05), c.t, 0.0);
        c.lit(from, vec3(0.3, 1.8, 2.2), 3.6, rgb(0xffe0b0), 1.8);
        self.around(c, props, Vec3::Y * 0.2);
        self.rings(c, vec3(-0.1, 1.0, 0.4), 2.0, 1.0);
    }
}
