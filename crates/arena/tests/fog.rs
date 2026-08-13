//! Fog of war: what a team is allowed to know.
//!
//! `WorldView` is the mechanism that makes "the bot cannot cheat" structural
//! rather than aspirational — `nexus_arena::bot::decide` takes `&WorldView` and
//! has no way to obtain a `&World`. These tests check the projection actually
//! withholds what it claims to.

mod common;

use nexus_arena::sim::Arena;

#[test]
#[ignore = "Phase 2: implement view_into"]
fn a_team_always_sees_its_own_units() {
    let sim = common::simulation(11);
    let view = sim.view(common::BLUE);
    assert!(view.visible.iter().any(|unit| unit.team == common::BLUE), "a team must see itself");
}

/// The core containment property.
#[test]
#[ignore = "Phase 2: implement view_into"]
fn units_outside_vision_do_not_appear_at_all() {
    // Both heroes start at opposite fountains, far beyond each other's vision.
    let sim = common::simulation(12);
    let blue = sim.view(common::BLUE);
    assert!(
        !blue
            .visible
            .iter()
            .any(|unit| unit.team == common::RED && unit.kind == nexus_arena::UnitKind::Hero),
        "the enemy hero starts in fog and must be absent, not merely hidden"
    );
}

/// A dimmed marker is fine; live data is not.
#[test]
#[ignore = "Phase 2: implement view_into and TeamMemory"]
fn a_remembered_enemy_carries_only_what_was_seen() {
    let mut sim = common::simulation(13);
    for _ in 0..600 {
        sim.step().expect("step");
    }
    let view = sim.view(common::BLUE);
    for ghost in &view.remembered {
        assert!(ghost.seen_at <= view.tick, "a sighting cannot be from the future");
        assert_ne!(ghost.team, common::BLUE, "own units are visible, never remembered");
    }
}

#[test]
#[ignore = "Phase 2: implement view_into"]
fn enemy_damage_timers_are_not_exposed() {
    let sim = common::simulation(14);
    let view = sim.view(common::BLUE);
    for unit in view.visible.iter().filter(|unit| unit.team != common::BLUE) {
        assert!(
            unit.last_damaged_tick.is_none(),
            "last_damaged_tick feeds the safe-to-recall test and is private to its owner"
        );
    }
}

/// `own_hero` is the only place private detail belongs, and it must describe the
/// observer's hero rather than anyone else's.
#[test]
#[ignore = "Phase 2: implement view_into"]
fn private_detail_is_scoped_to_the_observers_own_hero() {
    let sim = common::simulation(15);
    let blue = sim.view(common::BLUE).own_hero.expect("blue has a hero");
    let red = sim.view(common::RED).own_hero.expect("red has a hero");
    assert_ne!(blue.id, red.id, "each team's private view must describe its own hero");
}

/// Buffer reuse must not change the answer — the optimization in `view_into` is
/// only safe if a reused buffer is indistinguishable from a fresh one.
#[test]
#[ignore = "Phase 2: implement view_for and view_into"]
fn a_reused_buffer_matches_a_fresh_one() {
    let sim = common::simulation(16);
    let fresh = sim.view(common::BLUE);

    let mut reused = nexus_arena::WorldView::new();
    reused.visible.reserve(64);
    sim.view_into(common::BLUE, &mut reused);

    assert_eq!(fresh, reused);
}
