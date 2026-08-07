//! # nexus-web
//!
//! The HTTP surface for [`nexus_assess`]: one self-contained page and three
//! endpoints.
//!
//! ## What lives where
//!
//! Scoring does not happen in the browser. The page collects twenty button
//! presses and posts them; every weight, every threshold and every paragraph
//! stays on this side. That keeps one implementation of the rules instead of
//! two, and means the JSON body a client sends cannot assert its own score.
//!
//! `async` starts here and goes no further down. [`nexus_assess`] is
//! synchronous because it has nothing to await — see the note on
//! `nexus_assess::engine`.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

pub mod routes;

pub use routes::{router, AppState};

/// The address the binary binds when `NEXUS_WEB_ADDR` is unset.
pub const DEFAULT_ADDR: &str = "127.0.0.1:8787";
