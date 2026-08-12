//! # nexus-arena-content
//!
//! Turns TOML into validated [`nexus_arena`] definitions. This crate owns every
//! piece of "text becomes values" machinery — parsing, id resolution, range
//! checks — so that `nexus-arena` can be exercised from hand-built values with no
//! file on disk, and can forbid panicking outright.
//!
//! ## Validation is a gatekeeper, not a suggestion
//!
//! [`ContentPack::try_new`] is the only way to build a pack, and it rejects
//! everything malformed in one pass, naming the offending id. Downstream code
//! then needs no defensive paths at all. This is the same inversion
//! `nexus_core::MineLayout::validate_against` and `nexus_assess::AnswerSheet::try_new`
//! use elsewhere in this workspace.
//!
//! Four of the checks are less obvious than they look:
//!
//! **Cyclic build trees** are detected with an *iterative* depth-first search.
//! A recursive one would blow the stack on malformed input — turning a content
//! typo into a process abort, in a crate that bans panicking.
//!
//! **Gold-printing recipes.** A completed item priced below the sum of its parts,
//! or a sell refund at or above 100%, lets a player buy parts, combine, sell, and
//! come out ahead — repeatedly. Both are rejected.
//!
//! **Stat downgrades** — a completed item weaker than its components — are
//! rejected *by default*, because that is almost always a typo. But trading raw
//! stats for a strong passive is a legitimate design, so an item may opt out with
//! `allow_stat_downgrade = true`. The escape hatch has to be written down, where
//! a reviewer can see it. This check runs strictly after cycle detection: summing
//! component stats over a cyclic graph does not terminate.
//!
//! **Out-of-range numbers.** Saturating arithmetic downstream keeps a modded pack
//! from overflowing, but it turns absurd input into quietly wrong output. Bounds
//! are enforced here so the author gets a message they can act on.
//!
//! ## Canonical ordering, and why the fingerprint depends on it
//!
//! `try_new` sorts every list by id before storing it. Two packs that differ only
//! in the order two heroes were written must produce the same
//! [`nexus_arena::SimFingerprint`], or every cross-machine replay is rejected for
//! a difference that changes nothing.
//!
//! For the same reason the content hash covers the **validated structure**, never
//! the file bytes. Hashing bytes makes the fingerprint depend on how a file is
//! written rather than what it says: a Windows checkout with `core.autocrlf`
//! produces different bytes for identical content, and so does adding a comment
//! or reindenting.
//!
//! ## Where content comes from
//!
//! The default pack is embedded with `include_str!`, so `cargo run` needs no
//! files on disk — the same approach `nexus-web` takes with its page. Setting
//! `NEXUS_ARENA_CONTENT` to a directory overrides whichever of the four files it
//! contains, falling back to the embedded copy for the rest.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use std::collections::BTreeMap;

use nexus_arena::formulas::ConfigurableFormulas;
use nexus_arena::hash::Hasher64;
use nexus_arena::hero::HeroDef;
use nexus_arena::item::ItemDef;
use nexus_arena::rules::RuleSet;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Environment variable pointing at a directory of override files.
pub const CONTENT_DIR_ENV: &str = "NEXUS_ARENA_CONTENT";

/// The four files a content pack is made of.
pub const CONTENT_FILES: [&str; 4] = ["heroes.toml", "items.toml", "rules.toml", "formulas.toml"];

/// Embedded defaults. The binary is the whole deployment.
pub mod embedded {
    pub const HEROES: &str = include_str!("content/heroes.toml");
    pub const ITEMS: &str = include_str!("content/items.toml");
    pub const RULES: &str = include_str!("content/rules.toml");
    pub const FORMULAS: &str = include_str!("content/formulas.toml");
}

