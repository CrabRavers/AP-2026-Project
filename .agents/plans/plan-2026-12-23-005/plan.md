# Issue #5: Clue generation and solvability check

## Goal

Main §2.3 steps 8–9: give each Island one true, tight Clue built around the Treasure (§4.1), check
that the Clues together leave exactly one water cell, the Treasure's (§4.3), and draw a new world a
bounded number of times when they do not.

The student writes the code. This plan says what each piece must guarantee and which inputs break a
wrong version, not how to write it.

Out of scope: building the Islands from their Clues (#11, #12), `Chart::generate` (#8), the full
property suite (#6), weakening (the Islands' business).

The issue asks for a local copy of `Clue` until the common crate lands. It has landed: use
`common::clues`, no copy.

## Where

- New file `crates/chart/src/generation/clues.rs`: pieces 1 and 2. As a child of `generation` it needs no change to `lib.rs`, whose `dead_code` attribute
  already covers it.
- `generation.rs`: piece 3, the new entry point. The module doc says "Steps 3–7": it becomes 3–9.
  `generate_map` loses `pub(crate)`, since only the entry point calls it. Its code does not change;
  its doc comment names `Chart::generate` as the caller and must be updated.
- New file `generation/tests/clues.rs`: all the new tests (C, S and E). It is a submodule of
  `generation/tests.rs`, so it sees the helpers already there without making them public. In
  `tests.rs` only `mod clues;` is added.
- The existing tests stay in `generation/tests.rs`. Splitting them by step is a move-only commit left
  to #6, as the student decided: #4 is still in review, and splitting the file now would make its
  changes hard to merge.

Not touched: `params.rs` and `seeds.rs` (another git user wrote them), `lib.rs`, `common`,
`Cargo.toml`.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | Clues are as tight as possible from the first attempt | §4.1 asks for it. Looser Clues that tighten at each rejection barely help: half of the Clues settle the matter in 20 % of the worlds instead of 26 % |
| D2 | The cells a Clue names are Island cells and the six corners | §4.1 wants cells that mean something to a Ship. Corners make a two-Island sea about 4 times more likely to pass. Cliffs add nothing measurable |
| D3 | A rejected world is thrown away whole, sea included | §2.3 step 9 and §4.3 say so |
| D4 | At most 1000 worlds, separate from the 100 seas of `generate_map` | the conformance suite uses 2 Islands on radius 6, where 1 % of the worlds pass. With 100 attempts a third of the seeds fail |
| D5 | No two Islands hold the same Clue | the protocol keeps a Ship's Clues in a `BTreeSet`: two equal Clues would count as one |

## The three pieces

### 1. One Clue per Island (step 8)

Given the map, the Treasure's cell, the number of Islands and the rng, return the Clues, where the
one at position `i` belongs to `IslandId(i)`.

- Every Clue holds for the Treasure by construction: nothing is generated and then tested (§4.1).
- Each is tight. `Within`, `Beyond` and `HalfPlane`: one step tighter and it would be false.
  `Nearer`: no other pair of landmarks has a smaller difference between its two distances.
- All four kinds can occur, with every axis and both bounds.
- All Clues are different (D5), and finding them must always end. There are always enough:
  `Within` and `Beyond` alone give two per landmark, and there are more landmarks than Islands.
- Zero Islands give zero Clues.
- Never panics.

**The awkward case:** a `Nearer` needs two landmarks at different distances from the Treasure. If
the Treasure is at the centre, all six corners are at the same distance. If the only Island is at
that distance too, no valid `Nearer` exists.

### 2. Solvability check (step 9)

Given the map, the Treasure and the Clues, answer whether the world is accepted:

- soundness: every Clue holds for the Treasure;
- sufficiency: exactly one **water** cell satisfies all of them, and it is the Treasure.

Rocks are water, so they count, although the Treasure never lies on one (§3.3, §10.5). Land does
not count. Pure: no rng, never panics.

### 3. Entry point (steps 3–9)

Given `Params` and the rng, return the map, the Treasure and the Clues of an accepted world, or a
`GenError`. This is what `Chart::generate` (#8) will call.

| What failed | Result |
|---|---|
| `generate_map` | its error, unchanged and at once |
| step 9, on the last attempt | `Unsolvable` |

The same rng goes on from one attempt to the next. The Treasure and the Clues are secret: never
logged, no Ship sees them.

## Measurements

Throwaway code outside the repository, using `generate_map` as it is now. Tight Clues, the four kinds
equally likely, landmarks as in D2 (one cell per Island) plus the cliffs.

| Radius, Islands, cliffs, rocks | Worlds | Accepted by step 9 |
|---|---|---|
| 12, 8, 6, 12 (default) | 5 000 | 78 % |
| 12, 8, 6, 120 | 2 000 | 80 % |
| 100, 8, 6, 12 | 100 | 82 % |
| 12, 5, 6, 12 | 5 000 | 39 % |
| 12, 3, 6, 12 | 20 000 | 6.8 % |
| 12, 2, 6, 12 | 50 000 | 0.55 % |
| 6, 2, 0, 2 (conformance suite) | 200 000 | 1.0 % (0.27 % with Island cells only) |
| 12, 1, 6, 12 | 20 000 | 0 |

- With 1000 attempts all 3000 default seeds passed (at most 6 attempts), and so did all 800 seeds
  with two Islands (at most 879).
- Loosening the Clues by up to 2 steps at random lowers the default from 78 % to 11 %.
- An attempt on the default sea takes about 0.15 ms in release.
- Params that always fail pay all 1000 attempts. Radius 10 with no Islands: 0.07 s in release, 1.2 s
  in a debug build. Radius 400 with no Islands: about 2.5 minutes in release (estimated from
  10 attempts).

## Tests

Judge results with `Clue::holds`, `Cell::distance` and the existing helpers, never with the code
under test.

### Clues

| # | Input | Expected |
|---|---|---|
| C1 | radius 12 with 8 Islands, with and without cliffs and rocks; crowded; radius 6 with 2 Islands; radius 12 with 30; 100 seeds each | as many Clues as Islands, all different, true and tight, naming only Island cells and corners |
| C2 | radius 12 with 8 Islands, 100 seeds | the 4 kinds, the 3 axes and both bounds all occur |
| C3 | radius 4, Treasure at the centre, one Island at `(4, -2)`, 100 seeds | never a `Nearer`, no panic, always ends |
| C4 | no Islands | no Clues |
| C5 | one sea of radius 12 with 8 Islands, the same rng seed twice | same Clues, generator left in the same state; not every seed gives the same Clues |

### Solvability check

Hand-built seas and Clues.

| # | Clues leave | Expected |
|---|---|---|
| S1 | only the Treasure; then the same Clues with one removed | accepted; refused |
| S2 | the Treasure and a rock | refused |
| S3 | the Treasure and a land cell | accepted |
| S4 | one water cell that is not the Treasure | refused |
| S5 | nothing (contradictory Clues) | refused, no panic |
| S6 | no Clues at all: radius 1; radius 0 | refused; accepted |
| S7 | generated Clues on radius 12 with 8 Islands, 100 seeds | the same answer as a direct count of the cells left |

### Whole generation

| # | Params | Expected |
|---|---|---|
| E1 | radius 12 with 8 Islands, with and without cliffs and rocks; crowded; 100 seeds each | the rules of steps 3–7, plus valid Clues and one water cell left |
| E2 | radius 6, 2 Islands, 2 rocks, 20 seeds | always accepted, although about 99 % of the attempts fail |
| E3 | radius 3, all counts zero | `Unsolvable` |
| E4 | radius 2 with 2 Islands; 200 rocks | the error of `generate_map`, and the rng in the same state as after one call to it |
| E5 | radius 12 with 8 Islands and radius 6 with 2, the same game seed twice | same world; different seeds give different worlds |
| E6 | radius 12 with 8 Islands, game seed 42 | known Treasure and Clues |

`known_sea_for_seed_42`, `known_treasure_for_seed_42` and the known answer of `generate_map` must pass
**unchanged**: the Clues are drawn after the Treasure. If one goes red, the order of the draws
changed.

A proptest over whole worlds is left to #6. It must keep at least 3 Islands: with 0 or 1 each case
runs all 1000 attempts, more than a second in a debug build.

### Bugs to insert, one at a time

| Bug | Caught by |
|---|---|
| a radius or a bound off by one, too tight or too loose | C1 |
| the two cells of `Nearer` swapped, or a `Nearer` drawn from any valid pair | C1 |
| equal Clues accepted, a Clue missing, corners left out, cliffs named | C1 |
| one kind, axis or bound never drawn | C2 |
| a panic when no `Nearer` exists | C3 |
| randomness not taken from the rng | C5, E5, E6 |
| the check counts only clear cells | S2 |
| the check counts land too | S3 |
| the check counts one cell without looking at which one | S4 |
| "at most one" instead of "exactly one" | S5 |
| only 100 attempts, or new Clues on the same sea | E2 |
| the wrong error after the last attempt | E3 |
| errors of `generate_map` retried | E4 |

## Order of work

One conventional commit each, `cargo fmt --all` before each, no AI trailer:

1. `docs(agents)`: this plan
2. `feat(chart)`: solvability check, with S1–S6 (first, because it is short and helps to try the Clues)
3. `feat(chart)`: one Clue per Island, with C1–C8
4. `feat(chart)`: retry until the Clues are solvable, with E1–E5
5. `docs(agents)`: `result.md`

The branch starts from `feat/waterConnectivityTreasurePlacement`, which is not merged yet. Until it
is, a pull request to `main` also shows the commits of #4. Open it with that branch as the base, or
wait for the merge. If #4 lands with a merge commit, as the earlier pull requests did, nothing is
duplicated; if it is squashed, this branch needs a rebase.

## Rules that apply here

- Doc comment on every item with what it guarantees; a `# Panics` section if it can panic.
- `unwrap`, `expect` and `panic!` are linted outside tests; `HashMap` and `HashSet` are disallowed.
- Integers only: no floating point to compare distances (§10.1).
- Any function AI writes must say so in its comment, with the prompt (AI policy §2.2).

## Validation

- `cargo test -p chart`
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`
- `cargo fmt --all --check`
- The table of bugs above, restoring the file after each.
- The `generate` checks of the conformance suite need `Chart::generate` (#8); E2–E4 cover its cases
  for steps 3–9 until then.

## Known limits

- One Island: no world passed in 20 000, so generation returns `Unsolvable`. A single Clue around a
  landmark cannot isolate a cell in the open sea.
- Because Clues are always exactly tight, a Ship that knows this Chart can read "within 5" as
  "exactly 5". Then half of the Clues settle the matter in 84 % of the worlds instead of 26 %. Random
  slack hides it only in part (63 % with 2 steps) and costs attempts.
- About one Clue in eight is strictly necessary on the default sea: §3.3 would like more, but the
  Clues cannot be both tight and all needed when they are drawn at random.
