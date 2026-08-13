//! The numbers layer: every formula the simulation uses, behind one swappable trait.
//!
//! ## Two levels of customization, and why both are needed
//!
//! **Data decides what an effect scales off.** [`DamageSpec`] carries a
//! coefficient for each scaling source — attack damage, ability power, the
//! target's maximum health, the target's missing health. A content pack can
//! therefore express "8% of the target's maximum health as magic damage" without
//! anyone touching Rust. If those coefficients did not exist, `combat.rs` would
//! have to special-case percent-health damage, and swapping `formulas.toml` could
//! never reach it.
//!
//! **Code decides how mitigation works.** [`Formulas`] owns the pipeline:
//! penetration, resistance, crits, cooldowns, level curves. A pack picks a model
//! by name via [`ConfigurableFormulas`]; anyone needing something the enum cannot
//! express writes their own `impl` and passes it to the simulation.
//!
//! Those are genuinely different axes. A `mitigate(raw, armor)` signature — the
//! obvious first draft — collapses them and can express neither penetration nor
//! percent-health scaling.
//!
//! ## Everything widens
//!
//! Intermediate products run in `i64`; results narrow back to `i32` by saturating
//! at the very end. A modded pack with five-figure attack damage overflows an
//! `i32` mid-pipeline, and in a debug build — which is what `cargo test` builds —
//! that is a panic, not a wrong number.
//!
//! ## `model_id` is part of the replay contract
//!
//! A replay records which formulas produced it. Hashing `formulas.toml` is not
//! enough: someone running a hand-written `impl Formulas` may not have touched
//! the TOML at all, and two behaviourally different engines would then claim the
//! same fingerprint. [`Formulas::model_id`] closes that hole — see
//! [`crate::replay::SimFingerprint`].

use std::fmt::Debug;

use serde::{Deserialize, Serialize};

use crate::stats::MAX_CDR_PERMILLE;

/// Which resistance a damage instance is checked against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageSchool {
    /// Mitigated by armor.
    Physical,
    /// Mitigated by magic resist.
    Magic,
    /// Ignores resistance entirely.
    True,
}

/// What an effect scales off. Pure data — authored in TOML, never in Rust.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DamageSpec {
    pub school: DamageSchoolOrDefault,
    /// Damage before any scaling.
    pub flat: i32,
    /// Per-mille of the attacker's attack damage.
    pub ad_permille: i32,
    /// Per-mille of the attacker's ability power.
    pub ap_permille: i32,
    /// Per-mille of the target's maximum health.
    pub target_max_hp_permille: i32,
    /// Per-mille of the health the target is currently missing.
    pub target_missing_hp_permille: i32,
    /// Per-mille of the attacker's own maximum health.
    pub attacker_max_hp_permille: i32,
}

/// `DamageSpec` needs a `Default`, and `DamageSchool` has no natural one, so the
/// defaulting is made explicit rather than silently picking physical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageSchoolOrDefault {
    #[default]
    Physical,
    Magic,
    True,
}

impl From<DamageSchoolOrDefault> for DamageSchool {
    fn from(value: DamageSchoolOrDefault) -> Self {
        match value {
            DamageSchoolOrDefault::Physical => Self::Physical,
            DamageSchoolOrDefault::Magic => Self::Magic,
            DamageSchoolOrDefault::True => Self::True,
        }
    }
}

/// Everything the mitigation pipeline needs to know about one damage instance.
///
/// `raw` arrives already assembled from a [`DamageSpec`] and the attacker's
/// stats; this struct is about what happens to it on the way in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageInput {
    pub raw: i32,
    pub school: DamageSchool,
    pub flat_pen: i32,
    pub percent_pen_permille: i32,
    pub defender_resist: i32,
    pub defender_max_hp: i32,
    pub defender_current_hp: i32,
    pub is_crit: bool,
    pub crit_bonus_permille: i32,
}

