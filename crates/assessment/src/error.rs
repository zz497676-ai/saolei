//! Structured errors. No stringly-typed failures — the web layer turns these
//! straight into `400 Bad Request` bodies, and the field names are the same
//! ones the browser sent.
//!
//! Deliberately *not* named `EngineError`: `nexus_core::EngineError` already
//! owns that name in this workspace, and two identically-named error enums
//! would make every `use` statement and every log line ambiguous.

use thiserror::Error;

/// Everything that can go wrong between a submitted answer sheet and a report.
///
/// Every variant is a *caller* mistake caught at the boundary. Once an
/// [`crate::AnswerSheet`] exists, report generation is infallible by
/// construction — see the gatekeeper note on [`crate::AnswerSheet::try_new`].
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum AssessmentError {
    #[error("expected answers to all {expected} questions, got {found}")]
    IncompleteSheet { expected: usize, found: usize },

    #[error("question {id} was answered more than once")]
    DuplicateAnswer { id: u8 },

    #[error("question {id} does not exist in the question bank")]
    UnknownQuestion { id: u8 },

    #[error("question {id} has no option at index {index} (it offers {available})")]
    ChoiceOutOfRange { id: u8, index: u8, available: usize },

    #[error("question {id} was not answered")]
    MissingAnswer { id: u8 },
}
