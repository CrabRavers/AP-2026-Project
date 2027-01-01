//! L: `generate_map`, main §2.3 steps 3–7 together, as in `.agents/plans/plan-2026-12-23-004/plan.md`.

use super::*;
use proptest::prelude::{any, proptest};

/// Run [`generate_map`] on `params` with `seed` and assert that it returns a valid sea: the rules of
/// [`assert_terrain_rules`], every clear cell connected, the Treasure in one of [`treasure_cells`].
///
/// Connectivity is judged by [`is_connected`], not by the function under test.
///
/// # Panics
///
/// Panics if generation fails or a rule does not hold.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
fn assert_valid_sea(params: &Params, seed: u64) {
    let ctx = format!("seed {seed}, {params:?}");
    let (map, treasure) = match generate_map(params, &mut rng(seed)) {
        Ok(sea) => sea,
        Err(error) => panic!("{ctx}: {error:?}"),
    };
    assert_terrain_rules(&map, params, &ctx);
    let clear: Vec<Cell> = map.clear_cells().collect();
    assert!(is_connected(&clear), "{ctx}: disconnected water");
    assert!(
        treasure_cells(&map).contains(&treasure),
        "{ctx}: Treasure at {treasure:?}"
    );
}

/// L1: the default params, the default ones with no cliffs and no rocks, and the crowded radius-8
/// ones give a valid sea for 100 seeds each.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn generated_seas_are_valid() {
    for params in [Params::default(), params(12, 8, 0, 0), crowded_params()] {
        for seed in 0..100 {
            assert_valid_sea(&params, seed);
        }
    }
}

/// L2: with 120 rocks on the default sea every seed still gives a valid sea, although the first
/// attempt is disconnected for most of them.
///
/// Catches a single attempt, and a generator created again at each attempt, which would draw the
/// same sea 100 times. The last assert proves that retries were needed.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn disconnected_seas_are_retried() {
    let params = params(12, 8, 6, 120);
    let mut retried = 0;
    for seed in 0..20 {
        let first = place_terrain(&params, &mut rng(seed)).expect("120 rocks fit");
        let clear: Vec<Cell> = first.clear_cells().collect();
        retried += u32::from(!is_connected(&clear));
        assert_valid_sea(&params, seed);
    }
    assert!(retried > 0, "no first attempt was disconnected");
}

/// L3: on a tiny crowded sea every seed still gives a valid sea, although the first attempt leaves no
/// cell for the Treasure on some of them.
///
/// The other reason to retry: L2 never reaches it. The last assert proves that retries were needed.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn seas_without_a_treasure_cell_are_retried() {
    let params = params(3, 1, 1, 1);
    let mut retried = 0;
    for seed in 0..500 {
        let first = place_terrain(&params, &mut rng(seed)).expect("the params fit");
        retried += u32::from(treasure_cells(&first).is_empty());
        assert_valid_sea(&params, seed);
    }
    assert!(retried > 0, "every first attempt had a cell for the Treasure");
}

/// L4: params no seed can satisfy give the error of the step that fails, and the function returns.
///
/// - Radius 1, and radius 2 with a cliff on its only allowed cell: no cell for the Treasure. The
///   second is also a case of the conformance suite of `common`.
/// - 200 rocks on the default sea: never connected in practice (0 seas out of 3000 measured).
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn impossible_params_give_the_error_of_their_step() {
    let cases = [
        (params(1, 0, 0, 0), cant_place(GenErrItem::Treasure)),
        (params(2, 0, 1, 0), cant_place(GenErrItem::Treasure)),
        (params(12, 8, 6, 200), Err(GenError::WaterNotConnected)),
    ];
    for (params, expected) in cases {
        for seed in 0..3 {
            let result = generate_map(&params, &mut rng(seed)).map(|_| ());
            assert_eq!(result, expected, "seed {seed}, {params:?}");
        }
    }
}

