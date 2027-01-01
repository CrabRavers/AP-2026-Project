//! The pieces `place_terrain` is made of. B: `forbidden` and `is_free`. C: the contracts of the helpers
//! that place Islands, cliffs and rocks. As in `.agents/plans/plan-2026-12-15-003/plan.md`.

use super::*;

/// The cells of `grid` whose terrain is `terrain`, in [`Cell::disc`] order.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
fn cells_with(grid: &Grid, terrain: Terrain) -> Vec<Cell> {
    grid.cells().filter(|(_, t)| *t == terrain).map(|(c, _)| c).collect()
}

/// B1: [`forbidden`] is exactly the six corners and their neighbours inside the sea.
///
/// Checked twice: against the sizes computed by hand (1, 7, 18, 24, 24 for radii 0, 1, 2, 3, 12)
/// and against [`near_corner`], cell by cell.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn forbidden_is_the_corners_and_their_neighbours() {
    // Sizes computed by hand (plan, "Reference numbers").
    for (radius, size) in [(0, 1), (1, 7), (2, 18), (3, 24), (12, 24)] {
        let found = forbidden(&Grid::new(radius));
        assert_eq!(found.len(), size, "radius {radius}");
        let expected: BTreeSet<Cell> = CENTRE.disc(radius).filter(|cell| near_corner(radius, *cell)).collect();
        assert_eq!(found, expected, "radius {radius}");
    }
}

/// B2: [`is_free`] refuses a cell for each of its reasons alone (a corner or next to one;
/// outside the sea; an Island, a cliff or a rock on the cell itself; an Island next to it) and
/// accepts it when none applies.
///
/// A cliff or a rock next to the cell does not make it busy: only Islands must keep their
/// distance (main §2.3 steps 3–4).
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn is_free_checks_each_reason() {
    let radius = 4;
    let neighbour = Cell { q: 1, r: 0 };
    let corner = Cell { q: 4, r: 0 };
    let blank = Grid::new(radius);
    let banned = forbidden(&blank);

    assert!(is_free(&blank, &banned, CENTRE), "clear, allowed, no neighbour");
    assert!(!is_free(&blank, &banned, corner), "a corner");
    assert!(!is_free(&blank, &banned, Cell { q: 3, r: 0 }), "next to a corner");
    assert!(!is_free(&blank, &banned, Cell { q: 5, r: 0 }), "outside the sea");

    for terrain in [Terrain::Island(IslandId(0)), Terrain::Cliff, Terrain::Rock] {
        let mut grid = blank.clone();
        grid.set(CENTRE, terrain);
        assert!(!is_free(&grid, &banned, CENTRE), "the cell itself is {terrain:?}");
    }

    let mut grid = blank.clone();
    grid.set(neighbour, Terrain::Island(IslandId(3)));
    assert!(!is_free(&grid, &banned, CENTRE), "next to an Island");

    for terrain in [Terrain::Cliff, Terrain::Rock] {
        let mut grid = blank.clone();
        grid.set(neighbour, terrain);
        assert!(is_free(&grid, &banned, CENTRE), "next to a {terrain:?}");
    }
}

/// C1: with no free cell, [`place_island`] returns `false` and leaves the grid exactly as it was
/// (its documented guarantee).
///
/// Two full seas: radius 1, where every cell is forbidden, and radius 4 with every allowed cell
/// covered by a rock.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (the new `place_island` signature).
#[test]
fn place_island_without_room_changes_nothing() {
    // R = 1: every cell is forbidden. R = 4: every allowed cell filled by hand.
    let mut full = Grid::new(4);
    for cell in allowed_cells(4) {
        full.set(cell, Terrain::Rock);
    }
    for mut grid in [Grid::new(1), full] {
        let banned = forbidden(&grid);
        let before = grid.terrain.clone();
        for seed in 0..20 {
            let mut free = FreeList::new(&grid, &banned);
            let placed = place_island(&mut grid, &mut free, &mut rng(seed), IslandId(0));
            assert!(!placed, "radius {}, seed {seed}", grid.radius);
            assert_eq!(grid.terrain, before, "radius {}, seed {seed}", grid.radius);
        }
    }
}

