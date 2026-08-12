//! Turning validated content into bytes.
//!
//! The output of this layer is a [`RenderedSite`]: an in-memory map from output
//! path to file contents. Nothing here writes to disk — `nexus-site-cli` does
//! that, and the preview server serves the same map straight out of memory
//! without ever materialising it.
//!
//! Keeping the product in memory is what makes iron law 3 checkable at all:
//! `the_build_is_byte_reproducible` renders twice and compares maps, which is a
//! test you can write in three lines and run in a millisecond. Against a
//! directory it would be a fixture, a tempdir and a walk.

pub mod layout;
pub mod pages;

use std::collections::BTreeMap;
use std::fmt;

use crate::content::SiteContent;
use crate::error::SiteError;
use crate::route::OutputPath;

/// The marker that stops GitHub Pages running the output through Jekyll.
///
/// Strictly unnecessary with the Actions-based deployment in
/// `.github/workflows/pages.yml`, which uploads an artifact rather than a
/// branch. It costs one empty file, and it is the difference between "works"
/// and "silently drops every path starting with an underscore" if the
/// deployment is ever switched to the branch-based flow.
pub const NOJEKYLL: &str = ".nojekyll";

/// A built site, held in memory.
///
/// A `BTreeMap` rather than a `HashMap`: iteration order is part of the
/// contract, because the CLI reports what it wrote and the tests compare whole
/// builds. Hash order would make both nondeterministic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderedSite {
    pages: BTreeMap<OutputPath, Vec<u8>>,
}

impl RenderedSite {
    /// An empty site.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a file, replacing any file already at that path.
    ///
    /// TODO(Phase 2): implement.
    pub fn insert(&mut self, path: OutputPath, bytes: Vec<u8>) {
        let _ = (path, bytes);
        todo!("Phase 2: insert a rendered file")
    }

    /// Adds an HTML page.
    ///
    /// TODO(Phase 2): implement in terms of [`RenderedSite::insert`].
    pub fn insert_page(&mut self, path: OutputPath, html: String) {
        let _ = (path, html);
        todo!("Phase 2: insert a rendered page")
    }

    /// Looks a file up by path.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        let _ = path;
        todo!("Phase 2: look a file up by path")
    }

    /// Every file, in path order.
    pub fn iter(&self) -> impl Iterator<Item = (&OutputPath, &[u8])> {
        self.pages.iter().map(|(path, bytes)| (path, bytes.as_slice()))
    }

    /// Every HTML document, in path order. What the constitution tests scan.
    ///
    /// TODO(Phase 2): implement in terms of [`OutputPath::is_html`].
    pub fn html_pages(&self) -> impl Iterator<Item = (&OutputPath, &[u8])> {
        self.iter().filter(|(path, _)| path.is_html())
    }

    /// How many files the build produced.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pages.len()
    }

    /// Whether the build produced nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// Total size of the build, for the CLI's summary line.
    #[must_use]
    pub fn total_bytes(&self) -> usize {
        self.pages.values().map(Vec::len).sum()
    }
}

/// Content in, bytes out.
///
/// Synchronous, object-safe, and free of lifetime parameters — the same shape
/// as `nexus_core::Engine` and `nexus_assess::AssessmentEngine`, for the same
/// reason. An `async` renderer would advertise a seam where a network call
/// could go, and a build that can make a network call is neither reproducible
/// nor free.
///
/// The site's [`crate::SiteConfig`] arrives inside `content` rather than as a
/// second argument, so there is no way to render against a different config
/// than the one the content was validated with.
pub trait Renderer: fmt::Debug + Send + Sync {
    /// Renders every page.
    ///
    /// # Errors
    ///
    /// [`SiteError`] only for the structurally impossible — a route that will
    /// not form a valid output path. Authoring mistakes were all caught by
    /// [`crate::SiteContent::try_new`], so in practice this does not fail.
    fn render(&self, content: &SiteContent) -> Result<RenderedSite, SiteError>;
}

/// The renderer that produces the site described in ARCH.md section 7.
///
/// A unit struct: it has no configuration, because everything configurable
/// lives in [`crate::SiteConfig`]. A second renderer — a feed, a print
/// stylesheet, a different theme — is a second implementation of [`Renderer`],
/// not a flag on this one.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultRenderer;

impl DefaultRenderer {
    /// Builds one.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Renderer for DefaultRenderer {
    /// TODO(Phase 2): implement — walk [`crate::SiteContent::routes`], render
    /// each through [`pages`], then add [`NOJEKYLL`] as an empty file.
    fn render(&self, content: &SiteContent) -> Result<RenderedSite, SiteError> {
        let _ = content;
        todo!("Phase 2: render every route")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;
    use crate::config::SiteConfig;
    use crate::source::{DocPath, SourceDoc};

    fn sample() -> SiteContent {
        let text =
            "+++\ntitle = \"你好\"\ndate = \"2026-08-12\"\ntags = [\"随笔\"]\n+++\n\n正文。\n";
        let doc = SourceDoc::new(
            DocPath::parse("posts/2026-08-12-hello.md").expect("valid path"),
            text.to_owned(),
        );
        SiteContent::try_new(SiteConfig::default(), vec![doc]).expect("valid content")
    }

    #[test]
    #[ignore = "Phase 2: implement DefaultRenderer::render"]
    fn produces_a_page_for_every_route() {
        let content = sample();
        let site = DefaultRenderer::new().render(&content).expect("renders");
        for route in content.routes() {
            let path = route.output_path().expect("valid output path");
            assert!(site.get(path.as_str()).is_some(), "nothing rendered for {route:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement DefaultRenderer::render"]
    fn emits_the_jekyll_opt_out() {
        let site = DefaultRenderer::new().render(&sample()).expect("renders");
        assert_eq!(site.get(NOJEKYLL), Some(&[][..]));
    }

    #[test]
    #[ignore = "Phase 2: implement DefaultRenderer::render"]
    fn renders_nothing_that_was_not_asked_for() {
        let content = sample();
        let site = DefaultRenderer::new().render(&content).expect("renders");
        // Every route, plus `.nojekyll`, and nothing else.
        assert_eq!(site.len(), content.routes().len() + 1);
    }

    #[test]
    #[ignore = "Phase 2: implement RenderedSite::insert"]
    fn files_come_back_in_path_order_regardless_of_insertion_order() {
        let mut site = RenderedSite::new();
        for raw in ["z.html", "a.html", "m/index.html"] {
            site.insert(OutputPath::parse(raw).expect("valid"), Vec::new());
        }
        let paths: Vec<&str> = site.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["a.html", "m/index.html", "z.html"]);
    }

    #[test]
    #[ignore = "Phase 2: implement RenderedSite::insert"]
    fn html_pages_skips_everything_that_is_not_a_document() {
        let mut site = RenderedSite::new();
        site.insert(OutputPath::parse("index.html").expect("valid"), b"<!doctype html>".to_vec());
        site.insert(OutputPath::parse(NOJEKYLL).expect("valid"), Vec::new());
        assert_eq!(site.html_pages().count(), 1);
        assert_eq!(site.len(), 2);
    }
}