/// L5: an Island, a cliff or a rock that does not fit is reported after exactly one attempt: main
/// §2.3 retries only steps 6, 7 and 9.
///
/// The number of attempts shows in the generator: afterwards it must be in the state one call of
/// [`place_terrain`] leaves it in.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn placement_errors_are_not_retried() {
    let cases = [
        (params(2, 2, 0, 0), GenErrItem::Island),
        (params(3, 0, 14, 0), GenErrItem::Cliff),
        (params(3, 0, 1, 13), GenErrItem::Rock),
    ];
    for (params, item) in cases {
        let (mut used, mut once) = (rng(7), rng(7));
        let result = generate_map(&params, &mut used).map(|_| ());
        assert_eq!(result, cant_place(item), "{params:?}");
        assert!(place_terrain(&params, &mut once).is_err(), "{params:?}");
        assert_eq!(used.next_u64(), once.next_u64(), "{params:?}: more than one attempt");
    }
}

/// L6: when every attempt fails, the error is the reason of the last one, number [`MAX_ATTEMPTS`].
///
/// 12 cliffs on the 13 allowed cells of radius 3 never leave a cell for the Treasure. When the free
/// cell is the centre, the cliffs also enclose it and step 6 fails first; otherwise step 7 fails. The
/// test draws the same seas again and looks at the last one. Both errors must occur.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn the_error_is_the_one_of_the_last_attempt() {
    let params = params(3, 0, 12, 0);
    let mut answers = BTreeSet::new();
    for seed in 0..100 {
        let mut replay = rng(seed);
        let seas: Vec<DefaultMap> = (0..MAX_ATTEMPTS)
            .map(|_| place_terrain(&params, &mut replay).expect("12 cliffs fit"))
            .collect();
        let clear: Vec<Cell> = seas[MAX_ATTEMPTS - 1].clear_cells().collect();
        let connected = is_connected(&clear);
        let expected = if connected {
            cant_place(GenErrItem::Treasure)
        } else {
            Err(GenError::WaterNotConnected)
        };
        let result = generate_map(&params, &mut rng(seed)).map(|_| ());
        assert_eq!(result, expected, "seed {seed}");
        answers.insert(connected);
    }
    assert_eq!(answers, BTreeSet::from([false, true]), "both errors must occur");
}

/// L7: the same game seed gives the same map and the same Treasure (main §10.1), and game seed 42
/// with the default params gives exactly the sea of [`KNOWN_SEA_42`] with this Treasure.
///
/// The known answer fails if the order of the rng draws, the algorithm or the `rand` version pinned
/// in `Cargo.lock` changes. Each of them also breaks the replay of recorded games, so update the cell
/// on purpose, never just to make the test pass.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
/// coverage for that part?"; then "ok implement them".
#[test]
fn same_seed_same_sea_and_treasure() {
    let generate = |seed, params: &Params| generate_map(params, &mut crate::seeds::derive(seed).generation);
    for params in [Params::default(), params(12, 8, 6, 120)] {
        for seed in (0..10).chain([u64::MAX]) {
            assert_eq!(
                generate(seed, &params),
                generate(seed, &params),
                "seed {seed}, {params:?}"
            );
        }
    }

    // `known_sea_for_seed_42` compares this map with KNOWN_SEA_42 cell by cell.
    let (map, treasure) = generate(42, &Params::default()).expect("default params fit");
    assert!(map == from_game_seed(42, &Params::default()), "seed 42: another map");
    assert_eq!(treasure, Cell { q: -5, r: -5 });
}

proptest! {
    /// L8: for any params with room to spare and any seed, `generate_map` never panics and returns a
    /// valid sea.
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "which tests do you think are appropriate with a max
    /// coverage for that part?"; then "ok implement them".
    #[test]
    fn sensible_params_give_a_valid_sea_with_a_treasure(params in sensible_params(3..=20, 0), seed in any::<u64>()) {
        assert_valid_sea(&params, seed);
    }
}