/// The whole numbers layer, swappable wholesale.
///
/// Object-safe on purpose — no generic methods, no lifetime parameters — so the
/// simulation can hold an `Arc<dyn Formulas>` and a caller can substitute their
/// own. `Send + Sync` so that `Arc` can cross threads.
///
/// **Every** damage, cooldown and growth calculation in the crate must route
/// through this trait. An open-coded formula anywhere else is a bug: it would be
/// silently immune to `formulas.toml`.
pub trait Formulas: Debug + Send + Sync {
    /// Fingerprint of this model, folded into [`crate::replay::SimFingerprint`].
    ///
    /// Implementors writing their own formulas must return a constant of their
    /// own choosing, and must change it whenever they change the arithmetic —
    /// otherwise old replays will claim to be valid and then diverge.
    fn model_id(&self) -> u64;

    /// Applies penetration, resistance and crit; returns final damage.
    fn resolve_damage(&self, input: &DamageInput) -> i32;

    /// Ticks between auto-attacks.
    fn attack_interval(&self, base_ticks: i32, attack_speed_bonus_permille: i32) -> i32;

    /// Ticks a skill is unavailable after casting.
    fn cooldown(&self, base_ticks: i32, cdr_permille: i32) -> i32;

    /// A base stat scaled to a level. Level 1 must return `base` unchanged.
    fn stat_at_level(&self, base: i32, growth: i32, level: u8) -> i32;

    /// Cumulative experience needed to reach `level`. Level 1 must be 0.
    fn xp_for_level(&self, level: u8) -> i32;

    /// Gold awarded for killing a hero of this level and streak.
    fn kill_bounty(&self, victim_level: u8, victim_streak: u8) -> i32;
}

/// How resistance converts into damage reduction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "model")]
pub enum ArmorModel {
    /// `damage * 100 / (100 + resist)`. Diminishing returns, never reaches zero.
    /// The genre default.
    Multiplicative,
    /// `max(damage - resist, damage * floor_permille / 1000)`. Flat reduction with
    /// a floor so high resistance cannot make a unit immune.
    Subtractive { floor_permille: i32 },
    /// `damage * scale / (scale + resist)` — multiplicative with a tunable knee.
    Logistic { scale: i32 },
}

/// Whether percent penetration applies before or after flat penetration.
///
/// Not cosmetic: against 100 armor with 30% and 20 flat penetration, percent-first
/// leaves 50 and flat-first leaves 56.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PenOrder {
    PercentFirst,
    FlatFirst,
}

/// How a critical strike scales.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "model")]
pub enum CritModel {
    /// Fixed multiplier plus any bonus: `damage * (base + bonus) / 1000`.
    Multiplier { base_permille: i32 },
    /// Crits add a fraction of the target's missing health instead of multiplying.
    MissingHealth { permille: i32 },
}

/// How cooldown reduction applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "model")]
pub enum CdrModel {
    /// `base * (1000 - cdr) / 1000`, capped at [`MAX_CDR_PERMILLE`].
    Linear,
    /// `base * 1000 / (1000 + cdr)`. Uncapped but with diminishing returns.
    Hyperbolic,
}

/// How base stats grow with level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "model")]
pub enum GrowthModel {
    /// `base + growth * (level - 1)`.
    Linear,
    /// `base + growth * (level - 1) * (level + 6) / 20` — accelerating, so late
    /// levels are worth more than early ones.
    Accelerating,
}

/// The data-driven [`Formulas`] implementation, configured from `formulas.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigurableFormulas {
    pub armor: ArmorModel,
    pub pen_order: PenOrder,
    pub crit: CritModel,
    pub cdr: CdrModel,
    pub growth: GrowthModel,
    /// Cumulative experience for level 2; later levels scale from it.
    pub xp_base: i32,
    pub xp_growth_permille: i32,
    pub bounty_base: i32,
    pub bounty_per_level: i32,
    pub bounty_per_streak: i32,
    /// Set by the content layer to the hash of `formulas.toml`, so that editing
    /// the file changes the replay fingerprint.
    pub model_id: u64,
}

