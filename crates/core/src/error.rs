//! Structured errors. No stringly-typed failures — the MCP layer serializes
//! these straight into tool errors, and the TUI renders them in the console.

use thiserror::Error;

use crate::geometry::Pos;

/// Everything that can go wrong when driving the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum EngineError {
    #[error("cell ({x}, {y}) is outside the {width}x{height} board")]
    OutOfBounds { x: u16, y: u16, width: u16, height: u16 },

    #[error("cell ({}, {}) is already revealed", .0.x, .0.y)]
    AlreadyRevealed(Pos),

    #[error("cell ({}, {}) is flagged; unflag it before revealing", .0.x, .0.y)]
    CellFlagged(Pos),

    #[error("the game is already over")]
    GameOver,

    #[error("no mines have been placed yet; reveal a cell first")]
    NotStarted,

    #[error("invalid difficulty: {width}x{height} cannot hold {mines} mines (max {max})")]
    InvalidDifficulty { width: u16, height: u16, mines: u16, max: u16 },

    #[error("a collapse produced an inconsistent layout: {0}")]
    Collapse(#[from] LayoutViolation),
}

/// Why a proposed [`crate::MineLayout`] was rejected.
///
/// This is the failure mode ARCH.md rule 1 exists to prevent: the engine will
/// not adopt a layout that contradicts information the player already has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum LayoutViolation {
    #[error("layout has {found} cells but the board has {expected}")]
    SizeMismatch { found: usize, expected: usize },

    #[error("layout has {found} mines but the game declares {expected}")]
    MineCountMismatch { found: u16, expected: u16 },

    #[error("revealed cell ({}, {}) shows {expected} but the layout implies {found}", .pos.x, .pos.y)]
    NumberContradiction { pos: Pos, expected: u8, found: u8 },

    #[error("revealed cell ({}, {}) would sit on a mine", .0.x, .0.y)]
    MineUnderRevealedCell(Pos),
}
