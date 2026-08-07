//! The engine trait and its default implementation.

use crate::board::Board;
use crate::error::EngineError;
use crate::game::{Action, Difficulty, GameState, MoveOutcome};
use crate::geometry::Pos;
use crate::layout::{CollapseBias, LayoutPolicy, SharedCollapser};
use crate::rng::Rng64;
use crate::view::BoardView;

/// The contract every front-end (TUI, MCP server, tests) drives the game through.
///
/// Object-safe on purpose — no generic methods, no lifetime parameters — so the
/// MCP session can hold a `Box<dyn Engine>` and swap implementations without
/// touching the transport layer (ARCH.md rule 3).
pub trait Engine: std::fmt::Debug {
    /// Board dimensions and mine budget.
    fn difficulty(&self) -> Difficulty;

    /// Current state machine position.
    fn state(&self) -> GameState;

    /// Sanitized snapshot. This is the *only* board accessor on the trait —
    /// there is deliberately no way to reach the mine bits through `Engine`.
    fn view(&self) -> BoardView;

    /// Applies a player action.
    fn apply(&mut self, action: Action) -> Result<MoveOutcome, EngineError>;

    /// Starts a fresh game. `seed` makes the resulting board reproducible.
    fn reset(&mut self, difficulty: Difficulty, seed: u64) -> Result<(), EngineError>;

    /// `total_mines - flags_placed`. May be negative when the player over-flags.
    fn remaining_mines(&self) -> i32;
}

/// The reference [`Engine`].
#[derive(Debug)]
pub struct MinesweeperEngine {
    board: Board,
    state: GameState,
    rng: Rng64,
    policy: LayoutPolicy,
    bias: CollapseBias,
    collapser: Option<SharedCollapser>,
    flags_placed: u16,
}

// The private helpers below are called from `reveal` / `toggle_flag` /
// `chord`, which are still `todo!()`. Remove this `allow` in Phase 2.
#[allow(dead_code)]
impl MinesweeperEngine {
    /// Creates a classic (non-collapsing) game.
    pub fn new(difficulty: Difficulty, seed: u64) -> Result<Self, EngineError> {
        Ok(Self {
            board: Board::new(difficulty)?,
            state: GameState::Ready,
            rng: Rng64::new(seed),
            policy: LayoutPolicy::FixedAfterFirstClick,
            bias: CollapseBias::Fair,
            collapser: None,
            flags_placed: 0,
        })
    }

    /// Enables [`LayoutPolicy::Collapsing`] with the given collapser.
    ///
    /// The engine still validates everything the collapser returns, so an
    /// incorrect implementation degrades to "board never changes" rather than
    /// to an inconsistent game.
    #[must_use]
    pub fn with_collapser(mut self, collapser: SharedCollapser, bias: CollapseBias) -> Self {
        self.policy = LayoutPolicy::Collapsing;
        self.bias = bias;
        self.collapser = Some(collapser);
        self
    }

    #[must_use]
    pub const fn policy(&self) -> LayoutPolicy {
        self.policy
    }

    #[must_use]
    pub const fn bias(&self) -> CollapseBias {
        self.bias
    }

    #[must_use]
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Current PRNG state, so a session can be snapshotted and replayed.
    #[must_use]
    pub fn rng_state(&self) -> u64 {
        self.rng.state()
    }

    #[must_use]
    pub fn has_collapser(&self) -> bool {
        self.collapser.is_some()
    }

    /// Places mines on the first reveal, keeping `origin` and its neighbours clear.
    ///
    /// TODO(Phase 2): build the safe zone (origin + neighbours), call
    /// [`crate::layout::place_mines`], validate it with
    /// [`crate::layout::MineLayout::validate_against`] against the current
    /// view, then hand it to [`Board::apply_layout`] and move to
    /// [`GameState::Playing`].
    fn ensure_mines_placed(&mut self, origin: Pos) -> Result<(), EngineError> {
        let _ = origin;
        todo!("Phase 2: deferred first-click-safe mine placement (rule 1)")
    }

