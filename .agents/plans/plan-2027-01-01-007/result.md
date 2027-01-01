# Result: property tests for generation (issue #6)

Part 1 is done. Part 2 (P1, P2, P3) is planned, not written.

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
