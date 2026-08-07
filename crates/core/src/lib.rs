//! # nexus-core
//!
//! NEXUS-SWEEPER's pure logic layer: the board, the cells, and the game state
//! machine. Nothing here knows about async runtimes, terminals, or language
//! models — see `ARCH.md` for the layering rules this crate is bound by.
//!
//! ## The two invariants worth knowing
//!
//! **Mines are never fabricated.** Mine bits can only be written through
//! [`Board::apply_layout`], and every layout must first survive
//! [`MineLayout::validate_against`], which checks it against every number the
//! player has already seen. Mines are placed lazily on the first reveal, so the
//! first click is provably safe; if the game is running in
//! [`LayoutPolicy::Collapsing`] mode, later re-draws are confined to the
//! constraint solution space by the same validator.
//!
//! **Privileged information does not leak.** [`Cell`] keeps its mine bit
//! private, and the only board projection exposed on the [`Engine`] trait is
//! [`BoardView`], which reports hidden cells as [`CellView::Hidden`] no matter
//! what is underneath. The solver, the MCP server and the TUI all consume
//! `BoardView`, so cheating is not a matter of discipline — it is unreachable.
//!
//! ## Quick tour
//!
//! ```no_run
//! use nexus_core::{Action, Difficulty, Engine, MinesweeperEngine, Pos};
//!
//! let mut engine = MinesweeperEngine::new(Difficulty::BEGINNER, 0xC0FFEE)?;
//! let outcome = engine.apply(Action::Reveal(Pos::new(4, 4)))?;
//! println!("opened {} cells, now {:?}", outcome.revealed.len(), outcome.state);
//! # Ok::<(), nexus_core::EngineError>(())
//! ```

pub mod board;
pub mod cell;
pub mod engine;
pub mod error;
pub mod game;
pub mod geometry;
pub mod layout;
pub mod rng;
pub mod view;

pub use board::{Board, BoardCounts};
pub use cell::{Cell, CellState, CellView};
pub use engine::{Engine, MinesweeperEngine};
pub use error::{EngineError, LayoutViolation};
pub use game::{Action, Difficulty, GameState, MoveOutcome};
pub use geometry::{CellIdx, Grid, Neighbors, Pos};
pub use layout::{
    place_mines, CollapseBias, CollapseRequest, Collapser, LayoutPolicy, MineLayout,
    SharedCollapser,
};
pub use rng::Rng64;
pub use view::BoardView;
