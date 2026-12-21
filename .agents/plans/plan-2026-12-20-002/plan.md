<!-- The student wrote the functions; AI wrote all the doc comments and the tests, which the student reviewed. -->

# Issue #2: Params validation and seed streams

## Goal

Refuse impossible `Params`, and derive two independent seeds from the game seed: one for generation and one for
weather. Only the weather seed may leave the Chart (main §2.3 step 2, §2.5, §10.1).

`Chart::generate` is not written yet. This issue provides the two pieces it runs first. PR #7 (steps 3–5) takes the
generation rng as `&mut impl Rng`.

## Parameter check: `crates/chart/src/params.rs`

`check_params(&Params) -> Result<(), GenError>`:
1. `archipelago_radius <= vision_range` → `VisionRangeTooHigh` (main §2.3 step 2).
2. `archipelago_radius > MAX_RADIUS` → `CantPlace { item: Island }`.
   - Protocol §2.6 caps the radius but names no `GenError` variant, hence the TODO.
   - `MAX_RADIUS = 37_836` is the largest radius `DefaultMap::try_new` accepts.

Not checked on purpose:
- `bombard_range > vision_range`: the conformance tests expect generation to go on with these.
- `island_count == 0`, and the cliff and rock counts: the later steps handle them.
- `hull_strength`, `round_cap`, `round_deadline_ms`, `bombard_damage`: generation doesn't use them.

## Seed streams: `crates/chart/src/seeds.rs`

`derive(game_seed) -> Streams { generation: StdRng, weather: Seed }`:
- `base = StdRng::seed_from_u64(game_seed)`;
- the first draw seeds the generation `StdRng`;
- the second draw is the weather seed.

Design points:
- **`StdRng` is enough.** All the code compiles against one rand version, which `Cargo.lock` pins.
- **Its output can't be traced back.** `StdRng` is ChaCha12 underneath, so the weather seed reveals neither the game
  seed nor the generation stream.
- **Retries keep drawing from `generation`.** The weather seed never changes.
- **Island seeds are out of scope.**

`rand = "0.10.3"` goes in the root `Cargo.toml` (`[workspace.dependencies]`); the chart crate uses it with
`rand = { workspace = true }`.

## Process

- `initial-prompt.md` and `follow-up-prompts.md` in this folder; `result.md` after implementing.
- Atomic conventional commits; `cargo fmt --all` before each commit.

## Verification

- Unit tests (plain `#[test]`; proptest comes with issue #6):
  - `check_params`:
    - the vision cases (0,0), (0,1), (1,1) are refused and (2,1) is accepted;
    - the radius cap at `MAX_RADIUS` and one above it;
    - the order of the checks;
    - `MAX_RADIUS` against `DefaultMap::try_new`;
    - the unchecked fields.
  - `derive`, over about 1000 seeds:
    - deterministic;
    - weather ≠ game seed, and weather ≠ the first generation draw;
    - distinct weather seeds;
    - the generation stream is not seeded by the weather seed.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`,
  `cargo test -p chart`, `cargo doc`.
- Once `Chart::generate` exists, the conformance checks `generate`, `params` and `weather_seed`.
