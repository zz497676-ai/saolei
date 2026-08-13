//! The gatekeeper, and the indexes that fall out of it.
//!
//! [`SiteContent::try_new`] is the only way to build a publishable site. It
//! parses every document, rejects duplicate slugs, checks that every internal
//! link points at a page this build will actually produce, drops drafts and
//! sorts what is left. After it returns, rendering cannot fail for any reason an
//! author could have caused — which is why this crate has no panicking paths and
//! does not need any.
//!
//! Same inversion as `nexus_assess::AnswerSheet::try_new` and
//! `nexus_core::MineLayout::validate_against`: validate once at the boundary,
//! then trust the type.
//!
//! ## Ordering is part of the contract
//!
//! Iron law 3 says the same input produces the same bytes, so nothing here may
//! depend on the order documents arrived in or on a hash. Every collection is
//! sorted by an explicit, total key:
//!
//! | Collection | Order |
//! |---|---|
//! | posts | date descending, then slug ascending |
//! | tags | post count descending, then slug ascending |
//! | years | year descending |
//! | posts within a group | the same order as [`SiteContent::posts`] |

use crate::config::SiteConfig;
use crate::error::SiteError;
use crate::post::Post;
use crate::route::Route;
use crate::slug::{Slug, Tag};
use crate::source::SourceDoc;

/// One tag and the posts carrying it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagGroup {
    tag: Tag,
    posts: Vec<Slug>,
}

impl TagGroup {
    /// The tag itself.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }

    /// The posts carrying it, in site order.
    #[must_use]
    pub fn posts(&self) -> &[Slug] {
        &self.posts
    }

    /// How many posts carry it.
    #[must_use]
    pub fn len(&self) -> usize {
        self.posts.len()
    }

    /// Always `false` — a tag with no posts is never built.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.posts.is_empty()
    }
}

/// One year of the archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YearGroup {
    year: u16,
    posts: Vec<Slug>,
}

impl YearGroup {
    /// The year.
    #[must_use]
    pub const fn year(&self) -> u16 {
        self.year
    }

    /// Its posts, in site order.
    #[must_use]
    pub fn posts(&self) -> &[Slug] {
        &self.posts
    }

    /// How many posts it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.posts.len()
    }

    /// Always `false` — an empty year is never built.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.posts.is_empty()
    }
}

/// A validated, ordered, publishable site.
#[derive(Clone, Debug)]
pub struct SiteContent {
    config: SiteConfig,
    posts: Vec<Post>,
    tags: Vec<TagGroup>,
    years: Vec<YearGroup>,
}

impl SiteContent {
    /// The gatekeeper.
    ///
    /// Documents that are not Markdown, and Markdown outside `content/posts/`,
    /// are ignored rather than rejected — a `README.md` sitting next to the
    /// posts is not an error.
    ///
    /// Steps, in this order:
    ///
    /// 1. parse every post, so a broken one is reported before anything else;
    /// 2. reject duplicate slugs, naming both files;
    /// 3. drop drafts — *after* parsing, so a broken draft still fails;
    /// 4. reject an empty site;
    /// 5. sort, and build the tag and year indexes;
    /// 6. check every internal link against [`SiteContent::routes`].
    ///
    /// Link checking is last because it needs the finished route set: a link to
    /// a post that exists but is a draft has to fail, and that is only knowable
    /// once drafts are gone.
    ///
    /// # Errors
    ///
    /// Any authoring variant of [`SiteError`].
    ///
    /// TODO(Phase 2): implement in the order above.
    pub fn try_new(config: SiteConfig, docs: Vec<SourceDoc>) -> Result<Self, SiteError> {
        let _ = (config, docs);
        todo!("Phase 2: the gatekeeper")
    }

    /// The site-wide settings this content was built against.
    #[must_use]
    pub const fn config(&self) -> &SiteConfig {
        &self.config
    }

