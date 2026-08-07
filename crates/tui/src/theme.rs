//! Cyberpunk palette and glyphs.
//!
//! Fully specified in Phase 1 — this is data, not logic, and pinning it down
//! now keeps the visual identity consistent no matter who writes the widgets.

use ratatui::style::Color;

/// Terminal background. Near-black with a blue cast, not pure black.
pub const BG: Color = Color::Rgb(8, 10, 18);
/// Panel background, one step lighter than [`BG`].
pub const BG_PANEL: Color = Color::Rgb(14, 17, 28);
/// Inactive borders and rules.
pub const BORDER: Color = Color::Rgb(38, 46, 68);
/// Border of the focused panel.
pub const BORDER_ACTIVE: Color = Color::Rgb(0, 229, 255);

/// Primary accent — cyan. Cursor, focus, headings.
pub const ACCENT: Color = Color::Rgb(0, 229, 255);
/// Secondary accent — magenta. The AI assistant's voice.
pub const ACCENT_ALT: Color = Color::Rgb(255, 0, 128);
/// Tertiary accent — amber. Warnings and flag counts.
pub const ACCENT_WARN: Color = Color::Rgb(255, 176, 0);
/// Success — the green of a proven-safe cell.
pub const ACCENT_SAFE: Color = Color::Rgb(0, 255, 148);
/// Danger — the red of a proven mine.
pub const ACCENT_DANGER: Color = Color::Rgb(255, 45, 85);

/// Body text.
pub const TEXT: Color = Color::Rgb(198, 208, 235);
/// De-emphasized text: hints, timestamps, closed cells.
pub const TEXT_DIM: Color = Color::Rgb(92, 104, 138);

/// Number colours 1..=8, mirroring classic minesweeper but pushed to neon.
pub const NUMBER_COLORS: [Color; 8] = [
    Color::Rgb(0, 178, 255),   // 1 blue
    Color::Rgb(0, 255, 148),   // 2 green
    Color::Rgb(255, 45, 85),   // 3 red
    Color::Rgb(160, 120, 255), // 4 violet
    Color::Rgb(255, 176, 0),   // 5 amber
    Color::Rgb(0, 229, 255),   // 6 cyan
    Color::Rgb(230, 235, 255), // 7 white
    Color::Rgb(120, 132, 168), // 8 grey
];

/// Heatmap ramp from safest to most dangerous, used by the probability overlay.
///
/// Deliberately runs green -> cyan -> amber -> red rather than a single hue
/// sweep, so adjacent risk bands stay distinguishable on low-colour terminals.
pub const HEAT_RAMP: [Color; 6] = [
    Color::Rgb(0, 255, 148),   // ~0.0 provably safe
    Color::Rgb(0, 229, 255),   // low
    Color::Rgb(120, 200, 255), // below average
    Color::Rgb(255, 214, 102), // elevated
    Color::Rgb(255, 138, 0),   // high
    Color::Rgb(255, 45, 85),   // ~1.0 proven mine
];

/// Glyph for a hidden cell.
pub const GLYPH_HIDDEN: &str = "▓";
/// Glyph for a revealed empty cell.
pub const GLYPH_EMPTY: &str = "·";
/// Glyph for a flag.
pub const GLYPH_FLAG: &str = "⚑";
/// Glyph for a mine in the post-mortem.
pub const GLYPH_MINE: &str = "✷";
/// Glyph for the mine that ended the game.
pub const GLYPH_DETONATED: &str = "✖";
/// Glyph for a flag that turned out to be wrong.
pub const GLYPH_MISFLAG: &str = "✗";

/// Prompt prefix for the hacker console.
pub const CONSOLE_PROMPT: &str = "nexus@sweeper:~$ ";

/// Picks a heatmap colour for a mine probability in `[0.0, 1.0]`.
///
/// TODO(Phase 4): implement by bucketing `probability` across [`HEAT_RAMP`],
/// clamping out-of-range inputs rather than panicking.
#[must_use]
pub fn heat_color(probability: f64) -> Color {
    let _ = probability;
    todo!("Phase 4: map a probability onto HEAT_RAMP")
}

/// Colour for a revealed number `1..=8`. Returns [`TEXT_DIM`] for 0 or out of range.
///
/// TODO(Phase 4): implement.
#[must_use]
pub fn number_color(n: u8) -> Color {
    let _ = n;
    todo!("Phase 4: index NUMBER_COLORS, guarding 0 and >8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_is_fully_specified() {
        assert_eq!(NUMBER_COLORS.len(), 8);
        assert_eq!(HEAT_RAMP.len(), 6);
    }

    #[test]
    fn the_ramp_runs_from_safe_to_dangerous() {
        assert_eq!(HEAT_RAMP[0], ACCENT_SAFE);
        assert_eq!(HEAT_RAMP[HEAT_RAMP.len() - 1], ACCENT_DANGER);
    }

    #[test]
    #[ignore = "Phase 4: implement heat_color"]
    fn heat_color_spans_the_ramp_and_clamps() {
        assert_eq!(heat_color(0.0), HEAT_RAMP[0]);
        assert_eq!(heat_color(1.0), HEAT_RAMP[5]);
        assert_eq!(heat_color(-1.0), HEAT_RAMP[0], "out of range must clamp, not panic");
        assert_eq!(heat_color(2.0), HEAT_RAMP[5]);
    }

    #[test]
    #[ignore = "Phase 4: implement number_color"]
    fn number_color_maps_one_through_eight() {
        assert_eq!(number_color(1), NUMBER_COLORS[0]);
        assert_eq!(number_color(8), NUMBER_COLORS[7]);
        assert_eq!(number_color(0), TEXT_DIM);
        assert_eq!(number_color(9), TEXT_DIM);
    }
}
