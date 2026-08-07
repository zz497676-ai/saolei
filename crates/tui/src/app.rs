//! Application state.
//!
//! Owns the engine, the solver and the UI state. Lifetime-free (ARCH.md rule 3)
//! so the render functions can take `&App` without any borrow gymnastics.

use nexus_core::{Difficulty, MinesweeperEngine, Pos};
use nexus_solver::{CspSolver, ProbabilityMap};

/// Which panel has keyboard focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    Board,
    Console,
}

/// A line in the hacker console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleLine {
    pub text: String,
    pub kind: ConsoleKind,
}

/// Who said it — drives the colour in the console widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleKind {
    /// Engine output: moves, results, errors.
    System,
    /// The AI assistant's voice.
    Assistant,
    /// Something the player typed.
    Player,
    /// A warning or error.
    Alert,
}

/// Top-level application state.
#[derive(Debug)]
pub struct App {
    engine: MinesweeperEngine,
    solver: CspSolver,
    /// Cached analysis of the current position, refreshed after each move.
    analysis: Option<ProbabilityMap>,
    cursor: Pos,
    focus: Focus,
    /// Whether the probability heatmap overlay is visible.
    heatmap_visible: bool,
    console: Vec<ConsoleLine>,
    input: String,
    should_quit: bool,
}

impl App {
    /// Builds the app around a fresh game.
    pub fn new(difficulty: Difficulty, seed: u64) -> Result<Self, nexus_core::EngineError> {
        Ok(Self {
            engine: MinesweeperEngine::new(difficulty, seed)?,
            solver: CspSolver::new(seed),
            analysis: None,
            cursor: Pos::new(difficulty.width / 2, difficulty.height / 2),
            focus: Focus::Board,
            heatmap_visible: false,
            console: Vec::new(),
            input: String::new(),
            should_quit: false,
        })
    }

    #[must_use]
    pub fn engine(&self) -> &MinesweeperEngine {
        &self.engine
    }

    #[must_use]
    pub const fn cursor(&self) -> Pos {
        self.cursor
    }

    #[must_use]
    pub const fn focus(&self) -> Focus {
        self.focus
    }

    #[must_use]
    pub const fn heatmap_visible(&self) -> bool {
        self.heatmap_visible
    }

    #[must_use]
    pub fn analysis(&self) -> Option<&ProbabilityMap> {
        self.analysis.as_ref()
    }

    #[must_use]
    pub fn console(&self) -> &[ConsoleLine] {
        &self.console
    }

    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }

    #[must_use]
    pub const fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn toggle_heatmap(&mut self) {
        self.heatmap_visible = !self.heatmap_visible;
    }

    pub fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Board => Focus::Console,
            Focus::Console => Focus::Board,
        };
    }

    /// Appends a line to the console, trimming the scrollback.
    pub fn log(&mut self, kind: ConsoleKind, text: impl Into<String>) {
        const SCROLLBACK: usize = 500;
        self.console.push(ConsoleLine { text: text.into(), kind });
        if self.console.len() > SCROLLBACK {
            self.console.drain(..self.console.len() - SCROLLBACK);
        }
    }

    /// Moves the cursor, clamping at the board edges.
    ///
    /// TODO(Phase 4): implement — clamp rather than wrap.
    pub fn move_cursor(&mut self, dx: i32, dy: i32) {
        let _ = (dx, dy);
        todo!("Phase 4: clamped cursor movement")
    }

    /// Applies a player action at the cursor and logs the result.
    ///
    /// TODO(Phase 4): implement — apply, log the outcome (or the error), then
    /// call [`App::refresh_analysis`].
    pub fn act(&mut self, action: nexus_core::Action) {
        let _ = action;
        todo!("Phase 4: apply the action, log it, refresh the analysis")
    }

    /// Re-runs the solver against the current position.
    ///
    /// Called after every move. Must stay inside the frame budget — that is
    /// exactly what ARCH.md rule 2 buys.
    ///
    /// TODO(Phase 4): implement.
    pub fn refresh_analysis(&mut self) {
        todo!("Phase 4: analyze engine.view() and cache the result")
    }

    /// Handles a line typed into the console.
    ///
    /// Commands to support: `help`, `hint`, `auto` (play every provably safe
    /// move), `flag`, `heat`, `new <difficulty>`, `quit`.
    ///
    /// TODO(Phase 4): implement.
    pub fn submit_input(&mut self) {
        todo!("Phase 4: parse and execute the console command")
    }

    /// Pushes a character into the console input buffer.
    pub fn push_char(&mut self, c: char) {
        self.input.push(c);
    }

    /// Removes the last character from the console input buffer.
    pub fn pop_char(&mut self) {
        self.input.pop();
    }

    /// The solver's PRNG state, exposed for the status bar's seed readout.
    #[must_use]
    pub fn solver_state(&self) -> u64 {
        self.solver.rng_state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn a_new_app_starts_on_the_board_with_the_cursor_centred() {
        let app = App::new(Difficulty::BEGINNER, 1).unwrap();
        assert_eq!(app.focus(), Focus::Board);
        assert_eq!(app.cursor(), Pos::new(4, 4));
        assert!(!app.heatmap_visible());
        assert!(!app.should_quit());
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn toggles_flip_state() {
        let mut app = App::new(Difficulty::BEGINNER, 1).unwrap();
        app.toggle_heatmap();
        assert!(app.heatmap_visible());
        app.toggle_focus();
        assert_eq!(app.focus(), Focus::Console);
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn the_console_scrollback_is_bounded() {
        let mut app = App::new(Difficulty::BEGINNER, 1).unwrap();
        for i in 0..600 {
            app.log(ConsoleKind::System, format!("line {i}"));
        }
        assert_eq!(app.console().len(), 500);
        assert_eq!(app.console().last().unwrap().text, "line 599");
    }

    #[test]
    #[ignore = "Phase 4: implement App::move_cursor"]
    fn the_cursor_clamps_at_the_edges() {
        let mut app = App::new(Difficulty::BEGINNER, 1).unwrap();
        app.move_cursor(-100, -100);
        assert_eq!(app.cursor(), Pos::new(0, 0));
        app.move_cursor(100, 100);
        assert_eq!(app.cursor(), Pos::new(8, 8));
    }
}
