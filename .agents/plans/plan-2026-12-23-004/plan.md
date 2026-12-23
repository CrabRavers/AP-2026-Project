# Issue #4: water connectivity and Treasure placement

## Goal

Main §2.3 steps 6–7: after `place_terrain` (steps 3–5), refuse a sea whose water is not connected
by clear water alone, choose the Treasure's cell, and retry a bounded number of times when either
step fails.

The student writes the code. This plan says what each piece must guarantee and which inputs break a
wrong version, not how to write it.

Out of scope: Clues and solvability (steps 8–9, issue #5), `Chart::generate` itself, and the full
property suite (issue #6).

## Where

Code in `crates/chart/src/generation.rs`, tests in the new `crates/chart/src/generation/tests.rs`:

- first, the existing `mod tests` moves to its own file (next section);
- three new functions (below) in `generation.rs`, their tests in `generation/tests.rs`;
- the module doc says "Steps 3–5": it becomes 3–7;
- `forbidden` accepts only a `Grid`, while `place_terrain` returns a `DefaultMap`. The Treasure needs
  the same rule: reuse `forbidden`, do not write the corner rule twice;
- `place_terrain` no longer needs `pub(crate)` once the new entry point is its only caller.

Not touched: `params.rs` and `seeds.rs` (written by another git user), `lib.rs` (its `dead_code`
attribute already covers the module), `common`.

## Code and tests in separate files

Requested by the student. `generation.rs` has 1493 lines, about 1160 of them tests.

- `generation.rs` keeps the code and ends with `#[cfg(test)] mod tests;`. The body of the module
  goes to `generation/tests.rs`. `common` does the same in `clues` and `logging`.
- Not in `crates/chart/tests/`: tests there see only the public API, and everything here is private.
  A child module still sees the private items, so nothing has to become public for the tests.
- A pure move, in its own commit, before any new code: only the indentation (and what `cargo fmt`
  re-wraps because of it) changes. The AI declarations and prompts move with their items.
- Check: the same 45 tests pass, with the same names, before and after.
- `params.rs` and `seeds.rs` keep their tests inside: another git user wrote them, so splitting them
  is that person's change to make.

## The three pieces

### 1. Connectivity check (step 6)

Given a map, answer whether every clear cell can be reached from every other by moving between
neighbours through clear water only. Rocks and land both block. Pure: no rng, never panics.

`mod tests` already has a helper called `is_connected`. Give the new function another name, and use
that helper as the independent oracle.

### 2. Treasure choice (step 7)

Given a map and the rng, choose one cell at random among those that are all of:

- clear water (not a rock);
- not next to land. **Cliffs are land too**, not only Islands;
- not a corner of the sea, nor next to one.

Every candidate must be possible. Report the case with no candidate; do not panic. A cell next to a
rock is allowed.

### 3. Bounded attempts

Given `Params` and the rng, return a map and its Treasure that passed steps 3–7, or a `GenError`.
This becomes the entry point `Chart::generate` calls.

| What failed | Result |
|---|---|
| steps 3–5 | `CantPlace` with that item, at once (D2) |
| step 6, on the last attempt | `WaterNotConnected` |
| step 7, on the last attempt | `CantPlace { item: Treasure }` |

Steps 8–9 (issue #5) stay outside this function: when a sea is not solvable, the caller calls it
again with the same rng and gets a new sea. So whoever does #5 or #8 never has to edit this code.

### Measurements for D4

Throwaway code outside the repository, release build. No placement (steps 3–5) failed in any row.

| Radius, Islands, cliffs, rocks | Seas | Refused by step 6 | Refused by step 7 |
|---|---|---|---|
| 12, 8, 6, 12 (default) | 20 000 | 0.31 % | 0 |
| 12, 8, 30, 40 | 5 000 | 6.7 % | 0 |
| 12, 8, 40, 80 | 5 000 | 50 % | 0 |
| 12, 8, 6, 120 | 5 000 | 62 % | 0 |
| 12, 8, 6, 200 | 3 000 | 100 % | not reached |
| 3, 1, 1, 1 | 5 000 | 0 | 2.1 % |

- At a 62 % refusal rate, 100 failures in a row have probability of about 10^-21.
- With 200 rocks no sea passed: more attempts would not help, an error is the right answer.
- Worst case at radius 400: about 0.35 s per attempt with a naive check, so about 35 s before the
  error. Only params that always fail pay this.
- Step 9 will refuse many more seas. Issue #5 must measure again.

## Tests

Hand-built seas use `Grid`, as the existing tests do. Judge results with `common` and the existing
helpers (`allowed_cells`, `near_corner`, `is_connected`), never with the code under test.

### Connectivity

Written by AI on request; each states its prompt.

| # | Sea | Expected |
|---|---|---|
| W1 | all clear, R = 0, 1, 2, 12 | connected |
| W2 | R = 4, centre clear, its 6 neighbours all rocks, all cliffs, or mixed; then any one of them opened | not connected; connected |
| W3 | R = 4, centre a rock, its 6 neighbours all cliffs, or all rocks | connected (D1) |
| W4 | R = 4, column `q = 0` all rocks; then any one cell opened | not connected; connected |
| W5 | R = 6, rocks on every cell at distance 2 from a corner, for each corner | not connected |
| W6 | R = 0, the only cell is a rock or a cliff | not connected, no panic |
| W7 | 100 generated seas with 80 rocks | same answer as the oracle, and both answers occur |

### Treasure

Expected cells come from `allowed_cells`, `near_corner` and `Cell::distance`, never from
`is_free_for_treasure`.

| # | Sea | Expected |
|---|---|---|
| T1 | 500 seeds each: R = 2 empty; R = 3 empty; R = 3 with a rock, a cliff or an Island at the centre; R = 4 empty | the cells chosen are exactly: the centre; 13; 12, 6, 6; 37 |
| T2 | R = 0, R = 1, R = 2 with a rock or a cliff at the centre | `None`, no panic |
| T3 | generated seas: 200 default ones, 200 with R = 8 and many cliffs and rocks | clear cell, at distance >= 2 from every corner and all land |
| T4 | 500 generated seas, R = 3, 1 Island, 1 cliff, 1 rock | `None` exactly when no cell is valid; both answers occur |
| T5 | R = 8 generated seas, same rng seed twice | same cell |
| T6 | one R = 8 sea, a fixed seed | the cell written down once (known answer) |

R = 4 is the smallest empty sea where a valid cell lies on the edge, next to cells outside the sea.

### Whole generation

| # | Params | Expected |
|---|---|---|
| L1 | default; no cliffs and no rocks; crowded R = 8; 100 seeds each | `assert_terrain_rules`, connected, valid Treasure |
| L2 | R = 12 with 120 rocks, 20 seeds | always valid, although most first attempts are disconnected |
| L3 | R = 3, 1 Island, 1 cliff, 1 rock, 500 seeds | always valid, although some first attempts have no cell for the Treasure |
| L4 | R = 1 empty; R = 2 with 1 cliff; R = 12 with 200 rocks | `Treasure`; `Treasure`; `WaterNotConnected` |
| L5 | too many Islands, cliffs, rocks | the matching `CantPlace`, after exactly one attempt (same rng state as one `place_terrain`) |
| L6 | R = 3 with 12 cliffs, 100 seeds: never valid, for two different reasons | the reason the last attempt failed |
| L7 | same game seed twice; game seed 42 | same map and Treasure; known answer |
| L8 | proptest with `sensible_params` | never panics, always valid as in L1 |

`known_sea_for_seed_42` must pass **unchanged**: it tests `place_terrain`, which this issue does not
alter. If it goes red, the order of the rng draws changed.

### Bugs to insert, one at a time

| Bug | Caught by |
|---|---|
| rocks count as passable | W2, W3, W4, W7, L4 |
| rocks must be reached too | W3 |
| cells near the corners are left out | W1, W5, W7 |
| the check looks only at the neighbours of each cell | W4 |
| the Treasure avoids Islands but not cliffs | T1, T3 |
| the Treasure avoids rocks' neighbours | T1 |
| cells outside the sea count as land | T1 (R = 4) |
| the order of the candidates changes | T6 |
| always the first candidate | T1 |
| only one attempt | L2, L3 |
| one attempt too few, or the first error is kept | L6 |
| steps 3–5 are retried | L5 |
| the rng is recreated at each attempt | L2 |

## Order of work

One conventional commit each, `cargo fmt --all` before each:

1. `docs(agents)`: this plan
2. `refactor(chart)`: move the generation tests to their own file
3. `feat(chart)`: connectivity check, with W1–W7
4. `feat(chart)`: Treasure choice, with T1–T6
5. `feat(chart)`: bounded attempts, with L1–L8
6. `docs(agents)`: `result.md`

`Cargo.lock`: every package was updated to its latest version on request, in a commit of its own
(`build: update dependencies`). `rand` stays at 0.10.5, so the sea of each seed does not change.

## Rules that apply here

- Doc comment on every item with what it guarantees; a `# Panics` section if it can panic.
- `unwrap`, `expect` and `panic!` are linted outside tests; `HashMap` and `HashSet` are disallowed.
- Never log the generation seed (protocol) or the Treasure's cell.
- Any function AI writes must say so in its comment, with the prompt (AI policy §2.2).

## Validation

- `cargo test -p chart`
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`
- `cargo fmt --all --check`
- The table of bugs above, restoring the file after each.
- The conformance suite's `generate` cannot run until `Chart::generate` exists; L4–L5 cover its cases
  for steps 3, 6 and 7 until then.
