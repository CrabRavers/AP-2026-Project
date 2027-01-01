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

The student writes the code. This plan says what each property must guarantee and which bugs it must
catch, not how to write it.

### What is missing

| Property of §10.5 | Any seed and params (proptest) | Fixed params only |
|---|---|---|
| Generation, steps 3–7 | D1, D2, L8 | |
| Generation: every world is solvable | **missing** | E1, E2 |
| All of it with no cliffs, no rocks, or absurdly many | steps 3–5 only (D2) | E1, E4 |
| Soundness: every Clue holds for the Treasure | **missing** | C1, E1 |
| Sufficiency: one water cell left, as many Clues as Islands | **missing** | E1, E2 |
| Determinism: the same seed gives the same world | **missing** | F1, L7, C5, E5 |

So everything new goes in `tests/world.rs`, on `generate_world`. No production code changes.

### The three properties

| # | Params | Guarantee |
|---|---|---|
| P1 | with room to spare, at least 3 Islands | `generate_world` succeeds, and the world keeps every rule of generation, soundness and sufficiency |
| P2 | anything on a small sea, mostly impossible | never panics and always returns. A world obeys the same rules as in P1; a failure is `CantPlace`, `WaterNotConnected` or `Unsolvable` |
| P3 | as P1 | the same game seed, through `seeds::derive`, gives the same map, Treasure and Clues twice |

- `assert_valid_world` already checks every rule of P1, with oracles that do not use the code under
  test. Soundness and sufficiency are not separate properties: each would generate the same worlds
  again, and the failure message already names the rule that broke.
- P1 and P2 stay apart for the reason given in D1: most absurd params fail, so rules checked only on
  success would check little.
- Zero cliffs and zero rocks must be drawn on purpose, also both together. In a plain range up to 55
  they almost never come up.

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

| Property | Params tried | Time |
|---|---|---|
| P1 | radius 6–12, from 3 Islands to one per 24 allowed cells, cliffs and rocks up to 1/8 each | 1.9 s (5.4 s up to radius 20) |
| P2 | radius 0–8, 0–8 Islands, cliffs and rocks each zero, 1–20, any `u16` or the maximum | 4.3 s (0.3 s from 2 Islands up) |
| P3 | as P1 | 2.2 s |

- P1 and P3: radius 6 to 12 and at least 3 Islands. `sensible_params` does not fit as it is: it
  starts at radius 3 and 0 Islands, where no world is solvable.
- P2: radius up to 8. With 0–8 Islands the trial met all four outcomes: 23 worlds, 225 `CantPlace`,
  1 `WaterNotConnected`, 7 `Unsolvable`. From 2 Islands up, `Unsolvable` never came up.

### Bugs to insert, one at a time

Restore the file after each. At least the property named must fail.

| Bug | Caught by |
|---|---|
| `generate_world` returns the world without calling `check_clues` | P1 |
| one Clue too few | P1 |
| the radius of a `Within` one smaller: false of the Treasure | P1 |
| `water_connectivity_check` always true | P1 |
| the Treasure chosen among all clear cells | P1 |
| a panic instead of the error when the rocks do not fit | P2 |
| a generator that does not come from the seed, in any step | P3 |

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
3. `test(chart)`: P1, P2, P3
4. `docs(agents)`: `result.md`

The local changes to `common` and `Cargo.lock` are not part of this issue: leave them out.

## Validation

- `cargo test -p chart`, three times as CI does
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`
- `cargo fmt --all --check`
- the table of bugs above
