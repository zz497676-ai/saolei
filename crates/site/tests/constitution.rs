//! The constitution, as tests that can fail.
//!
//! ARCH.md section 7 states four iron laws. A law that only lives in a document
//! drifts; a law with a test behind it does not. Each test here is one clause:
//!
//! | Clause | Test |
//! |---|---|
//! | 零成本部署 · 静态产物 | [`the_product_is_a_tree_of_static_files`] |
//! | 零成本部署 · 免费托管前缀 | [`every_internal_link_carries_the_deployment_prefix`] |
//! | 页面自包含 | [`every_page_is_self_contained`] |
//! | 构建可复现 | [`the_build_is_byte_reproducible`] |
//! | 构建预算 | [`a_fifty_post_corpus_builds_well_inside_the_budget`] |
//! | 内容能带走 | [`the_parser_never_rewrites_the_source`] |
//!
//! Plus the properties everything else rests on: no broken internal links, no
//! drafts in the output, escaping that holds, and a gatekeeper that names the
//! file it is complaining about instead of panicking.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::time::Instant;

use nexus_site::{
    BasePath, DefaultRenderer, DocPath, RenderedSite, Renderer, SiteConfig, SiteContent, SiteError,
    SourceDoc,
};

/// The whole site must render in well under this, per ARCH.md section 7.
///
/// It is a budget rather than a benchmark: `serve` rebuilds everything on every
/// request, and that design only holds if a rebuild is imperceptible. Generous
/// by an order of magnitude so a loaded CI runner does not produce noise.
const BUILD_BUDGET_MILLIS: u128 = 100;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn doc(path: &str, text: &str) -> SourceDoc {
    SourceDoc::new(DocPath::parse(path).expect("valid path"), text.to_owned())
}

fn post(slug: &str, date: &str, tags: &str, body: &str) -> SourceDoc {
    doc(
        &format!("posts/{date}-{slug}.md"),
        &format!(
            "+++\ntitle = \"标题 {slug}\"\ndate = \"{date}\"\ntags = [{tags}]\n+++\n\n{body}\n"
        ),
    )
}

/// A small but structurally complete site: several posts, shared tags, more
/// than one year, and a cross-post link.
fn corpus() -> Vec<SourceDoc> {
    vec![
        post("first", "2025-03-04", "\"随笔\"", "第一篇。"),
        post("second", "2026-01-15", "\"随笔\", \"Rust\"", "第二篇，见 [第一篇](/posts/first/)。"),
        post("third", "2026-08-12", "\"Rust\"", "第三篇。\n\n```rust\nfn main() {}\n```"),
    ]
}

fn build_at(base: &str, docs: Vec<SourceDoc>) -> RenderedSite {
    let config =
        SiteConfig::default().with_base_path(BasePath::parse(base).expect("valid base path"));
    let content = SiteContent::try_new(config, docs).expect("the corpus is valid");
    DefaultRenderer::new().render(&content).expect("rendering cannot fail on valid content")
}

fn build() -> RenderedSite {
    build_at("/", corpus())
}

/// Every value of `attribute="…"` in a document.
///
/// A three-line scanner rather than an HTML parser: the input is this crate's
/// own output, so it is well-formed by construction, and a dev-dependency on a
/// parser to check a property of ten pages would be a poor trade.
fn attribute_values(html: &str, attribute: &str) -> Vec<String> {
    let needle = format!("{attribute}=\"");
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(&needle) {
        rest = &rest[start + needle.len()..];
        match rest.find('"') {
            Some(end) => {
                found.push(rest[..end].to_owned());
                rest = &rest[end..];
            }
            None => break,
        }
    }
    found
}

/// Every `href` and `src` in the built site, paired with the page it was on.
fn all_references(site: &RenderedSite) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (path, bytes) in site.html_pages() {
        let html = String::from_utf8(bytes.to_vec()).expect("pages are UTF-8");
        for attribute in ["href", "src"] {
            for value in attribute_values(&html, attribute) {
                found.push((path.as_str().to_owned(), value));
            }
        }
    }
    found
}

