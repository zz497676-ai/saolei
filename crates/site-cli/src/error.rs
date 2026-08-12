//! Errors that only exist once there is a filesystem.
//!
//! [`nexus_site::SiteError`] covers everything an author can get wrong inside a
//! document. This covers everything they can get wrong outside one: a directory
//! that is not there, a port already in use, a `--out` pointed somewhere
//! alarming.
//!
//! `io::Error` does not say which file it was about, so every variant that
//! wraps one carries the path itself. "Permission denied" is not a diagnosis;
//! "dist/posts/hello/index.html: permission denied" is.

use std::io;
use std::path::PathBuf;

use nexus_site::SiteError;
use thiserror::Error;

use crate::cli::UsageError;

/// Anything that can stop the CLI.
#[derive(Debug, Error)]
pub enum CliError {
    /// The command line did not parse.
    #[error(transparent)]
    Usage(#[from] UsageError),

    /// The content did not validate. This is the common one.
    #[error(transparent)]
    Site(#[from] SiteError),

    /// A file or directory operation failed.
    #[error("{path}: {source}")]
    Io {
        /// What was being touched.
        path: PathBuf,
        /// Why it failed.
        source: io::Error,
    },

    /// `--content` points at nothing.
    #[error("内容目录 {0} 不存在。用 --content 指定，或者先建一个")]
    MissingContentDir(PathBuf),

    /// `--out` points at a non-empty directory that this tool did not create.
    ///
    /// `build` empties its output directory, and emptying whatever a mistyped
    /// `--out` happened to point at is not a recoverable mistake. Every build
    /// this tool produces contains `.nojekyll`, so its absence in a non-empty
    /// directory means the directory is someone else's.
    #[error("拒绝清空 {0}：它非空，且不像本工具的输出目录（没有 .nojekyll）")]
    UnsafeOutputDir(PathBuf),

    /// The preview server could not take the address.
    #[error("无法监听 {addr}：{source}")]
    Bind {
        /// The address that was asked for.
        addr: String,
        /// Why it was refused.
        source: io::Error,
    },
}

impl CliError {
    /// Helper for the many call sites that have a path and an [`io::Error`].
    #[must_use]
    pub fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io { path: path.into(), source }
    }

    /// The process exit code this error should produce.
    ///
    /// `2` for a misuse of the command line, `1` for everything else — the
    /// convention most shells and CI systems already assume.
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Usage(_) => 2,
            _ => 1,
        }
    }
}
