//! Fixed-point space. Integers only — no floats reach this crate.
//!
//! ## Units
//!
//! Positions are **micro-units**: `UU` = 1_000_000 µu to one map tile. A 96×32
//! tile arena spans 9.6e7 µu, which fits an `i32` with an order of magnitude to
//! spare. Every intermediate product widens to `i64`, and the cone test widens
//! to `i128`.
//!
//! ## Why not floats
//!
//! Not because IEEE 754 is non-deterministic — basic `+ - * /` and `sqrt` are
//! reproducible across platforms in Rust. The actual hazards are `sin`, `cos`,
//! `atan2` and `powf`, whose libm implementations are not guaranteed bit-identical
//! across platforms or versions, plus rounding drift that makes a long match's
//! state hash fragile. Integers sidestep both, and make state hashing exact.
//! `clippy::float_arithmetic` is denied crate-wide to keep it that way.
//!
//! ## No square roots in hit tests
//!
//! Range, cone and projectile tests all compare *squared* quantities or dot
//! products, so they are exact. [`isqrt`] exists only for movement normalization
//! — where its rounding is absorbed by the residual accumulator described in
//! [`crate::unit`] — and for display.

use serde::{Deserialize, Serialize};

/// Micro-units per map tile.
pub const UU: i32 = 1_000_000;

/// Simulation time, in ticks. 20 ticks per second; see [`crate::rules::TICK_MS`].
pub type Tick = u32;

/// A fixed-point position or direction, in micro-units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0, y: 0 };

    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Builds a position from whole tiles.
    #[must_use]
    pub const fn tiles(x: i32, y: i32) -> Self {
        Self { x: x * UU, y: y * UU }
    }

    #[must_use]
    pub const fn sub(self, other: Self) -> Self {
        Self { x: self.x - other.x, y: self.y - other.y }
    }

    #[must_use]
    pub const fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }

    /// Squared length. Widened to `i64`: a full-diagonal vector squares to ~1e16,
    /// which overflows `i32` by eight orders of magnitude.
    #[must_use]
    pub const fn len_sq(self) -> i64 {
        self.x as i64 * self.x as i64 + self.y as i64 * self.y as i64
    }

    /// Length, rounded down. Prefer [`Vec2::len_sq`] wherever a comparison will do.
    #[must_use]
    pub const fn magnitude(self) -> i64 {
        isqrt(self.len_sq())
    }

    #[must_use]
    pub const fn dot(self, other: Self) -> i64 {
        self.x as i64 * other.x as i64 + self.y as i64 * other.y as i64
    }

    /// Rescales to length `UU`, or returns `None` for the zero vector.
    ///
    /// Callers that need a direction must handle the `None` case explicitly —
    /// there is no "default facing" that would be correct for every caller.
    #[must_use]
    pub fn normalized(self) -> Option<Self> {
        let len = self.magnitude();
        if len == 0 {
            return None;
        }
        let x = (self.x as i64 * i64::from(UU)) / len;
        let y = (self.y as i64 * i64::from(UU)) / len;
        Some(Self { x: clamp_i64_to_i32(x), y: clamp_i64_to_i32(y) })
    }
}

/// Squared distance between two points.
#[must_use]
pub const fn dist_sq(a: Vec2, b: Vec2) -> i64 {
    b.sub(a).len_sq()
}

/// Is `b` within `range` micro-units of `a`? Exact: no square root taken.
#[must_use]
pub const fn within(a: Vec2, b: Vec2, range: i32) -> bool {
    dist_sq(a, b) <= range as i64 * range as i64
}

/// Integer square root, rounding down. Newton's method.
///
/// Hand-rolled rather than `i64::isqrt`, which stabilized in Rust 1.84 while
/// this workspace's MSRV is 1.82.
#[must_use]
pub const fn isqrt(value: i64) -> i64 {
    if value <= 0 {
        return 0;
    }
    let mut x = value;
    let mut y = x.wrapping_add(1) / 2;
    while y < x {
        x = y;
        y = (x + value / x) / 2;
    }
    x
}

const fn clamp_i64_to_i32(value: i64) -> i32 {
    if value > i32::MAX as i64 {
        i32::MAX
    } else if value < i32::MIN as i64 {
        i32::MIN
    } else {
        value as i32
    }
}

