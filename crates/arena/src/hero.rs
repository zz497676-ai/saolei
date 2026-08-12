//! Hero and skill definitions — the shape a content pack fills in.
//!
//! Nothing here parses anything. `nexus-arena-content` turns TOML into these
//! types and validates them; by the time a `HeroDef` reaches the simulation every
//! id resolves and every number is in range.
//!
//! ## Skills are shape × effects
//!
//! A [`SkillShape`] decides *who* is hit; a list of [`SkillEffect`] decides *what
//! happens* to them, applied in order. Splitting it this way is what lets four
//! heroes with genuinely different feel come out of one data format: a dash that
//! damages on arrival is `Dash` plus `[Damage]`, a slowing cone is `Cone` plus
//! `[Damage, Slow]`, no Rust involved.

use serde::{Deserialize, Serialize};

use crate::buff::{BuffKind, StackPolicy};
use crate::formulas::DamageSpec;
use crate::geometry::Tick;
use crate::stats::{Growth, Stats};

/// Who a skill can hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Targeting {
    Enemies,
    Allies,
    /// The caster only.
    SelfOnly,
    Everyone,
}

/// The geometry of a skill's hit test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "shape")]
pub enum SkillShape {
    /// Affects the caster where they stand.
    SelfCast,
    /// Requires a specific unit within `range`. Cannot miss.
    Targeted { range: i32 },
    /// A travelling projectile. Hits the **nearest** unit along its path — see
    /// [`crate::combat`] on why "first found" is wrong.
    SkillShot { range: i32, width: i32, speed: i32 },
    /// Instant circle centred `range` away from the caster.
    Circle { range: i32, radius: i32 },
    /// Instant wedge. `cos_half_angle_permille` is `cos(half-angle) * 1000`, so a
    /// value below zero describes a cone wider than 180° — which
    /// [`crate::geometry::in_cone`] handles with a separate branch.
    Cone { range: i32, cos_half_angle_permille: i32 },
    /// Moves the caster up to `distance`, clamped to the arena during the write
    /// phase. Pair with effects to damage along the way.
    Dash { distance: i32 },
}

impl SkillShape {
    /// How far away this skill can reach, for range checks and bot decisions.
    #[must_use]
    pub const fn reach(self) -> i32 {
        match self {
            Self::SelfCast => 0,
            Self::Targeted { range }
            | Self::SkillShot { range, .. }
            | Self::Circle { range, .. }
            | Self::Cone { range, .. } => range,
            Self::Dash { distance } => distance,
        }
    }

    /// Does this shape need a direction rather than a unit?
    ///
    /// Drives the terminal client's smart-cast: directional skills fire along the
    /// hero's facing, targeted ones auto-select.
    #[must_use]
    pub const fn is_directional(self) -> bool {
        matches!(self, Self::SkillShot { .. } | Self::Cone { .. } | Self::Dash { .. })
    }
}

/// One thing a skill does. A skill applies its effects in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "effect")]
pub enum SkillEffect {
    Damage(DamageSpec),
    /// Restores health. Scales like damage, but is never mitigated.
    Heal(DamageSpec),
    /// Grants absorption for `duration`.
    Shield {
        amount: DamageSpec,
        duration: Tick,
    },
    /// Applies a buff or debuff.
    Apply {
        buff_id: String,
        kind: BuffKind,
        policy: StackPolicy,
        modifier: Stats,
        duration: Tick,
        /// Non-zero turns this into a damage- or heal-over-time effect.
        tick_amount: i32,
        tick_interval: Tick,
    },
    /// Pushes the target away from the caster.
    Knockback {
        distance: i32,
    },
    /// Moves the caster. Used by non-`Dash` shapes that still reposition.
    Reposition {
        distance: i32,
    },
}

/// One of a hero's four skills.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillDef {
    pub id: String,
    pub name: String,
    /// Slot 0 is the passive and is never cast; 1–3 are the actives.
    pub slot: u8,
    pub shape: SkillShape,
    pub targeting: Targeting,
    pub effects: Vec<SkillEffect>,
    pub base_cooldown: Tick,
    pub mana_cost: i32,
    /// Ticks between the cast command and the effect landing. Interruptible.
    pub cast_time: Tick,
    /// Non-zero makes this a channel, which hard CC interrupts.
    pub channel_time: Tick,
    /// Cooldown reduction per rank, in ticks.
    pub cooldown_per_rank: Tick,
}

