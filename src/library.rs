//! Every model the game moves, in one texture. It is sent once. After that a frame only says which corners it wants, and
//! where each part stands, and the vertex shader in part.wesl puts them together.

use crate::{
    creatures::dressed,
    moving::{self, Sheet},
    shapes::{Clay, Corner, Paint},
};
use bevy::{math::Affine3A, prelude::*};
use half::f16;
use std::{cell::RefCell, collections::HashMap, f32::consts::PI};

/// Corners in a row of the texture, and rows.
pub const WIDE: u32 = 1024;
pub const ROWS: u32 = 800;
/// Parts in a row of their texture, with four dots each, and rows.
const PARTS_WIDE: usize = 256;
pub const PART_ROWS: u32 = 16;
const MOST_PARTS: usize = PARTS_WIDE * PART_ROWS as usize - 1;

#[derive(Default)]
struct Library {
    /// How many corners are taken. The first one is never used: 0 stands for nothing.
    used: u32,
    /// Models in other colours, by the place of the first and the number of the skin.
    dressed: HashMap<(u32, u8), (u32, u32)>,
    /// Goes up when the library starts over. Places from before don't count any more.
    edition: u32,
    full: bool,
}

thread_local! {
    static LIBRARY: RefCell<Library> = RefCell::new(Library { used: 1, ..Default::default() });
}

fn store(corners: &[Corner]) -> (u32, u32) {
    LIBRARY.with_borrow_mut(|l| {
        let n = corners.len() as u32;
        if l.used + n > WIDE * ROWS {
            l.full = true;
            return (0, 0);
        }
        let from = l.used;
        l.used += n;
        let shade = shading(corners);
        let mut bytes = Vec::with_capacity(corners.len() * 16);
        for (c, (light, thin)) in corners.iter().zip(shade) {
            let half = |v: f32| f16::from_f32(v).to_bits() as u32;
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
            let sign = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8 as u32;
            // Square roots keep the dark colours apart.
            let part = |v: f32, steps: f32| ((v.clamp(0.0, 2.0) / 2.0).sqrt() * steps).round() as u32;
            let words = [
                half(c.at.x) | half(c.at.y) << 16,
                half(c.at.z) | byte(light) << 16 | byte(thin) << 24,
                sign(c.normal.x) | sign(c.normal.y) << 8 | sign(c.normal.z) << 16 | byte(c.paint[3] / 4.0) << 24,
                part(c.paint[0], 2047.0) | part(c.paint[1], 2047.0) << 11 | part(c.paint[2], 1023.0) << 22,
            ];
            words.iter().for_each(|w| bytes.extend_from_slice(&w.to_le_bytes()));
        }
        moving::send(Sheet::Models, from, &bytes);
        (from, n)
    })
}

/// Empties the library when a model didn't fit, or when it is half full and `calm` says that nobody would notice.
/// Models move in again when they are drawn. All scenes and all skins together are more than there is room for.
/// Only for when nothing is on the stage. Says whether it did.
pub fn tidy(calm: bool) -> bool {
    LIBRARY.with_borrow_mut(|l| {
        let now = l.full || (calm && l.used > WIDE * ROWS / 2);
        if now {
            *l = Library { used: 1, edition: l.edition + 1, ..Default::default() };
        }
        now
    })
}

fn place_of(clay: &Clay) -> u32 {
    let (edition, place) = clay.slot.get();
    if LIBRARY.with_borrow(|l| l.edition == edition) { place } else { 0 }
}

/// Where a model is, as its first corner and how many it has. It moves in when it is first asked for.
fn find(clay: &Clay) -> (u32, u32) {
    let mut place = place_of(clay);
    if place == 0 && !clay.corners.is_empty() {
        place = store(&clay.corners).0;
        clay.slot.set((LIBRARY.with_borrow(|l| l.edition), place));
    }
    (place, if place == 0 { 0 } else { clay.corners.len() as u32 })
}

/// Brings a model in before anyone asks for it. Gives how many corners that was, or 0 when it was there already.
pub fn prepare(clay: &Clay) -> usize {
    if place_of(clay) > 0 {
        return 0;
    }
    find(clay).1 as usize
}

/// The same in the colours of a skin.
fn find_dressed(clay: &Clay, skin: u8) -> (u32, u32) {
    let key = (find(clay).0, skin);
    if let Some(found) = LIBRARY.with_borrow(|l| l.dressed.get(&key).copied()) {
        return found;
    }
    let corners: Vec<Corner> = clay.corners.iter().map(|c| Corner { paint: dressed(c.paint, c.normal, skin), ..*c }).collect();
    let found = store(&corners);
    if found.1 == 0 {
        return find(clay);
    }
    LIBRARY.with_borrow_mut(|l| l.dressed.insert(key, found));
    found
}

