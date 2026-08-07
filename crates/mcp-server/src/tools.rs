//! Transport-agnostic tool dispatch.
//!
//! Everything an MCP client can ask for goes through [`dispatch`]. Keeping this
//! independent of `rmcp` means the tool semantics are unit-testable without a
//! transport, and Phase 3's job in `main.rs` shrinks to "decode JSON, call
//! dispatch, encode JSON".

use crate::protocol::{
    BoardStateResponse, CellRequest, HintResponse, MoveResponse, NewGameRequest,
    ProbabilityMapResponse, ToolCall, ToolResult,
};
use crate::session::{ServerState, SessionError};

/// Human-readable descriptions, surfaced to the model as the MCP tool list.
///
/// The wording matters: it is the model's only instruction on how to use the
/// server, so each entry states what the tool decides *for* the model.
pub const TOOL_DESCRIPTIONS: &[(&str, &str)] = &[
    ("new_game", "Start a new minesweeper game at a given difficulty and optional seed."),
    (
        "get_board_state",
        "Return the current board as compact row strings, plus mine and flag counts. \
         Hidden cells never leak their contents.",
    ),
    (
        "reveal_cell",
        "Open a cell. Returns exactly which cells changed — you do not need to diff boards.",
    ),
    ("toggle_flag", "Place or remove a flag on a cell."),
    (
        "chord",
        "On a revealed number whose adjacent flags already match it, open every remaining \
         hidden neighbour at once.",
    ),
    (
        "get_probability_map",
        "Return the mine probability of every hidden cell, already computed, along with the \
         cells that are provably safe or provably mines.",
    ),
    (
        "get_hint",
        "Return the single most useful conclusion about the current position: which cell, what \
         probability, why, and how dangerous the position is. All arithmetic is done for you — \
         narrate the result, do not recompute it.",
    ),
];

/// Routes one tool call against the session.
///
/// TODO(Phase 3): implement as a match over [`ToolCall`], delegating to the
/// handlers below.
pub fn dispatch(state: &ServerState, call: ToolCall) -> Result<ToolResult, SessionError> {
    let _ = (state, call);
    todo!("Phase 3: route ToolCall variants to their handlers")
}

/// `new_game`: resets the session and returns the fresh board.
///
/// A missing seed must produce a fresh, non-repeating one (derive it from the
/// system clock at the call site — `nexus-core` stays clock-free on purpose).
///
/// TODO(Phase 3): implement.
pub fn new_game(state: &ServerState, req: NewGameRequest) -> Result<ToolResult, SessionError> {
    let _ = (state, req);
    todo!("Phase 3: reset the session and return the board state")
}

/// `get_board_state`: projects the sanitized view onto the wire format.
///
/// TODO(Phase 3): implement using [`crate::protocol::render_row`].
pub fn board_state(state: &ServerState) -> Result<BoardStateResponse, SessionError> {
    let _ = state;
    todo!("Phase 3: render the board view into row tokens")
}

/// `reveal_cell` / `toggle_flag` / `chord`: applies one action.
///
/// TODO(Phase 3): implement — map the request to a [`nexus_core::Action`],
/// apply it, and convert the [`nexus_core::MoveOutcome`] into a
/// [`MoveResponse`].
pub fn apply_move(
    state: &ServerState,
    req: CellRequest,
    kind: MoveKind,
) -> Result<MoveResponse, SessionError> {
    let _ = (state, req, kind);
    todo!("Phase 3: apply the action and convert the outcome")
}

/// Which action [`apply_move`] should perform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Reveal,
    ToggleFlag,
    Chord,
}

/// `get_probability_map`: runs the solver and flattens the result.
///
/// TODO(Phase 3): implement.
pub fn probability_map(state: &ServerState) -> Result<ProbabilityMapResponse, SessionError> {
    let _ = state;
    todo!("Phase 3: analyze and flatten into VerdictDto values")
}

/// `get_hint`: the rule 4 tool.
///
/// Picks the headline verdict, buckets its risk into a
/// [`crate::protocol::ThreatLevel`], and writes a factual one-line explanation
/// derived from the constraint that produced it. The explanation is generated
/// here, in Rust, from real solver output — the model must never be asked to
/// reconstruct the reasoning.
///
/// TODO(Phase 3): implement.
pub fn hint(state: &ServerState) -> Result<HintResponse, SessionError> {
    let _ = state;
    todo!("Phase 3: build the hint payload from the headline verdict")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_is_documented() {
        assert_eq!(TOOL_DESCRIPTIONS.len(), 7);
        for (name, description) in TOOL_DESCRIPTIONS {
            assert!(!name.is_empty());
            assert!(description.len() > 20, "{name} needs a real description");
        }
    }

    #[test]
    fn tool_names_are_unique() {
        let mut names: Vec<&str> = TOOL_DESCRIPTIONS.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(names.len(), before);
    }
}
