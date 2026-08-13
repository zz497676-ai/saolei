//! The tick loop, and the trait a front-end drives it through.
//!
//! ## The phase order is the contract
//!
//! Every tick runs the same sequence, and the ordering is load-bearing rather
//! than incidental — several invariants elsewhere in the crate are stated in
//! terms of it:
//!
//! 1. **Advance time.**
//! 2. **Upkeep** — expire buffs, tick damage-over-time, regenerate, respawn the
//!    dead whose timer has elapsed, accrue income, spawn a due wave.
//! 3. **Read/compute** — holding only `&World`, walk `alive()` in ascending id
//!    order and emit [`crate::mutation::Mutation`]s: movement, target selection,
//!    skill resolution, tower fire.
//! 4. **Write** — [`crate::mutation::apply_mutations`] drains the buffer and
//!    applies each in emission order. Deaths resolve here, exactly once each.
//! 5. **Vision** — update both teams' memory from what they could see.
//! 6. **Compact** — rebuild `alive`, preserving ascending order.
//! 7. **Outcome** — check for a destroyed nexus, or `max_ticks`.
//!
//! Step 4 before step 6 is the reason [`crate::economy`] filters rewards on
//! `is_alive()` rather than on `alive` membership: between them, a unit that died
//! this tick is dead but still listed.

use std::sync::Arc;

use crate::command::{Command, ShopCommand};
use crate::error::ArenaError;
use crate::formulas::Formulas;
use crate::hero::HeroDef;
use crate::item::ItemDef;
use crate::rules::RuleSet;
use crate::unit::Team;
use crate::view::WorldView;
use crate::world::{Outcome, World};

/// The contract a front-end drives a match through.
///
/// Object-safe on purpose — no generic methods, no lifetime parameters — so a
/// terminal client or a protocol layer can hold a `Box<dyn Arena>`. Note the
/// only board accessor is [`Arena::view`]: there is deliberately no way to reach
/// the privileged [`World`] through this trait.
pub trait Arena: std::fmt::Debug {
    fn tick(&self) -> crate::geometry::Tick;
    fn outcome(&self) -> Outcome;

    /// A team's sanitized snapshot.
    fn view(&self, team: Team) -> WorldView;

    /// Queues a unit order. Overwrites any previous order for that unit rather
    /// than enqueuing, so a client that repeats itself cannot flood the engine.
    ///
    /// # Errors
    /// Only for incoherent requests; see [`crate::command`].
    fn apply(&mut self, command: Command) -> Result<(), ArenaError>;

    /// Runs one tick.
    ///
    /// # Errors
    /// Propagates structural failures, such as a ruleset with no nexus.
    fn step(&mut self) -> Result<(), ArenaError>;

    /// Drains the events produced since the last call.
    fn drain_events(&mut self) -> Vec<crate::event::MatchEvent>;
}

/// Hero and item definitions, resolved and ready.
///
/// The simulation receives this already validated: ids resolve, build trees are
/// acyclic, numbers are in range. That is what lets the whole crate forbid
/// panicking — there is no malformed input left to defend against.
#[derive(Clone, Debug)]
pub struct Content {
    pub heroes: Vec<HeroDef>,
    pub items: Vec<ItemDef>,
    /// Hash of the validated content, for [`crate::replay::SimFingerprint`].
    pub content_hash: u64,
}

impl Content {
    /// TODO(Phase 2): implement — binary search over ids, which are sorted by the
    /// content layer's canonicalization step.
    #[must_use]
    pub fn hero(&self, id: &str) -> Option<&HeroDef> {
        let _ = id;
        todo!("Phase 2: hero lookup by id")
    }

    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn item(&self, id: &str) -> Option<&ItemDef> {
        let _ = id;
        todo!("Phase 2: item lookup by id")
    }
}

/// The reference [`Arena`].
#[derive(Debug)]
pub struct Simulation {
    world: World,
    content: Content,
    formulas: Arc<dyn Formulas>,
    /// Reused across ticks, per the buffer-reuse policy in [`crate::view`].
    ///
    /// Consumed by `view_into`, which is still `todo!()`; remove the `allow`
    /// once Phase 2 wires it up.
    #[allow(dead_code)]
    scratch_view: WorldView,
}

