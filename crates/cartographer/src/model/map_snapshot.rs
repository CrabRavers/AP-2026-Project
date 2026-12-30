//! The Cartographer's own copy of the map.
//!
//! The Protocol only defines the `Map` trait, which cannot be stored or sent between
//! threads as a concrete type. This keeps just what is not clear water, so its size
//! follows the number of obstacles and not the size of the sea.

use std::collections::BTreeMap;

use common::geometry::{Cell, Map, Terrain};

/// The terrain of the whole sea, stored sparsely.
///
/// Any cell inside the radius that is not listed is clear water.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MapSnapshot {
    radius: u32,
    features: BTreeMap<Cell, Terrain>,
}

impl MapSnapshot {
    /// Builds a map of the given radius. `Terrain::Clear` entries are dropped.
    #[must_use]
    pub fn new(radius: u32, features: impl IntoIterator<Item = (Cell, Terrain)>) -> Self {
        let features = features.into_iter().filter(|(_, t)| *t != Terrain::Clear).collect();
        Self { radius, features }
    }

    /// Copies a shared `Map` once, at the start of the game.
    #[must_use]
    pub fn from_map(map: &impl Map) -> Self {
        let radius = map.radius();
        Self::new(
            radius,
            Cell { q: 0, r: 0 }
                .disc(radius)
                .filter_map(|c| map.terrain(c).map(|t| (c, t))),
        )
    }

    /// Archipelago radius.
    #[must_use]
    pub fn radius(&self) -> u32 {
        self.radius
    }

    /// Whether `cell` is inside the hexagonal sea.
    #[must_use]
    pub fn contains(&self, cell: Cell) -> bool {
        cell.distance(Cell { q: 0, r: 0 }) <= self.radius
    }

    /// Terrain of `cell`, or `None` outside the sea.
    #[must_use]
    pub fn terrain(&self, cell: Cell) -> Option<Terrain> {
        if !self.contains(cell) {
            return None;
        }
        Some(self.features.get(&cell).copied().unwrap_or(Terrain::Clear))
    }

    /// Every non-clear cell, in a fixed (sorted) order.
    pub fn features(&self) -> impl Iterator<Item = (Cell, Terrain)> + '_ {
        self.features.iter().map(|(c, t)| (*c, *t))
    }
}
