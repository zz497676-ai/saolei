//! Turning a board view into a constraint satisfaction problem.
//!
//! Each revealed number `n` with `f` adjacent flags and a set `S` of adjacent
//! hidden cells becomes the linear constraint `sum(S) == n - f`. That, plus the
//! global "there are exactly `total_mines` mines" constraint, is the whole
//! problem.

use nexus_core::{BoardView, CellIdx};

/// One revealed number, expressed as "exactly `mines` of these `cells` are mines".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constraint {
    /// The hidden, unflagged neighbours of the revealed cell.
    pub cells: Vec<CellIdx>,
    /// The number shown, minus the flags already placed around it.
    pub mines: u8,
    /// The revealed cell this came from, for explanation strings.
    pub origin: CellIdx,
}

impl Constraint {
    #[must_use]
    pub fn new(origin: CellIdx, cells: Vec<CellIdx>, mines: u8) -> Self {
        Self { cells, mines, origin }
    }

    /// `true` when the constraint forces every cell to be a mine.
    #[must_use]
    pub fn is_all_mines(&self) -> bool {
        !self.cells.is_empty() && usize::from(self.mines) == self.cells.len()
    }

    /// `true` when the constraint forces every cell to be safe.
    #[must_use]
    pub fn is_all_safe(&self) -> bool {
        !self.cells.is_empty() && self.mines == 0
    }

    /// A constraint with no unknowns left carries no information.
    #[must_use]
    pub fn is_trivial(&self) -> bool {
        self.cells.is_empty()
    }
}

/// The complete problem extracted from a board view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstraintSet {
    /// One entry per revealed number that still has hidden neighbours.
    pub constraints: Vec<Constraint>,
    /// Hidden cells adjacent to at least one revealed number.
    pub frontier: Vec<CellIdx>,
    /// Hidden cells adjacent to no revealed number. Not part of any constraint,
    /// so their probability comes from the leftover mine density alone.
    pub isolated: Vec<CellIdx>,
    /// Mines not yet accounted for by flags. Can be negative if the player
    /// over-flagged, in which case the CSP has no solution and the solver must
    /// degrade gracefully rather than panic.
    pub mines_left: i32,
}

impl ConstraintSet {
    /// `true` when there is nothing to solve.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.constraints.is_empty() && self.isolated.is_empty()
    }

    /// Total number of unknown cells.
    #[must_use]
    pub fn unknown_count(&self) -> usize {
        self.frontier.len() + self.isolated.len()
    }
}

/// Extracts the constraint set from a sanitized board view.
///
/// Note the input: a [`BoardView`], never a `Board`. The solver has no access
/// to mine bits by construction (ARCH.md rule 4).
///
/// Rules:
/// - skip revealed cells with no hidden neighbours (they teach nothing),
/// - subtract adjacent flags from the shown number,
/// - flagged cells are *not* unknowns; the player has committed to them,
/// - `mines_left` is `total_mines - flags_placed`.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn build(view: &BoardView) -> ConstraintSet {
    let _ = view;
    todo!("Phase 2: extract constraints, frontier, isolated cells and mines_left")
}

/// Removes redundant constraints and subtracts subsets from supersets.
///
/// If constraint A's cells are a subset of B's, then B can be rewritten as
/// `B \ A` with `B.mines - A.mines`. This "subset reduction" resolves a large
/// share of real boards before any search happens and dramatically shrinks the
/// components the exact solver has to enumerate.
///
/// TODO(Phase 2): implement — iterate to a fixed point, dropping trivial
/// constraints as they appear.
pub fn simplify(set: &mut ConstraintSet) {
    let _ = set;
    todo!("Phase 2: subset reduction to a fixed point")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraint_predicates() {
        assert!(Constraint::new(0, vec![1, 2, 3], 3).is_all_mines());
        assert!(Constraint::new(0, vec![1, 2, 3], 0).is_all_safe());
        assert!(Constraint::new(0, vec![], 0).is_trivial());
        assert!(!Constraint::new(0, vec![1, 2, 3], 1).is_all_mines());
    }

    #[test]
    fn an_empty_set_has_nothing_to_solve() {
        let set = ConstraintSet::default();
        assert!(set.is_empty());
        assert_eq!(set.unknown_count(), 0);
    }
}
