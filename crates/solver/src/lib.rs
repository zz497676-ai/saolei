//! # nexus-solver
//!
//! The algorithm layer: it turns a [`BoardView`] into probabilities and proofs.
//!
//! ## The dual-engine rule
//!
//! Exact minesweeper solving is NP-hard, so a single naive solver either gives
//! wrong answers or blows the frame budget. This crate always follows the same
//! three steps (ARCH.md rule 2):
//!
//! 1. [`constraint::build`] + [`constraint::simplify`] — extract the CSP and
//!    reduce it by subset elimination.
//! 2. [`components::decompose`] — split it into independent sub-problems.
//!    **Never skip this.** It is what makes the rest affordable.
//! 3. Per component: [`exact::enumerate`] when it has at most
//!    [`exact::EXACT_THRESHOLD`] unknowns, otherwise
//!    [`monte_carlo::estimate`]. Results carry a [`exact::SolveMethod`] so
//!    callers can tell a proof from an estimate.
//!
//! ## What the caller gets
//!
//! A [`probability::ProbabilityMap`] of flat, already-decided verdicts —
//! position, probability, reason. The narrative layer reads those and writes
//! prose; it never does geometry (ARCH.md rule 4).
//!
//! ```no_run
//! use nexus_solver::{Budget, CspSolver, ProbabilityEngine};
//! # fn demo(view: &nexus_core::BoardView) {
//! let mut solver = CspSolver::new(0xC0FFEE);
//! let map = solver.analyze(view, Budget::default());
//!
//! for pos in &map.certain_safe {
//!     println!("({}, {}) is provably safe", pos.x, pos.y);
//! }
//! # }
//! ```
//!
//! [`BoardView`]: nexus_core::BoardView

pub mod collapse;
pub mod components;
pub mod constraint;
pub mod exact;
pub mod monte_carlo;
pub mod probability;

pub use collapse::CspCollapser;
pub use components::{decompose, Component};
pub use constraint::{build, simplify, Constraint, ConstraintSet};
pub use exact::{enumerate, ComponentResult, SolveMethod, EXACT_THRESHOLD};
pub use monte_carlo::{choose_method, estimate, DEFAULT_SAMPLES};
pub use probability::{Budget, CellVerdict, CspSolver, ProbabilityEngine, ProbabilityMap, Reason};
