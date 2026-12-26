//! Steps 3–9 of main §2.3: place the Islands' footprints, the cliffs and the rocks, check that the
//! water is connected, choose the Treasure's cell, give each Island its Clue and check that the Clues
//! are solvable. [`generate_world`] runs them all.
//!
//! Cleaned up with AI (Claude Opus 5.5) from the student's code: names, doc comments, one helper
//! per Island.

use crate::generation::clues::{check_clues, generate_clues};
use common::clues::Clue;
use common::conformance::{GenErrItem, GenError};
use common::geometry::{Cell, DefaultMap, Map, Terrain};
use common::shared::{IslandId, Params};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use std::collections::BTreeSet;

/// Largest number of cells in an Island's footprint (main §10.2).
const MAX_ISLAND_SIZE: usize = 3;

/// How many seas [`generate_map`] draws at most, when steps 6 or 7 keep failing.
///
/// Main §2.3 asks for a bound but does not give one: 100 is our choice. With params that fail 62 % of
/// the time (120 rocks on the default sea), 100 failures in a row have a probability of about 10^-21.
/// On more crowded seas an error does not prove that no valid sea exists: with 170 rocks more than
/// half of the seeds give an error, the others a valid sea.
const MAX_ATTEMPTS: usize = 100;

/// How many worlds [`generate_world`] draws at most, when step 9 keeps failing.
///
/// Main §2.3 asks for a bound but does not give one: 1000 is our choice. About 74 % of the default
/// worlds pass step 9, but only 0.9 % of those with 2 Islands on radius 6, which the conformance suite
/// of `common` uses. There 100 attempts fail for almost half of the seeds, and 1000 for about one in
/// ten thousand.
const MAX_WORLDS: usize = 1000;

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
fn forbidden(state: &impl Map) -> BTreeSet<Cell> {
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

/// Whether the Treasure may lie in `cell` (main §2.3 step 7): it is clear water, not forbidden, and
/// no neighbour is land.
///
/// Stricter than [`is_free`], which looks only for Islands around the cell: a cliff is land too. A
/// rock is water, so a cell next to one is accepted.
fn is_free_for_treasure(state: &impl Map, forbidden: &BTreeSet<Cell>, cell: Cell) -> bool {
    matches!(state.terrain(cell), Some(Terrain::Clear))
        && !forbidden.contains(&cell)
        && !cell.neighbours().iter().any(|n| state.is_land(*n))
}

/// Every cell for which [`is_free`] holds, in [`Cell::disc`] order.
fn free_cells(state: &Grid, forbidden: &BTreeSet<Cell>) -> Vec<Cell> {
    state
        .cells()
        .map(|(c, _)| c)
        .filter(|c| is_free(state, forbidden, *c))
        .collect()
}

/// The cells where an Island may still go, kept up to date while footprints are placed.
///
/// Holds exactly the cells for which [`is_free`] holds, provided the grid changes only through
/// [`place_island`] with this list. Placing a footprint can make busy only the footprint and its
/// neighbours, and [`place_island`] removes exactly those, so the list never has to be rebuilt:
/// placing `n` Islands costs one scan of the sea instead of `n`.
///
/// Picking the `k`-th cell, testing a cell and removing one take constant time. The order of
/// `cells` depends only on the rng draws, so the result stays deterministic (main §10.1).
#[derive(Clone, Debug)]
struct FreeList {
    /// The free cells, in the order the shuffles of [`place_island`] left them.
    cells: Vec<Cell>,
    /// For each cell of the grid, by [`Grid::index`], its position in `cells`, or `None` when it
    /// is not free.
    position: Vec<Option<usize>>,
}

impl FreeList {
    /// The free cells of `state`, in [`Cell::disc`] order.
    fn new(state: &Grid, forbidden: &BTreeSet<Cell>) -> Self {
        let cells = free_cells(state, forbidden);
        let mut position = vec![None; state.terrain.len()];
        for (at, cell) in cells.iter().enumerate() {
            if let Some(slot) = state.index(*cell).and_then(|i| position.get_mut(i)) {
                *slot = Some(at);
            }
        }
        Self { cells, position }
    }

    /// Whether `cell` is in the list. `false` for a cell outside the sea of `state`.
    fn contains(&self, state: &Grid, cell: Cell) -> bool {
        state
            .index(cell)
            .and_then(|i| self.position.get(i))
            .is_some_and(Option::is_some)
    }

    /// Record that `cells[at]` is now stored at position `at`.
    fn track(&mut self, state: &Grid, at: usize) {
        let slot = self
            .cells
            .get(at)
            .and_then(|cell| state.index(*cell))
            .and_then(|i| self.position.get_mut(i));
        if let Some(slot) = slot {
            *slot = Some(at);
        }
    }

    /// Exchange the cells at positions `a` and `b`. Out-of-range positions are ignored.
    fn swap(&mut self, state: &Grid, a: usize, b: usize) {
        if a < self.cells.len() && b < self.cells.len() {
            self.cells.swap(a, b);
            self.track(state, a);
            self.track(state, b);
        }
    }

    /// Remove `cell` from the list. Nothing happens when it is not in it.
    ///
    /// The last cell moves into the hole, so the others keep their positions.
    fn remove(&mut self, state: &Grid, cell: Cell) {
        let taken = state
            .index(cell)
            .and_then(|i| self.position.get_mut(i))
            .and_then(Option::take);
        if let Some(at) = taken {
            self.cells.swap_remove(at);
            self.track(state, at);
        }
    }
}

/// Place the footprint of Island `id`: a seed and up to two of its neighbours, all free.
///
/// Tries a random size first; when no seed has enough free neighbours, retries with a smaller
/// limit. A footprint of one cell always fits, so this only fails when no cell is free.
/// Returns `false`, changing nothing, in that case.
///
/// `free` must hold the free cells of `state` (see [`FreeList`]); on success the footprint and its
/// neighbours are removed from it, so it still does. Each size limit tries the seeds in random
/// order, without repetition, by shuffling `free` in place (a partial Fisher–Yates shuffle).
fn place_island(state: &mut Grid, free: &mut FreeList, rng: &mut impl Rng, id: IslandId) -> bool {
    if free.cells.is_empty() {
        return false;
    }
    for size_limit in (1..=MAX_ISLAND_SIZE).rev() {
        let size = rng.random_range(1..=size_limit);
        for tried in 0..free.cells.len() {
            // Bring an untried seed, chosen at random, to position `tried`.
            let pick = rng.random_range(tried..free.cells.len());
            free.swap(state, tried, pick);
            let seed = free.cells[tried];
            let mut free_neighbours: Vec<Cell> = seed
                .neighbours()
                .into_iter()
                .filter(|c| free.contains(state, *c))
                .collect();
            if free_neighbours.len() + 1 >= size {
                let mut footprint = vec![seed];
                for _ in 1..size {
                    footprint.push(free_neighbours.remove(rng.random_range(0..free_neighbours.len())));
                }
                for &cell in &footprint {
                    state.set(cell, Terrain::Island(id));
                }
                for cell in footprint {
                    free.remove(state, cell);
                    for neighbour in cell.neighbours() {
                        free.remove(state, neighbour);
                    }
                }
                return true;
            }
        }
    }
    unreachable!("a non-empty free list always fits a one-cell footprint")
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

/// Choose the Treasure's cell at random among those for which [`is_free_for_treasure`] holds, each
/// equally likely (main §2.3 step 7). Returns `None` when there is none.
///
/// The map is not changed: the Treasure is not a terrain, and every Ship sees the map. The
/// candidates are in [`Cell::disc`] order, so the same `rng` state always gives the same cell.
fn choose_treasure(state: &impl Map, forbidden: &BTreeSet<Cell>, rng: &mut impl Rng) -> Option<Cell> {
    let candidates: Vec<Cell> = state
        .clear_cells()
        .filter(|c| is_free_for_treasure(state, forbidden, *c))
        .collect();
    candidates.choose(rng).copied()
}

/// Whether the water is connected by clear water alone (main §2.3 step 6): every
/// [`Terrain::Clear`] cell can be reached from every other by moving between neighbours, without
/// entering a rock or land.
///
/// Only clear cells count: a rock that no clear cell touches does not make the sea disconnected.
/// Returns `false` when there is no clear water at all. Never panics.
fn water_connectivity_check(state: &impl Map) -> bool {
    let mut water_cells: BTreeSet<Cell> = state.clear_cells().collect();
    let Some(&start) = water_cells.last() else {
        return false;
    };
    let mut stack = vec![start];
    while let Some(cell) = stack.pop() {
        if water_cells.contains(&cell) {
            water_cells.remove(&cell);
            stack.extend(cell.neighbours());
        }
    }
    water_cells.is_empty()
}

/// Steps 3–5 of main §2.3: place `island_count` footprints, then cliffs and rocks.
///
/// Every footprint has 1–3 connected cells and no two footprints touch. There are exactly
/// `cliff_count` cliffs, one cell each, none touching a footprint, and exactly `rock_count`
/// rocks, all on water. No footprint, cliff or rock is on a corner of the sea or next to one.
/// The same `rng` state always gives the same map. The water may still be disconnected:
/// [`generate_map`] checks it.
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
fn place_terrain(params: &Params, rng: &mut impl Rng) -> Result<DefaultMap, GenError> {
    let radius = params.archipelago_radius;
    let mut state = Grid::new(radius);
    let forbidden_cells = forbidden(&state);
    let mut free = FreeList::new(&state, &forbidden_cells);

    for i in 0..params.island_count {
        if !place_island(&mut state, &mut free, rng, IslandId(i)) {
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

/// Steps 3–7 of main §2.3: a sea whose water is connected by clear water alone, with the Treasure's
/// cell.
///
/// The map obeys every rule of [`place_terrain`] and passes [`water_connectivity_check`]; the cell is
/// one [`choose_treasure`] accepts on it. A sea that fails step 6 or 7 is thrown away and a new one
/// is drawn from the same `rng`, at most [`MAX_ATTEMPTS`] times. The same `rng` state always gives
/// the same map and cell.
///
/// If the Clues are not solvable (step 9), [`generate_world`] calls this again with the same `rng`: it
/// draws a new sea, which may be equal to the last one, so [`generate_world`] has its own bound. The
/// cell is a secret: no Ship may learn it.
///
/// # Errors
///
/// - [`GenError::CantPlace`] with an Island, a cliff or a rock, at the first attempt where
///   [`place_terrain`] fails: main §2.3 retries only steps 6, 7 and 9. On a crowded sea it may depend
///   on the seed: another one may fit.
/// - [`GenError::WaterNotConnected`] or [`GenError::CantPlace`] with [`GenErrItem::Treasure`] when
///   every attempt failed: the reason of the last one.
///
/// # Panics
///
/// Panics if `archipelago_radius > 37836`, as [`place_terrain`] does.
/// [`crate::params::check_params`] refuses such a radius first.
fn generate_map(params: &Params, rng: &mut impl Rng) -> Result<(DefaultMap, Cell), GenError> {
    let mut err = GenError::WaterNotConnected;
    for _ in 0..MAX_ATTEMPTS {
        let map = place_terrain(params, rng)?;
        if !water_connectivity_check(&map) {
            err = GenError::WaterNotConnected;
            continue;
        }
        let forbidden_cells = forbidden(&map);
        if let Some(treasure_cell) = choose_treasure(&map, &forbidden_cells, rng) {
            return Ok((map, treasure_cell));
        }
        err = GenError::CantPlace {
            item: GenErrItem::Treasure,
        };
    }
    Err(err)
}

/// Steps 3–9 of main §2.3: a sea, the Treasure's cell and one Clue per Island, solvable together.
///
/// The map and the cell are as [`generate_map`] gives them, the Clues as [`generate_clues`] does: the
/// one at position `i` belongs to `IslandId(i)`. Together they pass [`check_clues`]: the Treasure's is
/// the only water cell that satisfies them all. The same `rng` state always gives the same world.
///
/// A world that fails step 9 is thrown away whole, sea included, and a new one is drawn from the same
/// `rng`, at most [`MAX_WORLDS`] times. Drawing only new Clues would not be enough: on some seas no
/// attempt succeeds.
///
/// `Chart::generate` passes the generation stream of [`crate::seeds::derive`], after
/// [`crate::params::check_params`] has accepted `params`. The cell and the Clues are secret: no Ship
/// may learn the cell, and a Ship learns a Clue only from an Island or another Ship.
///
/// # Errors
///
/// - The error of [`generate_map`], at the first attempt where it fails: it has already retried what
///   main §2.3 allows to retry.
/// - [`GenError::Unsolvable`] when every attempt failed step 9. It always happens with no Islands, and
///   in practice with one: a single Clue leaves many cells.
///
/// # Panics
///
/// Panics if `archipelago_radius > 37836`, as [`generate_map`] does.
/// [`crate::params::check_params`] refuses such a radius first.
pub(crate) fn generate_world(params: &Params, rng: &mut impl Rng) -> Result<(DefaultMap, Cell, Vec<Clue>), GenError> {
    for _ in 0..MAX_WORLDS {
        let (map, treasure) = generate_map(params, rng)?;
        let clues = generate_clues(&map, treasure, params.island_count, rng);
        if check_clues(&map, &clues, treasure) {
            return Ok((map, treasure, clues));
        }
    }
    Err(GenError::Unsolvable)
}

mod clues;

#[cfg(test)]
mod tests;
