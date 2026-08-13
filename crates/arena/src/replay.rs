//! Recording and replaying a match.
//!
//! A replay is a seed, a fingerprint and a command log. It works because the
//! simulation is a pure function of those three things — no wall-clock reads, no
//! floats, no hash-map iteration, no unseeded randomness.
//!
//! ## The fingerprint has four fields, and needs all four
//!
//! Hashing the content pack alone leaves a hole. Someone running a hand-written
//! `impl Formulas` may not have touched `formulas.toml` at all, so two engines
//! that compute damage completely differently would advertise the same content
//! hash, accept each other's replays, and then diverge a few hundred ticks in —
//! as a wrong number rather than an error.
//!
//! So [`SimFingerprint`] also carries [`crate::formulas::Formulas::model_id`],
//! the tick length (every duration in the game is denominated in ticks, so
//! changing it changes everything) and an engine version for rule changes that
//! no hash could otherwise notice.
//!
//! ## The content hash covers the parsed pack, not the file
//!
//! Hashing file bytes makes the fingerprint depend on how the file is *written*
//! rather than what it *says*. A Windows checkout with `core.autocrlf` produces
//! different bytes for identical content and every cross-platform replay is
//! rejected. Reformatting, adding a comment, or reordering two keys does the
//! same. The content layer hashes the validated, canonically-ordered structure,
//! so the fingerprint tracks behaviour.
//!
//! ## Mismatches are refused, not warned about
//!
//! A replay that cannot be trusted is worse than no replay: it produces plausible
//! output that quietly stops matching reality. [`Replay::verify_against`] names
//! the field that differs and refuses.

use serde::{Deserialize, Serialize};

use crate::command::{Command, ShopCommand};
use crate::error::ArenaError;
use crate::geometry::Tick;
use crate::hash::Hasher64;

/// Bumped by hand when a rule change alters simulation behaviour without
/// changing any content or formula.
pub const ENGINE_VERSION: u32 = 1;

/// Everything that must match for a replay to be meaningful.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimFingerprint {
    /// Hash of the validated content pack.
    pub content_hash: u64,
    /// [`crate::formulas::Formulas::model_id`].
    pub formulas_id: u64,
    /// Milliseconds per tick.
    pub tick_ms: u32,
    pub engine_version: u32,
}

impl SimFingerprint {
    #[must_use]
    pub const fn new(content_hash: u64, formulas_id: u64, tick_ms: u32) -> Self {
        Self { content_hash, formulas_id, tick_ms, engine_version: ENGINE_VERSION }
    }

    /// Folds all four fields into one number, for display and logging.
    #[must_use]
    pub fn digest(&self) -> u64 {
        let mut hasher = Hasher64::new();
        hasher.write_u64(self.content_hash);
        hasher.write_u64(self.formulas_id);
        hasher.write_u32(self.tick_ms);
        hasher.write_u32(self.engine_version);
        hasher.finish()
    }

    /// Compares field by field, naming the first difference.
    ///
    /// # Errors
    /// [`ArenaError::FingerprintMismatch`] identifying the offending field.
    ///
    /// TODO(Phase 2): implement. Check in this order — `engine_version`,
    /// `tick_ms`, `content_hash`, `formulas_id` — so the most fundamental
    /// mismatch is the one reported.
    pub fn check(&self, other: &Self) -> Result<(), ArenaError> {
        let _ = other;
        todo!("Phase 2: field-by-field comparison naming the mismatch")
    }
}

/// One recorded input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedCommand {
    pub tick: Tick,
    pub command: Command,
}

/// One recorded shop action.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedShopCommand {
    pub tick: Tick,
    pub command: ShopCommand,
}

/// A recorded match.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub fingerprint: SimFingerprint,
    pub seed: u64,
    pub blue_hero: String,
    pub red_hero: String,
    /// Ascending by tick.
    pub commands: Vec<TimedCommand>,
    /// Ascending by tick.
    pub shop_commands: Vec<TimedShopCommand>,
    /// State hash at the final tick, for a cheap end-to-end equality check.
    pub final_state_hash: u64,
    pub final_tick: Tick,
}

impl Replay {
    #[must_use]
    pub fn new(fingerprint: SimFingerprint, seed: u64, blue_hero: &str, red_hero: &str) -> Self {
        Self {
            fingerprint,
            seed,
            blue_hero: blue_hero.to_owned(),
            red_hero: red_hero.to_owned(),
            commands: Vec::new(),
            shop_commands: Vec::new(),
            final_state_hash: 0,
            final_tick: 0,
        }
    }

