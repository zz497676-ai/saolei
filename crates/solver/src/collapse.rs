//! The solver's implementation of `nexus-core`'s [`Collapser`] contract.
//!
//! This is the only place in the codebase allowed to *choose* a mine layout
//! mid-game, and it is bound by ARCH.md rule 1: every layout it returns must
//! satisfy every number the player has already seen. `nexus-core` re-validates
//! the result regardless, so a bug here degrades to "the board stops
//! collapsing" rather than to an inconsistent game.

use nexus_core::{CollapseRequest, Collapser, MineLayout, Rng64};

use crate::probability::CspSolver;

/// Samples a fresh layout from the current constraint solution space.
#[derive(Debug, Default)]
pub struct CspCollapser {
    solver: CspSolver,
    rng: Rng64,
}

impl CspCollapser {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { solver: CspSolver::new(seed), rng: Rng64::new(seed ^ 0xA5A5_A5A5_A5A5_A5A5) }
    }

    /// Exposed so a session can snapshot the collapser's PRNG alongside the
    /// engine's.
    #[must_use]
    pub fn rng_state(&self) -> u64 {
        self.rng.state()
    }

    /// The solver used to sample the solution space.
    #[must_use]
    pub fn solver(&self) -> &CspSolver {
        &self.solver
    }
}

impl Collapser for CspCollapser {
    /// Phase 2 implementation sketch:
    ///
    /// 1. Build and decompose the constraint set from `req.view`, exactly as
    ///    [`crate::probability::ProbabilityEngine::analyze`] does.
    /// 2. Sample one satisfying assignment for the frontier, honouring the
    ///    global mine budget, then distribute the leftover mines uniformly
    ///    across the isolated cells.
    /// 3. Apply [`nexus_core::CollapseBias`]:
    ///    - [`nexus_core::CollapseBias::Fair`] — accept the first uniform sample.
    ///    - [`nexus_core::CollapseBias::Merciful`] — resample up to a bounded number of
    ///      times, preferring assignments where `req.target` is safe.
    ///    - [`nexus_core::CollapseBias::Cruel`] — likewise, preferring a mine on
    ///      `req.target`.
    ///
    ///    A bias must never manufacture an assignment outside the solution
    ///    space; if no sample matches the bias within the retry budget, return
    ///    the last valid one. Rule 1 outranks the narrative.
    /// 4. Return `None` when the constraints are unsatisfiable or the search
    ///    budget is exhausted. `None` means "keep the current layout", which is
    ///    always sound.
    ///
    /// TODO(Phase 2): implement.
    fn collapse(&mut self, req: CollapseRequest) -> Option<MineLayout> {
        let _ = req;
        todo!("Phase 2: sample a biased-but-legal layout from the solution space")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{BoardView, CellView, CollapseBias, GameState, Grid, Pos};

    fn request(bias: CollapseBias) -> CollapseRequest {
        // 3x3 with the centre showing "1" and one mine on the board.
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; 9];
        cells[4] = CellView::Revealed { adjacent_mines: 1 };
        CollapseRequest {
            view: BoardView::new(grid, 1, 0, GameState::Playing, cells),
            target: Pos::new(0, 0),
            bias,
            seed: 4242,
        }
    }

    #[test]
    fn a_new_collapser_is_seeded_deterministically() {
        assert_eq!(CspCollapser::new(1).rng_state(), CspCollapser::new(1).rng_state());
        assert_ne!(CspCollapser::new(1).rng_state(), CspCollapser::new(2).rng_state());
    }

    #[test]
    #[ignore = "Phase 2: implement CspCollapser::collapse"]
    fn a_fair_collapse_produces_a_consistent_layout() {
        let req = request(CollapseBias::Fair);
        let view = req.view.clone();
        let layout = CspCollapser::new(1).collapse(req).expect("a solution exists");

        assert_eq!(layout.count(), 1);
        layout.validate_against(&view).expect("rule 1: collapse must stay in the solution space");
    }

    #[test]
    #[ignore = "Phase 2: implement CspCollapser::collapse"]
    fn every_bias_still_respects_the_constraints() {
        for bias in [CollapseBias::Fair, CollapseBias::Merciful, CollapseBias::Cruel] {
            let req = request(bias);
            let view = req.view.clone();
            let layout = CspCollapser::new(9).collapse(req).expect("a solution exists");
            layout
                .validate_against(&view)
                .unwrap_or_else(|e| panic!("{bias:?} produced an illegal layout: {e}"));
        }
    }

    #[test]
    #[ignore = "Phase 2: implement CspCollapser::collapse"]
    fn collapse_is_deterministic_for_a_given_seed() {
        let a = CspCollapser::new(5).collapse(request(CollapseBias::Fair));
        let b = CspCollapser::new(5).collapse(request(CollapseBias::Fair));
        assert_eq!(a, b);
    }

    #[test]
    #[ignore = "Phase 2: implement CspCollapser::collapse"]
    fn an_unsatisfiable_board_yields_none_rather_than_a_bad_layout() {
        // Centre says "0" but the board declares 8 mines, all of which would
        // have to sit next to it. No assignment satisfies this.
        let grid = Grid::new(3, 3);
        let mut cells = vec![CellView::Hidden; 9];
        cells[4] = CellView::Revealed { adjacent_mines: 0 };
        let req = CollapseRequest {
            view: BoardView::new(grid, 8, 0, GameState::Playing, cells),
            target: Pos::new(0, 0),
            bias: CollapseBias::Fair,
            seed: 1,
        };
        assert_eq!(CspCollapser::new(1).collapse(req), None);
    }
}
