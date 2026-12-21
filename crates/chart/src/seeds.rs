//! The random streams of a game, derived from its seed (main §2.3 step 1, §2.5, §10.1).
//!
//! Cleaned up with AI (Claude Opus 5.5) from the student's code: doc comments and tests.

use common::shared::Seed;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// The two independent streams derived from one game seed.
pub(crate) struct Streams {
    /// Generator for every random choice of generation. It never leaves the Chart: a retry of
    /// main §2.3 ("advance the seed") keeps drawing from it.
    pub(crate) generation: StdRng,
    /// Seed of the wind, the only seed that may leave the Chart (main §2.5). Retries never change it.
    pub(crate) weather: Seed,
}

/// Derive the generation stream and the weather seed from `game_seed`.
///
/// Both come from two draws of a [`StdRng`] seeded with `game_seed`. Its output (`ChaCha12`) is
/// one-way, so the weather seed reveals neither the game seed nor the generation stream, and a Ship
/// cannot rerun generation from it. The same `game_seed` always gives the same streams with the same
/// `rand` version, which `Cargo.lock` pins. Never panics.
pub(crate) fn derive(game_seed: Seed) -> Streams {
    let mut base = StdRng::seed_from_u64(game_seed);
    let generation_seed = base.next_u64();
    let weather = base.next_u64();

    let generation = StdRng::seed_from_u64(generation_seed);

    Streams { generation, weather }
}

#[cfg(test)]
mod tests {
    use super::derive;
    use common::shared::Seed;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    use std::collections::BTreeSet;

    /// A fixed set of game seeds, the extremes included.
    fn seeds() -> impl Iterator<Item = Seed> {
        (0..1000).chain([u64::MAX])
    }

    #[test]
    fn same_seed_same_streams() {
        for seed in seeds() {
            let (mut first, mut second) = (derive(seed), derive(seed));
            assert_eq!(first.weather, second.weather, "seed {seed}");
            for _ in 0..16 {
                assert_eq!(first.generation.next_u64(), second.generation.next_u64(), "seed {seed}");
            }
        }
    }

    #[test]
    fn weather_is_not_game_seed() {
        for seed in seeds() {
            assert_ne!(derive(seed).weather, seed);
        }
    }

    #[test]
    fn weather_is_not_generation_output() {
        for seed in seeds() {
            let mut streams = derive(seed);
            assert_ne!(streams.weather, streams.generation.next_u64(), "seed {seed}");
        }
    }

    #[test]
    fn different_seeds_give_different_weather() {
        let weathers: BTreeSet<Seed> = seeds().map(|seed| derive(seed).weather).collect();
        assert_eq!(weathers.len(), seeds().count());
    }

    #[test]
    fn generation_is_not_seeded_by_weather() {
        // A Ship holding the weather seed must not be able to rebuild the generation stream (main §2.5).
        for seed in seeds() {
            let mut streams = derive(seed);
            let mut rebuilt = StdRng::seed_from_u64(streams.weather);
            assert_ne!(streams.generation.next_u64(), rebuilt.next_u64(), "seed {seed}");
        }
    }
}
