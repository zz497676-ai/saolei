//! Game-level value types: difficulty, state machine, player actions, outcomes.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::error::EngineError;
use crate::geometry::Pos;

/// Board size and mine budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Difficulty {
    pub width: u16,
    pub height: u16,
    pub mines: u16,
}

impl Difficulty {
    pub const BEGINNER: Self = Self { width: 9, height: 9, mines: 10 };
    pub const INTERMEDIATE: Self = Self { width: 16, height: 16, mines: 40 };
    pub const EXPERT: Self = Self { width: 30, height: 16, mines: 99 };

    #[must_use]
    pub const fn new(width: u16, height: u16, mines: u16) -> Self {
        Self { width, height, mines }
    }

    /// Total cell count.
    #[must_use]
    pub const fn cells(&self) -> usize {
        self.width as usize * self.height as usize
    }

    /// The largest mine count this board can hold.
    ///
    /// The first click and its eight neighbours are guaranteed safe, so a board
    /// large enough for a safe zone must reserve nine cells; smaller boards
    /// reserve just the clicked cell.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn max_mines(&self) -> u16 {
        todo!("Phase 2: cells() minus the reserved safe zone, saturating to u16")
    }

    /// Rejects degenerate configurations before any allocation happens.
    ///
    /// TODO(Phase 2): implement — must reject zero width/height and
    /// `mines > max_mines()`.
    pub fn validate(&self) -> Result<(), EngineError> {
        todo!("Phase 2: validate dimensions and mine budget")
    }
}

impl Default for Difficulty {
    fn default() -> Self {
        Self::BEGINNER
    }
}

/// The engine's state machine.
///
/// `Ready` is meaningful: no mines exist yet. They are placed on the first
/// reveal, which is what makes the first click provably safe (ARCH.md rule 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case", tag = "status"))]
pub enum GameState {
    /// Board allocated, mines not yet placed.
    #[default]
    Ready,
    /// Mines placed, game in progress.
    Playing,
    /// Every non-mine cell has been revealed.
    Won,
    /// A mine was revealed.
    Lost { detonated: Pos },
}

impl GameState {
    #[must_use]
    pub const fn is_over(&self) -> bool {
        matches!(self, Self::Won | Self::Lost { .. })
    }

    #[must_use]
    pub const fn is_playable(&self) -> bool {
        matches!(self, Self::Ready | Self::Playing)
    }
}

/// A player (or agent) move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case", tag = "action"))]
pub enum Action {
    /// Open a cell, cascading through the zero region if it is blank.
    Reveal(Pos),
    /// Cycle a cell between hidden and flagged.
    ToggleFlag(Pos),
    /// "Chord": on a revealed number whose adjacent flag count equals the
    /// number, reveal all remaining hidden neighbours at once.
    Chord(Pos),
}

impl Action {
    #[must_use]
    pub const fn pos(&self) -> Pos {
        match self {
            Self::Reveal(p) | Self::ToggleFlag(p) | Self::Chord(p) => *p,
        }
    }
}

/// What a move actually changed. Returned to the TUI for animation and to the
/// MCP layer as the tool result — no caller has to diff two board snapshots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MoveOutcome {
    /// Cells opened by this move, in the order they were opened.
    pub revealed: Vec<Pos>,
    /// Cells that gained a flag.
    pub flagged: Vec<Pos>,
    /// Cells that lost a flag.
    pub unflagged: Vec<Pos>,
    /// Set when this move hit a mine.
    pub exploded: Option<Pos>,
    /// Game state *after* the move.
    pub state: GameState,
}

impl MoveOutcome {
    /// A no-op outcome carrying the current state.
    #[must_use]
    pub fn unchanged(state: GameState) -> Self {
        Self { state, ..Self::default() }
    }

    #[must_use]
    pub fn is_noop(&self) -> bool {
        self.revealed.is_empty()
            && self.flagged.is_empty()
            && self.unflagged.is_empty()
            && self.exploded.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_difficulties_are_the_classic_ones() {
        assert_eq!(Difficulty::BEGINNER.cells(), 81);
        assert_eq!(Difficulty::INTERMEDIATE.cells(), 256);
        assert_eq!(Difficulty::EXPERT.cells(), 480);
        assert_eq!(Difficulty::EXPERT.mines, 99);
    }

    #[test]
    fn game_state_predicates() {
        assert!(GameState::Ready.is_playable());
        assert!(GameState::Playing.is_playable());
        assert!(GameState::Won.is_over());
        assert!(GameState::Lost { detonated: Pos::new(0, 0) }.is_over());
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate / max_mines"]
    fn validate_accepts_presets() {
        for d in [Difficulty::BEGINNER, Difficulty::INTERMEDIATE, Difficulty::EXPERT] {
            assert!(d.validate().is_ok(), "{d:?} should be valid");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate / max_mines"]
    fn validate_rejects_overpacked_and_degenerate_boards() {
        assert!(Difficulty::new(5, 5, 25).validate().is_err(), "no room for a safe zone");
        assert!(Difficulty::new(0, 9, 1).validate().is_err());
        assert!(Difficulty::new(9, 0, 1).validate().is_err());
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::max_mines"]
    fn max_mines_reserves_the_safe_zone() {
        // 9x9 = 81 cells, minus the clicked cell and its 8 neighbours.
        assert_eq!(Difficulty::new(9, 9, 0).max_mines(), 72);
    }
}
