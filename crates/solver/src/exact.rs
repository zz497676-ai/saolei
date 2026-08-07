//! Exact CSP enumeration for small components (<= [`EXACT_THRESHOLD`] cells).
//!
//! Enumerates every satisfying assignment of a component by backtracking, then
//! derives per-cell probabilities by counting. Because assignments are weighted
//! by how many mines they use — and the global mine budget must be shared
//! across components — the result also reports the distribution over mine
//! counts, which [`crate::probability`] uses to combine components correctly.

use crate::components::Component;
use crate::constraint::ConstraintSet;

/// Above this many unknowns in a single component, fall back to Monte Carlo.
///
/// Exact enumeration is `O(2^n)` in the worst case; 20 unknowns is roughly the
/// point where a component can still be enumerated inside the frame budget.
/// See ARCH.md rule 2.
pub const EXACT_THRESHOLD: usize = 20;

/// Which engine produced a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case", tag = "engine"))]
pub enum SolveMethod {
    /// Every satisfying assignment was enumerated. Probabilities are exact.
    Exact,
    /// Probabilities are frequency estimates over `samples` draws.
    MonteCarlo { samples: usize },
}

impl SolveMethod {
    /// `true` when a probability of exactly 0.0 or 1.0 constitutes a proof.
    #[must_use]
    pub const fn is_exact(&self) -> bool {
        matches!(self, Self::Exact)
    }
}

/// Per-component solution summary.
///
/// `probabilities` is parallel to [`Component::cells`], so entry `i` is the
/// mine probability of `component.cells[i]`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentResult {
    /// `P(mine)` for each cell, in component-local order.
    pub probabilities: Vec<f64>,
    /// `count_distribution[k]` is the number of satisfying assignments using
    /// exactly `k` mines (or, for Monte Carlo, the sample count).
    pub count_distribution: Vec<f64>,
    /// `mine_counts[k][i]` is how many of the `count_distribution[k]`
    /// assignments place a mine on local cell `i`. Needed to reweight
    /// probabilities once the global mine budget is applied.
    pub mine_counts: Vec<Vec<f64>>,
    /// Total number of satisfying assignments found (or samples accepted).
    pub total_assignments: f64,
    pub method: SolveMethod,
}

impl ComponentResult {
    /// An empty result for a component with no cells.
    #[must_use]
    pub fn empty(method: SolveMethod) -> Self {
        Self {
            probabilities: Vec::new(),
            count_distribution: Vec::new(),
            mine_counts: Vec::new(),
            total_assignments: 0.0,
            method,
        }
    }

    /// `true` when the component turned out to be unsatisfiable — which means
    /// the player over-flagged. Callers must handle this without panicking.
    #[must_use]
    pub fn is_unsatisfiable(&self) -> bool {
        self.total_assignments == 0.0 && !self.probabilities.is_empty()
    }
}

/// Enumerates every satisfying assignment of `component`.
///
/// Implementation notes for Phase 2:
/// - Order cells by how many constraints they appear in; assigning the most
///   constrained cell first prunes hardest.
/// - Maintain, per constraint, a running `(mines_assigned, cells_remaining)`
///   pair so a partial assignment can be rejected as soon as
///   `mines_assigned > required` or `mines_assigned + cells_remaining < required`.
///   Without this pruning a 20-cell component will blow the frame budget.
/// - Represent an assignment as a `u32` bitmask over `component.cells`; the
///   threshold of 20 keeps that comfortably in range.
///
/// # Panics
/// Should not panic. An over-flagged board yields zero assignments, reported
/// via [`ComponentResult::is_unsatisfiable`].
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn enumerate(component: &Component, set: &ConstraintSet) -> ComponentResult {
    let _ = (component, set);
    todo!("Phase 2: backtracking enumeration with constraint propagation")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_matches_the_architecture_rule() {
        assert_eq!(EXACT_THRESHOLD, 20);
    }

    #[test]
    fn solve_method_exactness() {
        assert!(SolveMethod::Exact.is_exact());
        assert!(!SolveMethod::MonteCarlo { samples: 10_000 }.is_exact());
    }

    #[test]
    fn empty_result_is_not_unsatisfiable() {
        assert!(!ComponentResult::empty(SolveMethod::Exact).is_unsatisfiable());
    }
}
