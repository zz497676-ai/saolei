//! One post: its metadata, its rendered body, and the numbers derived from both.
//!
//! Everything here is computed once, at parse time, and then read. The renderer
//! never re-parses Markdown and never recounts characters — which is what keeps
//! a full rebuild inside the budget that lets `serve` skip having a file
//! watcher at all.

use crate::config::BasePath;
use crate::date::Date;
use crate::error::SiteError;
use crate::slug::{Slug, Tag};
use crate::source::{DocPath, SourceDoc};

/// Reading pace for CJK text, in characters per minute.
pub const CJK_CHARS_PER_MINUTE: usize = 300;

/// Reading pace for Latin text, in words per minute.
pub const WORDS_PER_MINUTE: usize = 200;

/// How much plain text an auto-generated excerpt keeps, in characters.
pub const EXCERPT_CHARS: usize = 120;

/// The metadata block at the top of a post.
///
/// `title` and `date` are required; the rest have defaults. Requiring exactly
/// two fields is a deliberate floor: a post with no date cannot be ordered, and
/// a post with no title cannot be linked to, but a post with no tags is just a
/// post with no tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontMatter {
    /// Required. Shown as the `<h1>` and in `<title>`.
    pub title: String,
    /// Required. Sorts the index and groups the archive.
    pub date: Date,
    /// Optional, defaults to empty. Each one gets a page.
    pub tags: Vec<Tag>,
    /// Optional. When absent the index shows an excerpt of the body instead.
    pub summary: Option<String>,
    /// Optional, defaults to `false`. Drafts are parsed and validated like
    /// anything else, then dropped before rendering — so a draft with broken
    /// front matter still fails the build, and does not ambush its author on
    /// the day they publish it.
    pub draft: bool,
}

/// A parsed, rendered post.
///
/// Constructed only by [`Post::from_source`], so every field is already known
/// to be consistent with the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Post {
    slug: Slug,
    front: FrontMatter,
    body_html: String,
    plain_text: String,
    link_targets: Vec<String>,
    reading_minutes: u16,
    source_path: DocPath,
}

impl Post {
    /// Parses one document into a post.
    ///
    /// Order of operations matters for the error messages: front matter is
    /// split first, then the required fields are read, then the date is
    /// validated, then tags, and only then is the body rendered. An author with
    /// three problems gets told about the first one in reading order.
    ///
    /// The slug comes from the front matter's `slug` field when present, and
    /// otherwise from the file stem with any `YYYY-MM-DD-` prefix removed.
    ///
    /// `base` is threaded through to [`crate::markdown::render`] so the body's
    /// internal links carry the deployment prefix — see the note there.
    ///
    /// # Errors
    ///
    /// Any of the authoring variants of [`SiteError`], each naming this
    /// document.
    ///
    /// TODO(Phase 2): implement.
    pub fn from_source(doc: &SourceDoc, base: &BasePath) -> Result<Self, SiteError> {
        let _ = (doc, base);
        todo!("Phase 2: SourceDoc -> Post")
    }

    /// Where this post lives.
    #[must_use]
    pub const fn slug(&self) -> &Slug {
        &self.slug
    }

    /// The metadata block.
    #[must_use]
    pub const fn front(&self) -> &FrontMatter {
        &self.front
    }