impl SkillDef {
    /// Slot 0 is passive; it has no cast path at all.
    #[must_use]
    pub const fn is_passive(&self) -> bool {
        self.slot == 0
    }
}

/// Everything that defines a playable hero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroDef {
    pub id: String,
    pub name: String,
    /// Free-text role label, for display only. The simulation reads nothing from it.
    pub role: String,
    pub base_stats: Stats,
    pub growth: Growth,
    /// Ticks between auto-attacks before attack speed applies.
    pub base_attack_interval: Tick,
    /// Non-zero makes auto-attacks projectiles rather than instant hits.
    pub attack_projectile_speed: i32,
    pub radius: i32,
    pub vision_range: i32,
    pub skills: Vec<SkillDef>,
    /// Item ids the bot buys, in order. Also the shop's default ordering.
    pub recommended_build: Vec<String>,
}

impl HeroDef {
    /// The skill in a given slot, if the hero has one.
    ///
    /// TODO(Phase 2): implement by searching `skills` for a matching `slot`.
    #[must_use]
    pub fn skill_in_slot(&self, slot: u8) -> Option<&SkillDef> {
        let _ = slot;
        todo!("Phase 2: look up a skill by slot")
    }

    /// Base stats scaled to `level` through the active formulas.
    ///
    /// TODO(Phase 2): implement by applying
    /// [`crate::formulas::Formulas::stat_at_level`] to every field that has a
    /// matching entry in [`Growth`]. Fields absent from `Growth` (attack range,
    /// crit, penetration) are copied unchanged.
    #[must_use]
    pub fn stats_at_level(&self, formulas: &dyn crate::formulas::Formulas, level: u8) -> Stats {
        let _ = (formulas, level);
        todo!("Phase 2: scale base stats to level via Formulas::stat_at_level")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn reach_reports_the_usable_distance_of_every_shape() {
        assert_eq!(SkillShape::SelfCast.reach(), 0);
        assert_eq!(SkillShape::Targeted { range: 5000 }.reach(), 5000);
        assert_eq!(SkillShape::Dash { distance: 3000 }.reach(), 3000);
        assert_eq!(SkillShape::Cone { range: 4000, cos_half_angle_permille: 500 }.reach(), 4000);
    }

    #[test]
    fn directional_shapes_are_the_ones_smart_cast_must_aim() {
        assert!(SkillShape::SkillShot { range: 1, width: 1, speed: 1 }.is_directional());
        assert!(SkillShape::Cone { range: 1, cos_half_angle_permille: 0 }.is_directional());
        assert!(SkillShape::Dash { distance: 1 }.is_directional());
        assert!(!SkillShape::Targeted { range: 1 }.is_directional());
        assert!(!SkillShape::SelfCast.is_directional());
    }

    #[test]
    fn slot_zero_is_the_passive() {
        assert!(skill(0).is_passive());
        assert!(!skill(1).is_passive());
    }

    #[test]
    #[ignore = "Phase 2: implement HeroDef::skill_in_slot"]
    fn skills_are_found_by_slot() {
        let hero = hero();
        assert_eq!(hero.skill_in_slot(1).map(|s| s.slot), Some(1));
        assert_eq!(hero.skill_in_slot(9).map(|s| s.slot), None);
    }

    fn skill(slot: u8) -> SkillDef {
        SkillDef {
            id: format!("skill_{slot}"),
            name: String::new(),
            slot,
            shape: SkillShape::SelfCast,
            targeting: Targeting::Enemies,
            effects: Vec::new(),
            base_cooldown: 100,
            mana_cost: 0,
            cast_time: 0,
            channel_time: 0,
            cooldown_per_rank: 0,
        }
    }

    fn hero() -> HeroDef {
        HeroDef {
            id: "test".into(),
            name: "Test".into(),
            role: "fighter".into(),
            base_stats: Stats::ZERO,
            growth: Growth::default(),
            base_attack_interval: 20,
            attack_projectile_speed: 0,
            radius: 300_000,
            vision_range: 8_000_000,
            skills: vec![skill(0), skill(1), skill(2), skill(3)],
            recommended_build: Vec::new(),
        }
    }
}
