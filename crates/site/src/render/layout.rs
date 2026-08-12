//! The shell every page shares, and the fragments more than one page needs.
//!
//! [`document`] is the only function in the crate that emits `<html>`. That is
//! deliberate: iron law 2 says a page makes no cross-origin requests, and the
//! cheapest way to keep a promise about every page is to have exactly one place
//! that can break it.
//!
//! Nothing here takes a lifetime parameter or borrows across a return — the
//! fragments are owned `String`s that get concatenated. For pages this size the
//! allocation is irrelevant, and it keeps every signature readable.

use crate::content::SiteContent;
use crate::post::Post;
use crate::route::Route;

/// One page, ready to be wrapped in the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageShell {
    /// Which page this is. Drives the `aria-current` marker in the nav.
    pub route: Route,
    /// The page-specific half of `<title>`; the site title is appended by
    /// [`document`]. Empty on the home page, which is titled by the site alone.
    pub title: String,
    /// `<meta name="description">`. Plain text — [`document`] escapes it.
    pub description: String,
    /// The inner HTML of `<main>`, already escaped by whoever built it.
    pub body: String,
}

/// Wraps a page in the document shell.
///
/// Emits, in order: the doctype, `<head>` with the inlined stylesheet and the
/// `data:` favicon, the masthead, the nav, `<main>`, and the footer.
///
/// TODO(Phase 2): implement. Everything that comes from content or config goes
/// through [`crate::html::escape_text`] or [`crate::html::escape_attribute`];
/// only [`PageShell::body`] is inserted verbatim, because it is already HTML.
#[must_use]
pub fn document(shell: &PageShell, content: &SiteContent) -> String {
    let _ = (shell, content);
    todo!("Phase 2: the document shell")
}

/// The site title, tagline, and a link home.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn masthead(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: masthead")
}

/// The three top-level links, with the current one marked.
///
/// `aria-current="page"` rather than a class, because that is what the marker
/// means and screen readers already know it.
///
/// TODO(Phase 2): implement — home, tags, archive.
#[must_use]
pub fn nav(current: &Route, content: &SiteContent) -> String {
    let _ = (current, content);
    todo!("Phase 2: navigation")
}

/// The footer: author, and a line about what built this.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn footer(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: footer")
}

/// One post as it appears in a list: title, date, reading time, excerpt, tags.
///
/// Shared by the home page and the tag pages so the two cannot drift apart.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn entry(post: &Post, content: &SiteContent) -> String {
    let _ = (post, content);
    todo!("Phase 2: one list entry")
}

/// A post's date and reading time.
///
/// The date is a `<time datetime="…">` with the ISO form in the attribute and
/// the Chinese form as the text, so it is both machine-readable and readable.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn meta_line(post: &Post) -> String {
    let _ = post;
    todo!("Phase 2: date and reading time")
}

/// A post's tags, as links to their pages.
///
/// Returns an empty string when there are none, so callers do not have to
/// branch.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn tag_links(post: &Post, content: &SiteContent) -> String {
    let _ = (post, content);
    todo!("Phase 2: tag links")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;
    use crate::config::{BasePath, SiteConfig};
    use crate::source::{DocPath, SourceDoc};

    fn content_with(title: &str, base: &str) -> SiteContent {
        let text = format!(
            "+++\ntitle = \"{title}\"\ndate = \"2026-08-12\"\ntags = [\"随笔\"]\n+++\n\n正文。\n"
        );
        let doc =
            SourceDoc::new(DocPath::parse("posts/2026-08-12-hello.md").expect("valid path"), text);
        let config =
            SiteConfig::default().with_base_path(BasePath::parse(base).expect("valid base path"));
        SiteContent::try_new(config, vec![doc]).expect("valid content")
    }

    fn shell() -> PageShell {
        PageShell {
            route: Route::Home,
            title: String::new(),
            description: "描述".to_owned(),
            body: "<p>正文</p>".to_owned(),
        }
    }

    #[test]
    #[ignore = "Phase 2: implement layout::document"]
    fn emits_a_complete_document() {
        let html = document(&shell(), &content_with("你好", "/"));
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<html lang=\"zh-CN\""));
        assert!(html.contains("<title>"));
        assert!(html.contains("<main"));
        assert!(html.trim_end().ends_with("</html>"));
    }

    #[test]
    #[ignore = "Phase 2: implement layout::document"]
    fn inlines_the_stylesheet_and_the_favicon() {
        let html = document(&shell(), &content_with("你好", "/"));
        assert!(html.contains("<style>"), "the stylesheet is inlined");
        assert!(html.contains("data:image/svg+xml;base64,"), "the favicon is inlined");
        assert!(!html.contains("<link rel=\"stylesheet\""), "nothing is fetched");
    }

    #[test]
    #[ignore = "Phase 2: implement layout::document"]
    fn a_hostile_title_cannot_inject_markup() {
        let html = document(&shell(), &content_with("<script>alert(1)</script>", "/"));
        assert!(!html.contains("<script>alert"), "a post title is text, not markup");
    }

    #[test]
    #[ignore = "Phase 2: implement layout::nav"]
    fn the_navigation_marks_the_current_page() {
        let content = content_with("你好", "/");
        let html = nav(&Route::Archive, &content);
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
    }

    #[test]
    #[ignore = "Phase 2: implement layout::nav"]
    fn every_navigation_link_carries_the_deployment_prefix() {
        // Iron law 1, at the place it is most often broken.
        let content = content_with("你好", "/saolei/");
        let html = nav(&Route::Home, &content);
        for href in ["/saolei/", "/saolei/tags/", "/saolei/archive/"] {
            assert!(html.contains(&format!("href=\"{href}\"")), "missing {href} in {html}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement layout::meta_line"]
    fn the_date_is_both_machine_readable_and_readable() {
        let content = content_with("你好", "/");
        let post = content.posts().first().expect("one post");
        let html = meta_line(post);
        assert!(html.contains("datetime=\"2026-08-12\""), "{html}");
        assert!(html.contains("2026 年 8 月 12 日"), "{html}");
    }

    #[test]
    #[ignore = "Phase 2: implement layout::tag_links"]
    fn tag_links_are_percent_encoded() {
        let content = content_with("你好", "/");
        let post = content.posts().first().expect("one post");
        let html = tag_links(post, &content);
        assert!(html.contains("/tags/%E9%9A%8F%E7%AC%94/"), "{html}");
        assert!(html.contains("随笔"), "the label stays readable: {html}");
    }

    #[test]
    #[ignore = "Phase 2: implement layout::entry"]
    fn a_list_entry_links_to_its_post() {
        let content = content_with("你好", "/");
        let post = content.posts().first().expect("one post");
        let html = entry(post, &content);
        assert!(html.contains("href=\"/posts/hello/\""), "{html}");
        assert!(html.contains("你好"), "{html}");
    }
}