/// Why a pack was rejected. Every variant names what to go and fix.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ContentError {
    #[error("could not parse {file}: {message}")]
    Parse { file: String, message: String },

    #[error("could not read {file}: {message}")]
    Io { file: String, message: String },

    #[error("duplicate {kind} id `{id}`")]
    DuplicateId { kind: &'static str, id: String },

    #[error("{kind} `{id}` references unknown {target_kind} `{target}`")]
    UnknownReference { kind: &'static str, id: String, target_kind: &'static str, target: String },

    #[error("item build tree contains a cycle through `{id}`")]
    CyclicRecipe { id: String },

    #[error("item `{id}` build tree is deeper than the {max} level limit")]
    RecipeTooDeep { id: String, max: usize },

    /// Buy the parts, combine, sell: profit. Rejected.
    #[error("item `{id}` costs {total} but its components sum to {components}; this lets a player mint gold by combining and selling")]
    ArbitrageRecipe { id: String, total: i32, components: i32 },

    #[error("sell_refund_permille is {value}; at or above 1000 every purchase can be resold at a profit")]
    ArbitrageRefund { value: i32 },

    #[error("item `{id}` grants less {stat} than its components ({built} vs {components}); set allow_stat_downgrade = true if this is deliberate")]
    StatDowngrade { id: String, stat: &'static str, built: i32, components: i32 },

    #[error("{kind} `{id}` sets {field} to {value}, outside the permitted range 0..={max}")]
    OutOfRange { kind: &'static str, id: String, field: &'static str, value: i32, max: i32 },

    #[error("{message}")]
    Invalid { message: String },

    #[error("a pack needs at least one hero")]
    NoHeroes,
}

/// Deepest build tree accepted. Bounds the iterative walk.
pub const MAX_RECIPE_DEPTH: usize = 6;

/// A validated, canonically ordered content pack.
#[derive(Clone, Debug)]
pub struct ContentPack {
    heroes: Vec<HeroDef>,
    items: Vec<ItemDef>,
    rules: RuleSet,
    formulas: ConfigurableFormulas,
    content_hash: u64,
}

impl ContentPack {
    /// The only constructor. Validates, canonicalizes, and fingerprints.
    ///
    /// # Errors
    /// Any [`ContentError`]. The first problem found is reported, named.
    ///
    /// TODO(Phase 2): implement, in this order — the ordering matters:
    /// 1. Reject an empty hero list ([`ContentError::NoHeroes`]).
    /// 2. Duplicate ids, across heroes, items and skills.
    /// 3. Dangling references: recommended-build entries, recipe components,
    ///    jungle buff ids.
    /// 4. Numeric bounds, via [`nexus_arena::stats::limits`].
    /// 5. `sell_refund_permille < 1000`.
    /// 6. [`check_recipe_cycles`] — **before** any traversal of the tree.
    /// 7. Recipe depth, then per-item arbitrage pricing.
    /// 8. [`check_stat_monotonicity`], honouring `allow_stat_downgrade`.
    /// 9. Sort heroes and items by id; sort each hero's skills by slot.
    /// 10. Compute `content_hash` with [`fingerprint`] over the sorted structure.
    pub fn try_new(
        heroes: Vec<HeroDef>,
        items: Vec<ItemDef>,
        rules: RuleSet,
        formulas: ConfigurableFormulas,
    ) -> Result<Self, ContentError> {
        let _ = (heroes, items, rules, formulas);
        todo!("Phase 2: validate, canonicalize, fingerprint")
    }

    #[must_use]
    pub fn heroes(&self) -> &[HeroDef] {
        &self.heroes
    }

    #[must_use]
    pub fn items(&self) -> &[ItemDef] {
        &self.items
    }

    #[must_use]
    pub const fn rules(&self) -> &RuleSet {
        &self.rules
    }

    #[must_use]
    pub const fn formulas(&self) -> &ConfigurableFormulas {
        &self.formulas
    }

    /// Hash of the validated structure. Feeds [`nexus_arena::SimFingerprint`].
    #[must_use]
    pub const fn content_hash(&self) -> u64 {
        self.content_hash
    }

    /// Hands the simulation what it needs.
    ///
    /// TODO(Phase 2): implement — clone the definitions into
    /// [`nexus_arena::sim::Content`] with `content_hash`.
    #[must_use]
    pub fn to_sim_content(&self) -> nexus_arena::sim::Content {
        todo!("Phase 2: project into nexus_arena::sim::Content")
    }
}

/// Detects cycles in the item build tree.
///
/// # Errors
/// [`ContentError::CyclicRecipe`], naming a participating item.
///
/// TODO(Phase 2): implement as an **iterative** three-colour DFS over an explicit
/// stack. White = unvisited, grey = on the current path, black = finished; an
/// edge into a grey node is a cycle. Recursion is not acceptable here: a
/// malformed pack is exactly the input that would overflow the stack, and this
/// crate bans panicking.
pub fn check_recipe_cycles(items: &[ItemDef]) -> Result<(), ContentError> {
    let _ = items;
    todo!("Phase 2: iterative three-colour DFS over the build tree")
}

/// Rejects completed items weaker than the parts they consume.
///
/// # Errors
/// [`ContentError::StatDowngrade`], naming the item and the field.
///
/// TODO(Phase 2): implement. For each item without `allow_stat_downgrade`, sum
/// its **direct** components' stats and require the completed item to match or
/// exceed each of: `max_hp`, `attack_damage`, `ability_power`, `armor`,
/// `magic_resist`, `move_speed`.
///
/// Must run after [`check_recipe_cycles`] — summing over a cyclic graph does not
/// terminate.
pub fn check_stat_monotonicity(items: &[ItemDef]) -> Result<(), ContentError> {
    let _ = items;
    todo!("Phase 2: per-field monotonicity with an explicit opt-out")
}

/// Rejects recipes that mint gold.
///
/// # Errors
/// [`ContentError::ArbitrageRecipe`] or [`ContentError::ArbitrageRefund`].
///
/// TODO(Phase 2): implement — every item's `total_cost` must be at least the sum
/// of its direct components' `total_cost`, and `sell_refund_permille` must be
/// below 1000. Together those make buy-combine-sell strictly lossy.
pub fn check_pricing(items: &[ItemDef], sell_refund_permille: i32) -> Result<(), ContentError> {
    let _ = (items, sell_refund_permille);
    todo!("Phase 2: recipe pricing and refund rate")
}

/// Hashes a validated pack.
///
/// TODO(Phase 2): implement with [`Hasher64`], feeding fields in an explicit,
/// hand-written order over the **already sorted** lists. Never `#[derive(Hash)]`,
/// and never the raw file text — see the module docs.
#[must_use]
pub fn fingerprint(
    heroes: &[HeroDef],
    items: &[ItemDef],
    rules: &RuleSet,
    formulas: &ConfigurableFormulas,
) -> u64 {
    let _ = (heroes, items, rules, formulas, Hasher64::new());
    todo!("Phase 2: explicit ordered digest of the validated structure")
}

/// The four documents a pack is parsed from.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RawPack {
    #[serde(default)]
    pub heroes: Vec<HeroDef>,
    #[serde(default)]
    pub items: Vec<ItemDef>,
}

