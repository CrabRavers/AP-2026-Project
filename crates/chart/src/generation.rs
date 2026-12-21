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

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::{Just, Strategy, any, proptest};
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use std::collections::BTreeMap;

    // Tests of main §2.3 steps 3–5, grouped as in .agents/plans/plan-2026-12-15-003/plan.md:
    // A `Grid` storage, B `forbidden`/`is_free`, C helper contracts, D properties (proptest),
    // E exact boundaries and errors, F determinism, G randomness and what the spec allows,
    // H scale. A2–A4 were written by the student; every other item states in its doc comment
    // that it was generated by AI, with its prompt (AI policy §2.2).

    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    const CENTRE: Cell = Cell { q: 0, r: 0 };

    /// A [`StdRng`] seeded with `seed`.
    ///
    /// Every test draws from an explicitly seeded generator (main §10.1), so a failure names its
    /// seed and replays exactly.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    /// [`Params::default`] with the given radius and counts; the other fields keep their default.
    ///
    /// Built with the `with_*` builders because [`Params`] is `#[non_exhaustive]`.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn params(radius: u32, islands: u8, cliffs: u16, rocks: u16) -> Params {
        Params::default()
            .with_archipelago_radius(radius)
            .with_island_count(islands)
            .with_cliff_count(cliffs)
            .with_rock_count(rocks)
    }

    /// Number of cells of the hexagon of radius `radius`: `3R(R + 1) + 1` (main §2.1).
    ///
    /// # Panics
    ///
    /// Panics if `radius` does not fit in a `usize`, or if the count overflows it: never for the
    /// radii these tests use (at most 400).
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn cell_count(radius: u32) -> usize {
        let r = usize::try_from(radius).expect("test radii fit in usize");
        3 * r * (r + 1) + 1
    }

    /// Whether `cell` is a corner of the sea of radius `radius` or a neighbour of one.
    ///
    /// The independent oracle for [`forbidden`]: it uses only [`Map::corners`] and
    /// [`Cell::distance`] from `common`, never the code under test.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn near_corner(radius: u32, cell: Cell) -> bool {
        Grid::new(radius)
            .corners()
            .iter()
            .any(|corner| corner.distance(cell) <= 1)
    }

    /// Every cell of the sea of radius `radius` that is at distance 2 or more from all six corners,
    /// in [`Cell::disc`] order: the cells where land and rocks may go (main §2.3 steps 3–5).
    ///
    /// Computed independently of [`forbidden`]. Its length is 0 for `R <= 1`, 1 for `R = 2` (the
    /// centre) and 13 for `R = 3`.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn allowed_cells(radius: u32) -> Vec<Cell> {
        let corners = Grid::new(radius).corners();
        CENTRE
            .disc(radius)
            .filter(|cell| corners.iter().all(|corner| corner.distance(*cell) >= 2))
            .collect()
    }

    /// Whether `cells` form a single group in which every cell can be reached from any other
    /// through neighbours ([`Cell::distance`] equal to 1) inside the group.
    ///
    /// Returns `false` for an empty slice: an Island always has at least one cell.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn is_connected(cells: &[Cell]) -> bool {
        let Some(&first) = cells.first() else {
            return false;
        };
        let mut seen = BTreeSet::from([first]);
        let mut todo = vec![first];
        while let Some(cell) = todo.pop() {
            for &other in cells {
                if other.distance(cell) == 1 && seen.insert(other) {
                    todo.push(other);
                }
            }
        }
        seen.len() == cells.len()
    }

    /// The content of a map, grouped by terrain.
    ///
    /// `islands` maps each [`IslandId`] to its cells; `cliffs` and `rocks` list their cells; every
    /// list is in [`Cell::disc`] order. `clear` counts the [`Terrain::Clear`] cells.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[derive(Debug, Default)]
    struct Census {
        islands: BTreeMap<IslandId, Vec<Cell>>,
        cliffs: Vec<Cell>,
        rocks: Vec<Cell>,
        clear: usize,
    }

    /// Read the terrain of every cell of the disc of `map` into a [`Census`].
    ///
    /// # Panics
    ///
    /// Panics if a cell of the disc has no terrain, which would mean `map` lost a cell.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn census(map: &impl Map) -> Census {
        let mut census = Census::default();
        for cell in CENTRE.disc(map.radius()) {
            match map.terrain(cell) {
                Some(Terrain::Clear) => census.clear += 1,
                Some(Terrain::Rock) => census.rocks.push(cell),
                Some(Terrain::Cliff) => census.cliffs.push(cell),
                Some(Terrain::Island(id)) => census.islands.entry(id).or_default().push(cell),
                None => panic!("cell {cell:?} of the disc has no terrain"),
            }
        }
        census
    }

    /// Assert every rule of main §2.3 steps 3–5 (properties P1–P6 of the plan) on `map`, which
    /// `place_terrain` built from `params`:
    ///
    /// - P1: the Islands are exactly `IslandId(0)..IslandId(island_count)`, each with 1–3
    ///   connected cells;
    /// - P2: cells of two different Islands are never neighbours;
    /// - P3: exactly `cliff_count` cliffs, none next to an Island;
    /// - P4: exactly `rock_count` rocks;
    /// - P5: the six corners are clear and nothing lies on a corner or next to one;
    /// - P6: Island cells, cliffs, rocks and clear cells add up to the whole sea.
    ///
    /// `ctx` (seed, params) starts every failure message.
    ///
    /// # Panics
    ///
    /// Panics on the first rule that does not hold.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn assert_terrain_rules(map: &DefaultMap, params: &Params, ctx: &str) {
        let radius = params.archipelago_radius;
        let found = census(map);

        // P1: Islands 0..island_count, each 1–3 connected cells.
        let ids: Vec<IslandId> = found.islands.keys().copied().collect();
        let expected: Vec<IslandId> = (0..params.island_count).map(IslandId).collect();
        assert_eq!(ids, expected, "{ctx}: Island ids");
        for (id, cells) in &found.islands {
            assert!(
                (1..=3).contains(&cells.len()),
                "{ctx}: {id:?} has {} cells",
                cells.len()
            );
            assert!(is_connected(cells), "{ctx}: {id:?} is not connected: {cells:?}");
        }

        // P2: two different Islands never touch.
        let island_cells: Vec<(IslandId, Cell)> = found
            .islands
            .iter()
            .flat_map(|(id, cells)| cells.iter().map(move |cell| (*id, *cell)))
            .collect();
        for &(a_id, a) in &island_cells {
            for &(b_id, b) in &island_cells {
                if a_id != b_id {
                    assert!(a.distance(b) >= 2, "{ctx}: {a_id:?} at {a:?} touches {b_id:?} at {b:?}");
                }
            }
        }

        // P3: exactly cliff_count cliffs, none touching an Island.
        assert_eq!(found.cliffs.len(), usize::from(params.cliff_count), "{ctx}: cliffs");
        for &cliff in &found.cliffs {
            for &(id, cell) in &island_cells {
                assert!(cliff.distance(cell) >= 2, "{ctx}: cliff {cliff:?} touches {id:?}");
            }
        }

        // P4: exactly rock_count rocks.
        assert_eq!(found.rocks.len(), usize::from(params.rock_count), "{ctx}: rocks");

        // P5: corners clear, nothing on a corner or next to one.
        for corner in map.corners() {
            assert_eq!(map.terrain(corner), Some(Terrain::Clear), "{ctx}: corner {corner:?}");
        }
        let placed = island_cells
            .iter()
            .map(|(_, cell)| cell)
            .chain(&found.cliffs)
            .chain(&found.rocks);
        for &cell in placed {
            assert!(!near_corner(radius, cell), "{ctx}: {cell:?} is a corner or next to one");
        }

        // P6: nothing else in the sea, nothing lost.
        let total = island_cells.len() + found.cliffs.len() + found.rocks.len() + found.clear;
        assert_eq!(total, cell_count(radius), "{ctx}: cell count");
    }

    /// The cells of `grid` whose terrain is `terrain`, in [`Cell::disc`] order.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn cells_with(grid: &Grid, terrain: Terrain) -> Vec<Cell> {
        grid.cells().filter(|(_, t)| *t == terrain).map(|(c, _)| c).collect()
    }

    /// A1: [`Grid::new`] stores exactly the `3R(R + 1) + 1` cells of the hexagon of radius `R`,
    /// and every one reads back as [`Terrain::Clear`].
    ///
    /// The expected sizes are written by hand, not computed with the formula `Grid::new` uses,
    /// which would share its bugs. Radii 0, 1, 2 are the edge cases; 12 is the default (469 cells,
    /// main §10.2).
    ///
    /// AI-generated (Claude Opus 5.5) as a worked example. Prompt: "How do you write a test? Write
    /// the first one, then make a list of everything to test".
    #[test]
    fn new_grid_is_a_clear_hexagon() {
        // Expected sizes written out by hand, not computed: a formula copied from `Grid::new`
        // would share its bugs. 469 is the value main §10.2 gives for R = 12.
        for (radius, expected_cells) in [(0, 1), (1, 7), (2, 19), (12, 469)] {
            // Act
            let grid = Grid::new(radius);

            // Assert: the storage has the right size...
            assert_eq!(grid.terrain.len(), expected_cells, "radius {radius}");
            // ...and every cell of the hexagon reads back as clear water.
            let centre = Cell { q: 0, r: 0 };
            for cell in centre.disc(radius) {
                assert_eq!(
                    grid.terrain(cell),
                    Some(Terrain::Clear),
                    "radius {radius}, cell {cell:?}"
                );
            }
        }
    }

    /// A2: the k-th cell of [`Cell::disc`] is stored at index k, for every cell of radii 0, 1, 2 and
    /// 12.
    ///
    /// Together with A1 this makes `index` a bijection between the sea and the storage: no two cells
    /// share a slot. [`Grid::cells`] and [`DefaultMap::try_new`] rely on that order.
    #[test]
    fn index_follows_the_order_of_disc() {
        for radius in [0, 1, 2, 12] {
            let grid = Grid::new(radius);
            let centre = Cell { q: 0, r: 0 };
            for (k, cell) in centre.disc(radius).enumerate() {
                assert_eq!(grid.index(cell), Some(k), "radius {radius}, cell {cell:?}");
            }
        }
    }

    /// A3: `index` and [`Map::terrain`] return `None` for cells outside the sea, without panicking.
    ///
    /// For each radius the cells break each of the three conditions `|q| <= R`, `|r| <= R`,
    /// `|q + r| <= R` on its own; the extreme coordinates (`i32::MIN`, `i32::MAX`) check that `-q - r`
    /// is never computed before the cell is known to be close enough not to overflow.
    #[test]
    fn index_is_none_outside_the_sea() {
        let generic_test_cases = vec![
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
            (i32::MAX, i32::MIN),
            (i32::MIN, 0),
            (0, i32::MIN),
        ];
        for (radius, mut outside_cells) in [
            (0, vec![(1, 0), (-1, 0), (0, 1), (0, -1)]),
            (1, vec![(2, 0), (-2, 1), (0, 2), (1, -2), (1, 1), (-1, -1)]),
            (2, vec![(3, -1), (-3, 0), (-1, 3), (0, -3), (2, 1), (1, 2), (-1, -2)]),
            (
                12,
                vec![
                    (13, 0),
                    (-13, 13),
                    (0, 13),
                    (5, -13),
                    (12, 1),
                    (6, 7),
                    (-6, -7),
                    (-12, -1),
                ],
            ),
        ] {
            let grid = Grid::new(radius);
            outside_cells.extend(generic_test_cases.clone());
            for (q, r) in outside_cells {
                let cell = Cell { q, r };
                assert_eq!(grid.index(cell), None, "radius {radius}, cell {cell:?}");
                assert_eq!(grid.terrain(cell), None, "radius {radius}, cell {cell:?}");
            }
        }
    }

    /// A4: `set` on a cell outside the sea changes nothing, and `set` on a cell inside changes that
    /// cell and no other.
    ///
    /// Catches a `set` that writes nothing, one that writes the whole sea, and one that turns an
    /// outside cell into index 0.
    #[test]
    fn set_changes_only_cells_inside_the_sea() {
        for (radius, mut outside_cells) in [
            (0, vec![(1, 0), (-1, 0), (0, 1), (0, -1)]),
            (1, vec![(2, 0), (-2, 1), (0, 2), (1, -2), (1, 1), (-1, -1)]),
            (2, vec![(3, -1), (-3, 0), (-1, 3), (0, -3), (2, 1), (1, 2), (-1, -2)]),
            (
                12,
                vec![
                    (13, 0),
                    (-13, 13),
                    (0, 13),
                    (5, -13),
                    (12, 1),
                    (6, 7),
                    (-6, -7),
                    (-12, -1),
                ],
            ),
        ] {
            let mut grid = Grid::new(radius);
            let cell_changed = Cell { q: 0, r: 0 };
            let generic_test_cases = vec![
                (i32::MIN, i32::MIN),
                (i32::MAX, i32::MAX),
                (i32::MAX, i32::MIN),
                (i32::MIN, 0),
                (0, i32::MIN),
            ];
            outside_cells.extend(generic_test_cases);
            for (q, r) in outside_cells {
                let cell = Cell { q, r };
                grid.set(cell, Terrain::Rock);
                for (cell, terrain) in grid.cells() {
                    assert_eq!(terrain, Terrain::Clear, "radius {radius}, cell {cell:?}");
                }
            }
            grid.set(cell_changed, Terrain::Rock);
            for (cell, terrain) in grid.cells() {
                let expected = if cell == cell_changed {
                    Terrain::Rock
                } else {
                    Terrain::Clear
                };
                assert_eq!(terrain, expected, "radius {radius}, cell {cell:?}");
            }
        }
    }

    /// A5: [`Grid::new`] panics with "radius too large for a map" for every radius whose cell
    /// count does not fit in a `u32` (its documented panic).
    ///
    /// The radii cover each step of `3 * R * (R + 1) + 1` that can overflow first: `* 3` (37837 to
    /// 65535), `R * (R + 1)` (65536 to `u32::MAX - 1`) and `R + 1` (`u32::MAX`). `+ 1` alone never
    /// overflows. [`std::panic::catch_unwind`] lets one test check every radius, where
    /// `#[should_panic]` would stop at the first.
    ///
    /// AI-generated (Claude Opus 5.5), rewriting the student's `#[should_panic]` version. Prompt:
    /// "Fix A5 with `catch_unwind` and add more radii".
    #[test]
    fn new_grid_panics_when_the_radius_is_too_large() {
        let radii = [
            // `* 3` overflows: 37837 is the first radius that does not fit, 65535 the last of
            // this range.
            37837,
            37838,
            65535,
            // `R * (R + 1)` overflows.
            65536,
            65537,
            100_000,
            1 << 31,
            u32::MAX - 1,
            // `R + 1` overflows.
            u32::MAX,
        ];
        for radius in radii {
            let result = std::panic::catch_unwind(|| Grid::new(radius));
            let Err(payload) = result else {
                panic!("radius {radius}: Grid::new did not panic");
            };
            assert_eq!(
                payload.downcast_ref::<&str>(),
                Some(&"radius too large for a map"),
                "radius {radius}: wrong panic message"
            );
        }
    }
    // ---- B. `forbidden` / `is_free` ----

    /// B1: [`forbidden`] is exactly the six corners and their neighbours inside the sea.
    ///
    /// Checked twice: against the sizes computed by hand (1, 7, 18, 24, 24 for radii 0, 1, 2, 3, 12)
    /// and against [`near_corner`], cell by cell.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn forbidden_is_the_corners_and_their_neighbours() {
        // Sizes computed by hand (plan, "Reference numbers").
        for (radius, size) in [(0, 1), (1, 7), (2, 18), (3, 24), (12, 24)] {
            let found = forbidden(&Grid::new(radius));
            assert_eq!(found.len(), size, "radius {radius}");
            let expected: BTreeSet<Cell> = CENTRE.disc(radius).filter(|cell| near_corner(radius, *cell)).collect();
            assert_eq!(found, expected, "radius {radius}");
        }
    }

    /// B2: [`is_free`] refuses a cell for each of its reasons alone (a corner or next to one;
    /// outside the sea; an Island, a cliff or a rock on the cell itself; an Island next to it) and
    /// accepts it when none applies.
    ///
    /// A cliff or a rock next to the cell does not make it busy: only Islands must keep their
    /// distance (main §2.3 steps 3–4).
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn is_free_checks_each_reason() {
        let radius = 4;
        let neighbour = Cell { q: 1, r: 0 };
        let corner = Cell { q: 4, r: 0 };
        let blank = Grid::new(radius);
        let banned = forbidden(&blank);

        assert!(is_free(&blank, &banned, CENTRE), "clear, allowed, no neighbour");
        assert!(!is_free(&blank, &banned, corner), "a corner");
        assert!(!is_free(&blank, &banned, Cell { q: 3, r: 0 }), "next to a corner");
        assert!(!is_free(&blank, &banned, Cell { q: 5, r: 0 }), "outside the sea");

        for terrain in [Terrain::Island(IslandId(0)), Terrain::Cliff, Terrain::Rock] {
            let mut grid = blank.clone();
            grid.set(CENTRE, terrain);
            assert!(!is_free(&grid, &banned, CENTRE), "the cell itself is {terrain:?}");
        }

        let mut grid = blank.clone();
        grid.set(neighbour, Terrain::Island(IslandId(3)));
        assert!(!is_free(&grid, &banned, CENTRE), "next to an Island");

        for terrain in [Terrain::Cliff, Terrain::Rock] {
            let mut grid = blank.clone();
            grid.set(neighbour, terrain);
            assert!(is_free(&grid, &banned, CENTRE), "next to a {terrain:?}");
        }
    }

    // ---- C. helper contracts ----

    /// C1: with no free cell, [`place_island`] returns `false` and leaves the grid exactly as it was
    /// (its documented guarantee).
    ///
    /// Two full seas: radius 1, where every cell is forbidden, and radius 4 with every allowed cell
    /// covered by a rock.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (the new `place_island` signature).
    #[test]
    fn place_island_without_room_changes_nothing() {
        // R = 1: every cell is forbidden. R = 4: every allowed cell filled by hand.
        let mut full = Grid::new(4);
        for cell in allowed_cells(4) {
            full.set(cell, Terrain::Rock);
        }
        for mut grid in [Grid::new(1), full] {
            let banned = forbidden(&grid);
            let before = grid.terrain.clone();
            for seed in 0..20 {
                let mut free = FreeList::new(&grid, &banned);
                let placed = place_island(&mut grid, &mut free, &mut rng(seed), IslandId(0));
                assert!(!placed, "radius {}, seed {seed}", grid.radius);
                assert_eq!(grid.terrain, before, "radius {}, seed {seed}", grid.radius);
            }
        }
    }

    /// C2: when the only free cell has no free neighbour, [`place_island`] still places the Island,
    /// as that one cell.
    ///
    /// On radius 2 only the centre is allowed, so a 2- or 3-cell footprint never fits and the size
    /// fallback must reach 1 for every seed.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (the new `place_island` signature).
    #[test]
    fn place_island_falls_back_to_one_cell() {
        for seed in 0..50 {
            // R = 2: only the centre is allowed.
            let mut grid = Grid::new(2);
            let banned = forbidden(&grid);
            let mut free = FreeList::new(&grid, &banned);
            assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(5)));
            assert_eq!(
                cells_with(&grid, Terrain::Island(IslandId(5))),
                vec![CENTRE],
                "seed {seed}"
            );
            assert_eq!(
                grid.cells().filter(|(_, t)| *t != Terrain::Clear).count(),
                1,
                "seed {seed}"
            );
        }
    }

    /// C3: when no free cell has two free neighbours, [`place_island`] never builds a 3-cell
    /// footprint, and still builds footprints of both 1 and 2 cells.
    ///
    /// The sea is radius 4 with every allowed cell covered except two neighbours, so the size limit
    /// must fall from 3 to 2 and the random size must still be drawn below it.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (the new `place_island` signature).
    #[test]
    fn place_island_falls_back_to_two_cells() {
        let pair = [CENTRE, Cell { q: 1, r: 0 }];
        let mut crowded = Grid::new(4);
        for cell in allowed_cells(4) {
            if !pair.contains(&cell) {
                crowded.set(cell, Terrain::Rock);
            }
        }
        let banned = forbidden(&crowded);
        let mut sizes = BTreeSet::new();
        for seed in 0..100 {
            let mut grid = crowded.clone();
            let mut free = FreeList::new(&grid, &banned);
            assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(0)));
            let footprint = cells_with(&grid, Terrain::Island(IslandId(0)));
            assert!(
                footprint.iter().all(|cell| pair.contains(cell)),
                "seed {seed}: {footprint:?}"
            );
            sizes.insert(footprint.len());
        }
        assert_eq!(sizes, BTreeSet::from([1, 2]));
    }

    /// C4: on an empty radius-6 sea, [`place_island`] writes 1–3 connected cells, all with the given
    /// [`IslandId`], none on or next to a corner, and nothing else.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (the new `place_island` signature).
    #[test]
    fn place_island_builds_a_valid_footprint() {
        let radius = 6;
        for seed in 0..200 {
            let mut grid = Grid::new(radius);
            let banned = forbidden(&grid);
            let mut free = FreeList::new(&grid, &banned);
            assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(7)));
            let footprint = cells_with(&grid, Terrain::Island(IslandId(7)));
            assert!((1..=3).contains(&footprint.len()), "seed {seed}: {footprint:?}");
            assert!(is_connected(&footprint), "seed {seed}: {footprint:?}");
            assert!(
                footprint.iter().all(|c| !near_corner(radius, *c)),
                "seed {seed}: {footprint:?}"
            );
            let others = grid.cells().filter(|(_, t)| *t != Terrain::Clear).count();
            assert_eq!(others, footprint.len(), "seed {seed}: something else was written");
        }
    }

    /// C5: [`place_cliffs`] fills exactly as many free cells as it is asked for, and refuses one more
    /// without changing the grid.
    ///
    /// Radius 3 has 13 allowed cells: 13 cliffs cover all of them, which is only possible because
    /// cliffs may touch one another; 14 must fail. Catches `<` written as `<=`.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn place_cliffs_capacity_is_exact() {
        let allowed = allowed_cells(3);
        assert_eq!(allowed.len(), 13);
        let banned = forbidden(&Grid::new(3));

        let mut grid = Grid::new(3);
        assert!(place_cliffs(&mut grid, &banned, &mut rng(0), 13));
        assert_eq!(cells_with(&grid, Terrain::Cliff), allowed);

        let mut grid = Grid::new(3);
        let before = grid.terrain.clone();
        assert!(!place_cliffs(&mut grid, &banned, &mut rng(0), 14));
        assert_eq!(grid.terrain, before);
    }

    /// C6: [`place_rocks`] turns only clear, allowed cells into rocks: Island and cliff cells already
    /// on the grid stay, forbidden cells stay clear, and one rock more than the clear allowed cells
    /// is refused without changing the grid.
    ///
    /// A rock written over an Island cell would be invisible in a finished map (a 3-cell Island
    /// would just become a 2-cell one), so only this unit test can catch it.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn place_rocks_only_covers_clear_allowed_water() {
        let land = [
            (CENTRE, Terrain::Island(IslandId(0))),
            (Cell { q: 1, r: 0 }, Terrain::Island(IslandId(0))),
            (Cell { q: -2, r: 1 }, Terrain::Cliff),
        ];
        let mut start = Grid::new(4);
        for (cell, terrain) in land {
            start.set(cell, terrain);
        }
        let banned = forbidden(&start);
        let water: Vec<Cell> = allowed_cells(4)
            .into_iter()
            .filter(|cell| land.iter().all(|(l, _)| l != cell))
            .collect();
        assert_eq!(water.len(), 34);

        let mut grid = start.clone();
        assert!(place_rocks(&mut grid, &banned, &mut rng(0), 34));
        assert_eq!(cells_with(&grid, Terrain::Rock), water);
        for (cell, terrain) in land {
            assert_eq!(grid.terrain(cell), Some(terrain), "{cell:?} was overwritten");
        }

        let mut grid = start.clone();
        assert!(!place_rocks(&mut grid, &banned, &mut rng(0), 35));
        assert_eq!(grid.terrain, start.terrain);
    }

    /// C7: [`free_cells`] lists every free cell once, in [`Cell::disc`] order, as its doc says.
    ///
    /// The rng picks from this list by position, so another order would give another sea for the
    /// same seed and break replays (main §10.1).
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn free_cells_are_in_disc_order() {
        let mut grid = Grid::new(5);
        grid.set(CENTRE, Terrain::Island(IslandId(0)));
        let banned = forbidden(&grid);
        let found = free_cells(&grid, &banned);
        let expected: Vec<Cell> = allowed_cells(5)
            .into_iter()
            .filter(|cell| *cell != CENTRE && cell.distance(CENTRE) >= 2)
            .collect();
        assert_eq!(found, expected);
    }
    /// C8: after every Island, the [`FreeList`] that [`place_island`] updates holds exactly the
    /// cells a full rescan with [`free_cells`] finds, each once, and `position` points every one
    /// of them to its place in `cells` and nothing else.
    ///
    /// [`free_cells`] is the slow reference (checked on its own by B2 and C7); this test proves
    /// that the incremental updates never drift from it, until the sea is full.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "try to implement the proposal".
    #[test]
    fn free_list_matches_a_full_rescan() {
        for (radius, seed) in [(4, 0), (6, 1), (12, 2), (12, 3)] {
            let mut grid = Grid::new(radius);
            let banned = forbidden(&grid);
            let mut free = FreeList::new(&grid, &banned);
            let mut rng = rng(seed);
            for id in 0..=u8::MAX {
                let placed = place_island(&mut grid, &mut free, &mut rng, IslandId(id));
                let ctx = format!("radius {radius}, seed {seed}, after Island {id}");

                let mut listed = free.cells.clone();
                listed.sort_unstable();
                let mut rescan = free_cells(&grid, &banned);
                rescan.sort_unstable();
                assert_eq!(listed, rescan, "{ctx}: cells");

                for (at, cell) in free.cells.iter().enumerate() {
                    let slot = grid.index(*cell).expect("free cells are in the sea");
                    assert_eq!(free.position[slot], Some(at), "{ctx}: position of {cell:?}");
                }
                let tracked = free.position.iter().filter(|p| p.is_some()).count();
                assert_eq!(tracked, free.cells.len(), "{ctx}: stale positions");

                if !placed {
                    assert!(free.cells.is_empty(), "{ctx}: failed with free cells left");
                    break;
                }
            }
            assert!(
                free.cells.is_empty(),
                "radius {radius}: 256 Islands never filled the sea"
            );
        }
    }

    // ---- D. spec properties (proptest) ----

    /// Strategy for params that always fit: radius 3–20, at most one Island per 24 allowed cells,
    /// at most one cliff and one rock per 8 allowed cells.
    ///
    /// A 3-cell footprint and its neighbours block at most 12 cells, so the Islands use at most
    /// half of the allowed cells and the cliffs and rocks always find room.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn sensible_params() -> impl Strategy<Value = Params> {
        (3_u32..=20)
            .prop_flat_map(|radius| {
                let allowed = allowed_cells(radius).len();
                let islands = u8::try_from(allowed / 24).unwrap_or(u8::MAX);
                let small = u16::try_from(allowed / 8).unwrap_or(u16::MAX);
                (Just(radius), 0..=islands, 0..=small, 0..=small)
            })
            .prop_map(|(radius, islands, cliffs, rocks)| params(radius, islands, cliffs, rocks))
    }

    /// Strategy for any params on a small sea: radius 0–20, every count over its whole range,
    /// 0 and the maximum included (main §10.5: "no cliffs and no rocks, and absurdly many").
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn any_params() -> impl Strategy<Value = Params> {
        (0_u32..=20, any::<u8>(), any::<u16>(), any::<u16>())
            .prop_map(|(radius, islands, cliffs, rocks)| params(radius, islands, cliffs, rocks))
    }

    proptest! {
        /// D1: for params with room to spare and any seed, `place_terrain` succeeds and the map obeys
        /// every rule of [`assert_terrain_rules`].
        ///
        /// Kept apart from D2 because random absurd params almost always fail, and rules checked only
        /// on success would then check almost nothing.
        ///
        /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
        /// to implement. Implement them".
        #[test]
        fn sensible_params_give_a_valid_sea(params in sensible_params(), seed in any::<u64>()) {
            let result = place_terrain(&params, &mut rng(seed));
            let ctx = format!("seed {seed}, {params:?}");
            let Ok(map) = result else {
                panic!("{ctx}: {result:?}");
            };
            assert_terrain_rules(&map, &params, &ctx);
        }

        /// D2: for any params on a small sea and any seed, `place_terrain` never panics. A success
        /// obeys every rule of [`assert_terrain_rules`]; a failure is [`GenError::CantPlace`].
        ///
        /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
        /// to implement. Implement them".
        #[test]
        fn any_params_never_panic(params in any_params(), seed in any::<u64>()) {
            let ctx = format!("seed {seed}, {params:?}");
            match place_terrain(&params, &mut rng(seed)) {
                Ok(map) => assert_terrain_rules(&map, &params, &ctx),
                Err(error) => assert!(matches!(error, GenError::CantPlace { .. }), "{ctx}: {error:?}"),
            }
        }
    }

    // ---- E. exact boundaries and errors ----

    /// Run `place_terrain` on `params` with seed 0.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn generate(params: &Params) -> Result<DefaultMap, GenError> {
        place_terrain(params, &mut rng(0))
    }

    /// The error `place_terrain` returns when `item` does not fit, without the map: tests compare
    /// `result.map(|_| ())` with it.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn cant_place(item: GenErrItem) -> Result<(), GenError> {
        Err(GenError::CantPlace { item })
    }

    /// E1: the default params of main §10.2 succeed for 100 seeds, and every map obeys
    /// [`assert_terrain_rules`].
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn default_params_always_fit() {
        let params = Params::default();
        for seed in 0..100 {
            let result = place_terrain(&params, &mut rng(seed));
            let Ok(map) = result else {
                panic!("seed {seed}: {result:?}");
            };
            assert_terrain_rules(&map, &params, &format!("seed {seed}"));
        }
    }

    /// E2, E3: with no Island, cliff or rock the whole sea is clear water, for radius 12 and for
    /// the tiny radii 0 and 1 (main §2.3: "a sea with neither is a perfectly ordinary sea").
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn empty_params_give_a_clear_sea() {
        for radius in [0, 1, 12] {
            let map = generate(&params(radius, 0, 0, 0)).expect("nothing to place");
            let found = census(&map);
            assert_eq!(found.clear, cell_count(radius), "radius {radius}");
        }
    }

    /// E4, E6: an Island that finds no free cell fails with [`GenErrItem::Island`]: one Island on
    /// radius 0 or 1 (no allowed cell), two on radius 2 (one allowed cell).
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn island_without_room_is_an_error() {
        for (radius, islands) in [(0, 1), (1, 1), (2, 2)] {
            let result = generate(&params(radius, islands, 0, 0)).map(|_| ());
            assert_eq!(
                result,
                cant_place(GenErrItem::Island),
                "radius {radius}, {islands} Islands"
            );
        }
    }

    /// E5: on radius 2 the centre is the only allowed cell, so one Island is exactly
    /// `{(0, 0)}` and the other 18 cells are clear, whatever the seed.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn single_island_on_radius_two_is_the_centre() {
        let params = params(2, 1, 0, 0);
        for seed in 0..50 {
            let map = place_terrain(&params, &mut rng(seed)).expect("the centre is free");
            let found = census(&map);
            assert_eq!(
                found.islands,
                BTreeMap::from([(IslandId(0), vec![CENTRE])]),
                "seed {seed}"
            );
            assert_eq!(found.clear, 18, "seed {seed}");
        }
    }

    /// E7: radius 3 has exactly 13 allowed cells: 13 rocks cover all of them, 14 fail with
    /// [`GenErrItem::Rock`].
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn rock_capacity_is_exact() {
        let map = generate(&params(3, 0, 0, 13)).expect("13 rocks fit");
        assert_eq!(census(&map).rocks, allowed_cells(3));
        let result = generate(&params(3, 0, 0, 14)).map(|_| ());
        assert_eq!(result, cant_place(GenErrItem::Rock));
    }

    /// E8: 13 cliffs fit on radius 3, which requires cliffs to touch one another; 14 fail with
    /// [`GenErrItem::Cliff`].
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn cliff_capacity_is_exact() {
        let map = generate(&params(3, 0, 13, 0)).expect("13 cliffs fit");
        assert_eq!(census(&map).cliffs, allowed_cells(3));
        let result = generate(&params(3, 0, 14, 0)).map(|_| ());
        assert_eq!(result, cant_place(GenErrItem::Cliff));
    }

    /// E9: on the default sea, `u8::MAX` Islands, `u16::MAX` cliffs or `u16::MAX` rocks fail with
    /// the matching [`GenErrItem`], without panicking or hanging (main §10.5).
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn absurd_counts_are_errors() {
        let base = Params::default();
        let cases = [
            (base.with_island_count(u8::MAX), GenErrItem::Island),
            (base.with_cliff_count(u16::MAX), GenErrItem::Cliff),
            (base.with_rock_count(u16::MAX), GenErrItem::Rock),
        ];
        for (params, item) in cases {
            assert_eq!(generate(&params).map(|_| ()), cant_place(item), "{params:?}");
        }
    }

    /// E10: when several items cannot fit, the error names the first step that fails: Islands
    /// before cliffs, cliffs before rocks (the order of main §2.3 steps 3–5). Radius 1 has no
    /// allowed cell, so every item fails there.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn first_failing_step_is_reported() {
        let cases = [
            (params(1, 1, 1, 1), GenErrItem::Island),
            (params(1, 0, 1, 1), GenErrItem::Cliff),
            (params(1, 0, 0, 1), GenErrItem::Rock),
        ];
        for (params, item) in cases {
            assert_eq!(generate(&params).map(|_| ()), cant_place(item), "{params:?}");
        }
    }

    /// E11: `place_terrain` panics with "radius too large for a map" for radius 37837, the
    /// documented panic. `check_params` refuses that radius first in `Chart::generate`.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn place_terrain_panics_when_the_radius_is_too_large() {
        let params = params(37_837, 0, 0, 0);
        let result = std::panic::catch_unwind(|| place_terrain(&params, &mut rng(0)));
        let Err(payload) = result else {
            panic!("place_terrain did not panic");
        };
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"radius too large for a map"));
    }

    // ---- F. determinism ----

    /// The sea `Chart::generate` will build from game seed `seed`: `place_terrain` fed with the
    /// generation stream of [`crate::seeds::derive`].
    ///
    /// # Panics
    ///
    /// Panics if `params` do not fit; the tests only pass the default params, which always do.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    fn from_game_seed(seed: u64, params: &Params) -> DefaultMap {
        let mut streams = crate::seeds::derive(seed);
        place_terrain(params, &mut streams.generation).expect("default params fit")
    }

    /// F1: the same game seed and params give the same sea, cell by cell (main §2.3 step 1,
    /// §10.1), for 20 seeds and `u64::MAX`.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn same_seed_same_sea() {
        let params = Params::default();
        for seed in (0..20).chain([u64::MAX]) {
            assert_eq!(
                from_game_seed(seed, &params),
                from_game_seed(seed, &params),
                "seed {seed}"
            );
        }
    }

    /// F2: ten different game seeds give ten different seas: the rng really drives generation.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn different_seeds_different_seas() {
        let params = Params::default();
        let maps: Vec<DefaultMap> = (0..10).map(|seed| from_game_seed(seed, &params)).collect();
        for (i, a) in maps.iter().enumerate() {
            for b in &maps[i + 1..] {
                assert_ne!(a, b, "two seeds gave the same sea");
            }
        }
    }

    /// F3: game seed 42 with the default params gives exactly [`KNOWN_SEA_42`].
    ///
    /// It fails only if the algorithm or the `rand` version pinned in `Cargo.lock` changes. Either
    /// change also breaks the replay of recorded games (main §10.1), so update the constant on
    /// purpose, never just to make the test pass.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn known_sea_for_seed_42() {
        let map = from_game_seed(42, &Params::default());
        let found: Vec<(i32, i32, Terrain)> = CENTRE
            .disc(map.radius())
            .filter_map(|cell| match map.terrain(cell) {
                Some(Terrain::Clear) | None => None,
                Some(terrain) => Some((cell.q, cell.r, terrain)),
            })
            .collect();
        assert_eq!(found, KNOWN_SEA_42);
    }

    /// Every non-clear cell of the sea of F3, in [`Cell::disc`] order, as `(q, r, terrain)`:
    /// 14 Island cells (8 Islands), 6 cliffs and 12 rocks. Recorded from the generator on
    /// 2026-12-21, after the switch to [`FreeList`].
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (the sea re-recorded).
    const KNOWN_SEA_42: &[(i32, i32, Terrain)] = &[
        (-12, 4, Terrain::Rock),
        (-10, 11, Terrain::Rock),
        (-9, 8, Terrain::Cliff),
        (-7, -4, Terrain::Cliff),
        (-6, 1, Terrain::Rock),
        (-5, 11, Terrain::Rock),
        (-4, -3, Terrain::Rock),
        (-4, 1, Terrain::Rock),
        (-3, -1, Terrain::Rock),
        (-2, -3, Terrain::Rock),
        (-1, 4, Terrain::Cliff),
        (1, -2, Terrain::Cliff),
        (1, 1, Terrain::Cliff),
        (2, -1, Terrain::Rock),
        (2, 7, Terrain::Rock),
        (2, 9, Terrain::Island(IslandId(5))),
        (3, -3, Terrain::Island(IslandId(0))),
        (3, -2, Terrain::Island(IslandId(0))),
        (3, -1, Terrain::Island(IslandId(0))),
        (3, 4, Terrain::Island(IslandId(1))),
        (3, 9, Terrain::Island(IslandId(5))),
        (4, 6, Terrain::Island(IslandId(2))),
        (4, 7, Terrain::Island(IslandId(2))),
        (6, 5, Terrain::Island(IslandId(6))),
        (6, 6, Terrain::Island(IslandId(6))),
        (7, -8, Terrain::Cliff),
        (7, 5, Terrain::Island(IslandId(6))),
        (8, -3, Terrain::Rock),
        (8, -2, Terrain::Island(IslandId(7))),
        (10, -4, Terrain::Island(IslandId(3))),
        (10, -2, Terrain::Rock),
        (11, -3, Terrain::Island(IslandId(4))),
    ];

    // ---- G. randomness and what the spec allows ----

    /// G1: over 200 default seas, footprints of 1, 2 and 3 cells all occur.
    ///
    /// Every rule of D holds for a generator that always builds 1-cell Islands; this test does
    /// not.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn every_footprint_size_occurs() {
        let params = Params::default();
        let mut sizes = BTreeSet::new();
        for seed in 0..200 {
            let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
            sizes.extend(census(&map).islands.values().map(Vec::len));
        }
        assert_eq!(sizes, BTreeSet::from([1, 2, 3]));
    }

    /// G2: one rock, one cliff, or one Island on radius 3 covers each of the 13 allowed cells for
    /// some seed out of 500, and never anything else.
    ///
    /// Catches a generator that always takes the first candidates instead of sampling (for
    /// Islands: one that never shuffles the seeds of [`FreeList`]), and a wrong forbidden set.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; the Island case after "try to implement the proposal".
    #[test]
    fn every_allowed_cell_is_reachable() {
        let allowed: BTreeSet<Cell> = allowed_cells(3).into_iter().collect();
        for params in [params(3, 0, 0, 1), params(3, 0, 1, 0), params(3, 1, 0, 0)] {
            let mut reached = BTreeSet::new();
            for seed in 0..500 {
                let map = place_terrain(&params, &mut rng(seed)).expect("one item fits");
                let found = census(&map);
                reached.extend(found.rocks);
                reached.extend(found.cliffs);
                reached.extend(found.islands.into_values().flatten());
            }
            assert_eq!(reached, allowed, "{params:?}");
        }
    }

    /// G3: some default sea has a rock next to an Island. Main §2.3 step 5 allows rocks anywhere
    /// except near corners, "Island anchorages included"; placing rocks with [`is_free`] would
    /// wrongly refuse them and lower how many rocks fit.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn rocks_reach_island_anchorages() {
        let params = Params::default();
        let found = (0..200).any(|seed| {
            let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
            let found = census(&map);
            found
                .rocks
                .iter()
                .any(|rock| found.islands.values().flatten().any(|cell| rock.distance(*cell) == 1))
        });
        assert!(found, "no rock next to an Island in 200 seas");
    }

    /// G4: some default sea has two neighbouring cliffs. Main §2.3 step 4 only forbids a cliff next
    /// to an Island; refusing touching cliffs would lower how many fit.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn cliffs_may_touch() {
        let params = Params::default();
        let found = (0..200).any(|seed| {
            let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
            let cliffs = census(&map).cliffs;
            cliffs.iter().any(|a| cliffs.iter().any(|b| a.distance(*b) == 1))
        });
        assert!(found, "no two adjacent cliffs in 200 seas");
    }

    // ---- H. scale ----

    /// H1: a sea of radius 400 (main §2.1: "radius four or radius four hundred") with the default
    /// counts succeeds and obeys [`assert_terrain_rules`].
    ///
    /// Under a second in a debug build since [`FreeList`]; before it, Island placement alone took
    /// over a minute at this size with 255 Islands.
    ///
    /// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
    /// to implement. Implement them"; then "try to implement the proposal"
    /// (no longer ignored).
    #[test]
    fn radius_400_sea() {
        let params = Params::default().with_archipelago_radius(400);
        let map = place_terrain(&params, &mut rng(0)).expect("default counts fit");
        assert_terrain_rules(&map, &params, "radius 400");
    }
}
