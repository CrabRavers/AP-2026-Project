//! Steps 3–5 of main §2.3: place the Islands' footprints, the cliffs and the rocks.
//!
//! Cleaned up with AI (Claude Opus 5.5) from the student's code: names, doc comments, one helper
//! per Island.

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
    /// Panics if `radius > i32::MAX / 2`, the largest radius [`DefaultMap::try_new`] accepts.
    fn new(radius: u32) -> Self {
        assert!(radius <= i32::MAX.unsigned_abs() / 2, "radius too large for a map");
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

    /// Return the terrain of `cell`, or `None` when it lies outside the sea.
    fn get(&self, cell: Cell) -> Option<Terrain> {
        self.index(cell).map(|i| self.terrain[i])
    }

    /// Set the terrain of `cell`. Returns `Err(cell)`, changing nothing, when `cell` lies
    /// outside the sea.
    fn set(&mut self, cell: Cell, terrain: Terrain) -> Result<(), Cell> {
        let i = self.index(cell).ok_or(cell)?;
        self.terrain[i] = terrain;
        Ok(())
    }

    /// Every cell with its terrain, in [`Cell::disc`] order: the input [`DefaultMap::try_new`]
    /// expects.
    fn cells(&self) -> Vec<(Cell, Terrain)> {
        Cell { q: 0, r: 0 }
            .disc(self.radius)
            .zip(self.terrain.iter().copied())
            .collect()
    }
}

/// The cells nothing may be placed on: the six corners of the sea and their neighbours inside it.
fn forbidden(template: &DefaultMap) -> BTreeSet<Cell> {
    let mut all = Vec::new();
    for corner in template.corners() {
        all.push(corner);
        all.extend(corner.neighbours());
    }
    all.into_iter().filter(|c| template.contains(*c)).collect()
}

/// Whether `cell` may become land: it is clear water, not forbidden, and no neighbour belongs
/// to an Island.
fn is_free(state: &Grid, forbidden: &BTreeSet<Cell>, cell: Cell) -> bool {
    matches!(state.get(cell), Some(Terrain::Clear))
        && !forbidden.contains(&cell)
        && !cell
            .neighbours()
            .iter()
            .any(|n| matches!(state.get(*n), Some(Terrain::Island(_))))
}

/// Every cell for which [`is_free`] holds, in [`Cell::disc`] order.
fn free_cells(state: &Grid, forbidden: &BTreeSet<Cell>) -> Vec<Cell> {
    state
        .cells()
        .into_iter()
        .filter(|(c, _)| is_free(state, forbidden, *c))
        .map(|(c, _)| c)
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
                    state
                        .set(cell, Terrain::Island(id))
                        .expect("island cells come from the grid");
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
        state.set(cell, Terrain::Cliff).expect("cliff cells come from the grid");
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
        .into_iter()
        .filter(|(c, t)| !forbidden.contains(c) && *t == Terrain::Clear)
        .map(|(c, _)| c)
        .collect();
    if candidates.len() < count {
        return false;
    }
    for &cell in candidates.sample(rng, count) {
        state.set(cell, Terrain::Rock).expect("rock cells come from the grid");
    }
    true
}

/// Steps 3–5 of main §2.3: place `island_count` footprints, then cliffs and rocks.
///
/// Every footprint has 1–3 connected cells and no two footprints touch. There are exactly
/// `cliff_count` cliffs, one cell each, none touching a footprint, and exactly `rock_count`
/// rocks, all on water. No footprint, cliff or rock is on a corner of the sea or next to one.
/// The same `rng` state always gives the same map.
///
/// # Panics
///
/// Panics if `archipelago_radius > i32::MAX / 2`, and (until `GenError` is available) when the
/// sea has no room for an Island, the cliffs or the rocks.
pub(crate) fn place_terrain(params: &Params, rng: &mut impl Rng) -> Result<DefaultMap, GenError> {
    let radius = params.archipelago_radius;
    let mut state = Grid::new(radius);
    let template = DefaultMap::try_new(radius, state.cells()).expect("Grid::new checked the radius");
    let forbidden_cells = forbidden(&template);

    for i in 0..params.island_count {
        if !place_island(&mut state, &forbidden_cells, rng, IslandId(i)) {
            todo!("GenError::CantPlace {{ item: GenErrItem::Island }}")
        }
    }

    if !place_cliffs(&mut state, &forbidden_cells, rng, params.cliff_count.into()) {
        todo!("GenError::CantPlace {{ item: GenErrItem::Cliff }}")
    }

    if !place_rocks(&mut state, &forbidden_cells, rng, params.rock_count.into()) {
        todo!("GenError::CantPlace {{ item: GenErrItem::Rock }}")
    }

    Ok(DefaultMap::try_new(radius, state.cells()).expect("Grid::new checked the radius"))
}
