//! The `arena` binary.
//!
//! Loads a content pack — embedded by default, overridden by
//! `NEXUS_ARENA_CONTENT` — sets up a 1v1, and hands control to the client.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use std::error::Error;

/// Which hero the player takes. Any id from `heroes.toml`.
const PLAYER_HERO_ENV: &str = "NEXUS_ARENA_HERO";
/// Which hero the bot takes.
const BOT_HERO_ENV: &str = "NEXUS_ARENA_BOT_HERO";
/// Seed for a reproducible match.
const SEED_ENV: &str = "NEXUS_ARENA_SEED";

/// TODO(Phase 4): implement.
/// - Load the pack via `nexus_arena_content::load`, reporting a rejected pack
///   with its full message — those messages name the id to fix, so swallowing
///   them wastes the validator's whole purpose.
/// - Read the environment overrides above, falling back to the first two heroes
///   in the pack and a fixed seed.
/// - Build the `Simulation`, then run the client.
fn main() -> Result<(), Box<dyn Error>> {
    let _ = (PLAYER_HERO_ENV, BOT_HERO_ENV, SEED_ENV);
    todo!("Phase 4: load content, set up the match, run the client")
}