    /// Every published post, newest first.
    #[must_use]
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    /// Looks a post up by slug.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn post(&self, slug: &Slug) -> Option<&Post> {
        let _ = slug;
        todo!("Phase 2: post lookup by slug")
    }

    /// Every tag with at least one published post.
    #[must_use]
    pub fn tags(&self) -> &[TagGroup] {
        &self.tags
    }

    /// Every year with at least one published post, newest first.
    #[must_use]
    pub fn years(&self) -> &[YearGroup] {
        &self.years
    }

    /// Resolves a group's slugs back to posts, skipping any that do not
    /// resolve — which the gatekeeper guarantees cannot happen.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn posts_of(&self, slugs: &[Slug]) -> Vec<&Post> {
        let _ = slugs;
        todo!("Phase 2: resolve slugs to posts")
    }

    /// Every page this content produces.
    ///
    /// The single source of truth for "what pages exist": the renderer iterates
    /// it to decide what to write, and the gatekeeper uses it to decide whether
    /// a link is broken. Two consumers, one list, so they cannot disagree.
    ///
    /// TODO(Phase 2): implement — [`Route::ALWAYS`], then one
    /// [`Route::Post`] per post and one [`Route::Tag`] per tag group.
    #[must_use]
    pub fn routes(&self) -> Vec<Route> {
        todo!("Phase 2: enumerate every page")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;
    use crate::source::DocPath;

    fn doc(path: &str, text: &str) -> SourceDoc {
        SourceDoc::new(DocPath::parse(path).expect("valid path"), text.to_owned())
    }

    fn post(slug: &str, date: &str, tags: &str) -> SourceDoc {
        let text = format!(
            "+++\ntitle = \"标题 {slug}\"\ndate = \"{date}\"\ntags = [{tags}]\n+++\n\n正文。\n"
        );
        doc(&format!("posts/{date}-{slug}.md"), &text)
    }

    fn build(docs: Vec<SourceDoc>) -> Result<SiteContent, SiteError> {
        SiteContent::try_new(SiteConfig::default(), docs)
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn orders_posts_newest_first() {
        let content = build(vec![
            post("a", "2026-01-01", ""),
            post("c", "2026-03-01", ""),
            post("b", "2026-02-01", ""),
        ])
        .expect("valid");
        let slugs: Vec<&str> = content.posts().iter().map(|p| p.slug().as_str()).collect();
        assert_eq!(slugs, ["c", "b", "a"]);
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn breaks_same_day_ties_by_slug_so_the_order_is_total() {
        let content = build(vec![post("zebra", "2026-01-01", ""), post("apple", "2026-01-01", "")])
            .expect("valid");
        let slugs: Vec<&str> = content.posts().iter().map(|p| p.slug().as_str()).collect();
        assert_eq!(slugs, ["apple", "zebra"]);
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn the_input_order_does_not_affect_the_result() {
        let forward =
            build(vec![post("a", "2026-01-01", ""), post("b", "2026-02-01", "")]).expect("valid");
        let backward =
            build(vec![post("b", "2026-02-01", ""), post("a", "2026-01-01", "")]).expect("valid");
        let names = |c: &SiteContent| -> Vec<String> {
            c.posts().iter().map(|p| p.slug().as_str().to_owned()).collect()
        };
        assert_eq!(names(&forward), names(&backward));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn duplicate_slugs_name_both_files() {
        let a = doc("posts/2026-01-01-same.md", "+++\ntitle = \"a\"\ndate = \"2026-01-01\"\n+++\n");
        let b = doc("posts/2026-02-01-same.md", "+++\ntitle = \"b\"\ndate = \"2026-02-01\"\n+++\n");
        let error = build(vec![a, b]).expect_err("duplicate slug");
        match error {
            SiteError::DuplicateSlug { slug, first, second } => {
                assert_eq!(slug.as_str(), "same");
                assert_ne!(first, second, "both files must be named");
            }
            other => panic!("expected DuplicateSlug, got {other:?}"),
        }
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn drafts_are_dropped_after_validation() {
        let published = post("published", "2026-01-01", "");
        let draft = doc(
            "posts/2026-02-01-draft.md",
            "+++\ntitle = \"草稿\"\ndate = \"2026-02-01\"\ndraft = true\n+++\n",
        );
        let content = build(vec![published, draft]).expect("valid");
        assert_eq!(content.posts().len(), 1);
        assert_eq!(content.posts().first().map(|p| p.slug().as_str()), Some("published"));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn a_site_with_nothing_to_publish_is_an_error() {
        assert!(matches!(build(Vec::new()), Err(SiteError::EmptySite)));

        let only_drafts =
            doc("posts/a.md", "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\ndraft = true\n+++\n");
        assert!(matches!(build(vec![only_drafts]), Err(SiteError::EmptySite)));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn non_posts_are_ignored_rather_than_rejected() {
        let docs = vec![
            post("real", "2026-01-01", ""),
            doc("README.md", "不是文章，只是说明。\n"),
            doc("site.toml", "title = \"x\"\n"),
        ];
        assert_eq!(build(docs).expect("valid").posts().len(), 1);
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn tags_are_ordered_by_popularity_then_alphabetically() {
        let docs = vec![
            post("a", "2026-01-01", "\"rust\", \"zeta\""),
            post("b", "2026-01-02", "\"rust\", \"alpha\""),
            post("c", "2026-01-03", "\"rust\""),
        ];
        let content = build(docs).expect("valid");
        let tags: Vec<&str> = content.tags().iter().map(|g| g.tag().slug().as_str()).collect();
        assert_eq!(tags, ["rust", "alpha", "zeta"]);
        assert_eq!(content.tags().first().map(TagGroup::len), Some(3));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn years_are_grouped_newest_first() {
        let docs = vec![
            post("a", "2024-05-01", ""),
            post("b", "2026-01-01", ""),
            post("c", "2026-06-01", ""),
        ];
        let content = build(docs).expect("valid");
        let years: Vec<u16> = content.years().iter().map(YearGroup::year).collect();
        assert_eq!(years, [2026, 2024]);
        assert_eq!(content.years().first().map(YearGroup::len), Some(2));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn a_link_to_a_real_post_is_accepted() {
        let target = post("target", "2026-01-01", "");
        let linker = doc(
            "posts/2026-02-01-linker.md",
            "+++\ntitle = \"x\"\ndate = \"2026-02-01\"\n+++\n见 [那篇](/posts/target/)。\n",
        );
        assert!(build(vec![target, linker]).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn a_link_to_a_post_that_does_not_exist_fails_the_build() {
        let linker = doc(
            "posts/2026-02-01-linker.md",
            "+++\ntitle = \"x\"\ndate = \"2026-02-01\"\n+++\n见 [那篇](/posts/typo/)。\n",
        );
        let error = build(vec![post("real", "2026-01-01", ""), linker]).expect_err("broken link");
        match error {
            SiteError::BrokenInternalLink { path, target } => {
                assert_eq!(path.as_str(), "posts/2026-02-01-linker.md");
                assert_eq!(target, "/posts/typo/");
            }
            other => panic!("expected BrokenInternalLink, got {other:?}"),
        }
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn a_link_to_a_draft_fails_the_build() {
        // The page will not be produced, so the link is broken — even though
        // the file exists on disk.
        let draft = doc(
            "posts/2026-01-01-hidden.md",
            "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\ndraft = true\n+++\n",
        );
        let linker = doc(
            "posts/2026-02-01-linker.md",
            "+++\ntitle = \"y\"\ndate = \"2026-02-01\"\n+++\n见 [草稿](/posts/hidden/)。\n",
        );
        assert!(matches!(
            build(vec![draft, linker, post("real", "2026-03-01", "")]),
            Err(SiteError::BrokenInternalLink { .. })
        ));
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn external_and_anchor_links_are_left_alone() {
        let linker = doc(
            "posts/2026-02-01-linker.md",
            "+++\ntitle = \"x\"\ndate = \"2026-02-01\"\n+++\n\
             [外站](https://example.com) [邮件](mailto:a@example.com) [锚点](#section) [相对](other/)\n",
        );
        assert!(build(vec![linker]).is_ok(), "only root-relative links are checked");
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::try_new"]
    fn links_to_the_sites_own_index_pages_are_accepted() {
        let linker = doc(
            "posts/2026-02-01-linker.md",
            "+++\ntitle = \"x\"\ndate = \"2026-02-01\"\ntags = [\"随笔\"]\n+++\n\
             [首页](/) [标签](/tags/) [随笔](/tags/随笔/) [归档](/archive/)\n",
        );
        assert!(build(vec![linker]).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::routes"]
    fn routes_cover_every_page_the_site_produces() {
        let content = build(vec![post("a", "2026-01-01", "\"随笔\"")]).expect("valid");
        let routes = content.routes();
        assert!(routes.contains(&Route::Home));
        assert!(routes.contains(&Route::Tags));
        assert!(routes.contains(&Route::Archive));
        assert!(routes.contains(&Route::NotFound));
        assert_eq!(routes.iter().filter(|r| matches!(r, Route::Post(_))).count(), 1);
        assert_eq!(routes.iter().filter(|r| matches!(r, Route::Tag(_))).count(), 1);
    }

    #[test]
    #[ignore = "Phase 2: implement SiteContent::post"]
    fn posts_can_be_looked_up_by_slug() {
        let content = build(vec![post("findme", "2026-01-01", "")]).expect("valid");
        let slug = Slug::parse("findme").expect("valid");
        assert_eq!(content.post(&slug).map(Post::title), Some("标题 findme"));
        assert!(content.post(&Slug::parse("missing").expect("valid")).is_none());
    }
}