/// Is `target` inside the cone at `origin` facing `dir` with the given half-angle?
///
/// `cos_half_angle_permille` is `cos(θ) * 1000`, where θ is the **half**-angle, so
/// a 120° cone passes -500 and a 60° cone passes +500.
///
/// # The sign split, and why it is not optional
///
/// The condition is `cos α ≥ cos θ`, i.e. `dot / (|v||dir|) ≥ cos θ`. Squaring to
/// stay in integers is only valid once both sides are known non-negative:
///
/// - **`cos θ ≥ 0`** (θ ≤ 90°, cone at most 180° wide): the right side is
///   non-negative, so `dot` must be too, and squaring preserves the inequality.
/// - **`cos θ < 0`** (θ > 90°, cone wider than 180°): anything in the front
///   half-plane (`dot ≥ 0`) is inside automatically. Behind it both sides are
///   negative, and squaring **reverses** the comparison.
///
/// A single `dot > 0 && dot² ≥ …` form — the obvious first draft — silently
/// discards every target in the rear arc of a wide cone.
#[must_use]
pub fn in_cone(origin: Vec2, dir: Vec2, target: Vec2, cos_half_angle_permille: i32) -> bool {
    let v = target.sub(origin);
    let v_sq = i128::from(v.len_sq());
    if v_sq == 0 {
        // Standing on the caster: inside every cone.
        return true;
    }
    let d_sq = i128::from(dir.len_sq());
    if d_sq == 0 {
        return false;
    }

    let dot = i128::from(v.dot(dir));
    let cos = i128::from(cos_half_angle_permille);
    let lhs = dot * dot * 1_000_000;
    let rhs = cos * cos * v_sq * d_sq;

    if cos_half_angle_permille >= 0 {
        dot >= 0 && lhs >= rhs
    } else {
        dot >= 0 || lhs <= rhs
    }
}

/// How far along the segment `from → to` the point `p` projects.
///
/// Returns a dot product, not a distance: it is monotone in the true distance
/// along the path, which is all an ordering needs. Used to pick the *nearest*
/// unit a projectile crosses — iteration order is by `UnitId`, which has nothing
/// to do with position, so "first intersecting unit found" would let a projectile
/// pass through a near target to strike a far one.
#[must_use]
pub const fn projection_along(from: Vec2, to: Vec2, p: Vec2) -> i64 {
    p.sub(from).dot(to.sub(from))
}

/// Squared distance from `p` to the segment `a → b`.
///
/// Used for projectile sweeps: testing the segment a projectile covers this tick
/// against unit hitboxes is what stops a fast projectile from tunnelling straight
/// through a target between two ticks.
#[must_use]
pub const fn point_segment_dist_sq(a: Vec2, b: Vec2, p: Vec2) -> i64 {
    let ab = b.sub(a);
    let ab_sq = ab.len_sq();
    if ab_sq == 0 {
        return dist_sq(a, p);
    }
    let ap = p.sub(a);
    let t = ap.dot(ab);
    if t <= 0 {
        return ap.len_sq();
    }
    if t >= ab_sq {
        return dist_sq(b, p);
    }
    // Perpendicular component: |ap|² - t²/|ab|². Computed this way rather than
    // by materializing the closest point, because the naive form squares a
    // product of two already-large values and overflows even `i128`.
    let perp = ap.len_sq() as i128 - (t as i128 * t as i128) / ab_sq as i128;
    if perp < 0 {
        0
    } else {
        perp as i64
    }
}

/// The playable rectangle, in micro-units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub width: i32,
    pub height: i32,
}

impl Bounds {
    #[must_use]
    pub const fn tiles(width: i32, height: i32) -> Self {
        Self { width: width * UU, height: height * UU }
    }

    /// Clamps `p` into the rectangle, keeping `radius` clear of every wall.
    ///
    /// Every displacement in the simulation funnels through here during the write
    /// phase — dashes, knockbacks, respawn teleports, recall landings. Clamping at
    /// each producer instead would mean finding all of them, and then finding the
    /// next one somebody adds.
    #[must_use]
    pub const fn clamp_point(&self, p: Vec2, radius: i32) -> Vec2 {
        let max_x = self.width - radius;
        let max_y = self.height - radius;
        let x = if p.x < radius {
            radius
        } else if p.x > max_x {
            max_x
        } else {
            p.x
        };
        let y = if p.y < radius {
            radius
        } else if p.y > max_y {
            max_y
        } else {
            p.y
        };
        Vec2 { x, y }
    }

