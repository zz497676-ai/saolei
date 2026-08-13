//! Items, build trees and the six-slot inventory.
//!
//! ## Buying is decided by *net* slot change, not by "is the bag full?"
//!
//! A completed item consumes its components. Buying one while holding two of its
//! parts takes the inventory from six occupied slots to five, so a full bag is no
//! reason to refuse the purchase. Checking `is_full()` first strands a bot at
//! several thousand unspendable gold and stops it ever completing a build.
//!
//! ## Components are a multiset, and matching must respect that
//!
//! A recipe calling for two daggers, held against an inventory containing three,
//! must consume exactly two. Counting with `filter(|i| recipe.contains(i))` returns
//! three: the third dagger is destroyed, and — worse — its price is credited
//! against the purchase, handing the player free gold. Every recipe match ticks
//! requirements off one at a time.

use serde::{Deserialize, Serialize};

use crate::stats::Stats;

/// Inventory capacity.
pub const INVENTORY_SLOTS: usize = 6;

/// A passive carried by an item.
///
/// Deliberately a small closed set rather than arbitrary scripting: the content
/// layer has to be able to validate what it loads, and a pack that could express
/// arbitrary behaviour could not be checked at all.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "passive")]
pub enum ItemPassive {
    None,
    /// Auto-attacks deal extra damage on top of their normal hit.
    OnHitDamage {
        amount: i32,
        school: crate::formulas::DamageSchoolOrDefault,
    },
    /// Restores a fraction of damage dealt.
    Lifesteal {
        permille: i32,
    },
    /// Reduces incoming damage by a flat amount.
    FlatReduction {
        amount: i32,
    },
    /// Grants extra movement speed while out of combat.
    OutOfCombatSpeed {
        amount: i32,
        idle_ticks: crate::geometry::Tick,
    },
}

/// One purchasable item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    /// Full cost, including everything below it in the tree.
    pub total_cost: i32,
    /// Item ids consumed to build this one. May contain repeats — the same part
    /// twice is a recipe for two of it, not one.
    pub components: Vec<String>,
    pub stats: Stats,
    pub passive: ItemPassive,
    /// Suppresses the content layer's stat-monotonicity check.
    ///
    /// That check exists to catch a typo that makes a completed item weaker than
    /// its parts. But trading raw stats for a strong passive is a legitimate
    /// design, so the check is a default rather than a law — and opting out has
    /// to be written down, where a reviewer can see it.
    #[serde(default)]
    pub allow_stat_downgrade: bool,
}

impl ItemDef {
    /// Gold recovered by selling, given the ruleset's refund rate.
    ///
    /// TODO(Phase 2): `total_cost * refund_permille / 1000`, floored at 0.
    #[must_use]
    pub fn sell_value(&self, refund_permille: i32) -> i32 {
        let _ = refund_permille;
        todo!("Phase 2: refund fraction of total cost")
    }
}

/// A hero's six slots.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    items: Vec<String>,
}

/// What buying an item would cost and consume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchasePlan {
    pub item_id: String,
    /// Total cost minus the value of components already held.
    pub gold_due: i32,
    /// Inventory positions that will be consumed, ascending.
    pub consumed_slots: Vec<usize>,
    /// `1 - consumed_slots.len()`. Negative means the purchase frees space.
    pub net_slot_delta: i32,
}

impl Inventory {
    #[must_use]
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    #[must_use]
    pub fn items(&self) -> &[String] {
        &self.items
    }