    /// Appends a command.
    ///
    /// # Errors
    /// [`ArenaError::ReplayOutOfOrder`] if `tick` precedes the last recorded one.
    ///
    /// TODO(Phase 2): implement, rejecting out-of-order ticks at record time —
    /// far easier to diagnose than a playback that silently reorders inputs.
    pub fn record(&mut self, tick: Tick, command: Command) -> Result<(), ArenaError> {
        let _ = (tick, command);
        todo!("Phase 2: append, rejecting out-of-order ticks")
    }

    /// TODO(Phase 2): as [`Replay::record`], for shop actions.
    pub fn record_shop(&mut self, tick: Tick, command: ShopCommand) -> Result<(), ArenaError> {
        let _ = (tick, command);
        todo!("Phase 2: append a shop action")
    }

    /// Commands recorded for exactly this tick.
    ///
    /// TODO(Phase 2): implement — the log is sorted, so this can binary search
    /// rather than scan.
    #[must_use]
    pub fn commands_at(&self, tick: Tick) -> &[TimedCommand] {
        let _ = tick;
        todo!("Phase 2: slice the commands for one tick")
    }

    /// Refuses a replay recorded against a different simulation.
    ///
    /// # Errors
    /// [`ArenaError::FingerprintMismatch`].
    ///
    /// TODO(Phase 2): delegate to [`SimFingerprint::check`].
    pub fn verify_against(&self, current: &SimFingerprint) -> Result<(), ArenaError> {
        let _ = current;
        todo!("Phase 2: refuse a replay whose fingerprint differs")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::rules::TICK_MS;

    fn fingerprint() -> SimFingerprint {
        SimFingerprint::new(0xC0FFEE, 0xBEEF, TICK_MS)
    }

    #[test]
    fn a_fingerprint_carries_the_current_engine_version() {
        assert_eq!(fingerprint().engine_version, ENGINE_VERSION);
    }

    #[test]
    fn the_digest_depends_on_every_field() {
        let base = fingerprint();
        let mut different_content = base;
        different_content.content_hash ^= 1;
        let mut different_formulas = base;
        different_formulas.formulas_id ^= 1;
        let mut different_tick = base;
        different_tick.tick_ms += 1;

        assert_ne!(base.digest(), different_content.digest());
        assert_ne!(base.digest(), different_formulas.digest(), "formulas must reach the digest");
        assert_ne!(base.digest(), different_tick.digest());
    }

    /// The hole that hashing `formulas.toml` alone would leave: a hand-written
    /// `impl Formulas` changes behaviour without touching any file.
    #[test]
    #[ignore = "Phase 2: implement SimFingerprint::check"]
    fn a_different_formulas_model_is_refused() {
        let recorded = fingerprint();
        let current = SimFingerprint { formulas_id: 0xDEAD, ..recorded };
        let error = recorded.check(&current).expect_err("must refuse");
        assert!(
            matches!(error, ArenaError::FingerprintMismatch { field: "formulas_id", .. }),
            "got {error:?}"
        );
    }

    #[test]
    #[ignore = "Phase 2: implement SimFingerprint::check"]
    fn an_identical_fingerprint_verifies() {
        assert!(fingerprint().check(&fingerprint()).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement SimFingerprint::check"]
    fn a_changed_tick_length_is_refused() {
        let recorded = fingerprint();
        let current = SimFingerprint { tick_ms: TICK_MS * 2, ..recorded };
        assert!(recorded.check(&current).is_err());
    }

    #[test]
    #[ignore = "Phase 2: implement Replay::record"]
    fn recording_rejects_a_tick_that_goes_backwards() {
        let mut replay = Replay::new(fingerprint(), 7, "a", "b");
        replay.record(10, Command::Stop { actor: crate::unit::UnitId(0) }).expect("in order");
        let error = replay
            .record(5, Command::Stop { actor: crate::unit::UnitId(0) })
            .expect_err("out of order");
        assert!(matches!(error, ArenaError::ReplayOutOfOrder { tick: 5 }), "got {error:?}");
    }

    #[test]
    #[ignore = "Phase 2: implement Replay::commands_at"]
    fn commands_are_retrievable_by_tick() {
        let mut replay = Replay::new(fingerprint(), 7, "a", "b");
        let actor = crate::unit::UnitId(0);
        replay.record(10, Command::Stop { actor }).expect("in order");
        replay.record(10, Command::Recall { actor }).expect("in order");
        replay.record(11, Command::Stop { actor }).expect("in order");

        assert_eq!(replay.commands_at(10).len(), 2);
        assert_eq!(replay.commands_at(11).len(), 1);
        assert!(replay.commands_at(12).is_empty());
    }
}
