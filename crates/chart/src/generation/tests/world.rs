//! `generate_world`, main §2.3 steps 3–9 together. E: fixed params, as in
//! `.agents/plans/plan-2026-12-23-005/plan.md`. P1–P4: properties (proptest), as in
//! `.agents/plans/plan-2027-01-01-007/plan.md`.

use super::*;
use proptest::prelude::{any, proptest};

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

/// Strategy for any params on a small sea, most of them impossible: radius 0–8; cliffs and rocks each
/// zero, up to a quarter of the allowed cells, up to all of them, any `u16` or the maximum.
///
/// Mostly 2–8 Islands. Fewer are rarer because they cost all of the [`MAX_WORLDS`] attempts, up to 0.8 s in
/// a debug build.
///
/// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
/// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
fn any_small_params() -> impl Strategy<Value = Params> {
    (0_u32..=8)
        .prop_flat_map(|radius| {
            let allowed = u16::try_from(allowed_cells(radius).len()).unwrap_or(u16::MAX);
            let islands = prop_oneof![1 => 0_u8..=1, 12 => 2_u8..=8, 1 => any::<u8>()];
            let count = || {
                prop_oneof![
                    2 => Just(0),
                    3 => 0..=allowed / 4,
                    1 => 0..=allowed,
                    1 => any::<u16>(),
                    1 => Just(u16::MAX),
                ]
            };
            (Just(radius), islands, count(), count())
        })
        .prop_map(|(radius, islands, cliffs, rocks)| params(radius, islands, cliffs, rocks))
}

/// What `Chart::generate` will get from game seed `seed`: `generate_world` fed with the generation stream
/// of [`crate::seeds::derive`].
///
/// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
/// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
fn world_from_game_seed(seed: u64, params: &Params) -> Result<(DefaultMap, Cell, Vec<Clue>), GenError> {
    generate_world(params, &mut crate::seeds::derive(seed).generation)
}

proptest! {
    /// P1: for params with room to spare, at least 3 Islands and any seed, `generate_world` succeeds and the
    /// world keeps every rule of generation, soundness and sufficiency (main §10.5).
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn sensible_params_give_a_solvable_world(params in sensible_params(6..=12, 3), seed in any::<u64>()) {
        assert_valid_world(&params, seed);
    }

    /// P2: for any params on a small sea and any seed, `generate_world` returns without panicking. A world
    /// keeps the same rules as in P1; a failure is one of the three errors its doc comment names.
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn any_params_give_a_world_or_an_error(params in any_small_params(), seed in any::<u64>()) {
        match generate_world(&params, &mut rng(seed)) {
            Ok(_) => assert_valid_world(&params, seed),
            Err(GenError::CantPlace { .. } | GenError::WaterNotConnected | GenError::Unsolvable) => {}
            Err(error) => panic!("seed {seed}, {params:?}: {error:?}"),
        }
    }

    /// P3: the same game seed gives the same map, Treasure and Clues twice, or the same error twice (main
    /// §10.1), for the params of P1 and those of P2.
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn same_seed_same_result(
        params in prop_oneof![sensible_params(6..=12, 3), any_small_params()],
        seed in any::<u64>(),
    ) {
        assert!(
            world_from_game_seed(seed, &params) == world_from_game_seed(seed, &params),
            "seed {seed}, {params:?}: another result"
        );
    }

    /// P4: two game seeds that differ in one bit, any of the 64, give different worlds.
    ///
    /// A generator that ignores the seed, or part of it, passes P3 but not this.
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn every_bit_of_the_seed_counts(params in sensible_params(6..=12, 3), seed in any::<u64>(), bit in 0_u32..64) {
        let other = seed ^ (1 << bit);
        assert!(
            world_from_game_seed(seed, &params) != world_from_game_seed(other, &params),
            "seeds {seed} and {other}, {params:?}: same world"
        );
    }
}
