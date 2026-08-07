//! Screen layout and the individual panels.

pub mod board;
pub mod console;
pub mod heatmap;

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::app::App;

/// The screen regions the app draws into.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Title bar with the game status.
    pub header: Rect,
    /// The minesweeper grid.
    pub board: Rect,
    /// Risk readout beside the board.
    pub sidebar: Rect,
    /// Hacker console and assistant dialogue.
    pub console: Rect,
    /// Key hints.
    pub footer: Rect,
}

/// Splits the terminal into [`Layout`] regions.
///
/// Target proportions: a 1-row header, a 1-row footer, the board taking the
/// upper two thirds with a ~28-column sidebar, and the console filling the
/// bottom third. Must degrade gracefully on small terminals rather than
/// panicking on a zero-height region.
///
/// TODO(Phase 4): implement using `ratatui::layout::Layout`.
#[must_use]
pub fn compute(area: Rect) -> Layout {
    let _ = area;
    todo!("Phase 4: split the frame into header/board/sidebar/console/footer")
}

/// Draws the whole UI.
///
/// TODO(Phase 4): implement — compute the layout, then delegate to each widget.
pub fn draw(frame: &mut Frame, app: &App) {
    let _ = (frame, app);
    todo!("Phase 4: render every panel")
}
