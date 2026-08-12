//! Reading `content/` off the disk.
//!
//! The only module that walks a directory. It produces owned values and hands
//! them to `nexus-site`, which is what keeps the pure layer pure.
//!
//! Traversal order is sorted, not whatever the filesystem returns. `read_dir`
//! order differs between ext4, APFS and a CI runner's overlayfs, and iron law 3
//! says the build does not depend on which machine ran it. The gatekeeper sorts
//! its output anyway, so this is belt and braces — but it is the cheap half of
//! the pair, and it makes the error *order* deterministic too, which the
//! gatekeeper cannot do on its own.

use std::path::{Path, PathBuf};

use nexus_site::{SiteConfig, SourceDoc};

use crate::error::CliError;

/// Everything read out of a content directory.
#[derive(Debug)]
pub struct Loaded {
    /// Parsed from `site.toml`, or the default when there is no such file.
    pub config: SiteConfig,
    /// Every Markdown document found, in path order.
    pub docs: Vec<SourceDoc>,
}

/// Reads a content directory.
///
/// Skips dotfiles and dot-directories — `.git`, `.obsidian`, `.DS_Store` — and
/// anything that is not Markdown, apart from `site.toml`. Files that are not
/// valid UTF-8 are an error rather than a skip: silently ignoring a post
/// because of an encoding problem is exactly the kind of quiet failure this
/// project is built to avoid.
///
/// # Errors
///
/// [`CliError::MissingContentDir`] when the directory is not there,
/// [`CliError::Io`] for anything the filesystem refuses, and
/// [`CliError::Site`] when a path or `site.toml` does not validate.
///
/// TODO(Phase 2): implement — walk depth-first, sorting each directory's
/// entries by file name before descending.
pub fn load(content_dir: &Path) -> Result<Loaded, CliError> {
    let _ = content_dir;
    todo!("Phase 2: read content/ into owned values")
}

/// Collects every readable file under `dir`, relative to `root`, in sorted order.
///
/// Split out from [`load`] so the traversal can be tested without the parsing.
///
/// # Errors
///
/// [`CliError::Io`] for anything the filesystem refuses.
///
/// TODO(Phase 2): implement.
pub fn walk(root: &Path, dir: &Path) -> Result<Vec<PathBuf>, CliError> {
    let _ = (root, dir);
    todo!("Phase 2: sorted recursive walk")
}

/// Whether a directory entry should be skipped entirely.
///
/// TODO(Phase 2): implement — anything whose file name starts with a dot.
#[must_use]
pub fn is_hidden(path: &Path) -> bool {
    let _ = path;
    todo!("Phase 2: dotfile check")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement load::is_hidden"]
    fn dotfiles_and_dot_directories_are_skipped() {
        assert!(is_hidden(Path::new(".git")));
        assert!(is_hidden(Path::new("content/.DS_Store")));
        assert!(is_hidden(Path::new("content/.obsidian")));
        assert!(!is_hidden(Path::new("content/posts")));
        assert!(!is_hidden(Path::new("content/posts/a.md")));
    }

    #[test]
    #[ignore = "Phase 2: implement load::load"]
    fn a_missing_content_directory_says_so_plainly() {
        let error = load(Path::new("definitely/not/here")).expect_err("no such directory");
        assert!(matches!(error, CliError::MissingContentDir(_)), "{error:?}");
    }
}
