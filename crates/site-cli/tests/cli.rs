//! End-to-end: a directory of Markdown on disk, a directory of HTML on disk.
//!
//! The unit tests in `nexus-site` prove the pipeline is correct without ever
//! touching a filesystem. These prove the filesystem half — that the walk finds
//! the files, that the writer creates the directories, and that a failed build
//! does not leave a half-written site behind.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::path::PathBuf;

use nexus_site_cli::build;
use nexus_site_cli::cli::{Cli, Command};
use nexus_site_cli::error::CliError;
use nexus_site_cli::testing::Scratch;

const SITE_TOML: &str = "\
title = \"我的博客\"
tagline = \"随便写写\"
author = \"某人\"
";

fn post(title: &str, date: &str, tags: &str) -> String {
    format!("+++\ntitle = \"{title}\"\ndate = \"{date}\"\ntags = [{tags}]\n+++\n\n正文一段。\n")
}

/// A scratch directory containing a small but complete `content/`.
fn scratch_with_content(label: &str) -> Scratch {
    let scratch = Scratch::new(label);
    scratch.write("content/site.toml", SITE_TOML);
    scratch.write("content/posts/2026-08-12-hello.md", &post("你好", "2026-08-12", "\"随笔\""));
    scratch.write("content/posts/2025-03-04-older.md", &post("旧文", "2025-03-04", "\"Rust\""));
    scratch
}

fn cli_for(scratch: &Scratch, command: Command) -> Cli {
    Cli {
        command,
        content: scratch.path().join("content"),
        out: scratch.path().join("dist"),
        base_path: None,
        ..Cli::default()
    }
}

#[test]
#[ignore = "Phase 2: implement load, build and the renderer"]
fn build_writes_a_complete_site() {
    let scratch = scratch_with_content("build-complete");
    let report = build::run(&cli_for(&scratch, Command::Build)).expect("the content is valid");

    assert_eq!(report.posts, 2);
    assert_eq!(report.drafts, 0);
    assert!(report.files >= 6, "index, two posts, tags, archive, 404: {report:?}");
    assert!(report.bytes > 0);

    for expected in [
        "dist/index.html",
        "dist/posts/hello/index.html",
        "dist/posts/older/index.html",
        "dist/tags/index.html",
        "dist/archive/index.html",
        "dist/404.html",
        "dist/.nojekyll",
    ] {
        assert!(scratch.exists(expected), "{expected} was not written");
    }
}

#[test]
#[ignore = "Phase 2: implement load, build and the renderer"]
fn the_written_pages_are_the_rendered_pages() {
    let scratch = scratch_with_content("build-contents");
    build::run(&cli_for(&scratch, Command::Build)).expect("valid");

    let index = scratch.read("dist/index.html").expect("an index page");
    assert!(index.contains("我的博客"), "the site title is on the page");
    assert!(index.contains("你好") && index.contains("旧文"), "both posts are listed");
    assert!(index.contains("<style>"), "the stylesheet is inlined");
}

#[test]
#[ignore = "Phase 2: implement load and build"]
fn check_validates_without_writing_anything() {
    let scratch = scratch_with_content("check-writes-nothing");
    let report = build::check(&cli_for(&scratch, Command::Check)).expect("valid");

    assert_eq!(report.posts, 2);
    assert_eq!(report.files, 0, "check reports no files because it wrote none");
    assert!(!scratch.exists("dist"), "check must not create an output directory");
}

#[test]
#[ignore = "Phase 2: implement load, build and the renderer"]
fn the_base_path_flag_reaches_every_link_in_the_output() {
    let scratch = scratch_with_content("build-base-path");
    let mut cli = cli_for(&scratch, Command::Build);
    cli.base_path = Some("/saolei/".to_owned());
    build::run(&cli).expect("valid");

    let index = scratch.read("dist/index.html").expect("an index page");
    assert!(index.contains("href=\"/saolei/posts/hello/\""), "{index}");
    assert!(!index.contains("href=\"/posts/"), "an unprefixed link would 404 in production");
}

#[test]
#[ignore = "Phase 2: implement load, build and the renderer"]
fn building_twice_produces_identical_output() {
    let scratch = scratch_with_content("build-twice");
    let cli = cli_for(&scratch, Command::Build);

    build::run(&cli).expect("valid");
    let first = scratch.read("dist/index.html").expect("an index page");
    build::run(&cli).expect("valid");
    let second = scratch.read("dist/index.html").expect("an index page");

    assert_eq!(first, second, "iron law 3, across a real round trip through the disk");
}

