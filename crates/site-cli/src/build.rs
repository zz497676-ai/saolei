//! Writing `dist/`.
//!
//! The whole site is rendered into memory first and only then written out, so a
//! build that fails leaves the previous one intact rather than half-replaced.

use std::path::Path;

use nexus_site::RenderedSite;

use crate::cli::Cli;
use crate::error::CliError;

/// What a finished build did, for the summary line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// How many posts were published.
    pub posts: usize,
    /// How many posts were held back as drafts.
    pub drafts: usize,
    /// How many files were written.
    pub files: usize,
    /// How many bytes were written.
    pub bytes: usize,
}

/// Loads, validates, renders and writes.
///
/// # Errors
///
/// Anything from loading, validating or writing.
///
/// TODO(Phase 2): implement — [`crate::load::load`], apply `--base-path`,
/// `SiteContent::try_new`, `DefaultRenderer::render`, then [`write_site`].
pub fn run(cli: &Cli) -> Result<Report, CliError> {
    let _ = cli;
    todo!("Phase 2: the build command")
}

/// Loads and validates without writing anything. The `check` subcommand.
///
/// # Errors
///
/// Anything from loading or validating.
///
/// TODO(Phase 2): implement — the same as [`run`], minus the write.
pub fn check(cli: &Cli) -> Result<Report, CliError> {
    let _ = cli;
    todo!("Phase 2: the check command")
}

/// Writes a rendered site to a directory, replacing whatever was there.
///
/// # Errors
///
/// [`CliError::UnsafeOutputDir`] when the target is non-empty and was not
/// produced by this tool, and [`CliError::Io`] for anything the filesystem
/// refuses.
///
/// TODO(Phase 2): implement — [`ensure_safe_to_clear`], remove the directory,
/// then create parents and write each file.
pub fn write_site(site: &RenderedSite, out: &Path) -> Result<(), CliError> {
    let _ = (site, out);
    todo!("Phase 2: write dist/")
}

/// Refuses to empty a directory this tool did not create.
///
/// A missing directory is fine, and so is an empty one. A non-empty one has to
/// contain `.nojekyll`, which every build emits — that marker is what tells a
/// previous `dist/` apart from a mistyped `--out ~/Documents`.
///
/// # Errors
///
/// [`CliError::UnsafeOutputDir`] when the directory fails that test, and
/// [`CliError::Io`] when it cannot be inspected.
///
/// TODO(Phase 2): implement.
pub fn ensure_safe_to_clear(out: &Path) -> Result<(), CliError> {
    let _ = out;
    todo!("Phase 2: output directory guard")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;
    use crate::testing::Scratch;

    #[test]
    #[ignore = "Phase 2: implement build::ensure_safe_to_clear"]
    fn a_missing_or_empty_directory_is_fine() {
        let scratch = Scratch::new("guard-empty");
        assert!(ensure_safe_to_clear(&scratch.path().join("not-created-yet")).is_ok());
        assert!(ensure_safe_to_clear(scratch.path()).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement build::ensure_safe_to_clear"]
    fn a_previous_build_is_fine_because_it_carries_the_marker() {
        let scratch = Scratch::new("guard-marker");
        scratch.write(".nojekyll", "");
        scratch.write("index.html", "<!doctype html>");
        assert!(ensure_safe_to_clear(scratch.path()).is_ok());
    }

    #[test]
    #[ignore = "Phase 2: implement build::ensure_safe_to_clear"]
    fn someone_elses_directory_is_refused() {
        // The mistyped `--out ~/Documents` case. This is the one error in the
        // whole product whose absence would be unrecoverable.
        let scratch = Scratch::new("guard-foreign");
        scratch.write("thesis.docx", "important");
        let error = ensure_safe_to_clear(scratch.path()).expect_err("not ours");
        assert!(matches!(error, CliError::UnsafeOutputDir(_)), "{error:?}");
    }
}
