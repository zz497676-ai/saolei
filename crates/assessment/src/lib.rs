//! # nexus-assess
//!
//! A deterministic self-assessment engine: twenty questions in, a structured
//! long-form report out. It shares a workspace with NEXUS-SWEEPER but not a
//! type system — this crate does not depend on `nexus-core` and is not
//! intended to.
//!
//! ## The one idea worth knowing
//!
//! **Reports are assembled, not generated.** Scoring is integer arithmetic, and
//! every sentence a reader sees was written by hand into [`corpus`] ahead of
//! time. The engine's job is to pick the right paragraphs and put them in
//! order.
//!
//! That single decision is what makes three otherwise incompatible requirements
//! hold at once: a report longer than 2500 characters, delivered in single-digit
//! milliseconds, whose contents a test can actually assert on. A language model
//! writing the same text would take tens of seconds and produce something
//! different every time. If an LLM is to be involved, it belongs in offline
//! corpus authoring, or in an asynchronous polish pass that runs *after* the
//! deterministic report has already been delivered — never on the delivery
//! path.
//!
//! ## The two invariants
//!
//! **Malformed input never reaches the engine.** [`AnswerSheet::try_new`] is
//! the only way to build a sheet, and it rejects wrong lengths, unknown
//! question ids, duplicates and out-of-range choices, naming the offending
//! question. Everything downstream can then stop being defensive — the same
//! gatekeeper inversion `nexus_core::MineLayout::validate_against` uses.
//!
//! **The disclaimer cannot be dropped.** [`compliance::Disclaimer`] is a
//! required field on [`AssessmentReport`], not an `Option`, so no rendering
//! path can quietly omit it. The corpus is separately checked against
//! [`compliance::BANNED_TERMS`]: this is a tool for self-reflection and
//! entertainment, and it must not read like a health assessment.
//!
//! ## Quick tour
//!
//! ```
//! use nexus_assess::{AnswerSheet, AssessmentEngine, RuleBasedEngine, UserAnswer, QUESTIONS};
//!
//! let answers = QUESTIONS.iter().map(|q| UserAnswer::new(q.id, 2)).collect();
//! let sheet = AnswerSheet::try_new(answers)?;
//!
//! let report = RuleBasedEngine::new().generate_report(&sheet)?;
//! assert!(report.char_count() >= 2500);
//! println!("{} — {}", report.personality_type, report.tagline);
//! # Ok::<(), nexus_assess::AssessmentError>(())
//! ```

// The RFC's code-integrity rule, given a compiler behind it. `unsafe_code` is
// already forbidden workspace-wide (see the root `Cargo.toml`), but the ban on
// panicking is not: `clippy::all` does not include these, they live in the
// `restriction` group and are off by default. Scoped to this crate — the older
// crates' test scaffolding uses `unwrap` freely and turning this on globally
// would fail CI on code that predates the rule.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

pub mod answer;
pub mod compliance;
pub mod corpus;
pub mod engine;
pub mod error;
pub mod question;
pub mod report;
pub mod score;

pub use answer::{AnswerSheet, UserAnswer};
pub use compliance::{banned_terms_in, Disclaimer, BANNED_TERMS};
pub use engine::{AssessmentEngine, RuleBasedEngine};
pub use error::AssessmentError;
pub use question::{
    question, questions_in, Choice, Dimension, Question, MAX_WEIGHT, QUESTIONS, QUESTION_COUNT,
};
pub use report::{ActionItem, AssessmentReport, Horizon, ReportSection};
pub use score::{Archetype, Band, DimensionScores, Relation};

/// The minimum substantive length of a report, in characters.
///
/// Enforced across every band combination by `tests/constitution.rs`.
pub const MIN_REPORT_CHARS: usize = 2500;
