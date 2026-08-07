//! The hacker console: engine log, assistant dialogue, and a command prompt.

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::app::App;

/// Draws the scrollback and the input line.
///
/// Line colours follow [`crate::app::ConsoleKind`]:
/// system in [`crate::theme::TEXT_DIM`], the assistant in
/// [`crate::theme::ACCENT_ALT`], the player in [`crate::theme::TEXT`], alerts in
/// [`crate::theme::ACCENT_DANGER`]. The prompt is
/// [`crate::theme::CONSOLE_PROMPT`], and the cursor only blinks while the
/// console has focus.
///
/// TODO(Phase 4): implement.
pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let _ = (frame, area, app);
    todo!("Phase 4: render scrollback and the prompt")
}

/// Draws the header: difficulty, remaining mine count, elapsed moves, game state.
///
/// TODO(Phase 4): implement.
pub fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let _ = (frame, area, app);
    todo!("Phase 4: render the status header")
}

/// Draws the footer key hints from [`crate::event::KEYMAP`].
///
/// TODO(Phase 4): implement.
pub fn draw_footer(frame: &mut Frame, area: Rect) {
    let _ = (frame, area);
    todo!("Phase 4: render the key hints")
}
