//! The minesweeper grid.

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::app::App;

/// Each cell is rendered two columns wide so the grid reads as square in a
/// terminal, where character cells are roughly 1:2.
pub const CELL_WIDTH: u16 = 2;

/// Draws the board, the cursor, and — when enabled — the heatmap overlay.
///
/// Rendering rules:
/// - hidden cells use [`crate::theme::GLYPH_HIDDEN`] in [`crate::theme::TEXT_DIM`],
/// - revealed numbers use [`crate::theme::number_color`],
/// - a revealed 0 uses [`crate::theme::GLYPH_EMPTY`],
/// - the cursor cell is drawn with a reversed [`crate::theme::ACCENT`] style,
/// - once the game is over, the post-mortem glyphs appear.
///
/// The board comes from `app.engine().view()`, which is the sanitized snapshot
/// — the renderer has no access to mine positions during play, so it cannot
/// accidentally draw one.
///
/// TODO(Phase 4): implement.
pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let _ = (frame, area, app);
    todo!("Phase 4: render the grid from app.engine().view()")
}

/// Board size in terminal cells, used to centre the grid in its region.
///
/// TODO(Phase 4): implement.
#[must_use]
pub fn dimensions(width: u16, height: u16) -> (u16, u16) {
    let _ = (width, height);
    todo!("Phase 4: (width * CELL_WIDTH, height), plus borders")
}
