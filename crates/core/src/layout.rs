//! Mine layouts and the constraint-collapse contract.
//!
//! This module is where ARCH.md rule 1 ("no fabricating mines mid-game") is
//! enforced. Two mechanisms, both of which make it structurally impossible for
//! the engine to invent a mine out of thin air:
//!
//! 1. **Deferred placement.** In [`crate::GameState::Ready`] no mines exist. They are
//!    placed on the first reveal, excluding the clicked cell and its eight
//!    neighbours. This is information-theoretically unimpeachable: before the
//!    first click the player knows nothing, so any layout is as legitimate as
//!    any other.
//!
//! 2. **Constraint-bounded collapse.** In [`LayoutPolicy::Collapsing`] the board
//!    may be re-drawn between moves, but only from the set of layouts that
//!    satisfy *every number the player has already seen*. `nexus-core` does not
//!    know how to search that space — it defines the [`Collapser`] trait and
//!    `nexus-solver` implements it. Crucially the engine re-checks whatever
//!    comes back with [`MineLayout::validate_against`] before adopting it, so a
//!    buggy or malicious collapser cannot corrupt the game's logic.

use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::error::LayoutViolation;
use crate::geometry::{CellIdx, Grid, Pos};
use crate::view::BoardView;

/// How the engine decides where mines are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum LayoutPolicy {
    /// Classic minesweeper: mines are fixed at the first reveal and never move.
    #[default]
    FixedAfterFirstClick,
    /// Board re-collapses within the current solution space on each reveal.
    /// Requires a [`Collapser`]; without one the engine falls back to
    /// [`LayoutPolicy::FixedAfterFirstClick`].
    Collapsing,
}

/// A complete mine assignment for a board. Value semantics, no lifetimes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MineLayout {
    mines: Vec<bool>,
}

impl MineLayout {
    /// An all-clear layout of `len` cells.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        Self { mines: vec![false; len] }
    }

    /// Builds a layout from an explicit mine mask. Mostly useful in tests.
    #[must_use]
    pub fn from_mask(mines: Vec<bool>) -> Self {
        Self { mines }
    }

    /// Builds a layout by marking the given indices as mines.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn from_indices(len: usize, indices: &[CellIdx]) -> Self {
        let _ = (len, indices);
        todo!("Phase 2: set the given indices in an all-clear mask")
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.mines.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mines.is_empty()
    }

    #[must_use]
    pub fn is_mine(&self, idx: CellIdx) -> bool {
        self.mines.get(idx).copied().unwrap_or(false)
    }

    #[must_use]
    pub fn mask(&self) -> &[bool] {
        &self.mines
    }

    /// Number of mines in the layout.
    #[must_use]
    pub fn count(&self) -> u16 {
        // Boards are bounded well below u16::MAX cells.
        self.mines.iter().filter(|m| **m).count() as u16
    }

    /// Adjacent mine count for `idx` under this layout.
    ///
    /// TODO(Phase 2): implement using [`Grid::neighbors`].
    #[must_use]
    pub fn adjacent_mines(&self, grid: Grid, idx: CellIdx) -> u8 {
        let _ = (grid, idx);
        todo!("Phase 2: count mines among the neighbours of idx")
    }

    /// **The rule-1 gatekeeper.**
    ///
    /// Verifies that this layout is consistent with everything the player can
    /// already see:
    ///
    /// - the layout covers exactly `view.len()` cells,
    /// - it contains exactly `view.total_mines()` mines,
    /// - no revealed cell sits on a mine,
    /// - every revealed number equals this layout's adjacent mine count.
    ///
    /// The engine calls this before adopting *any* layout, including ones
    /// produced by its own placement routine. Nothing else in the codebase is
    /// allowed to write mine bits without passing through here.
    ///
    /// TODO(Phase 2): implement, returning the first violation found.
    pub fn validate_against(&self, view: &BoardView) -> Result<(), LayoutViolation> {
        let _ = view;
        todo!("Phase 2: validate size, mine count, and every revealed number")
    }
}

