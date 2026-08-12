//! A hand-written parser for the closed key-value subset this project accepts.
//!
//! ## Why not a TOML crate
//!
//! The field set is closed: five keys in a post, five in `site.toml`. A general
//! TOML parser would bring dates, integers, floats, tables, arrays of tables,
//! multi-line strings and datetime offsets — none of which anything downstream
//! can consume — in exchange for a dependency and worse error messages.
//!
//! Worse messages is the part that matters. The gatekeeper's promise is that a
//! failed build names the file *and the line*, so the author opens the right
//! post and looks at the right place. Owning the eighty lines of parsing is how
//! that promise gets kept.
//!
//! ## The grammar, in full
//!
//! ```text
//! document    = [ fence NEWLINE table fence NEWLINE ] body
//! fence       = "+++"
//! table       = line*
//! line        = blank | comment | entry
//! comment     = ws* "#" any*
//! entry       = ws* key ws* "=" ws* value ws*
//! key         = (ALPHA | "_") (ALPHA | DIGIT | "_" | "-")*
//! value       = string | list | bool
//! string      = '"' char* '"'          escapes: \" \\ \n \t
//! list        = "[" [ string ( "," string )* [ "," ] ] "]"      (one line)
//! bool        = "true" | "false"
//! ```
//!
//! Lists are single-line by design: it keeps every entry's line number exact,
//! which is the whole reason this module exists.

use crate::error::SiteError;
use crate::source::DocPath;

/// The delimiter that opens and closes a front matter block.
pub const FENCE: &str = "+++";

/// One parsed value. Three shapes, because the field set needs three.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A quoted string.
    Text(String),
    /// A single-line array of quoted strings.
    List(Vec<String>),
    /// `true` or `false`.
    Flag(bool),
}

impl Value {
    /// The name of this shape, for error messages.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::Text(_) => "a quoted string",
            Self::List(_) => "a list of quoted strings",
            Self::Flag(_) => "true or false",
        }
    }
}

/// A parsed key-value block, remembering where each entry was written.
///
/// Insertion-ordered rather than hashed: the order is the author's, and keeping
/// it means error messages arrive in the order the author reads them. It also
/// keeps the whole crate free of `HashMap` iteration order, which iron law 3
/// forbids.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    entries: Vec<Entry>,
}

/// One `key = value` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The key, as written.
    pub key: String,
    /// The parsed value.
    pub value: Value,
    /// The 1-based line in the source file.
    pub line: usize,
}

impl Table {
    /// Every entry, in the order it was written.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Whether the block has no entries at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many entries the block has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Looks a key up.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Entry> {
        let _ = key;
        todo!("Phase 2: key lookup")
    }

    /// The line a key was written on, for error messages about its *value*.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn line_of(&self, key: &str) -> Option<usize> {
        let _ = key;
        todo!("Phase 2: line lookup")
    }

    /// A required string field.
    ///
    /// # Errors
    ///
    /// [`SiteError::MissingField`] when absent, [`SiteError::WrongFieldType`]
    /// when present but not a string.
    ///
    /// TODO(Phase 2): implement.
    pub fn require_text(&self, path: &DocPath, key: &'static str) -> Result<&str, SiteError> {
        let _ = (path, key);
        todo!("Phase 2: required string field")
    }

    /// An optional string field.
    ///
    /// # Errors
    ///
    /// [`SiteError::WrongFieldType`] when present but not a string.
    ///
    /// TODO(Phase 2): implement.
    pub fn optional_text(
        &self,
        path: &DocPath,
        key: &'static str,
    ) -> Result<Option<&str>, SiteError> {
        let _ = (path, key);
        todo!("Phase 2: optional string field")
    }

    /// An optional list field, defaulting to empty.
    ///
    /// # Errors
    ///
    /// [`SiteError::WrongFieldType`] when present but not a list.
    ///
    /// TODO(Phase 2): implement.
    pub fn optional_list(&self, path: &DocPath, key: &'static str) -> Result<&[String], SiteError> {
        let _ = (path, key);
        todo!("Phase 2: optional list field")
    }

    /// An optional boolean field, with a caller-supplied default.
    ///
    /// # Errors
    ///
    /// [`SiteError::WrongFieldType`] when present but not a boolean.
    ///
    /// TODO(Phase 2): implement.
    pub fn optional_flag(
        &self,
        path: &DocPath,
        key: &'static str,
        default: bool,
    ) -> Result<bool, SiteError> {
        let _ = (path, key, default);
        todo!("Phase 2: optional boolean field")
    }
}

