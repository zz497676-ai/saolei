//! Structured errors.
//!
//! Deliberately **not** called `EngineError` — that name belongs to `nexus-core`,
//! and the two products do not share a type system.
//!
//! Most rejected commands are *not* errors: walking into a wall, casting a skill
//! that misses, or attacking out of range are all legal moves with unproductive
//! outcomes, and the simulation reports them through [`crate::event::MatchEvent`].
//! An `ArenaError` means the caller asked for something incoherent — an unknown
//! unit, a skill slot that does not exist — or that a replay cannot be trusted.

use thiserror::Error;

use crate::geometry::Tick;
use crate::unit::UnitId;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ArenaError {
    #[error("no unit with id {0:?}")]
    UnknownUnit(UnitId),

    #[error("unit {unit:?} is dead and cannot act")]
    UnitIsDead { unit: UnitId },

    #[error("unit {unit:?} has no skill in slot {slot}")]
    UnknownSkillSlot { unit: UnitId, slot: u8 },

    #[error("no hero definition with id `{0}`")]
    UnknownHero(String),

    #[error("no item definition with id `{0}`")]
    UnknownItem(String),

    #[error("the match is already over")]
    MatchOver,

    #[error("the arena has no lane; a match needs at least one")]
    MissingLane,

    #[error("the arena has no nexus for team {team:?}; the match could never end")]
    MissingNexus { team: crate::unit::Team },

    /// A replay was recorded against a different simulation than the one asked to
    /// play it back. Refusing is the point: the alternative is a playback that
    /// diverges silently a few hundred ticks in, which is far harder to diagnose.
    #[error("replay fingerprint mismatch on {field}: recorded {expected:#x}, current {actual:#x}")]
    FingerprintMismatch { field: &'static str, expected: u64, actual: u64 },

    /// A replay's command log referenced a tick that had already passed.
    #[error("replay commands are out of order at tick {tick}")]
    ReplayOutOfOrder { tick: Tick },
}
