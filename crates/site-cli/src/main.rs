//! The `nexus-site` binary.
//!
//! Everything here is dispatch and reporting. Unlike `nexus-mcp`, stdout is not
//! a transport — it is a terminal — so printing to it is fine. Set `NEXUS_LOG`
//! to change the log filter (default `info`).

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use std::process::ExitCode;

use nexus_site_cli::cli::{self, Cli, Outcome};
use nexus_site_cli::{CliError, USAGE, VERSION};
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("NEXUS_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Skip the program name; `parse_from` takes only the arguments, so that
    // tests can pass exactly what they mean.
    let args: Vec<String> = std::env::args().skip(1).collect();

    match cli::parse_from(&args) {
        Ok(Outcome::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Outcome::Version) => {
            println!("nexus-site {VERSION}");
            ExitCode::SUCCESS
        }
        Ok(Outcome::Run(cli)) => match dispatch(&cli) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => report(&error),
        },
        Err(error) => {
            eprint!("{USAGE}");
            report(&CliError::from(error))
        }
    }
}

/// Runs the chosen subcommand.
///
/// `serve` needs an async runtime and the other two do not, so the runtime is
/// built inside that arm rather than by putting `#[tokio::main]` on `main`. A
/// `build` in CI should not pay for a thread pool it never touches.
///
/// TODO(Phase 2): implement — match on `cli.command` and call
/// `nexus_site_cli::build::run`, `nexus_site_cli::build::check`, or
/// `nexus_site_cli::serve::run` on a `tokio::runtime::Runtime`. Each arm prints
/// its own summary line.
fn dispatch(cli: &Cli) -> Result<(), CliError> {
    let _ = cli;
    todo!("Phase 2: subcommand dispatch")
}

/// Prints an error and turns it into an exit status.
fn report(error: &CliError) -> ExitCode {
    tracing::error!("{error}");
    ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(1))
}
