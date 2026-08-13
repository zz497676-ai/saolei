//! One function per page kind.
//!
//! Each returns a finished document. They are separate functions rather than
//! one `match` so that adding a page means adding a function and a
//! [`crate::Route`] variant, and the compiler points at the match arm that is
//! now missing.

use crate::content::{SiteContent, TagGroup};
use crate::post::Post;

/// The index: every post, newest first.
///
/// No pagination. A personal blog reaches a hundred posts in a decade, and a
/// hundred entries is a page that loads instantly and can be searched with
/// Ctrl-F — which is better than pagination, not a compromise against it. If it
/// ever stops being true, see ARCH.md section 7.6.
///
/// TODO(Phase 2): implement — masthead, then one [`crate::render::layout::entry`]
/// per post.
#[must_use]
pub fn home(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: the index page")
}

/// One post.
///
/// TODO(Phase 2): implement — title, [`crate::render::layout::meta_line`], tags,
/// then the body inside `<div class="prose">`.
#[must_use]
pub fn post(post: &Post, content: &SiteContent) -> String {
    let _ = (post, content);
    todo!("Phase 2: a post page")
}

/// Every tag, with a count.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn tags(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: the tag index")
}

/// One tag's posts.
///
/// TODO(Phase 2): implement, reusing [`crate::render::layout::entry`] so a tag
/// page and the home page show a post the same way.
#[must_use]
pub fn tag(group: &TagGroup, content: &SiteContent) -> String {
    let _ = (group, content);
    todo!("Phase 2: a tag page")
}

/// Everything, grouped by year.
///
/// Denser than the index on purpose: this is the page you open when you know
/// roughly when you wrote something. Date and title, nothing else.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn archive(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: the archive page")
}

/// What GitHub Pages serves for a path that does not exist.
///
/// Its links must be absolute and prefixed, because it is served *at* the
/// missing path — a relative link on a 404 page resolves against a directory
/// that was never there.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn not_found(content: &SiteContent) -> String {
    let _ = content;
    todo!("Phase 2: the 404 page")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;
    use crate::config::{BasePath, SiteConfig};
    use crate::source::{DocPath, SourceDoc};

    fn sample(base: &str) -> SiteContent {
        let docs = [
            ("posts/2026-08-12-hello.md", "你好", "2026-08-12", "\"随笔\""),
            ("posts/2025-03-04-older.md", "旧文", "2025-03-04", "\"随笔\", \"Rust\""),
        ]
        .into_iter()
        .map(|(path, title, date, tags)| {
            let text = format!(
                "+++\ntitle = \"{title}\"\ndate = \"{date}\"\ntags = [{tags}]\n+++\n\n正文。\n"
            );
            SourceDoc::new(DocPath::parse(path).expect("valid path"), text)
        })
        .collect();

        let config =
            SiteConfig::default().with_base_path(BasePath::parse(base).expect("valid base"));
        SiteContent::try_new(config, docs).expect("valid content")
    }

    #[test]
    #[ignore = "Phase 2: implement pages::home"]
    fn the_index_lists_every_post_newest_first() {
        let html = home(&sample("/"));
        let newer = html.find("你好").expect("newer post is listed");
        let older = html.find("旧文").expect("older post is listed");
        assert!(newer < older, "newest first");
    }

    #[test]
    #[ignore = "Phase 2: implement pages::post"]
    fn a_post_page_shows_its_body_and_its_metadata() {
        let content = sample("/");
        let first = content.posts().first().expect("a post");
        let html = post(first, &content);
        assert!(html.contains("你好"));
        assert!(html.contains("正文。"));
        assert!(html.contains("class=\"prose\""));
        assert!(html.contains("datetime=\"2026-08-12\""));
    }

    #[test]
    #[ignore = "Phase 2: implement pages::tags"]
    fn the_tag_index_shows_every_tag_with_a_count() {
        let html = tags(&sample("/"));
        assert!(html.contains("随笔"));
        assert!(html.contains("Rust"));
        assert!(html.contains('2'), "随笔 is on both posts: {html}");
    }

    #[test]
    #[ignore = "Phase 2: implement pages::tag"]
    fn a_tag_page_lists_only_its_own_posts() {
        let content = sample("/");
        let rust =
            content.tags().iter().find(|g| g.tag().label() == "Rust").expect("the Rust tag exists");
        let html = tag(rust, &content);
        assert!(html.contains("旧文"));
        assert!(!html.contains("你好"), "the other post is not tagged Rust");
    }

    #[test]
    #[ignore = "Phase 2: implement pages::archive"]
    fn the_archive_groups_by_year_newest_first() {
        let html = archive(&sample("/"));
        let recent = html.find("2026").expect("2026 is a heading");
        let older = html.find("2025").expect("2025 is a heading");
        assert!(recent < older, "newest year first");
    }

    #[test]
    #[ignore = "Phase 2: implement pages::not_found"]
    fn the_not_found_page_links_absolutely() {
        // Served at whatever path was missing, so a relative link would resolve
        // against a directory that never existed.
        let html = not_found(&sample("/saolei/"));
        assert!(html.contains("href=\"/saolei/\""), "{html}");
        assert!(!html.contains("href=\"../"), "no relative links: {html}");
    }
}
