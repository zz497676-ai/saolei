//! Monte Carlo estimation for large components — the second half of rule 2.
//!
//! When a component exceeds [`crate::exact::EXACT_THRESHOLD`] unknowns, enumeration is not
//! affordable inside a 16ms frame. Instead we sample satisfying assignments and
//! report frequencies. The estimate is approximate, so results from this engine
//! are tagged [`SolveMethod::MonteCarlo`] and are never reported as *proofs*:
//! a sampled 0.0 means "not seen in N samples", not "impossible".

use nexus_core::Rng64;

use crate::components::Component;
use crate::constraint::ConstraintSet;
use crate::exact::{ComponentResult, SolveMethod};

/// Default sample count. Chosen so an Expert-sized component still fits the
/// frame budget; tune against the `analyze_stays_within_the_frame_budget` test.
pub const DEFAULT_SAMPLES: usize = 20_000;

/// Estimates per-cell mine probabilities by sampling satisfying assignments.
///
/// Implementation notes for Phase 2:
/// - Naive rejection sampling (draw a random mask, test all constraints) has an
///   acceptance rate near zero on real boards. Use *constraint-guided* walking
///   instead: seed a random assignment, then repair violated constraints by
///   flipping cells, in the spirit of WalkSAT. Count a sample once every
///   constraint is satisfied.
/// - Give the walk a bounded repair budget per sample and abandon samples that
///   exceed it, so a contradictory board (over-flagged) terminates instead of
///   spinning.
/// - Accumulate the same `count_distribution` / `mine_counts` structure the
///   exact solver produces, so [`crate::probability`] can combine both engines
///   through one code path.
/// - Take the RNG by `&mut` so the caller controls the seed and results stay
///   reproducible.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn estimate(
    component: &Component,
    set: &ConstraintSet,
    samples: usize,
    rng: &mut Rng64,
) -> ComponentResult {
    let _ = (component, set, samples, rng);
    todo!("Phase 2: constraint-guided sampling with a bounded repair budget")
}

/// Picks the engine for a component according to ARCH.md rule 2.
///
/// Components of `EXACT_THRESHOLD` cells or fewer are solved exactly; larger
/// ones are sampled. This is the single decision point — no other code should
/// branch on component size.
#[must_use]
pub fn choose_method(component: &Component, exact_threshold: usize, samples: usize) -> SolveMethod {
    if component.size() <= exact_threshold {
        SolveMethod::Exact
    } else {
        SolveMethod::MonteCarlo { samples }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::EXACT_THRESHOLD;

    fn component_of(size: usize) -> Component {
        Component { constraint_ids: vec![0], cells: (0..size).collect() }
    }

    #[test]
    fn components_at_the_threshold_use_exact_solving() {
        let c = component_of(EXACT_THRESHOLD);
        assert_eq!(choose_method(&c, EXACT_THRESHOLD, DEFAULT_SAMPLES), SolveMethod::Exact);
    }

    #[test]
    fn components_above_the_threshold_fall_back_to_sampling() {
        let c = component_of(EXACT_THRESHOLD + 1);
        assert_eq!(
            choose_method(&c, EXACT_THRESHOLD, DEFAULT_SAMPLES),
            SolveMethod::MonteCarlo { samples: DEFAULT_SAMPLES }
        );
    }

    #[test]
    fn tiny_components_are_always_exact() {
        assert!(choose_method(&component_of(0), EXACT_THRESHOLD, 1).is_exact());
        assert!(choose_method(&component_of(1), EXACT_THRESHOLD, 1).is_exact());
    }
}
