//! Wire types for every MCP tool.
//!
//! Deliberately plain `serde` structs with no dependency on `rmcp`: the schema
//! is the stable contract, the transport is an implementation detail. Phase 3
//! attaches these to the real MCP server without touching this file.
//!
//! ## Rule 4 in practice
//!
//! Every response is *already-computed conclusions*. There is no tool that
//! returns a raw grid for the model to reason over, no tool that asks the model
//! for a coordinate it has to derive, and no tool whose correct use requires
//! counting neighbours. The model receives `{x, y, probability, reason}` and
//! writes dialogue.

use nexus_core::{CellView, Difficulty, GameState, Pos};
use nexus_solver::{Reason, SolveMethod};
use serde::{Deserialize, Serialize};

/// Difficulty selector. Presets keep the model from inventing dimensions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "preset")]
pub enum DifficultySpec {
    #[default]
    Beginner,
    Intermediate,
    Expert,
    Custom {
        width: u16,
        height: u16,
        mines: u16,
    },
}

impl From<DifficultySpec> for Difficulty {
    fn from(spec: DifficultySpec) -> Self {
        match spec {
            DifficultySpec::Beginner => Self::BEGINNER,
            DifficultySpec::Intermediate => Self::INTERMEDIATE,
            DifficultySpec::Expert => Self::EXPERT,
            DifficultySpec::Custom { width, height, mines } => Self::new(width, height, mines),
        }
    }
}

/// `new_game` request.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct NewGameRequest {
    #[serde(default)]
    pub difficulty: DifficultySpec,
    /// Omit for a random board; supply one to replay an exact game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Enable constraint-bounded board collapse. Off by default.
    #[serde(default)]
    pub collapsing: bool,
}

/// A cell coordinate on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellRef {
    pub x: u16,
    pub y: u16,
}

impl From<CellRef> for Pos {
    fn from(c: CellRef) -> Self {
        Self::new(c.x, c.y)
    }
}

impl From<Pos> for CellRef {
    fn from(p: Pos) -> Self {
        Self { x: p.x, y: p.y }
    }
}

/// `reveal_cell`, `toggle_flag` and `chord` all take just a coordinate.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CellRequest {
    pub x: u16,
    pub y: u16,
}

impl From<CellRequest> for Pos {
    fn from(r: CellRequest) -> Self {
        Self::new(r.x, r.y)
    }
}

/// One row of the board, rendered as compact tokens rather than nested objects
/// so a model can read a whole board without burning context on JSON syntax.
///
/// Token alphabet: `.` hidden, `F` flagged, `0`-`8` revealed number,
/// `*` mine (post-mortem), `X` detonated, `!` misplaced flag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardRow(pub String);

/// `get_board_state` response.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BoardStateResponse {
    pub width: u16,
    pub height: u16,
    pub total_mines: u16,
    pub flags_placed: u16,
    /// `total_mines - flags_placed`; negative when over-flagged.
    pub remaining_mines: i32,
    pub state: GameState,
    /// One string per row, top to bottom.
    pub rows: Vec<BoardRow>,
    /// Set once the game is over, so the model can narrate the ending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome_summary: Option<String>,
}

/// What a move changed. Mirrors [`nexus_core::MoveOutcome`] on the wire.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MoveResponse {
    pub revealed: Vec<CellRef>,
    pub flagged: Vec<CellRef>,
    pub unflagged: Vec<CellRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exploded: Option<CellRef>,
    pub state: GameState,
    /// `true` when the move changed nothing (e.g. an unsatisfied chord).
    pub no_op: bool,
}

/// One cell's verdict on the wire — the rule 4 payload.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct VerdictDto {
    pub x: u16,
    pub y: u16,
    pub probability: f64,
    pub reason: Reason,
    pub method: SolveMethod,
}

/// `get_probability_map` response.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProbabilityMapResponse {
    /// Every hidden cell, with its computed risk.
    pub verdicts: Vec<VerdictDto>,
    pub certain_mines: Vec<CellRef>,
    pub certain_safe: Vec<CellRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_move: Option<CellRef>,
    pub best_move_risk: f64,
    pub elapsed_micros: u64,
    pub used_sampling: bool,
}

/// How dangerous the position is. Precomputed so the model does not have to
/// interpret a float — it just picks a tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreatLevel {
    /// A provably safe move exists.
    Clear,
    /// Best available risk is under 15%.
    Low,
    /// Under 35%.
    Elevated,
    /// Under 60%.
    High,
    /// Nothing better than a coin flip, or worse.
    Critical,
}

impl ThreatLevel {
    /// Buckets a risk value. Kept in Rust precisely so the thresholds are
    /// consistent across every narration.
    ///
    /// TODO(Phase 3): implement using the boundaries documented on the variants.
    #[must_use]
    pub fn from_risk(risk: f64, has_certain_move: bool) -> Self {
        let _ = (risk, has_certain_move);
        todo!("Phase 3: bucket the risk value")
    }
}

