//! The solver's public output — and the data contract behind ARCH.md rule 4.
//!
//! Rust does all the coordinate arithmetic and all the reasoning, then emits
//! flat, already-decided facts:
//!
//! ```text
//! { "x": 3, "y": 2, "probability": 1.0, "reason": "must_be_mine" }
//! ```
//!
//! The language model never computes an index, never walks a neighbourhood and
//! never decides what is safe. It reads these verdicts and writes the dialogue.

use std::time::Duration;

use nexus_core::{BoardView, Pos, Rng64};

use crate::exact::{SolveMethod, EXACT_THRESHOLD};
use crate::monte_carlo::DEFAULT_SAMPLES;

/// Why a cell got the probability it got.
///
/// This is the field the narrative layer switches on, so the variants are
/// deliberately coarse and human-meaningful rather than algorithmic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Reason {
    /// Proven mine. Every satisfying assignment puts a mine here.
    MustBeMine,
    /// Proven safe. No satisfying assignment puts a mine here.
    MustBeSafe,
    /// Exactly enumerated, but genuinely uncertain.
    Constrained,
    /// Sampled rather than enumerated. Treat 0.0/1.0 as "very likely", not proof.
    Estimated,
    /// Touches no revealed number; probability is the leftover mine density.
    Isolated,
    /// The board is contradictory (the player over-flagged), so no probability
    /// is meaningful. The narrative layer should call this out rather than
    /// pretend to advise.
    Contradiction,
}

impl Reason {
    /// `true` when this verdict is a proof, not an estimate.
    #[must_use]
    pub const fn is_certain(&self) -> bool {
        matches!(self, Self::MustBeMine | Self::MustBeSafe)
    }
}

/// One cell's verdict.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellVerdict {
    pub pos: Pos,
    /// `P(this cell is a mine)`, in `[0.0, 1.0]`.
    pub probability: f64,
    pub reason: Reason,
    pub method: SolveMethod,
}

/// The full analysis of a board position.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProbabilityMap {
    /// One entry per hidden cell.
    pub verdicts: Vec<CellVerdict>,
    /// Cells proven to be mines. Safe to auto-flag.
    pub certain_mines: Vec<Pos>,
    /// Cells proven to be safe. Safe to auto-reveal.
    pub certain_safe: Vec<Pos>,
    /// The lowest-risk cell to click when nothing is provably safe.
    pub best_move: Option<Pos>,
    /// Probability attached to [`ProbabilityMap::best_move`].
    pub best_move_risk: f64,
    /// Wall-clock time spent. Watched by the frame-budget test.
    pub elapsed_micros: u64,
    /// `true` when the analysis had to fall back to sampling anywhere.
    pub used_sampling: bool,
}

impl ProbabilityMap {
    /// `true` when a provably correct move exists, so the player never has to guess.
    #[must_use]
    pub fn has_certain_move(&self) -> bool {
        !self.certain_safe.is_empty() || !self.certain_mines.is_empty()
    }

    /// The verdict for a specific cell, if it was analyzed.
    #[must_use]
    pub fn verdict(&self, pos: Pos) -> Option<&CellVerdict> {
        self.verdicts.iter().find(|v| v.pos == pos)
    }

    /// The single most useful conclusion to narrate: a proven mine first (more
    /// dramatic), then a proven safe cell, then the best guess.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn headline(&self) -> Option<CellVerdict> {
        todo!("Phase 2: pick the highest-value verdict for the narrative layer")
    }

    #[must_use]
    pub fn elapsed(&self) -> Duration {
        Duration::from_micros(self.elapsed_micros)
    }
}

/// Time and precision budget for one analysis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Soft deadline. ARCH.md rule 2 sets this at one 60fps frame.
    pub max_micros: u64,
    /// Component size at or below which exact enumeration is used.
    pub exact_threshold: usize,
    /// Sample count for components above the threshold.
    pub mc_samples: usize,
    /// Seed, so a given position always analyzes identically.
    pub seed: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            max_micros: 16_000,
            exact_threshold: EXACT_THRESHOLD,
            mc_samples: DEFAULT_SAMPLES,
            seed: 0x5EED_1234_ABCD_0001,
        }
    }
}

/// Anything that can turn a board position into probabilities.
///
/// Lifetime-free and object-safe, so the MCP session can hold a
/// `Box<dyn ProbabilityEngine>`.
pub trait ProbabilityEngine: std::fmt::Debug {
    fn analyze(&mut self, view: &BoardView, budget: Budget) -> ProbabilityMap;
}

/// The reference solver: constraint extraction, subset reduction, connected
/// component decomposition, then exact or sampled solving per component.
#[derive(Debug, Default)]
pub struct CspSolver {
    rng: Rng64,
}

