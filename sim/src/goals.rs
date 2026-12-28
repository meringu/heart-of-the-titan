//! Fights with something else to do than taking everyone down.

use crate::math::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Goal {
    /// An ordinary fight: every wave.
    #[default]
    None,
    /// Stand in a circle until it is full.
    Hold,
    /// Break three nests.
    Nests,
    /// Walk with someone who carries a lantern.
    Light,
    /// Catch one creature before it is gone.
    Hunt,
    /// Land few hits.
    Quiet,
}

/// The goals a door can show.
pub const GOALS: [Goal; 5] = [Goal::Hold, Goal::Nests, Goal::Light, Goal::Hunt, Goal::Quiet];

impl Goal {
    /// Name and text.
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Goal::None => ("Fight", "Take down every wave"),
            Goal::Hold => ("Hold the circle", "Stand in the circle until it is full. It empties while nobody is in it. Then all creatures leave"),
            Goal::Nests => ("Break the nests", "Three nests hatch creatures until you break them"),
            Goal::Light => ("Walk with the light", "A climber with a lantern crosses the room. 20 marrow if the light gets there, 60 if nothing hit it"),
            Goal::Hunt => ("Catch it", "The marked creature runs from you and heals the others. Catch it in 35 seconds for 40 marrow and a better gift"),
            Goal::Quiet => ("Keep it quiet", "Every hit you land is heard, and being hit counts as 5. Stay under the line and the Titan sleeps deeper: 130 of 1000"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fate {
    #[default]
    Open,
    Reached,
    Missed,
}

/// The goal of the room, and how far it has got.
#[derive(Clone, Debug, Default, Hash)]
pub struct Task {
    pub goal: Goal,
    pub fate: Fate,
    /// Hold: the middle of the circle. Light: where its bearer is.
    pub at: V,
    /// Hold: the size of the circle. Light: how big its bearer is.
    pub radius: i32,
    /// Hold: ticks filled. Nests: how many are broken. Light: distance walked. Quiet: hits heard.
    pub progress: i32,
    /// What `progress` has to reach, or, for Quiet, stay under.
    pub full: i32,
    /// Light: the health of its bearer.
    pub hp: i32,
    pub max: i32,
    /// Light: which way its bearer looks.
    pub face: V,
    /// Hunt: ticks left.
    pub left: u32,
    /// Hunt: the marked creature.
    pub foe: Option<u16>,
    /// Light: the corners of the way still ahead.
    pub(crate) route: Vec<V>,
}
