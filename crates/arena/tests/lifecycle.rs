//! Unit identity across death and respawn.
//!
//! `UnitId` is a slot index into an append-only table, and slots are never
//! recycled. That is what lets a bot's target lock, the client's camera and an
//! in-flight projectile all keep resolving after their subject dies.

mod common;

use nexus_arena::sim::Arena;
use nexus_arena::unit::UnitKind;

/// The property that spawning a fresh unit on respawn would destroy.
#[test]
#[ignore = "Phase 2: implement Simulation and respawn"]
fn a_hero_keeps_its_id_across_death_and_respawn() {
    let mut sim = common::simulation(21);
    let hero = sim.world().hero_of(common::BLUE).expect("blue hero");

    // Run long enough for at least one death and respawn cycle.
    for _ in 0..6_000 {
        sim.step().expect("step");
    }

    let after = sim.world().hero_of(common::BLUE).expect("blue hero still exists");
    assert_eq!(hero, after, "a respawned hero must keep its identity");
}

#[test]
#[ignore = "Phase 2: implement Simulation and spawn"]
fn a_dead_units_id_still_resolves() {
    let mut sim = common::simulation(22);
    for _ in 0..3_000 {
        sim.step().expect("step");
    }
    for index in 0..sim.world().unit_count() {
        let id = nexus_arena::UnitId(index as u32);
        assert!(sim.world().unit(id).is_some(), "slot {index} stopped resolving");
    }
}

/// `alive` must stay ascending. A respawning hero pushed onto the end would make
/// traversal order — and therefore damage resolution order and the RNG stream —
/// depend on who happened to die earlier in the match.
#[test]
#[ignore = "Phase 2: implement mark_alive with ordered insertion"]
fn the_alive_list_stays_sorted_across_respawns() {
    let mut sim = common::simulation(23);
    for tick in 0..6_000 {
        sim.step().expect("step");
        let alive = sim.world().alive();
        assert!(
            alive.windows(2).all(|pair| pair[0] < pair[1]),
            "alive lost its ordering at tick {tick}: {alive:?}"
        );
    }
}

#[test]
#[ignore = "Phase 2: implement Simulation::new"]
fn setup_spawns_units_in_the_documented_order() {
    // Documented in `Simulation::new`: heroes, then towers, then nexuses. Test
    // fixtures and the client's camera both depend on this.
    let sim = common::simulation(24);
    let kinds: Vec<UnitKind> = (0..6)
        .filter_map(|index| sim.world().unit(nexus_arena::UnitId(index)))
        .map(|unit| unit.kind)
        .collect();
    assert_eq!(
        kinds,
        vec![
            UnitKind::Hero,
            UnitKind::Hero,
            UnitKind::Tower,
            UnitKind::Tower,
            UnitKind::Nexus,
            UnitKind::Nexus
        ]
    );
}

#[test]
#[ignore = "Phase 2: implement Simulation and wave spawning"]
fn minion_corpses_are_never_recycled() {
    let mut sim = common::simulation(25);
    for _ in 0..2_000 {
        sim.step().expect("step");
    }
    let count = sim.world().unit_count();
    for _ in 0..1_000 {
        sim.step().expect("step");
    }
    assert!(
        sim.world().unit_count() >= count,
        "the unit table must only ever grow; a shrinking table means slots are being reused"
    );
}
