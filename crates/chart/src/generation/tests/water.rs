//! W: water connectivity, main §2.3 step 6, as in `.agents/plans/plan-2026-12-23-004/plan.md`.

use super::*;

/// A clear sea of radius 4 whose centre is `centre` and whose six cells around it are `ring`.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
fn ringed_centre(centre: Terrain, ring: [Terrain; 6]) -> Grid {
    let around = CENTRE.neighbours().into_iter().zip(ring);
    sea(4, around.chain([(CENTRE, centre)]))
}

/// W1: a sea of clear water alone is connected, for radius 0, 1, 2 and 12.
///
/// On radius 0 and 1 every cell is a corner or next to one, so this catches a check that leaves
/// those cells out.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn clear_sea_is_connected() {
    for radius in [0, 1, 2, 12] {
        assert!(water_connectivity_check(&Grid::new(radius)), "radius {radius}");
    }
}

/// W2: a clear cell enclosed by six rocks, six cliffs or a mix of the two disconnects the sea;
/// opening any one of the six connects it again.
///
/// Rocks must block like land: main §2.3 step 6 asks for a way "without entering a rock".
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn enclosed_clear_cell_disconnects_the_sea() {
    use Terrain::{Clear, Cliff, Rock};
    for ring in [[Rock; 6], [Cliff; 6], [Rock, Cliff, Rock, Cliff, Rock, Cliff]] {
        assert!(!water_connectivity_check(&ringed_centre(Clear, ring)), "{ring:?}");
        for open in 0..ring.len() {
            let mut ring = ring;
            ring[open] = Clear;
            assert!(water_connectivity_check(&ringed_centre(Clear, ring)), "{ring:?}");
        }
    }
}

/// W3: a rock no clear cell touches does not disconnect the sea, whether cliffs or other rocks
/// enclose it.
///
/// Only clear cells must reach one another: main §2.2 allows a sea that is "half reef", and the
/// middle of a solid reef touches no clear water.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn unreachable_rock_does_not_disconnect_the_sea() {
    for ring in [[Terrain::Cliff; 6], [Terrain::Rock; 6]] {
        let grid = ringed_centre(Terrain::Rock, ring);
        assert!(water_connectivity_check(&grid), "{ring:?}");
    }
}

/// W4: a reef from edge to edge (column `q = 0` of radius 4) disconnects the sea; opening any one
/// of its cells connects it again.
///
/// Every clear cell still has clear neighbours, so a check that looks only at the cells next to
/// each one accepts this sea.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn reef_across_the_sea_disconnects_it() {
    let column = || (-4..=4).map(|r| (Cell { q: 0, r }, Terrain::Rock));
    assert!(!water_connectivity_check(&sea(4, column())), "whole column");
    for (gap, _) in column() {
        let grid = sea(4, column().filter(|(cell, _)| *cell != gap));
        assert!(water_connectivity_check(&grid), "gap at {gap:?}");
    }
}

/// W5: rocks on every cell at distance 2 from a corner disconnect the sea, for each corner of
/// radius 6.
///
/// Rocks may be placed there, and a Ship starts on that corner (main §5.1): it could not leave
/// without entering a rock. Catches a check that ignores the cells where nothing may be placed.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn sealed_corner_disconnects_the_sea() {
    for corner in Grid::new(6).corners() {
        let seal = CENTRE.disc(6).filter(|cell| cell.distance(corner) == 2);
        let grid = sea(6, seal.map(|cell| (cell, Terrain::Rock)));
        assert!(!water_connectivity_check(&grid), "corner {corner:?}");
    }
}

/// W6: a sea with no clear water is reported as not connected, without panicking.
///
/// Generation never builds one (the corners stay clear), but the doc comment promises the answer.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn sea_without_clear_water_is_not_connected() {
    for terrain in [Terrain::Rock, Terrain::Cliff] {
        assert!(!water_connectivity_check(&sea(0, [(CENTRE, terrain)])), "{terrain:?}");
    }
}

/// W7: on 100 generated seas with many rocks, the answer is the one of [`is_connected`] on the
/// clear cells, and both answers occur.
///
/// [`is_connected`] is the independent oracle: it uses only [`Cell::distance`]. With 80 rocks about
/// one sea in six is disconnected; without the last assert the test could pass on connected seas
/// alone.
///
/// AI-generated (Claude Opus 5.6). Prompts: "which test you suggest to implement?"; then "ok
/// implement them".
#[test]
fn connectivity_matches_the_oracle_on_generated_seas() {
    let params = params(12, 8, 6, 80);
    let mut answers = BTreeSet::new();
    for seed in 0..100 {
        let map = place_terrain(&params, &mut rng(seed)).expect("80 rocks fit");
        let clear: Vec<Cell> = map.clear_cells().collect();
        let expected = is_connected(&clear);
        let cells = CENTRE.disc(12).filter_map(|cell| Some((cell, map.terrain(cell)?)));
        assert_eq!(water_connectivity_check(&sea(12, cells)), expected, "seed {seed}");
        answers.insert(expected);
    }
    assert_eq!(answers, BTreeSet::from([false, true]), "both answers must occur");
}
