//! The one place in the workspace that knows `pulldown-cmark` exists.
//!
//! Everything crosses this boundary as `String` and `Vec<String>`, so the rest
//! of the crate never names a foreign type. If CommonMark ever needs a different
//! engine, this file is the blast radius.
//!
//! ## What is enabled, and what is not
//!
//! Tables, footnotes, strikethrough and task lists are on: they are what
//! long-form writing actually reaches for. Smart punctuation is deliberately
//! **off** — it rewrites `"` into curly quotes on the assumption the text is
//! English, and in a Chinese post that fights with 「」 and produces mixed
//! quoting no author asked for.
//!
//! Syntax highlighting is not here either. It would mean `syntect`, a syntax
//! dump and a theme, to colour the occasional code block. The stylesheet gives
//! `<pre><code>` a monospace face and a panel background, and that is the whole
//! feature. See ARCH.md section 7 for the seam if it is ever wanted.

use pulldown_cmark::Options;

use crate::config::BasePath;

/// The parser configuration, in one place so the three walkers below cannot
/// drift apart and disagree about what the source means.
///
/// TODO(Phase 2): remove the `allow` once the functions below use this.
#[allow(dead_code)]
fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

/// Renders CommonMark to an HTML fragment — no `<html>`, no `<body>`, just the
/// content that goes inside `<article>`.
///
/// ## Why this takes a base path
///
/// An author writes `[那篇](/posts/other/)`. On a GitHub Pages project site that
/// link has to come out as `/saolei/posts/other/`, and the same checkout also
/// has to build for `/` when previewed locally — so the prefix cannot live in
/// the Markdown. Root-relative destinations are therefore rewritten here, during
/// the event walk, which is the only place that sees every link exactly once.
///
/// Only destinations starting with `/` are touched. `https://…`, `mailto:`,
/// `#anchor` and relative paths pass through untouched.
///
/// TODO(Phase 2): implement with `pulldown_cmark::html::push_html` over a
/// `Parser::new_ext(markdown, options())`, mapping link and image events through
/// [`crate::Route::href`]-shaped rewriting: percent-encode each path segment and
/// prepend `base`.
#[must_use]
pub fn render(markdown: &str, base: &BasePath) -> String {
    let _ = (markdown, base);
    todo!("Phase 2: CommonMark -> HTML fragment, with internal links rebased")
}

/// Every link and image destination the document points at, in source order.
///
/// [`crate::SiteContent::try_new`] walks these so a typo in a cross-post link
/// fails the build instead of shipping a 404. Duplicates are kept: the caller
/// reports one error per occurrence, and an author fixing them wants to see
/// every one.
///
/// TODO(Phase 2): implement by matching `Event::Start` on link and image tags
/// and collecting `dest_url`.
#[must_use]
pub fn link_targets(markdown: &str) -> Vec<String> {
    let _ = markdown;
    todo!("Phase 2: collect link and image destinations")
}

