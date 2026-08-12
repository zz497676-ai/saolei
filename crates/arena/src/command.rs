//! Player and bot intent.
//!
//! ## Commands set persistent state; they are not queued events
//!
//! Issuing a move order **replaces** whatever the unit was doing. That is not an
//! optimization, it is what makes a terminal client possible at all: terminals
//! deliver key repeats at 30–50 Hz and — outside the kitty keyboard protocol —
//! never deliver a key *release*. "Hold W to walk" therefore cannot be built on
//! key events, and a client that turned each repeat into a queued command would
//! bury the simulation in a backlog it could never drain.
//!
//! So the client tracks intent, diffs it, and emits a command only when the
//! intent actually changes. [`crate::sim::Simulation::apply`] overwrites rather
//! than enqueues, which makes a duplicate command harmless.
//!
//! ## Rejected is not the same as erroneous
//!
//! Casting a skill that is on cooldown, or attacking out of range, is a legal
//! request with an unproductive result. Those produce a
//! [`crate::event::MatchEvent`] and no error. `ArenaError` is reserved for
//! incoherence — an unknown unit, a skill slot that does not exist.

use serde::{Deserialize, Serialize};

use crate::geometry::Vec2;
use crate::unit::UnitId;

/// How a skill is aimed.
///
/// Terminal clients default to [`AimHint::Facing`], which is what "smart cast"
/// means: the skill fires immediately along the hero's current heading, with no
/// aiming mode to enter and no movement to interrupt. Requiring a cursor to be
/// walked into place would cost a human ten-plus ticks per cast against a bot
/// that aims instantly — a gap no amount of skill closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "aim")]
pub enum AimHint {
    /// Fire along the caster's current facing.
    Facing,
    /// Fire along an explicit direction.
    Direction { direction: Vec2 },
    /// Fire at a point.
    Point { at: Vec2 },
    /// Fire at a unit. Ignored by shapes that do not take a target.
    Unit { target: UnitId },
    /// Let the engine pick the highest-priority enemy in range.
    Auto,
}

/// One instruction to one unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "command")]
pub enum Command {
    /// Walk toward a point, ignoring everything on the way.
    Move { actor: UnitId, destination: Vec2 },
    /// Walk toward a point, engaging what comes into range.
    AttackMove { actor: UnitId, destination: Vec2 },
    /// Chase and attack one unit.
    AttackUnit { actor: UnitId, target: UnitId },
    /// Cast a skill from a slot.
    CastSkill { actor: UnitId, slot: u8, aim: AimHint },
    /// Stop moving and stop attacking.
    Stop { actor: UnitId },
    /// Begin channelling a return to the fountain.
    Recall { actor: UnitId },
    /// Spend a skill point.
    LevelUpSkill { actor: UnitId, slot: u8 },
}

/// Purchases are separate from unit orders: they are team-economy actions, they
/// do not interrupt what a hero is doing, and they are only legal at the fountain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "shop")]
pub enum ShopCommand {
    Buy { actor: UnitId, item_id: String },
    Sell { actor: UnitId, slot: usize },
}

impl Command {
    #[must_use]
    pub const fn actor(&self) -> UnitId {
        match self {
            Self::Move { actor, .. }
            | Self::AttackMove { actor, .. }
            | Self::AttackUnit { actor, .. }
            | Self::CastSkill { actor, .. }
            | Self::Stop { actor }
            | Self::Recall { actor }
            | Self::LevelUpSkill { actor, .. } => *actor,
        }
    }

    /// Does issuing this command cancel a channel in progress?
    ///
    /// Movement and attacking do; levelling a skill does not, so a player can
    /// spend a point mid-recall.
    #[must_use]
    pub const fn interrupts_channel(&self) -> bool {
        matches!(
            self,
            Self::Move { .. }
                | Self::AttackMove { .. }
                | Self::AttackUnit { .. }
                | Self::CastSkill { .. }
                | Self::Stop { .. }
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn every_command_names_its_actor() {
        let commands = [
            Command::Move { actor: UnitId(2), destination: Vec2::ZERO },
            Command::AttackMove { actor: UnitId(2), destination: Vec2::ZERO },
            Command::AttackUnit { actor: UnitId(2), target: UnitId(5) },
            Command::CastSkill { actor: UnitId(2), slot: 1, aim: AimHint::Facing },
            Command::Stop { actor: UnitId(2) },
            Command::Recall { actor: UnitId(2) },
            Command::LevelUpSkill { actor: UnitId(2), slot: 1 },
        ];
        for command in &commands {
            assert_eq!(command.actor(), UnitId(2), "{command:?}");
        }
    }

    #[test]
    fn acting_breaks_a_channel_but_spending_a_skill_point_does_not() {
        assert!(Command::Move { actor: UnitId(0), destination: Vec2::ZERO }.interrupts_channel());
        assert!(Command::Stop { actor: UnitId(0) }.interrupts_channel());
        assert!(!Command::LevelUpSkill { actor: UnitId(0), slot: 1 }.interrupts_channel());
        assert!(!Command::Recall { actor: UnitId(0) }.interrupts_channel());
    }
}
