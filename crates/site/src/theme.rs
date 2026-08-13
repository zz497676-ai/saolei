//! Palette and stylesheet, fully specified in Phase 1.
//!
//! This is data, not logic, so it is written now rather than left as a
//! `todo!()` — the same call `crates/tui/src/theme.rs` made, and for the same
//! reason: pinning the visual identity down early keeps it consistent no matter
//! who writes the pages.
//!
//! The colours are the ones in `crates/tui/src/theme.rs`, transcribed from RGB
//! triples to hex. Three products, one look: the terminal minesweeper, the
//! self-assessment page and this blog.
//!
//! ## Why the stylesheet is inlined into every page
//!
//! A shared `/styles.css` would be one request and would cache. It would also
//! be a second file that has to arrive for the page to be readable, a cache to
//! invalidate on every change, and one more thing to get wrong in the
//! deployment prefix. Inlined, every page in `dist/` is a complete document:
//! open it from disk with no server, save it, mail it to someone. For a
//! stylesheet this size that trade is worth taking, and it is what makes iron
//! law 2 — zero cross-origin requests — trivially true instead of nearly true.

/// Page background. Near-black with a blue cast, not pure black.
pub const BG: &str = "#080a12";
/// Panel background, one step lighter than [`BG`].
pub const PANEL: &str = "#0e111c";
/// A second panel step, for nested surfaces.
pub const PANEL_ALT: &str = "#141928";
/// Rules and inactive borders.
pub const BORDER: &str = "#262e44";
/// Primary accent — cyan. Links, focus rings, headings.
pub const ACCENT: &str = "#00e5ff";
/// Secondary accent — magenta. Tags and hover states.
pub const ACCENT_ALT: &str = "#ff0080";
/// Tertiary accent — amber. Dates and metadata.
pub const WARN: &str = "#ffb000";
/// Body text.
pub const TEXT: &str = "#c6d0eb";
/// De-emphasized text: timestamps, reading time, footer.
pub const DIM: &str = "#5c688a";

/// Every colour above, for the drift test below and for anyone porting the
/// palette somewhere else.
pub const PALETTE: [&str; 9] = [BG, PANEL, PANEL_ALT, BORDER, ACCENT, ACCENT_ALT, WARN, TEXT, DIM];

/// The favicon, as a `data:` URI.
///
/// Inlined for the same reason as the stylesheet, plus one of its own: browsers
/// request `/favicon.ico` unprompted, and on a project page that request would
/// resolve above the base path and 404 in everyone's network tab forever. The
/// assessment page at `crates/web/src/assets/index.html` does the same thing.
pub const FAVICON: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAzMiAzMiI+PHJlY3Qgd2lkdGg9IjMyIiBoZWlnaHQ9IjMyIiByeD0iNyIgZmlsbD0iIzBlMTExYyIvPjxwYXRoIGQ9Ik04IDIyVjEwbDggOCA4LTh2MTIiIGZpbGw9Im5vbmUiIHN0cm9rZT0iIzAwZTVmZiIgc3Ryb2tlLXdpZHRoPSIyLjYiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIvPjxjaXJjbGUgY3g9IjE2IiBjeT0iMjYiIHI9IjIiIGZpbGw9IiNmZjAwODAiLz48L3N2Zz4=";

/// The whole stylesheet, inlined into every page by
/// [`crate::render::layout::document`].
///
/// Kept deliberately small: a reading surface, a list, and the handful of
/// elements CommonMark can produce. No framework, no reset beyond what is
/// actually needed, no web font — the system stack renders Chinese better than
/// anything worth downloading, and downloading one would break iron law 2.
pub const STYLESHEET: &str = r#"
*, *::before, *::after { box-sizing: border-box; }

:root {
  color-scheme: dark;
  --bg: #080a12;
  --panel: #0e111c;
  --panel-alt: #141928;
  --border: #262e44;
  --accent: #00e5ff;
  --accent-alt: #ff0080;
  --warn: #ffb000;
  --text: #c6d0eb;
  --dim: #5c688a;
  --radius: 12px;
  --measure: 34rem;
}

html { -webkit-text-size-adjust: 100%; }

body {
  margin: 0;
  padding: 0 1.25rem 5rem;
  background:
    radial-gradient(900px 520px at 12% -8%, rgba(0, 229, 255, .10), transparent 60%),
    radial-gradient(760px 460px at 92% 4%, rgba(255, 0, 128, .08), transparent 62%),
    var(--bg);
  background-attachment: fixed;
  color: var(--text);
  font: 400 17px/1.85 -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC",
        "Hiragino Sans GB", "Microsoft YaHei", "Noto Sans SC", sans-serif;
  min-height: 100vh;
}

.wrap { max-width: var(--measure); margin: 0 auto; }

a { color: var(--accent); text-decoration: none; }
a:hover { text-decoration: underline; text-underline-offset: .25em; }
a:focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; border-radius: 3px; }

/* Masthead ---------------------------------------------------------------- */

.masthead { padding: 3.5rem 0 1.5rem; border-bottom: 1px solid var(--border); }
.masthead h1 { margin: 0; font-size: 1.5rem; letter-spacing: .02em; }
.masthead h1 a { color: var(--text); }
.masthead p { margin: .4rem 0 0; color: var(--dim); font-size: .95rem; }

nav { margin-top: 1.25rem; display: flex; gap: 1.25rem; font-size: .9rem; }
nav a { color: var(--dim); }
nav a:hover, nav a[aria-current="page"] { color: var(--accent); }

/* Post list --------------------------------------------------------------- */

