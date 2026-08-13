//! The privileged match state.
//!
//! `World` is the only type that can see everything. Every consumer outside this
//! crate — the bot, the terminal client, any future protocol layer — receives a
//! [`crate::view::WorldView`] instead, which omits what the observing team has
//! not earned the right to see.
//!
//! ## The unit table
//!
//! `units` is append-only: never reordered, never compacted, never recycled. A
//! [`UnitId`] is its index, so lookup is O(1) and iteration order is fixed by
//! construction rather than by a hasher's seed. `alive` holds the ids that are
//! currently alive, **in ascending order**, and that ordering is an invariant
//! several other things rest on:
//!
//! - it is the order damage resolves in, so it is the order that decides what a
//!   simultaneous exchange looks like;
//! - it is the order random draws happen in, so it fixes the RNG stream.
//!
//! Removal uses `retain`, which preserves order. **Re-insertion must use a binary
//! search**, because a respawning hero pushed onto the end would make traversal
//! order depend on who happened to die earlier in the match rather than on ids.
//!
//! ## `alive` membership is not an aliveness test
//!
//! Deaths take effect immediately during the write phase, but `alive` is only
//! compacted at the end of the tick. Inside a write phase, a unit that died
//! moments ago is still listed. Anything asking "should this unit receive
//! experience / be targeted / take damage" must therefore consult
//! [`crate::unit::Unit::is_alive`], never `alive` membership. Getting this wrong
//! is how a hero who died first in a tick still collects gold from a minion that
//! died second.

use crate::buff::BuffId;
use crate::error::ArenaError;
use crate::event::MatchEvent;
use crate::geometry::{Tick, Vec2};
use crate::mutation::Mutation;
use crate::rng::Rng64;
use crate::rules::RuleSet;
use crate::unit::{Team, Unit, UnitId};

/// What one team remembers about units it can no longer see.
///
/// Fog that erases a unit the instant it breaks line of sight makes a bot
/// unusable: it drops its target mid-chase, reacquires the moment the enemy
/// steps back out, and ends up vibrating at the edge of cover. Memory lives here
/// rather than inside the bot because the terminal client wants exactly the same
/// data to draw the enemy's last known position.
///
/// Memory is only ever written from what the team could legitimately see, so it
/// leaks nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamMemory {
    /// Indexed by `UnitId`; `None` means never seen.
    entries: Vec<Option<Ghost>>,
}

/// A remembered sighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ghost {
    pub position: Vec2,
    pub hp: i32,
    pub seen_at: Tick,
}

impl TeamMemory {
    #[must_use]
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    #[must_use]
    pub fn get(&self, id: UnitId) -> Option<Ghost> {
        self.entries.get(id.index()).copied().flatten()
    }

    /// Records a sighting, growing the backing table as needed.
    ///
    /// TODO(Phase 2): implement. Must extend `entries` with `None` up to
    /// `id.index()` before writing — `indexing_slicing` is denied, so growth has
    /// to be explicit.
    pub fn observe(&mut self, id: UnitId, ghost: Ghost) {
        let _ = (id, ghost);
        todo!("Phase 2: record a sighting, growing the table as needed")
    }
}

/// Who won, if anyone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    Ongoing,
    Winner(Team),
    /// `max_ticks` elapsed with both nexuses standing. Always a sign that
    /// something is wrong with the bots or the escalation rules.
    Draw,
}

impl Outcome {
    #[must_use]
    pub const fn is_over(self) -> bool {
        !matches!(self, Self::Ongoing)
    }
}

/// The full match state.
#[derive(Debug)]
pub struct World {
    /// Append-only. Index is [`UnitId`].
    units: Vec<Unit>,
    /// Ascending ids of living units. Compacted at end of tick.
    alive: Vec<UnitId>,

    pub tick: Tick,
    pub outcome: Outcome,
    pub rules: RuleSet,
    pub rng: Rng64,
    /// Seed the match began with; feeds [`crate::rng::tie_key`] and the replay.
    pub seed: u64,

    pub blue_gold: i32,
    pub red_gold: i32,
    /// Fractional gold income carried between ticks, per-mille.
    ///
    /// Read by [`crate::economy::accrue_passive_income`], which is still
    /// `todo!()`; remove the `allow` below once it lands.
    #[allow(dead_code)]
    gold_residual: (i32, i32),

    pub blue_memory: TeamMemory,
    pub red_memory: TeamMemory,

    /// Reused between ticks. Cleared at the start of each write phase rather
    /// than reallocated, for the same reason `view_into` exists.
    pub mutations: Vec<Mutation>,
    /// Drained by the client each tick.
    pub events: Vec<MatchEvent>,

    /// Waves spawned so far, which drives minion scaling.
    pub waves_spawned: u32,
}

impl World {
    /// Builds an empty world. Units are added by [`crate::sim`] during setup.
    #[must_use]
    pub fn new(rules: RuleSet, seed: u64) -> Self {
        let starting_gold = rules.starting_gold;
        Self {
            units: Vec::new(),
            alive: Vec::new(),
            tick: 0,
            outcome: Outcome::Ongoing,
            rules,
            rng: Rng64::new(seed),
            seed,
            blue_gold: starting_gold,
            red_gold: starting_gold,
            gold_residual: (0, 0),
            blue_memory: TeamMemory::new(),
            red_memory: TeamMemory::new(),
            mutations: Vec::new(),
            events: Vec::new(),
            waves_spawned: 0,
        }
    }