// ---------------------------------------------------------------------------
// Iron law 1: deployment costs nothing
// ---------------------------------------------------------------------------

/// The product is files. Nothing in it needs a process to be running.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_product_is_a_tree_of_static_files() {
    let site = build();
    assert!(!site.is_empty(), "a build produces something");

    for (path, _) in site.iter() {
        assert!(!path.as_str().starts_with('/'), "{path} is absolute");
        assert!(!path.as_str().contains(".."), "{path} escapes the output directory");
    }

    // The pages a static host needs by name, whatever else exists.
    for required in ["index.html", "404.html", ".nojekyll"] {
        assert!(site.get(required).is_some(), "a static host expects {required}");
    }
}

/// A GitHub Pages project site is served from `/<repo>/`. A root-relative link
/// written without that prefix resolves one directory too high, and takes the
/// whole site down at once — so this is the law with the most leverage.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn every_internal_link_carries_the_deployment_prefix() {
    let site = build_at("/saolei/", corpus());

    for (page, reference) in all_references(&site) {
        if !reference.starts_with('/') {
            continue; // external, anchor, relative, or a data: URI
        }
        assert!(
            reference.starts_with("/saolei/"),
            "{page} links to {reference}, which is one directory too high"
        );
    }
}

/// The same site at the domain root must not acquire a stray prefix either.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_prefix_disappears_entirely_at_the_domain_root() {
    let site = build();
    for (page, reference) in all_references(&site) {
        assert!(!reference.starts_with("//"), "{page} emitted a protocol-relative {reference}");
    }
    assert!(site.get("index.html").is_some());
}

// ---------------------------------------------------------------------------
// Iron law 2: every page is self-contained
// ---------------------------------------------------------------------------

/// No CDN, no web font, no analytics, no third party of any kind.
///
/// Partly this is iron law 1 again — a free third party is free until it is
/// not, and every one of them eventually rate-limits, moves or disappears. The
/// rest is that a page in `dist/` should open from a local disk with no server
/// and no network, which is what makes the content genuinely portable.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn every_page_is_self_contained() {
    let site = build();
    assert!(site.html_pages().count() > 0, "there are pages to check");

    for (path, bytes) in site.html_pages() {
        let html = String::from_utf8(bytes.to_vec()).expect("pages are UTF-8");
        for forbidden in [
            "href=\"http",
            "src=\"http",
            "href=\"//",
            "src=\"//",
            "@import",
            "<script src",
            "url(http",
        ] {
            assert!(!html.contains(forbidden), "{path} reaches off-site: {forbidden}");
        }
    }
}

/// The stylesheet and the favicon arrive with the document, not after it.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn every_page_carries_its_own_presentation() {
    let site = build();
    for (path, bytes) in site.html_pages() {
        let html = String::from_utf8(bytes.to_vec()).expect("pages are UTF-8");
        assert!(html.contains("<style>"), "{path} has no inlined stylesheet");
        assert!(html.contains("data:image/svg+xml;base64,"), "{path} has no inlined favicon");
    }
}

// ---------------------------------------------------------------------------
// Iron law 3: the build is pure computation
// ---------------------------------------------------------------------------

/// No clock, no randomness, no hash iteration order, no network.
///
/// This is what makes `dist/` diffable, makes a deployment reviewable, and lets
/// the preview server rebuild per request without anyone noticing.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_build_is_byte_reproducible() {
    assert_eq!(build(), build(), "two builds of one corpus must be identical");
}

/// Shuffling the input must not shuffle the output. `read_dir` order differs
/// between filesystems, so this is the property that keeps CI and a laptop
/// agreeing.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_order_documents_arrive_in_does_not_matter() {
    let forward = corpus();
    let mut backward = corpus();
    backward.reverse();
    assert_eq!(build_at("/", forward), build_at("/", backward));
}