/// A plain-text projection of the document: prose with the markup removed.
///
/// Feeds reading-time estimation and the auto-generated excerpt on the index
/// page. Code blocks are excluded — a hundred lines of Rust are not a hundred
/// lines of reading, and an excerpt that opens with a `use` statement tells a
/// reader nothing.
///
/// TODO(Phase 2): implement — keep `Event::Text` and inline `Event::Code`,
/// drop fenced code blocks, and insert a space at block boundaries so words
/// across paragraphs do not run together.
#[must_use]
pub fn to_plain_text(markdown: &str) -> String {
    let _ = markdown;
    todo!("Phase 2: plain-text projection")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    /// Renders at the domain root, which is what most of these tests care about.
    fn html(markdown: &str) -> String {
        render(markdown, &BasePath::default())
    }

    fn base(raw: &str) -> BasePath {
        BasePath::parse(raw).expect("valid base path")
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn renders_ordinary_commonmark() {
        let rendered = html("# 标题\n\n一段**加粗**的话。\n");
        assert!(rendered.contains("<h1>"), "headings");
        assert!(rendered.contains("<strong>"), "emphasis");
        assert!(rendered.contains("标题"), "content survives");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn renders_the_extensions_long_form_writing_needs() {
        assert!(html("| a | b |\n|---|---|\n| 1 | 2 |\n").contains("<table>"), "tables");
        assert!(html("~~gone~~\n").contains("<del>"), "strikethrough");
        assert!(html("- [x] done\n").contains("type=\"checkbox\""), "task lists");
        assert!(html("text[^1]\n\n[^1]: note\n").contains("footnote"), "footnotes");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn leaves_chinese_quotation_marks_alone() {
        // Smart punctuation is off; 「」 must survive verbatim.
        let rendered = html("他说「这样挺好」，然后走了。\n");
        assert!(rendered.contains("「这样挺好」"), "no smart-quote rewriting: {rendered}");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn code_blocks_keep_their_language_class_for_the_stylesheet() {
        assert!(html("```rust\nfn main() {}\n```\n").contains("language-rust"));
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn root_relative_links_pick_up_the_deployment_prefix() {
        let rendered = render("[那篇](/posts/other/)\n", &base("/saolei/"));
        assert!(rendered.contains("href=\"/saolei/posts/other/\""), "{rendered}");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn rebasing_percent_encodes_the_way_hrefs_do() {
        let rendered = render("[随笔](/tags/随笔/)\n", &base("/saolei/"));
        assert!(rendered.contains("/saolei/tags/%E9%9A%8F%E7%AC%94/"), "{rendered}");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn everything_that_is_not_root_relative_is_left_alone() {
        let markdown = "[外站](https://example.com/a) [信](mailto:a@example.com) \
                        [锚](#section) [邻居](other/)\n";
        let rendered = render(markdown, &base("/saolei/"));
        for untouched in ["https://example.com/a", "mailto:a@example.com", "#section", "other/"] {
            assert!(rendered.contains(untouched), "rewrote {untouched}: {rendered}");
        }
        assert!(!rendered.contains("/saolei/#"), "{rendered}");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::render"]
    fn images_are_rebased_too() {
        let rendered = render("![图](/img/a.png)\n", &base("/saolei/"));
        assert!(rendered.contains("src=\"/saolei/img/a.png\""), "{rendered}");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::link_targets"]
    fn collects_link_and_image_destinations_in_source_order() {
        let markdown =
            "见 [前一篇](/posts/first/) 与 [外链](https://example.com)。\n\n![图](/img/a.png)\n";
        assert_eq!(link_targets(markdown), ["/posts/first/", "https://example.com", "/img/a.png"]);
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::link_targets"]
    fn keeps_duplicates_so_every_occurrence_gets_reported() {
        let markdown = "[a](/x/) 和 [b](/x/)\n";
        assert_eq!(link_targets(markdown).len(), 2);
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::link_targets"]
    fn a_document_without_links_yields_nothing() {
        assert!(link_targets("只是一段普通的话。\n").is_empty());
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::to_plain_text"]
    fn plain_text_strips_markup_but_keeps_prose() {
        let plain = to_plain_text("# 标题\n\n一段**加粗**的话。\n");
        assert!(plain.contains("标题"));
        assert!(plain.contains("一段加粗的话。"));
        assert!(!plain.contains('#'));
        assert!(!plain.contains('*'));
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::to_plain_text"]
    fn plain_text_excludes_fenced_code() {
        let plain = to_plain_text("正文。\n\n```rust\nfn main() {}\n```\n\n结尾。\n");
        assert!(plain.contains("正文。") && plain.contains("结尾。"));
        assert!(!plain.contains("fn main"), "a code block is not reading time");
    }

    #[test]
    #[ignore = "Phase 2: implement markdown::to_plain_text"]
    fn plain_text_does_not_run_blocks_together() {
        let plain = to_plain_text("first\n\nsecond\n");
        assert!(!plain.contains("firstsecond"), "block boundaries need separators: {plain:?}");
    }
}
