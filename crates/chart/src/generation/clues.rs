use common::clues::{Axis, Bound, Clue};
use common::geometry::{Cell, Map, Terrain};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use std::collections::BTreeSet;

/// Whether the Clues settle the game (main §4.3): exactly one water cell of `map` satisfies all of
/// `clues`, and it is `treasure`.
///
/// This covers both checks of main §4.3. Sufficiency is the single cell; soundness follows, because
/// `treasure` is that cell only if every Clue holds for it.
///
/// Rocks count, although the Treasure never lies on one: main §3.3 promises a Ship that a single
/// *water* cell is left, and a rock is water. Land does not count. With no Clues every water cell is
/// left, so the answer is `false` unless the sea has only one. Never panics for a `treasure` inside
/// the map and Clues that name cells inside it.
pub(super) fn check_clues(map: &impl Map, clues: &[Clue], treasure: Cell) -> bool {
    let mut water_cells: BTreeSet<Cell> = map.water_cells().collect();
    for clue in clues {
        water_cells.retain(|c| clue.holds(*c));
    }
    water_cells.len() == 1 && water_cells.contains(&treasure)
}

/// The cells a Clue may name: the six corners of the sea, then every cell of every Island.
///
/// Main §4.1 asks for cells that mean something to a Ship. Cliffs and water are left out, except the
/// corners. The Island cells follow the order of [`Cell::disc`], so the same map always gives the same
/// list: the cells are drawn from it by position, and the same seed must give the same Clues (main
/// §10.1).
fn landmark(map: &impl Map) -> Vec<Cell> {
    let mut cells = Vec::new();
    cells.extend(map.corners());
    let sea = Cell { q: 0, r: 0 }.disc(map.radius());
    for cell in sea {
        if matches!(map.terrain(cell), Some(Terrain::Island(_))) {
            cells.push(cell);
        }
    }
    cells
}

/// A Clue that is true of `treasure` and as tight as its kind allows (main §4.1).
///
/// The kind and the cells, or the axis, are drawn from `rng`; the numbers never are, because only
/// one value is both true and tight:
/// - `Within`: the distance from the centre to the Treasure;
/// - `Beyond`: that distance minus one, since the Clue wants a distance strictly greater;
/// - `HalfPlane`: the Treasure's own coordinate, see [`half_plane`];
/// - `Nearer`: one of the closest pairs of `landmarks`, see [`nearer`].
///
/// When the drawn kind has no true Clue it returns a `HalfPlane`, which always exists. That happens to
/// `Nearer` when all the landmarks are equally far from the Treasure. Never panics for cells inside a
/// map, not even with no landmarks.
fn build_clue(landmarks: &[Cell], treasure: Cell, rng: &mut impl Rng) -> Clue {
    let clue = match rng.random_range(0..4) {
        0 => landmarks.choose(rng).and_then(|&centre| {
            // `None` only if the Treasure is on the landmark: no radius is below 0.
            let radius = centre.distance(treasure).checked_sub(1)?;
            Some(Clue::Beyond { centre, radius })
        }),
        1 => nearer(landmarks, treasure, rng),
        2 => landmarks.choose(rng).map(|&centre| Clue::Within {
            centre,
            radius: centre.distance(treasure),
        }),
        _ => None,
    };
    clue.unwrap_or_else(|| half_plane(treasure, rng))
}

/// A `HalfPlane` whose edge passes through `treasure`, on a random axis and side.
fn half_plane(treasure: Cell, rng: &mut impl Rng) -> Clue {
    let (axis, value) = match rng.random_range(0..3) {
        0 => (Axis::Q, treasure.q),
        1 => (Axis::R, treasure.r),
        _ => (Axis::S, treasure.s()),
    };
    let bound = if rng.random() {
        Bound::AtLeast(value)
    } else {
        Bound::AtMost(value)
    };
    Clue::HalfPlane { axis, bound }
}

/// A `Nearer` between two of `landmarks`, drawn among the pairs whose distances from `treasure`
/// differ the least: the smaller the difference, the closer to the Treasure the sea is cut.
///
/// Returns `None` when all the landmarks are equally far from the Treasure, or there are fewer than
/// two.
fn nearer(landmarks: &[Cell], treasure: Cell, rng: &mut impl Rng) -> Option<Clue> {
    let mut pairs = Vec::new();
    for &a in landmarks {
        for &b in landmarks {
            let (near, far) = (treasure.distance(a), treasure.distance(b));
            if near < far {
                pairs.push((far - near, a, b));
            }
        }
    }
    let smallest = pairs.iter().map(|(difference, _, _)| *difference).min()?;
    pairs.retain(|(difference, _, _)| *difference == smallest);
    pairs.choose(rng).map(|&(_, a, b)| Clue::Nearer { a, b })
}

/// One Clue per Island (main §2.3 step 8): the Clue at position `i` belongs to `IslandId(i)`.
///
/// Returns exactly `number_of_islands` Clues, each true of `treasure` and tight (see [`build_clue`]),
/// and all different: a Ship keeps its Clues in a set, so two equal ones would count as one. The same
/// `rng` state always gives the same Clues. They may still leave more than one cell: [`check_clues`]
/// tells.
///
/// A repeated Clue is drawn again. The loop ends when `number_of_islands` is the number of Islands of
/// `map`: every landmark gives a `Within` and a `Beyond` of its own, and there are more landmarks than
/// Islands. With a larger number it could run out of Clues and never end.
pub(super) fn generate_clues(map: &impl Map, treasure: Cell, number_of_islands: u8, rng: &mut impl Rng) -> Vec<Clue> {
    let mut clues = Vec::new();
    let landmarks = landmark(map);
    while clues.len() < number_of_islands as usize {
        let clue = build_clue(&landmarks, treasure, rng);
        if !clues.contains(&clue) {
            clues.push(clue);
        }
    }
    clues
}
