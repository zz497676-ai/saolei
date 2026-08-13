//! A deterministic bot that cannot cheat.
//!
//! [`decide`] takes `&WorldView`. It has no way to obtain a `&World`, so "the bot
//! plays fair" is enforced by the signature rather than by discipline: enemy
//! cooldowns, enemy gold and anything in fog are simply not present in the value
//! it receives.
//!
//! ## Three separate anti-oscillation mechanisms
//!
//! Each fixes a different way a naive bot locks up, and none substitutes for
//! another:
//!
//! **Decision throttling.** Deciding every tick makes the bot twitch. It decides
//! every `reaction_ticks` (200 ms by default), which also puts its reaction time
//! in the human range — the honest reason a person can play against it.
//!
//! **Minimum state dwell.** Without it, a hero hovering at the retreat threshold
//! flips between advancing and withdrawing every decision and travels nowhere.
//!
//! **Safe-to-recall.** This is the one that actually kills bots. "Below 20%
//! health, recall" looks obviously right and fails badly: a burning hero starts
//! the channel, the damage-over-time interrupts it, the next decision sees low
//! health and starts it again. It stands still, channelling and being
//! interrupted, until it dies. Recalling requires *also* having taken no damage
//! recently and having no enemy hero nearby; failing that, the bot retreats and
//! recalls once it is actually safe.
//!
//! ## Build target locking
//!
//! The bot commits to one item from its recommended build and will not
//! reconsider until it owns it. Without the lock, a full inventory sends it into
//! a sell-buy cycle — sell a part to afford a component, then re-evaluate, decide
//! it wants a different item, sell that component — and every flip pays the sell
//! refund spread. Gold evaporates with nothing to show for it.

use serde::{Deserialize, Serialize};

use crate::command::{Command, ShopCommand};
use crate::geometry::Tick;
use crate::rules::BotTuning;
use crate::unit::{Team, UnitId};
use crate::view::WorldView;

/// What the bot is currently trying to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BotState {
    /// Farm minions, stay out of trouble.
    #[default]
    Farm,
    /// Contest the enemy hero.
    Trade,
    /// Push the lane and hit structures.
    Push,
    /// Disengage toward safety. Not the same as recalling.
    Retreat,
    /// Channelling a return to base.
    Recall,
    /// At the fountain, spending gold.
    Shop,
    /// Waiting to respawn.
    Dead,
}

/// The bot's memory between decisions.
///
/// Everything here is derived from views the bot was legitimately given, so a
/// `BotBrain` holds no privileged information either.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BotBrain {
    pub team: Team,
    pub state: BotState,
    /// Tick the current state was entered, for the dwell check.
    pub state_since: Tick,
    /// Tick of the last decision, for throttling.
    pub last_decision: Tick,
    /// The item being saved for. Cleared only once owned.
    pub build_target: Option<String>,
    /// Index into the hero's recommended build.
    pub build_index: usize,
    /// Current attack target, kept across brief losses of vision.
    pub focus: Option<UnitId>,
    pub tuning: BotTuning,
}

impl BotBrain {
    #[must_use]
    pub fn new(team: Team, tuning: BotTuning) -> Self {
        Self {
            team,
            state: BotState::Farm,
            state_since: 0,
            last_decision: 0,
            build_target: None,
            build_index: 0,
            focus: None,
            tuning,
        }
    }

    /// Is a decision due this tick?
    #[must_use]
    pub const fn should_decide(&self, now: Tick) -> bool {
        now >= self.last_decision + self.tuning.reaction_ticks
    }

    /// Has the current state been held long enough to leave it?
    #[must_use]
    pub const fn may_change_state(&self, now: Tick) -> bool {
        now >= self.state_since + self.tuning.min_state_ticks
    }

    /// Would recalling right now actually complete?
    ///
    /// The check that stops the interrupt loop described in the module docs.
    ///
    /// TODO(Phase 2): implement — true when the hero has taken no damage for
    /// `safe_recall_idle_ticks` **and** no visible enemy hero is within a
    /// threat radius. Uses `last_damaged_tick`, which the view exposes for own
    /// units only.
    #[must_use]
    pub fn safe_to_recall(&self, view: &WorldView, now: Tick) -> bool {
        let _ = (view, now);
        todo!("Phase 2: no recent damage and no enemy hero nearby")
    }

    /// Chooses the next state.
    ///
    /// TODO(Phase 2): implement, respecting [`BotBrain::may_change_state`].
    /// - Dead hero → `Dead`.
    /// - At own fountain with gold to spend → `Shop`.
    /// - Health below `retreat_hp_permille`:
    ///   - and [`BotBrain::safe_to_recall`] → `Recall`
    ///   - otherwise → `Retreat`. **Never `Recall` while unsafe** — that is the
    ///     interrupt loop.
    /// - Own minions past the midpoint, or the enemy hero dead → `Push`.
    /// - Enemy hero in range and healthy enough to fight → `Trade`.
    /// - Otherwise → `Farm`.
    #[must_use]
    pub fn next_state(&self, view: &WorldView, now: Tick) -> BotState {
        let _ = (view, now);
        todo!("Phase 2: state machine with dwell and safe-recall gating")
    }
}

/// One decision. Returns unit orders and shop actions for this tick.
///
/// Takes `&WorldView` and never `&World` — see the module docs.
///
/// TODO(Phase 2): implement.
/// - Return empty unless [`BotBrain::should_decide`].
/// - Advance the state via [`BotBrain::next_state`].
/// - Per state:
///   - `Farm` — last-hit a minion in range, otherwise hold near the lane.
///   - `Trade` — attack the enemy hero, casting ready skills; do not dive a tower.
///   - `Push` — target structures first, per [`crate::combat::TargetPriority`].
///   - `Retreat` — walk toward the friendly tower or fountain.
///   - `Recall` — emit [`Command::Recall`].
///   - `Shop` — buy `build_target`, or the next item in the recommended build.
///     Set the lock; clear it only once the item is owned.
///   - `Dead` — nothing.
/// - Keep `focus` across brief losses of vision, using
///   [`WorldView::position_of`], which falls back to the last known position.
#[must_use]
pub fn decide(brain: &mut BotBrain, view: &WorldView) -> (Vec<Command>, Vec<ShopCommand>) {
    let _ = (brain, view);
    todo!("Phase 2: throttled state-machine decision")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::rules::seconds;

    fn tuning() -> BotTuning {
        BotTuning {
            reaction_ticks: 4,
            aim_error_permille: 40,
            retreat_hp_permille: 250,
            safe_recall_idle_ticks: seconds(3),
            min_state_ticks: 10,
        }
    }

    #[test]
    fn decisions_are_throttled_to_the_reaction_interval() {
        let mut brain = BotBrain::new(Team::Blue, tuning());
        brain.last_decision = 100;
        assert!(!brain.should_decide(101));
        assert!(!brain.should_decide(103));
        assert!(brain.should_decide(104));
    }

    #[test]
    fn a_state_must_be_held_for_a_minimum_time() {
        let mut brain = BotBrain::new(Team::Blue, tuning());
        brain.state_since = 100;
        assert!(!brain.may_change_state(105));
        assert!(brain.may_change_state(110));
    }

    #[test]
    fn a_new_brain_starts_farming_with_no_build_target() {
        let brain = BotBrain::new(Team::Red, tuning());
        assert_eq!(brain.state, BotState::Farm);
        assert_eq!(brain.build_target, None);
        assert_eq!(brain.focus, None);
    }
}