/// `get_hint` response — the single most useful fact, plus narration material.
///
/// This is the tool the narrative layer is built on. Everything the model needs
/// to be dramatic is already decided here; it supplies only the prose.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HintResponse {
    /// The cell the hint is about, if there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<CellRef>,
    pub probability: f64,
    pub reason: Reason,
    pub threat_level: ThreatLevel,
    /// A terse factual justification, e.g.
    /// `"the 2 at (4,3) already touches two flags"`. Generated by Rust from the
    /// constraint that produced the verdict — never by the model.
    pub explanation: String,
    /// How many provably safe cells are available right now.
    pub certain_safe_count: usize,
    /// How many provable mines are available right now.
    pub certain_mine_count: usize,
}

/// Every tool this server exposes.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tool", content = "arguments")]
pub enum ToolCall {
    NewGame(NewGameRequest),
    GetBoardState,
    RevealCell(CellRequest),
    ToggleFlag(CellRequest),
    Chord(CellRequest),
    GetProbabilityMap,
    GetHint,
}

/// Every tool result.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "result", content = "data")]
pub enum ToolResult {
    BoardState(Box<BoardStateResponse>),
    Move(Box<MoveResponse>),
    ProbabilityMap(Box<ProbabilityMapResponse>),
    Hint(Box<HintResponse>),
}

/// Renders a row of cells into the compact token alphabet documented on
/// [`BoardRow`].
///
/// TODO(Phase 3): implement.
#[must_use]
pub fn render_row(cells: &[CellView]) -> BoardRow {
    let _ = cells;
    todo!("Phase 3: render CellView tokens into a compact string")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulty_presets_map_to_core() {
        assert_eq!(Difficulty::from(DifficultySpec::Beginner), Difficulty::BEGINNER);
        assert_eq!(Difficulty::from(DifficultySpec::Expert), Difficulty::EXPERT);
        assert_eq!(
            Difficulty::from(DifficultySpec::Custom { width: 5, height: 6, mines: 7 }),
            Difficulty::new(5, 6, 7)
        );
    }

    #[test]
    fn cell_ref_round_trips_through_pos() {
        let p = Pos::new(3, 2);
        assert_eq!(Pos::from(CellRef::from(p)), p);
    }

    #[test]
    fn a_tool_call_round_trips_through_json() {
        let call = ToolCall::RevealCell(CellRequest { x: 3, y: 2 });
        let json = serde_json::to_string(&call).unwrap();
        assert!(json.contains("reveal_cell"), "{json}");
        let back: ToolCall = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, ToolCall::RevealCell(r) if r.x == 3 && r.y == 2));
    }

    #[test]
    fn a_unit_tool_call_round_trips() {
        let json = serde_json::to_string(&ToolCall::GetProbabilityMap).unwrap();
        let back: ToolCall = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, ToolCall::GetProbabilityMap));
    }

    #[test]
    fn new_game_defaults_to_beginner_without_a_seed() {
        let req: NewGameRequest = serde_json::from_str("{}").unwrap();
        assert_eq!(req.difficulty, DifficultySpec::Beginner);
        assert!(req.seed.is_none());
        assert!(!req.collapsing);
    }

    #[test]
    fn a_verdict_serializes_to_the_rule_four_shape() {
        let dto = VerdictDto {
            x: 3,
            y: 2,
            probability: 1.0,
            reason: Reason::MustBeMine,
            method: SolveMethod::Exact,
        };
        let json = serde_json::to_value(dto).unwrap();
        assert_eq!(json["x"], 3);
        assert_eq!(json["y"], 2);
        assert_eq!(json["probability"], 1.0);
        assert_eq!(json["reason"], "must_be_mine");
    }

    #[test]
    #[ignore = "Phase 3: implement ThreatLevel::from_risk"]
    fn threat_level_buckets_risk() {
        assert_eq!(ThreatLevel::from_risk(0.0, true), ThreatLevel::Clear);
        assert_eq!(ThreatLevel::from_risk(0.10, false), ThreatLevel::Low);
        assert_eq!(ThreatLevel::from_risk(0.30, false), ThreatLevel::Elevated);
        assert_eq!(ThreatLevel::from_risk(0.50, false), ThreatLevel::High);
        assert_eq!(ThreatLevel::from_risk(0.80, false), ThreatLevel::Critical);
    }

    #[test]
    #[ignore = "Phase 3: implement render_row"]
    fn render_row_uses_the_documented_alphabet() {
        let row = render_row(&[
            CellView::Hidden,
            CellView::Flagged,
            CellView::Revealed { adjacent_mines: 0 },
            CellView::Revealed { adjacent_mines: 3 },
            CellView::Mine,
            CellView::Detonated,
            CellView::MisplacedFlag,
        ]);
        assert_eq!(row.0, ".F03*X!");
    }
}