    /// Re-draws the board from the current solution space before revealing
    /// `target`, when running under [`LayoutPolicy::Collapsing`].
    ///
    /// Must be a no-op when there is no collapser, when the policy is
    /// `FixedAfterFirstClick`, or when the collapser returns `None`. Any layout
    /// that fails validation must be discarded — never adopted.
    ///
    /// TODO(Phase 2): implement.
    fn maybe_collapse(&mut self, target: Pos) -> Result<(), EngineError> {
        let _ = target;
        todo!("Phase 2: constraint-bounded collapse, re-validated before adoption")
    }

    /// Opens `origin`, cascading through the zero region.
    ///
    /// Revealing a cell whose `adjacent_mines` is 0 must also reveal all its
    /// neighbours, transitively — a BFS/flood fill. The cascade stops at
    /// numbered cells (they are revealed but not expanded) and must never open
    /// a flagged cell.
    ///
    /// Appends every opened cell to `out.revealed` in visit order.
    ///
    /// TODO(Phase 2): implement with an explicit queue, not recursion — an
    /// Expert board can cascade over hundreds of cells.
    fn flood_reveal(&mut self, origin: Pos, out: &mut MoveOutcome) {
        let _ = (origin, out);
        todo!("Phase 2: BFS zero-region expansion")
    }

    /// Handles [`Action::Reveal`].
    ///
    /// TODO(Phase 2): reject flagged/already-revealed/out-of-bounds cells,
    /// place mines on the first click, run the optional collapse, then either
    /// detonate or flood-reveal, and finally re-evaluate the win condition.
    fn reveal(&mut self, pos: Pos) -> Result<MoveOutcome, EngineError> {
        let _ = pos;
        todo!("Phase 2: reveal")
    }

    /// Handles [`Action::ToggleFlag`].
    ///
    /// TODO(Phase 2): flip Hidden <-> Flagged, keep `flags_placed` in sync, and
    /// reject revealed cells.
    fn toggle_flag(&mut self, pos: Pos) -> Result<MoveOutcome, EngineError> {
        let _ = pos;
        todo!("Phase 2: toggle flag")
    }

    /// Handles [`Action::Chord`].
    ///
    /// Only fires on a revealed number whose adjacent flag count equals that
    /// number; then reveals every remaining hidden neighbour. If the player
    /// flagged the wrong cells this legitimately detonates a mine — that is the
    /// player's error, not the engine's.
    ///
    /// A chord on a cell that does not meet the condition is a no-op, not an
    /// error.
    ///
    /// TODO(Phase 2): implement.
    fn chord(&mut self, pos: Pos) -> Result<MoveOutcome, EngineError> {
        let _ = pos;
        todo!("Phase 2: chord")
    }

    /// Re-checks the win condition and updates `self.state`.
    ///
    /// TODO(Phase 2): implement via [`Board::is_cleared`].
    fn update_win_state(&mut self) {
        todo!("Phase 2: promote Playing -> Won when the board is cleared")
    }
}

impl Engine for MinesweeperEngine {
    fn difficulty(&self) -> Difficulty {
        self.board.difficulty()
    }

    fn state(&self) -> GameState {
        self.state
    }

    fn view(&self) -> BoardView {
        self.board.view(self.state)
    }

    fn apply(&mut self, action: Action) -> Result<MoveOutcome, EngineError> {
        if self.state.is_over() {
            return Err(EngineError::GameOver);
        }
        match action {
            Action::Reveal(pos) => self.reveal(pos),
            Action::ToggleFlag(pos) => self.toggle_flag(pos),
            Action::Chord(pos) => self.chord(pos),
        }
    }

    fn reset(&mut self, difficulty: Difficulty, seed: u64) -> Result<(), EngineError> {
        self.board = Board::new(difficulty)?;
        self.state = GameState::Ready;
        self.rng = Rng64::new(seed);
        self.flags_placed = 0;
        Ok(())
    }

    fn remaining_mines(&self) -> i32 {
        i32::from(self.board.total_mines()) - i32::from(self.flags_placed)
    }
}