impl CspSolver {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng64::new(seed) }
    }

    /// Current PRNG state, exposed so a session can be snapshotted.
    #[must_use]
    pub fn rng_state(&self) -> u64 {
        self.rng.state()
    }
}

impl ProbabilityEngine for CspSolver {
    /// The pipeline Phase 2 must implement:
    ///
    /// 1. [`crate::constraint::build`] the constraint set from `view`.
    /// 2. [`crate::constraint::simplify`] it via subset reduction.
    /// 3. [`crate::components::decompose`] into independent components — this
    ///    step is mandatory, see rule 2.
    /// 4. Per component, [`crate::monte_carlo::choose_method`] then either
    ///    [`crate::exact::enumerate`] or [`crate::monte_carlo::estimate`].
    /// 5. Combine components against the global mine budget: the joint
    ///    probability of a configuration depends on how the remaining mines are
    ///    distributed across components *and* the isolated cells, weighted by
    ///    the binomial coefficient for the isolated region. Skipping this step
    ///    is the classic minesweeper-solver bug — per-component probabilities
    ///    alone are wrong near the endgame.
    /// 6. Assign [`Reason`]s, collect `certain_mines` / `certain_safe`, and pick
    ///    `best_move` as the global minimum probability (preferring isolated
    ///    cells on ties, since opening one yields more information).
    /// 7. Record `elapsed_micros`.
    ///
    /// Must degrade gracefully: an over-flagged, contradictory board yields
    /// [`Reason::Contradiction`] verdicts rather than a panic or a hang.
    ///
    /// TODO(Phase 2): implement.
    fn analyze(&mut self, view: &BoardView, budget: Budget) -> ProbabilityMap {
        let _ = (view, budget);
        todo!("Phase 2: full CSP pipeline (see the doc comment for the 7 steps)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_budget_encodes_the_frame_deadline() {
        let b = Budget::default();
        assert_eq!(b.max_micros, 16_000, "one 60fps frame, per ARCH.md rule 2");
        assert_eq!(b.exact_threshold, EXACT_THRESHOLD);
    }

    #[test]
    fn certainty_predicates() {
        assert!(Reason::MustBeMine.is_certain());
        assert!(Reason::MustBeSafe.is_certain());
        assert!(!Reason::Estimated.is_certain());
        assert!(!Reason::Constrained.is_certain());
        assert!(!Reason::Contradiction.is_certain());
    }

    #[test]
    fn an_empty_map_offers_no_certain_move() {
        let map = ProbabilityMap::default();
        assert!(!map.has_certain_move());
        assert!(map.verdict(Pos::new(0, 0)).is_none());
    }

    #[test]
    fn verdict_lookup_finds_the_matching_cell() {
        let map = ProbabilityMap {
            verdicts: vec![CellVerdict {
                pos: Pos::new(3, 2),
                probability: 1.0,
                reason: Reason::MustBeMine,
                method: SolveMethod::Exact,
            }],
            ..Default::default()
        };
        assert_eq!(map.verdict(Pos::new(3, 2)).unwrap().reason, Reason::MustBeMine);
        assert!(map.verdict(Pos::new(0, 0)).is_none());
    }

    #[test]
    #[ignore = "Phase 2: implement ProbabilityMap::headline"]
    fn headline_prefers_a_proven_mine() {
        let map = ProbabilityMap {
            verdicts: vec![
                CellVerdict {
                    pos: Pos::new(0, 0),
                    probability: 0.0,
                    reason: Reason::MustBeSafe,
                    method: SolveMethod::Exact,
                },
                CellVerdict {
                    pos: Pos::new(3, 2),
                    probability: 1.0,
                    reason: Reason::MustBeMine,
                    method: SolveMethod::Exact,
                },
            ],
            certain_mines: vec![Pos::new(3, 2)],
            certain_safe: vec![Pos::new(0, 0)],
            ..Default::default()
        };
        assert_eq!(map.headline().unwrap().pos, Pos::new(3, 2));
    }

    #[test]
    #[ignore = "Phase 2: implement ProbabilityMap::headline"]
    fn headline_falls_back_to_the_best_guess() {
        let map = ProbabilityMap {
            verdicts: vec![CellVerdict {
                pos: Pos::new(1, 1),
                probability: 0.33,
                reason: Reason::Constrained,
                method: SolveMethod::Exact,
            }],
            best_move: Some(Pos::new(1, 1)),
            best_move_risk: 0.33,
            ..Default::default()
        };
        assert_eq!(map.headline().unwrap().pos, Pos::new(1, 1));
    }
}
