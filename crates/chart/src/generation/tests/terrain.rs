//! `place_terrain`, main §2.3 steps 3–5. D: properties (proptest). E: exact boundaries and errors.
//! F: determinism. G: randomness and what the spec allows. H: scale. As in
//! `.agents/plans/plan-2026-12-15-003/plan.md`. P6: exact capacity (proptest), as in
//! `.agents/plans/plan-2027-01-01-007/plan.md`.

use super::*;
use proptest::prelude::{any, proptest};

/// Strategy for absurd params on a small sea: radius 0–20, every count drawn evenly over its whole range
/// (main §10.5: "absurdly many of both").
///
/// Almost none of them fit, and 0 or the exact maximum hardly ever come up: P2 and P6 draw those on purpose.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
fn any_params() -> impl Strategy<Value = Params> {
    (0_u32..=20, any::<u8>(), any::<u16>(), any::<u16>())
        .prop_map(|(radius, islands, cliffs, rocks)| params(radius, islands, cliffs, rocks))
}

/// Strategy for params with no Islands on a small sea, with counts around the number of cells they may
/// cover: radius 0–8, cliffs up to one more than fit, rocks often none, exactly the cells left, one more,
/// or the maximum.
///
/// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
/// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
fn params_around_capacity() -> impl Strategy<Value = Params> {
    (0_u32..=8)
        .prop_flat_map(|radius| {
            let allowed = u16::try_from(allowed_cells(radius).len()).unwrap_or(u16::MAX - 1);
            (Just((radius, allowed)), 0..=allowed + 1)
        })
        .prop_flat_map(|((radius, allowed), cliffs)| {
            let left = allowed.saturating_sub(cliffs);
            let rocks = prop_oneof![Just(0), Just(left), Just(left + 1), 0..=allowed + 1, Just(u16::MAX)];
            (Just(radius), Just(cliffs), rocks)
        })
        .prop_map(|(radius, cliffs, rocks)| params(radius, 0, cliffs, rocks))
}

proptest! {
    /// D1: for params with room to spare and any seed, `place_terrain` succeeds and the map obeys
    /// every rule of [`assert_terrain_rules`].
    ///
    /// Kept apart from D2 because random absurd params almost always fail, and rules checked only
    /// on success would then check almost nothing.
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn sensible_params_give_a_valid_sea(params in sensible_params(3..=20, 0), seed in any::<u64>()) {
        let result = place_terrain(&params, &mut rng(seed));
        let ctx = format!("seed {seed}, {params:?}");
        let Ok(map) = result else {
            panic!("{ctx}: {result:?}");
        };
        assert_terrain_rules(&map, &params, &ctx);
    }

    /// D2: for any params on a small sea and any seed, `place_terrain` never panics. A success
    /// obeys every rule of [`assert_terrain_rules`]; a failure is [`GenError::CantPlace`].
    ///
    /// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
    /// to implement. Implement them".
    #[test]
    fn any_params_never_panic(params in any_params(), seed in any::<u64>()) {
        let ctx = format!("seed {seed}, {params:?}");
        match place_terrain(&params, &mut rng(seed)) {
            Ok(map) => assert_terrain_rules(&map, &params, &ctx),
            Err(error) => assert!(matches!(error, GenError::CantPlace { .. }), "{ctx}: {error:?}"),
        }
    }

    /// P6: with no Islands, `place_terrain` succeeds exactly when cliffs plus rocks are at most the
    /// allowed cells, and the sea obeys [`assert_terrain_rules`]. Otherwise the error names the first item
    /// that does not fit.
    ///
    /// Only without Islands is the capacity an exact number: a footprint blocks a random number of cells.
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn capacity_without_islands_is_exact(params in params_around_capacity(), seed in any::<u64>()) {
        let ctx = format!("seed {seed}, {params:?}");
        let allowed = allowed_cells(params.archipelago_radius).len();
        let (cliffs, rocks) = (usize::from(params.cliff_count), usize::from(params.rock_count));
        let expected = if cliffs > allowed {
            cant_place(GenErrItem::Cliff)
        } else if cliffs + rocks > allowed {
            cant_place(GenErrItem::Rock)
        } else {
            Ok(())
        };
        let result = place_terrain(&params, &mut rng(seed));
        if let Ok(map) = &result {
            assert_terrain_rules(map, &params, &ctx);
        }
        assert_eq!(result.map(|_| ()), expected, "{ctx}");
    }
}

