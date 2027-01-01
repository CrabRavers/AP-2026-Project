//! Main §2.3 steps 8–9. S: the solvability check. C: the Clues of a sea. As in
//! `.agents/plans/plan-2026-12-23-005/plan.md`. P5: both on any sea (proptest), as in
//! `.agents/plans/plan-2027-01-01-007/plan.md`.

use super::*;
use crate::generation::clues::{check_clues, generate_clues};
use proptest::prelude::{any, proptest};
use proptest::sample::Index;

/// The Treasure's cell in the S tests, on a sea of radius 4.
///
/// Off-centre, and with three different coordinates, so that mixing them up changes the answer.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
const TREASURE: Cell = Cell { q: 1, r: 2 };

/// A neighbour of [`TREASURE`], the second cell left by [`TREASURE_AND_NEIGHBOUR`].
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
const NEIGHBOUR: Cell = Cell { q: 2, r: 2 };

/// Four Clues that only [`TREASURE`] satisfies. Each is needed: without it more cells are left.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
const ONLY_TREASURE: [Clue; 4] = [
    half_plane(Axis::Q, Bound::AtLeast(1)),
    half_plane(Axis::Q, Bound::AtMost(1)),
    half_plane(Axis::R, Bound::AtLeast(2)),
    half_plane(Axis::R, Bound::AtMost(2)),
];

/// Four Clues that only [`TREASURE`] and [`NEIGHBOUR`] satisfy.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
const TREASURE_AND_NEIGHBOUR: [Clue; 4] = [
    half_plane(Axis::Q, Bound::AtLeast(1)),
    half_plane(Axis::Q, Bound::AtMost(2)),
    half_plane(Axis::R, Bound::AtLeast(2)),
    half_plane(Axis::R, Bound::AtMost(2)),
];

/// The [`Clue::HalfPlane`] with this axis and bound.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
const fn half_plane(axis: Axis, bound: Bound) -> Clue {
    Clue::HalfPlane { axis, bound }
}

/// S1: Clues that leave only the Treasure are accepted; without any one of them they are refused.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn clues_that_leave_only_the_treasure_are_accepted() {
    let map = sea(4, []);
    assert!(check_clues(&map, &ONLY_TREASURE, TREASURE));
    for removed in 0..ONLY_TREASURE.len() {
        let mut clues = ONLY_TREASURE.to_vec();
        clues.remove(removed);
        assert!(!check_clues(&map, &clues, TREASURE), "without Clue {removed}");
    }
}

/// S2: a second water cell left is a refusal, a rock as much as a clear cell (main §3.3).
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn a_second_water_cell_is_refused() {
    for terrain in [Terrain::Rock, Terrain::Clear] {
        let map = sea(4, [(NEIGHBOUR, terrain)]);
        assert!(
            !check_clues(&map, &TREASURE_AND_NEIGHBOUR, TREASURE),
            "{terrain:?} next to the Treasure"
        );
    }
}

/// S3: a land cell that satisfies every Clue does not count, whether a cliff or an Island.
///
/// Generation never puts land next to the Treasure: here it only isolates the rule.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn land_cells_do_not_count() {
    for terrain in [Terrain::Cliff, Terrain::Island(IslandId(0))] {
        let map = sea(4, [(NEIGHBOUR, terrain)]);
        assert!(
            check_clues(&map, &TREASURE_AND_NEIGHBOUR, TREASURE),
            "{terrain:?} next to the Treasure"
        );
    }
}

/// S4: a single water cell left is refused when it is not the Treasure: the Clue is false.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn the_wrong_single_cell_is_refused() {
    let clue = Clue::Within {
        centre: NEIGHBOUR,
        radius: 0,
    };
    assert!(!check_clues(&sea(4, []), &[clue], TREASURE));
}

/// S5: Clues that contradict each other leave no cell: refused, without a panic.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn contradictory_clues_are_refused() {
    let clues = [
        Clue::Within {
            centre: TREASURE,
            radius: 0,
        },
        Clue::Beyond {
            centre: TREASURE,
            radius: 0,
        },
    ];
    assert!(!check_clues(&sea(4, []), &clues, TREASURE));
}

/// S6: with no Clues every water cell is left, so only a sea of one cell is accepted.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test do you think are optimal and cover all the
/// cases?"; then "ok implement them".
#[test]
fn no_clues_leave_the_whole_sea() {
    assert!(!check_clues(&sea(1, []), &[], CENTRE));
    assert!(check_clues(&sea(0, []), &[], CENTRE));
}

/// S7: on seas of radius 12 with 8 Islands and their generated Clues, the check agrees with a direct
/// count of the cells left. Both answers occur.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn check_agrees_with_a_direct_count() {
    let mut accepted = 0;
    for seed in 0..100 {
        let (map, treasure, clues) = sea_with_clues(&radius_12_with_8_islands(), seed);
        let solvable = cells_left(&map, &clues) == [treasure];
        assert_eq!(check_clues(&map, &clues, treasure), solvable, "seed {seed}");
        accepted += u32::from(solvable);
    }
    assert!((1..100).contains(&accepted), "{accepted} of 100 accepted");
}