/// For each corner how much light reaches it past the rest of the model, and how thin the model is there.
///
/// Every triangle counts as a small disc that hides a part of the sky. Large models use only some of theirs.
pub fn shading(corners: &[Corner]) -> Vec<(f32, f32)> {
    const MOST: usize = 90;
    let count = corners.len() / 3;
    let step = count.div_ceil(MOST).max(1);
    let discs: Vec<(Vec3, Vec3, f32)> = corners
        .as_chunks::<3>()
        .0
        .iter()
        .skip(step / 2)
        .step_by(step)
        .map(|t| {
            let area = (t[1].at - t[0].at).cross(t[2].at - t[0].at).length() * 0.5;
            ((t[0].at + t[1].at + t[2].at) / 3.0, t[0].normal, area * step as f32)
        })
        .collect();
    corners
        .iter()
        .map(|c| {
            let (mut hidden, mut thick) = (0.0, f32::MAX);
            for (at, normal, area) in &discs {
                let way = at - c.at;
                let d2 = way.length_squared() + 1e-5;
                let up = way.dot(c.normal);
                if up > 0.0 {
                    let slant = up * way.dot(*normal).abs() / d2;
                    hidden += area * slant / (PI * d2 + area);
                } else if normal.dot(c.normal) < -0.3 && d2 - up * up < area * 1.5 {
                    thick = thick.min(-up);
                }
            }
            ((-1.15 * hidden).exp().max(0.3), 1.0 - (thick / 0.16).min(1.0))
        })
        .collect()
}

/// What goes on with a part, each from 0 to 1.
#[derive(Clone, Copy, Default)]
pub struct Ills {
    /// How far it has fallen to pieces.
    pub crumble: f32,
    pub frost: f32,
    pub burn: f32,
    pub venom: f32,
}

/// The surface of a part: a layer of the texture in grain.rs.
#[derive(Clone, Copy, Default, PartialEq)]
#[repr(u8)]
pub enum Grain {
    #[default]
    Fur,
    Shell,
    Skin,
    Folds,
    Muscle,
    Stone,
}

impl Grain {
    /// What the Titan is made of in each world.
    pub fn of(world: usize) -> Self {
        [Grain::Shell, Grain::Skin, Grain::Folds, Grain::Muscle][world.min(3)]
    }
}

/// The parts that stand on the stage in one frame.
#[derive(Default)]
pub struct Stage {
    /// Four bytes for each corner: its number in the library, and the number of its part in the highest 12 bits.
    pub corners: Vec<u8>,
    parts: Vec<u8>,
    count: usize,
    /// For everything drawn from now on.
    pub grain: Grain,
    pub ills: Ills,
    /// Other colours for a hero: 0 for its own, then the skins in creatures.rs.
    pub skin: u8,
}

impl Stage {
    pub fn clear(&mut self) {
        self.corners.clear();
        self.parts.clear();
        self.count = 0;
        (self.grain, self.ills) = Default::default();
    }

    /// `tint` colours the part by its alpha.
    pub fn draw(&mut self, clay: &Clay, at: Affine3A, tint: Paint) {
        let (from, n) = match self.skin {
            0 => find(clay),
            skin => find_dressed(clay, skin),
        };
        if n == 0 || self.count >= MOST_PARTS || self.ills.crumble >= 1.0 {
            return;
        }
        let part = (self.count as u32) << 20;
        self.count += 1;
        self.corners.reserve(n as usize * 4);
        self.corners.extend((from..from + n).flat_map(|i| (i | part).to_le_bytes()));
        let m = at.matrix3;
        for (row, t) in [(m.row(0), at.translation.x), (m.row(1), at.translation.y), (m.row(2), at.translation.z)] {
            for v in [row.x, row.y, row.z, t] {
                self.parts.extend_from_slice(&v.to_le_bytes());
            }
        }
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        self.parts.extend(tint.map(byte));
        let i = self.ills;
        self.parts.extend([i.crumble, i.frost, i.burn, i.venom].map(byte));
        self.parts.extend([self.grain as u8, 0, 0, 0]);
        self.parts.extend_from_slice(&[0; 4]);
    }

    /// Hands the parts over to be drawn.
    pub fn send(&self) {
        moving::send(Sheet::Parts, 0, &self.parts);
    }
}