    /// The title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.front.title
    }

    /// The date.
    #[must_use]
    pub const fn date(&self) -> Date {
        self.front.date
    }

    /// The tags.
    #[must_use]
    pub fn tags(&self) -> &[Tag] {
        &self.front.tags
    }

    /// Whether this post is held back from the build.
    #[must_use]
    pub const fn is_draft(&self) -> bool {
        self.front.draft
    }

    /// The rendered body, as an HTML fragment.
    #[must_use]
    pub fn body_html(&self) -> &str {
        &self.body_html
    }

    /// The body with markup removed.
    #[must_use]
    pub fn plain_text(&self) -> &str {
        &self.plain_text
    }

    /// Every link destination in the body, in source order.
    #[must_use]
    pub fn link_targets(&self) -> &[String] {
        &self.link_targets
    }

    /// Estimated reading time in minutes, never zero.
    #[must_use]
    pub const fn reading_minutes(&self) -> u16 {
        self.reading_minutes
    }

    /// Which file this came from. Every error about this post names it.
    #[must_use]
    pub const fn source_path(&self) -> &DocPath {
        &self.source_path
    }

    /// What the index page shows under the title: the author's `summary` if
    /// there is one, otherwise the opening of the post.
    ///
    /// TODO(Phase 2): implement — truncate on a character boundary at
    /// [`EXCERPT_CHARS`] and append `…` only when something was actually cut.
    #[must_use]
    pub fn excerpt(&self) -> String {
        todo!("Phase 2: summary, or a truncated opening")
    }
}

