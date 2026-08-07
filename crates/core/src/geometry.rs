//! Coordinates and index math.
//!
//! Per ARCH.md rule 3 (lifetime-free design) every type here is `Copy` and
//! carries no lifetime parameter. The board is stored flat, so a cell is
//! addressed by a [`CellIdx`] handle rather than by a reference.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Handle into a flat cell buffer. `idx = y * width + x`.
pub type CellIdx = usize;

/// A cell coordinate. Origin is the top-left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Pos {
    pub x: u16,
    pub y: u16,
}

impl Pos {
    #[must_use]
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
}

impl From<(u16, u16)> for Pos {
    fn from((x, y): (u16, u16)) -> Self {
        Self::new(x, y)
    }
}

/// The eight neighbours of a cell, without heap allocation.
///
/// Fully implemented in Phase 1 — this is plumbing, not game logic. Codex only
/// needs to fill in [`Grid::neighbors`], which decides *which* neighbours exist.
#[derive(Clone, Copy, Debug, Default)]
pub struct Neighbors {
    items: [CellIdx; 8],
    len: u8,
    cursor: u8,
}

impl Neighbors {
    #[must_use]
    pub const fn new() -> Self {
        Self { items: [0; 8], len: 0, cursor: 0 }
    }

    /// Appends a neighbour.
    ///
    /// # Panics
    /// Panics if more than eight neighbours are pushed, which would mean the
    /// caller's adjacency logic is wrong.
    pub fn push(&mut self, idx: CellIdx) {
        assert!(self.len < 8, "a minesweeper cell has at most 8 neighbours");
        self.items[self.len as usize] = idx;
        self.len += 1;
    }

    #[must_use]
    pub fn as_slice(&self) -> &[CellIdx] {
        &self.items[..self.len as usize]
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Iterator for Neighbors {
    type Item = CellIdx;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor >= self.len {
            return None;
        }
        let idx = self.items[self.cursor as usize];
        self.cursor += 1;
        Some(idx)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = (self.len - self.cursor) as usize;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for Neighbors {}

impl FromIterator<CellIdx> for Neighbors {
    fn from_iter<I: IntoIterator<Item = CellIdx>>(iter: I) -> Self {
        let mut out = Self::new();
        for idx in iter {
            out.push(idx);
        }
        out
    }
}

/// Dimensions plus the index arithmetic shared by [`crate::Board`] and
/// [`crate::BoardView`].
///
/// Both the private board and the sanitized view embed a `Grid`, so the
/// coordinate math exists in exactly one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Grid {
    width: u16,
    height: u16,
}

impl Grid {
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn width(&self) -> u16 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// Total number of cells.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.width as usize * self.height as usize
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Returns `true` when `pos` lies inside the grid.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn contains(&self, pos: Pos) -> bool {
        let _ = pos;
        todo!("Phase 2: bounds check against width/height")
    }

    /// Converts a coordinate into a flat index, or `None` when out of bounds.
    ///
    /// TODO(Phase 2): implement as `y * width + x`, guarded by [`Grid::contains`].
    #[must_use]
    pub fn idx(&self, pos: Pos) -> Option<CellIdx> {
        let _ = pos;
        todo!("Phase 2: Pos -> CellIdx")
    }

    /// Converts a flat index back into a coordinate, or `None` when out of range.
    ///
    /// TODO(Phase 2): implement as `(idx % width, idx / width)`.
    #[must_use]
    pub fn pos(&self, idx: CellIdx) -> Option<Pos> {
        let _ = idx;
        todo!("Phase 2: CellIdx -> Pos")
    }

    /// The up-to-eight neighbours of `idx`, in row-major order.
    ///
    /// Corner cells have 3 neighbours, edge cells 5, interior cells 8. Must not
    /// wrap around row boundaries — that off-by-one is the classic bug here.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn neighbors(&self, idx: CellIdx) -> Neighbors {
        let _ = idx;
        todo!("Phase 2: 8-way adjacency without row wraparound")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbors_container_collects_and_iterates() {
        let n: Neighbors = [3usize, 7, 11].into_iter().collect();
        assert_eq!(n.len(), 3);
        assert_eq!(n.as_slice(), &[3, 7, 11]);
        assert_eq!(n.collect::<Vec<_>>(), vec![3, 7, 11]);
    }

    #[test]
    fn empty_neighbors_is_empty() {
        let n = Neighbors::new();
        assert!(n.is_empty());
        assert_eq!(n.as_slice(), &[] as &[CellIdx]);
    }

    #[test]
    fn grid_reports_dimensions() {
        let g = Grid::new(30, 16);
        assert_eq!(g.width(), 30);
        assert_eq!(g.height(), 16);
        assert_eq!(g.len(), 480);
        assert!(!g.is_empty());
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::idx / Grid::pos"]
    fn idx_and_pos_round_trip() {
        let g = Grid::new(30, 16);
        for idx in 0..g.len() {
            let pos = g.pos(idx).expect("index in range");
            assert_eq!(g.idx(pos), Some(idx));
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::idx / Grid::pos"]
    fn out_of_bounds_maps_to_none() {
        let g = Grid::new(9, 9);
        assert_eq!(g.idx(Pos::new(9, 0)), None);
        assert_eq!(g.idx(Pos::new(0, 9)), None);
        assert_eq!(g.pos(81), None);
        assert!(!g.contains(Pos::new(9, 9)));
        assert!(g.contains(Pos::new(8, 8)));
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::neighbors"]
    fn neighbor_counts_by_position() {
        let g = Grid::new(9, 9);
        let corner = g.idx(Pos::new(0, 0)).unwrap();
        let edge = g.idx(Pos::new(4, 0)).unwrap();
        let interior = g.idx(Pos::new(4, 4)).unwrap();

        assert_eq!(g.neighbors(corner).len(), 3);
        assert_eq!(g.neighbors(edge).len(), 5);
        assert_eq!(g.neighbors(interior).len(), 8);
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::neighbors"]
    fn neighbors_do_not_wrap_across_rows() {
        let g = Grid::new(9, 9);
        // Right edge of row 3 must not pick up the left edge of row 3 or 4.
        let right_edge = g.idx(Pos::new(8, 3)).unwrap();
        for n in g.neighbors(right_edge) {
            let pos = g.pos(n).unwrap();
            assert_eq!(pos.x, 7, "only column 7 and 8 are adjacent to column 8");
            assert!(pos.y.abs_diff(3) <= 1);
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Grid::neighbors"]
    fn adjacency_is_symmetric() {
        let g = Grid::new(7, 5);
        for a in 0..g.len() {
            for b in g.neighbors(a) {
                assert!(g.neighbors(b).any(|x| x == a), "{a} <-> {b} not symmetric");
            }
        }
    }
}
