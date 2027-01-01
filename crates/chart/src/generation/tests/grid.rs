//! A: the storage of `Grid`, as in `.agents/plans/plan-2026-12-15-003/plan.md`.

use super::*;

/// A1: [`Grid::new`] stores exactly the `3R(R + 1) + 1` cells of the hexagon of radius `R`,
/// and every one reads back as [`Terrain::Clear`].
///
/// The expected sizes are written by hand, not computed with the formula `Grid::new` uses,
/// which would share its bugs. Radii 0, 1, 2 are the edge cases; 12 is the default (469 cells,
/// main §10.2).
///
/// AI-generated (Claude Opus 5.5) as a worked example. Prompt: "How do you write a test? Write
/// the first one, then make a list of everything to test".
#[test]
fn new_grid_is_a_clear_hexagon() {
    // Expected sizes written out by hand, not computed: a formula copied from `Grid::new`
    // would share its bugs. 469 is the value main §10.2 gives for R = 12.
    for (radius, expected_cells) in [(0, 1), (1, 7), (2, 19), (12, 469)] {
        // Act
        let grid = Grid::new(radius);

        // Assert: the storage has the right size...
        assert_eq!(grid.terrain.len(), expected_cells, "radius {radius}");
        // ...and every cell of the hexagon reads back as clear water.
        let centre = Cell { q: 0, r: 0 };
        for cell in centre.disc(radius) {
            assert_eq!(
                grid.terrain(cell),
                Some(Terrain::Clear),
                "radius {radius}, cell {cell:?}"
            );
        }
    }
}

/// A2: the k-th cell of [`Cell::disc`] is stored at index k, for every cell of radii 0, 1, 2 and
/// 12.
///
/// Together with A1 this makes `index` a bijection between the sea and the storage: no two cells
/// share a slot. [`Grid::cells`] and [`DefaultMap::try_new`] rely on that order.
#[test]
fn index_follows_the_order_of_disc() {
    for radius in [0, 1, 2, 12] {
        let grid = Grid::new(radius);
        let centre = Cell { q: 0, r: 0 };
        for (k, cell) in centre.disc(radius).enumerate() {
            assert_eq!(grid.index(cell), Some(k), "radius {radius}, cell {cell:?}");
        }
    }
}

/// A3: `index` and [`Map::terrain`] return `None` for cells outside the sea, without panicking.
///
/// For each radius the cells break each of the three conditions `|q| <= R`, `|r| <= R`,
/// `|q + r| <= R` on its own; the extreme coordinates (`i32::MIN`, `i32::MAX`) check that `-q - r`
/// is never computed before the cell is known to be close enough not to overflow.
#[test]
fn index_is_none_outside_the_sea() {
    let generic_test_cases = vec![
        (i32::MIN, i32::MIN),
        (i32::MAX, i32::MAX),
        (i32::MAX, i32::MIN),
        (i32::MIN, 0),
        (0, i32::MIN),
    ];
    for (radius, mut outside_cells) in [
        (0, vec![(1, 0), (-1, 0), (0, 1), (0, -1)]),
        (1, vec![(2, 0), (-2, 1), (0, 2), (1, -2), (1, 1), (-1, -1)]),
        (2, vec![(3, -1), (-3, 0), (-1, 3), (0, -3), (2, 1), (1, 2), (-1, -2)]),
        (
            12,
            vec![
                (13, 0),
                (-13, 13),
                (0, 13),
                (5, -13),
                (12, 1),
                (6, 7),
                (-6, -7),
                (-12, -1),
            ],
        ),
    ] {
        let grid = Grid::new(radius);
        outside_cells.extend(generic_test_cases.clone());
        for (q, r) in outside_cells {
            let cell = Cell { q, r };
            assert_eq!(grid.index(cell), None, "radius {radius}, cell {cell:?}");
            assert_eq!(grid.terrain(cell), None, "radius {radius}, cell {cell:?}");
        }
    }
}

/// A4: `set` on a cell outside the sea changes nothing, and `set` on a cell inside changes that
/// cell and no other.
///
/// Catches a `set` that writes nothing, one that writes the whole sea, and one that turns an
/// outside cell into index 0.
#[test]
fn set_changes_only_cells_inside_the_sea() {
    for (radius, mut outside_cells) in [
        (0, vec![(1, 0), (-1, 0), (0, 1), (0, -1)]),
        (1, vec![(2, 0), (-2, 1), (0, 2), (1, -2), (1, 1), (-1, -1)]),
        (2, vec![(3, -1), (-3, 0), (-1, 3), (0, -3), (2, 1), (1, 2), (-1, -2)]),
        (
            12,
            vec![
                (13, 0),
                (-13, 13),
                (0, 13),
                (5, -13),
                (12, 1),
                (6, 7),
                (-6, -7),
                (-12, -1),
            ],
        ),
    ] {
        let mut grid = Grid::new(radius);
        let cell_changed = Cell { q: 0, r: 0 };
        let generic_test_cases = vec![
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
            (i32::MAX, i32::MIN),
            (i32::MIN, 0),
            (0, i32::MIN),
        ];
        outside_cells.extend(generic_test_cases);
        for (q, r) in outside_cells {
            let cell = Cell { q, r };
            grid.set(cell, Terrain::Rock);
            for (cell, terrain) in grid.cells() {
                assert_eq!(terrain, Terrain::Clear, "radius {radius}, cell {cell:?}");
            }
        }
        grid.set(cell_changed, Terrain::Rock);
        for (cell, terrain) in grid.cells() {
            let expected = if cell == cell_changed {
                Terrain::Rock
            } else {
                Terrain::Clear
            };
            assert_eq!(terrain, expected, "radius {radius}, cell {cell:?}");
        }
    }
}

/// A5: [`Grid::new`] panics with "radius too large for a map" for every radius whose cell
/// count does not fit in a `u32` (its documented panic).
///
/// The radii cover each step of `3 * R * (R + 1) + 1` that can overflow first: `* 3` (37837 to
/// 65535), `R * (R + 1)` (65536 to `u32::MAX - 1`) and `R + 1` (`u32::MAX`). `+ 1` alone never
/// overflows. [`std::panic::catch_unwind`] lets one test check every radius, where
/// `#[should_panic]` would stop at the first.
///
/// AI-generated (Claude Opus 5.5), rewriting the student's `#[should_panic]` version. Prompt:
/// "Fix A5 with `catch_unwind` and add more radii".
#[test]
fn new_grid_panics_when_the_radius_is_too_large() {
    let radii = [
        // `* 3` overflows: 37837 is the first radius that does not fit, 65535 the last of
        // this range.
        37837,
        37838,
        65535,
        // `R * (R + 1)` overflows.
        65536,
        65537,
        100_000,
        1 << 31,
        u32::MAX - 1,
        // `R + 1` overflows.
        u32::MAX,
    ];
    for radius in radii {
        let result = std::panic::catch_unwind(|| Grid::new(radius));
        let Err(payload) = result else {
            panic!("radius {radius}: Grid::new did not panic");
        };
        assert_eq!(
            payload.downcast_ref::<&str>(),
            Some(&"radius too large for a map"),
            "radius {radius}: wrong panic message"
        );
    }
}