.entries { list-style: none; margin: 0; padding: 0; }
.entry { padding: 2rem 0; border-bottom: 1px solid var(--border); }
.entry h2 { margin: 0 0 .35rem; font-size: 1.2rem; line-height: 1.5; }
.entry h2 a { color: var(--text); }
.entry h2 a:hover { color: var(--accent); text-decoration: none; }
.entry p { margin: .5rem 0 0; color: var(--dim); font-size: .95rem; }

.meta {
  display: flex; flex-wrap: wrap; gap: .75rem; align-items: baseline;
  color: var(--dim); font-size: .82rem; font-variant-numeric: tabular-nums;
}
.meta time { color: var(--warn); }

.tags { display: flex; flex-wrap: wrap; gap: .5rem; margin: .75rem 0 0; padding: 0; list-style: none; }
.tags a {
  display: inline-block; padding: .1rem .6rem; border-radius: 999px;
  border: 1px solid var(--border); background: var(--panel);
  color: var(--dim); font-size: .78rem;
}
.tags a:hover { color: var(--accent-alt); border-color: var(--accent-alt); text-decoration: none; }

/* Article ----------------------------------------------------------------- */

article { padding: 3rem 0 0; }
article > header { margin-bottom: 2.5rem; }
article > header h1 { margin: 0 0 .6rem; font-size: 1.75rem; line-height: 1.45; }

.prose { font-size: 1.02rem; }
.prose h2 { margin: 2.75rem 0 1rem; font-size: 1.3rem; }
.prose h3 { margin: 2rem 0 .75rem; font-size: 1.1rem; color: var(--accent); }
.prose p, .prose ul, .prose ol { margin: 0 0 1.35rem; }
.prose li { margin: .35rem 0; }
.prose img { max-width: 100%; height: auto; border-radius: var(--radius); }
.prose hr { border: 0; border-top: 1px solid var(--border); margin: 2.5rem 0; }

.prose blockquote {
  margin: 1.5rem 0; padding: .25rem 0 .25rem 1.25rem;
  border-left: 2px solid var(--accent); color: var(--dim);
}

.prose code {
  font-family: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace;
  font-size: .88em; background: var(--panel-alt); color: var(--accent);
  padding: .1em .35em; border-radius: 4px;
}

.prose pre {
  margin: 1.5rem 0; padding: 1rem 1.15rem; overflow-x: auto;
  background: var(--panel); border: 1px solid var(--border); border-radius: var(--radius);
  line-height: 1.65;
}
.prose pre code { background: none; color: var(--text); padding: 0; font-size: .86rem; }

.table-scroll { overflow-x: auto; margin: 1.5rem 0; }
.prose table { border-collapse: collapse; width: 100%; font-size: .9rem; }
.prose th, .prose td { padding: .5rem .75rem; border: 1px solid var(--border); text-align: left; }
.prose th { background: var(--panel); color: var(--accent); font-weight: 600; }

.footnote-definition { color: var(--dim); font-size: .88rem; }
.footnote-definition p { display: inline; }

/* Index pages ------------------------------------------------------------- */

.year { margin: 2.5rem 0 0; }
.year h2 { margin: 0 0 .5rem; font-size: 1.05rem; color: var(--warn); font-variant-numeric: tabular-nums; }
.year ul { list-style: none; margin: 0; padding: 0; }
.year li { display: flex; gap: 1rem; padding: .35rem 0; }
.year time { color: var(--dim); font-size: .85rem; font-variant-numeric: tabular-nums; flex: none; }

.tag-cloud { display: flex; flex-wrap: wrap; gap: .6rem; padding: 2rem 0 0; margin: 0; list-style: none; }
.tag-cloud a { font-size: .9rem; }
.tag-cloud .count { color: var(--dim); font-size: .8rem; }

/* Footer ------------------------------------------------------------------ */

footer {
  margin-top: 4rem; padding-top: 1.5rem; border-top: 1px solid var(--border);
  color: var(--dim); font-size: .82rem; display: flex; flex-wrap: wrap;
  gap: .5rem 1rem; justify-content: space-between;
}

/* Not found --------------------------------------------------------------- */

.notfound { padding: 5rem 0; text-align: center; }
.notfound h1 { font-size: 3rem; margin: 0 0 .5rem; color: var(--accent-alt); }
.notfound p { color: var(--dim); }

@media (max-width: 640px) {
  body { padding: 0 1rem 3.5rem; font-size: 16px; }
  .masthead { padding-top: 2.5rem; }
  article > header h1 { font-size: 1.45rem; }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation: none !important; transition: none !important; }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stylesheet_uses_the_declared_palette() {
        // The constants and the CSS custom properties are two spellings of one
        // palette. If someone tweaks a colour in only one of them, this fails.
        for colour in PALETTE {
            assert!(STYLESHEET.contains(colour), "the stylesheet never uses {colour}");
        }
    }

    #[test]
    fn the_stylesheet_pulls_in_nothing_from_the_network() {
        // Iron law 2, at the one place a stylesheet could break it.
        for forbidden in ["@import", "url(http", "url(//", "src: url"] {
            assert!(!STYLESHEET.contains(forbidden), "found {forbidden} in the stylesheet");
        }
    }

    #[test]
    fn the_favicon_is_self_contained() {
        assert!(FAVICON.starts_with("data:image/svg+xml;base64,"));
        assert!(!FAVICON.contains("http"), "a favicon that needs the network is not a favicon");
    }

    #[test]
    fn the_stylesheet_cannot_close_the_style_element_it_lives_in() {
        // It is inlined into `<style>…</style>`; a literal `</style>` anywhere
        // in it would end the element early and dump CSS into the page.
        assert!(!STYLESHEET.contains("</style"), "the stylesheet would break out of its element");
    }
}
