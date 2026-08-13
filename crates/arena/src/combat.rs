//! Targeting, hit resolution and damage assembly — the read/compute half.
//!
//! Nothing here mutates. Every function takes `&World` and returns
//! [`Mutation`]s, which [`crate::mutation::apply_mutations`] applies later in the
//! tick. That is what allows `A` to damage `B` while `B` reflects onto `A`, and
//! what makes damage arithmetic testable without constructing a world.
//!
//! ## A projectile hits the nearest thing on its path
//!
//! `World::alive()` is ordered by `UnitId`, and `UnitId` has nothing to do with
//! position. "Return the first intersecting unit found" therefore hits whichever
//! candidate happens to have the lowest id — so a bolt fired down a lane can pass
//! straight through the minion in front to strike one three tiles behind it.
//! [`first_unit_along`] collects every intersection and orders them by projection
//! along the path.
//!
//! ## Targets are sticky
//!
//! Retargeting every tick is not just noisy, it is paralysing: a unit that
//! reconsiders mid-windup never finishes a swing. A unit keeps its target until
//! that target dies, leaves range, or the unit is interrupted. Combined with a
//! tie-breaker that does not vary over time (see [`crate::rng::tie_key`]), two
//! perfectly symmetric candidates cannot make a tower oscillate.

use crate::formulas::Formulas;
use crate::geometry::Vec2;
use crate::hero::SkillDef;
use crate::mutation::Mutation;
use crate::unit::{UnitId, UnitKind};
use crate::world::World;

/// How desirable a target is. Higher wins; ties break with
/// [`crate::rng::tie_key`].
///
/// The ordering is what stops a bot farming minions while a tower falls behind
/// it, and what makes a wave push rather than mill about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TargetPriority {
    /// Not a legal target at all.
    Invalid,
    Minion,
    Jungle,
    Hero,
    /// Killable structures outrank heroes: winning is pushing.
    Tower,
    Nexus,
}

/// Ranks a candidate for an attacker.
///
/// TODO(Phase 2): implement.
/// - Dead, same-team or out-of-range candidates are [`TargetPriority::Invalid`].
/// - Minions and jungle camps low, heroes above them, structures highest.
/// - A minion low enough to be killed by one hit outranks a healthy one, so
///   last-hitting works.
#[must_use]
pub fn target_priority(world: &World, attacker: UnitId, candidate: UnitId) -> TargetPriority {
    let _ = (world, attacker, candidate);
    todo!("Phase 2: rank a candidate target")
}

/// Picks the best target in range, or `None`.
///
/// TODO(Phase 2): implement.
/// - Iterate `world.alive()` — ascending ids, so the scan is deterministic.
/// - Score with [`target_priority`], skipping `Invalid`.
/// - Break ties with [`crate::rng::tie_key`] keyed on `(world.seed, attacker,
///   candidate)`; **never** on the tick, which would make the choice flip every
///   tick and reset the attack windup forever.
/// - Keep the existing `attack_target` when it is still valid and no candidate
///   strictly outranks it — the stickiness described in the module docs.
#[must_use]
pub fn select_target(world: &World, attacker: UnitId) -> Option<UnitId> {
    let _ = (world, attacker);
    todo!("Phase 2: priority scan with stable tie-breaking and target stickiness")
}

/// Towers punish whoever attacks a hero inside their range.
///
/// TODO(Phase 2): implement, and note the two checks that must happen **at the
/// moment damage lands**, not when it was fired:
/// - `attacker.is_alive()` — a projectile can outlive the hero who fired it, and
///   a tower that retargets onto a corpse wastes its shots on nothing;
/// - the attacker is *still* inside the tower's range — they may have fired from
///   outside and walked away, or fired and retreated while the bolt flew.
///
/// If either fails, damage still resolves normally; only the aggro switch is
/// skipped. Emits [`crate::event::MatchEvent::TowerAggroChanged`] when it fires.
#[must_use]
pub fn tower_aggro_switch(world: &World, tower: UnitId, attacker: UnitId) -> bool {
    let _ = (world, tower, attacker);
    todo!("Phase 2: re-check liveness and range at the moment damage lands")
}

