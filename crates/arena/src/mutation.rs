//! State changes, and the write phase that applies them.
//!
//! ## Why a tick is read, then compute, then write
//!
//! The slot table means `&mut units[a]` and `&mut units[b]` cannot coexist, and
//! combat needs exactly that: `A` damages `B`, `B` reflects onto `A`, `A` heals
//! from lifesteal. `split_at_mut` handles `a != b` but **panics when `a == b`** —
//! which is precisely what self-healing, self-buffing and reflected damage do —
//! and this crate forbids both panicking and `unsafe`.
//!
//! So the tick is split. The read phase holds only `&World`, computes, and emits
//! [`Mutation`]s. The write phase drains them and applies each with a single
//! `get_mut`. Beyond satisfying the borrow checker, this buys:
//!
//! - `a == b` works with no special case;
//! - resolution order equals emission order equals `alive` order, so determinism
//!   is structural rather than incidental;
//! - two units killing each other in one tick has an obvious meaning (both die);
//! - damage arithmetic becomes a pure function that a test can call without
//!   building a `World`.
//!
//! ## There is no `Mutation::Kill`
//!
//! A 5 hp minion struck in the same tick by a hero and a tower produces two
//! `Damage` mutations. If "killed" were something a producer could emit, the
//! bounty and the kill event would fire twice.
//!
//! Guarding the write with `if target.is_alive()` would work, and would have to
//! be remembered at every future call site. Instead death is **not expressible**
//! as a mutation. The write phase discards damage aimed at an already-dead unit,
//! and detects the single `hp > 0` → `hp <= 0` transition; bounty, experience,
//! streak and [`crate::event::MatchEvent::UnitKilled`] all hang off that transition.
//! The second
//! hit becomes a no-op because there is no state left for it to change.
//!
//! ## The write phase owns the spatial invariants
//!
//! Every [`Mutation::Displace`] — dash, knockback, respawn, recall landing —
//! passes through one clamp. Clamping at each producer means finding all of them,
//! and then finding whichever one gets added next.

use crate::buff::Buff;
use crate::formulas::DamageSchool;
use crate::geometry::{Tick, Vec2};
use crate::unit::{Team, UnitId};
use crate::world::World;

/// One state change, queued during the read phase.
///
/// Deliberately small and closed: everything the simulation can do to a unit
/// appears in this enum, so the write phase is the only place mutation happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mutation {
    /// Reduce health. Shields absorb first. Discarded if the target is dead.
    Damage { target: UnitId, amount: i32, source: UnitId, school: DamageSchool },
    /// Restore health, capped at maximum.
    Heal { target: UnitId, amount: i32, source: UnitId },
    /// Grant absorption.
    Shield { target: UnitId, amount: i32, expires_at: Tick },
    /// Apply a buff, merging by its stacking policy. Hard CC also interrupts any
    /// channel in progress, in this same phase.
    ApplyBuff { target: UnitId, buff: Box<Buff> },
    /// Move a unit. Always clamped to the arena.
    Displace { target: UnitId, to: Vec2 },
    /// Spend or award mana.
    Mana { target: UnitId, amount: i32 },
    /// Adjust a team's gold.
    Gold { team: Team, amount: i32 },
    /// Award experience to one unit.
    Experience { target: UnitId, amount: i32 },
}

impl Mutation {
    /// The unit this mutation acts on, where there is one.
    #[must_use]
    pub const fn target(&self) -> Option<UnitId> {
        match self {
            Self::Damage { target, .. }
            | Self::Heal { target, .. }
            | Self::Shield { target, .. }
            | Self::ApplyBuff { target, .. }
            | Self::Displace { target, .. }
            | Self::Mana { target, .. }
            | Self::Experience { target, .. } => Some(*target),
            Self::Gold { .. } => None,
        }
    }
}