impl Default for ConfigurableFormulas {
    fn default() -> Self {
        Self {
            armor: ArmorModel::Multiplicative,
            pen_order: PenOrder::PercentFirst,
            crit: CritModel::Multiplier { base_permille: 1750 },
            cdr: CdrModel::Linear,
            growth: GrowthModel::Linear,
            xp_base: 280,
            xp_growth_permille: 1180,
            bounty_base: 300,
            bounty_per_level: 20,
            bounty_per_streak: 45,
            model_id: 0,
        }
    }
}

impl ConfigurableFormulas {
    /// Resistance remaining after penetration, in the configured order.
    ///
    /// TODO(Phase 2): implement both orders per [`PenOrder`]. Percent penetration
    /// multiplies by `(1000 - percent) / 1000`; flat subtracts. Resistance may end
    /// up negative — that is legitimate — but penetration must never *increase* it,
    /// so flat penetration floors its own contribution at zero.
    #[must_use]
    pub fn effective_resist(&self, resist: i32, flat_pen: i32, percent_pen_permille: i32) -> i32 {
        let _ = (resist, flat_pen, percent_pen_permille);
        todo!("Phase 2: apply penetration in the configured order")
    }
}

impl Formulas for ConfigurableFormulas {
    fn model_id(&self) -> u64 {
        self.model_id
    }

    /// TODO(Phase 2): implement the pipeline, entirely in `i64`:
    /// 1. `DamageSchool::True` skips straight to step 4.
    /// 2. Penetration via [`ConfigurableFormulas::effective_resist`].
    /// 3. Mitigation per [`ArmorModel`].
    /// 4. Crit per [`CritModel`], only when `is_crit`.
    /// 5. Saturate into `i32`, floored at 0 — a damage instance never heals.
    fn resolve_damage(&self, input: &DamageInput) -> i32 {
        let _ = input;
        todo!("Phase 2: penetration, mitigation, crit, saturate")
    }

    /// TODO(Phase 2): `base_ticks * 1000 / (1000 + bonus)`, floored at 1 — a zero
    /// interval would let a unit attack an unbounded number of times per tick.
    fn attack_interval(&self, base_ticks: i32, attack_speed_bonus_permille: i32) -> i32 {
        let _ = (base_ticks, attack_speed_bonus_permille);
        todo!("Phase 2: attack interval from attack speed, floored at 1 tick")
    }

    /// TODO(Phase 2): implement per [`CdrModel`], clamping linear CDR to
    /// [`MAX_CDR_PERMILLE`] and flooring the result at 1 tick.
    fn cooldown(&self, base_ticks: i32, cdr_permille: i32) -> i32 {
        let _ = (base_ticks, cdr_permille, MAX_CDR_PERMILLE);
        todo!("Phase 2: cooldown from CDR, capped and floored")
    }

    /// TODO(Phase 2): implement per [`GrowthModel`]. Level 1 returns `base`.
    fn stat_at_level(&self, base: i32, growth: i32, level: u8) -> i32 {
        let _ = (base, growth, level);
        todo!("Phase 2: level curve")
    }

    /// TODO(Phase 2): cumulative experience. Level 1 is 0; each subsequent level
    /// costs `xp_base` scaled by `xp_growth_permille` compounded per level.
    fn xp_for_level(&self, level: u8) -> i32 {
        let _ = level;
        todo!("Phase 2: cumulative xp curve, 0 at level 1")
    }

    /// TODO(Phase 2): `bounty_base + level * bounty_per_level + streak * bounty_per_streak`,
    /// saturating.
    fn kill_bounty(&self, victim_level: u8, victim_streak: u8) -> i32 {
        let _ = (victim_level, victim_streak);
        todo!("Phase 2: kill bounty from level and streak")
    }
}