/// `serve` rebuilds everything per request, which is only a reasonable design
/// if a rebuild is imperceptible. This is the measurement that keeps it honest.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn a_fifty_post_corpus_builds_well_inside_the_budget() {
    let body = "这是一段用来撑长度的正文。".repeat(60);
    let docs: Vec<SourceDoc> = (0..50)
        .map(|index| {
            let day = index % 28 + 1;
            let month = index % 12 + 1;
            post(
                &format!("post-{index}"),
                &format!("2026-{month:02}-{day:02}"),
                "\"随笔\", \"Rust\"",
                &body,
            )
        })
        .collect();

    let config = SiteConfig::default();
    let started = Instant::now();
    let content = SiteContent::try_new(config, docs).expect("valid");
    let site = DefaultRenderer::new().render(&content).expect("valid");
    let elapsed = started.elapsed().as_millis();

    assert_eq!(content.posts().len(), 50);
    assert!(!site.is_empty());
    assert!(elapsed < BUILD_BUDGET_MILLIS, "a 50-post build took {elapsed}ms");
}

// ---------------------------------------------------------------------------
// Iron law 4: the content can be taken elsewhere
// ---------------------------------------------------------------------------

/// `content/` outlives this tool. Parsing must be a read.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_parser_never_rewrites_the_source() {
    let docs = corpus();
    let before: Vec<String> = docs.iter().map(|d| d.text().to_owned()).collect();

    let content = SiteContent::try_new(SiteConfig::default(), docs.clone()).expect("valid");
    let _ = DefaultRenderer::new().render(&content).expect("valid");

    let after: Vec<String> = docs.iter().map(|d| d.text().to_owned()).collect();
    assert_eq!(before, after, "the source documents must come back unchanged");
}

/// Front matter is a handful of obvious keys, not a schema. Someone reading a
/// post in a plain text editor should be able to tell what it means.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn a_post_is_readable_without_this_tool() {
    let source = corpus();
    let first = source.first().expect("a post");
    let text = first.text();
    assert!(text.starts_with("+++"), "the metadata is at the top where a human looks");
    assert!(text.contains("title = "), "and it says what it is");
    assert!(text.contains("date = "));
}

// ---------------------------------------------------------------------------
// The gatekeeper
// ---------------------------------------------------------------------------

/// A build that fails must say which file to open. "Invalid input" would leave
/// the author bisecting their own blog.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn every_authoring_mistake_names_the_file_it_is_in() {
    let cases: [(&str, &str); 5] = [
        ("posts/2026-01-01-no-title.md", "+++\ndate = \"2026-01-01\"\n+++\n正文\n"),
        ("posts/2026-01-01-no-date.md", "+++\ntitle = \"x\"\n+++\n正文\n"),
        ("posts/2026-01-01-bad-date.md", "+++\ntitle = \"x\"\ndate = \"2026-1-1\"\n+++\n正文\n"),
        ("posts/2026-01-01-unclosed.md", "+++\ntitle = \"x\"\n\n正文\n"),
        (
            "posts/2026-01-01-broken-link.md",
            "+++\ntitle = \"x\"\ndate = \"2026-01-01\"\n+++\n[无处](/posts/nowhere/)\n",
        ),
    ];

    for (path, text) in cases {
        let error = SiteContent::try_new(SiteConfig::default(), vec![doc(path, text)])
            .expect_err("this document is broken");
        let message = error.to_string();
        let name = path.rsplit('/').next().expect("a file name");
        assert!(message.contains(name), "the error for {path} never names it: {message}");
    }
}

