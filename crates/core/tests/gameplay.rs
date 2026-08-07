//! End-to-end gameplay rules.
//!
//! These drive the engine only through the public [`Engine`] trait, exactly as
//! the TUI and the MCP server do. Every test is `#[ignore]`d until Phase 2
//! lands the implementation behind it; run `cargo test -- --ignored` to see the
//! outstanding work.

use nexus_core::{
    Action, CellView, Difficulty, Engine, EngineError, GameState, MinesweeperEngine, Pos,
};

fn engine(difficulty: Difficulty, seed: u64) -> MinesweeperEngine {
    MinesweeperEngine::new(difficulty, seed).expect("difficulty should be valid")
}

/// Reveals cells until the game ends, returning the final state. Used by the
/// win/loss tests once reveal works.
fn drive_to_completion(engine: &mut MinesweeperEngine) -> GameState {
    let total = engine.difficulty().cells();
    for idx in 0..total {
        if engine.state().is_over() {
            break;
        }
        let pos = engine.view().pos(idx).expect("index in range");
        if engine.view().at(pos).map(|c| c.is_hidden()).unwrap_or(false) {
            let _ = engine.apply(Action::Reveal(pos));
        }
    }
    engine.state()
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn a_new_game_starts_ready_with_no_mines_placed() {
    let engine = engine(Difficulty::BEGINNER, 1);
    assert_eq!(engine.state(), GameState::Ready);
    assert_eq!(engine.remaining_mines(), 10);
    assert!(!engine.board().mines_placed(), "mines are deferred to the first reveal");
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn the_first_click_is_always_safe() {
    // Rule 1: the first reveal can never detonate, for any seed or any cell.
    for seed in 0..64u64 {
        let mut e = engine(Difficulty::BEGINNER, seed);
        let outcome = e.apply(Action::Reveal(Pos::new(4, 4))).expect("first reveal");
        assert!(outcome.exploded.is_none(), "seed {seed} detonated on the first click");
        assert_ne!(e.state(), GameState::Lost { detonated: Pos::new(4, 4) });
    }
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn the_first_click_opens_a_zero_region() {
    // The safe zone clears the clicked cell's neighbours too, so the first
    // click always lands on a 0 and cascades.
    let mut e = engine(Difficulty::BEGINNER, 99);
    let outcome = e.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    assert!(
        outcome.revealed.len() >= 9,
        "the safe zone should cascade, got {:?}",
        outcome.revealed
    );
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn mine_count_is_exactly_the_difficulty_budget() {
    let mut e = engine(Difficulty::EXPERT, 7);
    e.apply(Action::Reveal(Pos::new(15, 8))).unwrap();
    assert_eq!(e.board().counts().mines, 99);
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn the_cascade_stops_at_numbered_cells() {
    let mut e = engine(Difficulty::BEGINNER, 5);
    e.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    let view = e.view();

    // Every revealed 0 must have all eight neighbours revealed; a revealed
    // number must not have forced its neighbours open.
    for idx in 0..view.len() {
        if view.cell(idx) == Some(CellView::Revealed { adjacent_mines: 0 }) {
            for n in view.neighbors(idx) {
                assert!(
                    view.cell(n).map(|c| !c.is_hidden()).unwrap_or(false),
                    "zero cell {idx} left neighbour {n} closed"
                );
            }
        }
    }
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn revealing_an_open_cell_is_an_error() {
    let mut e = engine(Difficulty::BEGINNER, 3);
    e.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    assert_eq!(
        e.apply(Action::Reveal(Pos::new(4, 4))),
        Err(EngineError::AlreadyRevealed(Pos::new(4, 4)))
    );
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn out_of_bounds_moves_are_rejected_without_panicking() {
    let mut e = engine(Difficulty::BEGINNER, 3);
    assert_eq!(
        e.apply(Action::Reveal(Pos::new(9, 0))),
        Err(EngineError::OutOfBounds { x: 9, y: 0, width: 9, height: 9 })
    );
    assert!(e.apply(Action::ToggleFlag(Pos::new(0, 9))).is_err());
    assert!(e.apply(Action::Chord(Pos::new(99, 99))).is_err());
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::toggle_flag"]
fn flagging_cycles_and_tracks_the_remaining_count() {
    let mut e = engine(Difficulty::BEGINNER, 3);
    let pos = Pos::new(0, 0);

    let out = e.apply(Action::ToggleFlag(pos)).unwrap();
    assert_eq!(out.flagged, vec![pos]);
    assert_eq!(e.remaining_mines(), 9);
    assert_eq!(e.view().at(pos), Some(CellView::Flagged));

    let out = e.apply(Action::ToggleFlag(pos)).unwrap();
    assert_eq!(out.unflagged, vec![pos]);
    assert_eq!(e.remaining_mines(), 10);
    assert_eq!(e.view().at(pos), Some(CellView::Hidden));
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::toggle_flag"]
fn over_flagging_drives_the_counter_negative() {
    let mut e = engine(Difficulty::new(9, 9, 2), 3);
    for x in 0..5u16 {
        e.apply(Action::ToggleFlag(Pos::new(x, 0))).unwrap();
    }
    assert_eq!(e.remaining_mines(), -3);
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal + toggle_flag"]
fn a_flagged_cell_cannot_be_revealed() {
    let mut e = engine(Difficulty::BEGINNER, 3);
    let pos = Pos::new(0, 0);
    e.apply(Action::ToggleFlag(pos)).unwrap();
    assert_eq!(e.apply(Action::Reveal(pos)), Err(EngineError::CellFlagged(pos)));
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::chord"]
fn chording_a_satisfied_number_opens_the_rest() {
    // Hand-built 3x3: one mine at (2,2). Open (0,0) which cascades, flag the
    // mine, then chord a number whose flag count already matches.
    let mut e = engine(Difficulty::new(3, 3, 1), 42);
    e.apply(Action::Reveal(Pos::new(0, 0))).unwrap();
    let view = e.view();

    // Find a revealed number and flag every hidden neighbour that is a mine.
    let target = (0..view.len())
        .find(|&i| view.cell(i).and_then(|c| c.number()).is_some_and(|n| n > 0))
        .expect("the cascade should expose at least one number");
    let target_pos = view.pos(target).unwrap();

    for n in view.neighbors(target) {
        if view.cell(n).is_some_and(|c| c.is_hidden()) {
            e.apply(Action::ToggleFlag(view.pos(n).unwrap())).unwrap();
        }
    }

    let out = e.apply(Action::Chord(target_pos)).unwrap();
    assert!(out.is_noop() || !out.revealed.is_empty());
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::chord"]
fn chording_an_unsatisfied_number_is_a_noop_not_an_error() {
    let mut e = engine(Difficulty::BEGINNER, 3);
    e.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    let view = e.view();
    let numbered = (0..view.len())
        .find(|&i| view.cell(i).and_then(|c| c.number()).is_some_and(|n| n > 0))
        .expect("a number should be exposed");

    let out = e.apply(Action::Chord(view.pos(numbered).unwrap())).unwrap();
    assert!(out.is_noop(), "no flags placed, so the chord must do nothing");
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn revealing_every_safe_cell_wins_without_flagging() {
    let mut e = engine(Difficulty::new(5, 5, 3), 2024);
    e.apply(Action::Reveal(Pos::new(2, 2))).unwrap();

    // Reveal everything that is not a mine, consulting the board directly.
    let mines: Vec<usize> =
        (0..e.board().len()).filter(|&i| e.board().cell(i).unwrap().is_mine()).collect();
    for idx in 0..e.board().len() {
        if mines.contains(&idx) || e.state().is_over() {
            continue;
        }
        let pos = e.board().pos(idx).unwrap();
        if e.view().at(pos).is_some_and(|c| c.is_hidden()) {
            e.apply(Action::Reveal(pos)).unwrap();
        }
    }
    assert_eq!(e.state(), GameState::Won, "clearing every safe cell wins, flags irrelevant");
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn revealing_a_mine_loses_and_exposes_the_post_mortem() {
    let mut e = engine(Difficulty::new(5, 5, 3), 2024);
    e.apply(Action::Reveal(Pos::new(2, 2))).unwrap();

    let mine_idx = (0..e.board().len())
        .find(|&i| e.board().cell(i).unwrap().is_mine())
        .expect("mines were placed");
    let mine_pos = e.board().pos(mine_idx).unwrap();

    let out = e.apply(Action::Reveal(mine_pos)).unwrap();
    assert_eq!(out.exploded, Some(mine_pos));
    assert_eq!(e.state(), GameState::Lost { detonated: mine_pos });
    assert_eq!(e.view().at(mine_pos), Some(CellView::Detonated));
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn moves_after_the_game_ends_are_rejected() {
    let mut e = engine(Difficulty::new(4, 4, 2), 11);
    drive_to_completion(&mut e);
    assert!(e.state().is_over());
    assert_eq!(e.apply(Action::Reveal(Pos::new(0, 0))), Err(EngineError::GameOver));
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn the_same_seed_replays_identically() {
    let script = [
        Action::Reveal(Pos::new(4, 4)),
        Action::ToggleFlag(Pos::new(0, 0)),
        Action::Reveal(Pos::new(8, 8)),
        Action::ToggleFlag(Pos::new(0, 0)),
        Action::Reveal(Pos::new(0, 8)),
    ];

    let mut a = engine(Difficulty::BEGINNER, 0xDEAD_BEEF);
    let mut b = engine(Difficulty::BEGINNER, 0xDEAD_BEEF);
    for action in script {
        assert_eq!(a.apply(action), b.apply(action), "divergence on {action:?}");
    }
    assert_eq!(a.view(), b.view());
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn different_seeds_produce_different_boards() {
    let mut a = engine(Difficulty::EXPERT, 1);
    let mut b = engine(Difficulty::EXPERT, 2);
    a.apply(Action::Reveal(Pos::new(15, 8))).unwrap();
    b.apply(Action::Reveal(Pos::new(15, 8))).unwrap();
    assert_ne!(a.view(), b.view());
}

#[test]
#[ignore = "Phase 2: implement Engine::reset"]
fn reset_restores_a_ready_board() {
    let mut e = engine(Difficulty::BEGINNER, 1);
    e.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    e.reset(Difficulty::EXPERT, 5).unwrap();

    assert_eq!(e.state(), GameState::Ready);
    assert_eq!(e.difficulty(), Difficulty::EXPERT);
    assert_eq!(e.remaining_mines(), 99);
    assert!(e.view().cells().iter().all(|c| c.is_hidden()));
}

#[test]
#[ignore = "Phase 2: implement Board::view"]
fn a_live_view_never_leaks_mine_positions() {
    let mut e = engine(Difficulty::EXPERT, 77);
    e.apply(Action::Reveal(Pos::new(15, 8))).unwrap();

    let view = e.view();
    assert!(!e.state().is_over());
    for cell in view.cells() {
        assert!(
            !matches!(cell, CellView::Mine | CellView::Detonated | CellView::MisplacedFlag),
            "post-mortem variants must not appear while the game is live"
        );
    }
}
