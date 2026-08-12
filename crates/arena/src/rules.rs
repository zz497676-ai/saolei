//! The ruleset: map, wave cadence, structures, economy rates, escalation.
//!
//! Everything here is authored in `rules.toml`. The simulation reads these values
//! and never hard-codes an equivalent, so "custom map and rules" is a matter of
//! editing a file.
//!
//! ## How a match is made to end
//!
//! Two very different bots can grind a lane to a standstill forever, so the
//! ruleset carries escalation. The default is what real MOBAs do: minions grow
//! with each wave, super minions arrive, and towers stop regenerating. Pushing
//! snowballs, and the stalemate breaks through play rather than by fiat.
//!
//! That is a strong tendency, not a theorem. [`Escalation::nexus_decay_after`]
//! exists for callers who need termination *guaranteed* — batch headless
//! simulation, mostly — and is off by default because a nexus bleeding out on a
//! timer is not how the game should feel.

use serde::{Deserialize, Serialize};

use crate::geometry::{Bounds, Lane, Tick, Vec2};
use crate::stats::Stats;
use crate::unit::Team;

/// Milliseconds per tick. 20 ticks per second.
///
/// Part of [`crate::replay::SimFingerprint`]: change it and every recorded replay
/// becomes meaningless, because every duration in the game is denominated in ticks.
pub const TICK_MS: u32 = 50;

/// Ticks per second, for converting authored seconds into ticks.
pub const TICKS_PER_SECOND: u32 = 1000 / TICK_MS;

/// Converts seconds to ticks.
#[must_use]
pub const fn seconds(count: u32) -> Tick {
    count * TICKS_PER_SECOND
}

/// A structure's placement and strength.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructureDef {
    pub position: Vec2,
    pub stats: Stats,
    /// Ticks between shots.
    pub attack_interval: Tick,
    /// Health regenerated per tick while undamaged, in per-mille.
    pub regen_milli_per_tick: i32,
    /// Ticks out of combat before regeneration resumes.
    pub regen_delay: Tick,
    pub radius: i32,
}

/// One kind of minion in a wave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MinionDef {
    pub id: String,
    pub stats: Stats,
    pub attack_interval: Tick,
    /// Non-zero makes its attacks projectiles.
    pub projectile_speed: i32,
    pub radius: i32,
    pub gold: i32,
    pub experience: i32,
    /// How many of this kind appear per wave.
    pub count: u8,
}

/// A neutral camp.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JungleCampDef {
    pub id: String,
    pub position: Vec2,
    pub stats: Stats,
    pub attack_interval: Tick,
    pub radius: i32,
    pub gold: i32,
    pub experience: i32,
    pub first_spawn: Tick,
    pub respawn_delay: Tick,
    /// Buff granted to the killer, if any.
    pub grants_buff: Option<String>,
    pub buff_duration: Tick,
    pub buff_modifier: Stats,
}

/// Late-game pressure that breaks stalemates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escalation {
    /// Per-mille added to minion stats per wave, compounding pressure over time.
    pub minion_growth_permille_per_wave: i32,
    /// After this tick, waves include a super minion.
    pub super_minion_after: Option<Tick>,
    pub super_minion_bonus: Stats,
    /// After this tick, towers no longer regenerate.
    pub tower_regen_stops_after: Option<Tick>,
    /// After this tick, both nexuses lose health every tick.
    ///
    /// **Off by default.** Turns "the match ends" from a strong tendency into a
    /// arithmetic certainty, at the cost of feeling artificial. Intended for
    /// headless batch runs that must terminate.
    pub nexus_decay_after: Option<Tick>,
    /// Health lost per tick once decay begins.
    pub nexus_decay_per_tick: i32,
}

/// Bot difficulty, exposed so a human has a fair fight.
///
/// A bot reads exact coordinates out of its [`crate::view::WorldView`], so
/// without these knobs its projectiles simply never miss. `reaction_ticks`
/// already sits near human reaction time by default; `aim_error` is what makes
/// the difference feel like skill rather than omniscience.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BotTuning {
    /// Ticks between decisions. Also the throttle that stops target thrashing.
    pub reaction_ticks: Tick,
    /// Per-mille of the distance to target that aim may deviate.
    pub aim_error_permille: i32,
    /// Health fraction below which the bot disengages.
    pub retreat_hp_permille: i32,
    /// Ticks without damage before the bot considers recalling safe.
    pub safe_recall_idle_ticks: Tick,
    /// Minimum ticks in a state before it may change, to damp oscillation.
    pub min_state_ticks: Tick,
}

/// The complete ruleset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSet {
    pub bounds: Bounds,
    pub lane: Lane,
    /// Where each team spawns and recalls to.
    pub blue_fountain: Vec2,
    pub red_fountain: Vec2,

    pub blue_tower: StructureDef,
    pub red_tower: StructureDef,
    pub blue_nexus: StructureDef,
    pub red_nexus: StructureDef,

    /// Composition of one wave.
    pub wave: Vec<MinionDef>,
    pub first_wave_at: Tick,
    pub wave_interval: Tick,
    pub jungle: Vec<JungleCampDef>,

    pub starting_gold: i32,
    /// Passive income per tick, in per-mille gold.
    pub gold_per_tick_milli: i32,
    /// Fraction of an item's cost refunded on sale. Must be below 1000.
    pub sell_refund_permille: i32,
    /// Assist gold as a fraction of the kill bounty.
    pub assist_share_permille: i32,
    /// How close a hero must be to a dying unit to earn experience.
    pub experience_radius: i32,

    /// Respawn delay, as `base + per_level * level`.
    pub respawn_base: Tick,
    pub respawn_per_level: Tick,

    pub escalation: Escalation,
    pub bot: BotTuning,

    /// Hard stop. Reaching it is a draw, and a sign something is wrong.
    pub max_ticks: Tick,
}

