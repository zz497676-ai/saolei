//! # nexus-tui
//!
//! The rendering layer: a cyberpunk terminal interface over `nexus-core` and
//! `nexus-solver`, with a probability heatmap overlay and a hacker console.
//!
//! ## Structure
//!
//! - [`app`] — all mutable state, lifetime-free so rendering takes `&App`.
//! - [`event`] — keys mapped to semantic [`event::Command`]s, so the key map is
//!   data the help panel can render.
//! - [`theme`] — palette and glyphs, fully specified.
//! - [`widgets`] — layout and panels.
//!
//! ## A note on crossterm
//!
//! Import terminal types through `ratatui::crossterm`, never from a direct
//! `crossterm` dependency. `ratatui` re-exports the exact version it was built
//! against; a second entry in `Cargo.toml` eventually resolves to a different
//! semver major and produces confusing "expected `Event`, found `Event`" errors.

pub mod app;
pub mod event;
pub mod theme;
pub mod widgets;

pub use app::{App, ConsoleKind, ConsoleLine, Focus};
pub use event::{Command, KEYMAP};
