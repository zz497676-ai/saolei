//! Structured errors, fully specified in Phase 1.
//!
//! Every variant names the file it came from, and the front matter variants
//! name the line as well. That is not politeness — it is the whole point of the
//! gatekeeper: a build that fails must tell the author which post to open and
//! where to look, not print "invalid input" and leave them bisecting.
//!
//! Deliberately *not* named `EngineError`: `nexus_core::EngineError` already
//! owns that name in this workspace, and `nexus_assess::AssessmentError` chose
//! its name for the same reason. Three product lines, three error enums, no
//! ambiguous `use` statements.

use thiserror::Error;

use crate::slug::Slug;
use crate::source::DocPath;

/// Everything that can go wrong between a directory of Markdown and a built site.
///
/// Every variant is an *authoring* mistake caught at the boundary. Once a
/// [`crate::SiteContent`] exists, rendering is infallible by construction —
/// see the gatekeeper note on [`crate::SiteContent::try_new`].
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SiteError {
    #[error("{path}: front matter is missing the required field `{field}`")]
    MissingField { path: DocPath, field: &'static str },

    #[error("{path}:{line}: malformed front matter — {detail}")]
    MalformedFrontMatter { path: DocPath, line: usize, detail: String },

    #[error("{path}: front matter opens with `+++` but is never closed")]
    UnterminatedFrontMatter { path: DocPath },

    #[error("{path}: front matter must be the first thing in the file")]
    MisplacedFrontMatter { path: DocPath },

    #[error("{path}:{line}: `{field}` expected {expected}")]
    WrongFieldType { path: DocPath, line: usize, field: &'static str, expected: &'static str },

    #[error("{path}: `{found}` is not a date of the form YYYY-MM-DD")]
    InvalidDate { path: DocPath, found: String },

    #[error("the slug `{slug}` is claimed by both {first} and {second}")]
    DuplicateSlug { slug: Slug, first: DocPath, second: DocPath },

    #[error("{path}: the link `{target}` points at a page this build will not produce")]
    BrokenInternalLink { path: DocPath, target: String },

    #[error("`{found}` cannot be used as a URL segment: {reason}")]
    InvalidSlug { found: String, reason: &'static str },

    #[error("`{found}` is not a usable content path: {reason}")]
    InvalidPath { found: String, reason: &'static str },

    #[error("`{found}` is not a usable output path: {reason}")]
    InvalidOutputPath { found: String, reason: &'static str },

    #[error("`{found}` is not a usable base path: {reason}")]
    InvalidBasePath { found: String, reason: &'static str },

    /// A site with nothing to publish is almost always a mistake — a typo in
    /// `--content`, or every post still marked `draft = true`. Building an empty
    /// `dist/` silently would quietly take the blog offline.
    #[error("no publishable posts: content/posts is empty, or every post is still a draft")]
    EmptySite,
}
