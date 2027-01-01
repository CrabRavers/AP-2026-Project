#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

//! The Cartographer: a privileged spectator that draws the Archipelago and
//! drives the game (pause, resume, step, change mode or deadline, expire a
//! turn, dump).
//!
//! The harness attaches it by creating the two channels (see [`channel_pair`]),
//! keeping the Admiralty's ends and calling [`run`] with the other two plus a
//! [`Setup`]. The game does not depend on it: with no Cartographer the harness
//! simply does not call [`run`].

mod actions;
mod app;
mod link;
mod model;
mod ui;

pub use app::{Cartographer, run};
use common::{
    geometry::Cell,
    shared::{Params, Seed},
};
pub use link::{AdmiraltyEnd, CartographerEnd, channel_pair};

use crate::model::map_snapshot::MapSnapshot;

/// What the harness knows about the game and the Cartographer needs before the first state:
/// the messages from the Admiralty only carry what changes from round to round.
#[derive(Debug, Clone)]
pub struct Setup {
    /// Every numeric rule of the game.
    pub params: Params,
    /// The terrain of the whole sea.
    pub map: MapSnapshot,
    /// Where the Treasure lies, if the harness can say. Without it the map shows no Treasure.
    pub treasure: Option<Cell>,
    /// Seed of the wind, to know which way it blows in any round.
    pub weather_seed: Seed,
}
