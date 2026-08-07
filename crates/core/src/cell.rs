//! Cell representation, and the sanitized projection handed to other crates.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What the player has done to a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum CellState {
    #[default]
    Hidden,
    Flagged,
    Revealed,
}

/// A cell as the engine sees it, mine bit included.
///
/// Fields are private on purpose: `is_mine` is privileged information and only
/// [`crate::Board`] may write it. Everything outside `nexus-core` consumes
/// [`CellView`] instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    state: CellState,
    is_mine: bool,
    adjacent_mines: u8,
}

impl Cell {
    #[must_use]
    pub const fn state(&self) -> CellState {
        self.state
    }

    #[must_use]
    pub const fn is_mine(&self) -> bool {
        self.is_mine
    }

    #[must_use]
    pub const fn adjacent_mines(&self) -> u8 {
        self.adjacent_mines
    }

    #[must_use]
    pub const fn is_hidden(&self) -> bool {
        matches!(self.state, CellState::Hidden)
    }

    #[must_use]
    pub const fn is_flagged(&self) -> bool {
        matches!(self.state, CellState::Flagged)
    }

    #[must_use]
    pub const fn is_revealed(&self) -> bool {
        matches!(self.state, CellState::Revealed)
    }

    // Written by the Phase 2 implementations below; the `allow` comes off
    // as soon as they stop being `todo!()`.
    #[allow(dead_code)]
    pub(crate) fn set_state(&mut self, state: CellState) {
        self.state = state;
    }

    #[allow(dead_code)]
    pub(crate) fn set_mine(&mut self, is_mine: bool) {
        self.is_mine = is_mine;
    }

    #[allow(dead_code)]
    pub(crate) fn set_adjacent_mines(&mut self, count: u8) {
        self.adjacent_mines = count;
    }
}

/// A cell as *everyone else* sees it.
///
/// This is the enforcement point for ARCH.md rule 4: `nexus-solver`,
/// `nexus-mcp` and `nexus-tui` receive only `CellView` values, so a solver
/// physically cannot read the mine bit of a hidden cell and cheat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case", tag = "kind"))]
pub enum CellView {
    /// Unknown to the player.
    #[default]
    Hidden,
    /// Marked by the player. Says nothing about the true contents.
    Flagged,
    /// Opened, showing its adjacent mine count.
    Revealed { adjacent_mines: u8 },
    /// The mine that ended the game. Only ever produced once the game is lost.
    Detonated,
    /// A mine revealed during the post-mortem after a loss.
    Mine,
    /// A flag that turned out to be wrong, shown during the post-mortem.
    MisplacedFlag,
}

impl CellView {
    /// `true` when the cell is still actionable by the player.
    #[must_use]
    pub const fn is_hidden(&self) -> bool {
        matches!(self, Self::Hidden)
    }

    #[must_use]
    pub const fn is_flagged(&self) -> bool {
        matches!(self, Self::Flagged)
    }

    /// The adjacent mine count, if this cell is an opened number.
    #[must_use]
    pub const fn number(&self) -> Option<u8> {
        match self {
            Self::Revealed { adjacent_mines } => Some(*adjacent_mines),
            _ => None,
        }
    }

    /// `true` when the solver should treat this cell as an unknown to solve for.
    #[must_use]
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Hidden)
    }
}