/// C2: when the only free cell has no free neighbour, [`place_island`] still places the Island,
/// as that one cell.
///
/// On radius 2 only the centre is allowed, so a 2- or 3-cell footprint never fits and the size
/// fallback must reach 1 for every seed.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (the new `place_island` signature).
#[test]
fn place_island_falls_back_to_one_cell() {
    for seed in 0..50 {
        // R = 2: only the centre is allowed.
        let mut grid = Grid::new(2);
        let banned = forbidden(&grid);
        let mut free = FreeList::new(&grid, &banned);
        assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(5)));
        assert_eq!(
            cells_with(&grid, Terrain::Island(IslandId(5))),
            vec![CENTRE],
            "seed {seed}"
        );
        assert_eq!(
            grid.cells().filter(|(_, t)| *t != Terrain::Clear).count(),
            1,
            "seed {seed}"
        );
    }
}

/// C3: when no free cell has two free neighbours, [`place_island`] never builds a 3-cell
/// footprint, and still builds footprints of both 1 and 2 cells.
///
/// The sea is radius 4 with every allowed cell covered except two neighbours, so the size limit
/// must fall from 3 to 2 and the random size must still be drawn below it.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (the new `place_island` signature).
#[test]
fn place_island_falls_back_to_two_cells() {
    let pair = [CENTRE, Cell { q: 1, r: 0 }];
    let mut crowded = Grid::new(4);
    for cell in allowed_cells(4) {
        if !pair.contains(&cell) {
            crowded.set(cell, Terrain::Rock);
        }
    }
    let banned = forbidden(&crowded);
    let mut sizes = BTreeSet::new();
    for seed in 0..100 {
        let mut grid = crowded.clone();
        let mut free = FreeList::new(&grid, &banned);
        assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(0)));
        let footprint = cells_with(&grid, Terrain::Island(IslandId(0)));
        assert!(
            footprint.iter().all(|cell| pair.contains(cell)),
            "seed {seed}: {footprint:?}"
        );
        sizes.insert(footprint.len());
    }
    assert_eq!(sizes, BTreeSet::from([1, 2]));
}

/// C4: on an empty radius-6 sea, [`place_island`] writes 1–3 connected cells, all with the given
/// [`IslandId`], none on or next to a corner, and nothing else.
///
/// AI-generated (Claude Opus 5.5). Prompts: "Ok now that i've established which test we need
/// to implement. Implement them"; then "try to implement the proposal"
/// (the new `place_island` signature).
#[test]
fn place_island_builds_a_valid_footprint() {
    let radius = 6;
    for seed in 0..200 {
        let mut grid = Grid::new(radius);
        let banned = forbidden(&grid);
        let mut free = FreeList::new(&grid, &banned);
        assert!(place_island(&mut grid, &mut free, &mut rng(seed), IslandId(7)));
        let footprint = cells_with(&grid, Terrain::Island(IslandId(7)));
        assert!((1..=3).contains(&footprint.len()), "seed {seed}: {footprint:?}");
        assert!(is_connected(&footprint), "seed {seed}: {footprint:?}");
        assert!(
            footprint.iter().all(|c| !near_corner(radius, *c)),
            "seed {seed}: {footprint:?}"
        );
        let others = grid.cells().filter(|(_, t)| *t != Terrain::Clear).count();
        assert_eq!(others, footprint.len(), "seed {seed}: something else was written");
    }
}

/// C5: [`place_cliffs`] fills exactly as many free cells as it is asked for, and refuses one more
/// without changing the grid.
///
/// Radius 3 has 13 allowed cells: 13 cliffs cover all of them, which is only possible because
/// cliffs may touch one another; 14 must fail. Catches `<` written as `<=`.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn place_cliffs_capacity_is_exact() {
    let allowed = allowed_cells(3);
    assert_eq!(allowed.len(), 13);
    let banned = forbidden(&Grid::new(3));

    let mut grid = Grid::new(3);
    assert!(place_cliffs(&mut grid, &banned, &mut rng(0), 13));
    assert_eq!(cells_with(&grid, Terrain::Cliff), allowed);

    let mut grid = Grid::new(3);
    let before = grid.terrain.clone();
    assert!(!place_cliffs(&mut grid, &banned, &mut rng(0), 14));
    assert_eq!(grid.terrain, before);
}

