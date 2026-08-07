//! A tiny deterministic PRNG.
//!
//! Deliberately *not* the `rand` crate: `nexus-core` stays dependency-light,
//! and — more importantly — reproducibility matters here. A seed must produce
//! the identical board on every platform and every toolchain version so that
//! unit tests, MCP `new_game(seed)` replays and TUI bug reports all agree.
//! `rand`'s generators are explicitly allowed to change output across major
//! versions; SplitMix64 is a fixed, specified algorithm.
//!
//! `nexus-solver` reuses this type for Monte Carlo sampling.

/// SplitMix64. Small, fast, and good enough for shuffling a minesweeper board.
#[derive(Clone, Debug)]
pub struct Rng64 {
    state: u64,
}

impl Rng64 {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Current internal state, so a session can be snapshotted and resumed.
    #[must_use]
    pub const fn state(&self) -> u64 {
        self.state
    }

    /// Advances the generator and returns the next 64 bits.
    ///
    /// Reference implementation:
    /// ```text
    /// state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    /// let mut z = state;
    /// z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    /// z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    /// z ^ (z >> 31)
    /// ```
    ///
    /// TODO(Phase 2): implement exactly as above — the constants are part of
    /// the algorithm, do not improvise.
    pub fn next_u64(&mut self) -> u64 {
        todo!("Phase 2: SplitMix64 step")
    }

    /// Uniform integer in `[0, n)`. Returns 0 when `n == 0`.
    ///
    /// Must use rejection sampling (or Lemire's method), *not* `next_u64() % n`,
    /// which biases low values and would skew mine placement.
    ///
    /// TODO(Phase 2): implement.
    pub fn below(&mut self, n: u64) -> u64 {
        let _ = n;
        todo!("Phase 2: unbiased bounded integer")
    }

    /// Uniform `f64` in `[0, 1)`. Used by the Monte Carlo sampler.
    ///
    /// TODO(Phase 2): implement via the top 53 bits of [`Rng64::next_u64`].
    pub fn next_f64(&mut self) -> f64 {
        todo!("Phase 2: [0,1) double")
    }

    /// In-place Fisher-Yates shuffle.
    ///
    /// TODO(Phase 2): implement, iterating downward and swapping with
    /// `below(i + 1)`.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let _ = slice;
        todo!("Phase 2: Fisher-Yates")
    }

    /// Picks `k` distinct indices from `0..n` without allocating a full permutation.
    ///
    /// Used for mine placement over the candidate set. TODO(Phase 2): implement
    /// (partial Fisher-Yates over an index buffer is fine).
    pub fn sample_indices(&mut self, n: usize, k: usize) -> Vec<usize> {
        let _ = (n, k);
        todo!("Phase 2: sample k distinct indices from 0..n")
    }
}

impl Default for Rng64 {
    fn default() -> Self {
        Self::new(0x2545_F491_4F6C_DD1D)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Phase 2: implement Rng64::next_u64"]
    fn same_seed_yields_same_stream() {
        let mut a = Rng64::new(42);
        let mut b = Rng64::new(42);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::next_u64"]
    fn different_seeds_diverge() {
        let mut a = Rng64::new(1);
        let mut b = Rng64::new(2);
        assert_ne!(
            (0..8).map(|_| a.next_u64()).collect::<Vec<_>>(),
            (0..8).map(|_| b.next_u64()).collect::<Vec<_>>()
        );
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::next_u64"]
    fn matches_reference_splitmix64_vectors() {
        // Canonical SplitMix64 output for seed 0.
        let mut rng = Rng64::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::below"]
    fn below_stays_in_range_and_is_roughly_uniform() {
        let mut rng = Rng64::new(7);
        let mut buckets = [0usize; 6];
        for _ in 0..60_000 {
            let v = rng.below(6);
            assert!(v < 6);
            buckets[v as usize] += 1;
        }
        for count in buckets {
            assert!((8_000..12_000).contains(&count), "bucket skew: {buckets:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::below"]
    fn below_zero_is_zero() {
        assert_eq!(Rng64::new(3).below(0), 0);
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::next_f64"]
    fn next_f64_is_a_unit_interval() {
        let mut rng = Rng64::new(9);
        for _ in 0..10_000 {
            let v = rng.next_f64();
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::shuffle"]
    fn shuffle_is_a_permutation() {
        let mut rng = Rng64::new(11);
        let mut data: Vec<u32> = (0..100).collect();
        rng.shuffle(&mut data);
        let mut sorted = data.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..100).collect::<Vec<_>>());
        assert_ne!(data, sorted, "a 100-element shuffle should not be the identity");
    }

    #[test]
    #[ignore = "Phase 2: implement Rng64::sample_indices"]
    fn sample_indices_are_distinct_and_in_range() {
        let mut rng = Rng64::new(13);
        let picked = rng.sample_indices(80, 10);
        assert_eq!(picked.len(), 10);
        let mut sorted = picked.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 10, "indices must be distinct");
        assert!(picked.iter().all(|&i| i < 80));
    }
}
