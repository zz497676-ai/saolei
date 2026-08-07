//! Shared game state for the MCP server.
//!
//! One session owns one game plus its solver. `Arc<Mutex<_>>` rather than
//! borrows, per ARCH.md rule 3 — the transport hands out cheap clones and never
//! has to reason about lifetimes.

use std::sync::{Arc, Mutex, PoisonError};

use nexus_core::{
    Action, Difficulty, Engine, EngineError, GameState, MinesweeperEngine, MoveOutcome,
};
use nexus_solver::{Budget, CspSolver, ProbabilityMap};
use thiserror::Error;

/// Failures the transport layer has to turn into MCP tool errors.
#[derive(Debug, Error)]
pub enum SessionError {
    #[error(transparent)]
    Engine(#[from] EngineError),

    #[error("the session lock was poisoned by a panic in another request")]
    Poisoned,

    #[error("no game in progress; call new_game first")]
    NoGame,
}

impl<T> From<PoisonError<T>> for SessionError {
    fn from(_: PoisonError<T>) -> Self {
        Self::Poisoned
    }
}

/// One game plus the solver that analyzes it.
#[derive(Debug)]
pub struct GameSession {
    engine: MinesweeperEngine,
    solver: CspSolver,
    budget: Budget,
    seed: u64,
    /// Moves applied so far, so a hint can reference the game's history.
    move_count: u32,
}

impl GameSession {
    pub fn new(difficulty: Difficulty, seed: u64) -> Result<Self, EngineError> {
        Ok(Self {
            engine: MinesweeperEngine::new(difficulty, seed)?,
            solver: CspSolver::new(seed),
            budget: Budget { seed, ..Budget::default() },
            seed,
            move_count: 0,
        })
    }

    #[must_use]
    pub fn engine(&self) -> &MinesweeperEngine {
        &self.engine
    }

    #[must_use]
    pub fn state(&self) -> GameState {
        self.engine.state()
    }

    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    #[must_use]
    pub const fn move_count(&self) -> u32 {
        self.move_count
    }

    #[must_use]
    pub const fn budget(&self) -> Budget {
        self.budget
    }

    /// Applies an action and bumps the move counter.
    pub fn apply(&mut self, action: Action) -> Result<MoveOutcome, EngineError> {
        let outcome = self.engine.apply(action)?;
        self.move_count += 1;
        Ok(outcome)
    }

    /// Runs the solver against the current position.
    ///
    /// TODO(Phase 3): implement — take `engine.view()` and hand it to
    /// `solver.analyze` with `self.budget`.
    pub fn analyze(&mut self) -> ProbabilityMap {
        todo!("Phase 3: analyze the current view with the session budget")
    }

    /// Starts a fresh game in place.
    pub fn reset(&mut self, difficulty: Difficulty, seed: u64) -> Result<(), EngineError> {
        self.engine.reset(difficulty, seed)?;
        self.solver = CspSolver::new(seed);
        self.budget = Budget { seed, ..Budget::default() };
        self.seed = seed;
        self.move_count = 0;
        Ok(())
    }
}

/// Cheap, cloneable handle to the session. Held by every tool handler.
///
/// The engine is synchronous, so a `std::sync::Mutex` is correct here: no guard
/// is ever held across an `.await`.
#[derive(Debug, Clone)]
pub struct ServerState {
    inner: Arc<Mutex<GameSession>>,
}

impl ServerState {
    pub fn new(difficulty: Difficulty, seed: u64) -> Result<Self, EngineError> {
        Ok(Self { inner: Arc::new(Mutex::new(GameSession::new(difficulty, seed)?)) })
    }

    /// Runs `f` against the session under the lock.
    pub fn with<R>(&self, f: impl FnOnce(&mut GameSession) -> R) -> Result<R, SessionError> {
        let mut guard = self.inner.lock().map_err(SessionError::from)?;
        Ok(f(&mut guard))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn a_new_session_starts_ready() {
        let session = GameSession::new(Difficulty::BEGINNER, 42).unwrap();
        assert_eq!(session.state(), GameState::Ready);
        assert_eq!(session.seed(), 42);
        assert_eq!(session.move_count(), 0);
    }

    #[test]
    #[ignore = "Phase 2: implement Difficulty::validate"]
    fn server_state_is_shareable() {
        let state = ServerState::new(Difficulty::BEGINNER, 1).unwrap();
        let clone = state.clone();
        clone.with(|s| s.reset(Difficulty::EXPERT, 9)).unwrap().unwrap();
        let difficulty = state.with(|s| s.engine().difficulty()).unwrap();
        assert_eq!(difficulty, Difficulty::EXPERT, "both handles see one game");
    }

    #[test]
    #[ignore = "Phase 2: implement MinesweeperEngine::reveal"]
    fn applying_a_move_bumps_the_counter() {
        let mut session = GameSession::new(Difficulty::BEGINNER, 1).unwrap();
        session.apply(Action::Reveal(nexus_core::Pos::new(4, 4))).unwrap();
        assert_eq!(session.move_count(), 1);
    }
}