    #[must_use]
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.get(id.index())
    }

    #[must_use]
    pub fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        self.units.get_mut(id.index())
    }

    /// Every unit ever created, corpses included.
    #[must_use]
    pub fn all_units(&self) -> &[Unit] {
        &self.units
    }

    /// Ascending ids of living units.
    #[must_use]
    pub fn alive(&self) -> &[UnitId] {
        &self.alive
    }

    #[must_use]
    pub fn unit_count(&self) -> usize {
        self.units.len()
    }

    /// Appends a unit and returns its permanent id.
    ///
    /// The id is the index it lands at, and it is never reused, so it stays valid
    /// for the rest of the match.
    ///
    /// TODO(Phase 2): implement. Assign `unit.id` from the new index, push, and —
    /// if the unit is alive — append to `alive` (which stays sorted, because a
    /// fresh id is always the largest).
    pub fn spawn(&mut self, unit: Unit) -> UnitId {
        let _ = unit;
        todo!("Phase 2: append a unit, assign its id, register it as alive")
    }

    /// Puts a respawned unit back into the living set.
    ///
    /// TODO(Phase 2): implement with `binary_search` + `insert`, **not** `push`.
    /// See the module docs: pushing breaks the ascending invariant and makes
    /// traversal order depend on death history.
    pub fn mark_alive(&mut self, id: UnitId) {
        let _ = id;
        todo!("Phase 2: ordered re-insertion into the alive list")
    }

    /// Rebuilds `alive` from unit states. Called once, at end of tick.
    ///
    /// TODO(Phase 2): implement with `retain`, which preserves order.
    pub fn compact_alive(&mut self) {
        todo!("Phase 2: retain living ids, preserving ascending order")
    }

    /// Team gold.
    #[must_use]
    pub const fn gold(&self, team: Team) -> i32 {
        match team {
            Team::Blue => self.blue_gold,
            Team::Red => self.red_gold,
        }
    }

    /// Adds gold, saturating.
    ///
    /// TODO(Phase 2): implement, flooring at 0.
    pub fn add_gold(&mut self, team: Team, amount: i32) {
        let _ = (team, amount);
        todo!("Phase 2: saturating team gold adjustment")
    }

    #[must_use]
    pub const fn memory(&self, team: Team) -> &TeamMemory {
        match team {
            Team::Blue => &self.blue_memory,
            Team::Red => &self.red_memory,
        }
    }

    /// The hero belonging to a team, if one exists.
    ///
    /// TODO(Phase 2): implement by scanning `units` for a `Hero` of that team.
    /// In 1v1 there is exactly one; the search is over a handful of entries.
    #[must_use]
    pub fn hero_of(&self, team: Team) -> Option<UnitId> {
        let _ = team;
        todo!("Phase 2: locate a team's hero")
    }

    /// The nexus belonging to a team.
    ///
    /// # Errors
    /// Returns [`ArenaError::MissingNexus`] if the ruleset produced no nexus —
    /// a match with no win condition.
    ///
    /// TODO(Phase 2): implement.
    pub fn nexus_of(&self, team: Team) -> Result<UnitId, ArenaError> {
        let _ = team;
        todo!("Phase 2: locate a team's nexus")
    }

    /// Does `observer`'s team currently see `target`?
    ///
    /// TODO(Phase 2): implement. A team sees a unit when any living unit of that
    /// team is within its own `vision_range` of it. A team always sees its own
    /// units, alive or dead.
    #[must_use]
    pub fn is_visible_to(&self, team: Team, target: UnitId) -> bool {
        let _ = (team, target);
        todo!("Phase 2: team-wide vision test")
    }

    /// Grants a named buff from the content pack. Wired up by [`crate::sim`].
    ///
    /// TODO(Phase 3): jungle buffs. Left unimplemented until camps exist.
    pub fn grant_named_buff(&mut self, target: UnitId, buff: BuffId, duration: Tick) {
        let _ = (target, buff, duration);
        todo!("Phase 3: jungle camp buffs")
    }

    /// Folds the whole match state into one number, for replay verification.
    ///
    /// TODO(Phase 2): implement using [`crate::hash::Hasher64`], feeding fields in
    /// a **hand-written, explicit order**: tick, outcome, both gold totals, the
    /// RNG state, then every unit in slot order (id, team, kind, life, position,
    /// hp, mana, level, buff count). Never `#[derive(Hash)]` — see
    /// [`crate::hash`] on why `std`'s hashing cannot be part of this contract.
    #[must_use]
    pub fn state_hash(&self) -> u64 {
        todo!("Phase 2: explicit, ordered state digest via Hasher64")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn an_outcome_is_over_unless_it_is_ongoing() {
        assert!(!Outcome::Ongoing.is_over());
        assert!(Outcome::Winner(Team::Blue).is_over());
        assert!(Outcome::Draw.is_over());
    }

    #[test]
    fn unseen_units_have_no_ghost() {
        assert_eq!(TeamMemory::new().get(UnitId(4)), None);
    }

    #[test]
    #[ignore = "Phase 2: implement TeamMemory::observe"]
    fn observing_a_high_id_grows_the_table() {
        let mut memory = TeamMemory::new();
        let ghost = Ghost { position: Vec2::tiles(3, 3), hp: 200, seen_at: 40 };
        memory.observe(UnitId(37), ghost);
        assert_eq!(memory.get(UnitId(37)), Some(ghost));
        assert_eq!(memory.get(UnitId(5)), None);
    }

    #[test]
    #[ignore = "Phase 2: implement TeamMemory::observe"]
    fn a_later_sighting_replaces_an_earlier_one() {
        let mut memory = TeamMemory::new();
        memory.observe(UnitId(1), Ghost { position: Vec2::ZERO, hp: 100, seen_at: 10 });
        let later = Ghost { position: Vec2::tiles(9, 9), hp: 60, seen_at: 90 };
        memory.observe(UnitId(1), later);
        assert_eq!(memory.get(UnitId(1)), Some(later));
    }
}
