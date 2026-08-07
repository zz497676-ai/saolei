//! The `nexus-web` binary.
//!
//! Unlike `nexus-mcp`, stdout here is not a transport — it is just a terminal,
//! so logging to it is fine. Set `NEXUS_LOG` to change the filter (default
//! `info`) and `NEXUS_WEB_ADDR` to change the bind address.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use std::error::Error;

use nexus_web::{router, AppState, DEFAULT_ADDR};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("NEXUS_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let addr = std::env::var("NEXUS_WEB_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_owned());
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "assessment page listening on http://{addr}");

    axum::serve(listener, router(AppState::default())).with_graceful_shutdown(shutdown()).await?;
    Ok(())
}

/// Returns on Ctrl-C. A failure to install the handler is logged and then
/// waits forever rather than aborting the process — losing graceful shutdown
/// is not a reason to refuse to serve.
async fn shutdown() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("shutting down"),
        Err(error) => {
            tracing::warn!(%error, "could not listen for ctrl-c; graceful shutdown disabled");
            std::future::pending::<()>().await;
        }
    }
}
