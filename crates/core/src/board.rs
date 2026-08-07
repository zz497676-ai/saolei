//! The privileged board. Only this type may read or write mine bits.

use crate::cell::{Cell, CellState};
use crate::error::EngineError;
use crate::game::{Difficulty, GameState};
use crate::geometry::{CellIdx, Grid, Neighbors, Pos};
use crate::layout::MineLayout;
use crate::view::BoardView;

/// Tallies used for win detection and the status bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoardCounts {
    pub hidden: usize,
    pub flagged: usize,
    pub revealed: usize,
    pub mines: usize,
}

/// The full board, mine bits included.
///
/// Never leaves `nexus-core` as-is: callers get [`Board::view`] instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    grid: Grid,
    total_mines: u16,
    cells: Vec<Cell>,
    mines_placed: bool,
}

impl Board {
    /// Allocates an all-hidden board with no mines yet placed.
    pub fn new(difficulty: Difficulty) -> Result<Self, EngineError> {
        difficulty.validate()?;
        let grid = Grid::new(difficulty.width, difficulty.height);
        Ok(Self {
            grid,
            total_mines: difficulty.mines,
            cells: vec![Cell::default(); grid.len()],
            mines_placed: false,
        })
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
    pub const fn mines_placed(&self) -> bool {
        self.mines_placed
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
    pub fn difficulty(&self) -> Difficulty {
        Difficulty::new(self.width(), self.height(), self.total_mines)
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

    #[must_use]
    pub fn cell(&self, idx: CellIdx) -> Option<&Cell> {
        self.cells.get(idx)
    }

    // Used by the Phase 2 engine implementations; drop the `allow` then.
    #[allow(dead_code)]
    pub(crate) fn cell_mut(&mut self, idx: CellIdx) -> Option<&mut Cell> {
        self.cells.get_mut(idx)
    }

    /// Resolves a position to an index, producing a structured error rather
    /// than `None` so callers can propagate it straight to the MCP layer.
    pub fn resolve(&self, pos: Pos) -> Result<CellIdx, EngineError> {
        self.grid.idx(pos).ok_or(EngineError::OutOfBounds {
            x: pos.x,
            y: pos.y,
            width: self.width(),
            height: self.height(),
        })
    }

    /// Adopts a mine layout and recomputes every adjacency number.
    ///
    /// This is the *only* way mine bits are ever written. Callers must have
    /// validated the layout with [`MineLayout::validate_against`] first — see
    /// ARCH.md rule 1.
    ///
    /// TODO(Phase 2): implement — write `is_mine` from the mask, then set each
    /// cell's `adjacent_mines`, then set `mines_placed = true`.
    pub fn apply_layout(&mut self, layout: &MineLayout) -> Result<(), EngineError> {
        let _ = layout;
        todo!("Phase 2: write mine bits and recompute adjacency numbers")
    }

    /// Current tallies.
    ///
    /// TODO(Phase 2): implement in a single pass over `cells`.
    #[must_use]
    pub fn counts(&self) -> BoardCounts {
        todo!("Phase 2: tally hidden / flagged / revealed / mines")
    }

    /// `true` when every non-mine cell has been revealed. Flags are irrelevant:
    /// classic minesweeper does not require flagging every mine to win.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn is_cleared(&self) -> bool {
        todo!("Phase 2: revealed count == cells - mines")
    }

    /// Projects the board into the sanitized snapshot other crates consume.
    ///
    /// While the game is playable, hidden cells project to
    /// [`crate::CellView::Hidden`] regardless of their mine bit. Once the game is
    /// over, the post-mortem is revealed: mines become [`crate::CellView::Mine`], the
    /// fatal cell [`crate::CellView::Detonated`], and wrong flags
    /// [`crate::CellView::MisplacedFlag`].
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn view(&self, state: GameState) -> BoardView {
        let _ = state;
        todo!("Phase 2: project Cell -> CellView, honouring the post-mortem rules")
    }

    /// Sets a cell's state. Crate-internal; the engine owns the transitions.
    #[allow(dead_code)]
    pub(crate) fn set_state(&mut self, idx: CellIdx, state: CellState) {
        if let Some(cell) = self.cell_mut(idx) {
            cell.set_state(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CellView;

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn new_allocates_an_all_hidden_board() {
        let board = Board::new(Difficulty::BEGINNER).expect("beginner is valid");
        assert_eq!(board.len(), 81);
        assert_eq!(board.total_mines(), 10);
        assert!(!board.mines_placed());
        assert!(board.cell(0).expect("cell 0").is_hidden());
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn new_rejects_an_impossible_difficulty() {
        assert!(Board::new(Difficulty::new(4, 4, 16)).is_err());
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::idx + Difficulty::validate"]
    fn resolve_reports_out_of_bounds_with_dimensions() {
        let board = Board::new(Difficulty::BEGINNER).unwrap();
        assert_eq!(
            board.resolve(Pos::new(9, 0)),
            Err(EngineError::OutOfBounds { x: 9, y: 0, width: 9, height: 9 })
        );
        assert_eq!(board.resolve(Pos::new(8, 8)), Ok(80));
    }

    #[test]
    #[ignore = "Phase 2: implement Board::apply_layout"]
    fn apply_layout_recomputes_adjacency() {
        let mut board = Board::new(Difficulty::new(3, 3, 4)).unwrap();
        board.apply_layout(&MineLayout::from_indices(9, &[0, 2, 6, 8])).unwrap();

        assert!(board.mines_placed());
        assert_eq!(board.cell(4).unwrap().adjacent_mines(), 4);
        assert_eq!(board.cell(1).unwrap().adjacent_mines(), 2);
        assert!(board.cell(0).unwrap().is_mine());
    }

    #[test]
    #[ignore = "Phase 2: implement Board::counts / is_cleared"]
    fn a_fresh_board_is_not_cleared() {
        let board = Board::new(Difficulty::BEGINNER).unwrap();
        let counts = board.counts();
        assert_eq!(counts.hidden, 81);
        assert_eq!(counts.revealed, 0);
        assert!(!board.is_cleared());
    }

    #[test]
    #[ignore = "Phase 2: implement Board::view"]
    fn view_hides_mines_while_the_game_is_live() {
        let mut board = Board::new(Difficulty::new(3, 3, 1)).unwrap();
        board.apply_layout(&MineLayout::from_indices(9, &[8])).unwrap();

        let view = board.view(GameState::Playing);
        assert!(view.cells().iter().all(|c| *c == CellView::Hidden), "no leaks while playing");
    }

    #[test]
    #[ignore = "Phase 2: implement Board::view"]
    fn view_reveals_the_post_mortem_after_a_loss() {
        let mut board = Board::new(Difficulty::new(3, 3, 1)).unwrap();
        board.apply_layout(&MineLayout::from_indices(9, &[8])).unwrap();

        let view = board.view(GameState::Lost { detonated: Pos::new(2, 2) });
        assert_eq!(view.cell(8), Some(CellView::Detonated));
    }
}
