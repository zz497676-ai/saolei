//! The preview server.
//!
//! ## Why there is no file watcher
//!
//! Every request rebuilds the entire site from disk. That sounds wasteful and
//! is not: a personal blog is tens of documents, the parse is `pulldown-cmark`
//! over a few hundred kilobytes, and the whole thing lands in single-digit
//! milliseconds — the budget test in `crates/site/tests/constitution.rs` holds
//! fifty posts to 100ms.
//!
//! What it buys is the absence of an entire category of bug. There is no cache
//! to invalidate, no debounce window, no editor that writes through a temp file
//! and defeats the watcher, no stale page after a rename, and no `notify`
//! dependency with a different implementation on every platform. Save the file,
//! press reload, see the change.
//!
//! It also means the preview exercises the real build every single time, so a
//! mistake that would fail CI fails in front of the author instead.

use std::path::PathBuf;

use axum::Router;

use crate::cli::Cli;
use crate::error::CliError;

/// What the handlers need: where the content is, and what to override the base
/// path with.
///
/// Deliberately holds no rendered site. Caching one is the optimisation this
/// module exists to not need.
#[derive(Clone, Debug)]
pub struct PreviewState {
    /// The content directory to rebuild from on every request.
    pub content: PathBuf,
    /// `--base-path`, when given.
    pub base_path: Option<String>,
}

impl PreviewState {
    /// Builds state from a parsed command line.
    #[must_use]
    pub fn new(cli: &Cli) -> Self {
        Self { content: cli.content.clone(), base_path: cli.base_path.clone() }
    }
}

/// Builds the application without binding anything.
///
/// Returned unbound so tests can drive it through `tower::ServiceExt::oneshot` —
/// no port, no race, no sleep. The same shape `nexus_web::router` uses.
///
/// TODO(Phase 2): implement — one fallback handler is enough, since every
/// response is a lookup into a freshly rendered site.
pub fn router(state: PreviewState) -> Router {
    let _ = state;
    todo!("Phase 2: the preview router")
}

/// Binds and serves until Ctrl-C.
///
/// # Errors
///
/// [`CliError::Bind`] when the address is unavailable, and [`CliError::Io`] if
/// the server itself fails.
///
/// TODO(Phase 2): implement, mirroring `crates/web/src/main.rs` — bind a
/// `TcpListener`, `axum::serve`, graceful shutdown on Ctrl-C.
pub async fn run(cli: &Cli) -> Result<(), CliError> {
    let _ = cli;
    todo!("Phase 2: the serve command")
}

/// Maps a request path onto an output path.
///
/// `/` becomes `index.html` and `/posts/hello/` becomes
/// `posts/hello/index.html`, which is what a static host does and therefore
/// what the preview has to do to be a preview rather than an approximation.
/// Percent escapes are decoded first, so `/tags/%E9%9A%8F%E7%AC%94/` finds the
/// directory the build actually wrote.
///
/// Returns `None` for anything that escapes the site — a decoded `..` segment,
/// a backslash — rather than resolving it.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn output_path_for(request_path: &str) -> Option<String> {
    let _ = request_path;
    todo!("Phase 2: request path -> output path")
}

/// Decodes `%XX` escapes in a request path.
///
/// Rejects invalid escapes and any byte sequence that is not UTF-8, rather than
/// substituting replacement characters — a path that does not decode cleanly
/// does not name a file this build produced.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn percent_decode(raw: &str) -> Option<String> {
    let _ = raw;
    todo!("Phase 2: percent decoding")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement serve::output_path_for"]
    fn directory_urls_resolve_to_their_index() {
        assert_eq!(output_path_for("/").as_deref(), Some("index.html"));
        assert_eq!(output_path_for("/posts/hello/").as_deref(), Some("posts/hello/index.html"));
        assert_eq!(output_path_for("/tags/").as_deref(), Some("tags/index.html"));
    }

    #[test]
    #[ignore = "Phase 2: implement serve::output_path_for"]
    fn explicit_files_are_left_alone() {
        assert_eq!(output_path_for("/404.html").as_deref(), Some("404.html"));
        assert_eq!(output_path_for("/.nojekyll").as_deref(), Some(".nojekyll"));
    }

    #[test]
    #[ignore = "Phase 2: implement serve::output_path_for"]
    fn a_directory_url_without_its_trailing_slash_still_resolves() {
        // Browsers and hand-typed URLs both do this constantly.
        assert_eq!(output_path_for("/posts/hello").as_deref(), Some("posts/hello/index.html"));
    }

    #[test]
    #[ignore = "Phase 2: implement serve::output_path_for"]
    fn percent_escapes_find_the_directory_the_build_wrote() {
        assert_eq!(
            output_path_for("/tags/%E9%9A%8F%E7%AC%94/").as_deref(),
            Some("tags/随笔/index.html")
        );
    }

    #[test]
    #[ignore = "Phase 2: implement serve::output_path_for"]
    fn nothing_resolves_outside_the_site() {
        for path in ["/../secrets", "/posts/../../etc/passwd", "/%2e%2e/secrets", "/a\\b"] {
            assert_eq!(output_path_for(path), None, "should have refused {path:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement serve::percent_decode"]
    fn decoding_handles_utf8_and_rejects_the_rest() {
        assert_eq!(percent_decode("%E9%9A%8F%E7%AC%94").as_deref(), Some("随笔"));
        assert_eq!(percent_decode("plain").as_deref(), Some("plain"));
        assert_eq!(percent_decode("%zz"), None, "not hex");
        assert_eq!(percent_decode("%E9"), None, "truncated UTF-8");
        assert_eq!(percent_decode("%"), None, "truncated escape");
    }
}
