//! Escaping and percent encoding, hand-written.
//!
//! Three functions, three contexts, and they are not interchangeable — using
//! the text escaper on an attribute value is exactly how an unquoted `"` turns
//! a title into markup. Naming them after the context rather than after what
//! they replace is the point.
//!
//! Everything the renderer emits goes through one of these. `tests/constitution.rs`
//! checks the property that follows from that: a post whose title is `<script>`
//! produces a page with no `<script>` in it.

/// Escapes text destined for element content: `&`, `<`, `>`.
///
/// TODO(Phase 2): implement. `&` must be replaced first, or the ampersands
/// introduced by the other replacements get double-escaped.
#[must_use]
pub fn escape_text(raw: &str) -> String {
    let _ = raw;
    todo!("Phase 2: element-content escaping")
}

/// Escapes text destined for a double-quoted attribute value: everything
/// [`escape_text`] handles, plus `"` and `'`.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn escape_attribute(raw: &str) -> String {
    let _ = raw;
    todo!("Phase 2: attribute-value escaping")
}

/// Percent-encodes one URL path segment.
///
/// Leaves the RFC 3986 unreserved set (`A-Z a-z 0-9 - . _ ~`) alone and encodes
/// every other byte as `%XX` with uppercase hex. UTF-8 becomes several bytes and
/// therefore several escapes, which is what lets 「随笔」 be a directory name.
///
/// The input is a [`crate::Slug`], so it is already known to be free of
/// separators; this function's job is spelling, not safety.
///
/// TODO(Phase 2): implement.
#[must_use]
pub fn encode_path_segment(segment: &str) -> String {
    let _ = segment;
    todo!("Phase 2: RFC 3986 percent encoding")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement escape_text"]
    fn text_escaping_neutralises_markup() {
        assert_eq!(
            escape_text("<script>alert(1)</script>"),
            "&lt;script&gt;alert(1)&lt;/script&gt;"
        );
        assert_eq!(escape_text("a & b"), "a &amp; b");
    }

    #[test]
    #[ignore = "Phase 2: implement escape_text"]
    fn text_escaping_does_not_double_escape() {
        assert_eq!(escape_text("&lt;"), "&amp;lt;", "the ampersand is escaped exactly once");
    }

    #[test]
    #[ignore = "Phase 2: implement escape_text"]
    fn text_escaping_leaves_ordinary_prose_alone() {
        assert_eq!(escape_text("扫雷、自测，还有一个博客"), "扫雷、自测，还有一个博客");
    }

    #[test]
    #[ignore = "Phase 2: implement escape_attribute"]
    fn attribute_escaping_also_handles_quotes() {
        assert_eq!(escape_attribute(r#"a " b ' c"#), "a &quot; b &#39; c");
        assert_eq!(escape_attribute("<&>"), "&lt;&amp;&gt;");
    }

    #[test]
    #[ignore = "Phase 2: implement escape_attribute"]
    fn an_attribute_value_can_never_close_its_own_quote() {
        let hostile = r#"" onload="alert(1)"#;
        assert!(!escape_attribute(hostile).contains('"'));
    }

    #[test]
    #[ignore = "Phase 2: implement encode_path_segment"]
    fn unreserved_characters_survive_untouched() {
        assert_eq!(encode_path_segment("hello-world"), "hello-world");
        assert_eq!(encode_path_segment("a.b_c~d"), "a.b_c~d");
    }

    #[test]
    #[ignore = "Phase 2: implement encode_path_segment"]
    fn utf8_becomes_uppercase_percent_escapes() {
        assert_eq!(encode_path_segment("随笔"), "%E9%9A%8F%E7%AC%94");
    }

    #[test]
    #[ignore = "Phase 2: implement encode_path_segment"]
    fn mixed_segments_encode_only_what_needs_it() {
        assert_eq!(encode_path_segment("rust-笔记"), "rust-%E7%AC%94%E8%AE%B0");
    }
}
