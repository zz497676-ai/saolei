//! Units, and the slot-table identity scheme they live in.
//!
//! ## `UnitId` is a slot index, and slots are never recycled
//!
//! [`crate::world::World`] stores units in an append-only `Vec`. A [`UnitId`] is
//! simply that vector's index, which makes lookup O(1), makes iteration order a
//! property of construction rather than of a hasher, and — because a slot is
//! never reused — means a `UnitId` stays valid for the whole match.
//!
//! That last property is what makes **death a state rather than a removal**:
//!
//! - A dead hero keeps its slot, counts down, and is reset in place on respawn,
//!   so a bot's target lock, the terminal client's camera and any pending
//!   projectile all keep resolving to the same unit.
//! - A dead minion also keeps its slot, as a corpse that is never revived.
//! - What shrinks is `World::alive`, never `World::units`.
//!
//! A 20-minute match creates roughly 400 units, so the corpses cost about 80 KB.
//!
//! ## The residual accumulator
//!
//! Movement divides by distance, and integer division truncates. For a movement
//! that is nearly axis-aligned, the minor component of `delta * speed / distance`
//! can truncate to zero every tick, and the unit slides along one axis forever
//! without ever arriving. [`Unit::residual`] carries each tick's remainder into
//! the next, so the truncated fraction is never lost and a step is guaranteed
//! within `distance / (delta * speed)` ticks.
//!
//! The residual is meaningful only relative to one specific `(delta, distance)`
//! pair, so it **must be cleared whenever [`Unit::move_target`] changes**.
//! Carrying a stale residual across a retarget is wrong, though the error is
//! bounded below one micro-unit for a single tick — hygiene, not a visible slide.

use serde::{Deserialize, Serialize};

use crate::buff::{Buff, ChannelState};
use crate::geometry::{Tick, Vec2};
use crate::stats::Stats;

/// An index into [`crate::world::World`]'s unit table.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct UnitId(pub u32);

impl UnitId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The two sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Team {
    Blue,
    Red,
}

impl Team {
    #[must_use]
    pub const fn opponent(self) -> Self {
        match self {
            Self::Blue => Self::Red,
            Self::Red => Self::Blue,
        }
    }

    /// Blue walks the lane polyline forwards, Red walks it backwards, so a single
    /// stored lane serves both sides and the map cannot drift out of symmetry.
    #[must_use]
    pub const fn walks_lane_reversed(self) -> bool {
        matches!(self, Self::Red)
    }
}

/// What kind of thing a unit is. Drives targeting priority, reward payout and
/// whether death is permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitKind {
    Hero,
    Minion,
    /// A minion promoted by the late-game escalation rules: tougher, and worth
    /// more when it dies.
    SuperMinion,
    Tower,
    Jungle,
    /// Destroying the opposing one wins the match.
    Nexus,
}

impl UnitKind {
    /// Structures do not move and cannot be displaced.
    #[must_use]
    pub const fn is_structure(self) -> bool {
        matches!(self, Self::Tower | Self::Nexus)
    }

    #[must_use]
    pub const fn is_minion(self) -> bool {
        matches!(self, Self::Minion | Self::SuperMinion)
    }

    /// Only heroes come back.
    #[must_use]
    pub const fn respawns(self) -> bool {
        matches!(self, Self::Hero)
    }
}

/// Alive, or dead with a countdown.
///
/// `Dead { respawn_at: None }` is permanent — a minion corpse or a destroyed
/// structure. The distinction lives in the data rather than in `UnitKind` so the
/// respawn timer has exactly one representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum LifeState {
    Alive,
    Dead { respawn_at: Option<Tick> },
}

impl LifeState {
    #[must_use]
    pub const fn is_alive(self) -> bool {
        matches!(self, Self::Alive)
    }
}

/// What a unit is currently trying to do.
///
/// Orders are *persistent state*, not queued events: issuing a move order
/// replaces the previous one. That is what keeps a terminal client — where a
/// held key arrives as a stream of repeats and no release event ever comes —
/// from flooding the simulation with commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "order")]
pub enum Order {
    /// Standing still.
    #[default]
    Idle,
    /// Walk toward a point.
    MoveTo { destination: Vec2 },
    /// Walk toward a point, attacking whatever comes into range on the way.
    AttackMove { destination: Vec2 },
    /// Chase and attack one unit. Survives the target entering fog for a grace
    /// period, using its last known position.
    AttackUnit { target: UnitId },
    /// Walk the lane. Minions only; `waypoint` indexes [`crate::geometry::Lane`].
    FollowLane { waypoint: usize },
    /// Return to the fountain after a channel completes.
    Recall,
}

