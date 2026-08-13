//! Every page this site can have, and the two things you can ask about one.
//!
//! ## Why this enum exists
//!
//! A static site has two representations of every page: the file it is written
//! to, and the `href` other pages link to it by. Compute those in two places
//! and they drift — that is the classic broken static site, where the file is
//! at `tags/随笔/index.html` and the link says `/tags/随笔/` un-encoded, or where
//! the project-page prefix got added to one and not the other.
//!
//! So they are computed here, from the same value, and nothing else is allowed
//! to build a path by hand. `every_internal_link_resolves_to_a_real_page` in
//! `tests/constitution.rs` is then checking a property the design already makes
//! true, rather than hoping.
//!
//! ## The map
//!
//! | Route | [`Route::output_path`] | [`Route::href`] under base `/saolei/` |
//! |---|---|---|
//! | `Home` | `index.html` | `/saolei/` |
//! | `Post("hello")` | `posts/hello/index.html` | `/saolei/posts/hello/` |
//! | `Tags` | `tags/index.html` | `/saolei/tags/` |
//! | `Tag("随笔")` | `tags/随笔/index.html` | `/saolei/tags/%E9%9A%8F%E7%AC%94/` |
//! | `Archive` | `archive/index.html` | `/saolei/archive/` |
//! | `NotFound` | `404.html` | `/saolei/404.html` |
//!
//! Note the asymmetry on `Tag`: the output path carries the slug as written,
//! because that is a directory name on disk, while the href percent-encodes it,
//! because that is a URL. Getting this backwards is the single most likely way
//! to ship a site whose Chinese tag pages 404.

use std::fmt;

use crate::config::BasePath;
use crate::error::SiteError;
use crate::slug::Slug;

/// A path inside `dist/`, relative to it.
///
/// Same shape rules as [`crate::DocPath`], but a different type: mixing up "a
/// file I read" and "a file I write" is a mistake worth making impossible.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutputPath(String);

impl OutputPath {
    /// The only constructor.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidOutputPath`] when empty, absolute, containing `..`,
    /// `.`, a backslash, an empty segment, or a trailing slash.
    ///
    /// TODO(Phase 2): implement.
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        let _ = raw;
        todo!("Phase 2: output path validation")
    }

    /// The path as written, always `/`-separated.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this output is an HTML document.
    ///
    /// `tests/constitution.rs` uses it to decide which outputs to scan for
    /// remote references.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn is_html(&self) -> bool {
        todo!("Phase 2: .html extension check")
    }
}

impl fmt::Display for OutputPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One page of the site.
///
/// Adding a page type — an about page, a feed — means adding a variant here and
/// letting the compiler point at every match that now needs an arm. That is the
/// intended way to extend this site; see ARCH.md section 7.6.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Route {
    /// The index: every post, newest first.
    Home,
    /// One post.
    Post(Slug),
    /// The list of all tags.
    Tags,
    /// One tag's posts.
    Tag(Slug),
    /// Everything, grouped by year.
    Archive,
    /// The page GitHub Pages serves for anything that does not exist.
    NotFound,
}

impl Route {
    /// Where this page is written inside `dist/`.
    ///
    /// Directory-style (`posts/hello/index.html`) rather than flat
    /// (`posts/hello.html`) so the URL can end in a slash and stay stable if the
    /// page ever gains sub-resources.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidOutputPath`] only if a slug somehow does not form a
    /// valid path segment — unreachable in practice, since [`Slug`] already
    /// guarantees it, but returned rather than panicked because this crate has
    /// no panicking paths.
    ///
    /// TODO(Phase 2): implement per the table in the module docs.
    pub fn output_path(&self) -> Result<OutputPath, SiteError> {
        todo!("Phase 2: route -> output path")
    }

    /// The `href` other pages use to link here.
    ///
    /// Always absolute and always prefixed with `base`, because a project page
    /// lives under `/<repo>/` and a root-relative link written without the
    /// prefix breaks the entire site. Slugs are percent-encoded exactly once.
    ///
    /// TODO(Phase 2): implement per the table in the module docs, using
    /// [`crate::html::encode_path_segment`] and [`BasePath::join`].
    #[must_use]
    pub fn href(&self, base: &BasePath) -> String {
        let _ = base;
        todo!("Phase 2: route -> href")
    }

    /// The form an *author* writes in Markdown to link here.
    ///
    /// Root-relative, no base prefix, no percent encoding: `/posts/hello/`,
    /// `/tags/随笔/`. This is the third representation of a page, and it exists
    /// because the other two are both wrong for the job — a post's source must
    /// not hardcode the deployment prefix (the same checkout builds for `/` and
    /// for `/saolei/`), and asking an author to type `%E9%9A%8F%E7%AC%94` is
    /// not a serious proposal.
    ///
    /// [`crate::SiteContent::try_new`] compares link targets against these, and
    /// [`crate::markdown::render`] rewrites them into [`Route::href`] form.
    ///
    /// TODO(Phase 2): implement — the href table with the base and the encoding
    /// both left out.
    #[must_use]
    pub fn authored_href(&self) -> String {
        todo!("Phase 2: route -> the link an author writes")
    }

