//! Reproducibility: the property everything else in this crate is arranged to
//! protect.
//!
//! A match must be a pure function of `(seed, content, formulas, command log)`.
//! Every design decision in `ARCH.md` section 7 — the slot table instead of a
//! hash map, integer arithmetic instead of floats, a hand-written hasher instead
//! of `std`'s, a tie-breaker that does not read the clock — exists so that these
//! assertions can hold.

mod common;

use nexus_arena::sim::Arena;
use nexus_arena::{ArenaError, Command, Replay, SimFingerprint, UnitId};

/// The headline claim.
#[test]
#[ignore = "Phase 2: implement Simulation::new and step"]
fn the_same_seed_produces_the_same_match_tick_for_tick() {
    let mut first = common::simulation(0xABCD_1234);
    let mut second = common::simulation(0xABCD_1234);

    for tick in 0..2_000 {
        first.step().expect("step");
        second.step().expect("step");
        assert_eq!(
            first.world().state_hash(),
            second.world().state_hash(),
            "diverged at tick {tick}"
        );
    }
}

#[test]
#[ignore = "Phase 2: implement Simulation::new and step"]
fn different_seeds_produce_different_matches() {
    let mut first = common::simulation(1);
    let mut second = common::simulation(2);
    for _ in 0..2_000 {
        first.step().expect("step");
        second.step().expect("step");
    }
    assert_ne!(first.world().state_hash(), second.world().state_hash());
}

/// Identical commands at identical ticks must reproduce the match exactly.
#[test]
#[ignore = "Phase 2: implement Simulation and Replay"]
fn replaying_a_command_log_reproduces_the_match() {
    let commands = [
        (
            40u32,
            Command::AttackMove { actor: UnitId(0), destination: nexus_arena::Vec2::tiles(48, 16) },
        ),
        (200, Command::Recall { actor: UnitId(0) }),
        (400, Command::Stop { actor: UnitId(0) }),
    ];

    let mut recorded = common::simulation(7);
    for tick in 0..1_000u32 {
        for (at, command) in &commands {
            if *at == tick {
                recorded.apply(*command).expect("command");
            }
        }
        recorded.step().expect("step");
    }

    let mut replayed = common::simulation(7);
    for tick in 0..1_000u32 {
        for (at, command) in &commands {
            if *at == tick {
                replayed.apply(*command).expect("command");
            }
        }
        replayed.step().expect("step");
    }

    assert_eq!(recorded.world().state_hash(), replayed.world().state_hash());
}

/// Hashing `formulas.toml` alone would leave this hole: a hand-written
/// `impl Formulas` changes behaviour without touching any file, so two engines
/// that compute damage differently would accept each other's replays and then
/// diverge silently.
#[test]
#[ignore = "Phase 2: implement SimFingerprint::check"]
fn a_replay_recorded_under_different_formulas_is_refused() {
    let recorded = common::fingerprint();
    let current = SimFingerprint { formulas_id: 0xDEAD_BEEF, ..recorded };

    let replay = Replay::new(recorded, 7, "alpha", "beta");
    let error = replay.verify_against(&current).expect_err("must refuse");

    assert!(
        matches!(error, ArenaError::FingerprintMismatch { field: "formulas_id", .. }),
        "got {error:?}"
    );
}

#[test]
#[ignore = "Phase 2: implement SimFingerprint::check"]
fn a_replay_recorded_under_different_content_is_refused() {
    let recorded = common::fingerprint();
    let current = SimFingerprint { content_hash: 0x1234, ..recorded };
    let replay = Replay::new(recorded, 7, "alpha", "beta");
    assert!(replay.verify_against(&current).is_err());
}

#[test]
#[ignore = "Phase 2: implement SimFingerprint::check"]
fn a_matching_fingerprint_is_accepted() {
    let replay = Replay::new(common::fingerprint(), 7, "alpha", "beta");
    assert!(replay.verify_against(&common::fingerprint()).is_ok());
}

/// The state hash must actually depend on the state; a constant would make every
/// assertion in this file vacuous.
#[test]
#[ignore = "Phase 2: implement Simulation::step and World::state_hash"]
fn the_state_hash_moves_as_the_match_progresses() {
    let mut sim = common::simulation(3);
    let start = sim.world().state_hash();
    for _ in 0..300 {
        sim.step().expect("step");
    }
    assert_ne!(start, sim.world().state_hash());
}
