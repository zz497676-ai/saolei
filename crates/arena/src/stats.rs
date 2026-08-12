//! Combat attributes, and how they combine.
//!
//! ## Units
//!
//! Every field is an integer. Percentages are **per-mille** (‰): 250 means 25%.
//! Rates that would otherwise round to nothing are stored per-mille as well —
//! `hp_regen_milli_per_tick` of 1200 is 1.2 hp per tick — because a `1 hp/tick`
//! floor would make regeneration wildly too strong at 20 ticks per second.
//!
//! Distances are micro-units ([`crate::geometry::UU`]); durations are ticks.
//!
//! ## Aggregation order
//!
//! Base stats come from the hero definition scaled to level, then flat item
//! bonuses add, then buffs apply. Buffs of the same id never multiply — they
//! merge by [`crate::buff::StackPolicy`] first and contribute once, which is what
//! stops ten slows from stacking a hero's movement speed down to zero.

use serde::{Deserialize, Serialize};

/// A full attribute block. Used both for "what this unit currently has" and, in
/// [`StatBlock`] form, for "what this item grants".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub max_hp: i32,
    pub max_mana: i32,
    /// Per-mille hp per tick.
    pub hp_regen_milli_per_tick: i32,
    /// Per-mille mana per tick.
    pub mana_regen_milli_per_tick: i32,
    pub attack_damage: i32,
    pub ability_power: i32,
    pub armor: i32,
    pub magic_resist: i32,
    /// Added to a base of 1000 before dividing the base attack interval.
    pub attack_speed_bonus_permille: i32,
    /// Micro-units per tick.
    pub move_speed: i32,
    /// Micro-units.
    pub attack_range: i32,
    pub crit_chance_permille: i32,
    /// Extra damage on a crit, over and above the base hit.
    pub crit_bonus_permille: i32,
    pub cdr_permille: i32,
    pub lifesteal_permille: i32,
    /// Flat resistance ignored, applied per [`crate::formulas::PenOrder`].
    pub flat_pen: i32,
    /// Fraction of resistance ignored, applied per [`crate::formulas::PenOrder`].
    pub percent_pen_permille: i32,
}

impl Stats {
    pub const ZERO: Self = Self {
        max_hp: 0,
        max_mana: 0,
        hp_regen_milli_per_tick: 0,
        mana_regen_milli_per_tick: 0,
        attack_damage: 0,
        ability_power: 0,
        armor: 0,
        magic_resist: 0,
        attack_speed_bonus_permille: 0,
        move_speed: 0,
        attack_range: 0,
        crit_chance_permille: 0,
        crit_bonus_permille: 0,
        cdr_permille: 0,
        lifesteal_permille: 0,
        flat_pen: 0,
        percent_pen_permille: 0,
    };

    /// Field-wise saturating addition.
    ///
    /// Saturating rather than wrapping because a modded content pack can push
    /// these into the billions, and in a debug build a plain `+` would panic on
    /// overflow — turning a balance mistake into a crash. See `ARCH.md` 7.6.
    #[must_use]
    pub const fn add(self, other: Self) -> Self {
        Self {
            max_hp: self.max_hp.saturating_add(other.max_hp),
            max_mana: self.max_mana.saturating_add(other.max_mana),
            hp_regen_milli_per_tick: self
                .hp_regen_milli_per_tick
                .saturating_add(other.hp_regen_milli_per_tick),
            mana_regen_milli_per_tick: self
                .mana_regen_milli_per_tick
                .saturating_add(other.mana_regen_milli_per_tick),
            attack_damage: self.attack_damage.saturating_add(other.attack_damage),
            ability_power: self.ability_power.saturating_add(other.ability_power),
            armor: self.armor.saturating_add(other.armor),
            magic_resist: self.magic_resist.saturating_add(other.magic_resist),
            attack_speed_bonus_permille: self
                .attack_speed_bonus_permille
                .saturating_add(other.attack_speed_bonus_permille),
            move_speed: self.move_speed.saturating_add(other.move_speed),
            attack_range: self.attack_range.saturating_add(other.attack_range),
            crit_chance_permille: self
                .crit_chance_permille
                .saturating_add(other.crit_chance_permille),
            crit_bonus_permille: self.crit_bonus_permille.saturating_add(other.crit_bonus_permille),
            cdr_permille: self.cdr_permille.saturating_add(other.cdr_permille),
            lifesteal_permille: self.lifesteal_permille.saturating_add(other.lifesteal_permille),
            flat_pen: self.flat_pen.saturating_add(other.flat_pen),
            percent_pen_permille: self
                .percent_pen_permille
                .saturating_add(other.percent_pen_permille),
        }
    }