#[test]
#[ignore = "Phase 2: implement load and build"]
fn a_broken_post_fails_the_build_before_anything_is_written() {
    let scratch = scratch_with_content("build-broken");
    scratch.write("content/posts/2026-09-01-broken.md", "+++\ntitle = \"缺日期\"\n+++\n正文\n");

    let error = build::run(&cli_for(&scratch, Command::Build)).expect_err("the date is missing");
    assert!(matches!(error, CliError::Site(_)), "{error:?}");
    assert!(!scratch.exists("dist"), "a failed build leaves no half-written site");
}

#[test]
#[ignore = "Phase 2: implement load and build"]
fn a_failed_rebuild_leaves_the_previous_site_standing() {
    let scratch = scratch_with_content("build-rebuild-fails");
    let cli = cli_for(&scratch, Command::Build);
    build::run(&cli).expect("the first build is valid");

    scratch.write("content/posts/2026-09-01-broken.md", "+++\ntitle = \"缺日期\"\n+++\n正文\n");
    build::run(&cli).expect_err("the second build is not");

    assert!(scratch.exists("dist/index.html"), "the last good build must survive");
}

#[test]
#[ignore = "Phase 2: implement load and build"]
fn a_missing_content_directory_is_reported_not_ignored() {
    let scratch = Scratch::new("build-no-content");
    let error = build::run(&cli_for(&scratch, Command::Build)).expect_err("nothing to build");
    assert!(matches!(error, CliError::MissingContentDir(_)), "{error:?}");
}

#[test]
#[ignore = "Phase 2: implement build::ensure_safe_to_clear"]
fn build_refuses_to_empty_a_directory_it_did_not_create() {
    // The mistyped `--out ~/Documents` case.
    let scratch = scratch_with_content("build-unsafe-out");
    scratch.write("dist/thesis.docx", "important");

    let error = build::run(&cli_for(&scratch, Command::Build)).expect_err("not our directory");
    assert!(matches!(error, CliError::UnsafeOutputDir(_)), "{error:?}");
    assert!(scratch.exists("dist/thesis.docx"), "and it is still there");
}

#[test]
#[ignore = "Phase 2: implement load, build and the renderer"]
fn a_stale_page_from_a_previous_build_does_not_survive_a_rename() {
    let scratch = scratch_with_content("build-stale");
    let cli = cli_for(&scratch, Command::Build);
    build::run(&cli).expect("valid");
    assert!(scratch.exists("dist/posts/hello/index.html"));

    // Rename the post. The old page must not linger.
    std::fs::remove_file(scratch.path().join("content/posts/2026-08-12-hello.md"))
        .expect("could not remove the post");
    scratch.write("content/posts/2026-08-12-renamed.md", &post("你好", "2026-08-12", "\"随笔\""));
    build::run(&cli).expect("valid");

    assert!(scratch.exists("dist/posts/renamed/index.html"));
    assert!(!scratch.exists("dist/posts/hello/index.html"), "the old page is gone");
}

#[test]
#[ignore = "Phase 2: implement load"]
fn editor_and_tool_dotfiles_are_skipped() {
    let scratch = scratch_with_content("load-dotfiles");
    scratch.write("content/.DS_Store", "junk");
    scratch.write("content/.obsidian/workspace.json", "{}");
    scratch.write("content/posts/.draft-notes.md", "+++\n完全不合法\n");

    let report = build::check(&cli_for(&scratch, Command::Check)).expect("dotfiles are invisible");
    assert_eq!(report.posts, 2);
}

#[test]
#[ignore = "Phase 2: implement load"]
fn a_site_without_a_config_file_still_builds() {
    let scratch = Scratch::new("load-no-config");
    scratch.write("content/posts/2026-08-12-hello.md", &post("你好", "2026-08-12", ""));

    let report = build::check(&cli_for(&scratch, Command::Check)).expect("site.toml is optional");
    assert_eq!(report.posts, 1);
}

#[test]
#[ignore = "Phase 2: implement load and build"]
fn drafts_are_counted_but_not_published() {
    let scratch = scratch_with_content("load-drafts");
    scratch.write(
        "content/posts/2026-09-09-secret.md",
        "+++\ntitle = \"还没写完\"\ndate = \"2026-09-09\"\ndraft = true\n+++\n\n正文\n",
    );

    let report = build::run(&cli_for(&scratch, Command::Build)).expect("valid");
    assert_eq!(report.posts, 2);
    assert_eq!(report.drafts, 1, "the author should be told what was held back");
    assert!(!scratch.exists("dist/posts/secret/index.html"));
}

#[test]
fn the_default_output_directory_is_dist() {
    // Not ignored: `Cli::default` is real today, and `pages.yml` uploads
    // `dist/` by name. If this default ever moves, the workflow silently
    // deploys nothing.
    assert_eq!(Cli::default().out, PathBuf::from("dist"));
    assert_eq!(Cli::default().content, PathBuf::from("content"));
}
