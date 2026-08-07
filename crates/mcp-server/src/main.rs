//! NEXUS-SWEEPER MCP server binary.
//!
//! Phase 3 wires [`nexus_mcp::dispatch`] to an `rmcp` stdio transport here.
//! Everything else — the tool schema, the session, the dispatch semantics — is
//! already in the library and testable without a transport, so this file stays
//! deliberately thin.
//!
//! Implementation sketch for Phase 3:
//!
//! 1. Define a handler struct holding a [`ServerState`] and implement `rmcp`'s
//!    `ServerHandler` for it, advertising [`nexus_mcp::TOOL_DESCRIPTIONS`] and
//!    [`nexus_mcp::SERVER_INSTRUCTIONS`].
//! 2. Decode each tool call into a [`nexus_mcp::ToolCall`], hand it to
//!    `dispatch`, and encode the [`nexus_mcp::ToolResult`] back out.
//! 3. Serve over stdio and wait for shutdown.
//!
//! Note that logging goes to **stderr**: stdout is the MCP transport, and a
//! stray `println!` there corrupts the protocol stream.

use nexus_core::Difficulty;
use nexus_mcp::ServerState;

fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};

    // stderr, never stdout — stdout belongs to the MCP transport.
    let filter =
        EnvFilter::try_from_env("NEXUS_LOG").unwrap_or_else(|_| EnvFilter::new("nexus_mcp=info"));
    let _ = fmt().with_env_filter(filter).with_writer(std::io::stderr).try_init();
}

/// Serves the MCP protocol over stdio.
///
/// TODO(Phase 3): implement using `rmcp`'s stdio transport.
async fn serve(state: ServerState) -> Result<(), Box<dyn std::error::Error>> {
    let _ = state;
    todo!("Phase 3: bind nexus_mcp::dispatch to an rmcp stdio server")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);

    let state = ServerState::new(Difficulty::BEGINNER, seed)?;
    tracing::info!(seed, "nexus-sweeper MCP server starting");

    serve(state).await
}
