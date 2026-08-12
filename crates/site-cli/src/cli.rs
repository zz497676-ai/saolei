//! Argument parsing, as a pure function.
//!
//! [`parse_from`] takes an iterator and returns a value; it never reads the
//! environment, never prints and never exits. So the entire CLI surface is
//! unit-testable, which is the actual reason there is no argument-parsing
//! dependency here — `clap` would parse these four flags perfectly well, but it
//! would also add thirty-odd crates to a tree that currently has six.

use std::path::PathBuf;

use thiserror::Error;

/// The default content directory.
pub const DEFAULT_CONTENT: &str = "content";

/// The default output directory.
pub const DEFAULT_OUT: &str = "dist";

/// The default preview address.
///
/// Port 8788 rather than 8787, so a preview and the assessment page
/// (`nexus-web`) can run side by side.
pub const DEFAULT_ADDR: &str = "127.0.0.1:8788";

/// The help text. Fully written in Phase 1 — this is documentation, not logic.
pub const USAGE: &str = "\
nexus-site — 把 content/ 里的 Markdown 编译成一个静态博客

用法：
    nexus-site <命令> [选项]

命令：
    build     构建站点，写入输出目录
    serve     启动本地预览服务器（每次请求重新构建，改完刷新即见）
    check     只校验内容，不写任何文件。CI 用这个

选项：
    -c, --content <目录>    内容目录（默认：content）
    -o, --out <目录>        输出目录，仅 build 使用（默认：dist）
    -b, --base-path <前缀>  部署前缀，覆盖 site.toml。GitHub Pages 项目站点
                            需要 /<仓库名>/（默认：site.toml 的值，否则 /）
    -a, --addr <地址>       预览监听地址，仅 serve 使用（默认：127.0.0.1:8788）
    -h, --help              打印这段文字
    -V, --version           打印版本号

示例：
    nexus-site serve
    nexus-site build --base-path /saolei/
    nexus-site check
";

/// What the user asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Build into the output directory.
    Build,
    /// Serve a live preview.
    Serve,
    /// Validate only. Writes nothing.
    Check,
}

impl Command {
    /// Parses a subcommand name.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "build" => Some(Self::Build),
            "serve" => Some(Self::Serve),
            "check" => Some(Self::Check),
            _ => None,
        }
    }

    /// The name, for log lines.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Serve => "serve",
            Self::Check => "check",
        }
    }
}

/// A fully resolved invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cli {
    /// Which subcommand.
    pub command: Command,
    /// Where the Markdown lives.
    pub content: PathBuf,
    /// Where `build` writes.
    pub out: PathBuf,
    /// `--base-path`, when given. `None` means "whatever `site.toml` says".
    pub base_path: Option<String>,
    /// Where `serve` listens.
    pub addr: String,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            command: Command::Build,
            content: PathBuf::from(DEFAULT_CONTENT),
            out: PathBuf::from(DEFAULT_OUT),
            base_path: None,
            addr: DEFAULT_ADDR.to_owned(),
        }
    }
}

/// What [`parse_from`] decided.
///
/// `--help` and `--version` are outcomes rather than errors: the user asked a
/// question and got an answer, and a shell that sees a non-zero exit status for
/// `--help` is entitled to think something went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Do the work.
    Run(Box<Cli>),
    /// Print [`USAGE`] and stop.
    Help,
    /// Print the version and stop.
    Version,
}

/// Everything the user can get wrong on the command line.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum UsageError {
    #[error("缺少命令。可用的是 build / serve / check")]
    NoCommand,

    #[error("未知命令 `{name}`。可用的是 build / serve / check")]
    UnknownCommand { name: String },

    #[error("未知选项 `{flag}`")]
    UnknownFlag { flag: String },

    #[error("选项 `{flag}` 需要一个值")]
    MissingValue { flag: String },

    #[error("多余的参数 `{value}`")]
    UnexpectedArgument { value: String },
}

/// Parses an argument list.
///
/// `args` must **not** include the program name — `main` skips it, and tests
/// pass exactly what they mean.
///
/// `--help` and `--version` win wherever they appear, including before a
/// subcommand, because someone who does not know what to type should not have
/// to guess a subcommand first in order to be told.
///
/// Both `--flag value` and `--flag=value` are accepted, as are the short forms.
///
/// # Errors
///
/// [`UsageError`], naming the offending argument.
pub fn parse_from<I, S>(args: I) -> Result<Outcome, UsageError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|arg| arg.as_ref().to_owned()).collect();

    // These win wherever they appear, including before a subcommand.
    for arg in &args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Outcome::Help),
            "-V" | "--version" => return Ok(Outcome::Version),
            _ => {}
        }
    }

    let mut rest = args.into_iter();
    let name = rest.next().ok_or(UsageError::NoCommand)?;
    let command = Command::parse(&name).ok_or(UsageError::UnknownCommand { name: name.clone() })?;

    let mut cli = Cli { command, ..Cli::default() };

    while let Some(arg) = rest.next() {
        // `--flag=value` and `--flag value` are the same thing.
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with('-') => (flag, Some(value.to_owned())),
            _ => (arg.as_str(), None),
        };

        match flag {
            "-c" | "--content" => cli.content = value_for(flag, inline, &mut rest)?.into(),
            "-o" | "--out" => cli.out = value_for(flag, inline, &mut rest)?.into(),
            "-b" | "--base-path" => cli.base_path = Some(value_for(flag, inline, &mut rest)?),
            "-a" | "--addr" => cli.addr = value_for(flag, inline, &mut rest)?,
            other if other.starts_with('-') => {
                return Err(UsageError::UnknownFlag { flag: other.to_owned() })
            }
            other => return Err(UsageError::UnexpectedArgument { value: other.to_owned() }),
        }
    }

    Ok(Outcome::Run(Box::new(cli)))
}

