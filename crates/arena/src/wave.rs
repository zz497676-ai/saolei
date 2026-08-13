//! Minion waves: spawning, walking the lane, and not firing in lockstep.
//!
//! ## Phase offsets
//!
//! Minions in a wave spawn on the same tick with identical stats. Left alone,
//! they reach attack range together, swing together, and delete an enemy minion
//! in a single frame — the whole wave resolving in bursts instead of trading.
//! Each minion's first attack is therefore offset by a few ticks derived from its
//! `UnitId`: deterministic, needing no RNG draw, and enough to smear the volley.
//!
//! Target *selection* is spread the same way, by [`crate::rng::tie_key`] keyed on
//! the attacker — which is why that function takes an attacker at all.

use crate::geometry::Vec2;
use crate::rules::RuleSet;
use crate::unit::{Team, Unit, UnitId};
use crate::world::World;

/// Ticks a minion's opening attack is delayed, from its id.
///
/// Small and bounded: enough to break a synchronized volley, not enough to be
/// visible as a minion "hesitating".
#[must_use]
pub const fn attack_phase_offset(id: UnitId) -> u32 {
    // Cheap deterministic spread; the modulus sets the smear width in ticks.
    (id.0.wrapping_mul(2_654_435_761)) % 7
}

/// Spawns a wave if one is due this tick.
///
/// TODO(Phase 2): implement.
/// - Ask [`RuleSet::wave_due_at`]; do nothing if no wave is due.
/// - For each [`crate::rules::MinionDef`], spawn `count` minions per team at the
///   respective lane ends, with stats scaled by
///   [`RuleSet::minion_scale_permille`].
/// - Past `escalation.super_minion_after`, add one
///   [`crate::unit::UnitKind::SuperMinion`] per side carrying
///   `super_minion_bonus`, and emit
///   [`crate::event::MatchEvent::EscalationTriggered`] the first time.
/// - Give each minion `Order::FollowLane { waypoint: 0 }` and an
///   `attack_ready_at` offset by [`attack_phase_offset`].
/// - Bump `world.waves_spawned` and emit
///   [`crate::event::MatchEvent::WaveSpawned`].
pub fn spawn_due_wave(world: &mut World) {
    let _ = world;
    todo!("Phase 2: scheduled wave spawning with scaling and phase offsets")
}

/// Advances lane-following minions one tick.
///
/// TODO(Phase 2): implement.
/// - A minion with a valid target in range attacks instead of walking.
/// - Otherwise walk toward the current waypoint via
///   [`crate::unit::Unit::step_toward_target`], advancing `waypoint` on arrival.
/// - At the last waypoint, walk at the enemy nexus.
/// - Respect the team's lane direction — Red walks the polyline backwards, so one
///   stored lane serves both sides and the map cannot drift out of symmetry.
pub fn advance_minions(world: &mut World) {
    let _ = world;
    todo!("Phase 2: lane following with waypoint advancement")
}

/// Builds one minion. Used by [`spawn_due_wave`] and by tests.
///
/// TODO(Phase 2): implement — apply `scale_permille` to every stat, set radius,
/// vision, team and spawn position.
#[must_use]
pub fn build_minion(
    rules: &RuleSet,
    def: &crate::rules::MinionDef,
    team: Team,
    spawn_at: Vec2,
    scale_permille: i32,
) -> Unit {
    let _ = (rules, def, team, spawn_at, scale_permille);
    todo!("Phase 2: construct a scaled minion")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn phase_offsets_are_bounded() {
        for id in 0..500u32 {
            assert!(attack_phase_offset(UnitId(id)) < 7);
        }
    }

    #[test]
    fn phase_offsets_are_deterministic() {
        assert_eq!(attack_phase_offset(UnitId(42)), attack_phase_offset(UnitId(42)));
    }

    /// The point of the offset: consecutive ids, which is how a wave spawns, must
    /// not all land on the same value.
    #[test]
    fn consecutive_ids_do_not_share_one_offset() {
        let offsets: Vec<u32> = (10..18).map(|id| attack_phase_offset(UnitId(id))).collect();
        let first = offsets.first().copied().expect("non-empty");
        assert!(
            offsets.iter().any(|&offset| offset != first),
            "a whole wave would fire in lockstep: {offsets:?}"
        );
    }
}
