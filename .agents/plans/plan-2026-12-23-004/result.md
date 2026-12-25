# Result: water connectivity and Treasure placement (issue #4)

Main §2.3 steps 6–7, with bounded attempts. The first prompt is in `initial-prompt.md`;
`follow-up-prompts.md` keeps only the follow-ups written in English, as the student asked. The Italian
ones quoted in doc comments stay there.

## Changes

`crates/chart/src/generation.rs`:

| Item | What it does | Who wrote it |
|---|---|---|
| `water_connectivity_check` | whether every clear cell reaches every other through clear water | student; AI removed the `unwrap` and the `clone`s, generalised the signature, wrote the doc comment |
| `is_free_for_treasure` | whether the Treasure may lie in a cell | student; AI used `Map::is_land`, wrote the doc comment |
| `choose_treasure` | a random valid cell, or `None` | student; AI made it return the cell instead of a `bool`, wrote the doc comment; name chosen by the student |
| `generate_map` | steps 3–7, at most `MAX_ATTEMPTS` (100) seas; the only `pub(crate)` item of the module | student; AI wrote the doc comments |
| `forbidden` | now accepts any `Map` | student |
| `place_terrain` | now private, since only `generate_map` calls it; the code did not change | student, in an earlier issue; AI removed `pub(crate)` and updated the doc comment |

`crates/chart/src/generation/tests.rs` (new file): the 34 existing tests, moved without changes on
the student's suggestion, plus 21 new ones written by AI on request, each with its prompts:

- W1–W7, connectivity;
- T1–T6, the Treasure (radius 8 and determinism added by the student);
- L1–L8, `generate_map`.

`Cargo.lock`: every package updated to its latest version (`rand` stays at 0.10.5).

## Validation

- `cargo test -p chart`: 66 passed (55 in `generation`, 11 in `params` and `seeds`).
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic` and
  `cargo fmt --all --check`: clean.
- `known_sea_for_seed_42` passes unchanged: the terrain of a seed did not change.
- Bugs inserted one at a time in a copy, each caught by at least one test: 10 in the connectivity
  check, 11 in the Treasure choice, 14 in `generate_map`. Caught by a single test:
  - no clear water handled wrongly: W6;
  - cells outside the sea count as land: T1, radius 4;
  - candidates in another order: T6;
  - first error kept, one attempt too few, step 7 before step 6: L6;
  - placement errors retried: L5;
  - Treasure drawn from another generator: L7.

Not run: the `generate` checks of the conformance suite, which need `Chart::generate` (issue #8). L4
and L5 cover some of its cases for steps 3–7.

## Known limits

With 200 rocks or more on the default sea, `generate_map` always returned `WaterNotConnected` in our
trials. Main §2.2 calls a sea that is "half reef" legal, but rocks placed at random almost never leave
such a sea connected, and main §2.3 asks for an error in that case.

An Island can be sealed off: rocks on all its anchorages and cliffs all around them. The clear water is
still connected, so `generate_map` accepts the sea, but no Ship can reach that Island. The conformance
suite of `common` accepts it too. It takes a rare layout: no unreachable Island in 20 000 default seas.
The student decided to accept it and not to open an issue on `common`.

## For the next issues

- #5: when a sea is not solvable, call `generate_map` again with the same rng. Its code does not have
  to change. Step 9 refuses more seas, so the attempts need their own bound there.
- #8: `Chart::generate` calls `check_params`, `seeds::derive`, then `generate_map` with the generation
  stream. The Treasure's cell must stay inside the Chart.