/// Run `place_terrain` on `params` with seed 0.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
fn generate(params: &Params) -> Result<DefaultMap, GenError> {
    place_terrain(params, &mut rng(0))
}

/// E1: the default params of main §10.2 succeed for 100 seeds, and every map obeys
/// [`assert_terrain_rules`].
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn default_params_always_fit() {
    let params = Params::default();
    for seed in 0..100 {
        let result = place_terrain(&params, &mut rng(seed));
        let Ok(map) = result else {
            panic!("seed {seed}: {result:?}");
        };
        assert_terrain_rules(&map, &params, &format!("seed {seed}"));
    }
}

/// E2, E3: with no Island, cliff or rock the whole sea is clear water, for radius 12 and for
/// the tiny radii 0 and 1 (main §2.3: "a sea with neither is a perfectly ordinary sea").
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn empty_params_give_a_clear_sea() {
    for radius in [0, 1, 12] {
        let map = generate(&params(radius, 0, 0, 0)).expect("nothing to place");
        let found = census(&map);
        assert_eq!(found.clear, cell_count(radius), "radius {radius}");
    }
}

/// E4, E6: an Island that finds no free cell fails with [`GenErrItem::Island`]: one Island on
/// radius 0 or 1 (no allowed cell), two on radius 2 (one allowed cell).
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn island_without_room_is_an_error() {
    for (radius, islands) in [(0, 1), (1, 1), (2, 2)] {
        let result = generate(&params(radius, islands, 0, 0)).map(|_| ());
        assert_eq!(
            result,
            cant_place(GenErrItem::Island),
            "radius {radius}, {islands} Islands"
        );
    }
}

/// E5: on radius 2 the centre is the only allowed cell, so one Island is exactly
/// `{(0, 0)}` and the other 18 cells are clear, whatever the seed.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn single_island_on_radius_two_is_the_centre() {
    let params = params(2, 1, 0, 0);
    for seed in 0..50 {
        let map = place_terrain(&params, &mut rng(seed)).expect("the centre is free");
        let found = census(&map);
        assert_eq!(
            found.islands,
            BTreeMap::from([(IslandId(0), vec![CENTRE])]),
            "seed {seed}"
        );
        assert_eq!(found.clear, 18, "seed {seed}");
    }
}

/// E7: radius 3 has exactly 13 allowed cells: 13 rocks cover all of them, 14 fail with
/// [`GenErrItem::Rock`].
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn rock_capacity_is_exact() {
    let map = generate(&params(3, 0, 0, 13)).expect("13 rocks fit");
    assert_eq!(census(&map).rocks, allowed_cells(3));
    let result = generate(&params(3, 0, 0, 14)).map(|_| ());
    assert_eq!(result, cant_place(GenErrItem::Rock));
}

/// E8: 13 cliffs fit on radius 3, which requires cliffs to touch one another; 14 fail with
/// [`GenErrItem::Cliff`].
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn cliff_capacity_is_exact() {
    let map = generate(&params(3, 0, 13, 0)).expect("13 cliffs fit");
    assert_eq!(census(&map).cliffs, allowed_cells(3));
    let result = generate(&params(3, 0, 14, 0)).map(|_| ());
    assert_eq!(result, cant_place(GenErrItem::Cliff));
}

/// E9: on the default sea, `u8::MAX` Islands, `u16::MAX` cliffs or `u16::MAX` rocks fail with
/// the matching [`GenErrItem`], without panicking or hanging (main §10.5).
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn absurd_counts_are_errors() {
    let base = Params::default();
    let cases = [
        (base.with_island_count(u8::MAX), GenErrItem::Island),
        (base.with_cliff_count(u16::MAX), GenErrItem::Cliff),
        (base.with_rock_count(u16::MAX), GenErrItem::Rock),
    ];
    for (params, item) in cases {
        assert_eq!(generate(&params).map(|_| ()), cant_place(item), "{params:?}");
    }
}

