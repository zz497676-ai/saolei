//! # nexus-site
//!
//! A static site generator for one personal blog: a directory of Markdown in, a
//! tree of self-contained HTML out. It shares a workspace with NEXUS-SWEEPER and
//! with the self-assessment product, but not a type system — this crate depends
//! on neither, and is not intended to.
//!
//! ## The one idea worth knowing
//!
//! **Rust guarantees the structure; the author guarantees the content.**
//!
//! That is this product's version of the split the other two make. The sweeper
//! says Rust does the mathematics and the language model does the narration; the
//! assessment says Rust computes the vector and a hand-written corpus supplies
//! the prose. Here, everything that can be checked — dates, slugs, link targets,
//! ordering, escaping, the deployment prefix — is a type or a test, and
//! everything that cannot be is Markdown that the author owns and could walk
//! away with.
//!
//! ## The four iron laws
//!
//! Each one has a test behind it in `tests/constitution.rs`. A rule that only
//! lives in a document drifts; a rule with a failing test does not.
//!
//! 1. **Deployment costs nothing.** The product is static files. The one place
//!    free hosting leaks into the design is [`BasePath`] — a GitHub Pages project
//!    site is served from `/<repo>/`, and a root-relative link written without
//!    that prefix breaks every page at once. So it is a type, and [`Route`] is
//!    the only thing allowed to produce a link.
//! 2. **Every page is self-contained.** No CDN, no web font, no analytics
//!    script. The stylesheet and the favicon are inlined; a page in `dist/`
//!    opens from a local disk with no server.
//! 3. **The build is pure computation and byte-reproducible.** No clock, no
//!    randomness, no network, no hash iteration order. Which is also why the
//!    preview server rebuilds the whole site per request instead of watching
//!    files — at this size it is cheaper than the dependency.
//! 4. **The content can be taken elsewhere.** `content/` is Markdown with a
//!    small metadata header. Delete this crate and the writing is untouched.
//!
//! ## The gatekeeper
//!
//! [`SiteContent::try_new`] is the only way to build a publishable site, and it
//! rejects duplicate slugs, malformed dates, missing fields and links that point
//! at pages the build will not produce — naming the file, and the line where a
//! line exists. Everything downstream can then stop being defensive, which is
//! how this crate manages to have no panicking paths at all.
//!
//! Same inversion as `nexus_assess::AnswerSheet::try_new` and
//! `nexus_core::MineLayout::validate_against`.
//!
//! ## Quick tour
//!
//! ```no_run
//! use nexus_site::{DefaultRenderer, DocPath, Renderer, SiteConfig, SiteContent, SourceDoc};
//!
//! let doc = SourceDoc::new(
//!     DocPath::parse("posts/2026-08-12-hello.md")?,
//!     "+++\ntitle = \"你好\"\ndate = \"2026-08-12\"\n+++\n\n正文。\n".to_owned(),
//! );
//!
//! let content = SiteContent::try_new(SiteConfig::default(), vec![doc])?;
//! let site = DefaultRenderer::new().render(&content)?;
//!
//! assert!(site.get("posts/hello/index.html").is_some());
//! # Ok::<(), nexus_site::SiteError>(())
//! ```

// The same rule the assessment crates opted into, and for the same reason: a
// build tool that panics on a typo in someone's front matter is a bad build
// tool. `unsafe_code` is already forbidden workspace-wide (see the root
// `Cargo.toml`), but the ban on panicking is not — those lints live in clippy's
// `restriction` group and are off by default. Scoped to this crate; the older
// sweeper crates' test scaffolding uses `unwrap` freely.
//
// `todo!()` is deliberately still allowed: Phase 1 is a skeleton, and
// `clippy::todo` is what would flag it. Turn that on once the work list is
// empty.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

pub mod config;
pub mod content;
pub mod date;
pub mod error;
pub mod frontmatter;
pub mod html;
pub mod markdown;
pub mod post;
pub mod render;
pub mod route;
pub mod slug;
pub mod source;
pub mod theme;

pub use config::{BasePath, SiteConfig};
pub use content::{SiteContent, TagGroup, YearGroup};
pub use date::Date;
pub use error::SiteError;
pub use frontmatter::{Table, Value};
pub use post::{FrontMatter, Post};
pub use render::{DefaultRenderer, RenderedSite, Renderer};
pub use route::{OutputPath, Route};
pub use slug::{Slug, Tag};
pub use source::{DocPath, SourceDoc, CONFIG_FILE, POSTS_DIR};
