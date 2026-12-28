//! What the ground of each world does by itself. It hurts creatures as well as heroes, and shows itself first.

use crate::{foes::turned, math::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HazardKind {
    /// The Shell: loose plates that fall away under whoever steps on them, and come back.
    Plates,
    /// The Lungs: wind that blows one way and then the other.
    Wind,
    /// The Gut: pools of acid that rise and fall.
    Tides,
    /// The Heart: a ring that runs out from the middle at every strong beat.
    Beat,
}
/// The hazard of each world.
pub const HAZARDS: [HazardKind; 4] = [HazardKind::Plates, HazardKind::Wind, HazardKind::Tides, HazardKind::Beat];

impl HazardKind {
    pub fn info(self) -> (&'static str, &'static str) {
        [
            ("Loose plates", "Plates crack when someone steps on them, fall a second later and come back after 4 seconds. Falling hurts"),
            ("The breath", "Wind pushes everyone and every shot one way, then the other. Arrows on the ground show it first"),
            ("Tides", "Pools of acid grow and shrink. The outer line shows how far they come"),
            ("The strong beat", "A ring runs out from the middle. Walk through one of its two gaps"),
        ][self as usize]
    }
}

/// What a plate is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plate {
    Whole,
    /// Falls after this many ticks.
    Cracked(u16),
    /// A hole for this many ticks more. Nobody can walk through it.
    Gone(u16),
}

/// A plate or a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spot {
    pub at: V,
    /// A plate's size, or how far a pool comes when it is highest.
    pub radius: i32,
    /// Only plates change it.
    pub plate: Plate,
    /// Where in its tide a pool is, in ticks ahead of the others.
    pub ahead: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Hazard {
    pub kind: HazardKind,
    /// Plates or pools. Empty for wind and beat.
    pub spots: Vec<Spot>,
    /// The first direction of the wind, or of the gaps of the next ring.
    pub dir: V,
    /// Ticks since the room's fight began.
    pub clock: u32,
}

pub const PLATE_CRACKS: u16 = 20;
pub const PLATE_GONE: u16 = 80;
/// Ticks of calm, of warning and of wind. Then the same the other way.
pub const WIND: [u32; 3] = [110, 30, 60];
/// How far wind carries someone in a tick.
pub const WIND_PUSH: i32 = 95;
pub const TIDE: u32 = 240;
/// Ticks between two strong beats, and of warning before the ring runs.
pub const BEAT: u32 = 260;
pub const BEAT_WARN: u16 = 44;

/// Wind as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    Calm,
    /// About to blow in this direction, after this many ticks.
    Soon(V, u32),
    /// Blows in this direction for this many ticks more.
    Blows(V, u32),
}

impl Hazard {
    pub fn wind(&self) -> Wind {
        if self.kind != HazardKind::Wind {
            return Wind::Calm;
        }
        let round = WIND.iter().sum::<u32>();
        let dir = if (self.clock / round).is_multiple_of(2) { self.dir } else { -self.dir };
        let now = self.clock % round;
        if now < WIND[0] {
            Wind::Calm
        } else if now < WIND[0] + WIND[1] {
            Wind::Soon(dir, WIND[0] + WIND[1] - now)
        } else {
            Wind::Blows(dir, round - now)
        }
    }

    /// How far a pool reaches now: from a third of its radius up to all of it.
    pub fn reach(&self, spot: &Spot) -> i32 {
        self.reach_at(spot, self.clock)
    }

    pub fn reach_at(&self, spot: &Spot, clock: u32) -> i32 {
        let now = ((clock + spot.ahead as u32) % TIDE) as i32;
        let up = TIDE as i32 / 2 - (now - TIDE as i32 / 2).abs();
        spot.radius / 3 + spot.radius * 2 / 3 * up / (TIDE as i32 / 2)
    }

    /// Where the gaps of beat number `n` lie.
    pub fn gap(&self, n: u32) -> V {
        turned(self.dir, (n * 65 % 360) as i32)
    }
}