impl RuleSet {
    /// The fountain a team spawns and recalls to.
    #[must_use]
    pub const fn fountain(&self, team: Team) -> Vec2 {
        match team {
            Team::Blue => self.blue_fountain,
            Team::Red => self.red_fountain,
        }
    }

    /// How long a hero of this level stays dead.
    ///
    /// TODO(Phase 2): `respawn_base + respawn_per_level * level`, saturating.
    #[must_use]
    pub fn respawn_delay(&self, level: u8) -> Tick {
        let _ = level;
        todo!("Phase 2: respawn delay from level")
    }

    /// Which wave number is due at `tick`, if any.
    ///
    /// TODO(Phase 2): returns `Some(n)` exactly on the ticks
    /// `first_wave_at + n * wave_interval`, and `None` otherwise. Wave 0 is the
    /// first. Must not fire before `first_wave_at`.
    #[must_use]
    pub fn wave_due_at(&self, tick: Tick) -> Option<u32> {
        let _ = tick;
        todo!("Phase 2: wave schedule")
    }

    /// Per-mille stat multiplier for minions in a given wave.
    ///
    /// TODO(Phase 2): `1000 + minion_growth_permille_per_wave * wave`, saturating.
    #[must_use]
    pub fn minion_scale_permille(&self, wave: u32) -> i32 {
        let _ = wave;
        todo!("Phase 2: compounding minion growth")
    }

    /// Are towers still regenerating at `tick`?
    ///
    /// TODO(Phase 2): implement against `escalation.tower_regen_stops_after`.
    #[must_use]
    pub fn towers_regenerate_at(&self, tick: Tick) -> bool {
        let _ = tick;
        todo!("Phase 2: tower regeneration cutoff")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_second_is_twenty_ticks() {
        assert_eq!(TICKS_PER_SECOND, 20);
        assert_eq!(seconds(1), 20);
        assert_eq!(seconds(30), 600);
    }

    #[test]
    #[ignore = "Phase 2: implement RuleSet::wave_due_at"]
    fn waves_arrive_on_schedule_and_not_between() {
        let rules = fixture();
        assert_eq!(rules.wave_due_at(seconds(10)), Some(0));
        assert_eq!(rules.wave_due_at(seconds(10) + 1), None);
        assert_eq!(rules.wave_due_at(seconds(40)), Some(1));
        assert_eq!(rules.wave_due_at(0), None, "no wave before the first");
    }

    #[test]
    #[ignore = "Phase 2: implement RuleSet::minion_scale_permille"]
    fn minions_grow_with_every_wave() {
        let rules = fixture();
        assert_eq!(rules.minion_scale_permille(0), 1000);
        assert!(rules.minion_scale_permille(20) > rules.minion_scale_permille(5));
    }

    #[test]
    #[ignore = "Phase 2: implement RuleSet::respawn_delay"]
    fn respawn_gets_longer_as_the_game_goes_on() {
        let rules = fixture();
        assert!(rules.respawn_delay(12) > rules.respawn_delay(1));
    }

    #[test]
    #[ignore = "Phase 2: implement RuleSet::towers_regenerate_at"]
    fn tower_regeneration_stops_on_schedule() {
        let rules = fixture();
        assert!(rules.towers_regenerate_at(seconds(60)));
        assert!(!rules.towers_regenerate_at(seconds(1200)));
    }

    fn structure(position: Vec2) -> StructureDef {
        StructureDef {
            position,
            stats: Stats::ZERO,
            attack_interval: 20,
            regen_milli_per_tick: 0,
            regen_delay: 0,
            radius: 1_000_000,
        }
    }

    fn fixture() -> RuleSet {
        RuleSet {
            bounds: Bounds::tiles(96, 32),
            lane: Lane::new(vec![Vec2::tiles(6, 6), Vec2::tiles(90, 26)]).expect("two waypoints"),
            blue_fountain: Vec2::tiles(3, 3),
            red_fountain: Vec2::tiles(93, 29),
            blue_tower: structure(Vec2::tiles(24, 12)),
            red_tower: structure(Vec2::tiles(72, 20)),
            blue_nexus: structure(Vec2::tiles(6, 6)),
            red_nexus: structure(Vec2::tiles(90, 26)),
            wave: Vec::new(),
            first_wave_at: seconds(10),
            wave_interval: seconds(30),
            jungle: Vec::new(),
            starting_gold: 500,
            gold_per_tick_milli: 100,
            sell_refund_permille: 500,
            assist_share_permille: 500,
            experience_radius: 9_000_000,
            respawn_base: seconds(8),
            respawn_per_level: seconds(2),
            escalation: Escalation {
                minion_growth_permille_per_wave: 25,
                super_minion_after: Some(seconds(600)),
                super_minion_bonus: Stats::ZERO,
                tower_regen_stops_after: Some(seconds(600)),
                nexus_decay_after: None,
                nexus_decay_per_tick: 0,
            },
            bot: BotTuning {
                reaction_ticks: 4,
                aim_error_permille: 40,
                retreat_hp_permille: 250,
                safe_recall_idle_ticks: seconds(3),
                min_state_ticks: 10,
            },
            max_ticks: seconds(1200),
        }
    }
}