    #[must_use]
    pub const fn contains(&self, p: Vec2) -> bool {
        p.x >= 0 && p.y >= 0 && p.x <= self.width && p.y <= self.height
    }
}

/// The lane, as a polyline minions walk along.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lane {
    waypoints: Vec<Vec2>,
}

impl Lane {
    /// # Errors
    /// Returns `None` if fewer than two waypoints are given.
    #[must_use]
    pub fn new(waypoints: Vec<Vec2>) -> Option<Self> {
        if waypoints.len() < 2 {
            return None;
        }
        Some(Self { waypoints })
    }

    #[must_use]
    pub fn waypoints(&self) -> &[Vec2] {
        &self.waypoints
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.waypoints.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.waypoints.is_empty()
    }

    /// The waypoint at `index`, walking the lane in the given direction.
    ///
    /// `Team::Blue` walks the stored order; `Team::Red` walks it reversed, so one
    /// polyline serves both sides and the map cannot become asymmetric by
    /// accident.
    #[must_use]
    pub fn waypoint(&self, index: usize, reversed: bool) -> Option<Vec2> {
        let resolved = if reversed { self.waypoints.len().checked_sub(index + 1)? } else { index };
        self.waypoints.get(resolved).copied()
    }
}

// Test code is exempt from the crate's panic ban: an `expect` in a test is a
// failed assertion, which is exactly what a test is for. The ban exists to keep
// panicking paths out of the *simulation*.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn isqrt_is_exact_on_squares_and_floors_between() {
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(1), 1);
        assert_eq!(isqrt(4), 2);
        assert_eq!(isqrt(8), 2);
        assert_eq!(isqrt(9), 3);
        assert_eq!(isqrt(-5), 0);
        assert_eq!(isqrt(1_000_000_000_000), 1_000_000);
    }

    #[test]
    fn within_is_inclusive_at_the_boundary() {
        let origin = Vec2::ZERO;
        assert!(within(origin, Vec2::new(300, 400), 500));
        assert!(!within(origin, Vec2::new(300, 401), 500));
    }

    #[test]
    fn normalized_rejects_the_zero_vector() {
        assert!(Vec2::ZERO.normalized().is_none());
    }

    #[test]
    fn normalized_has_unit_length() {
        let dir = Vec2::new(3 * UU, 4 * UU).normalized().expect("non-zero");
        // Rounding down can cost a micro-unit; anything closer is unreachable
        // in integer arithmetic.
        assert!((dir.magnitude() - i64::from(UU)).abs() <= 2, "got {}", dir.magnitude());
    }

    // --- cone tests -------------------------------------------------------
    //
    // The 200° case is the one that matters: a first-draft `dot > 0 && …` form
    // passes every narrow-cone test here and fails only this one.

    /// cos(30°) ≈ 0.866 — a 60°-wide cone.
    const COS_30: i32 = 866;
    /// cos(60°) = 0.5 — a 120°-wide cone.
    const COS_60: i32 = 500;
    /// cos(100°) ≈ -0.174 — a 200°-wide cone.
    const COS_100: i32 = -174;

    fn at_angle_degrees(degrees: i32) -> Vec2 {
        // Hand-tabulated so the test itself stays float-free.
        match degrees {
            0 => Vec2::new(1_000_000, 0),
            45 => Vec2::new(707_107, 707_107),
            90 => Vec2::new(0, 1_000_000),
            95 => Vec2::new(-87_156, 996_195),
            135 => Vec2::new(-707_107, 707_107),
            180 => Vec2::new(-1_000_000, 0),
            _ => unreachable!("untabulated angle"),
        }
    }

    #[test]
    fn narrow_cone_accepts_the_front_and_rejects_the_flank() {
        let facing = Vec2::new(UU, 0);
        assert!(in_cone(Vec2::ZERO, facing, at_angle_degrees(0), COS_30));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(45), COS_30));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(90), COS_30));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(180), COS_30));
    }

    #[test]
    fn half_plane_cone_accepts_exactly_the_front() {
        let facing = Vec2::new(UU, 0);
        assert!(in_cone(Vec2::ZERO, facing, at_angle_degrees(45), COS_60));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(90), COS_60));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(135), COS_60));
    }

    /// The regression that the segmented form exists for.
    #[test]
    fn wide_cone_reaches_behind_the_caster() {
        let facing = Vec2::new(UU, 0);
        // 95° off-axis is inside a 200° cone (half-angle 100°) and sits in the
        // rear half-plane, where `dot` is negative.
        let behind = at_angle_degrees(95);
        assert!(behind.dot(facing) < 0, "test fixture must be in the rear half-plane");
        assert!(
            in_cone(Vec2::ZERO, facing, behind, COS_100),
            "a 200-degree cone must reach 95 degrees off-axis"
        );
    }

    #[test]
    fn wide_cone_still_has_a_blind_spot_directly_behind() {
        let facing = Vec2::new(UU, 0);
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(180), COS_100));
        assert!(!in_cone(Vec2::ZERO, facing, at_angle_degrees(135), COS_100));
    }

    #[test]
    fn a_target_on_the_caster_is_always_inside() {
        assert!(in_cone(Vec2::ZERO, Vec2::new(UU, 0), Vec2::ZERO, COS_30));
    }

    #[test]
    fn zero_direction_hits_nothing() {
        assert!(!in_cone(Vec2::ZERO, Vec2::ZERO, Vec2::new(UU, 0), COS_30));
    }

    // --- segment tests ----------------------------------------------------

    #[test]
    fn point_segment_distance_handles_perpendicular_and_endpoints() {
        let a = Vec2::new(0, 0);
        let b = Vec2::new(10 * UU, 0);
        // Perpendicular from the middle.
        assert_eq!(
            point_segment_dist_sq(a, b, Vec2::new(5 * UU, 3 * UU)),
            (3i64 * 1_000_000).pow(2)
        );
        // Past the far end: measured from `b`, not from the infinite line.
        assert_eq!(point_segment_dist_sq(a, b, Vec2::new(12 * UU, 0)), (2i64 * 1_000_000).pow(2));
        // Before the near end.
        assert_eq!(point_segment_dist_sq(a, b, Vec2::new(-2 * UU, 0)), (2i64 * 1_000_000).pow(2));
        // On the segment.
        assert_eq!(point_segment_dist_sq(a, b, Vec2::new(4 * UU, 0)), 0);
    }

    #[test]
    fn degenerate_segment_falls_back_to_point_distance() {
        let a = Vec2::new(UU, UU);
        assert_eq!(point_segment_dist_sq(a, a, Vec2::new(UU, 4 * UU)), (3i64 * 1_000_000).pow(2));
    }

    #[test]
    fn projection_orders_points_along_the_path() {
        let from = Vec2::new(0, 0);
        let to = Vec2::new(10 * UU, 0);
        let near = projection_along(from, to, Vec2::new(2 * UU, 500_000));
        let far = projection_along(from, to, Vec2::new(7 * UU, -500_000));
        assert!(near < far, "projection must increase along the path");
    }

    // --- bounds -----------------------------------------------------------

    #[test]
    fn clamp_keeps_a_radius_clear_of_every_wall() {
        let bounds = Bounds::tiles(96, 32);
        let radius = 300_000;
        let clamped = bounds.clamp_point(Vec2::new(-5 * UU, 40 * UU), radius);
        assert_eq!(clamped.x, radius);
        assert_eq!(clamped.y, bounds.height - radius);
        assert!(bounds.contains(clamped));
    }

    #[test]
    fn clamp_leaves_interior_points_alone() {
        let bounds = Bounds::tiles(96, 32);
        let inside = Vec2::tiles(40, 16);
        assert_eq!(bounds.clamp_point(inside, 300_000), inside);
    }

    // --- lane -------------------------------------------------------------

    #[test]
    fn lane_needs_at_least_two_waypoints() {
        assert!(Lane::new(vec![]).is_none());
        assert!(Lane::new(vec![Vec2::ZERO]).is_none());
        assert!(Lane::new(vec![Vec2::ZERO, Vec2::tiles(1, 1)]).is_some());
    }

    #[test]
    fn lane_reversal_mirrors_the_walk_order() {
        let lane = Lane::new(vec![Vec2::tiles(0, 0), Vec2::tiles(5, 5), Vec2::tiles(10, 10)])
            .expect("three waypoints");
        assert_eq!(lane.waypoint(0, false), Some(Vec2::tiles(0, 0)));
        assert_eq!(lane.waypoint(0, true), Some(Vec2::tiles(10, 10)));
        assert_eq!(lane.waypoint(2, true), Some(Vec2::tiles(0, 0)));
        assert_eq!(lane.waypoint(3, false), None);
        assert_eq!(lane.waypoint(3, true), None);
    }
}
