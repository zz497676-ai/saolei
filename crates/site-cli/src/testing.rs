//! A disposable directory, for the tests that genuinely need a filesystem.
//!
//! Fully implemented in Phase 1: this is scaffolding, not product logic, and the
//! work list cannot be worked through if the harness the tests run on is also a
//! `todo!()`.
//!
//! It exists because most of this workspace's tests do not need it — `nexus-site`
//! is pure and `cli::parse_from` is a function over an iterator — but `load`,
//! `build` and the output-directory guard are *about* the filesystem, and
//! testing them against a mock would be testing the mock.
//!
//! Thirty lines instead of a `tempfile` dependency, because the requirement is
//! "a directory that goes away afterwards" and not much else.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// Distinguishes scratch directories created within one process, so tests
/// running in parallel on the same label cannot collide.
static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temporary directory that deletes itself.
#[derive(Debug)]
pub struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// Creates an empty directory under the system temp directory.
    ///
    /// # Panics
    ///
    /// If the directory cannot be created. This is test support — there is
    /// nothing useful to do with the error, and a panic points at the right
    /// line.
    #[must_use]
    pub fn new(label: &str) -> Self {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir()
            .join("nexus-site-tests")
            .join(format!("{label}-{}-{unique}", std::process::id()));

        // A leftover from a previous run with the same pid would poison the test.
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("could not create a scratch directory");

        Self { path }
    }

    /// The directory itself.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes a file, creating parent directories as needed.
    ///
    /// # Panics
    ///
    /// If the file cannot be written.
    pub fn write(&self, relative: &str, contents: &str) {
        let target = self.path.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("could not create a parent directory");
        }
        fs::write(&target, contents).expect("could not write a scratch file");
    }

    /// Reads a file back, or `None` if it is not there.
    #[must_use]
    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.path.join(relative)).ok()
    }

    /// Whether a path exists inside the scratch directory.
    #[must_use]
    pub fn exists(&self, relative: &str) -> bool {
        self.path.join(relative).exists()
    }
}

impl Drop for Scratch {
    /// Best effort. A leaked directory under `/tmp` is not worth panicking
    /// during unwinding over — and panicking in `drop` during a failing test
    /// would replace the real failure with this one.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scratch_directory_exists_and_then_does_not() {
        let path = {
            let scratch = Scratch::new("self-test");
            scratch.write("nested/file.txt", "hello");
            assert_eq!(scratch.read("nested/file.txt").as_deref(), Some("hello"));
            assert!(scratch.exists("nested"));
            assert!(!scratch.exists("nope"));
            scratch.path().to_owned()
        };
        assert!(!path.exists(), "the directory must be gone once dropped");
    }

    #[test]
    fn two_scratch_directories_with_one_label_do_not_collide() {
        let a = Scratch::new("collision");
        let b = Scratch::new("collision");
        assert_ne!(a.path(), b.path());
    }
}