    /// Clamps the fields that must not go negative or exceed their natural cap.
    ///
    /// A slow can drive `move_speed` below zero and a stack of CDR can exceed
    /// 100%; both must be pinned before they reach the simulation, or a unit ends
    /// up walking backwards or casting on a negative cooldown.
    ///
    /// TODO(Phase 2): implement. Floors: `max_hp >= 1`, `move_speed >= 0`,
    /// `attack_range >= 0`, all regen `>= 0`. Caps: `cdr_permille` at
    /// [`MAX_CDR_PERMILLE`], `percent_pen_permille` and `crit_chance_permille` at
    /// 1000. Leave `armor` and `magic_resist` alone — negative resistance is a
    /// legitimate state that shred effects produce.
    #[must_use]
    pub fn sanitized(self) -> Self {
        todo!("Phase 2: floor and cap the fields that must not run out of range")
    }
}

/// Per-level growth, applied by [`crate::formulas::Formulas::stat_at_level`].
///
/// Separate from [`Stats`] so a hero definition cannot accidentally give a growth
/// value to something that does not grow (attack range, crit chance).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Growth {
    pub max_hp: i32,
    pub max_mana: i32,
    pub hp_regen_milli_per_tick: i32,
    pub mana_regen_milli_per_tick: i32,
    pub attack_damage: i32,
    pub ability_power: i32,
    pub armor: i32,
    pub magic_resist: i32,
    pub attack_speed_bonus_permille: i32,
}

/// The highest level a hero can reach.
pub const MAX_LEVEL: u8 = 15;

/// Cooldown reduction is capped so a cast cannot become instant.
pub const MAX_CDR_PERMILLE: i32 = 400;

/// Upper bounds the content layer enforces at load time.
///
/// Saturating arithmetic alone is not enough: a pack that sets 50 000 attack
/// damage would silently saturate somewhere deep in the damage pipeline and
/// produce nonsense. Rejecting it at the boundary, naming the offending id, is
/// the only version of this that a content author can act on.
pub mod limits {
    pub const MAX_HP: i32 = 1_000_000;
    pub const MAX_MANA: i32 = 1_000_000;
    pub const MAX_ATTACK_DAMAGE: i32 = 100_000;
    pub const MAX_ABILITY_POWER: i32 = 100_000;
    pub const MAX_RESIST: i32 = 10_000;
    /// Micro-units per tick. 5 tiles per tick is already absurd.
    pub const MAX_MOVE_SPEED: i32 = 5_000_000;
    /// Micro-units.
    pub const MAX_ATTACK_RANGE: i32 = 40_000_000;
    /// Applies to any per-mille ratio in a skill or item.
    pub const MAX_RATIO_PERMILLE: i32 = 100_000;
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_the_additive_identity() {
        let stats = Stats { max_hp: 500, attack_damage: 60, ..Stats::ZERO };
        assert_eq!(stats.add(Stats::ZERO), stats);
    }

    #[test]
    fn addition_is_field_wise() {
        let a = Stats { max_hp: 100, attack_damage: 10, ..Stats::ZERO };
        let b = Stats { max_hp: 50, armor: 7, ..Stats::ZERO };
        let sum = a.add(b);
        assert_eq!(sum.max_hp, 150);
        assert_eq!(sum.attack_damage, 10);
        assert_eq!(sum.armor, 7);
    }

    /// The reason `add` saturates instead of using `+`: in a debug build — which
    /// is what `cargo test` produces — plain addition panics on overflow, so a
    /// modded pack would crash the process instead of producing a bad number.
    #[test]
    fn addition_saturates_instead_of_overflowing() {
        let a = Stats { max_hp: i32::MAX, ..Stats::ZERO };
        let b = Stats { max_hp: 1000, ..Stats::ZERO };
        assert_eq!(a.add(b).max_hp, i32::MAX);
    }

    #[test]
    #[ignore = "Phase 2: implement Stats::sanitized"]
    fn sanitize_floors_movement_at_zero() {
        // A hard slow must stop a unit, never reverse it.
        let slowed = Stats { move_speed: -50_000, ..Stats::ZERO };
        assert_eq!(slowed.sanitized().move_speed, 0);
    }

    #[test]
    #[ignore = "Phase 2: implement Stats::sanitized"]
    fn sanitize_caps_cooldown_reduction() {
        let stacked = Stats { cdr_permille: 900, ..Stats::ZERO };
        assert_eq!(stacked.sanitized().cdr_permille, MAX_CDR_PERMILLE);
    }

    #[test]
    #[ignore = "Phase 2: implement Stats::sanitized"]
    fn sanitize_keeps_at_least_one_hit_point() {
        let drained = Stats { max_hp: 0, ..Stats::ZERO };
        assert_eq!(drained.sanitized().max_hp, 1);
    }

    #[test]
    #[ignore = "Phase 2: implement Stats::sanitized"]
    fn sanitize_permits_negative_resistance() {
        // Armor shred legitimately drives resistance below zero; clamping it
        // would silently cancel a whole category of effect.
        let shredded = Stats { armor: -30, ..Stats::ZERO };
        assert_eq!(shredded.sanitized().armor, -30);
    }
}