    #[must_use]
    pub fn used_slots(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_full(&self) -> bool {
        self.items.len() >= INVENTORY_SLOTS
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[must_use]
    pub fn contains(&self, item_id: &str) -> bool {
        self.items.iter().any(|held| held == item_id)
    }

    /// Works out what buying `item` would cost and consume.
    ///
    /// The one place recipe matching happens. Returns `None` only if the plan is
    /// impossible on slot grounds; affordability is the caller's business, so a
    /// bot can see the price of something it cannot yet afford.
    ///
    /// TODO(Phase 2): implement.
    /// - Walk `item.components` as a **multiset**: for each held item, tick off at
    ///   most one matching requirement. Never count a held item against a
    ///   requirement that has already been satisfied.
    /// - `gold_due = item.total_cost - (sum of the total_cost of consumed parts)`,
    ///   floored at 0.
    /// - `net_slot_delta = 1 - consumed.len()`.
    /// - Return `None` when `used_slots + net_slot_delta > INVENTORY_SLOTS`.
    /// - `consumed_slots` must be ascending, so removal order is deterministic.
    #[must_use]
    pub fn plan_purchase(
        &self,
        item: &ItemDef,
        lookup: &dyn Fn(&str) -> Option<i32>,
    ) -> Option<PurchasePlan> {
        let _ = (item, lookup);
        todo!("Phase 2: multiset recipe match, net slot delta, discounted price")
    }

    /// Applies a plan produced by [`Inventory::plan_purchase`].
    ///
    /// TODO(Phase 2): remove `consumed_slots` in descending order so earlier
    /// indices stay valid, then append `item_id`.
    pub fn apply_purchase(&mut self, plan: &PurchasePlan) {
        let _ = plan;
        todo!("Phase 2: remove consumed slots high-to-low, then push the built item")
    }

    /// Removes the item in `slot`, returning its id.
    ///
    /// TODO(Phase 2): implement with bounds checking — `indexing_slicing` is
    /// denied, so this must go through `get`.
    pub fn remove(&mut self, slot: usize) -> Option<String> {
        let _ = slot;
        todo!("Phase 2: checked removal by slot")
    }

    /// Sum of every held item's stats.
    ///
    /// TODO(Phase 2): fold [`Stats::add`] over the held items, resolving ids
    /// through `lookup`. Unknown ids are skipped rather than panicking — content
    /// validation has already guaranteed they resolve.
    #[must_use]
    pub fn total_stats(&self, lookup: &dyn Fn(&str) -> Option<Stats>) -> Stats {
        let _ = lookup;
        todo!("Phase 2: sum stats across held items")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn dagger() -> ItemDef {
        item("dagger", 350, vec![])
    }

    fn twin_blades() -> ItemDef {
        // Two daggers, not one.
        item("twin_blades", 1100, vec!["dagger".into(), "dagger".into()])
    }

    fn item(id: &str, cost: i32, components: Vec<String>) -> ItemDef {
        ItemDef {
            id: id.into(),
            name: id.into(),
            total_cost: cost,
            components,
            stats: Stats::ZERO,
            passive: ItemPassive::None,
            allow_stat_downgrade: false,
        }
    }

    fn costs(id: &str) -> Option<i32> {
        match id {
            "dagger" => Some(350),
            "twin_blades" => Some(1100),
            _ => None,
        }
    }

    #[test]
    fn a_fresh_inventory_is_empty_and_not_full() {
        let inventory = Inventory::new();
        assert!(inventory.is_empty());
        assert!(!inventory.is_full());
        assert_eq!(inventory.used_slots(), 0);
    }

    #[test]
    #[ignore = "Phase 2: implement Inventory::plan_purchase"]
    fn a_recipe_consumes_only_as_many_parts_as_it_calls_for() {
        // Three daggers held, recipe wants two: the third must survive, and its
        // price must not be credited against the purchase.
        let mut inventory = Inventory::new();
        inventory.items = vec!["dagger".into(), "dagger".into(), "dagger".into()];

        let plan = inventory.plan_purchase(&twin_blades(), &costs).expect("plan exists");
        assert_eq!(plan.consumed_slots.len(), 2, "a two-dagger recipe must eat exactly two");
        assert_eq!(plan.gold_due, 1100 - 700, "only the consumed parts discount the price");
    }

    /// A full bag is not a reason to refuse a purchase that frees a slot.
    #[test]
    #[ignore = "Phase 2: implement Inventory::plan_purchase"]
    fn a_full_bag_can_still_complete_an_item_from_parts_it_holds() {
        let mut inventory = Inventory::new();
        inventory.items = vec![
            "dagger".into(),
            "dagger".into(),
            "dagger".into(),
            "dagger".into(),
            "dagger".into(),
            "dagger".into(),
        ];
        assert!(inventory.is_full());

        let plan =
            inventory.plan_purchase(&twin_blades(), &costs).expect("a full bag may still build");
        assert_eq!(plan.net_slot_delta, -1, "two parts in, one item out");
    }

    #[test]
    #[ignore = "Phase 2: implement Inventory::plan_purchase"]
    fn a_full_bag_refuses_an_item_it_holds_no_parts_for() {
        let mut inventory = Inventory::new();
        inventory.items = (0..INVENTORY_SLOTS).map(|_| "dagger".to_owned()).collect();
        assert!(inventory.plan_purchase(&item("boots", 300, vec![]), &costs).is_none());
    }

    #[test]
    #[ignore = "Phase 2: implement Inventory::plan_purchase"]
    fn a_basic_item_costs_full_price_and_takes_one_slot() {
        let inventory = Inventory::new();
        let plan = inventory.plan_purchase(&dagger(), &costs).expect("plan exists");
        assert_eq!(plan.gold_due, 350);
        assert_eq!(plan.net_slot_delta, 1);
        assert!(plan.consumed_slots.is_empty());
    }

    #[test]
    #[ignore = "Phase 2: implement plan_purchase and apply_purchase"]
    fn applying_a_plan_leaves_the_expected_contents() {
        let mut inventory = Inventory::new();
        inventory.items = vec!["dagger".into(), "dagger".into(), "dagger".into()];
        let plan = inventory.plan_purchase(&twin_blades(), &costs).expect("plan exists");
        inventory.apply_purchase(&plan);

        assert_eq!(inventory.used_slots(), 2, "three daggers minus two, plus the build");
        assert!(inventory.contains("twin_blades"));
        assert!(inventory.contains("dagger"), "the spare dagger must survive");
    }

    #[test]
    #[ignore = "Phase 2: implement ItemDef::sell_value"]
    fn selling_returns_less_than_it_cost() {
        // A refund rate at or above 100% would make buy-then-sell a gold printer.
        let value = dagger().sell_value(500);
        assert_eq!(value, 175);
        assert!(value < dagger().total_cost);
    }

    #[test]
    #[ignore = "Phase 2: implement Inventory::remove"]
    fn removing_out_of_bounds_returns_none_rather_than_panicking() {
        let mut inventory = Inventory::new();
        assert_eq!(inventory.remove(3), None);
    }
}
