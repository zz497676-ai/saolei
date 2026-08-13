//! Deterministic randomness, and the tie-breaker that deliberately avoids it.
//!
//! Two distinct tools live here, and picking the wrong one is a determinism bug:
//!
//! - [`Rng64`] is *stateful*. Every draw advances a shared stream, so a result
//!   depends on how many draws happened before it. That is fine at a handful of
//!   well-defined points (crit rolls, wave-spawn jitter, jungle respawn jitter)
//!   and poisonous everywhere else: adding one new draw upstream shifts every
//!   later value and silently invalidates every stored replay.
//! - [`tie_key`] is *stateless*. It answers "which of these equally good targets
//!   do I prefer?" as a pure function of `(seed, attacker, candidate)`, so it is
//!   immune to call order and can be used freely inside iteration.
//!
//! A note on what `tie_key` deliberately does **not** take: the current tick.
//! Mixing the tick in makes the ordering of two symmetric candidates flip from
//! one tick to the next, so a tower re-targets every tick, its attack windup
//! resets every tick, and it never actually fires. The spread-fire effect that
//! keeps a minion wave from focusing one target comes from `attacker` — each
//! attacker gets its own stable preference order — and never came from the tick.

/// SplitMix64. Small, fast, and fixed: unlike the `rand` crate's generators,
/// the algorithm is specified, so a seed produces the same stream on every
/// platform and every toolchain version. That is a precondition for replays.
#[derive(Clone, Debug)]
pub struct Rng64 {
    state: u64,
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// The SplitMix64 finalizer. Shared by [`Rng64::next_u64`] and [`tie_key`].
const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Rng64 {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Current internal state, so a match can be snapshotted and resumed.
    #[must_use]
    pub const fn state(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN);
        mix(self.state)
    }

    /// Uniform integer in `[0, n)`, or 0 when `n == 0`.
    ///
    /// Uses rejection sampling rather than `next_u64() % n`, which biases toward
    /// low values — a bias that would show up as skewed crit rates.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        // Largest multiple of `n` that fits in u64; draws at or above it are
        // rejected so the remaining range divides evenly.
        let limit = u64::MAX - (u64::MAX % n) - (n - 1);
        loop {
            let value = self.next_u64();
            if value <= limit {
                return value % n;
            }
        }
    }

    /// Rolls a per-mille probability: `chance_permille` out of 1000.
    pub fn chance_permille(&mut self, chance_permille: i32) -> bool {
        if chance_permille <= 0 {
            return false;
        }
        if chance_permille >= 1000 {
            return true;
        }
        self.below(1000) < chance_permille as u64
    }

    /// Uniform integer in `[low, high]`, inclusive. Returns `low` if `high < low`.
    pub fn range_i32(&mut self, low: i32, high: i32) -> i32 {
        if high <= low {
            return low;
        }
        let span = i64::from(high) - i64::from(low) + 1;
        low + (self.below(span as u64) as i64) as i32
    }
}

impl Default for Rng64 {
    fn default() -> Self {
        Self::new(0x2545_F491_4F6C_DD1D)
    }
}

/// Stateless tie-breaker for "several candidates are equally good".
///
/// Deterministic, order-independent, and constant over time for a given
/// `(attacker, candidate)` pair — see the module docs for why the tick is
/// deliberately absent. Lower key wins, by convention.
#[must_use]
pub fn tie_key(seed: u64, attacker: u32, candidate: u32) -> u64 {
    let mixed = seed
        .wrapping_add(u64::from(attacker).wrapping_mul(GOLDEN))
        .wrapping_add(u64::from(candidate).wrapping_mul(0xD1B5_4A32_D192_ED03));
    mix(mixed)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_yields_same_stream() {
        let mut a = Rng64::new(42);
        let mut b = Rng64::new(42);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn matches_reference_splitmix64_vectors() {
        // Canonical SplitMix64 output for seed 0.
        let mut rng = Rng64::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn below_stays_in_range_and_is_roughly_uniform() {
        let mut rng = Rng64::new(7);
        let mut buckets = [0usize; 6];
        for _ in 0..60_000 {
            let value = rng.below(6);
            assert!(value < 6);
            if let Some(slot) = buckets.get_mut(value as usize) {
                *slot += 1;
            }
        }
        for count in buckets {
            assert!((8_000..12_000).contains(&count), "bucket skew: {buckets:?}");
        }
    }

    #[test]
    fn below_zero_is_zero() {
        assert_eq!(Rng64::new(3).below(0), 0);
    }

    #[test]
    fn chance_permille_saturates_at_both_ends() {
        let mut rng = Rng64::new(11);
        assert!(!rng.chance_permille(0));
        assert!(!rng.chance_permille(-5));
        assert!(rng.chance_permille(1000));
        assert!(rng.chance_permille(4000));
    }

    #[test]
    fn range_i32_is_inclusive_and_handles_degenerate_spans() {
        let mut rng = Rng64::new(13);
        for _ in 0..1_000 {
            let value = rng.range_i32(-3, 3);
            assert!((-3..=3).contains(&value));
        }
        assert_eq!(rng.range_i32(5, 5), 5);
        assert_eq!(rng.range_i32(5, 1), 5);
    }

    #[test]
    fn tie_key_is_stable_over_time() {
        // The property the tick would have destroyed: asked twice, same answer.
        let first = tie_key(0xABCD, 3, 9);
        let second = tie_key(0xABCD, 3, 9);
        assert_eq!(first, second);
    }

    #[test]
    fn tie_key_orders_candidates_consistently_for_one_attacker() {
        let seed = 0x1234_5678;
        let a_first = tie_key(seed, 1, 10) < tie_key(seed, 1, 11);
        for _ in 0..100 {
            assert_eq!(a_first, tie_key(seed, 1, 10) < tie_key(seed, 1, 11));
        }
    }

    #[test]
    fn different_attackers_disagree_somewhere() {
        // This is what spreads a minion wave across targets instead of letting
        // every minion focus the same one.
        let seed = 0x5EED;
        let disagreement = (0..64u32).any(|attacker| {
            let prefers_ten = tie_key(seed, attacker, 10) < tie_key(seed, attacker, 11);
            let baseline = tie_key(seed, 0, 10) < tie_key(seed, 0, 11);
            prefers_ten != baseline
        });
        assert!(disagreement, "every attacker ranked the same pair identically");
    }
}
