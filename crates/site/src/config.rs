//! Site-wide settings, and the one field that free hosting forces on us.
//!
//! ## `base_path` is not a preference
//!
//! A GitHub Pages *project* site is served from `https://<user>.github.io/<repo>/`,
//! not from the domain root. Every root-relative link a page emits therefore has
//! to carry `/<repo>/`, or it resolves one directory too high and the entire
//! site 404s — navigation, tag pages, everything.
//!
//! That is the whole price of not paying for hosting, and it is the kind of
//! detail that is fine on the day it is written and broken six months later. So
//! it is a type: [`BasePath`] normalises itself on construction, and
//! [`crate::Route::href`] is the only thing allowed to produce a link, using it.
//! Nothing in the renderer can write a bare `/posts/…` without going out of its
//! way.

use crate::error::SiteError;
use crate::source::DocPath;

/// The prefix every internal link is served under.
///
/// Always starts and ends with `/`. The domain root is `"/"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasePath(String);

impl BasePath {
    /// Normalises and validates a base path.
    ///
    /// Accepts `saolei`, `/saolei`, `saolei/` and `/saolei/` and yields
    /// `/saolei/` for all four; an empty string yields `/`. Being forgiving here
    /// is deliberate — this value is typed on a command line and pasted into a
    /// workflow file, and the four spellings all obviously mean the same thing.
    ///
    /// # Errors
    ///
    /// [`SiteError::InvalidBasePath`] when it contains `..`, a backslash,
    /// whitespace or an empty segment.
    ///
    /// TODO(Phase 2): implement.
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        let _ = raw;
        todo!("Phase 2: base path normalisation")
    }

    /// The normalised prefix, with both slashes.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the site is served from the domain root.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.0 == "/"
    }

    /// Joins a site-relative path onto the prefix.
    ///
    /// `rest` must not start with `/`. Joining `""` yields the prefix itself,
    /// which is what makes `Route::Home` link to `/saolei/` rather than
    /// `/saolei/index.html`.
    ///
    /// TODO(Phase 2): implement — exactly one slash between the two halves.
    #[must_use]
    pub fn join(&self, rest: &str) -> String {
        let _ = rest;
        todo!("Phase 2: base path joining")
    }
}

impl Default for BasePath {
    /// The domain root, which is what `serve` previews on and what a user site
    /// (`<user>.github.io`) is deployed to.
    fn default() -> Self {
        Self("/".to_owned())
    }
}

/// Everything the renderer needs to know that is not a post.
///
/// Read from `content/site.toml`, which uses the same grammar as post front
/// matter — see [`crate::frontmatter`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteConfig {
    /// Shown in `<title>` and in the masthead.
    pub title: String,
    /// One line under the masthead.
    pub tagline: String,
    /// Used in `<meta name="author">` and the footer.
    pub author: String,
    /// The `lang` attribute on `<html>`.
    pub language: String,
    /// See the module docs. This one is load-bearing.
    pub base_path: BasePath,
}

impl SiteConfig {
    /// Parses `content/site.toml`.
    ///
    /// Every field is optional and falls back to [`SiteConfig::default`], so a
    /// missing or half-written config still builds a working site. The one
    /// thing that *can* fail is a malformed line, because a `base_path` that
    /// silently defaulted to `/` would deploy a broken site to a project page.
    ///
    /// # Errors
    ///
    /// [`SiteError::MalformedFrontMatter`] for an unparseable line,
    /// [`SiteError::WrongFieldType`] for a field of the wrong shape, and
    /// [`SiteError::InvalidBasePath`] for an unusable `base_path`.
    ///
    /// TODO(Phase 2): implement via [`crate::frontmatter::parse_table`].
    pub fn parse(path: &DocPath, text: &str) -> Result<Self, SiteError> {
        let _ = (path, text);
        todo!("Phase 2: site.toml -> SiteConfig")
    }

    /// Replaces the base path, for the CLI's `--base-path` flag.
    ///
    /// The flag wins over the file so one checkout can build for a local
    /// preview at `/` and for the project page at `/saolei/` without editing
    /// tracked content.
    #[must_use]
    pub fn with_base_path(mut self, base_path: BasePath) -> Self {
        self.base_path = base_path;
        self
    }
}

