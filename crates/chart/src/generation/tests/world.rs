//! E: `generate_world`, main §2.3 steps 3–9 together, as in `.agents/plans/plan-2026-12-23-005/plan.md`.

use super::*;

/// Asserts that `generate_world` succeeds and that the world keeps every rule of main §2.3 steps 3–9.
///
/// # Panics
///
/// Panics if generation fails or a rule does not hold.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
fn assert_valid_world(params: &Params, seed: u64) {
    let ctx = format!("seed {seed}, {params:?}");
    let (map, treasure, clues) = match generate_world(params, &mut rng(seed)) {
        Ok(world) => world,
        Err(error) => panic!("{ctx}: {error:?}"),
    };
    assert_terrain_rules(&map, params, &ctx);
    let clear: Vec<Cell> = map.clear_cells().collect();
    assert!(is_connected(&clear), "{ctx}: disconnected water");
    assert!(
        treasure_cells(&map).contains(&treasure),
        "{ctx}: Treasure at {treasure:?}"
    );
    assert_valid_clues(&map, treasure, &clues, params.island_count, &ctx);
    assert_eq!(cells_left(&map, &clues), [treasure], "{ctx}: cells left");
}

/// E1: radius 12 with 8 Islands, with and without cliffs and rocks, and the crowded radius-8 sea give
/// a valid and solvable world for 100 seeds each.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn generated_worlds_are_valid_and_solvable() {
    for params in [radius_12_with_8_islands(), params(12, 8, 0, 0), crowded_params()] {
        for seed in 0..100 {
            assert_valid_world(&params, seed);
        }
    }
}

/// E2: radius 6 with 2 Islands succeeds for every seed, although about 1 world in 100 is solvable.
///
/// Catches a bound that is too low, and new Clues drawn on the same sea, which may have no solution.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn unsolvable_worlds_are_retried() {
    for seed in 0..20 {
        assert_valid_world(&params(6, 2, 0, 2), seed);
    }
}

/// E3: with no Islands there are no Clues, so every attempt fails and the error is `Unsolvable`.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn a_world_without_clues_is_unsolvable() {
    let result = generate_world(&params(3, 0, 0, 0), &mut rng(0)).map(|_| ());
    assert_eq!(result, Err(GenError::Unsolvable));
}

/// E4: an error of `generate_map` is returned at once: the generator is left as after a single call.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn errors_of_the_sea_are_returned_at_once() {
    for (params, error) in [
        (params(2, 2, 0, 0), cant_place(GenErrItem::Island)),
        (params(12, 8, 6, 200), Err(GenError::WaterNotConnected)),
    ] {
        let (mut world, mut once) = (rng(0), rng(0));
        assert_eq!(generate_world(&params, &mut world).map(|_| ()), error, "{params:?}");
        assert_eq!(generate_map(&params, &mut once).map(|_| ()), error, "{params:?}");
        assert_eq!(world.next_u64(), once.next_u64(), "{params:?}: more than one call");
    }
}

/// E5: the same game seed gives the same world twice, retries included, and the seeds give different
/// worlds (main §10.1).
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn same_seed_same_world() {
    let generate = |seed, params: &Params| generate_world(params, &mut crate::seeds::derive(seed).generation);
    for params in [radius_12_with_8_islands(), params(6, 2, 0, 2)] {
        let mut last = None;
        for seed in (0..10).chain([u64::MAX]) {
            let world = generate(seed, &params);
            assert!(world.is_ok(), "seed {seed}, {params:?}");
            assert!(
                world == generate(seed, &params),
                "seed {seed}, {params:?}: another world"
            );
            assert!(
                last.as_ref() != Some(&world),
                "seed {seed}, {params:?}: same as the last seed"
            );
            last = Some(world);
        }
    }
}

/// E6: the Treasure and the Clues of game seed 42 on radius 12 with 8 Islands are the known ones.
///
/// Fails if anything changes what a seed gives, such as a new draw or another order of the cells.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn known_world_for_seed_42() {
    let mut generation = crate::seeds::derive(42).generation;
    let (_, treasure, clues) = generate_world(&radius_12_with_8_islands(), &mut generation).expect("solvable");
    assert_eq!(treasure, Cell { q: -5, r: -5 });
    assert_eq!(
        clues,
        [
            Clue::Nearer {
                a: Cell { q: 6, r: 5 },
                b: Cell { q: 7, r: 5 }
            },
            Clue::Beyond {
                centre: Cell { q: -12, r: 0 },
                radius: 6
            },
            Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtMost(-5)
            },
            Clue::Within {
                centre: Cell { q: 4, r: 7 },
                radius: 21
            },
            Clue::Beyond {
                centre: Cell { q: 3, r: 4 },
                radius: 16
            },
            Clue::Nearer {
                a: Cell { q: 8, r: -2 },
                b: Cell { q: -12, r: 12 }
            },
            Clue::Nearer {
                a: Cell { q: -12, r: 12 },
                b: Cell { q: 11, r: -3 }
            },
            Clue::Nearer {
                a: Cell { q: 6, r: 5 },
                b: Cell { q: 0, r: 12 }
            }
        ]
    );
}
