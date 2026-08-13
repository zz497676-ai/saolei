//! # nexus-arena-tui
//!
//! A playable 1v1 lane in a terminal.
//!
//! ## Input is intent, diffed — not one command per keystroke
//!
//! Terminals deliver held keys as a stream of repeats at 30–50 Hz, and — outside
//! the kitty keyboard protocol — never deliver a key *release*. "Hold W to walk"
//! therefore cannot be built on key events at all, and turning every repeat into
//! a command would bury the simulation in a backlog it could not drain.
//!
//! So [`input::InputState`] tracks what the player currently *wants*, and the
//! loop emits a command only when that intent changes. A repeated keypress is a
//! no-op, and the simulation's orders are persistent state rather than a queue.
//!
//! ## Smart cast by default
//!
//! Requiring a player to enter an aiming mode, walk a cursor into place and
//! confirm would cost ten-plus ticks per cast — against a bot that aims
//! instantly. Skills fire immediately along the hero's facing, or auto-select a
//! target. `Shift` plus a direction aims explicitly without stopping movement.
//!
//! The bot's own advantage is bounded from the other side too: it decides on a
//! 200 ms cadence and carries a configurable aim error, both in `rules.toml`.
//!
//! ## The loop never busy-waits
//!
//! Poll timeouts are computed from the time remaining until the next tick
//! deadline, so an idle client blocks in `poll` rather than spinning a core.
//!
//! The client makes no game decisions. Whether a skill hit, whether a purchase
//! was affordable, whether a hero levelled — it asks, and reads back
//! [`nexus_arena::MatchEvent`]. That is what stops a second, divergent copy of
//! the rules accumulating in the renderer.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

pub mod app;
pub mod input;
pub mod render;
pub mod theme;

pub use app::App;
pub use input::{InputState, Intent};
