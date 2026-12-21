//! Steps 3–5 of main §2.3: place the Islands' footprints, the cliffs and the rocks.
//!
//! Cleaned up with AI (Claude Opus 5.5) from the student's code: names, doc comments, one helper
//! per Island.

use common::conformance::{GenErrItem, GenError};
use common::geometry::{Cell, DefaultMap, Map, Terrain};
use common::shared::{IslandId, Params};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use std::collections::BTreeSet;

/// Largest number of cells in an Island's footprint (main §10.2).
const MAX_ISLAND_SIZE: usize = 3;

/// The terrain of every cell of the sea while generation is still placing land and rocks.
///
/// Holds exactly the `3 * R * (R + 1) + 1` cells of the hexagon of radius `R`, stored column
/// by column (ascending `q`, then `r`), the order of [`Cell::disc`]. `starts[q + R]` is the
/// index where column `q` begins, so a cell is found in O(1).
#[derive(Clone, Debug)]
struct Grid {
    radius: u32,
    starts: Vec<usize>,
    terrain: Vec<Terrain>,
}

impl Grid {
    /// Create a sea of radius `radius` made only of [`Terrain::Clear`].
    ///
    /// # Panics
    ///
    /// Panics if `3 * radius * (radius + 1) + 1` does not fit in a `u32` (`radius > 37836`):
    /// [`DefaultMap::try_new`] rejects such a radius, so no map could be built from the grid.
    fn new(radius: u32) -> Self {
        let cell_count = radius
            .checked_add(1)
            .and_then(|n| n.checked_mul(radius))
            .and_then(|n| n.checked_mul(3))
            .and_then(|n| n.checked_add(1));
        assert!(cell_count.is_some(), "radius too large for a map");
        let mut starts = Vec::new();
        let mut len = 0;
        let rad = radius.cast_signed();
        for q in -rad..=rad {
            starts.push(len);
            // A column of the hexagon holds 2R + 1 - |q| cells.
            len += (2 * radius + 1 - q.unsigned_abs()) as usize;
        }
        Self {
            radius,
            starts,
            terrain: vec![Terrain::Clear; len],
        }
    }

    /// Return the index of `cell` in `terrain`, or `None` when it lies outside the sea.
    fn index(&self, cell: Cell) -> Option<usize> {
        let Cell { q, r } = cell;
        // |q| and |r| are checked first, so `-q - r` cannot overflow.
        if q.unsigned_abs() > self.radius || r.unsigned_abs() > self.radius || (-q - r).unsigned_abs() > self.radius {
            return None;
        }
        let rad = self.radius.cast_signed();
        let column = usize::try_from(q + rad).ok()?;
        let offset = usize::try_from(r - (-rad).max(-rad - q)).ok()?;
        Some(self.starts[column] + offset)
    }

    /// Set the terrain of `cell`. A cell outside the sea is left alone: every caller passes a
    /// cell it read from the grid.
    fn set(&mut self, cell: Cell, terrain: Terrain) {
        if let Some(i) = self.index(cell) {
            self.terrain[i] = terrain;
        }
    }

    /// Every cell with its terrain, in [`Cell::disc`] order: the input [`DefaultMap::try_new`]
    /// expects.
    fn cells(&self) -> impl Iterator<Item = (Cell, Terrain)> + '_ {
        Cell { q: 0, r: 0 }.disc(self.radius).zip(self.terrain.iter().copied())
    }
}

/// Gives the grid [`Map::corners`], [`Map::contains`] and the other helpers of [`Map`].
impl Map for Grid {
    fn radius(&self) -> u32 {
        self.radius
    }

    /// Return the terrain of `cell`, or `None` when it lies outside the sea.
    fn terrain(&self, cell: Cell) -> Option<Terrain> {
        self.index(cell).map(|i| self.terrain[i])
    }
}

/// The cells nothing may be placed on: the six corners of the sea and their neighbours inside it.
fn forbidden(state: &Grid) -> BTreeSet<Cell> {
    let mut all = Vec::new();
    for corner in state.corners() {
        all.push(corner);
        all.extend(corner.neighbours());
    }
    all.into_iter().filter(|c| state.contains(*c)).collect()
}

/// Whether `cell` may become land: it is clear water, not forbidden, and no neighbour belongs
/// to an Island.
fn is_free(state: &Grid, forbidden: &BTreeSet<Cell>, cell: Cell) -> bool {
    matches!(state.terrain(cell), Some(Terrain::Clear))
        && !forbidden.contains(&cell)
        && !cell
            .neighbours()
            .iter()
            .any(|n| matches!(state.terrain(*n), Some(Terrain::Island(_))))
}

/// Every cell for which [`is_free`] holds, in [`Cell::disc`] order.
fn free_cells(state: &Grid, forbidden: &BTreeSet<Cell>) -> Vec<Cell> {
    state
        .cells()
        .map(|(c, _)| c)
        .filter(|c| is_free(state, forbidden, *c))
        .collect()
}

