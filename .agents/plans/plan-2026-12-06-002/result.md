# Result: terrain generation, steps 3–5 (main §2.3)

The student wrote `place_terrain` and its helpers in `crates/chart/src/generation.rs`.
AI (Claude Opus 5.5, Claude Code) was used only for two things: cleaning up the student's code and
reviewing it. The prompts are in `follow-up-prompts.md`.

## Cleanup done with AI

- `Grid::get` and `Grid::set`: shorter bodies; `set` returns `Result<(), Cell>` (`Err(cell)`
  outside the sea).
- Clippy fixes: `try_new(...).expect(...)` instead of a `match` on the template; in `lib.rs`,
  `cfg_attr(not(test), expect(dead_code, ...))` on `mod generation` until `Chart::generate` uses it.
- Tidying:
  - Island growth moved into `place_island`, with the same algorithm.
  - `MAX_ISLAND_SIZE` and `for size_limit in (1..=MAX_ISLAND_SIZE).rev()`.
  - `unreachable!` for the case that cannot happen, and `assert!` on the radius in `Grid::new`.
  - Doc comments on every function.
  - `place_terrain` now returns the built map instead of the all-Clear template.
- Cliff refinements: `free_cells` shared by `place_island` and `place_cliffs`.
- Repeated work removed:
  - the free cells are computed once and `IndexedRandom::sample` picks distinct cells;
  - `swap_remove` instead of `remove` on the seed list.

  Measured in release: R=12 with the default `Params` went from 0.8 to 0.3 ms; R=100 with 200
  Islands and 500 cliffs went from 544 to 159 ms. The maps are still deterministic, but a given
  seed now yields a different map than before.
- Docs and formatting: doc of `place_rocks`, `# Panics` of `place_terrain`, `cargo fmt --all`.

## Validation

- The crate does not compile until `GenError` is in `common`.
- In a scratch copy with `()` in place of `GenError`, property checks on 800–1,200 seas:
  - Island ids and counts are right.
  - Every footprint has 1–3 connected cells, and no two footprints touch.
  - No cliff touches a footprint.
  - No rock is on land.
  - Nothing is on a corner or next to one.
  - The same seed gives the same map.
- `cargo fmt --all --check` and `cargo doc --document-private-items` report nothing. Clippy pedantic only reports `unnecessary_wraps`, which goes away once `CantPlace` exists.

## Review with AI agents

- **determinism-auditor:** no issues. `Chart::generate` should use a portable rng (ChaCha), not `StdRng`. `rand` keeps its outputs stable only within 0.10.x.
- **spec-checker:** steps 3–5 conform to the spec. Findings:
  1. **The radius check in `Grid::new` is looser than the map's.** `DefaultMap::try_new` also rejects R ≥ 37837, because `3R(R+1)+1` overflows `u32`.
     - `Grid::new` allows R up to `i32::MAX / 2`.
     - So the `expect`s in `place_terrain` can fail, and its `# Panics` section is wrong.
  2. `place_terrain` has no `# Errors` section. Add it once `GenError` exists.
  3. The `expect` calls trigger the workspace lint `expect_used = "warn"`.
- **test-gap-finder:** there are no tests yet and no `proptest` dev-dependency. Every property of
  steps 3–5 and of main §10.5 is untested:
  - `Grid` order matches `disc` order;
  - nothing on or next to a corner;
  - footprint, cliff and rock rules;
  - zero counts;
  - crowded seas, at the limit and one past it;
  - determinism;
  - cells outside the sea;
  - the fallback to a one-cell Island.
- **ai-declaration-checker:** the per-function AI declarations are missing; the student chose to keep only the module-level line.

## To do

- `GenError` in `common`. Then replace the three `todo!` with `Err(CantPlace { .. })` and add `# Errors`.
- Align the radius check in `Grid::new` with `DefaultMap::try_new`.
- Tests, following the test-gap-finder list.

## Questions and answers

- Where does `place_terrain` go? In `chart`, `pub(crate)`, module `generation.rs`.
- Which errors? Those of protocol §8: `GenError::CantPlace { item }`. `GenError` is not in `common` yet.
- Should we start from an all-Clear `DefaultMap`?
  - Only as a template for `corners`/`contains`.
  - `DefaultMap` is immutable, so the state is kept in `Grid`.
- Where does the seed come from? From `Chart::generate`; `place_terrain` gets the seeded rng.
- Three Island kinds vs footprint size 1–3? The kind is behaviour (step 8, not in the map); step 3 only picks the footprint size.
- `Vec` instead of `BTreeMap`? Yes: an indexed `Vec` gives O(1) lookups (team choice).
- `Option` or `Result` for `Grid::set`? `Result<(), Cell>`, so the caller learns which cell was outside the sea.