/// The first unit a projectile crosses between `from` and `to`.
///
/// TODO(Phase 2): implement.
/// - Collect every living, hostile unit whose hitbox the segment passes within
///   `width + radius` of, via [`crate::geometry::point_segment_dist_sq`].
/// - Sort by [`crate::geometry::projection_along`], with `UnitId` as the
///   secondary key so exact ties stay deterministic.
/// - Return the first.
///
/// Testing against the swept segment rather than the endpoint is also what stops
/// a fast projectile tunnelling past a target between two ticks.
#[must_use]
pub fn first_unit_along(
    world: &World,
    shooter: UnitId,
    from: Vec2,
    to: Vec2,
    width: i32,
) -> Option<UnitId> {
    let _ = (world, shooter, from, to, width);
    todo!("Phase 2: nearest-by-projection intersection, not first-by-id")
}

/// Everything a shape hits, as ids.
///
/// TODO(Phase 2): implement per [`crate::hero::SkillShape`], using the exact
/// integer tests in [`crate::geometry`] — `within` for circles and range,
/// `in_cone` for cones (the segmented form: a cone wider than 180° reaches
/// behind the caster), and
/// [`first_unit_along`] for projectiles. Filter by the skill's
/// [`crate::hero::Targeting`]. Results come back in ascending id order.
#[must_use]
pub fn units_hit(world: &World, caster: UnitId, skill: &SkillDef, aim: Vec2) -> Vec<UnitId> {
    let _ = (world, caster, skill, aim);
    todo!("Phase 2: shape-driven hit test")
}

/// Turns one auto-attack into mutations.
///
/// TODO(Phase 2): implement.
/// - Roll the crit with `world.rng` — a stateful draw, ordered by the `alive`
///   scan, which is why that ordering is an invariant.
/// - Assemble raw damage from the attacker's stats, resolve it through
///   `formulas`, and emit [`Mutation::Damage`].
/// - Emit a [`Mutation::Heal`] back to the attacker for lifesteal. `a == b` is
///   fine here, which is the whole point of the read/write split.
pub fn resolve_auto_attack(
    world: &mut World,
    attacker: UnitId,
    target: UnitId,
    formulas: &dyn Formulas,
    out: &mut Vec<Mutation>,
) {
    let _ = (world, attacker, target, formulas, out);
    todo!("Phase 2: auto-attack damage, crit roll, lifesteal")
}

/// Turns one skill cast into mutations.
///
/// TODO(Phase 2): implement. Apply each [`crate::hero::SkillEffect`] in order to
/// every unit from [`units_hit`], emitting the matching mutation. Emit
/// [`crate::event::MatchEvent::SkillCast`] on success and `SkillRejected` with
/// the appropriate [`crate::event::Rejection`] otherwise — cooldown, mana,
/// silence, and so on. Rejection is not an error.
pub fn resolve_skill(
    world: &mut World,
    caster: UnitId,
    slot: u8,
    aim: Vec2,
    formulas: &dyn Formulas,
    out: &mut Vec<Mutation>,
) {
    let _ = (world, caster, slot, aim, formulas, out);
    todo!("Phase 2: skill effects in order over every unit hit")
}

/// Convenience: is this kind of unit worth aggro from a tower?
#[must_use]
pub const fn draws_tower_aggro(kind: UnitKind) -> bool {
    matches!(kind, UnitKind::Hero)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::hero::SkillShape;

    #[test]
    fn structures_outrank_heroes_which_outrank_minions() {
        assert!(TargetPriority::Nexus > TargetPriority::Tower);
        assert!(TargetPriority::Tower > TargetPriority::Hero);
        assert!(TargetPriority::Hero > TargetPriority::Minion);
        assert!(TargetPriority::Minion > TargetPriority::Invalid);
    }

    #[test]
    fn only_heroes_provoke_towers() {
        assert!(draws_tower_aggro(UnitKind::Hero));
        assert!(!draws_tower_aggro(UnitKind::Minion));
        assert!(!draws_tower_aggro(UnitKind::SuperMinion));
    }

    #[test]
    fn shapes_report_the_reach_targeting_needs() {
        assert_eq!(SkillShape::Targeted { range: 4_000_000 }.reach(), 4_000_000);
    }
}
