//! Combat: hit resolution, crowd control, and the write phase's guarantees.
//!
//! Several of these encode specific failure modes rather than happy paths:
//! self-targeting (which the borrow checker would have forced into `unsafe` or a
//! panic under a naive design), double-counted kills, projectiles that pick a
//! target by id rather than by distance, and towers that fire at corpses.

mod common;

use nexus_arena::sim::Arena;

/// `split_at_mut` panics when both indices are the same, which is exactly what
/// self-healing and reflected damage do. The read/compute/write split makes
/// `a == b` unremarkable.
#[test]
#[ignore = "Phase 2: implement apply_mutations"]
fn a_unit_can_target_itself_without_panicking() {
    let mut sim = common::simulation(41);
    let hero = sim.world().hero_of(common::BLUE).expect("blue hero");

    sim.world_mut_for_test(|world: &mut nexus_arena::World| {
        world.mutations.push(nexus_arena::Mutation::Heal {
            target: hero,
            amount: 50,
            source: hero,
        });
        world.mutations.push(nexus_arena::Mutation::Damage {
            target: hero,
            amount: 30,
            source: hero,
            school: nexus_arena::DamageSchool::True,
        });
    });

    sim.step().expect("a self-targeted exchange must resolve normally");
}

/// Two damage sources landing on one low-health unit in the same tick must pay
/// out one bounty. There is no `Mutation::Kill`; death is the single `hp > 0` to
/// `hp <= 0` transition, so the second hit has no state left to change.
#[test]
#[ignore = "Phase 2: implement apply_mutations and resolve_death"]
fn simultaneous_killing_blows_pay_one_bounty() {
    let mut sim = common::simulation(42);
    let before = sim.world().gold(common::BLUE);

    // Two lethal mutations against the same target, same tick.
    sim.world_mut_for_test(|world: &mut nexus_arena::World| {
        if let Some(victim) = world.alive().iter().copied().nth(2) {
            let killer = nexus_arena::UnitId(0);
            for _ in 0..2 {
                world.mutations.push(nexus_arena::Mutation::Damage {
                    target: victim,
                    amount: 100_000,
                    source: killer,
                    school: nexus_arena::DamageSchool::True,
                });
            }
        }
    });
    sim.step().expect("step");

    let gained = sim.world().gold(common::BLUE) - before;
    assert!(gained < 2_000, "a double-counted bounty would show up as roughly twice the payout");
}

/// `alive` is ordered by `UnitId`, which has nothing to do with position. A
/// projectile that returns the first intersecting unit it finds will pass through
/// a near target to hit a far one whose id happens to be lower.
#[test]
#[ignore = "Phase 2: implement first_unit_along"]
fn a_projectile_hits_the_nearest_unit_on_its_path() {
    let sim = common::simulation(43);
    let world = sim.world();
    let shooter = world.hero_of(common::BLUE).expect("blue hero");

    let from = nexus_arena::Vec2::tiles(10, 10);
    let to = nexus_arena::Vec2::tiles(60, 10);
    let hit = nexus_arena::combat::first_unit_along(world, shooter, from, to, 300_000);

    if let Some(id) = hit {
        let hit_pos = world.unit(id).expect("resolves").position;
        let hit_distance = nexus_arena::geometry::projection_along(from, to, hit_pos);
        for other in world.alive() {
            if *other == id || *other == shooter {
                continue;
            }
            let Some(unit) = world.unit(*other) else { continue };
            let blocked = nexus_arena::geometry::point_segment_dist_sq(from, to, unit.position)
                <= i64::from(300_000 + unit.radius).pow(2);
            if blocked && unit.team != world.unit(shooter).expect("resolves").team {
                let other_distance =
                    nexus_arena::geometry::projection_along(from, to, unit.position);
                assert!(
                    hit_distance <= other_distance,
                    "the projectile passed a nearer target to hit a further one"
                );
            }
        }
    }
}

/// A projectile can outlive the hero who fired it. A tower that switches onto a
/// corpse wastes its shots and looks broken.
#[test]
#[ignore = "Phase 2: implement tower_aggro_switch"]
fn a_tower_ignores_an_attacker_who_is_already_dead() {
    let sim = common::simulation(44);
    let world = sim.world();
    let tower = nexus_arena::UnitId(2);

    for id in world.all_units().iter().filter(|unit| !unit.is_alive()).map(|unit| unit.id) {
        assert!(
            !nexus_arena::combat::tower_aggro_switch(world, tower, id),
            "a tower must not take aggro from a corpse"
        );
    }
}

/// A stun applied during the write phase must clear the channel in that same
/// phase. Deferring it lets a recall complete after the stun landed — 50 ms at
/// 20 Hz, and exactly the window a player notices.
#[test]
#[ignore = "Phase 2: implement apply_mutations"]
fn hard_crowd_control_interrupts_a_channel_immediately() {
    let mut sim = common::simulation(45);
    let hero = sim.world().hero_of(common::BLUE).expect("blue hero");

    sim.apply(nexus_arena::Command::Recall { actor: hero }).expect("recall");
    sim.step().expect("step");
    assert!(sim.world().unit(hero).expect("resolves").channel.is_active());

    sim.world_mut_for_test(|world: &mut nexus_arena::World| {
        world.mutations.push(nexus_arena::Mutation::ApplyBuff {
            target: hero,
            buff: Box::new(nexus_arena::Buff {
                id: nexus_arena::BuffId("test_stun".into()),
                kind: nexus_arena::BuffKind::Stun,
                policy: nexus_arena::StackPolicy::Refresh,
                modifier: nexus_arena::Stats::ZERO,
                tick_amount: 0,
                tick_interval: 0,
                next_tick_at: 0,
                expires_at: world.tick + 40,
                stacks: 1,
                source: nexus_arena::UnitId(1),
            }),
        });
    });
    sim.step().expect("step");

    assert!(
        !sim.world().unit(hero).expect("resolves").channel.is_active(),
        "a stun must break a channel in the write phase, not one tick later"
    );
}

/// Two identical candidates at identical distance must not make a tower
/// oscillate. This is the regression a tick-seeded tie-breaker would cause: the
/// preference flips every tick, the windup resets every tick, and no shot ever
/// completes.
#[test]
#[ignore = "Phase 2: implement select_target with stickiness"]
fn a_tower_facing_two_identical_targets_commits_to_one() {
    let mut sim = common::simulation(46);
    let tower = nexus_arena::UnitId(2);

    let mut switches = 0;
    let mut previous = None;
    for _ in 0..200 {
        sim.step().expect("step");
        let current = sim.world().unit(tower).and_then(|unit| unit.attack_target);
        if current.is_some() && previous.is_some() && current != previous {
            switches += 1;
        }
        previous = current;
    }
    assert!(switches < 20, "the tower changed target {switches} times in 200 ticks");
}
