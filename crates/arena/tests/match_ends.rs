//! The end-to-end test: two bots, no human, played to a conclusion.
//!
//! This is the completion criterion for a playable engine. Passing it means
//! waves, economy, targeting, towers, the bot state machine and the win condition
//! are genuinely connected, not merely green in isolation.
//!
//! The loop is bounded, so a stalemate fails an assertion rather than hanging CI.
//! That distinction matters: with `nexus_decay` off by default, "the match ends"
//! is a strong tendency produced by escalating minions and super minions, not an
//! arithmetic certainty.

mod common;

use std::time::Instant;

use nexus_arena::bot::{decide, BotBrain};
use nexus_arena::sim::Arena;
use nexus_arena::world::Outcome;

/// Runs a headless bot-versus-bot match, returning the outcome and tick count.
fn play(seed: u64) -> (Outcome, u32) {
    let mut sim = common::simulation(seed);
    let rules = common::test_rules();
    let mut blue = BotBrain::new(common::BLUE, rules.bot);
    let mut red = BotBrain::new(common::RED, rules.bot);

    let mut blue_view = nexus_arena::WorldView::new();
    let mut red_view = nexus_arena::WorldView::new();

    for tick in 0..rules.max_ticks {
        sim.view_into(common::BLUE, &mut blue_view);
        sim.view_into(common::RED, &mut red_view);

        for (brain, view) in [(&mut blue, &blue_view), (&mut red, &red_view)] {
            let (commands, shop) = decide(brain, view);
            for command in commands {
                let _ = sim.apply(command);
            }
            for command in shop {
                let _ = sim.apply_shop(command);
            }
        }

        sim.step().expect("step");
        if sim.outcome().is_over() {
            return (sim.outcome(), tick);
        }
    }
    (sim.outcome(), rules.max_ticks)
}

/// The headline assertion.
#[test]
#[ignore = "Phase 2: implement the simulation and the bot"]
fn two_bots_play_a_match_to_a_destroyed_nexus() {
    let (outcome, tick) = play(0x0005_EED1);
    assert!(
        matches!(outcome, Outcome::Winner(_)),
        "no winner after {tick} ticks — a lane stalemate means the bot state machine \
         or the escalation rules need looking at, not that the test is wrong"
    );
}

/// A single seed could be luck. Several make a stalemate visible as a pattern.
#[test]
#[ignore = "Phase 2: implement the simulation and the bot"]
fn matches_resolve_across_several_seeds() {
    for seed in [1u64, 2, 3, 4, 5] {
        let (outcome, tick) = play(seed);
        assert!(matches!(outcome, Outcome::Winner(_)), "seed {seed} stalled at tick {tick}");
    }
}

/// With the escape hatch enabled, termination stops being a tendency and becomes
/// arithmetic. This checks the hatch itself works, for callers who need it.
#[test]
#[ignore = "Phase 2: implement nexus decay"]
fn nexus_decay_guarantees_termination() {
    let mut rules = common::test_rules();
    rules.escalation.nexus_decay_after = Some(600);
    rules.escalation.nexus_decay_per_tick = 20;

    let mut sim = nexus_arena::Simulation::new(
        rules.clone(),
        common::test_content(),
        common::formulas(),
        99,
        "alpha",
        "beta",
    )
    .expect("fixture content is well formed");

    // Idle bots: no commands at all. Decay alone must still finish the match.
    for _ in 0..rules.max_ticks {
        sim.step().expect("step");
        if sim.outcome().is_over() {
            return;
        }
    }
    panic!("nexus decay failed to terminate an idle match");
}

/// `cargo test` builds in debug, where per-tick allocation is 20–50x more
/// expensive. A budget here keeps the view-buffer reuse policy honest instead of
/// letting the suite silently get slower.
#[test]
#[ignore = "Phase 2: implement the simulation and the bot"]
fn a_headless_match_stays_inside_its_wall_clock_budget() {
    let started = Instant::now();
    let _ = play(0xB0DE);
    let elapsed = started.elapsed();
    assert!(
        elapsed.as_secs() < 10,
        "a headless match took {elapsed:?}; check that view_into is reusing its buffers \
         and that the bot is decided on its throttled cadence"
    );
}
