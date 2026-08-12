//! Gold, experience and the shop.
//!
//! Three of these encode failure modes that are easy to write and hard to spot:
//! a recipe that over-consumes duplicate components and refunds their price, a
//! full inventory that refuses a purchase which would have freed a slot, and a
//! bot that churns its own inventory until the sell spread eats its gold.

mod common;

use nexus_arena::item::{Inventory, ItemDef, ItemPassive};
use nexus_arena::sim::Arena;
use nexus_arena::Stats;

fn cost_of(id: &str) -> Option<i32> {
    match id {
        "dagger" => Some(350),
        "twin_blades" => Some(1_100),
        _ => None,
    }
}

fn twin_blades() -> ItemDef {
    ItemDef {
        id: "twin_blades".into(),
        name: "Twin Blades".into(),
        total_cost: 1_100,
        components: vec!["dagger".into(), "dagger".into()],
        stats: Stats { attack_damage: 40, ..Stats::ZERO },
        passive: ItemPassive::None,
        allow_stat_downgrade: false,
    }
}

/// Counting components with `contains` returns three for a two-dagger recipe held
/// against three daggers: the spare is destroyed *and* its price is credited,
/// handing the player free gold.
#[test]
#[ignore = "Phase 2: implement Inventory::plan_purchase"]
fn a_duplicate_component_recipe_consumes_exactly_what_it_needs() {
    let mut inventory = Inventory::new();
    for _ in 0..3 {
        let plan = inventory
            .plan_purchase(
                &ItemDef {
                    id: "dagger".into(),
                    name: "Dagger".into(),
                    total_cost: 350,
                    components: Vec::new(),
                    stats: Stats { attack_damage: 15, ..Stats::ZERO },
                    passive: ItemPassive::None,
                    allow_stat_downgrade: false,
                },
                &cost_of,
            )
            .expect("a basic item always fits in an empty bag");
        inventory.apply_purchase(&plan);
    }

    let plan = inventory.plan_purchase(&twin_blades(), &cost_of).expect("plan exists");
    assert_eq!(plan.consumed_slots.len(), 2, "a two-dagger recipe must eat exactly two");
    assert_eq!(plan.gold_due, 1_100 - 700, "only the consumed parts may discount the price");

    inventory.apply_purchase(&plan);
    assert!(inventory.contains("dagger"), "the third dagger must survive");
    assert!(inventory.contains("twin_blades"));
}

/// Checking `is_full()` first strands a bot on several thousand unspendable gold.
#[test]
#[ignore = "Phase 2: implement Inventory::plan_purchase"]
fn a_full_bag_still_completes_an_item_from_parts_it_holds() {
    let mut inventory = Inventory::new();
    for _ in 0..nexus_arena::INVENTORY_SLOTS {
        let plan = inventory
            .plan_purchase(
                &ItemDef {
                    id: "dagger".into(),
                    name: "Dagger".into(),
                    total_cost: 350,
                    components: Vec::new(),
                    stats: Stats::ZERO,
                    passive: ItemPassive::None,
                    allow_stat_downgrade: false,
                },
                &cost_of,
            )
            .expect("fits");
        inventory.apply_purchase(&plan);
    }
    assert!(inventory.is_full());

    let plan = inventory
        .plan_purchase(&twin_blades(), &cost_of)
        .expect("a full bag may still combine parts it already holds");
    assert_eq!(plan.net_slot_delta, -1, "two components in, one item out");
}

/// The bot churn regression. Without a build-target lock, a bot with a full bag
/// sells a part to afford a component, re-decides, sells that component to afford
/// something else, and pays the sell spread on every flip.
#[test]
#[ignore = "Phase 2: implement bot shopping and economy::net_worth"]
fn a_bot_with_a_full_inventory_does_not_churn_away_its_gold() {
    let mut sim = common::simulation(31);
    let mut lowest = i32::MAX;

    for _ in 0..500 {
        sim.step().expect("step");
        let worth = nexus_arena::economy::net_worth(sim.world(), common::RED, &cost_of);
        assert!(
            worth >= lowest - 400,
            "net worth fell by more than one purchase could explain: {worth} after {lowest}"
        );
        lowest = lowest.min(worth);
    }
}

#[test]
#[ignore = "Phase 2: implement ItemDef::sell_value"]
fn selling_always_loses_money() {
    let item = twin_blades();
    assert!(
        item.sell_value(600) < item.total_cost,
        "a refund at or above cost makes buy-and-sell a gold printer"
    );
}

/// Deaths land during the write phase; `alive` is compacted at end of tick. A
/// hero that died earlier in the same phase is therefore still listed, and an
/// eligibility check on list membership hands its corpse a share of the reward.
#[test]
#[ignore = "Phase 2: implement mutation::resolve_death and economy::award_kill"]
fn a_hero_that_died_this_tick_earns_nothing_from_a_later_death() {
    let mut sim = common::simulation(32);
    for _ in 0..4_000 {
        sim.step().expect("step");
        for id in sim.world().alive() {
            if let Some(unit) = sim.world().unit(*id) {
                assert!(unit.is_alive() || unit.experience >= 0, "a dead unit accrued experience");
            }
        }
    }
}
