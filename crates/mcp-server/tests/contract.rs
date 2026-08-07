//! The MCP wire contract.
//!
//! Two things these tests defend:
//!
//! 1. **Schema stability.** Every request and response round-trips through
//!    JSON, so a client written against this schema keeps working.
//! 2. **No information leaks.** Serialized responses must never contain the
//!    position of a hidden mine, no matter what the engine knows internally.

use nexus_core::{Action, Difficulty, Engine, MinesweeperEngine, Pos};
use nexus_mcp::protocol::{
    BoardRow, BoardStateResponse, CellRef, CellRequest, DifficultySpec, NewGameRequest, ToolCall,
    ToolResult,
};
use nexus_mcp::{dispatch, ServerState};

fn state(seed: u64) -> ServerState {
    ServerState::new(Difficulty::BEGINNER, seed).expect("beginner is valid")
}

#[test]
fn every_tool_call_round_trips_through_json() {
    let calls = vec![
        ToolCall::NewGame(NewGameRequest {
            difficulty: DifficultySpec::Expert,
            seed: Some(7),
            collapsing: true,
        }),
        ToolCall::GetBoardState,
        ToolCall::RevealCell(CellRequest { x: 1, y: 2 }),
        ToolCall::ToggleFlag(CellRequest { x: 3, y: 4 }),
        ToolCall::Chord(CellRequest { x: 5, y: 6 }),
        ToolCall::GetProbabilityMap,
        ToolCall::GetHint,
    ];

    for call in calls {
        let json = serde_json::to_string(&call).expect("serialize");
        let back: ToolCall = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(
            serde_json::to_string(&back).unwrap(),
            json,
            "round trip changed the payload: {json}"
        );
    }
}

#[test]
fn tool_results_round_trip_through_json() {
    let results = vec![
        ToolResult::Move(Box::default()),
        ToolResult::ProbabilityMap(Box::default()),
        ToolResult::BoardState(Box::new(BoardStateResponse {
            width: 9,
            height: 9,
            total_mines: 10,
            flags_placed: 0,
            remaining_mines: 10,
            state: nexus_core::GameState::Ready,
            rows: vec![BoardRow(".........".into()); 9],
            outcome_summary: None,
        })),
    ];

    for result in results {
        let json = serde_json::to_string(&result).expect("serialize");
        let back: ToolResult = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(serde_json::to_string(&back).unwrap(), json);
    }
}

#[test]
fn unknown_tool_names_are_rejected_rather_than_silently_accepted() {
    let err = serde_json::from_str::<ToolCall>(r#"{"tool":"launch_missiles"}"#);
    assert!(err.is_err(), "unknown tools must not deserialize");
}

#[test]
fn cell_refs_serialize_as_flat_x_y() {
    let json = serde_json::to_value(CellRef { x: 3, y: 2 }).unwrap();
    assert_eq!(json["x"], 3);
    assert_eq!(json["y"], 2);
    assert_eq!(json.as_object().unwrap().len(), 2, "no extra fields on the wire");
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn new_game_returns_a_fresh_board() {
    let state = state(1);
    let result = dispatch(
        &state,
        ToolCall::NewGame(NewGameRequest {
            difficulty: DifficultySpec::Expert,
            seed: Some(42),
            collapsing: false,
        }),
    )
    .expect("new_game");

    let ToolResult::BoardState(board) = result else { panic!("expected a board state") };
    assert_eq!(board.width, 30);
    assert_eq!(board.height, 16);
    assert_eq!(board.total_mines, 99);
    assert_eq!(board.rows.len(), 16);
    assert!(board.rows.iter().all(|r| r.0.len() == 30));
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn reveal_reports_exactly_what_changed() {
    let state = state(5);
    let result =
        dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).expect("reveal");

    let ToolResult::Move(mv) = result else { panic!("expected a move result") };
    assert!(!mv.revealed.is_empty(), "the first reveal always opens at least one cell");
    assert!(mv.exploded.is_none(), "the first click is safe");
    assert!(!mv.no_op);
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn out_of_bounds_moves_return_an_error_not_a_panic() {
    let state = state(5);
    let result = dispatch(&state, ToolCall::RevealCell(CellRequest { x: 99, y: 99 }));
    assert!(result.is_err(), "out of bounds must surface as a tool error");
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn a_live_board_response_never_encodes_a_mine() {
    let state = state(31);
    dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).unwrap();

    let result = dispatch(&state, ToolCall::GetBoardState).unwrap();
    let ToolResult::BoardState(board) = result else { panic!("expected a board state") };

    for row in &board.rows {
        assert!(
            !row.0.contains('*') && !row.0.contains('X'),
            "post-mortem tokens leaked into a live board: {}",
            row.0
        );
    }
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn the_probability_map_covers_every_hidden_cell_and_leaks_nothing() {
    let state = state(31);
    dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).unwrap();

    let result = dispatch(&state, ToolCall::GetProbabilityMap).unwrap();
    let ToolResult::ProbabilityMap(map) = result else { panic!("expected a probability map") };

    assert!(!map.verdicts.is_empty());
    for v in &map.verdicts {
        assert!((0.0..=1.0).contains(&v.probability), "{v:?}");
    }

    // The serialized form must be probabilities only — no boolean mine flags.
    let json = serde_json::to_string(&map).unwrap();
    assert!(!json.contains("is_mine"), "the map must not carry ground truth");
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn a_hint_is_a_complete_conclusion_the_model_can_just_narrate() {
    let state = state(31);
    dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).unwrap();

    let result = dispatch(&state, ToolCall::GetHint).unwrap();
    let ToolResult::Hint(hint) = result else { panic!("expected a hint") };

    assert!(hint.target.is_some(), "there is always some cell worth pointing at");
    assert!(!hint.explanation.is_empty(), "Rust writes the justification, not the model");
    assert!((0.0..=1.0).contains(&hint.probability));
}

#[test]
#[ignore = "Phase 3: implement dispatch"]
fn flags_are_reflected_in_the_board_and_the_counter() {
    let state = state(9);
    dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).unwrap();
    dispatch(&state, ToolCall::ToggleFlag(CellRequest { x: 0, y: 0 })).unwrap();

    let ToolResult::BoardState(board) = dispatch(&state, ToolCall::GetBoardState).unwrap() else {
        panic!("expected a board state")
    };
    assert_eq!(board.flags_placed, 1);
    assert_eq!(board.remaining_mines, 9);
    assert!(board.rows[0].0.starts_with('F'));
}

#[test]
#[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
fn the_engine_and_the_server_agree_on_the_board() {
    // Same seed, same script: driving core directly and driving it through the
    // MCP layer must produce the same position.
    let mut direct = MinesweeperEngine::new(Difficulty::BEGINNER, 4242).unwrap();
    direct.apply(Action::Reveal(Pos::new(4, 4))).unwrap();

    let state = ServerState::new(Difficulty::BEGINNER, 4242).unwrap();
    dispatch(&state, ToolCall::RevealCell(CellRequest { x: 4, y: 4 })).unwrap();

    let via_server = state.with(|s| s.engine().view()).unwrap();
    assert_eq!(direct.view(), via_server);
}
