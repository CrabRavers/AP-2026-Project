# Result: Clue generation and solvability check (issue #5)

Main §2.3 steps 8–9, with bounded attempts. The first prompt is in `initial-prompt.md`;
`follow-up-prompts.md` keeps only the follow-ups written in English, as the student asked. The Italian
one quoted in this file stays.

## Changes

`crates/chart/src/generation/clues.rs` (new file):

| Item | What it does | Who wrote it |
|---|---|---|
| `check_clues` | whether the Treasure's is the only water cell that satisfies every Clue | student; AI removed the `unwrap` and wrote the doc comment |
| `landmark` | the cells a Clue may name: the six corners and the Island cells | student; AI wrote the doc comment |
| `build_clue` | one true and tight Clue of a random kind | started by the student, completed by AI, which wrote the doc comment |
| `half_plane` | a `HalfPlane` through the Treasure | AI, on the prompt "sistema queste cose" |
| `nearer` | a `Nearer` among the closest pairs of landmarks | AI, on the same prompt |
| `generate_clues` | one Clue per Island, all different | student; AI fixed the lints and wrote the doc comment |

The student does not want AI notes in the comments of this file, so this table is where they are kept.

`crates/chart/src/generation.rs`:

| Item | What it does | Who wrote it |
|---|---|---|
| `generate_world` | steps 3–9, the only `pub(crate)` item of the module | student; AI moved `generate_map` inside the loop, added the missing `return` and wrote the doc comment, on the prompt "sistema queste cose" |
| `MAX_WORLDS` | at most 1000 worlds | AI, same prompt |
| `generate_map` | now private, same code | student; AI updated the doc comment |

`crates/chart/src/generation/tests/clues.rs` (new file): 18 tests written by AI on request, each with
its prompts: S1–S7 the check, C1–C5 the Clues, E1–E6 the whole world. In `generation/tests.rs` only
`mod clues;` was added.

## Validation

- `cargo test -p chart`: 84 passed, 18 of them new. The earlier known answers pass unchanged.
- `cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic` and
  `cargo fmt --all --check`: clean.
- 22 bugs inserted one at a time in a copy, all caught by the new tests. Caught by a single test:
  - a panic when no `Nearer` exists: C3;
  - axis S never drawn: C2;
  - any single cell accepted: S4;
  - errors of `generate_map` retried: E4;
  - the wrong error after the last attempt: E3.
- In a throwaway program, 3000 seeds out of 3000 gave a solvable world with the default params, and so
  did 3000 out of 3000 on radius 6 with 2 Islands.

Not run: the `generate` checks of the conformance suite, which need `Chart::generate` (issue #8).

## Known limits

- With no Islands the result is always `Unsolvable`. With one it was in every trial: a single Clue
  leaves many cells.
- `generate_clues` ends only if the number it receives is the number of Islands of the map, as
  `generate_world` passes it. A much larger number could run out of different Clues.
- The Clues are always exactly tight, so a Ship that knows this Chart can read "within 5" as
  "exactly 5".

## For the next issues

- #6: split `generation/tests.rs` by step in a commit that only moves code. A property test on whole
  worlds should keep at least 3 Islands: with 0 or 1 every case runs all 1000 attempts.
- #8: `Chart::generate` calls `check_params`, `seeds::derive`, then `generate_world` with the
  generation stream. The Treasure's cell and the Clues must stay inside the Chart.
