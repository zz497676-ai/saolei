//! ARCH.md rule 2: analysis must fit inside a 60fps frame, on every board the
//! game can produce. These are the tests that keep the dual-engine machinery
//! honest — without them there is no pressure to decompose or to fall back to
//! sampling.

use std::time::Instant;

use nexus_core::{
    Action, BoardView, CellView, Difficulty, Engine, GameState, Grid, MinesweeperEngine, Pos,
};
use nexus_solver::{
    choose_method, decompose, Budget, Component, CspSolver, ProbabilityEngine, EXACT_THRESHOLD,
};

/// Plays a scripted opening on an Expert board to reach a realistic mid-game
/// position with a long, tangled frontier.
fn expert_midgame(seed: u64) -> BoardView {
    let mut engine = MinesweeperEngine::new(Difficulty::EXPERT, seed).expect("expert is valid");
    engine.apply(Action::Reveal(Pos::new(15, 8))).expect("first reveal");

    for x in (0..30).step_by(3) {
        for y in (0..16).step_by(3) {
            if engine.state().is_over() {
                return engine.view();
            }
            let pos = Pos::new(x, y);
            if engine.view().at(pos).is_some_and(|c| c.is_hidden()) {
                let _ = engine.apply(Action::Reveal(pos));
            }
        }
    }
    engine.view()
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn analysis_of_an_expert_midgame_fits_in_one_frame() {
    let view = expert_midgame(2024);
    let mut solver = CspSolver::new(1);

    // Warm up once, then measure — the first call may fault in allocations.
    let _ = solver.analyze(&view, Budget::default());

    let start = Instant::now();
    let map = solver.analyze(&view, Budget::default());
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_micros() < 16_000,
        "analysis took {elapsed:?}, over the 16ms frame budget (rule 2)"
    );
    assert!(map.elapsed_micros > 0, "the solver should report its own timing");
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn a_full_expert_board_is_analyzed_quickly() {
    // 480 unknowns, zero constraints: this must not attempt any enumeration.
    let grid = Grid::new(30, 16);
    let view = BoardView::new(grid, 99, 0, GameState::Ready, vec![CellView::Hidden; 480]);

    let start = Instant::now();
    let map = CspSolver::new(1).analyze(&view, Budget::default());
    assert!(start.elapsed().as_micros() < 16_000);
    assert_eq!(map.verdicts.len(), 480);
}

#[test]
#[ignore = "Phase 2: implement decompose"]
fn a_realistic_board_decomposes_into_small_components() {
    // The whole point of rule 2: real frontiers fragment. If this ever fails,
    // the exact solver is being handed problems it cannot afford.
    let view = expert_midgame(7);
    let set = nexus_solver::build(&view);
    let components = decompose(&set);

    assert!(!components.is_empty(), "a mid-game board should have a frontier");
    let largest = components.iter().map(Component::size).max().unwrap_or(0);
    assert!(
        largest <= 64,
        "largest component has {largest} cells; decomposition is not fragmenting the frontier"
    );
}

#[test]
#[ignore = "Phase 2: implement decompose"]
fn oversized_components_are_routed_to_monte_carlo() {
    let view = expert_midgame(11);
    let set = nexus_solver::build(&view);
    let budget = Budget::default();

    for component in decompose(&set) {
        let method = choose_method(&component, budget.exact_threshold, budget.mc_samples);
        if component.size() > EXACT_THRESHOLD {
            assert!(!method.is_exact(), "{}-cell component must be sampled", component.size());
        } else {
            assert!(method.is_exact());
        }
    }
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn sampling_converges_towards_the_exact_answer() {
    // Solve one position twice: once forced exact, once forced to sample. The
    // estimates should agree to within sampling noise.
    let view = expert_midgame(3);

    let exact = CspSolver::new(1)
        .analyze(&view, Budget { exact_threshold: usize::MAX, ..Budget::default() });
    let sampled = CspSolver::new(1)
        .analyze(&view, Budget { exact_threshold: 0, mc_samples: 200_000, ..Budget::default() });

    for v in &exact.verdicts {
        let s = sampled.verdict(v.pos).expect("same cells analyzed");
        assert!(
            (v.probability - s.probability).abs() < 0.05,
            "{:?}: exact {} vs sampled {}",
            v.pos,
            v.probability,
            s.probability
        );
    }
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn every_hidden_cell_receives_exactly_one_verdict() {
    let view = expert_midgame(5);
    let map = CspSolver::new(1).analyze(&view, Budget::default());

    let hidden = view.hidden_cells().len();
    assert_eq!(map.verdicts.len(), hidden, "one verdict per hidden cell, no duplicates");

    let mut seen: Vec<Pos> = map.verdicts.iter().map(|v| v.pos).collect();
    seen.sort_unstable();
    let before = seen.len();
    seen.dedup();
    assert_eq!(seen.len(), before, "duplicate verdicts");
}
