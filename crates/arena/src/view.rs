//! The sanitized snapshot every consumer outside this crate receives.
//!
//! `WorldView` is what makes "the bot does not cheat" a property of the type
//! system rather than a promise. [`crate::bot::decide`] takes `&WorldView` and
//! never `&World`, so a bot cannot consult an enemy's cooldowns, gold or position
//! in fog — the data is simply not in the value it was handed.
//!
//! The terminal client consumes the same type, which means the player sees
//! exactly what the engine believes they should.
//!
//! ## Two tables, not one
//!
//! `visible` is what the team can see right now. `remembered` is where enemies
//! were last seen, which the bot needs to keep chasing someone through cover and
//! the client needs to draw a ghost marker. Both are derived only from sightings
//! the team legitimately made, so neither leaks.
//!
//! ## Owned, and buffer-reusable
//!
//! `WorldView` owns its contents and carries no lifetime, so it can cross a
//! thread, sit in an `Arc`, or be serialized to a protocol layer. [`view_into`]
//! refills a caller's buffer rather than allocating: at 20 Hz over a
//! twenty-minute match this is tens of thousands of allocations avoided, which
//! matters most in the debug builds `cargo test` produces.

use serde::{Deserialize, Serialize};

use crate::geometry::{Tick, Vec2};
use crate::unit::{LifeState, Team, UnitId, UnitKind};
use crate::world::World;

/// A unit as an observer is allowed to perceive it.
///
/// Note what is absent: skill cooldowns, mana and item lists appear only for the
/// observer's own units, via [`SelfView`]. An enemy's readiness has to be
/// inferred from what they do, exactly as a human would.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitView {
    pub id: UnitId,
    pub team: Team,
    pub kind: UnitKind,
    pub position: Vec2,
    pub facing: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub shield: i32,
    pub level: u8,
    pub radius: i32,
    pub attack_range: i32,
    /// Enough for a bot to tell "this one is crowd-controlled" without exposing
    /// which buffs are responsible.
    pub is_stunned: bool,
    pub is_channelling: bool,
    /// Feeds the safe-to-recall test. Visible for own units only; `None` for enemies.
    pub last_damaged_tick: Option<Tick>,
}

/// Where an enemy was last seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostView {
    pub id: UnitId,
    pub team: Team,
    pub kind: UnitKind,
    pub position: Vec2,
    pub hp: i32,
    pub seen_at: Tick,
}

/// Private detail about the observer's own hero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfView {
    pub id: UnitId,
    pub mana: i32,
    pub max_mana: i32,
    pub experience: i32,
    /// Ticks remaining per skill slot; 0 means ready.
    pub skill_cooldowns: [Tick; crate::unit::MAX_SKILL_SLOTS],
    pub skill_ranks: [u8; crate::unit::MAX_SKILL_SLOTS],
    pub items: Vec<String>,
    pub gold: i32,
    pub kills: u16,
    pub deaths: u16,
    pub last_hits: u16,
    pub life: LifeState,
    pub move_speed: i32,
    pub attack_damage: i32,
    pub ability_power: i32,
}

/// One team's picture of the match.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldView {
    pub tick: Tick,
    pub team: Option<Team>,
    pub visible: Vec<UnitView>,
    pub remembered: Vec<GhostView>,
    /// Present when the observing team has a living or respawning hero.
    pub own_hero: Option<SelfView>,
    pub outcome_is_over: bool,
}

impl WorldView {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears every table while keeping the allocations.
    pub fn clear(&mut self) {
        self.tick = 0;
        self.team = None;
        self.visible.clear();
        self.remembered.clear();
        self.own_hero = None;
        self.outcome_is_over = false;
    }

    /// A visible unit by id.
    #[must_use]
    pub fn unit(&self, id: UnitId) -> Option<&UnitView> {
        self.visible.iter().find(|unit| unit.id == id)
    }

    /// Where a unit is, falling back to the last place it was seen.
    ///
    /// The single lookup a chasing bot should use: it keeps a target coherent
    /// across the moment it steps into cover, instead of dropping the chase and
    /// re-acquiring the instant it steps out.
    ///
    /// TODO(Phase 2): implement — prefer `visible`, then `remembered`, then `None`.
    #[must_use]
    pub fn position_of(&self, id: UnitId) -> Option<Vec2> {
        let _ = id;
        todo!("Phase 2: visible position, else last known, else None")
    }

