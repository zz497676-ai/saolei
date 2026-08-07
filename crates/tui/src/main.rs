//! NEXUS-SWEEPER terminal client.
//!
//! Phase 4 fills in the terminal setup and the event loop. The sketch:
//!
//! 1. `ratatui::init()` to enter raw mode and the alternate screen.
//! 2. Loop: `terminal.draw(|f| widgets::draw(f, &app))`, poll for an event with
//!    a timeout, map it with [`nexus_tui::event::map_key`], handle it.
//! 3. `ratatui::restore()` on the way out — and make sure it also runs on
//!    panic, or a crash leaves the user's terminal in raw mode.

use nexus_core::Difficulty;
use nexus_tui::App;

/// Runs the event loop until the app asks to quit.
///
/// TODO(Phase 4): implement.
fn run(app: App) -> std::io::Result<()> {
    let _ = app;
    todo!("Phase 4: terminal setup, draw/event loop, restore")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);

    let app = App::new(Difficulty::BEGINNER, seed)?;
    run(app)?;
    Ok(())
}