/// The value attached to a flag, whether it came after an `=` or as the next
/// argument.
fn value_for(
    flag: &str,
    inline: Option<String>,
    rest: &mut impl Iterator<Item = String>,
) -> Result<String, UsageError> {
    match inline {
        Some(value) => Ok(value),
        None => rest.next().ok_or_else(|| UsageError::MissingValue { flag: flag.to_owned() }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    fn run(args: &[&str]) -> Cli {
        match parse_from(args) {
            Ok(Outcome::Run(cli)) => *cli,
            other => panic!("expected a runnable invocation, got {other:?}"),
        }
    }

    #[test]
    fn a_bare_subcommand_uses_every_default() {
        let cli = run(&["build"]);
        assert_eq!(cli.command, Command::Build);
        assert_eq!(cli.content, PathBuf::from(DEFAULT_CONTENT));
        assert_eq!(cli.out, PathBuf::from(DEFAULT_OUT));
        assert_eq!(cli.addr, DEFAULT_ADDR);
        assert!(cli.base_path.is_none());
    }

    #[test]
    fn every_subcommand_is_recognised() {
        assert_eq!(run(&["build"]).command, Command::Build);
        assert_eq!(run(&["serve"]).command, Command::Serve);
        assert_eq!(run(&["check"]).command, Command::Check);
    }

    #[test]
    fn long_flags_take_a_separate_value() {
        let cli = run(&["build", "--content", "posts", "--out", "public", "--base-path", "/x/"]);
        assert_eq!(cli.content, PathBuf::from("posts"));
        assert_eq!(cli.out, PathBuf::from("public"));
        assert_eq!(cli.base_path.as_deref(), Some("/x/"));
    }

    #[test]
    fn long_flags_also_take_an_equals_sign() {
        let cli = run(&["build", "--content=posts", "--base-path=/x/"]);
        assert_eq!(cli.content, PathBuf::from("posts"));
        assert_eq!(cli.base_path.as_deref(), Some("/x/"));
    }

    #[test]
    fn short_flags_work_too() {
        let cli = run(&["serve", "-c", "posts", "-a", "0.0.0.0:9000"]);
        assert_eq!(cli.content, PathBuf::from("posts"));
        assert_eq!(cli.addr, "0.0.0.0:9000");
    }

    #[test]
    fn help_and_version_are_answers_not_failures() {
        for args in [vec!["--help"], vec!["-h"], vec!["build", "--help"]] {
            assert_eq!(parse_from(&args), Ok(Outcome::Help), "{args:?}");
        }
        for args in [vec!["--version"], vec!["-V"]] {
            assert_eq!(parse_from(&args), Ok(Outcome::Version), "{args:?}");
        }
    }

    #[test]
    fn help_wins_before_a_subcommand_is_even_known() {
        // Someone who does not know what to type must not have to guess a
        // subcommand in order to be told what the subcommands are.
        assert_eq!(parse_from(["--help"]), Ok(Outcome::Help));
    }

    #[test]
    fn an_empty_command_line_says_what_is_missing() {
        assert_eq!(parse_from(Vec::<&str>::new()), Err(UsageError::NoCommand));
    }

    #[test]
    fn mistakes_name_the_offending_argument() {
        assert_eq!(
            parse_from(["biuld"]),
            Err(UsageError::UnknownCommand { name: "biuld".to_owned() })
        );
        assert_eq!(
            parse_from(["build", "--colour"]),
            Err(UsageError::UnknownFlag { flag: "--colour".to_owned() })
        );
        assert_eq!(
            parse_from(["build", "--content"]),
            Err(UsageError::MissingValue { flag: "--content".to_owned() })
        );
        assert_eq!(
            parse_from(["build", "extra"]),
            Err(UsageError::UnexpectedArgument { value: "extra".to_owned() })
        );
    }

    #[test]
    fn the_usage_text_documents_every_subcommand_and_flag() {
        // USAGE is written by hand, so nothing stops it drifting from the parser
        // except this. It runs now because both halves it compares already exist.
        for command in [Command::Build, Command::Serve, Command::Check] {
            assert!(USAGE.contains(command.as_str()), "USAGE never mentions {command:?}");
        }
        for flag in ["--content", "--out", "--base-path", "--addr", "--help", "--version"] {
            assert!(USAGE.contains(flag), "USAGE never mentions {flag}");
        }
        for default in [DEFAULT_CONTENT, DEFAULT_OUT, DEFAULT_ADDR] {
            assert!(USAGE.contains(default), "USAGE never mentions the default {default}");
        }
    }
}
