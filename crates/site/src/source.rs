//! Raw input: a path and the bytes that were under it.
//!
//! This module is the seam between the pure layer and the filesystem. Nothing
//! here opens a file — `nexus-site-cli` reads the disk and hands values across.
//! That is what lets `tests/constitution.rs` exercise the entire pipeline from
//! literals, and it is why the same pipeline could later be fed from a git
//! object store or a request body without touching this crate.

use std::fmt;

use crate::error::SiteError;

/// The directory, under `content/`, whose Markdown becomes posts.
pub const POSTS_DIR: &str = "posts/";

/// The site configuration file, relative to `content/`.
pub const CONFIG_FILE: &str = "site.toml";

/// A validated path relative to the content root.
///
/// Rejects absolute paths, `..`, backslashes, empty segments and trailing
/// slashes. Since [`crate::route::Route`] turns slugs into output paths and a
/// slug is derived from one of these, path traversal is refused at the only
/// place it could enter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocPath(String);

impl DocPath {
    /// The only constructor.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidPath`] when the path is empty, absolute, contains a
    /// `..` or `.` segment, contains a backslash, has an empty segment (`a//b`)
    /// or ends in a slash.
    ///
    /// TODO(Phase 2): implement.
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        let _ = raw;
        todo!("Phase 2: content path validation")
    }

    /// The path as written, always using `/` as the separator.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The final segment with its extension removed.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn file_stem(&self) -> &str {
        todo!("Phase 2: final segment without the extension")
    }

    /// The lowercased extension, without the dot. Empty when there is none.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn extension(&self) -> String {
        todo!("Phase 2: lowercased extension")
    }

    /// Whether this is a Markdown document.
    ///
    /// TODO(Phase 2): implement — `.md` or `.markdown`.
    #[must_use]
    pub fn is_markdown(&self) -> bool {
        todo!("Phase 2: markdown extension check")
    }

    /// Whether this document lives under [`POSTS_DIR`].
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn is_post(&self) -> bool {
        todo!("Phase 2: posts/ prefix check")
    }
}

impl fmt::Display for DocPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One unparsed document.
///
/// Infallible to construct, because [`DocPath`] already did the gatekeeping and
/// the text is whatever was on disk — deciding whether it is *valid* is
/// [`crate::Post::from_source`]'s job, and it needs the path in hand to say so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDoc {
    path: DocPath,
    text: String,
}

impl SourceDoc {
    /// Pairs a validated path with its contents.
    #[must_use]
    pub const fn new(path: DocPath, text: String) -> Self {
        Self { path, text }
    }

    /// Where this document came from. Every error about it names this.
    #[must_use]
    pub const fn path(&self) -> &DocPath {
        &self.path
    }

    /// The document exactly as written, front matter included.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement DocPath::parse"]
    fn accepts_ordinary_relative_paths() {
        for raw in ["site.toml", "posts/hello.md", "posts/2026/hello.md", "posts/第一篇.md"] {
            assert_eq!(DocPath::parse(raw).expect("valid").as_str(), raw);
        }
    }

    #[test]
    #[ignore = "Phase 2: implement DocPath::parse"]
    fn refuses_to_leave_the_content_directory() {
        for raw in [
            "",
            "/etc/passwd",
            "../secrets.md",
            "posts/../../secrets.md",
            "posts/./hello.md",
            "posts\\hello.md",
            "posts//hello.md",
            "posts/",
        ] {
            assert!(DocPath::parse(raw).is_err(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement DocPath::file_stem"]
    fn file_stem_drops_the_directory_and_the_extension() {
        let path = DocPath::parse("posts/2026-08-12-hello.md").expect("valid");
        assert_eq!(path.file_stem(), "2026-08-12-hello");
    }

    #[test]
    #[ignore = "Phase 2: implement DocPath::extension"]
    fn extension_is_lowercased() {
        assert_eq!(DocPath::parse("posts/a.MD").expect("valid").extension(), "md");
        assert_eq!(DocPath::parse("LICENSE").expect("valid").extension(), "");
    }

    #[test]
    #[ignore = "Phase 2: implement DocPath::is_markdown"]
    fn recognises_markdown_by_extension() {
        assert!(DocPath::parse("posts/a.md").expect("valid").is_markdown());
        assert!(DocPath::parse("posts/a.markdown").expect("valid").is_markdown());
        assert!(!DocPath::parse("site.toml").expect("valid").is_markdown());
    }

    #[test]
    #[ignore = "Phase 2: implement DocPath::is_post"]
    fn recognises_posts_by_directory() {
        assert!(DocPath::parse("posts/a.md").expect("valid").is_post());
        assert!(DocPath::parse("posts/2026/a.md").expect("valid").is_post());
        assert!(!DocPath::parse("site.toml").expect("valid").is_post());
        assert!(!DocPath::parse("drafts/a.md").expect("valid").is_post());
    }
}