/// Place the footprint of Island `id`: a seed and up to two of its neighbours, all free.
///
/// Tries a random size first; when no seed has enough free neighbours, retries with a smaller
/// limit. A footprint of one cell always fits, so this only fails when no cell is free.
/// Returns `false`, changing nothing, in that case.
fn place_island(state: &mut Grid, forbidden: &BTreeSet<Cell>, rng: &mut impl Rng, id: IslandId) -> bool {
    let candidates = free_cells(state, forbidden);
    if candidates.is_empty() {
        return false;
    }
    for size_limit in (1..=MAX_ISLAND_SIZE).rev() {
        let size = rng.random_range(1..=size_limit);
        let mut seeds = candidates.clone();
        while !seeds.is_empty() {
            let index = rng.random_range(0..seeds.len());
            let seed = seeds[index];
            let mut free_neighbours: Vec<Cell> = seed
                .neighbours()
                .into_iter()
                .filter(|c| is_free(state, forbidden, *c))
                .collect();
            if free_neighbours.len() + 1 >= size {
                let mut footprint = vec![seed];
                for _ in 1..size {
                    footprint.push(free_neighbours.remove(rng.random_range(0..free_neighbours.len())));
                }
                for cell in footprint {
                    state.set(cell, Terrain::Island(id));
                }
                return true;
            }
            seeds.swap_remove(index);
        }
    }
    unreachable!("a non-empty candidate list always fits a one-cell footprint")
}

/// Turn `count` distinct free cells, chosen at random, into [`Terrain::Cliff`].
///
/// A cliff is a single cell; it may touch other cliffs but never an Island (main §2.3 step 4).
/// Returns `false`, changing nothing, when fewer than `count` cells are free.
fn place_cliffs(state: &mut Grid, forbidden: &BTreeSet<Cell>, rng: &mut impl Rng, count: usize) -> bool {
    let candidates = free_cells(state, forbidden);
    if candidates.len() < count {
        return false;
    }
    for &cell in candidates.sample(rng, count) {
        state.set(cell, Terrain::Cliff);
    }
    true
}

/// Turn `count` distinct clear-water cells, chosen at random, into [`Terrain::Rock`].
///
/// A rock is water: it is never placed on land, and never on a corner of the sea or next to
/// one, but it may touch Islands, cliffs and other rocks (main §2.3 step 5).
/// Returns `false`, changing nothing, when fewer than `count` cells qualify.
fn place_rocks(state: &mut Grid, forbidden: &BTreeSet<Cell>, rng: &mut impl Rng, count: usize) -> bool {
    let candidates: Vec<Cell> = state
        .cells()
        .filter(|(c, t)| !forbidden.contains(c) && *t == Terrain::Clear)
        .map(|(c, _)| c)
        .collect();
    if candidates.len() < count {
        return false;
    }
    for &cell in candidates.sample(rng, count) {
        state.set(cell, Terrain::Rock);
    }
    true
}

/// Steps 3–5 of main §2.3: place `island_count` footprints, then cliffs and rocks.
///
/// Every footprint has 1–3 connected cells and no two footprints touch. There are exactly
/// `cliff_count` cliffs, one cell each, none touching a footprint, and exactly `rock_count`
/// rocks, all on water. No footprint, cliff or rock is on a corner of the sea or next to one.
/// The same `rng` state always gives the same map. `Chart::generate` passes the generation
/// stream of [`crate::seeds::derive`], after [`crate::params::check_params`] has accepted
/// `params`.
///
/// # Errors
///
/// Returns [`GenError::CantPlace`] with the item that did not fit:
/// - [`GenErrItem::Island`] when no free cell is left for the next Island;
/// - [`GenErrItem::Cliff`] when fewer than `cliff_count` cells are free;
/// - [`GenErrItem::Rock`] when fewer than `rock_count` clear-water cells are allowed.
///
/// # Panics
///
/// Panics if `archipelago_radius > 37836` (`MAX_RADIUS` in `params.rs`): [`DefaultMap`] cannot
/// hold that many cells. [`crate::params::check_params`] refuses such a radius with an error, so
/// the panic is never reached when it runs first.
pub(crate) fn place_terrain(params: &Params, rng: &mut impl Rng) -> Result<DefaultMap, GenError> {
    let radius = params.archipelago_radius;
    let mut state = Grid::new(radius);
    let forbidden_cells = forbidden(&state);

    for i in 0..params.island_count {
        if !place_island(&mut state, &forbidden_cells, rng, IslandId(i)) {
            return Err(GenError::CantPlace {
                item: GenErrItem::Island,
            });
        }
    }

    if !place_cliffs(&mut state, &forbidden_cells, rng, params.cliff_count.into()) {
        return Err(GenError::CantPlace {
            item: GenErrItem::Cliff,
        });
    }

    if !place_rocks(&mut state, &forbidden_cells, rng, params.rock_count.into()) {
        return Err(GenError::CantPlace { item: GenErrItem::Rock });
    }

    // Grid::new accepts only radii try_new accepts, and cells() yields each cell once.
    let Ok(map) = DefaultMap::try_new(radius, state.cells()) else {
        unreachable!("the grid always forms a valid map")
    };
    Ok(map)
}
