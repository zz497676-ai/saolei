//! URL path segments, and the tags that get their own pages.
//!
//! ## Why Unicode is allowed
//!
//! The obvious rule for a slug is `[a-z0-9-]`. It is also the wrong rule here:
//! this is a Chinese-language blog, and a tag called 「随笔」 should get the URL
//! `/tags/随笔/`, not `/tags/tag-3/`. Modern browsers display percent-encoded
//! UTF-8 back as the original characters in the address bar, so the readable
//! outcome is strictly better.
//!
//! So [`Slug`] rejects on *safety*, not on alphabet: no separators, no
//! dot-segments, no whitespace, nothing that would have to be escaped to
//! survive a path. Everything that gets through is percent-encoded exactly once
//! on the way into an `href` — see [`crate::html::encode_path_segment`].

use std::fmt;

use crate::error::SiteError;

/// Characters that can never appear in a slug, because they would change what
/// the path *means* rather than merely how it is spelled.
pub const FORBIDDEN: [char; 20] = [
    '/', '\\', '?', '#', '%', '&', '=', '+', ':', ';', '@', '"', '\'', '<', '>', '[', ']', '{',
    '}', '|',
];

/// A single, safe URL path segment.
///
/// The only ways in are [`Slug::parse`] and [`Slug::normalise`], so anything of
/// this type is already known to be routable.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

impl Slug {
    /// Accepts a slug exactly as written, rejecting anything unsafe.
    ///
    /// Unlike [`Slug::normalise`] this does not rewrite its input: a slug spelled
    /// out by hand in front matter is a permalink the author chose, and quietly
    /// changing it would break links that already exist in the wild.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidSlug`] when empty, when it contains whitespace, a
    /// control character or any of [`FORBIDDEN`], or when it is `.`/`..` or
    /// starts with a dot.
    ///
    /// TODO(Phase 2): implement.
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        let _ = raw;
        todo!("Phase 2: strict slug validation")
    }

    /// Derives a slug from free text: trims, lowercases ASCII, turns runs of
    /// whitespace and underscores into single hyphens, collapses repeated
    /// hyphens and strips them from both ends.
    ///
    /// Used for tags, where the author writes a label rather than a URL. Any
    /// character that survives normalisation still has to pass [`Slug::parse`],
    /// so `C++` normalises to something that then fails loudly rather than
    /// producing a broken link.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidSlug`] if nothing usable is left, or if the result
    /// still contains a forbidden character.
    ///
    /// TODO(Phase 2): implement.
    pub fn normalise(raw: &str) -> Result<Self, SiteError> {
        let _ = raw;
        todo!("Phase 2: normalising slug construction")
    }

    /// Derives a post slug from a file stem, dropping a leading `YYYY-MM-DD-`.
    ///
    /// `2026-08-12-hello-world` becomes `hello-world`. The date already lives in
    /// front matter; repeating it in the URL is noise. A stem that is *only* a
    /// date keeps the date as its slug rather than becoming empty.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidSlug`] if what remains is not a usable segment.
    ///
    /// TODO(Phase 2): implement.
    pub fn from_file_stem(stem: &str) -> Result<Self, SiteError> {
        let _ = stem;
        todo!("Phase 2: strip the date prefix, then validate")
    }

    /// The segment as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A tag, carrying both what the reader sees and where it lives.
///
/// The two are separate because they answer different questions: 「Rust 笔记」 is
/// the label, `rust-笔记` is the path. Deriving one from the other at render
/// time would mean doing it in several places and eventually disagreeing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag {
    slug: Slug,
    label: String,
}

impl Tag {
    /// Builds a tag from an author-written label.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidSlug`] if the label does not normalise to a usable
    /// segment.
    ///
    /// TODO(Phase 2): implement — trim for the label, [`Slug::normalise`] for
    /// the slug.
    pub fn new(label: &str) -> Result<Self, SiteError> {
        let _ = label;
        todo!("Phase 2: tag construction")
    }

    /// What the reader sees.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Where the tag page lives.
    #[must_use]
    pub const fn slug(&self) -> &Slug {
        &self.slug
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement Slug::parse"]
    fn accepts_a_plain_ascii_slug_unchanged() {
        assert_eq!(Slug::parse("hello-world").expect("valid").as_str(), "hello-world");
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::parse"]
    fn accepts_cjk_because_this_is_a_chinese_blog() {
        assert_eq!(Slug::parse("随笔").expect("valid").as_str(), "随笔");
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::parse"]
    fn rejects_anything_that_would_change_what_the_path_means() {
        for raw in
            ["", "   ", "a/b", "a\\b", "a?b", "a#b", "a%b", "a b", "a\tb", ".", "..", ".hidden"]
        {
            assert!(Slug::parse(raw).is_err(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::parse"]
    fn does_not_rewrite_a_hand_written_slug() {
        // Uppercase is safe in a path. `parse` is for permalinks the author
        // chose, so it must not quietly lowercase them.
        assert_eq!(Slug::parse("RFC-2026").expect("valid").as_str(), "RFC-2026");
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::normalise"]
    fn normalises_free_text_into_a_segment() {
        let cases = [
            ("Hello World", "hello-world"),
            ("  padded  ", "padded"),
            ("snake_case_words", "snake-case-words"),
            ("many---hyphens", "many-hyphens"),
            ("--edges--", "edges"),
            ("Rust 笔记", "rust-笔记"),
        ];
        for (raw, expected) in cases {
            assert_eq!(Slug::normalise(raw).expect("valid").as_str(), expected, "{raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::normalise"]
    fn normalisation_fails_loudly_rather_than_producing_a_broken_link() {
        for raw in ["", "   ", "---", "?", "#/#"] {
            assert!(Slug::normalise(raw).is_err(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::from_file_stem"]
    fn strips_the_date_prefix_from_a_file_stem() {
        assert_eq!(
            Slug::from_file_stem("2026-08-12-hello-world").expect("valid").as_str(),
            "hello-world"
        );
        assert_eq!(Slug::from_file_stem("hello-world").expect("valid").as_str(), "hello-world");
        assert_eq!(Slug::from_file_stem("2026-08-12-第一篇").expect("valid").as_str(), "第一篇");
    }

    #[test]
    #[ignore = "Phase 2: implement Slug::from_file_stem"]
    fn a_stem_that_is_only_a_date_keeps_the_date() {
        assert_eq!(Slug::from_file_stem("2026-08-12").expect("valid").as_str(), "2026-08-12");
    }

    #[test]
    #[ignore = "Phase 2: implement Tag::new"]
    fn a_tag_remembers_its_label_and_its_path_separately() {
        let tag = Tag::new("Rust 笔记").expect("valid");
        assert_eq!(tag.label(), "Rust 笔记", "the reader sees the original");
        assert_eq!(tag.slug().as_str(), "rust-笔记", "the URL sees the normalised form");
    }

    #[test]
    #[ignore = "Phase 2: implement Tag::new"]
    fn tags_that_differ_only_in_case_share_a_page() {
        let a = Tag::new("Rust").expect("valid");
        let b = Tag::new("rust").expect("valid");
        assert_eq!(a.slug(), b.slug(), "one tag page, not two");
    }
}