    /// Visible living units of a team.
    ///
    /// TODO(Phase 2): implement as a filtering iterator over `visible`.
    pub fn units_of(&self, team: Team) -> impl Iterator<Item = &UnitView> {
        let _ = team;
        std::iter::empty::<&UnitView>()
    }
}

/// Builds a fresh view. Convenient for tests and serialization.
///
/// TODO(Phase 2): implement as `let mut v = WorldView::new(); view_into(world, team, &mut v); v`.
#[must_use]
pub fn view_for(world: &World, team: Team) -> WorldView {
    let _ = (world, team);
    todo!("Phase 2: allocate a view via view_into")
}

/// Refills `out` with `team`'s picture of `world`, reusing its allocations.
///
/// TODO(Phase 2): implement.
/// - `out.clear()` first; never reallocate the vectors.
/// - Include every living unit of `team`, plus every enemy unit
///   [`World::is_visible_to`] says the team can see. Iterate `world.alive()` so
///   the ordering is the ascending-id invariant.
/// - `last_damaged_tick` is populated for own units and left `None` for enemies.
/// - Populate `remembered` from [`crate::world::TeamMemory`], skipping any unit
///   already present in `visible`.
/// - Fill `own_hero` from the team's hero, including a dead one so the client can
///   show the respawn timer.
///
/// Enemy cooldowns, mana, gold and item lists must not appear anywhere in the
/// output. `tests/fog.rs` asserts this.
pub fn view_into(world: &World, team: Team, out: &mut WorldView) {
    let _ = (world, team, out);
    todo!("Phase 2: fog-of-war projection into a reused buffer")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_new_view_is_empty() {
        let view = WorldView::new();
        assert!(view.visible.is_empty());
        assert!(view.remembered.is_empty());
        assert!(view.own_hero.is_none());
        assert_eq!(view.team, None);
    }

    #[test]
    fn clearing_keeps_the_allocation() {
        let mut view = WorldView::new();
        view.visible.push(unit_view(UnitId(1)));
        let capacity = view.visible.capacity();

        view.clear();

        assert!(view.visible.is_empty());
        assert_eq!(view.visible.capacity(), capacity, "clear must not release the buffer");
    }

    #[test]
    fn lookup_finds_a_visible_unit() {
        let mut view = WorldView::new();
        view.visible.push(unit_view(UnitId(7)));
        assert_eq!(view.unit(UnitId(7)).map(|u| u.id), Some(UnitId(7)));
        assert!(view.unit(UnitId(8)).is_none());
    }

    /// The property that stops a bot juddering at the edge of cover: a unit that
    /// just broke line of sight still has a position to walk toward.
    #[test]
    #[ignore = "Phase 2: implement WorldView::position_of"]
    fn a_remembered_unit_still_has_a_position() {
        let mut view = WorldView::new();
        view.remembered.push(GhostView {
            id: UnitId(9),
            team: Team::Red,
            kind: UnitKind::Hero,
            position: Vec2::tiles(12, 8),
            hp: 300,
            seen_at: 100,
        });
        assert_eq!(view.position_of(UnitId(9)), Some(Vec2::tiles(12, 8)));
    }

    #[test]
    #[ignore = "Phase 2: implement WorldView::position_of"]
    fn a_visible_position_beats_a_remembered_one() {
        let mut view = WorldView::new();
        let mut visible = unit_view(UnitId(9));
        visible.position = Vec2::tiles(20, 20);
        view.visible.push(visible);
        view.remembered.push(GhostView {
            id: UnitId(9),
            team: Team::Red,
            kind: UnitKind::Hero,
            position: Vec2::tiles(12, 8),
            hp: 300,
            seen_at: 100,
        });
        assert_eq!(view.position_of(UnitId(9)), Some(Vec2::tiles(20, 20)));
    }

    #[test]
    #[ignore = "Phase 2: implement WorldView::position_of"]
    fn an_unknown_unit_has_no_position() {
        assert_eq!(WorldView::new().position_of(UnitId(3)), None);
    }

    fn unit_view(id: UnitId) -> UnitView {
        UnitView {
            id,
            team: Team::Blue,
            kind: UnitKind::Hero,
            position: Vec2::ZERO,
            facing: Vec2::new(crate::geometry::UU, 0),
            hp: 100,
            max_hp: 100,
            shield: 0,
            level: 1,
            radius: 300_000,
            attack_range: 2_000_000,
            is_stunned: false,
            is_channelling: false,
            last_damaged_tick: None,
        }
    }
}
