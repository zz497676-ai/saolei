//! Deduction correctness on hand-built positions.
//!
//! Every board here is written out as ASCII so the expected answer is
//! verifiable by eye:
//!
//! ```text
//! .  hidden      F  flagged
//! _  revealed 0  1..8  revealed number
//! ```

use nexus_core::{BoardView, CellView, GameState, Grid, Pos};
use nexus_solver::{Budget, CspSolver, ProbabilityEngine, Reason, SolveMethod};

/// Parses an ASCII board into a view. Rows are separated by `/`.
fn board(ascii: &str, total_mines: u16) -> BoardView {
    let rows: Vec<&str> = ascii.split('/').collect();
    let height = rows.len() as u16;
    let width = rows[0].split_whitespace().count() as u16;

    let mut cells = Vec::with_capacity(usize::from(width) * usize::from(height));
    let mut flags = 0u16;
    for row in &rows {
        let tokens: Vec<&str> = row.split_whitespace().collect();
        assert_eq!(tokens.len(), usize::from(width), "ragged board: {ascii}");
        for token in tokens {
            cells.push(match token {
                "." => CellView::Hidden,
                "F" => {
                    flags += 1;
                    CellView::Flagged
                }
                "_" => CellView::Revealed { adjacent_mines: 0 },
                n => CellView::Revealed {
                    adjacent_mines: n.parse().unwrap_or_else(|_| panic!("bad token {n}")),
                },
            });
        }
    }
    BoardView::new(Grid::new(width, height), total_mines, flags, GameState::Playing, cells)
}

fn analyze(view: &BoardView) -> nexus_solver::ProbabilityMap {
    CspSolver::new(0xABCD).analyze(view, Budget::default())
}

