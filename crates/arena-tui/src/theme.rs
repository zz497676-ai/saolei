//! Colours and glyphs.
//!
//! Kept in one file so the battlefield reads consistently: a unit's glyph and its
//! colour are decided here and nowhere else, which is what stops the map and the
//! side panels slowly disagreeing about what red means.

use nexus_arena::unit::{Team, UnitKind};
use ratatui::style::Color;

/// Glyph for a unit on the battlefield.
#[must_use]
pub const fn glyph(kind: UnitKind) -> char {
    match kind {
        UnitKind::Hero => '@',
        UnitKind::Minion => 'o',
        UnitKind::SuperMinion => 'O',
        UnitKind::Tower => 'T',
        UnitKind::Jungle => 'w',
        UnitKind::Nexus => '#',
    }
}

/// Team colour. Blue is the player by convention.
#[must_use]
pub const fn team_color(team: Team) -> Color {
    match team {
        Team::Blue => Color::Cyan,
        Team::Red => Color::LightRed,
    }
}

/// Colour for a health bar at a given fill, in per-mille.
///
/// TODO(Phase 4): implement — green above 600, yellow above 300, red below.
#[must_use]
pub fn health_color(fill_permille: i32) -> Color {
    let _ = fill_permille;
    todo!("Phase 4: health bar colour ramp")
}

/// Dimmed colour for a remembered, no-longer-visible unit.
#[must_use]
pub const fn ghost_color() -> Color {
    Color::DarkGray
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_kind_has_a_distinct_glyph() {
        let glyphs = [
            glyph(UnitKind::Hero),
            glyph(UnitKind::Minion),
            glyph(UnitKind::SuperMinion),
            glyph(UnitKind::Tower),
            glyph(UnitKind::Jungle),
            glyph(UnitKind::Nexus),
        ];
        let mut unique = glyphs.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), glyphs.len(), "glyphs must be distinguishable: {glyphs:?}");
    }

    #[test]
    fn the_teams_do_not_share_a_colour() {
        assert_ne!(team_color(Team::Blue), team_color(Team::Red));
    }
}