impl Default for SiteConfig {
    /// A working site with no `site.toml` at all — `serve` should show
    /// something on the first run, not an error about a file the author has not
    /// heard of yet.
    fn default() -> Self {
        Self {
            title: "无标题站点".to_owned(),
            tagline: "还没有写简介。编辑 content/site.toml 改掉这一行。".to_owned(),
            author: String::new(),
            language: "zh-CN".to_owned(),
            base_path: BasePath::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement BasePath::parse"]
    fn all_four_spellings_of_a_project_path_normalise_the_same_way() {
        for raw in ["saolei", "/saolei", "saolei/", "/saolei/"] {
            assert_eq!(BasePath::parse(raw).expect("valid").as_str(), "/saolei/", "{raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement BasePath::parse"]
    fn an_empty_base_path_is_the_domain_root() {
        for raw in ["", "/"] {
            let base = BasePath::parse(raw).expect("valid");
            assert_eq!(base.as_str(), "/");
            assert!(base.is_root());
        }
    }

    #[test]
    #[ignore = "Phase 2: implement BasePath::parse"]
    fn nested_project_paths_are_allowed() {
        assert_eq!(BasePath::parse("a/b").expect("valid").as_str(), "/a/b/");
    }

    #[test]
    #[ignore = "Phase 2: implement BasePath::parse"]
    fn rejects_anything_that_would_not_survive_a_url() {
        for raw in ["../x", "a//b", "a\\b", "a b", "a\tb"] {
            assert!(BasePath::parse(raw).is_err(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement BasePath::join"]
    fn joining_produces_exactly_one_slash() {
        let base = BasePath::parse("/saolei/").expect("valid");
        assert_eq!(base.join("posts/hello/"), "/saolei/posts/hello/");
        assert_eq!(base.join("404.html"), "/saolei/404.html");
        assert_eq!(base.join(""), "/saolei/", "the home page is the prefix itself");
    }

    #[test]
    #[ignore = "Phase 2: implement BasePath::join"]
    fn joining_at_the_root_does_not_double_the_slash() {
        let base = BasePath::default();
        assert_eq!(base.join("posts/hello/"), "/posts/hello/");
        assert_eq!(base.join(""), "/");
    }

    #[test]
    #[ignore = "Phase 2: implement SiteConfig::parse"]
    fn reads_every_field() {
        let path = DocPath::parse("site.toml").expect("valid");
        let text = "\
title = \"我的博客\"
tagline = \"随便写写\"
author = \"某人\"
language = \"zh-CN\"
base_path = \"/saolei/\"
";
        let config = SiteConfig::parse(&path, text).expect("well-formed");
        assert_eq!(config.title, "我的博客");
        assert_eq!(config.tagline, "随便写写");
        assert_eq!(config.author, "某人");
        assert_eq!(config.language, "zh-CN");
        assert_eq!(config.base_path.as_str(), "/saolei/");
    }

    #[test]
    #[ignore = "Phase 2: implement SiteConfig::parse"]
    fn missing_fields_fall_back_to_the_default_site() {
        let path = DocPath::parse("site.toml").expect("valid");
        let config = SiteConfig::parse(&path, "title = \"只有标题\"\n").expect("well-formed");
        assert_eq!(config.title, "只有标题");
        assert_eq!(config.language, SiteConfig::default().language);
        assert!(config.base_path.is_root());
    }

    #[test]
    #[ignore = "Phase 2: implement SiteConfig::parse"]
    fn an_empty_config_is_the_default_site() {
        let path = DocPath::parse("site.toml").expect("valid");
        assert_eq!(SiteConfig::parse(&path, "").expect("empty is fine"), SiteConfig::default());
    }

    #[test]
    #[ignore = "Phase 2: implement SiteConfig::parse"]
    fn a_malformed_base_path_fails_the_build_rather_than_defaulting() {
        // Silently falling back to `/` here would deploy a site where every
        // link is one directory too high.
        let path = DocPath::parse("site.toml").expect("valid");
        let error = SiteConfig::parse(&path, "base_path = \"../oops\"\n").expect_err("invalid");
        assert!(matches!(error, SiteError::InvalidBasePath { .. }), "{error:?}");
    }

    #[test]
    #[ignore = "Phase 2: implement SiteConfig::parse"]
    fn the_cli_flag_wins_over_the_file() {
        let path = DocPath::parse("site.toml").expect("valid");
        let config = SiteConfig::parse(&path, "base_path = \"/from-file/\"\n")
            .expect("well-formed")
            .with_base_path(BasePath::parse("/from-flag/").expect("valid"));
        assert_eq!(config.base_path.as_str(), "/from-flag/");
    }
}
