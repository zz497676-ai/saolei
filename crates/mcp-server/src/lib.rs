//! # nexus-mcp
//!
//! The AI protocol layer: NEXUS-SWEEPER's engine exposed as MCP tools so an
//! external agent can play, reason about, and narrate the game.
//!
//! ## Division of labour (ARCH.md rule 4)
//!
//! The engine does every piece of arithmetic. The model does none.
//!
//! - Rust decides *which* cell matters and *why*, and emits
//!   `{ "x": 3, "y": 2, "probability": 1.0, "reason": "must_be_mine" }`.
//! - The model reads that and says something in character about it.
//!
//! No tool asks the model to count neighbours, derive an index, or infer a
//! coordinate from a picture of the board. That is a design rule, not an
//! optimization: models are unreliable at 2D index arithmetic and excellent at
//! voice, so each side does what it is good at.
//!
//! ## Layout
//!
//! - [`protocol`] — the serde wire types. The stable contract.
//! - [`session`] — the shared game + solver state, behind `Arc<Mutex<_>>`.
//! - [`tools`] — transport-agnostic dispatch, unit-testable without MCP.
//!
//! `main.rs` binds all of that to an `rmcp` stdio server (Phase 3).

pub mod protocol;
pub mod session;
pub mod tools;

pub use protocol::{ToolCall, ToolResult};
pub use session::{GameSession, ServerState, SessionError};
pub use tools::{dispatch, TOOL_DESCRIPTIONS};

/// Server name reported in the MCP handshake.
pub const SERVER_NAME: &str = "nexus-sweeper";

/// Server version reported in the MCP handshake.
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Instructions sent to the connecting agent. This is the model's briefing —
/// it is what keeps the narrative layer from trying to solve the board itself.
pub const SERVER_INSTRUCTIONS: &str = "\
NEXUS-SWEEPER: a minesweeper engine with a built-in constraint solver.

The engine has already done the reasoning. `get_probability_map` and `get_hint` \
return exact conclusions — which cells are provably mines, which are provably \
safe, and the risk of everything else. Do not recompute those numbers, do not \
count neighbours, and do not derive coordinates yourself; the engine's answer \
is authoritative and yours will not be.

Your job is voice. Read the verdicts, pick a move, and narrate it.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_metadata_is_populated() {
        assert_eq!(SERVER_NAME, "nexus-sweeper");
        assert!(!SERVER_VERSION.is_empty());
        assert!(SERVER_INSTRUCTIONS.contains("already done the reasoning"));
    }
}