/// One combatant.
///
/// Fields are public: this is the simulation's own working state, and the type
/// that guards access is [`crate::view::WorldView`], not this one. Nothing
/// outside `nexus-arena` ever receives a `Unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub team: Team,
    pub kind: UnitKind,
    pub life: LifeState,

    /// Which hero definition this is, for heroes. Empty for everything else.
    pub hero_id: String,
    pub level: u8,
    pub experience: i32,

    pub position: Vec2,
    /// Facing, used as the default aim direction for skills. Normalized to `UU`.
    pub facing: Vec2,
    pub order: Order,

    /// The destination the current `residual` belongs to. Changing it must clear
    /// the residual — see the module docs.
    pub move_target: Option<Vec2>,
    /// Carried remainder of the last movement division, per axis.
    pub residual: (i64, i64),

    pub hp: i32,
    pub mana: i32,
    /// Fractional regeneration carried between ticks, in per-mille.
    pub regen_residual: (i32, i32),
    /// Absorbs damage before hp. Expired shields are dropped during the tick.
    pub shield: i32,

    /// Stats before buffs: hero base scaled to level, plus item bonuses.
    pub base_stats: Stats,
    pub buffs: Vec<Buff>,
    pub channel: ChannelState,

    /// Tick this unit last took damage. Feeds the bot's safe-to-recall test and
    /// out-of-combat regeneration.
    pub last_damaged_tick: Option<Tick>,
    /// Who this unit is currently swinging at, and when the swing lands.
    pub attack_target: Option<UnitId>,
    pub attack_ready_at: Tick,
    /// Cooldown expiry per skill slot.
    pub skill_ready_at: [Tick; MAX_SKILL_SLOTS],
    /// Ranks put into each skill slot; 0 means unlearned.
    pub skill_ranks: [u8; MAX_SKILL_SLOTS],

    /// Consecutive kills without dying, for bounty escalation.
    pub kill_streak: u8,
    pub kills: u16,
    pub deaths: u16,
    /// Minions and jungle camps last-hit.
    pub last_hits: u16,
    /// Collision and hit-test radius, in micro-units.
    pub radius: i32,
    /// How far this unit reveals fog, in micro-units.
    pub vision_range: i32,
}

/// Three actives plus a passive.
pub const MAX_SKILL_SLOTS: usize = 4;

impl Unit {
    #[must_use]
    pub const fn is_alive(&self) -> bool {
        self.life.is_alive()
    }

    /// Sets a movement destination, clearing the residual if it actually changed.
    ///
    /// The single entry point for retargeting — see the module docs on why a
    /// stale residual must not survive a change of destination.
    ///
    /// TODO(Phase 2): implement. Must be a no-op when `destination` equals the
    /// current `move_target`, so a repeated identical order does not reset
    /// progress every tick.
    pub fn set_move_target(&mut self, destination: Option<Vec2>) {
        let _ = destination;
        todo!("Phase 2: set move_target, clearing residual only when it changes")
    }

    /// Advances one tick toward `move_target`, carrying the division remainder.
    ///
    /// Returns the distance actually covered, in micro-units.
    ///
    /// TODO(Phase 2): implement per the module docs. For each axis:
    /// `num = delta * speed + residual; step = num / distance; residual = num % distance`.
    /// Stop on arrival (within `speed` of the target) and clear the target. Must
    /// never move a unit whose `speed` is zero, and must never overshoot.
    pub fn step_toward_target(&mut self, speed: i32) -> i64 {
        let _ = speed;
        todo!("Phase 2: residual-carrying fixed-point movement")
    }

    /// Effective stats: `base_stats` plus every buff's contribution, sanitized.
    ///
    /// TODO(Phase 2): implement. Buffs contribute **once each** after merging by
    /// [`crate::buff::StackPolicy`] — a stack of N contributes its per-stack
    /// modifier N times additively, never multiplicatively. Finish with
    /// [`Stats::sanitized`].
    #[must_use]
    pub fn effective_stats(&self) -> Stats {
        todo!("Phase 2: fold buffs over base_stats, then sanitize")
    }

    /// Is this unit prevented from acting by hard crowd control?
    ///
    /// TODO(Phase 2): implement via [`crate::buff::Buff::is_hard_cc`].
    #[must_use]
    pub fn is_stunned(&self) -> bool {
        todo!("Phase 2: any hard-CC buff present")
    }

