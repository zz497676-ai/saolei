//! Keyboard intent, and the diff that keeps commands rare.
//!
//! The problem this module exists for: a held key arrives as a stream of repeats,
//! and no release event ever arrives. Tracking "is W down?" is therefore
//! impossible from key events alone.
//!
//! The fix is to treat a direction key as *setting* a heading rather than
//! *nudging* the hero. The heading persists until another key changes it or the
//! player presses stop. [`InputState::diff`] then emits a command only when the
//! intent actually differs from what the simulation was last told, so holding a
//! key produces one command, not fifty per second.

use nexus_arena::command::{AimHint, Command, ShopCommand};
use nexus_arena::geometry::Vec2;
use nexus_arena::unit::UnitId;

/// A movement heading, or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heading {
    #[default]
    Still,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl Heading {
    /// Unit vector in micro-units, or `None` when standing still.
    ///
    /// TODO(Phase 4): implement. Diagonals must be scaled so that all eight
    /// headings move at the same speed — an unscaled diagonal is 1.41x faster,
    /// which players notice immediately and exploit.
    #[must_use]
    pub fn to_vector(self) -> Option<Vec2> {
        todo!("Phase 4: heading to normalized direction vector")
    }

    /// Applies a WASD keypress, combining with what is already held.
    ///
    /// TODO(Phase 4): implement so opposite keys cancel and adjacent keys
    /// combine into a diagonal.
    #[must_use]
    pub fn with_key(self, key: char) -> Self {
        let _ = key;
        todo!("Phase 4: combine direction keys into a heading")
    }
}

/// What the player currently wants.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Intent {
    pub heading: Heading,
    /// Attack-move rather than plain move.
    pub aggressive: bool,
    /// Skill slots requested since the last diff.
    pub cast: Vec<u8>,
    /// Explicit aim, when `Shift` plus a direction was used.
    pub aim: Option<Vec2>,
    pub recall: bool,
    pub stop: bool,
    /// Shop slots requested since the last diff.
    pub buy: Vec<usize>,
}

/// Tracks intent across frames and turns changes into commands.
#[derive(Clone, Debug, Default)]
pub struct InputState {
    current: Intent,
    /// What the simulation was last told, for diffing.
    ///
    /// Read by `diff`, still `todo!()`; remove the `allow` in Phase 4.
    #[allow(dead_code)]
    committed: Intent,
    pub paused: bool,
    pub speed_multiplier: u8,
    pub quit: bool,
    pub show_detail: bool,
}

impl InputState {
    #[must_use]
    pub fn new() -> Self {
        Self { speed_multiplier: 1, ..Self::default() }
    }

    #[must_use]
    pub const fn intent(&self) -> &Intent {
        &self.current
    }

    /// Folds one key press into the current intent.
    ///
    /// TODO(Phase 4): implement the bindings —
    /// `WASD` heading · `A` attack-move toggle · `Q/W/E` cast (smart) ·
    /// `Shift`+direction aim · `R` recall · `1`–`6` buy · `Tab` detail ·
    /// `Space` pause · `+`/`-` speed · `Esc` quit.
    ///
    /// Note `W` and `A` are overloaded; resolve by modifier, and document the
    /// resolution in the help panel rather than surprising the player.
    pub fn on_key(&mut self, key: char, shift: bool) {
        let _ = (key, shift);
        todo!("Phase 4: fold a keypress into the current intent")
    }

    /// Commands for whatever changed since the last call.
    ///
    /// TODO(Phase 4): implement.
    /// - Emit a movement command **only** when the heading or aggression changed;
    ///   this is what keeps a held key from flooding the simulation.
    /// - Emit one [`Command::CastSkill`] per queued slot, with
    ///   [`AimHint::Direction`] when an explicit aim is set and
    ///   [`AimHint::Facing`] otherwise — smart cast is the default.
    /// - Emit [`Command::Recall`] and [`Command::Stop`] on their edges.
    /// - Drain the per-frame queues, then copy `current` into `committed`.
    pub fn diff(&mut self, hero: UnitId) -> (Vec<Command>, Vec<ShopCommand>) {
        let _ = (hero, AimHint::Facing);
        todo!("Phase 4: emit commands only for changed intent")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_state_runs_at_normal_speed() {
        let state = InputState::new();
        assert_eq!(state.speed_multiplier, 1);
        assert!(!state.paused);
        assert!(!state.quit);
        assert_eq!(state.intent().heading, Heading::Still);
    }

    #[test]
    #[ignore = "Phase 4: implement Heading::to_vector"]
    fn standing_still_has_no_direction() {
        assert_eq!(Heading::Still.to_vector(), None);
    }

    /// An unscaled diagonal moves 1.41x faster than a cardinal, which players
    /// find and abuse within about a minute.
    #[test]
    #[ignore = "Phase 4: implement Heading::to_vector"]
    fn diagonals_are_not_faster_than_cardinals() {
        let east = Heading::East.to_vector().expect("a direction");
        let north_east = Heading::NorthEast.to_vector().expect("a direction");
        let difference = (east.magnitude() - north_east.magnitude()).abs();
        assert!(
            difference <= 2,
            "east {} vs north-east {}",
            east.magnitude(),
            north_east.magnitude()
        );
    }

    #[test]
    #[ignore = "Phase 4: implement Heading::with_key"]
    fn opposite_keys_cancel() {
        assert_eq!(Heading::Still.with_key('w').with_key('s'), Heading::Still);
    }

    #[test]
    #[ignore = "Phase 4: implement Heading::with_key"]
    fn adjacent_keys_make_a_diagonal() {
        assert_eq!(Heading::Still.with_key('w').with_key('d'), Heading::NorthEast);
    }

    /// The whole reason this module exists: a held key must not produce a command
    /// per repeat.
    #[test]
    #[ignore = "Phase 4: implement InputState::on_key and diff"]
    fn holding_a_key_produces_one_command_not_fifty() {
        let mut state = InputState::new();
        state.on_key('w', false);
        let (first, _) = state.diff(UnitId(0));
        assert_eq!(first.len(), 1, "the first press must issue an order");

        for _ in 0..50 {
            state.on_key('w', false);
        }
        let (repeats, _) = state.diff(UnitId(0));
        assert!(repeats.is_empty(), "key repeats must not re-issue an unchanged order");
    }

    #[test]
    #[ignore = "Phase 4: implement InputState::on_key and diff"]
    fn changing_direction_does_issue_a_new_order() {
        let mut state = InputState::new();
        state.on_key('w', false);
        let _ = state.diff(UnitId(0));
        state.on_key('s', false);
        let (changed, _) = state.diff(UnitId(0));
        assert!(!changed.is_empty(), "a genuine change of intent must reach the simulation");
    }
}