// `scratch_view` and the four phase helpers below are wired up by `step`, which
// is still `todo!()`. Remove this `allow` in Phase 2 once the tick loop calls them.
#[allow(dead_code)]
impl Simulation {
    /// Sets up a match: both heroes, both towers, both nexuses.
    ///
    /// Spawn order is fixed and documented, so ids are predictable: 0 and 1 are
    /// the blue and red heroes, 2 and 3 their towers, 4 and 5 their nexuses.
    /// Everything spawned later — minions, jungle camps — takes higher ids. Test
    /// fixtures and the client's camera both rely on this.
    ///
    /// # Errors
    /// [`ArenaError::UnknownHero`] if either id is absent from `content`.
    ///
    /// TODO(Phase 2): implement.
    pub fn new(
        rules: RuleSet,
        content: Content,
        formulas: Arc<dyn Formulas>,
        seed: u64,
        blue_hero: &str,
        red_hero: &str,
    ) -> Result<Self, ArenaError> {
        let _ = (rules, content, formulas, seed, blue_hero, red_hero);
        todo!("Phase 2: spawn heroes, towers and nexuses in the documented order")
    }

    #[must_use]
    pub const fn world(&self) -> &World {
        &self.world
    }

    /// Mutable access to the privileged state, for setting up a scenario.
    ///
    /// This is the one deliberate hole in the encapsulation, and it exists so
    /// that a test can construct an awkward situation — two units at identical
    /// distance, a projectile whose shooter dies mid-flight — directly, instead
    /// of playing thousands of ticks and hoping one occurs.
    ///
    /// It is **not** a general-purpose accessor. [`Arena`] deliberately has no
    /// equivalent, so a front-end holding a `Box<dyn Arena>` cannot reach it,
    /// and the fog-of-war guarantee stays intact for every real consumer.
    pub fn world_mut_for_test(&mut self, edit: impl FnOnce(&mut World)) {
        edit(&mut self.world);
    }

    #[must_use]
    pub fn formulas(&self) -> &Arc<dyn Formulas> {
        &self.formulas
    }

    #[must_use]
    pub const fn content(&self) -> &Content {
        &self.content
    }

    /// Refills a caller's view buffer instead of allocating one.
    ///
    /// TODO(Phase 2): delegate to [`crate::view::view_into`].
    pub fn view_into(&self, team: Team, out: &mut WorldView) {
        let _ = (team, out);
        todo!("Phase 2: delegate to view::view_into")
    }

    /// Queues a shop action.
    ///
    /// # Errors
    /// See [`crate::economy::try_buy`].
    ///
    /// TODO(Phase 2): dispatch to [`crate::economy`].
    pub fn apply_shop(&mut self, command: ShopCommand) -> Result<(), ArenaError> {
        let _ = command;
        todo!("Phase 2: dispatch shop commands to economy")
    }

    /// Phase 2 of the tick. TODO(Phase 2): expire buffs, apply over-time effects,
    /// regenerate out of combat, respawn elapsed heroes via
    /// [`World::mark_alive`] (ordered insertion — see its docs), accrue income,
    /// spawn a due wave.
    fn upkeep(&mut self) -> Result<(), ArenaError> {
        todo!("Phase 2: per-tick upkeep")
    }

    /// Phase 3. TODO(Phase 2): walk `alive()` and emit mutations for movement,
    /// targeting, auto-attacks, skills and tower fire. Must not mutate any unit.
    fn read_and_compute(&mut self) -> Result<(), ArenaError> {
        todo!("Phase 2: read-only pass emitting mutations")
    }

    /// Phase 5. TODO(Phase 2): for each team, record a [`crate::world::Ghost`]
    /// for every enemy currently visible.
    fn update_vision(&mut self) {
        todo!("Phase 2: refresh both teams' memory")
    }

    /// Phase 7. TODO(Phase 2): a destroyed nexus sets
    /// [`Outcome::Winner`]; reaching `rules.max_ticks` sets [`Outcome::Draw`].
    /// Emits [`crate::event::MatchEvent::MatchEnded`] exactly once.
    fn check_outcome(&mut self) {
        todo!("Phase 2: win and draw conditions")
    }
}

impl Arena for Simulation {
    fn tick(&self) -> crate::geometry::Tick {
        self.world.tick
    }

    fn outcome(&self) -> Outcome {
        self.world.outcome
    }

    fn view(&self, team: Team) -> WorldView {
        crate::view::view_for(&self.world, team)
    }

    /// TODO(Phase 2): validate the actor, then set its [`crate::unit::Order`].
    /// Movement orders go through [`crate::unit::Unit::set_move_target`] so the
    /// residual is cleared on a genuine change of destination. Commands that
    /// [`Command::interrupts_channel`] clear the unit's channel.
    fn apply(&mut self, command: Command) -> Result<(), ArenaError> {
        let _ = command;
        todo!("Phase 2: translate a command into unit state")
    }

    /// TODO(Phase 2): run the seven phases in the documented order, returning
    /// early once [`Outcome::is_over`].
    fn step(&mut self) -> Result<(), ArenaError> {
        todo!("Phase 2: the tick loop")
    }

    fn drain_events(&mut self) -> Vec<crate::event::MatchEvent> {
        std::mem::take(&mut self.world.events)
    }
}
