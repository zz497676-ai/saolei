//! The application: fixed-step loop, terminal lifecycle, wiring.
//!
//! ## The loop is fixed-step, and does not busy-wait
//!
//! The simulation advances in whole ticks of [`nexus_arena::rules::TICK_MS`],
//! decoupled from however often the terminal wants to redraw. An accumulator
//! carries leftover real time between frames so the match runs at a true 20 Hz
//! whether the terminal is fast or slow.
//!
//! Crucially, the poll timeout is computed from the time remaining until the next
//! tick deadline. A client with nothing to do blocks inside `poll` rather than
//! spinning — the difference between an idle process and one pinning a core.
//!
//! ## The client decides nothing
//!
//! It translates keys into commands, steps the simulation, and renders the view
//! it gets back. Whether a skill connected, whether an item was affordable,
//! whether a hero levelled up — all of it comes back as
//! [`nexus_arena::MatchEvent`]. Nothing in this crate re-implements a rule.

use std::io;
use std::time::{Duration, Instant};

use nexus_arena::bot::BotBrain;
use nexus_arena::geometry::Bounds;
use nexus_arena::sim::Simulation;
use nexus_arena::unit::{Team, UnitId};
use nexus_arena::view::WorldView;

use crate::input::InputState;

/// How long one simulation tick represents.
#[must_use]
pub fn tick_duration() -> Duration {
    Duration::from_millis(u64::from(nexus_arena::rules::TICK_MS))
}

/// The running client.
#[derive(Debug)]
pub struct App {
    pub simulation: Simulation,
    pub input: InputState,
    pub bot: BotBrain,
    /// The team the human plays.
    pub player_team: Team,
    pub player_hero: UnitId,
    pub bounds: Bounds,
    /// Reused every frame rather than reallocated.
    pub view: WorldView,
    /// Rendered lines from `MatchEvent`s, newest last.
    pub log: Vec<String>,
    /// Real time not yet converted into ticks.
    ///
    /// Both fields are driven by `advance` and `poll_timeout`, still `todo!()`;
    /// remove the `allow` once Phase 4 wires the loop up.
    #[allow(dead_code)]
    accumulator: Duration,
    #[allow(dead_code)]
    last_instant: Instant,
}

impl App {
    /// Builds a client around a prepared simulation.
    ///
    /// TODO(Phase 4): implement.
    #[must_use]
    pub fn new(
        simulation: Simulation,
        player_team: Team,
        player_hero: UnitId,
        bounds: Bounds,
    ) -> Self {
        let _ = (simulation, player_team, player_hero, bounds);
        todo!("Phase 4: assemble the client")
    }

    /// How long to wait for input before the next tick is due.
    ///
    /// TODO(Phase 4): implement — the remainder of the current tick, clamped to
    /// something small enough to stay responsive. Returning zero here is what
    /// turns the loop into a spin, so it must not.
    #[must_use]
    pub fn poll_timeout(&self) -> Duration {
        todo!("Phase 4: time remaining until the next tick deadline")
    }

    /// Converts elapsed real time into whole ticks and runs them.
    ///
    /// # Errors
    /// Propagates simulation failures.
    ///
    /// TODO(Phase 4): implement.
    /// - Add elapsed time to the accumulator; drain it in whole ticks.
    /// - Skip stepping while `input.paused`, but keep rendering.
    /// - Honour `input.speed_multiplier`.
    /// - Cap the ticks run in one frame, so a long stall does not produce a
    ///   burst of catch-up ticks that looks like the game fast-forwarding.
    /// - Feed the bot on its own cadence and apply what it returns.
    pub fn advance(&mut self, elapsed: Duration) -> Result<(), nexus_arena::ArenaError> {
        let _ = elapsed;
        todo!("Phase 4: fixed-step accumulator")
    }

    /// Turns drained events into log lines.
    ///
    /// TODO(Phase 4): implement, keeping only
    /// [`nexus_arena::MatchEvent::is_noteworthy`] entries and bounding the
    /// buffer so a long match cannot grow it without limit.
    pub fn absorb_events(&mut self) {
        todo!("Phase 4: render events into log lines")
    }
}

/// Runs the client until the player quits or the match ends.
///
/// # Errors
/// Terminal setup or teardown failure, or a simulation error.
///
/// TODO(Phase 4): implement.
/// - Enter raw mode and the alternate screen through `ratatui::crossterm`;
///   restore both on **every** exit path, including an error, or the user is
///   left with a broken terminal.
/// - Loop: poll with [`App::poll_timeout`], fold keys through
///   [`InputState::on_key`], diff into commands, `advance`, render.
pub fn run(app: App) -> io::Result<()> {
    let _ = app;
    todo!("Phase 4: terminal lifecycle and main loop")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_is_fifty_milliseconds() {
        assert_eq!(tick_duration(), Duration::from_millis(50));
    }
}