/// The sea, the Treasure and the Clues of one attempt: steps 3–8, without the check of step 9.
///
/// # Panics
///
/// Panics if `generate_map` fails.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
fn sea_with_clues(params: &Params, seed: u64) -> (DefaultMap, Cell, Vec<Clue>) {
    let mut rng = rng(seed);
    let (map, treasure) = generate_map(params, &mut rng).expect("the params leave room");
    let clues = generate_clues(&map, treasure, params.island_count, &mut rng);
    (map, treasure, clues)
}

/// C1: the Clues are valid on radius 12 with 8 Islands, with and without cliffs and rocks, on the
/// crowded radius-8 sea, with only 2 Islands and with 30.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn clues_are_true_tight_and_different() {
    let seas = [
        radius_12_with_8_islands(),
        params(12, 8, 0, 0),
        crowded_params(),
        params(6, 2, 0, 2),
        params(12, 30, 0, 0),
    ];
    for params in seas {
        for seed in 0..100 {
            let (map, treasure, clues) = sea_with_clues(&params, seed);
            let ctx = format!("seed {seed}, {params:?}");
            assert_valid_clues(&map, treasure, &clues, params.island_count, &ctx);
        }
    }
}

/// C2: on radius 12 with 8 Islands every kind of Clue occurs, and a `HalfPlane` on every axis and
/// side.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn every_kind_of_clue_occurs() {
    let mut kinds = BTreeSet::new();
    for seed in 0..100 {
        let (_, _, clues) = sea_with_clues(&radius_12_with_8_islands(), seed);
        kinds.extend(clues.iter().map(|clue| match clue {
            Clue::Within { .. } => "Within".to_string(),
            Clue::Beyond { .. } => "Beyond".to_string(),
            Clue::Nearer { .. } => "Nearer".to_string(),
            Clue::HalfPlane { axis, bound } => {
                let side = if matches!(bound, Bound::AtLeast(_)) {
                    "at least"
                } else {
                    "at most"
                };
                format!("{axis:?} {side}")
            }
            _ => format!("unknown {clue:?}"),
        }));
    }
    assert_eq!(kinds.len(), 3 + 3 * 2, "only {kinds:?}");
}

/// C3: when every landmark is equally far from the Treasure no `Nearer` is true: another kind takes
/// its place, without a panic.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn equally_far_landmarks_give_no_nearer() {
    let map = sea(4, [(Cell { q: 4, r: -2 }, Terrain::Island(IslandId(0)))]);
    for seed in 0..100 {
        let clues = generate_clues(&map, CENTRE, 1, &mut rng(seed));
        assert_valid_clues(&map, CENTRE, &clues, 1, &format!("seed {seed}"));
        assert!(!matches!(clues[0], Clue::Nearer { .. }), "seed {seed}: {clues:?}");
    }
}

/// C4: no Islands, no Clues.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn no_islands_give_no_clues() {
    assert_eq!(generate_clues(&sea(4, []), CENTRE, 0, &mut rng(0)), []);
}

/// C5: on one sea the same seed always gives the same Clues in the same order, and leaves the
/// generator in the same state; the seeds do not all give the same Clues.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test dou you think i should implment?"; then "add
/// something for radius 12 and 8 islands, add some test to test the determinism. Add test to check all
/// the clue generation and checks".
#[test]
fn same_seed_same_clues() {
    let (map, treasure) = generate_map(&radius_12_with_8_islands(), &mut rng(0)).expect("the params leave room");
    let mut outcomes = BTreeSet::new();
    for seed in 0..20 {
        let (mut first, mut second) = (rng(seed), rng(seed));
        let clues = generate_clues(&map, treasure, 8, &mut first);
        assert_eq!(clues, generate_clues(&map, treasure, 8, &mut second), "seed {seed}");
        assert_eq!(first.next_u64(), second.next_u64(), "seed {seed}: generator state");
        outcomes.insert(clues);
    }
    assert!(outcomes.len() > 1, "every seed gives the same Clues");
}

proptest! {
    /// P5: on any sea with room to spare, 0–2 Islands included, every draw of Clues obeys
    /// [`assert_valid_clues`], whether or not it settles the game. [`check_clues`] agrees with a direct
    /// count, for the Treasure's cell and for any other.
    ///
    /// `generate_world` throws away a world with a false Clue and draws another, so a test on the worlds it
    /// returns would not see the false one. The radius goes above 12, where the other tests of Clues stop:
    /// the sea has no largest size (main §2.1).
    ///
    /// AI-generated (Claude Opus 5.6). Prompts: "i like the test that you have proposed, but i don't think
    /// they cover all the possible cases that this issue requires"; then "lgtm, implement them".
    #[test]
    fn every_draw_of_clues_is_valid(
        params in sensible_params(4..=20, 0),
        seed in any::<u64>(),
        other in any::<Index>(),
    ) {
        let ctx = format!("seed {seed}, {params:?}");
        let (map, treasure, clues) = sea_with_clues(&params, seed);
        assert_valid_clues(&map, treasure, &clues, params.island_count, &ctx);

        let left = cells_left(&map, &clues);
        let sea: Vec<Cell> = CENTRE.disc(map.radius()).collect();
        for cell in [treasure, *other.get(&sea)] {
            assert_eq!(check_clues(&map, &clues, cell), left == [cell], "{ctx}: {cell:?}, left {left:?}");
        }
    }
}