/// Drains and applies the queued mutations. The write phase.
///
/// TODO(Phase 2): implement. Take the buffer out of `world` (`std::mem::take`)
/// so the borrow checker allows mutating units while iterating, apply each in
/// order, then return the emptied buffer to `world.mutations` for reuse.
///
/// Per variant:
///
/// - **`Damage`** — discard entirely if the target is already dead. Otherwise
///   subtract from `shield` first, then `hp`; set `last_damaged_tick`; interrupt
///   any channel. If health crossed from positive to non-positive, call
///   [`resolve_death`] exactly once.
/// - **`Heal`** — no effect on the dead; cap at `max_hp`.
/// - **`Shield`** — take the larger of the existing and incoming shield rather
///   than summing, so shields cannot be stacked indefinitely.
/// - **`ApplyBuff`** — route through [`crate::buff::merge_buff`], never a bare
///   `push`. If [`crate::buff::Buff::is_hard_cc`], clear the target's channel in
///   this same phase.
/// - **`Displace`** — clamp through [`crate::geometry::Bounds::clamp_point`] with
///   the unit's radius, then push out of any structure it would end up inside.
///   Structures themselves never move.
/// - **`Mana`** — clamp to `[0, max_mana]`.
/// - **`Gold`** — [`World::add_gold`].
/// - **`Experience`** — no effect on the dead; level up while the threshold is
///   met, emitting [`crate::event::MatchEvent::LevelUp`] per level.
pub fn apply_mutations(world: &mut World) {
    let _ = world;
    todo!("Phase 2: drain and apply the mutation buffer, in order")
}

/// Handles the one-time transition into death.
///
/// Called from the write phase, and only from the `hp > 0` → `hp <= 0` crossing,
/// so everything here happens exactly once per death by construction.
///
/// TODO(Phase 2): implement.
/// - Set `life` to `Dead`, with a respawn tick for heroes and `None` otherwise.
/// - Clear orders, attack target, channel and shield. Buffs are dropped too.
/// - Award the killer: gold via [`crate::economy`], a kill, a streak increment.
/// - Award nearby enemy heroes experience — filtering on
///   [`crate::unit::Unit::is_alive`], **not** on `alive` membership, because a
///   hero that died earlier in this very write phase is still listed there.
/// - Increment the victim's `deaths` and reset its streak.
/// - Emit [`crate::event::MatchEvent::UnitKilled`], and if the victim was a
///   nexus, set [`crate::world::Outcome::Winner`].
pub fn resolve_death(world: &mut World, victim: UnitId, killer: UnitId) {
    let _ = (world, victim, killer);
    todo!("Phase 2: single-shot death resolution: rewards, state, events")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_scoped_mutation_reports_its_target() {
        let mutations = [
            Mutation::Damage {
                target: UnitId(3),
                amount: 10,
                source: UnitId(1),
                school: DamageSchool::Physical,
            },
            Mutation::Heal { target: UnitId(3), amount: 10, source: UnitId(1) },
            Mutation::Shield { target: UnitId(3), amount: 10, expires_at: 40 },
            Mutation::Displace { target: UnitId(3), to: Vec2::ZERO },
            Mutation::Mana { target: UnitId(3), amount: -20 },
            Mutation::Experience { target: UnitId(3), amount: 50 },
        ];
        for mutation in &mutations {
            assert_eq!(mutation.target(), Some(UnitId(3)), "{mutation:?}");
        }
    }

    #[test]
    fn team_gold_has_no_unit_target() {
        assert_eq!(Mutation::Gold { team: Team::Blue, amount: 100 }.target(), None);
    }

    /// The enum is the enforcement mechanism for single-shot death. If a `Kill`
    /// variant ever appears, this test is the place that explains why it must not.
    #[test]
    fn there_is_no_way_to_express_a_kill_as_a_mutation() {
        // Exhaustive match: adding a variant breaks compilation here, which is
        // the intended prompt to re-read the module docs before adding `Kill`.
        let mutation = Mutation::Damage {
            target: UnitId(0),
            amount: 1,
            source: UnitId(1),
            school: DamageSchool::True,
        };
        let described = match mutation {
            Mutation::Damage { .. } => "damage",
            Mutation::Heal { .. } => "heal",
            Mutation::Shield { .. } => "shield",
            Mutation::ApplyBuff { .. } => "buff",
            Mutation::Displace { .. } => "displace",
            Mutation::Mana { .. } => "mana",
            Mutation::Gold { .. } => "gold",
            Mutation::Experience { .. } => "experience",
        };
        assert_eq!(described, "damage");
    }
}
