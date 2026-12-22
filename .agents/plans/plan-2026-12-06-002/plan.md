# Plan: terrain generation, steps 3–5 (main §2.3)

## Goal

Given `Params` and an rng already seeded by `Chart::generate` (steps 1–2, out of scope), build a
`DefaultMap` holding the Island footprints, the cliffs and the rocks. Connectivity, Treasures and
solvability (steps 6–9) are out of scope.

## API

A crate-private helper in `crates/chart/src/generation.rs`, called by `Chart::generate`
(protocol §8):

```rust
pub(crate) fn place_terrain(params: &Params, rng: &mut impl Rng) -> Result<DefaultMap, GenError>;
```

Failures are `GenError::CantPlace { item: Island | Cliff | Rock }`. `GenError` is not in `common`
yet; until it is, each failure is a `todo!` naming the variant. `common` is not modified.

## State

`DefaultMap` is immutable, so the sea under construction is a `Grid`: a `Vec<Terrain>` stored
column by column, with `index(q, r) = starts[q + R] + (r - max(-R, -R - q))` (O(1) lookups), in
the same order as `Cell::disc`. No `HashMap`/`HashSet` (main §10.1).

## Algorithm

0. Forbidden zone: the 6 corners and their in-sea neighbours (an all-Clear `DefaultMap` gives
   `corners()` and `contains()`).
1. Islands, for each id in `0..island_count`: a free cell is Clear, not forbidden, and has no
   Island neighbour. Pick a random seed among the free cells, then a size in `1..=limit`; grow
   only from the seed's free neighbours, which covers every shape up to 3 cells. A seed without
   enough free neighbours is discarded; when no seed fits, the limit goes 3 → 2 → 1. Cells are
   written only once the whole footprint is chosen. No free cell → `CantPlace { Island }`.
2. Cliffs: `cliff_count` distinct free cells (same rule; cliffs may touch each other).
   Too few → `CantPlace { Cliff }`.
3. Rocks: `rock_count` distinct Clear, non-forbidden cells (they may touch land).
   Too few → `CantPlace { Rock }`.
4. Build the `DefaultMap` from the grid.

Zero cliffs or rocks need no special case.

## Tests (properties over many seeds)

Exact counts; each footprint has 1–3 connected cells; no two footprints touch; no cliff touches a
footprint; nothing on or next to a corner; same rng state ⇒ same map; crowded sea ⇒ the right
`CantPlace`, no hang.
