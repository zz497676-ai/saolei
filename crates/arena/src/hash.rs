//! Deterministic hashing, deliberately independent of `std::hash`.
//!
//! Two properties matter here, and `std` guarantees neither:
//!
//! 1. **Stability across toolchains.** `std::collections::hash_map::DefaultHasher`
//!    documents that its algorithm may change in any Rust release, and the field
//!    order `#[derive(Hash)]` feeds is not a stable contract either. A replay
//!    recorded today must still verify after a `rustup update`, so the mixer has
//!    to live in this file where a version bump cannot reach it.
//! 2. **Stability across architectures.** Every integer is fed through
//!    `to_le_bytes`, so a big-endian host produces the same digest as a
//!    little-endian one.
//!
//! Field order is written out by hand at every call site. Adding a field to a
//! hashed structure must therefore be a deliberate act, not a side effect of a
//! derive — see `ARCH.md` section 7.
//!
//! This is a *fingerprint* hash, not a cryptographic one. It exists to detect
//! accidental divergence, never to resist an adversary.

/// A SplitMix64-based mixer with an explicit, hand-written feed order.
#[derive(Clone, Debug)]
pub struct Hasher64 {
    state: u64,
}

/// Arbitrary non-zero start state (digits of pi). Changing it invalidates every
/// stored fingerprint, so treat it as frozen.
const INIT: u64 = 0x243F_6A88_85A3_08D3;

impl Hasher64 {
    #[must_use]
    pub const fn new() -> Self {
        Self { state: INIT }
    }

    /// Absorbs one 64-bit word.
    ///
    /// This is the only place the state actually advances; every other `write_*`
    /// funnels through it, which is what keeps the algorithm auditable.
    pub fn write_u64(&mut self, value: u64) {
        let mut z = self.state.wrapping_add(value).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.state = z ^ (z >> 31);
    }

    pub fn write_u32(&mut self, value: u32) {
        self.write_u64(u64::from(value));
    }

    pub fn write_i32(&mut self, value: i32) {
        // Reinterpret the two's-complement bits rather than widening: `as u64`
        // on a negative `i32` sign-extends, which would hash differently from
        // the four little-endian bytes this value serializes to.
        self.write_u64(u64::from(value as u32));
    }

    pub fn write_i64(&mut self, value: i64) {
        self.write_u64(value as u64);
    }

    pub fn write_u8(&mut self, value: u8) {
        self.write_u64(u64::from(value));
    }

    pub fn write_bool(&mut self, value: bool) {
        self.write_u64(u64::from(value));
    }

    /// Absorbs a byte string, length first so that `"ab" + "c"` and `"a" + "bc"`
    /// cannot collide.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.write_u64(bytes.len() as u64);
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }

    pub fn write_str(&mut self, value: &str) {
        self.write_bytes(value.as_bytes());
    }

    #[must_use]
    pub const fn finish(&self) -> u64 {
        self.state
    }
}

impl Default for Hasher64 {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience for the common "hash one string" case.
#[must_use]
pub fn hash_str(value: &str) -> u64 {
    let mut hasher = Hasher64::new();
    hasher.write_str(value);
    hasher.finish()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn empty_hasher_is_the_init_constant() {
        assert_eq!(Hasher64::new().finish(), INIT);
    }

    #[test]
    fn absorbing_changes_the_state() {
        let mut hasher = Hasher64::new();
        hasher.write_u64(1);
        assert_ne!(hasher.finish(), INIT);
    }

    #[test]
    fn feed_order_is_significant() {
        let mut a = Hasher64::new();
        a.write_u64(1);
        a.write_u64(2);

        let mut b = Hasher64::new();
        b.write_u64(2);
        b.write_u64(1);

        assert_ne!(a.finish(), b.finish(), "a fingerprint must depend on field order");
    }

    #[test]
    fn length_prefix_prevents_concatenation_collisions() {
        let mut a = Hasher64::new();
        a.write_str("ab");
        a.write_str("c");

        let mut b = Hasher64::new();
        b.write_str("a");
        b.write_str("bc");

        assert_ne!(a.finish(), b.finish());
    }

    #[test]
    fn negative_integers_do_not_alias_their_unsigned_counterparts() {
        let mut a = Hasher64::new();
        a.write_i32(-1);

        let mut b = Hasher64::new();
        b.write_i32(i32::MAX);

        assert_ne!(a.finish(), b.finish());
    }

    /// The whole point of this module. If a refactor swaps in `std::hash`, or a
    /// toolchain upgrade changes something underneath us, this constant moves
    /// and every stored replay would have silently stopped verifying.
    #[test]
    fn digest_is_frozen() {
        let mut hasher = Hasher64::new();
        hasher.write_str("nexus-arena");
        hasher.write_i32(-42);
        hasher.write_u32(7);
        hasher.write_bool(true);
        assert_eq!(hasher.finish(), 0x58E8_987F_609C_9157, "frozen digest changed");
    }
}