/// Broken links are found at build time, not by a reader.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn every_internal_link_resolves_to_a_real_page() {
    let site = build();

    for (page, reference) in all_references(&site) {
        if !reference.starts_with('/') {
            continue;
        }
        // `/posts/hello/` is written as `posts/hello/index.html`.
        let trimmed = reference.trim_start_matches('/');
        let candidate = if trimmed.is_empty() || trimmed.ends_with('/') {
            format!("{trimmed}index.html")
        } else {
            trimmed.to_owned()
        };

        assert!(
            site.get(&candidate).is_some(),
            "{page} links to {reference}, but nothing was written to {candidate}"
        );
    }
}

/// A draft exists on disk and must not exist in the output.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn drafts_never_reach_the_output() {
    let mut docs = corpus();
    docs.push(doc(
        "posts/2026-09-09-secret.md",
        "+++\ntitle = \"还没写完\"\ndate = \"2026-09-09\"\ndraft = true\n+++\n\n不该出现的正文。\n",
    ));

    let site = build_at("/", docs);
    assert!(site.get("posts/secret/index.html").is_none(), "a draft got its own page");

    for (path, bytes) in site.html_pages() {
        let html = String::from_utf8(bytes.to_vec()).expect("pages are UTF-8");
        assert!(!html.contains("还没写完"), "{path} mentions a draft");
        assert!(!html.contains("不该出现的正文"), "{path} leaked a draft's body");
    }
}

/// Titles, tags and summaries are text. They pass through the escaper before
/// they reach a page.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn author_supplied_text_cannot_become_markup() {
    let hostile = doc(
        "posts/2026-01-01-hostile.md",
        "+++\ntitle = \"<script>alert(1)</script>\"\ndate = \"2026-01-01\"\n\
         summary = \"a \\\" quote\"\n+++\n\n正文。\n",
    );

    let site = build_at("/", vec![hostile]);
    for (path, bytes) in site.html_pages() {
        let html = String::from_utf8(bytes.to_vec()).expect("pages are UTF-8");
        assert!(!html.contains("<script>alert"), "{path} executed a post title");
    }
}

/// Every error is a value. Nothing on this path unwinds.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn the_gatekeeper_rejects_rather_than_panics() {
    let nonsense = doc("posts/a.md", "+++\n这一行毫无意义\n+++\n");
    let result = SiteContent::try_new(SiteConfig::default(), vec![nonsense]);
    assert!(matches!(result, Err(SiteError::MalformedFrontMatter { .. })), "{result:?}");
}

/// An empty build would silently take the blog offline, so it is an error.
#[test]
#[ignore = "Phase 2: implement the pipeline"]
fn a_site_with_nothing_to_publish_refuses_to_build() {
    let result = SiteContent::try_new(SiteConfig::default(), Vec::new());
    assert!(matches!(result, Err(SiteError::EmptySite)), "{result:?}");
}

// ---------------------------------------------------------------------------
// Shape of the contract
// ---------------------------------------------------------------------------

/// The renderer stays object-safe and thread-safe, like `nexus_core::Engine` and
/// `nexus_assess::AssessmentEngine`. This is a compile-time assertion; it costs
/// nothing to run and fails loudly if someone adds a generic method or an
/// `async fn`.
#[test]
fn the_renderer_contract_stays_object_safe() {
    fn assert_usable(_: &(dyn Renderer + Send + Sync)) {}
    let renderer: Box<dyn Renderer> = Box::new(DefaultRenderer::new());
    assert_usable(renderer.as_ref());
}

/// A `BasePath` normalises on construction, so no caller has to remember which
/// spellings are equivalent.
#[test]
#[ignore = "Phase 2: implement BasePath::parse"]
fn the_deployment_prefix_has_exactly_one_normal_form() {
    let spellings = ["saolei", "/saolei", "saolei/", "/saolei/"];
    let normalised: Vec<String> = spellings
        .iter()
        .map(|raw| BasePath::parse(raw).expect("valid").as_str().to_owned())
        .collect();
    assert_eq!(normalised, vec!["/saolei/"; 4]);
}
