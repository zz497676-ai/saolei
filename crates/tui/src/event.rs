//! Input handling.
//!
//! Terminal types come from `ratatui::crossterm`, never from a direct
//! `crossterm` dependency — see the note in `Cargo.toml`.

use ratatui::crossterm::event::KeyCode;

use crate::app::{App, Focus};

/// A semantic command, decoupled from the key that produced it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    MoveCursor { dx: i32, dy: i32 },
    Reveal,
    ToggleFlag,
    Chord,
    ToggleHeatmap,
    ToggleFocus,
    RequestHint,
    NewGame,
    Quit,
}

/// The key map, kept as data so the help panel can render it verbatim.
pub const KEYMAP: &[(&str, &str)] = &[
    ("h j k l / arrows", "move cursor"),
    ("space / enter", "reveal cell"),
    ("f", "toggle flag"),
    ("c", "chord"),
    ("p", "toggle probability heatmap"),
    ("?", "ask the assistant for a hint"),
    ("n", "new game"),
    ("tab", "switch between board and console"),
    ("q / esc", "quit"),
];

/// Translates a key press into a [`Command`], given the current focus.
///
/// When [`Focus::Console`] has focus, printable characters must go to the input
/// buffer instead of triggering board commands — otherwise typing "flag" into
/// the console would flag a cell.
///
/// TODO(Phase 4): implement.
#[must_use]
pub fn map_key(code: KeyCode, focus: Focus) -> Option<Command> {
    let _ = (code, focus);
    todo!("Phase 4: key -> Command, respecting console focus")
}

/// Applies a command to the app.
///
/// TODO(Phase 4): implement as a match over [`Command`], delegating to the
/// methods on [`App`].
pub fn handle(app: &mut App, command: Command) {
    let _ = (app, command);
    todo!("Phase 4: dispatch commands to App")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_keymap_entry_is_documented() {
        assert!(!KEYMAP.is_empty());
        for (keys, description) in KEYMAP {
            assert!(!keys.is_empty() && !description.is_empty());
        }
    }

    #[test]
    #[ignore = "Phase 4: implement map_key"]
    fn vim_and_arrow_keys_both_move_the_cursor() {
        assert_eq!(
            map_key(KeyCode::Char('l'), Focus::Board),
            Some(Command::MoveCursor { dx: 1, dy: 0 })
        );
        assert_eq!(
            map_key(KeyCode::Right, Focus::Board),
            Some(Command::MoveCursor { dx: 1, dy: 0 })
        );
        assert_eq!(
            map_key(KeyCode::Char('k'), Focus::Board),
            Some(Command::MoveCursor { dx: 0, dy: -1 })
        );
    }

    #[test]
    #[ignore = "Phase 4: implement map_key"]
    fn board_shortcuts_do_not_fire_while_typing_in_the_console() {
        assert_eq!(map_key(KeyCode::Char('f'), Focus::Board), Some(Command::ToggleFlag));
        assert_eq!(
            map_key(KeyCode::Char('f'), Focus::Console),
            None,
            "printable keys belong to the input buffer when the console has focus"
        );
    }

    #[test]
    #[ignore = "Phase 4: implement map_key"]
    fn tab_switches_focus_from_either_panel() {
        assert_eq!(map_key(KeyCode::Tab, Focus::Board), Some(Command::ToggleFocus));
        assert_eq!(map_key(KeyCode::Tab, Focus::Console), Some(Command::ToggleFocus));
    }

    #[test]
    #[ignore = "Phase 4: implement map_key"]
    fn escape_always_quits() {
        assert_eq!(map_key(KeyCode::Esc, Focus::Board), Some(Command::Quit));
        assert_eq!(map_key(KeyCode::Esc, Focus::Console), Some(Command::Quit));
    }
}
