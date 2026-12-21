//! Step 2 of main §2.3: refuse [`Params`] that no seed can turn into a sea.
//!
//! Cleaned up with AI (Claude Opus 5.5) from the student's code: doc comments and tests.

use common::conformance::{GenErrItem, GenError};
use common::shared::Params;

/// Largest `archipelago_radius` a sea can have: the largest `R` with `3R(R+1)+1 <= u32::MAX`.
///
/// It is the limit [`DefaultMap::try_new`](common::geometry::DefaultMap::try_new) enforces when it
/// counts the cells, lower than the `i32::MAX / 2` cap of protocol §2.6.
const MAX_RADIUS: u32 = 37_836;

/// What [`check_params`] returns for a radius above [`MAX_RADIUS`], PROTOCOL: no `GenError` variant exists for
/// a sea too large to build.
const TOO_LARGE: Result<(), GenError> = Err(GenError::CantPlace {
    item: GenErrItem::Island,
});

/// Refuse the parameters that make generation impossible whatever the seed (main §2.3 step 2).
///
/// A pure check: the same [`Params`] give the same answer for every seed, so it runs once, before
/// any attempt.
///
/// # Errors
///
/// - [`GenError::VisionRangeTooHigh`] when `archipelago_radius <= vision_range`.
/// - [`GenError::CantPlace`] with [`GenErrItem::Island`] when `archipelago_radius > MAX_RADIUS`: no
///   `GenError` variant exists for a sea too large to build (protocol §2.6 caps the radius without
///   naming one).
///
/// # Not checked
///
/// - `bombard_range > vision_range`: main §5.5 forbids it, but the conformance suite generates such
///   `Params` and expects generation to go on, so it is left to whoever configures the game.
/// - `island_count == 0`: step 9 reports it as [`GenError::Unsolvable`].
/// - `cliff_count` and `rock_count`: steps 3–5 report a crowded sea as [`GenError::CantPlace`].
/// - `hull_strength`, `round_cap`, `round_deadline_ms`, `bombard_damage`: generation does not use
///   them, and main §10.2 sets no bounds on them.
pub(crate) fn check_params(params: &Params) -> Result<(), GenError> {
    if params.archipelago_radius <= params.vision_range {
        return Err(GenError::VisionRangeTooHigh);
    }

    // PROTOCOL: There is not an appropriate GenError variant
    if params.archipelago_radius > MAX_RADIUS {
        return TOO_LARGE;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MAX_RADIUS, check_params};
    use common::conformance::{GenErrItem, GenError};
    use common::geometry::{Cell, DefaultMap, MapError, Terrain};
    use common::shared::Params;

    // PROTOCOL: There is not an appropriate GenError variant
    const TOO_LARGE: Result<(), GenError> = Err(GenError::CantPlace {
        item: GenErrItem::Island,
    });

    /// Default `Params` with the given radius and vision range.
    fn with(radius: u32, vision: u32) -> Params {
        Params::default()
            .with_archipelago_radius(radius)
            .with_vision_range(vision)
    }

    #[test]
    fn refuses_radius_not_above_vision() {
        for (radius, vision) in [(0, 0), (0, 1), (1, 1), (5, 5), (5, 9)] {
            assert_eq!(
                check_params(&with(radius, vision)),
                Err(GenError::VisionRangeTooHigh),
                "radius {radius}, vision {vision}"
            );
        }
    }

    #[test]
    fn accepts_radius_above_vision() {
        for params in [with(2, 1), Params::default(), with(MAX_RADIUS, MAX_RADIUS - 1)] {
            assert_eq!(check_params(&params), Ok(()), "{params:?}");
        }
    }

    #[test]
    fn refuses_radius_above_max() {
        for radius in [MAX_RADIUS + 1, u32::MAX] {
            assert_eq!(check_params(&with(radius, 1)), TOO_LARGE, "radius {radius}");
        }
    }

    #[test]
    fn vision_check_comes_first() {
        assert_eq!(
            check_params(&with(u32::MAX, u32::MAX)),
            Err(GenError::VisionRangeTooHigh)
        );
    }

    #[test]
    fn max_radius_matches_default_map() {
        // No cells are passed, so nothing is allocated: only the radius check can tell the two apart.
        let no_cells = || std::iter::empty::<(Cell, Terrain)>();
        assert_eq!(
            DefaultMap::try_new(MAX_RADIUS + 1, no_cells()).err(),
            Some(MapError::ErrRadius)
        );
        assert_eq!(
            DefaultMap::try_new(MAX_RADIUS, no_cells()).err(),
            Some(MapError::ErrNumCell)
        );
    }

    #[test]
    fn leaves_other_params_unchecked() {
        let base = with(12, 6);
        let cases = [
            base.with_bombard_range(7),
            base.with_island_count(0),
            base.with_cliff_count(u16::MAX).with_rock_count(u16::MAX),
            base.with_hull_strength(0).with_round_cap(0).with_round_deadline_ms(0),
        ];
        for params in cases {
            assert_eq!(check_params(&params), Ok(()), "{params:?}");
        }
    }
}