/// C6: [`place_rocks`] turns only clear, allowed cells into rocks: Island and cliff cells already
/// on the grid stay, forbidden cells stay clear, and one rock more than the clear allowed cells
/// is refused without changing the grid.
///
/// A rock written over an Island cell would be invisible in a finished map (a 3-cell Island
/// would just become a 2-cell one), so only this unit test can catch it.
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn place_rocks_only_covers_clear_allowed_water() {
    let land = [
        (CENTRE, Terrain::Island(IslandId(0))),
        (Cell { q: 1, r: 0 }, Terrain::Island(IslandId(0))),
        (Cell { q: -2, r: 1 }, Terrain::Cliff),
    ];
    let mut start = Grid::new(4);
    for (cell, terrain) in land {
        start.set(cell, terrain);
    }
    let banned = forbidden(&start);
    let water: Vec<Cell> = allowed_cells(4)
        .into_iter()
        .filter(|cell| land.iter().all(|(l, _)| l != cell))
        .collect();
    assert_eq!(water.len(), 34);

    let mut grid = start.clone();
    assert!(place_rocks(&mut grid, &banned, &mut rng(0), 34));
    assert_eq!(cells_with(&grid, Terrain::Rock), water);
    for (cell, terrain) in land {
        assert_eq!(grid.terrain(cell), Some(terrain), "{cell:?} was overwritten");
    }

    let mut grid = start.clone();
    assert!(!place_rocks(&mut grid, &banned, &mut rng(0), 35));
    assert_eq!(grid.terrain, start.terrain);
}

/// C7: [`free_cells`] lists every free cell once, in [`Cell::disc`] order, as its doc says.
///
/// The rng picks from this list by position, so another order would give another sea for the
/// same seed and break replays (main §10.1).
///
/// AI-generated (Claude Opus 5.5). Prompt: "Ok now that i've established which test we need
/// to implement. Implement them".
#[test]
fn free_cells_are_in_disc_order() {
    let mut grid = Grid::new(5);
    grid.set(CENTRE, Terrain::Island(IslandId(0)));
    let banned = forbidden(&grid);
    let found = free_cells(&grid, &banned);
    let expected: Vec<Cell> = allowed_cells(5)
        .into_iter()
        .filter(|cell| *cell != CENTRE && cell.distance(CENTRE) >= 2)
        .collect();
    assert_eq!(found, expected);
}

/// C8: after every Island, the [`FreeList`] that [`place_island`] updates holds exactly the
/// cells a full rescan with [`free_cells`] finds, each once, and `position` points every one
/// of them to its place in `cells` and nothing else.
///
/// [`free_cells`] is the slow reference (checked on its own by B2 and C7); this test proves
/// that the incremental updates never drift from it, until the sea is full.
///
/// AI-generated (Claude Opus 5.5). Prompt: "try to implement the proposal".
#[test]
fn free_list_matches_a_full_rescan() {
    for (radius, seed) in [(4, 0), (6, 1), (12, 2), (12, 3)] {
        let mut grid = Grid::new(radius);
        let banned = forbidden(&grid);
        let mut free = FreeList::new(&grid, &banned);
        let mut rng = rng(seed);
        for id in 0..=u8::MAX {
            let placed = place_island(&mut grid, &mut free, &mut rng, IslandId(id));
            let ctx = format!("radius {radius}, seed {seed}, after Island {id}");

            let mut listed = free.cells.clone();
            listed.sort_unstable();
            let mut rescan = free_cells(&grid, &banned);
            rescan.sort_unstable();
            assert_eq!(listed, rescan, "{ctx}: cells");

            for (at, cell) in free.cells.iter().enumerate() {
                let slot = grid.index(*cell).expect("free cells are in the sea");
                assert_eq!(free.position[slot], Some(at), "{ctx}: position of {cell:?}");
            }
            let tracked = free.position.iter().filter(|p| p.is_some()).count();
            assert_eq!(tracked, free.cells.len(), "{ctx}: stale positions");

            if !placed {
                assert!(free.cells.is_empty(), "{ctx}: failed with free cells left");
                break;
            }
        }
        assert!(
            free.cells.is_empty(),
            "radius {radius}: 256 Islands never filled the sea"
        );
    }
}
