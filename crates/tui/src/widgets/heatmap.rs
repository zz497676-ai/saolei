//! Probability overlay and the risk sidebar.
//!
//! The heatmap is the visual payoff of the solver: every hidden cell is tinted
//! by its mine probability, so the player sees the constraint solution space
//! directly instead of reasoning about it.

use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Frame;

use crate::app::App;

/// Background tint for a hidden cell, or `None` when the overlay is off or the
/// cell has no verdict.
///
/// Uses [`crate::theme::heat_color`] so the ramp stays consistent with the
/// sidebar legend.
///
/// TODO(Phase 4): implement.
#[must_use]
pub fn cell_tint(app: &App, pos: nexus_core::Pos) -> Option<Color> {
    let _ = (app, pos);
    todo!("Phase 4: look up the cached verdict and map it onto the ramp")
}

/// Draws the risk sidebar: the ramp legend, the count of provably safe cells
/// and provable mines, the best move and its risk, the solve time, and whether
/// sampling was used.
///
/// Showing the solve time and the exact/sampled flag is deliberate — it makes
/// ARCH.md rule 2 visible to the player rather than an invisible internal.
///
/// TODO(Phase 4): implement.
pub fn draw_sidebar(frame: &mut Frame, area: Rect, app: &App) {
    let _ = (frame, area, app);
    todo!("Phase 4: render the risk readout")
}