/// E10: when several items cannot fit, the error names the first step that fails: Islands
/// before cliffs, cliffs before rocks (the order of main §2.3 steps 3–5). Radius 1 has no
/// allowed cell, so every item fails there.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn first_failing_step_is_reported() {
    let cases = [
        (params(1, 1, 1, 1), GenErrItem::Island),
        (params(1, 0, 1, 1), GenErrItem::Cliff),
        (params(1, 0, 0, 1), GenErrItem::Rock),
    ];
    for (params, item) in cases {
        assert_eq!(generate(&params).map(|_| ()), cant_place(item), "{params:?}");
    }
}

/// E11: `place_terrain` panics with "radius too large for a map" for radius 37837, the
/// documented panic. `check_params` refuses that radius first in `Chart::generate`.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn place_terrain_panics_when_the_radius_is_too_large() {
    let params = params(37_837, 0, 0, 0);
    let result = std::panic::catch_unwind(|| place_terrain(&params, &mut rng(0)));
    let Err(payload) = result else {
        panic!("place_terrain did not panic");
    };
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"radius too large for a map"));
}

/// F1: the same game seed and params give the same sea, cell by cell (main §2.3 step 1,
/// §10.1), for 20 seeds and `u64::MAX`.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn same_seed_same_sea() {
    let params = Params::default();
    for seed in (0..20).chain([u64::MAX]) {
        assert_eq!(
            from_game_seed(seed, &params),
            from_game_seed(seed, &params),
            "seed {seed}"
        );
    }
}

/// F2: ten different game seeds give ten different seas: the rng really drives generation.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn different_seeds_different_seas() {
    let params = Params::default();
    let maps: Vec<DefaultMap> = (0..10).map(|seed| from_game_seed(seed, &params)).collect();
    for (i, a) in maps.iter().enumerate() {
        for b in &maps[i + 1..] {
            assert_ne!(a, b, "two seeds gave the same sea");
        }
    }
}

/// F3: game seed 42 with the default params gives exactly [`KNOWN_SEA_42`].
///
/// It fails only if the algorithm or the `rand` version pinned in `Cargo.lock` changes. Either
/// change also breaks the replay of recorded games (main §10.1), so update the constant on
/// purpose, never just to make the test pass.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn known_sea_for_seed_42() {
    let map = from_game_seed(42, &Params::default());
    let found: Vec<(i32, i32, Terrain)> = CENTRE
        .disc(map.radius())
        .filter_map(|cell| match map.terrain(cell) {
            Some(Terrain::Clear) | None => None,
            Some(terrain) => Some((cell.q, cell.r, terrain)),
        })
        .collect();
    assert_eq!(found, KNOWN_SEA_42);
}

/// Every non-clear cell of the sea of F3, in [`Cell::disc`] order, as `(q, r, terrain)`:
/// 14 Island cells (8 Islands), 6 cliffs and 12 rocks. Recorded from the generator on
/// 2026-12-21, after the switch to [`FreeList`].
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (the sea re-recorded).
const KNOWN_SEA_42: &[(i32, i32, Terrain)] = &[
    (-12, 4, Terrain::Rock),
    (-10, 11, Terrain::Rock),
    (-9, 8, Terrain::Cliff),
    (-7, -4, Terrain::Cliff),
    (-6, 1, Terrain::Rock),
    (-5, 11, Terrain::Rock),
    (-4, -3, Terrain::Rock),
    (-4, 1, Terrain::Rock),
    (-3, -1, Terrain::Rock),
    (-2, -3, Terrain::Rock),
    (-1, 4, Terrain::Cliff),
    (1, -2, Terrain::Cliff),
    (1, 1, Terrain::Cliff),
    (2, -1, Terrain::Rock),
    (2, 7, Terrain::Rock),
    (2, 9, Terrain::Island(IslandId(5))),
    (3, -3, Terrain::Island(IslandId(0))),
    (3, -2, Terrain::Island(IslandId(0))),
    (3, -1, Terrain::Island(IslandId(0))),
    (3, 4, Terrain::Island(IslandId(1))),
    (3, 9, Terrain::Island(IslandId(5))),
    (4, 6, Terrain::Island(IslandId(2))),
    (4, 7, Terrain::Island(IslandId(2))),
    (6, 5, Terrain::Island(IslandId(6))),
    (6, 6, Terrain::Island(IslandId(6))),
    (7, -8, Terrain::Cliff),
    (7, 5, Terrain::Island(IslandId(6))),
    (8, -3, Terrain::Rock),
    (8, -2, Terrain::Island(IslandId(7))),
    (10, -4, Terrain::Island(IslandId(3))),
    (10, -2, Terrain::Rock),
    (11, -3, Terrain::Island(IslandId(4))),
];

