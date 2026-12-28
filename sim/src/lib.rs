//! The rules of the game and the protocol that keeps phones in step.
//!
//! Every phone runs `Sim` on the same inputs and must get the same result, so this crate only uses whole numbers, its
//! own seeded random numbers, and collections with a fixed order.

#![allow(clippy::too_many_arguments)]

pub mod arts;
pub mod bot;
#[cfg(test)]
mod checks;
pub mod events;
pub mod feats;
pub mod foes;
pub mod gifts;
pub mod goals;
mod harm;
pub mod hazards;
pub mod heroes;
pub mod math;
mod minds;
pub mod net;
pub mod omens;
pub mod rooms;
pub mod run;
mod sim;

pub use heroes::Kind;
pub use math::V;
pub use sim::*;
