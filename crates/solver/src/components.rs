//! Connected component decomposition — the first half of ARCH.md rule 2.
//!
//! Exact minesweeper solving is NP-hard in the board size, but real boards
//! decompose into many small, independent sub-problems: two constraints only
//! interact if they share an unknown cell. Decomposing first turns one
//! intractable 100-variable problem into a dozen tractable 8-variable ones,
//! and is what makes the sub-16ms budget achievable at all.
//!
//! **Always decompose before solving.** Never hand a raw [`ConstraintSet`] to
//! the exact solver.

use nexus_core::CellIdx;

use crate::constraint::ConstraintSet;

/// An independent sub-problem: a set of constraints plus the unknowns they
/// jointly touch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Component {
    /// Indices into [`ConstraintSet::constraints`].
    pub constraint_ids: Vec<usize>,
    /// The unknown cells appearing in those constraints, deduplicated and sorted.
    pub cells: Vec<CellIdx>,
}

impl Component {
    /// Number of unknowns — the quantity that decides exact vs Monte Carlo.
    #[must_use]
    pub fn size(&self) -> usize {
        self.cells.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Position of `cell` within [`Component::cells`], used to index into the
    /// bitmask assignments the exact solver enumerates.
    ///
    /// TODO(Phase 2): implement (binary search — `cells` is sorted).
    #[must_use]
    pub fn local_index(&self, cell: CellIdx) -> Option<usize> {
        let _ = cell;
        todo!("Phase 2: map a global CellIdx to its position in `cells`")
    }
}

/// Splits a constraint set into independent components.
///
/// Two constraints belong to the same component when they share at least one
/// unknown cell; the relation is then closed transitively. Isolated cells
/// ([`ConstraintSet::isolated`]) participate in no component at all.
///
/// TODO(Phase 2): implement with union-find over constraint indices, keyed by
/// shared cells. Output components must have sorted, deduplicated `cells`.
#[must_use]
pub fn decompose(set: &ConstraintSet) -> Vec<Component> {
    let _ = set;
    todo!("Phase 2: union-find decomposition into independent sub-problems")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraint::Constraint;

    fn set_of(constraints: Vec<Constraint>) -> ConstraintSet {
        let mut frontier: Vec<CellIdx> =
            constraints.iter().flat_map(|c| c.cells.iter().copied()).collect();
        frontier.sort_unstable();
        frontier.dedup();
        ConstraintSet { constraints, frontier, isolated: Vec::new(), mines_left: 0 }
    }

    #[test]
    fn component_size_counts_unknowns() {
        let c = Component { constraint_ids: vec![0], cells: vec![1, 2, 3] };
        assert_eq!(c.size(), 3);
        assert!(!c.is_empty());
    }

    #[test]
    #[ignore = "Phase 2: implement decompose"]
    fn disjoint_constraints_form_separate_components() {
        let set =
            set_of(vec![Constraint::new(0, vec![1, 2], 1), Constraint::new(50, vec![80, 81], 1)]);
        let comps = decompose(&set);
        assert_eq!(comps.len(), 2);
        assert_eq!(comps.iter().map(Component::size).sum::<usize>(), 4);
    }

    #[test]
    #[ignore = "Phase 2: implement decompose"]
    fn overlapping_constraints_merge_into_one_component() {
        let set = set_of(vec![
            Constraint::new(0, vec![1, 2], 1),
            Constraint::new(1, vec![2, 3], 1),
            Constraint::new(2, vec![3, 4], 1),
        ]);
        let comps = decompose(&set);
        assert_eq!(comps.len(), 1, "the chain 1-2-3-4 is fully connected");
        assert_eq!(comps[0].cells, vec![1, 2, 3, 4]);
        assert_eq!(comps[0].constraint_ids.len(), 3);
    }

    #[test]
    #[ignore = "Phase 2: implement decompose"]
    fn isolated_cells_are_not_part_of_any_component() {
        let mut set = set_of(vec![Constraint::new(0, vec![1, 2], 1)]);
        set.isolated = vec![70, 71, 72];
        let comps = decompose(&set);
        assert_eq!(comps.len(), 1);
        assert!(comps[0].cells.iter().all(|c| !set.isolated.contains(c)));
    }

    #[test]
    #[ignore = "Phase 2: implement decompose + local_index"]
    fn local_index_addresses_the_assignment_bitmask() {
        let set = set_of(vec![Constraint::new(0, vec![9, 4, 7], 2)]);
        let comps = decompose(&set);
        let c = &comps[0];
        assert_eq!(c.cells, vec![4, 7, 9], "cells must be sorted");
        assert_eq!(c.local_index(4), Some(0));
        assert_eq!(c.local_index(9), Some(2));
        assert_eq!(c.local_index(5), None);
    }

    #[test]
    #[ignore = "Phase 2: implement decompose"]
    fn an_empty_set_decomposes_to_nothing() {
        assert!(decompose(&ConstraintSet::default()).is_empty());
    }
}
