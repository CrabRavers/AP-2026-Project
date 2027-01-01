//! T: the Treasure's cell, main §2.3 step 7, as in `.agents/plans/plan-2026-12-23-004/plan.md`.

use super::*;

/// Run [`choose_treasure`] on `map` with a new generator seeded with `seed`.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
fn treasure(map: &impl Map, seed: u64) -> Option<Cell> {
    choose_treasure(map, &forbidden(map), &mut rng(seed))
}

/// T1: over 500 seeds the cells chosen are exactly the valid ones: each occurs, nothing else does.
///
/// The number of valid cells is written by hand. A rock at the centre excludes only itself; a cliff
/// excludes its neighbours too, exactly as an Island does. Radius 4 is the smallest empty sea with a
/// valid cell on the edge: cells outside the sea are not land.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn every_valid_cell_can_hold_the_treasure() {
    let cases = [
        (sea(2, []), 1),
        (sea(3, []), 13),
        (sea(3, [(CENTRE, Terrain::Rock)]), 12),
        (sea(3, [(CENTRE, Terrain::Cliff)]), 6),
        (sea(3, [(CENTRE, Terrain::Island(IslandId(0)))]), 6),
        (sea(4, []), 37),
    ];
    for (grid, count) in cases {
        let ctx = format!("radius {}, centre {:?}", grid.radius, grid.terrain(CENTRE));
        let chosen: BTreeSet<Cell> = (0..500).filter_map(|seed| treasure(&grid, seed)).collect();
        assert_eq!(chosen.len(), count, "{ctx}");
        assert_eq!(chosen, treasure_cells(&grid).into_iter().collect(), "{ctx}");
    }
}

/// T2: with no valid cell the answer is `None`, without panicking: on radius 0 and 1 every cell is a
/// corner or next to one, and on radius 2 a rock or a cliff takes the only valid cell.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn no_valid_cell_gives_no_treasure() {
    let seas = [
        sea(0, []),
        sea(1, []),
        sea(2, [(CENTRE, Terrain::Rock)]),
        sea(2, [(CENTRE, Terrain::Cliff)]),
    ];
    for grid in seas {
        for seed in 0..20 {
            assert_eq!(treasure(&grid, seed), None, "radius {}, seed {seed}", grid.radius);
        }
    }
}

/// T3: on 200 default seas and 200 crowded radius-8 ones, the Treasure is found and lies in a valid
/// cell.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn treasure_is_valid_on_generated_seas() {
    for params in [Params::default(), crowded_params()] {
        for seed in 0..200 {
            let ctx = format!("seed {seed}, {params:?}");
            let map = place_terrain(&params, &mut rng(seed)).expect("the params fit");
            let Some(cell) = treasure(&map, seed) else {
                panic!("{ctx}: no Treasure");
            };
            assert!(treasure_cells(&map).contains(&cell), "{ctx}: {cell:?}");
        }
    }
}

/// T4: on 500 tiny crowded seas (radius 3, one Island, one cliff, one rock) the answer is `None`
/// exactly when no cell is valid, and both answers occur.
///
/// About one sea in fifty has no valid cell; without the last assert the test could pass on the
/// others alone.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn treasure_is_missing_only_without_a_valid_cell() {
    let params = params(3, 1, 1, 1);
    let mut answers = BTreeSet::new();
    for seed in 0..500 {
        let map = place_terrain(&params, &mut rng(seed)).expect("the params fit");
        let found = treasure(&map, seed).is_some();
        assert_eq!(found, !treasure_cells(&map).is_empty(), "seed {seed}");
        answers.insert(found);
    }
    assert_eq!(answers, BTreeSet::from([false, true]), "both answers must occur");
}

/// T5: the same rng state gives the same cell (main §10.1), on 100 crowded radius-8 seas.
///
/// Each call gets a new generator with the same seed. Catches randomness that does not come from the
/// generator passed in; T6 catches a changed order.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn same_rng_state_same_treasure() {
    for seed in 0..100 {
        let map = place_terrain(&crowded_params(), &mut rng(seed)).expect("the params fit");
        assert_eq!(treasure(&map, seed), treasure(&map, seed), "seed {seed}");
    }
}

/// T6: on the crowded radius-8 sea of seed 42, seed 42 gives exactly this cell.
///
/// It fails if the order of the candidates, the algorithm or the `rand` version pinned in
/// `Cargo.lock` changes. Each of them also breaks the replay of recorded games (main §10.1), so
/// update the cell on purpose, never just to make the test pass.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test i should implement to have a complete
/// coverage?"; "ok but i think that it will be better to add some tests with radius 8 and test for
/// checking the determinism"; then "ok implement them".
#[test]
fn known_treasure_for_seed_42() {
    let map = place_terrain(&crowded_params(), &mut rng(42)).expect("the params fit");
    assert_eq!(treasure(&map, 42), Some(Cell { q: -5, r: 2 }));
}
