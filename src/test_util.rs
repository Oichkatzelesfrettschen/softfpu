// Shorthands for the crate's tests.

use crate::{Precision, Rounding};
use proptest::test_runner::{Config, RngSeed};

// Default model-test seed. PROPTEST_RNG_SEED can override it.
// A fixed seed makes failed or slow runs reproducible.
const SEED: u64 = 1;

// Builds a model-test configuration with `cases` cases and SEED.
// PROPTEST_CASES and PROPTEST_RNG_SEED override those defaults.
pub(crate) fn model_config(cases: u32) -> Config {
    let default = Config::default();
    let rng_seed = match default.rng_seed {
        RngSeed::Random => RngSeed::Fixed(SEED),
        seed => seed,
    };
    Config {
        cases: if std::env::var_os("PROPTEST_CASES").is_some() {
            default.cases
        } else {
            cases
        },
        failure_persistence: None,
        rng_seed,
        ..default
    }
}

pub(crate) const ROUNDINGS: [Rounding; 4] = [
    Rounding::Nearest,
    Rounding::Down,
    Rounding::Up,
    Rounding::TowardZero,
];
pub(crate) const PRECISIONS: [Precision; 3] =
    [Precision::Single, Precision::Double, Precision::Extended];

pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

// Returns a significand pattern with bit 63 set. The pattern is random, or it
// has runs of zeros or ones around the places a rounding reads.
pub(crate) fn pattern(rng: &mut Rng) -> u64 {
    let x = rng.next();
    let k = rng.next() % 64;
    let bits = match rng.next() % 6 {
        0 => u64::MAX,
        1 => 0,
        2 => x >> k << k,
        3 => x | ((1 << k) - 1),
        4 => (x >> k << k) | 1 << (k.max(1) - 1),
        _ => x,
    };
    bits | 1 << 63
}