/// Assembles pre-mitigation damage from a spec and the participants' stats.
///
/// Lives here rather than in `combat.rs` so that both halves of the calculation —
/// what it scales off, and how it is mitigated — sit in one file and can be
/// reasoned about together.
///
/// TODO(Phase 2): implement in `i64`, saturating into `i32`:
/// `flat + ad*ad_permille/1000 + ap*ap_permille/1000
///      + defender_max_hp*target_max_hp_permille/1000
///      + (defender_max_hp - defender_current_hp)*target_missing_hp_permille/1000
///      + attacker_max_hp*attacker_max_hp_permille/1000`
#[must_use]
pub fn assemble_raw_damage(
    spec: &DamageSpec,
    attacker_ad: i32,
    attacker_ap: i32,
    attacker_max_hp: i32,
    defender_max_hp: i32,
    defender_current_hp: i32,
) -> i32 {
    let _ = (spec, attacker_ad, attacker_ap, attacker_max_hp, defender_max_hp, defender_current_hp);
    todo!("Phase 2: sum every scaling source in i64, saturate into i32")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn physical(raw: i32, resist: i32) -> DamageInput {
        DamageInput {
            raw,
            school: DamageSchool::Physical,
            flat_pen: 0,
            percent_pen_permille: 0,
            defender_resist: resist,
            defender_max_hp: 1000,
            defender_current_hp: 1000,
            is_crit: false,
            crit_bonus_permille: 0,
        }
    }

    #[test]
    fn the_default_model_is_the_genre_standard() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.armor, ArmorModel::Multiplicative);
        assert_eq!(formulas.pen_order, PenOrder::PercentFirst);
    }

    #[test]
    fn damage_school_defaulting_is_explicit() {
        assert_eq!(DamageSchool::from(DamageSchoolOrDefault::default()), DamageSchool::Physical);
    }

    #[test]
    #[ignore = "Phase 2: implement resolve_damage"]
    fn true_damage_ignores_resistance_entirely() {
        let formulas = ConfigurableFormulas::default();
        let mut input = physical(100, 500);
        input.school = DamageSchool::True;
        assert_eq!(formulas.resolve_damage(&input), 100);
    }

    #[test]
    #[ignore = "Phase 2: implement resolve_damage"]
    fn multiplicative_armor_halves_damage_at_one_hundred_resist() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.resolve_damage(&physical(200, 100)), 100);
    }

    #[test]
    #[ignore = "Phase 2: implement resolve_damage"]
    fn zero_resistance_passes_damage_through() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.resolve_damage(&physical(200, 0)), 200);
    }

    #[test]
    #[ignore = "Phase 2: implement resolve_damage"]
    fn damage_never_goes_negative() {
        let formulas = ConfigurableFormulas {
            armor: ArmorModel::Subtractive { floor_permille: 100 },
            ..ConfigurableFormulas::default()
        };
        assert!(formulas.resolve_damage(&physical(10, 10_000)) >= 0);
    }

    /// The falsifiable claim behind "the formulas are swappable": the same input
    /// must produce different output under a different model.
    #[test]
    #[ignore = "Phase 2: implement resolve_damage"]
    fn swapping_the_armor_model_changes_the_result() {
        let multiplicative = ConfigurableFormulas::default();
        let subtractive = ConfigurableFormulas {
            armor: ArmorModel::Subtractive { floor_permille: 100 },
            ..ConfigurableFormulas::default()
        };
        let input = physical(200, 50);
        assert_ne!(multiplicative.resolve_damage(&input), subtractive.resolve_damage(&input));
    }

    #[test]
    #[ignore = "Phase 2: implement effective_resist"]
    fn penetration_order_is_observable() {
        let percent_first = ConfigurableFormulas::default();
        let flat_first = ConfigurableFormulas {
            pen_order: PenOrder::FlatFirst,
            ..ConfigurableFormulas::default()
        };
        // 100 armor, 30% and 20 flat: percent-first leaves 50, flat-first leaves 56.
        assert_eq!(percent_first.effective_resist(100, 20, 300), 50);
        assert_eq!(flat_first.effective_resist(100, 20, 300), 56);
    }

    #[test]
    #[ignore = "Phase 2: implement effective_resist"]
    fn penetration_cannot_raise_resistance() {
        let formulas = ConfigurableFormulas::default();
        assert!(formulas.effective_resist(50, -100, 0) <= 50);
    }

    /// Percent-max-health damage has to be expressible from data alone; if this
    /// needs a Rust change, `formulas.toml` can never reach it.
    #[test]
    #[ignore = "Phase 2: implement assemble_raw_damage"]
    fn percent_max_health_scaling_comes_from_the_spec() {
        let spec = DamageSpec { target_max_hp_permille: 80, ..DamageSpec::default() };
        assert_eq!(assemble_raw_damage(&spec, 0, 0, 0, 2000, 2000), 160);
    }

    #[test]
    #[ignore = "Phase 2: implement assemble_raw_damage"]
    fn missing_health_scaling_grows_as_the_target_weakens() {
        let spec = DamageSpec { target_missing_hp_permille: 100, ..DamageSpec::default() };
        assert_eq!(assemble_raw_damage(&spec, 0, 0, 0, 1000, 1000), 0);
        assert_eq!(assemble_raw_damage(&spec, 0, 0, 0, 1000, 400), 60);
    }

    #[test]
    #[ignore = "Phase 2: implement assemble_raw_damage"]
    fn scaling_sources_are_additive() {
        let spec =
            DamageSpec { flat: 50, ad_permille: 1000, ap_permille: 500, ..DamageSpec::default() };
        assert_eq!(assemble_raw_damage(&spec, 100, 200, 0, 1000, 1000), 250);
    }

    /// A modded pack with five-figure stats must saturate, not panic. In a debug
    /// build a plain `i32` multiply would abort the process here.
    #[test]
    #[ignore = "Phase 2: implement assemble_raw_damage and resolve_damage"]
    fn absurd_stats_saturate_rather_than_overflow() {
        let spec = DamageSpec { ad_permille: 100_000, ..DamageSpec::default() };
        let raw = assemble_raw_damage(&spec, 50_000, 0, 0, 1000, 1000);
        assert!(raw > 0, "saturation must stay positive");

        let formulas = ConfigurableFormulas::default();
        let resolved = formulas.resolve_damage(&DamageInput {
            raw,
            is_crit: true,
            crit_bonus_permille: 2000,
            ..physical(raw, 100)
        });
        assert!(resolved >= 0);
    }

    #[test]
    #[ignore = "Phase 2: implement stat_at_level"]
    fn level_one_is_the_base_stat() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.stat_at_level(500, 90, 1), 500);
    }

    #[test]
    #[ignore = "Phase 2: implement stat_at_level"]
    fn linear_growth_adds_once_per_level() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.stat_at_level(500, 90, 3), 680);
    }

    #[test]
    #[ignore = "Phase 2: implement xp_for_level"]
    fn experience_starts_at_zero_and_increases() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.xp_for_level(1), 0);
        assert!(formulas.xp_for_level(2) < formulas.xp_for_level(3));
    }

    #[test]
    #[ignore = "Phase 2: implement attack_interval"]
    fn attack_speed_shortens_the_interval_but_never_to_zero() {
        let formulas = ConfigurableFormulas::default();
        assert_eq!(formulas.attack_interval(20, 0), 20);
        assert_eq!(formulas.attack_interval(20, 1000), 10);
        assert!(formulas.attack_interval(1, 1_000_000) >= 1);
    }

    #[test]
    #[ignore = "Phase 2: implement cooldown"]
    fn cooldown_reduction_is_capped() {
        let formulas = ConfigurableFormulas::default();
        let capped = formulas.cooldown(100, 900);
        let at_cap = formulas.cooldown(100, MAX_CDR_PERMILLE);
        assert_eq!(capped, at_cap, "CDR beyond the cap must not keep helping");
        assert!(capped >= 1);
    }

    #[test]
    #[ignore = "Phase 2: implement kill_bounty"]
    fn bounty_grows_with_level_and_streak() {
        let formulas = ConfigurableFormulas::default();
        let plain = formulas.kill_bounty(5, 0);
        assert!(formulas.kill_bounty(9, 0) > plain);
        assert!(formulas.kill_bounty(5, 4) > plain);
    }
}
