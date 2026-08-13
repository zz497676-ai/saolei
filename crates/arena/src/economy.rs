//! Gold, experience and the shop.
//!
//! ## Reward eligibility asks the unit, never the `alive` list
//!
//! Deaths land immediately during the write phase; `World::alive` is only
//! compacted at end of tick. A hero killed earlier in this very write phase is
//! therefore still in `alive` when a minion dies moments later, and an experience
//! payout that filters on list membership will hand that corpse a share.
//! Everything here filters on [`crate::unit::Unit::is_alive`].
//!
//! ## Selling must lose money
//!
//! `sell_refund_permille` below 1000 is not a balance preference, it is what
//! stops "buy the parts, build the item, sell the item" from being a gold
//! printer. The content layer rejects a pack that sets it at or above 1000, and
//! rejects a completed item priced below the sum of its parts, for the same
//! reason.

use crate::error::ArenaError;
use crate::formulas::Formulas;
use crate::item::{ItemDef, PurchasePlan};
use crate::unit::{Team, UnitId};
use crate::world::World;

/// Splits a kill's rewards between the killer and nearby allies.
///
/// TODO(Phase 2): implement.
/// - `killer` receives the full bounty from [`Formulas::kill_bounty`].
/// - Living allied heroes within `rules.experience_radius` receive
///   `assist_share_permille` of it.
/// - Every living enemy-of-the-victim hero in radius receives experience.
/// - Filter on `is_alive()`, per the module docs.
/// - Emits nothing itself; returns mutations for the write phase to apply.
pub fn award_kill(
    world: &World,
    victim: UnitId,
    killer: UnitId,
    formulas: &dyn Formulas,
    out: &mut Vec<crate::mutation::Mutation>,
) {
    let _ = (world, victim, killer, formulas, out);
    todo!("Phase 2: bounty, assists and experience, filtered on liveness")
}

/// Passive per-tick income.
///
/// TODO(Phase 2): implement, accumulating `gold_per_tick_milli` into the world's
/// residual and transferring whole gold when it crosses 1000. Storing the
/// remainder is what stops sub-unit income rounding away to nothing at 20 Hz.
pub fn accrue_passive_income(world: &mut World) {
    let _ = world;
    todo!("Phase 2: per-mille income with carried remainder")
}

/// Attempts a purchase.
///
/// # Errors
/// [`ArenaError::UnknownUnit`] or [`ArenaError::UnknownItem`] for an incoherent
/// request. Affordability, inventory space and not standing at the fountain are
/// **rejections**, not errors: they emit
/// [`crate::event::MatchEvent::ShopRejected`] and return `Ok(false)`.
///
/// TODO(Phase 2): implement.
/// - Reject unless the hero is alive and at its own fountain.
/// - Build a plan with [`crate::item::Inventory::plan_purchase`] — which does the
///   multiset recipe match and the net-slot-delta check. A full bag is not by
///   itself a refusal: completing an item from parts already held frees a slot.
/// - Reject if `plan.gold_due` exceeds team gold.
/// - Otherwise apply the plan, deduct gold, emit
///   [`crate::event::MatchEvent::ItemBought`].
pub fn try_buy(world: &mut World, actor: UnitId, item: &ItemDef) -> Result<bool, ArenaError> {
    let _ = (world, actor, item);
    todo!("Phase 2: fountain check, plan, afford, apply")
}

/// Sells the item in a slot.
///
/// TODO(Phase 2): implement — refund [`crate::item::ItemDef::sell_value`] at the
/// ruleset's rate, emit [`crate::event::MatchEvent::ItemSold`].
pub fn try_sell(world: &mut World, actor: UnitId, slot: usize) -> Result<bool, ArenaError> {
    let _ = (world, actor, slot);
    todo!("Phase 2: refund and remove")
}

/// Total worth of a team's hero: gold in hand plus the value of what it carries.
///
/// Exists to be asserted on. A bot that thrashes between build targets bleeds
/// value through the sell refund on every flip, and the only way to see that
/// clearly is to watch this number over time — `tests/economy.rs` runs a full
/// inventory for 500 ticks and requires it never fall except through a purchase.
///
/// TODO(Phase 2): implement as team gold plus the full `total_cost` of every held
/// item — *purchase* value, not resale value, so that completing a build shows up
/// as flat rather than as a loss.
#[must_use]
pub fn net_worth(world: &World, team: Team, lookup: &dyn Fn(&str) -> Option<i32>) -> i32 {
    let _ = (world, team, lookup);
    todo!("Phase 2: gold plus inventory value at purchase price")
}

/// Picks the least valuable sellable item, for a bot that needs a slot.
///
/// TODO(Phase 2): implement. Must **skip anything on the path to the hero's
/// current build target** — selling a component of what you are saving for is
/// how a bot ends up cycling its own inventory. Returns the slot index.
#[must_use]
pub fn sell_cheapest(
    world: &World,
    actor: UnitId,
    protected: &[String],
    lookup: &dyn Fn(&str) -> Option<i32>,
) -> Option<usize> {
    let _ = (world, actor, protected, lookup);
    todo!("Phase 2: cheapest non-protected slot")
}

/// Applies a plan's gold cost and inventory change. Shared by bot and client.
///
/// TODO(Phase 2): implement.
pub fn commit_purchase(
    world: &mut World,
    actor: UnitId,
    plan: &PurchasePlan,
) -> Result<(), ArenaError> {
    let _ = (world, actor, plan);
    todo!("Phase 2: deduct gold and apply the inventory change")
}