    /// The routes that exist for every site regardless of content.
    pub const ALWAYS: [Self; 4] = [Self::Home, Self::Tags, Self::Archive, Self::NotFound];
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    fn slug(raw: &str) -> Slug {
        Slug::parse(raw).expect("valid slug")
    }

    fn base(raw: &str) -> BasePath {
        BasePath::parse(raw).expect("valid base path")
    }

    #[test]
    #[ignore = "Phase 2: implement Route::output_path"]
    fn output_paths_match_the_table_in_the_module_docs() {
        let cases = [
            (Route::Home, "index.html"),
            (Route::Post(slug("hello")), "posts/hello/index.html"),
            (Route::Tags, "tags/index.html"),
            (Route::Tag(slug("随笔")), "tags/随笔/index.html"),
            (Route::Archive, "archive/index.html"),
            (Route::NotFound, "404.html"),
        ];
        for (route, expected) in cases {
            let path = route.output_path().expect("valid output path");
            assert_eq!(path.as_str(), expected, "{route:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Route::href"]
    fn hrefs_match_the_table_in_the_module_docs() {
        let base = base("/saolei/");
        let cases = [
            (Route::Home, "/saolei/"),
            (Route::Post(slug("hello")), "/saolei/posts/hello/"),
            (Route::Tags, "/saolei/tags/"),
            (Route::Tag(slug("随笔")), "/saolei/tags/%E9%9A%8F%E7%AC%94/"),
            (Route::Archive, "/saolei/archive/"),
            (Route::NotFound, "/saolei/404.html"),
        ];
        for (route, expected) in cases {
            assert_eq!(route.href(&base), expected, "{route:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Route::href"]
    fn hrefs_at_the_domain_root_have_no_extra_prefix() {
        let base = base("/");
        assert_eq!(Route::Home.href(&base), "/");
        assert_eq!(Route::Post(slug("hello")).href(&base), "/posts/hello/");
    }

    #[test]
    #[ignore = "Phase 2: implement Route::output_path + href"]
    fn the_output_path_is_never_percent_encoded_and_the_href_always_is() {
        // The single most likely way to ship a broken Chinese tag page.
        let route = Route::Tag(slug("随笔"));
        let path = route.output_path().expect("valid").as_str().to_owned();
        let href = route.href(&base("/"));
        assert!(path.contains("随笔"), "a directory name on disk: {path}");
        assert!(!href.contains("随笔"), "a URL: {href}");
        assert!(!path.contains('%'), "{path}");
    }

    #[test]
    #[ignore = "Phase 2: implement Route::href"]
    fn an_href_is_percent_encoded_exactly_once() {
        let href = Route::Tag(slug("随笔")).href(&base("/"));
        assert!(!href.contains("%25"), "double encoding: {href}");
    }

    #[test]
    #[ignore = "Phase 2: implement Route::authored_href"]
    fn authored_links_carry_neither_the_prefix_nor_the_encoding() {
        let cases = [
            (Route::Home, "/"),
            (Route::Post(slug("hello")), "/posts/hello/"),
            (Route::Tags, "/tags/"),
            (Route::Tag(slug("随笔")), "/tags/随笔/"),
            (Route::Archive, "/archive/"),
            (Route::NotFound, "/404.html"),
        ];
        for (route, expected) in cases {
            assert_eq!(route.authored_href(), expected, "{route:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Route::href + authored_href"]
    fn the_three_representations_agree_on_structure() {
        // Same page, three spellings: a file, a link an author types, and a
        // link the renderer emits. They must differ only in prefix and encoding.
        let route = Route::Post(slug("hello"));
        assert_eq!(route.output_path().expect("valid").as_str(), "posts/hello/index.html");
        assert_eq!(route.authored_href(), "/posts/hello/");
        assert_eq!(route.href(&base("/saolei/")), "/saolei/posts/hello/");
    }

    #[test]
    #[ignore = "Phase 2: implement OutputPath::parse"]
    fn output_paths_cannot_escape_the_dist_directory() {
        for raw in ["", "/etc/passwd", "../x.html", "a/../b.html", "a//b.html", "a\\b.html", "a/"] {
            assert!(OutputPath::parse(raw).is_err(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement OutputPath::is_html"]
    fn html_outputs_are_recognised_by_extension() {
        assert!(OutputPath::parse("index.html").expect("valid").is_html());
        assert!(OutputPath::parse("posts/a/index.html").expect("valid").is_html());
        assert!(!OutputPath::parse(".nojekyll").expect("valid").is_html());
    }
}