/// Whether a collapse should favour the player, punish them, or stay neutral.
///
/// This is the knob the narrative layer plays with. Even `Cruel` may only pick
/// among layouts that are already consistent with the player's information —
/// it changes *which* legal universe is chosen, never the laws of physics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum CollapseBias {
    /// Sample uniformly from the solution space. Statistically identical to
    /// classic minesweeper.
    #[default]
    Fair,
    /// Prefer solutions in which the target cell is safe.
    Merciful,
    /// Prefer solutions in which the target cell is a mine.
    Cruel,
}

/// Everything a [`Collapser`] needs, passed by value.
#[derive(Clone, Debug)]
pub struct CollapseRequest {
    /// What the player currently knows. Note this is the *sanitized* view — a
    /// collapser reasons from public information only.
    pub view: BoardView,
    /// The cell the player is about to reveal.
    pub target: Pos,
    /// Requested bias.
    pub bias: CollapseBias,
    /// Seed for the collapser's own sampling, so collapses stay reproducible.
    pub seed: u64,
}

/// Chooses a mine layout from the current constraint solution space.
///
/// Implemented by `nexus-solver`. `Send + Sync` so the MCP server can share one
/// behind an `Arc<Mutex<_>>` across tokio worker threads.
pub trait Collapser: Send + Sync + std::fmt::Debug {
    /// Returns a layout that satisfies every constraint implied by
    /// `req.view`, contains exactly `req.view.total_mines()` mines, and honours
    /// `req.bias` as far as the solution space allows.
    ///
    /// Returning `None` means "no valid assignment exists" (or the search
    /// budget ran out); the engine must then keep its current layout. Returning
    /// an inconsistent layout is a contract violation and will be caught and
    /// rejected by [`MineLayout::validate_against`].
    fn collapse(&mut self, req: CollapseRequest) -> Option<MineLayout>;
}

/// Shared handle to a collapser. `Arc` rather than a borrow, per ARCH.md rule 3.
pub type SharedCollapser = Arc<std::sync::Mutex<dyn Collapser>>;

