//! The sanitized board snapshot.
//!
//! `BoardView` is the *only* thing `nexus-core` hands to the solver, the MCP
//! server and the TUI. It contains no mine bits for hidden cells, which turns
//! ARCH.md rule 4 from a convention into a type-system guarantee: a solver
//! cannot cheat because it never receives the information.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::cell::CellView;
use crate::game::GameState;
use crate::geometry::{CellIdx, Grid, Neighbors, Pos};

/// An immutable, owned snapshot of what a player can legitimately know.
///
/// Owned and lifetime-free (ARCH.md rule 3) so it can be moved across threads,
/// stored in an `Arc`, or serialized to an MCP tool result without borrowing
/// the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BoardView {
    grid: Grid,
    total_mines: u16,
    flags_placed: u16,
    state: GameState,
    cells: Vec<CellView>,
}

impl BoardView {
    /// # Panics
    /// Panics if `cells.len()` does not match `grid.len()`.
    #[must_use]
    pub fn new(
        grid: Grid,
        total_mines: u16,
        flags_placed: u16,
        state: GameState,
        cells: Vec<CellView>,
    ) -> Self {
        assert_eq!(cells.len(), grid.len(), "cell buffer must match grid dimensions");
        Self { grid, total_mines, flags_placed, state, cells }
    }

    #[must_use]
    pub const fn grid(&self) -> Grid {
        self.grid
    }

    #[must_use]
    pub const fn width(&self) -> u16 {
        self.grid.width()
    }

    #[must_use]
    pub const fn height(&self) -> u16 {
        self.grid.height()
    }

    #[must_use]
    pub const fn total_mines(&self) -> u16 {
        self.total_mines
    }

    #[must_use]
    pub const fn flags_placed(&self) -> u16 {
        self.flags_placed
    }

    #[must_use]
    pub const fn state(&self) -> GameState {
        self.state
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    #[must_use]
    pub fn cells(&self) -> &[CellView] {
        &self.cells
    }

    #[must_use]
    pub fn cell(&self, idx: CellIdx) -> Option<CellView> {
        self.cells.get(idx).copied()
    }

    #[must_use]
    pub fn at(&self, pos: Pos) -> Option<CellView> {
        self.grid.idx(pos).and_then(|idx| self.cell(idx))
    }

    #[must_use]
    pub fn idx(&self, pos: Pos) -> Option<CellIdx> {
        self.grid.idx(pos)
    }

    #[must_use]
    pub fn pos(&self, idx: CellIdx) -> Option<Pos> {
        self.grid.pos(idx)
    }

    #[must_use]
    pub fn neighbors(&self, idx: CellIdx) -> Neighbors {
        self.grid.neighbors(idx)
    }

    /// Mines the player has not accounted for: `total_mines - flags_placed`.
    /// Goes negative when the player over-flags, which is legal.
    #[must_use]
    pub fn remaining_mines(&self) -> i32 {
        i32::from(self.total_mines) - i32::from(self.flags_placed)
    }

    /// Every still-hidden (unflagged) cell. These are the solver's unknowns.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn hidden_cells(&self) -> Vec<CellIdx> {
        todo!("Phase 2: collect indices whose CellView is Hidden")
    }

    /// Every revealed numbered cell, paired with its number. These generate the
    /// solver's constraints.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn revealed_numbers(&self) -> Vec<(CellIdx, u8)> {
        todo!("Phase 2: collect (idx, adjacent_mines) for revealed cells")
    }

    /// Hidden cells that touch at least one revealed number — the "frontier"
    /// the CSP solver actually reasons about.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn frontier(&self) -> Vec<CellIdx> {
        todo!("Phase 2: hidden cells adjacent to a revealed number")
    }

    /// Hidden cells that touch no revealed number at all. Their probability is
    /// the uniform leftover density, not a CSP result.
    ///
    /// TODO(Phase 2): implement as `hidden_cells() - frontier()`.
    #[must_use]
    pub fn isolated(&self) -> Vec<CellIdx> {
        todo!("Phase 2: hidden cells with no revealed neighbour")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(width: u16, height: u16, mines: u16) -> BoardView {
        let grid = Grid::new(width, height);
        BoardView::new(grid, mines, 0, GameState::Ready, vec![CellView::Hidden; grid.len()])
    }

    #[test]
    fn remaining_mines_can_go_negative() {
        let grid = Grid::new(9, 9);
        let view =
            BoardView::new(grid, 10, 12, GameState::Playing, vec![CellView::Hidden; grid.len()]);
        assert_eq!(view.remaining_mines(), -2);
    }

    #[test]
    fn accessors_reflect_construction() {
        let view = blank(30, 16, 99);
        assert_eq!(view.width(), 30);
        assert_eq!(view.height(), 16);
        assert_eq!(view.total_mines(), 99);
        assert_eq!(view.len(), 480);
        assert_eq!(view.state(), GameState::Ready);
    }

    #[test]
    #[should_panic(expected = "cell buffer must match grid dimensions")]
    fn mismatched_cell_buffer_is_rejected() {
        let _ = BoardView::new(Grid::new(4, 4), 1, 0, GameState::Ready, vec![CellView::Hidden; 3]);
    }

    #[test]
    #[ignore = "Phase 2: implement BoardView::hidden_cells"]
    fn a_fresh_board_is_entirely_hidden() {
        let view = blank(9, 9, 10);
        assert_eq!(view.hidden_cells().len(), 81);
        assert!(view.revealed_numbers().is_empty());
        assert!(view.frontier().is_empty(), "no numbers means no frontier");
        assert_eq!(view.isolated().len(), 81);
    }

    #[test]
    #[ignore = "Phase 2: implement BoardView::frontier / isolated"]
    fn frontier_and_isolated_partition_the_hidden_cells() {
        // 5x5 with a single revealed "1" at the centre.
        let grid = Grid::new(5, 5);
        let mut cells = vec![CellView::Hidden; grid.len()];
        cells[12] = CellView::Revealed { adjacent_mines: 1 };
        let view = BoardView::new(grid, 3, 0, GameState::Playing, cells);

        let frontier = view.frontier();
        let isolated = view.isolated();
        assert_eq!(frontier.len(), 8, "the eight neighbours of the centre");
        assert_eq!(frontier.len() + isolated.len(), view.hidden_cells().len());
        assert!(frontier.iter().all(|i| !isolated.contains(i)));
    }

    #[test]
    #[ignore = "Phase 2: implement BoardView::revealed_numbers"]
    fn revealed_numbers_reports_each_open_cell() {
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; grid.len()];
        cells[0] = CellView::Revealed { adjacent_mines: 0 };
        cells[4] = CellView::Revealed { adjacent_mines: 2 };
        let view = BoardView::new(grid, 2, 0, GameState::Playing, cells);

        let mut numbers = view.revealed_numbers();
        numbers.sort_unstable();
        assert_eq!(numbers, vec![(0, 0), (4, 2)]);
    }
}
