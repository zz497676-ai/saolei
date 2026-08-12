//! # nexus-site-cli
//!
//! The I/O half of the personal site: it reads `content/`, hands owned values to
//! [`nexus_site`], and writes what comes back to `dist/` — or serves it.
//!
//! ## What lives where
//!
//! Every filesystem call, every socket and the only `async` runtime in this
//! product are in this crate. [`nexus_site`] never opens a file, which is what
//! makes the build reproducible and lets its tests run from literals.
//!
//! `async` starts here and ends here: it exists for [`serve`], and nothing
//! below this crate is aware of it.
//!
//! ## The three subcommands
//!
//! | | |
//! |---|---|
//! | `build` | render into `--out`. What CI deploys. |
//! | `serve` | preview on `--addr`, rebuilding per request. What writing feels like. |
//! | `check` | validate and write nothing. What CI runs on every push. |

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

pub mod build;
pub mod cli;
pub mod error;
pub mod load;
pub mod serve;

#[doc(hidden)]
pub mod testing;

pub use cli::{parse_from, Cli, Command, Outcome, UsageError, USAGE};
pub use error::CliError;
pub use load::Loaded;

/// The version reported by `--version`, taken from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
