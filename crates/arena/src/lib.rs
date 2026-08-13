//! # nexus-arena
//!
//! NEXUS ARENA's simulation core: a deterministic, integer-only 1v1 MOBA that
//! runs on a fixed 20 Hz tick. It shares a workspace with NEXUS-SWEEPER and with
//! the assessment product, but not a type system — this crate does not depend on
//! `nexus-core` and never will. See `ARCH.md` section 7.
//!
//! ## The four invariants worth knowing
//!
//! **The simulation is reproducible.** Same seed plus same command log yields the
//! same match, tick for tick, on any platform and any toolchain. Nothing here
//! iterates a randomly-seeded hash map, nothing computes with floats, and the
//! fingerprint hash is hand-written rather than borrowed from `std`. A [`replay`]
//! is therefore just a seed, a fingerprint and a list of commands.
//!
//! **Privileged information does not leak.** [`World`] is the only type that can
//! see the whole board. Everything else — the bot, the terminal client, any
//! future MCP layer — consumes [`WorldView`], which omits units the observing
//! team cannot see. The bot cannot cheat because it never receives the data.
//!
//! **Every tick is read, then compute, then write.** The read phase holds only
//! `&World` and emits [`Mutation`]s; the write phase applies them one at a time.
//! This is what lets `A` damage `B` while `B` reflects onto `A` — and what makes
//! self-targeting fall out for free instead of needing a special case. It also
//! makes death idempotent: there is no `Mutation::Kill`, only an `hp > 0` to
//! `hp <= 0` transition that can happen exactly once.
//!
//! **Content is validated once, at the boundary.** [`ContentPack`] equivalents
//! live in `nexus-arena-content`; by the time definitions reach this crate they
//! have already been checked for dangling ids, cyclic build trees and out-of-range
//! numbers, so the simulation needs no defensive paths and can forbid panicking.
//!
//! ## Status
//!
//! Phase 1. The foundation layer ([`hash`], [`rng`], [`geometry`]) is implemented
//! because those modules encode exact algorithms that are easy to get subtly
//! wrong. Everything above them is a typed skeleton with `todo!()` bodies and
//! `#[ignore]`d tests describing the contract. Run
//! `cargo test -p nexus-arena -- --ignored --list` for the work list.
//!
//! [`World`]: world::World
//! [`WorldView`]: view::WorldView
//! [`Mutation`]: mutation::Mutation
//! [`ContentPack`]: https://docs.rs/nexus-arena-content

// The simulation must never panic and must never compute with floats. `clippy::all`
// covers neither: the panic family lives in `restriction` and is off by default,
// and `float_arithmetic` likewise. Scoped to this crate — the minesweeper crates
// predate the rule and legitimately use floats for probability estimates.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
#![deny(clippy::float_arithmetic, clippy::disallowed_types)]

pub mod bot;
pub mod buff;
pub mod combat;
pub mod command;
pub mod economy;
pub mod error;
pub mod event;
pub mod formulas;
pub mod geometry;
pub mod hash;
pub mod hero;
pub mod item;
pub mod mutation;
pub mod replay;
pub mod rng;
pub mod rules;
pub mod sim;
pub mod stats;
pub mod unit;
pub mod view;
pub mod world;

pub use bot::{decide, BotBrain, BotState};
pub use buff::{Buff, BuffId, BuffKind, ChannelState, StackPolicy};
pub use combat::TargetPriority;
pub use command::{AimHint, Command, ShopCommand};
pub use error::ArenaError;
pub use event::{EscalationKind, MatchEvent, Rejection};
pub use formulas::{
    ArmorModel, CdrModel, ConfigurableFormulas, CritModel, DamageInput, DamageSchool, DamageSpec,
    Formulas, GrowthModel, PenOrder,
};
pub use geometry::{Bounds, Lane, Tick, Vec2, UU};
pub use hash::{hash_str, Hasher64};
pub use hero::{HeroDef, SkillDef, SkillEffect, SkillShape, Targeting};
pub use item::{Inventory, ItemDef, ItemPassive, PurchasePlan, INVENTORY_SLOTS};
pub use mutation::Mutation;
pub use replay::{Replay, SimFingerprint, ENGINE_VERSION};
pub use rng::{tie_key, Rng64};
pub use rules::{BotTuning, Escalation, JungleCampDef, MinionDef, RuleSet, StructureDef, TICK_MS};
pub use sim::{Arena, Content, Simulation};
pub use stats::{Growth, Stats, MAX_LEVEL};
pub use unit::{LifeState, Order, Team, Unit, UnitId, UnitKind};
pub use view::{GhostView, SelfView, UnitView, WorldView};
pub use world::{Ghost, Outcome, TeamMemory, World};
