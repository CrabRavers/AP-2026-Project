# Result: property tests for generation (issue #6)

Both parts are done: the tests are split by step, and six new properties cover whole worlds.

## Part 1: split the tests

`generation/tests.rs` went from 1666 lines to 391 and holds only the shared helpers. The tests are in
`grid.rs`, `placement.rs`, `terrain.rs`, `water.rs`, `treasure.rs`, `map.rs`, `clues.rs` and
`world.rs` under `generation/tests/`. AI moved the code with a script; no test or helper changed.

Validation:

- the lines before and after are the same 2009, leaving out imports, `mod` lines, section banners and
  module docs;
- `cargo test -p chart`: the same 84 tests pass;
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic`, `cargo fmt --all
  --check` and `cargo doc` with warnings denied: clean;
- tests, clippy and fmt also pass on a clean copy of `origin/main` with the `common` it pins.

Left as it was: `index_is_none_outside_the_sea` and `set_changes_only_cells_inside_the_sea` repeat
the same list of outside cells. The student wrote both, so merging the lists is up to them.

## Part 2: the properties

Written by AI on the prompts "i like the test that you have proposed, but i don't think they cover all the
possible cases that this issue requires" and "lgtm, implement them". Each item says so in its doc comment.
No production code changed.

| # | Test | File |
|---|---|---|
| P1 | `sensible_params_give_a_solvable_world` | `world.rs` |
| P2 | `any_params_give_a_world_or_an_error` | `world.rs` |
| P3 | `same_seed_same_result` | `world.rs` |
| P4 | `every_bit_of_the_seed_counts` | `world.rs` |
| P5 | `every_draw_of_clues_is_valid` | `clues.rs` |
| P6 | `capacity_without_islands_is_exact` | `terrain.rs` |

`sensible_params`, in `tests.rs`, now takes the radii and the smallest number of Islands, and draws zero
cliffs and zero rocks on purpose. D1 and L8 keep their ranges, so they gain the zero cases too.

Validation:

- `cargo test --workspace`, three times: 90 tests pass, the 84 of before and the 6 new ones;
- clippy pedantic, `cargo fmt --all --check` and `cargo doc` with warnings denied: clean;
- tests and clippy also pass with the `common` that the branch pins, which CI uses;
- 37 bugs inserted one at a time in a copy: all caught by the six properties alone. The correct code
  passes. The list of those only one property catches is in `plan.md`.

Not covered: the Clue each Island holds, which needs `Chart::generate` (#8).
