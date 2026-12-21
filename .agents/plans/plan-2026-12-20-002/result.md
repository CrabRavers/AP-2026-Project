# Result: params validation and seed streams (issue #2)

The student wrote the function bodies of `check_params` and `derive`, the `Streams` struct, and the `lib.rs`
dead-code attributes. AI (Claude Opus 5.5, Claude Code) wrote all the doc comments and the tests;
the student reviewed them. The prompts are in `initial-prompt.md` and `follow-up-prompts.md`.

## Changes

- `build: bump common to ab2cbfa` (already committed), which brings in `GenError`, the `Chart` trait and the
  conformance suite.
- `crates/chart/src/params.rs` (new):
  - `MAX_RADIUS = 37_836`, the largest radius `DefaultMap::try_new` accepts;
  - `check_params`, which returns `VisionRangeTooHigh` when `archipelago_radius <= vision_range` (main §2.3 step 2),
    then `CantPlace { item: Island }` above `MAX_RADIUS`.
- `crates/chart/src/seeds.rs` (new):
  - `Streams { generation: StdRng, weather: Seed }`;
  - `derive`, which takes two draws from a `StdRng` seeded with the game seed: the first seeds the generation
    stream, the second is the weather seed.
  - The fields are `pub(crate)`, so `Chart::generate` will be able to read them.
- `crates/chart/src/lib.rs`: `mod params; mod seeds;` with
  `cfg_attr(not(test), expect(dead_code, ...))` until `Chart::generate` calls them.
- Root `Cargo.toml`: `rand = "0.10.3"` in `[workspace.dependencies]`. `crates/chart/Cargo.toml` uses it with
  `rand = { workspace = true }`. `Cargo.lock` is updated.
- Doc comments on every item, an AI declaration at module level in both files, and 11 unit tests:
  - `params`: 6 tests, covering the vision check, the radius cap, check order, `MAX_RADIUS` against
    `DefaultMap::try_new`, and the parameters deliberately left unchecked;
  - `seeds`: 5 tests, covering determinism, weather ≠ game seed, weather ≠ the generation output, distinct weather
    seeds, and the generation stream not being seeded by the weather seed.

## Validation

- `cargo fmt --all --check`: passes.
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`: passes. The only warnings are the
  existing unused `common` dependency in admiralty, harness and ship.
- `cargo test -p chart`, three times: 11 passed each time.
- `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps -p chart --document-private-items`: passes.
- Mutation check: with `derive` changed to `let weather = generation_seed;`, the test
  `generation_is_not_seeded_by_weather` fails and the other four seed tests still pass. The line was then restored.