/// Estimates reading time from a plain-text projection.
///
/// CJK characters and Latin words are counted separately because they are read
/// at wildly different rates per token, and a bilingual post counted either way
/// alone comes out badly wrong. The two estimates are summed and rounded up.
///
/// Deterministic and integer-only, like everything else on the build path.
/// Never returns 0 — "0 分钟" reads as a bug.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn reading_minutes(plain: &str) -> u16 {
    let _ = plain;
    todo!("Phase 2: bilingual reading-time estimate")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    fn doc(path: &str, text: &str) -> SourceDoc {
        SourceDoc::new(DocPath::parse(path).expect("valid path"), text.to_owned())
    }

    /// Parses at the domain root; the base path is exercised in `markdown`.
    fn parse(doc: &SourceDoc) -> Result<Post, SiteError> {
        Post::from_source(doc, &BasePath::default())
    }

    const WELL_FORMED: &str = "\
+++
title = \"你好，世界\"
date = \"2026-08-12\"
tags = [\"随笔\", \"Rust\"]
+++

第一段正文。

第二段正文，带一个 [链接](/posts/other/)。
";

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn parses_a_well_formed_post() {
        let post = parse(&doc("posts/2026-08-12-hello.md", WELL_FORMED)).expect("well-formed");
        assert_eq!(post.title(), "你好，世界");
        assert_eq!(post.date().to_iso(), "2026-08-12");
        assert_eq!(post.slug().as_str(), "hello");
        assert_eq!(post.tags().len(), 2);
        assert!(!post.is_draft());
        assert!(post.body_html().contains("第一段正文"));
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn an_explicit_slug_beats_the_file_name() {
        let text = "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\nslug = \"permalink\"\n+++\n正文\n";
        let post = parse(&doc("posts/2026-01-01-whatever.md", text)).expect("valid");
        assert_eq!(post.slug().as_str(), "permalink");
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn a_missing_title_names_the_file_and_the_field() {
        let text = "+++\ndate = \"2026-01-01\"\n+++\n正文\n";
        let error = parse(&doc("posts/a.md", text)).expect_err("no title");
        match error {
            SiteError::MissingField { path, field } => {
                assert_eq!(path.as_str(), "posts/a.md");
                assert_eq!(field, "title");
            }
            other => panic!("expected MissingField, got {other:?}"),
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn a_missing_date_is_also_fatal() {
        let text = "+++\ntitle = \"x\"\n+++\n正文\n";
        let error = parse(&doc("posts/a.md", text)).expect_err("no date");
        assert!(matches!(error, SiteError::MissingField { field: "date", .. }), "{error:?}");
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn a_malformed_date_reports_what_was_written() {
        let text = "+++\ntitle = \"x\"\ndate = \"2026-8-1\"\n+++\n正文\n";
        let error = parse(&doc("posts/a.md", text)).expect_err("bad date");
        match error {
            SiteError::InvalidDate { found, .. } => assert_eq!(found, "2026-8-1"),
            other => panic!("expected InvalidDate, got {other:?}"),
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn optional_fields_default_cleanly() {
        let text = "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\n+++\n正文\n";
        let post = parse(&doc("posts/a.md", text)).expect("valid");
        assert!(post.tags().is_empty());
        assert!(post.front().summary.is_none());
        assert!(!post.is_draft());
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn a_draft_still_has_to_parse() {
        // Drafts are dropped after validation, not before, so a broken one is
        // found on the day it is written rather than the day it is published.
        let text = "+++\ntitle = \"x\"\ndate = \"not-a-date\"\ndraft = true\n+++\n正文\n";
        assert!(parse(&doc("posts/a.md", text)).is_err());
    }

    #[test]
    #[ignore = "Phase 2: implement Post::from_source"]
    fn link_targets_are_carried_through_for_the_gatekeeper() {
        let post = parse(&doc("posts/a.md", WELL_FORMED)).expect("valid");
        assert_eq!(post.link_targets(), ["/posts/other/"]);
    }

    #[test]
    #[ignore = "Phase 2: implement Post::excerpt"]
    fn an_explicit_summary_wins() {
        let text =
            "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\nsummary = \"一句话\"\n+++\n很长的正文。\n";
        let post = parse(&doc("posts/a.md", text)).expect("valid");
        assert_eq!(post.excerpt(), "一句话");
    }

    #[test]
    #[ignore = "Phase 2: implement Post::excerpt"]
    fn without_a_summary_the_opening_is_used() {
        let post = parse(&doc("posts/a.md", WELL_FORMED)).expect("valid");
        assert!(post.excerpt().starts_with("第一段正文"));
        assert!(!post.excerpt().contains('['), "the excerpt is prose, not markup");
    }

    #[test]
    #[ignore = "Phase 2: implement Post::excerpt"]
    fn a_short_post_gets_no_ellipsis() {
        let text = "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\n+++\n短。\n";
        let post = parse(&doc("posts/a.md", text)).expect("valid");
        assert_eq!(post.excerpt(), "短。");
    }

    #[test]
    #[ignore = "Phase 2: implement Post::excerpt"]
    fn a_long_post_is_cut_on_a_character_boundary() {
        let body = "字".repeat(400);
        let text = format!("+++\ntitle = \"x\"\ndate = \"2026-01-01\"\n+++\n{body}\n");
        let post = parse(&doc("posts/a.md", &text)).expect("valid");
        let excerpt = post.excerpt();
        assert!(excerpt.ends_with('…'));
        assert_eq!(excerpt.chars().count(), EXCERPT_CHARS + 1);
    }

    #[test]
    #[ignore = "Phase 2: implement reading_minutes"]
    fn reading_time_is_never_zero() {
        assert_eq!(reading_minutes(""), 1);
        assert_eq!(reading_minutes("短"), 1);
    }

    #[test]
    #[ignore = "Phase 2: implement reading_minutes"]
    fn reading_time_counts_cjk_by_character() {
        assert_eq!(reading_minutes(&"字".repeat(CJK_CHARS_PER_MINUTE)), 1);
        assert_eq!(reading_minutes(&"字".repeat(CJK_CHARS_PER_MINUTE * 3)), 3);
    }

    #[test]
    #[ignore = "Phase 2: implement reading_minutes"]
    fn reading_time_counts_latin_by_word() {
        let words = "word ".repeat(WORDS_PER_MINUTE * 2);
        assert_eq!(reading_minutes(&words), 2);
    }

    #[test]
    #[ignore = "Phase 2: implement reading_minutes"]
    fn reading_time_rounds_up_rather_than_down() {
        assert_eq!(reading_minutes(&"字".repeat(CJK_CHARS_PER_MINUTE + 1)), 2);
    }

    #[test]
    #[ignore = "Phase 2: implement reading_minutes"]
    fn a_bilingual_post_sums_both_estimates() {
        let mixed =
            format!("{}{}", "字".repeat(CJK_CHARS_PER_MINUTE), "word ".repeat(WORDS_PER_MINUTE));
        assert_eq!(reading_minutes(&mixed), 2, "one minute of each");
    }
}