/// A document split into its front matter and its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    /// The parsed front matter. Empty when the file had no fenced block.
    pub table: Table,
    /// Everything after the closing fence, verbatim.
    pub body: String,
}

/// Splits a Markdown file into front matter and body.
///
/// The opening fence must be the very first line — a `+++` further down is
/// content, not metadata, and treating it as metadata would silently truncate
/// a post. Leading whitespace or a UTF-8 BOM before the fence is tolerated;
/// anything else is [`SiteError::MisplacedFrontMatter`].
///
/// A file with no fence at all parses fine and yields an empty table; the
/// missing-field errors that follow are more useful than a syntax error.
///
/// # Errors
///
/// [`SiteError::UnterminatedFrontMatter`] when the block never closes, and
/// [`SiteError::MalformedFrontMatter`] for any line the grammar rejects.
///
/// TODO(Phase 2): implement.
pub fn split(path: &DocPath, text: &str) -> Result<Document, SiteError> {
    let _ = (path, text);
    todo!("Phase 2: front matter / body split")
}

/// Parses a bare key-value file — `content/site.toml` — with no fences.
///
/// The same grammar and the same error messages, which is the point: one parser,
/// two callers, no second dialect to keep in sync.
///
/// # Errors
///
/// [`SiteError::MalformedFrontMatter`] for any line the grammar rejects.
///
/// TODO(Phase 2): implement, sharing the line parser with [`split`].
pub fn parse_table(path: &DocPath, text: &str) -> Result<Table, SiteError> {
    let _ = (path, text);
    todo!("Phase 2: bare key-value file")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    fn path() -> DocPath {
        DocPath::parse("posts/sample.md").expect("valid path")
    }

    const SAMPLE: &str = "\
+++
title = \"你好，世界\"
date = \"2026-08-12\"
tags = [\"随笔\", \"Rust\"]
draft = false
+++

正文第一段。
";

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn splits_metadata_from_body() {
        let doc = split(&path(), SAMPLE).expect("well-formed");
        assert_eq!(doc.table.len(), 4);
        assert_eq!(doc.body.trim(), "正文第一段。");
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn parses_all_three_value_shapes() {
        let doc = split(&path(), SAMPLE).expect("well-formed");
        assert_eq!(
            doc.table.get("title").map(|e| &e.value),
            Some(&Value::Text("你好，世界".into()))
        );
        assert_eq!(
            doc.table.get("tags").map(|e| &e.value),
            Some(&Value::List(vec!["随笔".into(), "Rust".into()]))
        );
        assert_eq!(doc.table.get("draft").map(|e| &e.value), Some(&Value::Flag(false)));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn line_numbers_are_exact() {
        // This is the reason the parser is hand-written. If these drift, the
        // gatekeeper's promise is broken.
        let doc = split(&path(), SAMPLE).expect("well-formed");
        assert_eq!(doc.table.line_of("title"), Some(2));
        assert_eq!(doc.table.line_of("date"), Some(3));
        assert_eq!(doc.table.line_of("tags"), Some(4));
        assert_eq!(doc.table.line_of("draft"), Some(5));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn line_numbers_survive_blanks_and_comments() {
        let text = "+++\n# 说明\n\ntitle = \"x\"\n\n# 另一条注释\ndate = \"2026-01-01\"\n+++\n";
        let doc = split(&path(), text).expect("well-formed");
        assert_eq!(doc.table.line_of("title"), Some(4));
        assert_eq!(doc.table.line_of("date"), Some(7));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn a_file_without_a_fence_yields_an_empty_table() {
        let doc = split(&path(), "只有正文，没有元数据。\n").expect("no fence is not an error");
        assert!(doc.table.is_empty());
        assert_eq!(doc.body.trim(), "只有正文，没有元数据。");
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn an_unterminated_block_is_rejected() {
        let error = split(&path(), "+++\ntitle = \"x\"\n\n正文\n").expect_err("no closing fence");
        assert!(matches!(error, SiteError::UnterminatedFrontMatter { .. }));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn a_fence_below_the_first_line_is_content_not_metadata() {
        let text = "正文开头\n+++\ntitle = \"x\"\n+++\n";
        let doc = split(&path(), text).expect("the fence is just text here");
        assert!(doc.table.is_empty(), "a post must never be silently truncated");
        assert!(doc.body.contains("正文开头"));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn malformed_lines_name_their_line_number() {
        let cases = [
            ("+++\ntitle = x\n+++\n", 2),             // unquoted value
            ("+++\ntitle \"x\"\n+++\n", 2),           // no equals sign
            ("+++\ntitle = \"x\"\ndate =\n+++\n", 3), // no value
            ("+++\ntitle = \"unterminated\ndate = \"y\"\n+++\n", 2),
            ("+++\ntags = [\"a\", ]\n+++\n", 2), // dangling separator
            ("+++\n= \"x\"\n+++\n", 2),          // no key
        ];
        for (text, expected_line) in cases {
            let error = split(&path(), text).expect_err("malformed");
            match error {
                SiteError::MalformedFrontMatter { line, .. } => {
                    assert_eq!(line, expected_line, "wrong line for {text:?}");
                }
                other => panic!("expected MalformedFrontMatter, got {other:?}"),
            }
        }
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn duplicate_keys_are_rejected_rather_than_silently_overwritten() {
        let text = "+++\ntitle = \"first\"\ntitle = \"second\"\n+++\n";
        let error = split(&path(), text).expect_err("duplicate key");
        assert!(matches!(error, SiteError::MalformedFrontMatter { line: 3, .. }));
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn string_escapes_are_understood() {
        let text = "+++\ntitle = \"a \\\"quoted\\\" word\"\nsummary = \"line\\nbreak\"\n+++\n";
        let doc = split(&path(), text).expect("well-formed");
        assert_eq!(
            doc.table.get("title").map(|e| &e.value),
            Some(&Value::Text(r#"a "quoted" word"#.into()))
        );
        assert_eq!(
            doc.table.get("summary").map(|e| &e.value),
            Some(&Value::Text("line\nbreak".into()))
        );
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::split"]
    fn an_empty_list_is_a_list() {
        let doc = split(&path(), "+++\ntags = []\n+++\n").expect("well-formed");
        assert_eq!(doc.table.get("tags").map(|e| &e.value), Some(&Value::List(Vec::new())));
    }

    #[test]
    #[ignore = "Phase 2: implement Table::require_text"]
    fn a_missing_required_field_names_the_field() {
        let doc = split(&path(), "+++\ndate = \"2026-01-01\"\n+++\n").expect("well-formed");
        let error = doc.table.require_text(&path(), "title").expect_err("no title");
        assert!(matches!(error, SiteError::MissingField { field: "title", .. }));
    }

    #[test]
    #[ignore = "Phase 2: implement Table::require_text"]
    fn a_field_of_the_wrong_shape_names_its_line() {
        let doc = split(&path(), "+++\ntitle = [\"a\"]\n+++\n").expect("well-formed");
        let error = doc.table.require_text(&path(), "title").expect_err("wrong type");
        assert!(matches!(error, SiteError::WrongFieldType { field: "title", line: 2, .. }));
    }

    #[test]
    #[ignore = "Phase 2: implement Table::optional_flag"]
    fn optional_fields_fall_back_to_their_defaults() {
        let doc = split(&path(), "+++\ntitle = \"x\"\n+++\n").expect("well-formed");
        assert!(!doc.table.optional_flag(&path(), "draft", false).expect("absent"));
        assert_eq!(doc.table.optional_text(&path(), "summary").expect("absent"), None);
        assert!(doc.table.optional_list(&path(), "tags").expect("absent").is_empty());
    }

    #[test]
    #[ignore = "Phase 2: implement frontmatter::parse_table"]
    fn the_config_file_uses_the_same_grammar_without_fences() {
        let config = DocPath::parse("site.toml").expect("valid path");
        let text = "title = \"我的博客\"\n# 注释\nbase_path = \"/saolei/\"\n";
        let table = parse_table(&config, text).expect("well-formed");
        assert_eq!(table.len(), 2);
        assert_eq!(table.line_of("base_path"), Some(3));
    }
}
