//! What happened this tick, for a client to narrate.
//!
//! Events are the simulation's outward-facing account of itself. A client never
//! decides whether a shot connected, whether a purchase was affordable or whether
//! a hero levelled up — it asks, acts, and reads back what the engine did. That
//! keeps every rule in one place, and keeps the terminal client from slowly
//! accumulating a second, divergent copy of the game logic.
//!
//! Events carry ids and numbers, never prose. Turning `UnitKilled` into a line of
//! text is presentation, and belongs to whoever is presenting.

use serde::{Deserialize, Serialize};

use crate::geometry::{Tick, Vec2};
use crate::unit::{Team, UnitId};

/// Why a cast or purchase did not happen.
///
/// A rejection is a normal outcome, not an error: the request was coherent, the
/// world just said no.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rejection {
    OnCooldown,
    NotEnoughMana,
    NotEnoughGold,
    OutOfRange,
    NoInventorySpace,
    Silenced,
    Stunned,
    Dead,
    /// Shops only serve heroes standing at their own fountain.
    NotAtFountain,
    SkillNotLearned,
    NoSkillPointsAvailable,
}

/// Something the simulation did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "event")]
pub enum MatchEvent {
    UnitSpawned {
        tick: Tick,
        unit: UnitId,
        team: Team,
    },
    /// A hero, minion, tower or nexus died. `killer` is whoever landed the blow.
    UnitKilled {
        tick: Tick,
        victim: UnitId,
        killer: UnitId,
        bounty: i32,
    },
    DamageDealt {
        tick: Tick,
        source: UnitId,
        target: UnitId,
        amount: i32,
        was_crit: bool,
    },
    HealApplied {
        tick: Tick,
        source: UnitId,
        target: UnitId,
        amount: i32,
    },
    SkillCast {
        tick: Tick,
        actor: UnitId,
        slot: u8,
    },
    SkillRejected {
        tick: Tick,
        actor: UnitId,
        slot: u8,
        reason: Rejection,
    },
    LevelUp {
        tick: Tick,
        unit: UnitId,
        level: u8,
    },
    ItemBought {
        tick: Tick,
        actor: UnitId,
        item_id: String,
        gold_spent: i32,
    },
    ItemSold {
        tick: Tick,
        actor: UnitId,
        item_id: String,
        gold_gained: i32,
    },
    ShopRejected {
        tick: Tick,
        actor: UnitId,
        reason: Rejection,
    },
    RecallStarted {
        tick: Tick,
        actor: UnitId,
        completes_at: Tick,
    },
    RecallCompleted {
        tick: Tick,
        actor: UnitId,
    },
    /// Damage or hard crowd control broke a channel.
    ChannelInterrupted {
        tick: Tick,
        actor: UnitId,
    },
    WaveSpawned {
        tick: Tick,
        wave: u32,
        count: usize,
    },
    /// A tower switched targets because a hero attacked inside its range.
    TowerAggroChanged {
        tick: Tick,
        tower: UnitId,
        target: Option<UnitId>,
    },
    HeroRespawned {
        tick: Tick,
        unit: UnitId,
        at: Vec2,
    },
    /// The late-game escalation rules kicked in.
    EscalationTriggered {
        tick: Tick,
        kind: EscalationKind,
    },
    MatchEnded {
        tick: Tick,
        winner: Option<Team>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EscalationKind {
    SuperMinions,
    TowerRegenStopped,
    NexusDecayStarted,
}

impl MatchEvent {
    /// When this happened.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        match self {
            Self::UnitSpawned { tick, .. }
            | Self::UnitKilled { tick, .. }
            | Self::DamageDealt { tick, .. }
            | Self::HealApplied { tick, .. }
            | Self::SkillCast { tick, .. }
            | Self::SkillRejected { tick, .. }
            | Self::LevelUp { tick, .. }
            | Self::ItemBought { tick, .. }
            | Self::ItemSold { tick, .. }
            | Self::ShopRejected { tick, .. }
            | Self::RecallStarted { tick, .. }
            | Self::RecallCompleted { tick, .. }
            | Self::ChannelInterrupted { tick, .. }
            | Self::WaveSpawned { tick, .. }
            | Self::TowerAggroChanged { tick, .. }
            | Self::HeroRespawned { tick, .. }
            | Self::EscalationTriggered { tick, .. }
            | Self::MatchEnded { tick, .. } => *tick,
        }
    }

    /// Worth putting in a scrolling combat log, as opposed to per-tick noise.
    ///
    /// Damage lands many times a second and would drown everything else; the
    /// client renders it on health bars instead.
    #[must_use]
    pub const fn is_noteworthy(&self) -> bool {
        !matches!(self, Self::DamageDealt { .. } | Self::HealApplied { .. })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn every_event_reports_its_tick() {
        let events = [
            MatchEvent::UnitSpawned { tick: 12, unit: UnitId(0), team: Team::Blue },
            MatchEvent::LevelUp { tick: 12, unit: UnitId(0), level: 2 },
            MatchEvent::MatchEnded { tick: 12, winner: Some(Team::Red) },
        ];
        for event in &events {
            assert_eq!(event.tick(), 12, "{event:?}");
        }
    }

    #[test]
    fn per_tick_damage_is_not_log_worthy() {
        let damage = MatchEvent::DamageDealt {
            tick: 1,
            source: UnitId(0),
            target: UnitId(1),
            amount: 40,
            was_crit: false,
        };
        assert!(!damage.is_noteworthy());
        assert!(MatchEvent::UnitKilled {
            tick: 1,
            victim: UnitId(1),
            killer: UnitId(0),
            bounty: 300
        }
        .is_noteworthy());
    }
}