/// Places `mines` mines uniformly at random, avoiding every index in `safe`.
///
/// This is the [`LayoutPolicy::FixedAfterFirstClick`] placement routine, run
/// exactly once per game on the first reveal. `safe` is the clicked cell plus
/// its neighbours.
///
/// TODO(Phase 2): implement using [`crate::rng::Rng64::sample_indices`] over
/// the candidate set. Must place exactly `mines` mines, or as many as fit if
/// the safe zone leaves fewer candidates.
#[must_use]
pub fn place_mines(
    grid: Grid,
    mines: u16,
    safe: &[CellIdx],
    rng: &mut crate::rng::Rng64,
) -> MineLayout {
    let _ = (grid, mines, safe, rng);
    todo!("Phase 2: uniform placement over cells not in the safe zone")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CellView;
    use crate::game::GameState;
    use crate::rng::Rng64;

    #[test]
    fn empty_layout_has_no_mines() {
        let layout = MineLayout::empty(81);
        assert_eq!(layout.len(), 81);
        assert_eq!(layout.count(), 0);
        assert!(!layout.is_mine(0));
    }

    #[test]
    fn from_mask_counts_mines() {
        let layout = MineLayout::from_mask(vec![true, false, true, true]);
        assert_eq!(layout.count(), 3);
        assert!(layout.is_mine(2));
        assert!(!layout.is_mine(1));
    }

    #[test]
    fn out_of_range_index_is_not_a_mine() {
        assert!(!MineLayout::empty(4).is_mine(99));
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::from_indices"]
    fn from_indices_marks_exactly_those_cells() {
        let layout = MineLayout::from_indices(9, &[0, 4, 8]);
        assert_eq!(layout.count(), 3);
        assert!(layout.is_mine(0) && layout.is_mine(4) && layout.is_mine(8));
        assert!(!layout.is_mine(1));
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::adjacent_mines"]
    fn adjacent_mines_counts_the_eight_neighbours() {
        // 3x3, mines in the four corners; the centre sees all four.
        let grid = Grid::new(3, 3);
        let layout = MineLayout::from_indices(9, &[0, 2, 6, 8]);
        assert_eq!(layout.adjacent_mines(grid, 4), 4);
        assert_eq!(layout.adjacent_mines(grid, 1), 2);
        assert_eq!(layout.adjacent_mines(grid, 0), 0, "a mine does not count itself");
    }

    #[test]
    #[ignore = "Phase 2: implement place_mines"]
    fn placement_respects_the_safe_zone_and_mine_budget() {
        let grid = Grid::new(9, 9);
        let mut rng = Rng64::new(1234);
        let safe = [0, 1, 9, 10];
        let layout = place_mines(grid, 10, &safe, &mut rng);

        assert_eq!(layout.count(), 10);
        for idx in safe {
            assert!(!layout.is_mine(idx), "safe zone cell {idx} got a mine");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement place_mines"]
    fn placement_is_deterministic_per_seed() {
        let grid = Grid::new(9, 9);
        let a = place_mines(grid, 10, &[40], &mut Rng64::new(7));
        let b = place_mines(grid, 10, &[40], &mut Rng64::new(7));
        assert_eq!(a, b);
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::validate_against (rule 1 gatekeeper)"]
    fn validate_accepts_a_consistent_layout() {
        // 3x3, one mine at index 8; the centre correctly shows "1".
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; 9];
        cells[4] = CellView::Revealed { adjacent_mines: 1 };
        let view = BoardView::new(grid, 1, 0, GameState::Playing, cells);

        assert!(MineLayout::from_indices(9, &[8]).validate_against(&view).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::validate_against (rule 1 gatekeeper)"]
    fn validate_rejects_a_layout_that_contradicts_a_revealed_number() {
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; 9];
        cells[4] = CellView::Revealed { adjacent_mines: 1 };
        let view = BoardView::new(grid, 1, 0, GameState::Playing, cells);

        // The centre says "1" but this layout puts two mines next to it.
        let err = MineLayout::from_mask({
            let mut m = vec![false; 9];
            m[0] = true;
            m[8] = true;
            m
        })
        .validate_against(&view)
        .expect_err("two mines next to a '1' must be rejected");
        assert!(matches!(
            err,
            LayoutViolation::MineCountMismatch { .. } | LayoutViolation::NumberContradiction { .. }
        ));
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::validate_against (rule 1 gatekeeper)"]
    fn validate_rejects_a_mine_under_a_revealed_cell() {
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; 9];
        cells[4] = CellView::Revealed { adjacent_mines: 0 };
        let view = BoardView::new(grid, 1, 0, GameState::Playing, cells);

        assert_eq!(
            MineLayout::from_indices(9, &[4]).validate_against(&view),
            Err(LayoutViolation::MineUnderRevealedCell(Pos::new(1, 1)))
        );
    }

    #[test]
    #[ignore = "Phase 2: implement MineLayout::validate_against (rule 1 gatekeeper)"]
    fn validate_rejects_wrong_size_and_wrong_mine_count() {
        let grid = Grid::new(3, 3);
        let view = BoardView::new(grid, 2, 0, GameState::Playing, vec![CellView::Hidden; 9]);

        assert!(matches!(
            MineLayout::empty(4).validate_against(&view),
            Err(LayoutViolation::SizeMismatch { found: 4, expected: 9 })
        ));
        assert!(matches!(
            MineLayout::from_indices(9, &[0]).validate_against(&view),
            Err(LayoutViolation::MineCountMismatch { found: 1, expected: 2 })
        ));
    }
}