/// G1: over 200 default seas, footprints of 1, 2 and 3 cells all occur.
///
/// Every rule of D holds for a generator that always builds 1-cell Islands; this test does
/// not.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn every_footprint_size_occurs() {
    let params = Params::default();
    let mut sizes = BTreeSet::new();
    for seed in 0..200 {
        let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
        sizes.extend(census(&map).islands.values().map(Vec::len));
    }
    assert_eq!(sizes, BTreeSet::from([1, 2, 3]));
}

/// G2: one rock, one cliff, or one Island on radius 3 covers each of the 13 allowed cells for
/// some seed out of 500, and never anything else.
///
/// Catches a generator that always takes the first candidates instead of sampling (for
/// Islands: one that never shuffles the seeds of [`FreeList`]), and a wrong forbidden set.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; the Island case after "try to implement the proposal".
#[test]
fn every_allowed_cell_is_reachable() {
    let allowed: BTreeSet<Cell> = allowed_cells(3).into_iter().collect();
    for params in [params(3, 0, 0, 1), params(3, 0, 1, 0), params(3, 1, 0, 0)] {
        let mut reached = BTreeSet::new();
        for seed in 0..500 {
            let map = place_terrain(&params, &mut rng(seed)).expect("one item fits");
            let found = census(&map);
            reached.extend(found.rocks);
            reached.extend(found.cliffs);
            reached.extend(found.islands.into_values().flatten());
        }
        assert_eq!(reached, allowed, "{params:?}");
    }
}

/// G3: some default sea has a rock next to an Island. Main §2.3 step 5 allows rocks anywhere
/// except near corners, "Island anchorages included"; placing rocks with [`is_free`] would
/// wrongly refuse them and lower how many rocks fit.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn rocks_reach_island_anchorages() {
    let params = Params::default();
    let found = (0..200).any(|seed| {
        let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
        let found = census(&map);
        found
            .rocks
            .iter()
            .any(|rock| found.islands.values().flatten().any(|cell| rock.distance(*cell) == 1))
    });
    assert!(found, "no rock next to an Island in 200 seas");
}

/// G4: some default sea has two neighbouring cliffs. Main §2.3 step 4 only forbids a cliff next
/// to an Island; refusing touching cliffs would lower how many fit.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn cliffs_may_touch() {
    let params = Params::default();
    let found = (0..200).any(|seed| {
        let map = place_terrain(&params, &mut rng(seed)).expect("default params fit");
        let cliffs = census(&map).cliffs;
        cliffs.iter().any(|a| cliffs.iter().any(|b| a.distance(*b) == 1))
    });
    assert!(found, "no two adjacent cliffs in 200 seas");
}

/// H1: a sea of radius 400 (main §2.1: "radius four or radius four hundred") with the default
/// counts succeeds and obeys [`assert_terrain_rules`].
///
/// Under a second in a debug build since [`FreeList`]; before it, Island placement alone took
/// over a minute at this size with 255 Islands.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (no longer ignored).
#[test]
fn radius_400_sea() {
    let params = Params::default().with_archipelago_radius(400);
    let map = place_terrain(&params, &mut rng(0)).expect("default counts fit");
    assert_terrain_rules(&map, &params, "radius 400");
}
