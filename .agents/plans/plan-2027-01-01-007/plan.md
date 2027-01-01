# Issue #6: property tests for generation

The issue: "proptest over seeds and params, including zero and absurd cliff/rock counts: all the
generation, soundness, sufficiency and determinism properties of main §10.5."

Two parts, in this order, in separate commits: first the tests are split by step (code only moves),
then the missing properties are added.

## Part 1: split the tests

`generation/tests.rs` has 1666 lines and covers every step; `tests/clues.rs` mixes the Clues with the
whole world. After the split there is one file per step, and `tests.rs` keeps only the helpers that
more than one file uses. The files below it see those helpers through `use super::*`, so nothing
becomes `pub`.

| File | Tests of | Groups |
|---|---|---|
| `tests.rs` | nothing: shared helpers and the list of modules | |
| `tests/grid.rs` | `Grid` | A |
| `tests/placement.rs` | `forbidden`, `is_free`, `place_*`, `FreeList` | B, C |
| `tests/terrain.rs` | `place_terrain`, steps 3–5 | D, E, F, G, H |
| `tests/water.rs` | `water_connectivity_check`, step 6 | W |
| `tests/treasure.rs` | `choose_treasure`, step 7 | T |
| `tests/map.rs` | `generate_map`, steps 3–7 | L |
| `tests/clues.rs` | `check_clues` and `generate_clues`, steps 8–9 | S, C |
| `tests/world.rs` | `generate_world`, steps 3–9 | E |

Rules:

- No test or helper changes: names, bodies and doc comments (with their AI prompts) stay as they are.
  The section banners become the module docs of the files.
- Only files written by the student are touched. `params.rs` and `seeds.rs` keep their tests.
- Check: the same 84 tests pass, and every item is found unchanged after the move.

## Part 2: the properties

The student asked AI to write the code ("lgtm, implement them"). This plan says what each property must
guarantee and which bugs it must catch.

### What the first version missed

The first version of this plan had three properties: valid worlds, any params, same seed. The student
asked whether they cover every case of the issue. They do not: with 37 bugs inserted one at a time in
a copy, they let 11 through.

| Gap | Why the three missed it |
|---|---|
| a false `Beyond`, `HalfPlane` or `Nearer` | `generate_world` throws away a world with a false Clue and tries again, so the world it returns is always sound. Soundness must be tested on the Clues *before* the check |
| the check does not look at which cell is left | same reason: it only shows when `check_clues` is asked directly |
| an exact fit refused, fewer rocks than asked, the wrong item in the error | any error was accepted, without asking whether it was the right one |
| an error that changes from run to run | determinism was tried only on params that succeed |
| a generator that ignores the seed, or half of it | it gives the same world twice, so "same seed" passes |

### The six properties

P1–P4 go in `tests/world.rs`, P5 in `tests/clues.rs`, where `sea_with_clues` already builds its input, P6
in `tests/terrain.rs`. No production code changes.

| # | Tests | Params | Guarantee |
|---|---|---|---|
| P1 | `generate_world` | with room to spare, at least 3 Islands | it succeeds, and the world keeps every rule of generation, soundness and sufficiency |
| P2 | `generate_world` | anything on a small sea | it never panics and always returns. A world obeys the same rules as in P1; a failure is `CantPlace`, `WaterNotConnected` or `Unsolvable` |
| P3 | `generate_world` | those of P1 and those of P2 | the same game seed, through `seeds::derive`, gives the same result twice, errors included |
| P4 | `generate_world` | as P1 | two game seeds that differ in one bit, any of the 64, give different worlds |
| P5 | `generate_clues`, `check_clues` | any sea with room to spare, 0–2 Islands included | every draw gives one Clue per Island, all different, true and tight, even when the world is not solvable. `check_clues` agrees with a direct count, for the Treasure's cell and for other cells |
| P6 | `place_terrain` | no Islands, counts around the number of allowed cells | it succeeds exactly when cliffs plus rocks fit; otherwise the error names the first item that does not |

- `assert_valid_world` and `assert_valid_clues` already check the rules of P1, P2 and P5, and
  `cells_left` is the direct count.
- P6 has no Islands because only then the capacity is an exact number: the allowed cells for the
  cliffs, those left for the rocks.
- Zero cliffs and zero rocks must be drawn on purpose, also both together. In a plain range up to 55
  they almost never come up.

### Every case the issue asks for