/// Loads the embedded default pack.
///
/// # Errors
/// [`ContentError::Parse`] if an embedded file is malformed — which would be a
/// bug in this crate, caught by `tests/pack.rs` on every run.
///
/// TODO(Phase 2): implement by parsing the four [`embedded`] strings and handing
/// them to [`ContentPack::try_new`].
pub fn load_embedded() -> Result<ContentPack, ContentError> {
    todo!("Phase 2: parse the embedded pack")
}

/// Loads a pack, honouring `NEXUS_ARENA_CONTENT`.
///
/// # Errors
/// [`ContentError::Io`] or [`ContentError::Parse`] for an unreadable or malformed
/// override; any validation error from [`ContentPack::try_new`].
///
/// TODO(Phase 2): implement. For each of [`CONTENT_FILES`], read the override
/// directory if one is set and the file exists, else use the embedded copy. A
/// partial override directory is legitimate and useful: dropping in one
/// `formulas.toml` to try a different armor model should not require copying the
/// other three.
pub fn load() -> Result<ContentPack, ContentError> {
    todo!("Phase 2: layered load with per-file fallback")
}

/// Parses one document, tagging failures with the filename.
///
/// # Errors
/// [`ContentError::Parse`].
///
/// TODO(Phase 2): implement over `toml::from_str`.
pub fn parse_document<T: serde::de::DeserializeOwned>(
    file: &str,
    text: &str,
) -> Result<T, ContentError> {
    let _ = (file, text, BTreeMap::<String, ()>::new());
    todo!("Phase 2: parse TOML, tagging errors with the filename")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_is_four_documents() {
        assert_eq!(CONTENT_FILES.len(), 4);
        assert!(CONTENT_FILES.contains(&"formulas.toml"));
    }

    #[test]
    fn the_embedded_pack_is_not_empty() {
        assert!(!embedded::HEROES.is_empty());
        assert!(!embedded::ITEMS.is_empty());
        assert!(!embedded::RULES.is_empty());
        assert!(!embedded::FORMULAS.is_empty());
    }

    #[test]
    fn errors_name_what_to_fix() {
        let error = ContentError::StatDowngrade {
            id: "twin_blades".into(),
            stat: "attack_damage",
            built: 30,
            components: 40,
        };
        let rendered = error.to_string();
        assert!(rendered.contains("twin_blades"), "{rendered}");
        assert!(rendered.contains("allow_stat_downgrade"), "the message must say how to opt out");
    }

    #[test]
    fn the_arbitrage_error_explains_the_exploit() {
        let error = ContentError::ArbitrageRecipe { id: "x".into(), total: 100, components: 300 };
        assert!(error.to_string().contains("mint gold"));
    }
}