    /// Is this unit prevented from casting?
    ///
    /// TODO(Phase 2): implement — silenced or stunned.
    #[must_use]
    pub fn is_silenced(&self) -> bool {
        todo!("Phase 2: silence or stun blocks casting")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn teams_are_opposites() {
        assert_eq!(Team::Blue.opponent(), Team::Red);
        assert_eq!(Team::Red.opponent().opponent(), Team::Red);
    }

    #[test]
    fn only_red_walks_the_lane_backwards() {
        assert!(!Team::Blue.walks_lane_reversed());
        assert!(Team::Red.walks_lane_reversed());
    }

    #[test]
    fn only_heroes_respawn() {
        assert!(UnitKind::Hero.respawns());
        assert!(!UnitKind::Minion.respawns());
        assert!(!UnitKind::Tower.respawns());
        assert!(!UnitKind::Nexus.respawns());
    }

    #[test]
    fn structures_are_towers_and_the_nexus() {
        assert!(UnitKind::Tower.is_structure());
        assert!(UnitKind::Nexus.is_structure());
        assert!(!UnitKind::Hero.is_structure());
        assert!(!UnitKind::SuperMinion.is_structure());
    }

    #[test]
    fn super_minions_still_count_as_minions() {
        assert!(UnitKind::SuperMinion.is_minion());
        assert!(UnitKind::Minion.is_minion());
        assert!(!UnitKind::Jungle.is_minion());
    }

    #[test]
    fn dead_is_not_alive_whether_or_not_it_respawns() {
        assert!(LifeState::Alive.is_alive());
        assert!(!LifeState::Dead { respawn_at: Some(100) }.is_alive());
        assert!(!LifeState::Dead { respawn_at: None }.is_alive());
    }

    #[test]
    #[ignore = "Phase 2: implement Unit::set_move_target"]
    fn retargeting_clears_the_residual() {
        let mut unit = fixture();
        unit.residual = (900, -700);
        unit.set_move_target(Some(Vec2::tiles(9, 9)));
        assert_eq!(unit.residual, (0, 0), "a stale residual must not survive a retarget");
    }

    #[test]
    #[ignore = "Phase 2: implement Unit::set_move_target"]
    fn reissuing_the_same_target_preserves_progress() {
        let mut unit = fixture();
        unit.set_move_target(Some(Vec2::tiles(9, 9)));
        unit.residual = (900, -700);
        unit.set_move_target(Some(Vec2::tiles(9, 9)));
        assert_eq!(unit.residual, (900, -700), "an identical order must not reset progress");
    }

    /// The falsifying case for naive truncation: a movement whose minor axis
    /// component is far smaller than the distance. Without the residual, the
    /// minor axis never advances at all.
    #[test]
    #[ignore = "Phase 2: implement Unit::step_toward_target"]
    fn a_nearly_axis_aligned_move_still_advances_both_axes() {
        let mut unit = fixture();
        unit.position = Vec2::new(0, 0);
        unit.set_move_target(Some(Vec2::new(10_000, 10_000_000)));
        for _ in 0..200 {
            unit.step_toward_target(150_000);
        }
        assert!(unit.position.x > 0, "the minor axis was truncated away entirely");
    }

    #[test]
    #[ignore = "Phase 2: implement Unit::step_toward_target"]
    fn movement_does_not_overshoot_its_target() {
        let mut unit = fixture();
        unit.position = Vec2::ZERO;
        let destination = Vec2::new(100_000, 0);
        unit.set_move_target(Some(destination));
        unit.step_toward_target(10_000_000);
        assert_eq!(unit.position, destination);
        assert_eq!(unit.move_target, None, "arriving must clear the order");
    }

    #[test]
    #[ignore = "Phase 2: implement Unit::step_toward_target"]
    fn a_rooted_unit_does_not_move() {
        let mut unit = fixture();
        unit.position = Vec2::ZERO;
        unit.set_move_target(Some(Vec2::tiles(5, 5)));
        unit.step_toward_target(0);
        assert_eq!(unit.position, Vec2::ZERO);
    }

    fn fixture() -> Unit {
        Unit {
            id: UnitId(0),
            team: Team::Blue,
            kind: UnitKind::Hero,
            life: LifeState::Alive,
            hero_id: String::new(),
            level: 1,
            experience: 0,
            position: Vec2::ZERO,
            facing: Vec2::new(crate::geometry::UU, 0),
            order: Order::Idle,
            move_target: None,
            residual: (0, 0),
            hp: 100,
            mana: 100,
            regen_residual: (0, 0),
            shield: 0,
            base_stats: Stats::ZERO,
            buffs: Vec::new(),
            channel: ChannelState::None,
            last_damaged_tick: None,
            attack_target: None,
            attack_ready_at: 0,
            skill_ready_at: [0; MAX_SKILL_SLOTS],
            skill_ranks: [0; MAX_SKILL_SLOTS],
            kill_streak: 0,
            kills: 0,
            deaths: 0,
            last_hits: 0,
            radius: 300_000,
            vision_range: 8_000_000,
        }
    }
}