fn probability_at(map: &nexus_solver::ProbabilityMap, x: u16, y: u16) -> f64 {
    map.verdict(Pos::new(x, y)).unwrap_or_else(|| panic!("no verdict for ({x}, {y})")).probability
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn a_number_equal_to_its_hidden_neighbour_count_marks_them_all_as_mines() {
    // The "1" at (1,1) has exactly one hidden neighbour, so it must be a mine.
    let view = board(
        "_ _ _ /\
         _ 1 . /\
         _ 1 . ",
        2,
    );
    let map = analyze(&view);

    assert!(map.certain_mines.contains(&Pos::new(2, 1)));
    assert_eq!(probability_at(&map, 2, 1), 1.0);
    assert_eq!(map.verdict(Pos::new(2, 1)).unwrap().reason, Reason::MustBeMine);
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn a_number_already_satisfied_by_flags_makes_the_rest_safe() {
    // The "1" at (1,1) is satisfied by the flag at (2,0); (2,1) and (2,2) are safe.
    let view = board(
        "_ _ F /\
         _ 1 . /\
         _ 1 . ",
        2,
    );
    let map = analyze(&view);

    assert!(map.certain_safe.contains(&Pos::new(2, 1)));
    assert_eq!(probability_at(&map, 2, 1), 0.0);
    assert_eq!(map.verdict(Pos::new(2, 1)).unwrap().reason, Reason::MustBeSafe);
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn the_classic_one_two_one_pattern_resolves_completely() {
    // 1-2-1 along a wall: the outer two cells are mines, the middle is safe.
    //
    //   _ _ _ _ _
    //   1 2 1 . .      <- reading the top row of hidden cells below
    //   . . . . .
    let view = board(
        "_ _ _ _ _ /\
         1 2 1 _ _ /\
         . . . _ _ ",
        2,
    );
    let map = analyze(&view);

    assert_eq!(probability_at(&map, 0, 2), 1.0, "(0,2) must be a mine");
    assert_eq!(probability_at(&map, 2, 2), 1.0, "(2,2) must be a mine");
    assert_eq!(probability_at(&map, 1, 2), 0.0, "(1,2) is the safe middle");
    assert!(map.has_certain_move());
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn the_one_one_wall_pattern_yields_a_safe_cell() {
    // Two adjacent 1s sharing cells: subset reduction proves the far cell safe.
    let view = board(
        "_ _ _ _ /\
         1 1 _ _ /\
         . . . _ ",
        1,
    );
    let map = analyze(&view);

    assert_eq!(probability_at(&map, 2, 2), 0.0, "the cell only the second 1 does not constrain");
    assert!(map.certain_safe.contains(&Pos::new(2, 2)));
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn constrained_but_undecidable_cells_get_a_fractional_probability() {
    // A lone "1" with two hidden neighbours: each is a mine with probability 0.5.
    let view = board(
        "_ _ _ /\
         _ 1 _ /\
         . . _ ",
        1,
    );
    let map = analyze(&view);

    assert!((probability_at(&map, 0, 2) - 0.5).abs() < 1e-9);
    assert!((probability_at(&map, 1, 2) - 0.5).abs() < 1e-9);
    assert!(!map.has_certain_move(), "nothing is provable here");
    assert!(map.best_move.is_some(), "but a least-bad guess still exists");
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn the_global_mine_budget_decides_the_endgame() {
    // Two hidden cells left, one mine unaccounted for. Neither is adjacent to a
    // number, so only the global count can produce the 0.5 — this is the step
    // naive per-component solvers get wrong.
    let view = board(
        "_ _ _ /\
         _ _ _ /\
         . . _ ",
        1,
    );
    let map = analyze(&view);

    assert!((probability_at(&map, 0, 2) - 0.5).abs() < 1e-9);
    assert!((probability_at(&map, 1, 2) - 0.5).abs() < 1e-9);
    assert_eq!(map.verdict(Pos::new(0, 2)).unwrap().reason, Reason::Isolated);
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn all_remaining_cells_are_mines_when_the_count_says_so() {
    let view = board(
        "_ _ _ /\
         _ _ _ /\
         . . _ ",
        2,
    );
    let map = analyze(&view);

    assert_eq!(probability_at(&map, 0, 2), 1.0);
    assert_eq!(probability_at(&map, 1, 2), 1.0);
    assert_eq!(map.certain_mines.len(), 2);
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn probabilities_within_a_component_sum_to_its_expected_mine_count() {
    let view = board(
        "_ _ _ _ /\
         1 2 1 _ /\
         . . . _ ",
        2,
    );
    let map = analyze(&view);

    let sum: f64 = [(0, 2), (1, 2), (2, 2)].iter().map(|&(x, y)| probability_at(&map, x, y)).sum();
    assert!((sum - 2.0).abs() < 1e-9, "expected 2 mines across the frontier, got {sum}");
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn every_probability_is_a_valid_probability() {
    let view = board(
        "_ 1 . . /\
         1 2 . . /\
         . . . . /\
         . . . . ",
        4,
    );
    let map = analyze(&view);

    assert!(!map.verdicts.is_empty());
    for v in &map.verdicts {
        assert!((0.0..=1.0).contains(&v.probability), "{v:?} is out of range");
        assert!(v.probability.is_finite());
    }
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn small_components_are_solved_exactly_not_sampled() {
    let view = board(
        "_ _ _ /\
         _ 1 _ /\
         . . _ ",
        1,
    );
    let map = analyze(&view);

    assert!(!map.used_sampling, "a 2-cell component must not fall back to Monte Carlo");
    assert!(map
        .verdicts
        .iter()
        .all(|v| v.method == SolveMethod::Exact || v.reason == Reason::Isolated));
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn an_over_flagged_board_reports_a_contradiction_instead_of_panicking() {
    // The "1" is surrounded by two flags — impossible.
    let view = board(
        "F _ _ /\
         _ 1 _ /\
         _ _ F ",
        2,
    );
    let map = analyze(&view);
    assert!(map.verdicts.iter().any(|v| v.reason == Reason::Contradiction));
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn a_fresh_board_gives_every_cell_the_uniform_density() {
    let grid = Grid::new(9, 9);
    let view = BoardView::new(grid, 10, 0, GameState::Ready, vec![CellView::Hidden; 81]);
    let map = analyze(&view);

    let expected = 10.0 / 81.0;
    for v in &map.verdicts {
        assert!((v.probability - expected).abs() < 1e-9, "{v:?}");
        assert_eq!(v.reason, Reason::Isolated);
    }
}

#[test]
#[ignore = "Phase 2: implement the CSP pipeline"]
fn analysis_is_deterministic_for_a_given_seed() {
    let view = board(
        "_ 1 . . /\
         1 2 . . /\
         . . . . /\
         . . . . ",
        4,
    );
    let budget = Budget::default();
    let a = CspSolver::new(77).analyze(&view, budget);
    let b = CspSolver::new(77).analyze(&view, budget);
    assert_eq!(a.verdicts, b.verdicts);
}
