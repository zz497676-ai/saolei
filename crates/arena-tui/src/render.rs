//! Drawing the battlefield and the panels.
//!
//! Everything here reads a [`WorldView`] and nothing else. The renderer cannot
//! see into fog because it was never given the data — the same projection that
//! keeps the bot honest keeps the display honest.

use nexus_arena::geometry::{Bounds, Vec2};
use nexus_arena::view::WorldView;
use ratatui::layout::Rect;
use ratatui::Frame;

/// Maps a world position to a terminal cell.
///
/// TODO(Phase 4): implement. Scale by `area` over `bounds`, in `i64` to avoid
/// overflow, and clamp into the rectangle. Must be total: an out-of-bounds
/// position clamps rather than panicking.
#[must_use]
pub fn world_to_cell(bounds: Bounds, area: Rect, position: Vec2) -> (u16, u16) {
    let _ = (bounds, area, position);
    todo!("Phase 4: world-to-terminal projection")
}

/// Draws the whole frame.
///
/// TODO(Phase 4): implement the layout — battlefield centre, own-hero panel
/// left, enemy panel right, event log bottom.
pub fn draw(frame: &mut Frame, view: &WorldView, bounds: Bounds) {
    let _ = (frame, view, bounds);
    todo!("Phase 4: full frame layout")
}

/// Draws the top-down battlefield.
///
/// TODO(Phase 4): implement. Draw the lane, then structures, then minions, then
/// heroes, so that important things land on top. Remembered units draw in
/// [`crate::theme::ghost_color`].
pub fn draw_field(frame: &mut Frame, area: Rect, view: &WorldView, bounds: Bounds) {
    let _ = (frame, area, view, bounds);
    todo!("Phase 4: battlefield rendering")
}

/// Draws the player's own status: health, mana, cooldowns, items, gold.
///
/// TODO(Phase 4): implement from `view.own_hero`.
pub fn draw_self_panel(frame: &mut Frame, area: Rect, view: &WorldView) {
    let _ = (frame, area, view);
    todo!("Phase 4: own-hero panel")
}

/// Draws what is known of the enemy, including remembered sightings.
///
/// TODO(Phase 4): implement. Must show only what `view` contains — no cooldowns,
/// no gold.
pub fn draw_enemy_panel(frame: &mut Frame, area: Rect, view: &WorldView) {
    let _ = (frame, area, view);
    todo!("Phase 4: enemy panel, limited to what the view carries")
}

/// Draws the scrolling event log.
///
/// TODO(Phase 4): implement, filtering with
/// [`nexus_arena::MatchEvent::is_noteworthy`] so per-tick damage does not drown
/// out kills and objectives.
pub fn draw_log(frame: &mut Frame, area: Rect, lines: &[String]) {
    let _ = (frame, area, lines);
    todo!("Phase 4: event log")
}