| §10.5 and the issue | Any seed and params |
|---|---|
| Water connected by clear water alone | P1, P2 (L8) |
| Footprints do not touch, no cliff touches one | P1, P2 (D1, D2, L8) |
| Treasure on clear water, away from land and corners | P1, P2 (L8) |
| Corners clear, nothing on them or next to them | P1, P2, P6 (D1, D2, L8) |
| Every world passes the solvability check | P1, P2 |
| No cliffs and no rocks | P1–P6 |
| Absurdly many of both | P2, P3, P6 (D2) |
| Soundness: every Clue holds for the Treasure | P5 before the check, P1 after it |
| Sufficiency: one water cell left, as many Clues as Islands | P1, P2, P5 |
| Determinism: the same seed twice | P3, and P4 for the opposite |

In brackets, the properties that already exist. §10.1 also suggests comparing two processes: the known
answers for seed 42 (F3, L7, E6) do it, since they were recorded by another process.

### Limits on the params, measured

Debug build, `generate_world`, throwaway code outside the repository.

| Params | Result |
|---|---|
| 0 or 1 Island | always `Unsolvable`, after all 1000 attempts: 0.5 s per case at radius 6, 1.8 s at 12, 4.8 s at 20 |
| 2 Islands | 0.06 s on average at radius 6, 0.5 s at 12. At radius 16 and 20 some seeds give `Unsolvable` (3 of 60) |
| 3 Islands or more, radius 6 to 20, up to 1/8 of the allowed cells as cliffs and 1/8 as rocks | always solvable in the trials, at most 0.4 s |
| 1/4 cliffs and 1/4 rocks | `WaterNotConnected` for nearly every seed |
| radius 3 with 3 Islands | usually no room: `CantPlace` |

A trial of each property, 256 cases:

| # | Params tried | Time |
|---|---|---|
| P1, P4 | radius 6–12, from 3 Islands to one per 24 allowed cells, cliffs and rocks up to 1/8 each | 2.4 s, 2.7 s |
| P2 | radius 0–8; mostly 2–8 Islands, sometimes 0, 1 or any `u8`; cliffs and rocks each zero, up to 1/4 of the allowed cells, up to all of them, any `u16` or the maximum | 3.7 s |
| P3 | half from P1, half from P2 | 7.2 s |
| P5 | radius 4–12, from 0 Islands, cliffs and rocks as P1 | 1.4 s |
| P6 | radius 0–8 | 0.1 s |

- The properties run in parallel: the whole suite should go from about 5 s to about 8 s.
- `sensible_params` starts at radius 3 and 0 Islands, where no world is solvable: it gets the radii and the
  smallest number of Islands as arguments, and draws zero counts on purpose. D1 and L8 keep their ranges.
- In the trial P2 gave 51 worlds (12 with no cliffs and no rocks, 10 with more than a quarter of the
  allowed cells covered), 196 `CantPlace`, 5 `WaterNotConnected` and 4 `Unsolvable`. If a change to
  its params loses one of these, the property has become weaker.

### Bugs to insert, one at a time

Tried on the trial version: all 37 are caught, and the correct code passes. These are the ones only
one property catches, so they show whether each property written for real does its job. Restore the
file after each.

| Bug | Caught only by |
|---|---|
| a false `Within`, `Beyond`, `HalfPlane` or `Nearer` | P5 (P1 saw the `Within` in one run of two, when the retries ran out) |
| `check_clues` does not look at which cell is left | P5 |
| cliffs or rocks that fit exactly are refused | P6 |
| fewer rocks placed when they do not all fit | P6 |
| the error for the rocks names the cliffs | P6 |
| the error after the last attempt depends on something other than the seed | P3 |
| the seed is ignored, or cut to 32 bits | P4 |

P1 and P2 mostly catch the same bugs: the solvability or water check skipped, the Treasure on any
clear cell, Islands that touch, at least one rock always placed. Only P1 and P4 notice a bound of 10
worlds, because P2 accepts `Unsolvable`.

Two of the 37 pass all the tests in the repository today: the error that depends on something other
than the seed, and the seed cut to 32 bits.

### When a property fails

Proptest shrinks the case and saves it in `crates/chart/proptest-regressions/`. Commit that file with
the fix: every later run tries the case again.

## Out of scope

- The other properties of §10.5 (wind, application, views, events, weakening): other issues.
- Soundness of the Clue each *Island* holds: generation returns the Clues, and the Islands that hold
  them come with `Chart::generate` (#8).
- `check_params`: `generate_world` is called directly, as the existing tests do.

## Order of work

On a new branch from `origin/main`: `generation` there is the same as on `feat/chartStateSkeleton`,
which is another student's open work.

1. `docs(agents)`: this plan
2. `refactor(chart)`: split the tests by step
3. `test(chart)`: P1–P6
4. `docs(agents)`: `result.md`

The local changes to `common` and `Cargo.lock` are not part of this issue: leave them out.

## Validation

- `cargo test -p chart`, three times as CI does
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`
- `cargo fmt --all --check`
- the table of bugs above
