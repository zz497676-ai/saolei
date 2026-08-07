//! Compliance, enforced by the type system rather than by convention.
//!
//! The requirement is that a mental-health disclaimer reaches the reader on
//! every delivery path — the web page, the JSON payload, the markdown export,
//! and any renderer added later. A template convention cannot guarantee that;
//! sooner or later one path forgets.
//!
//! So [`Disclaimer`] is a plain required field on
//! [`crate::AssessmentReport`]. There is no constructor that omits it and no
//! `Option` to leave `None`. A renderer can still choose not to *print* it, but
//! that becomes a visible deletion in a diff rather than an accidental gap.
//!
//! The second half of the policy is vocabulary. This tool is for self-reflection
//! and entertainment; it does not describe conditions, and it must not sound
//! like it does. [`BANNED_TERMS`] lists the clinical vocabulary the corpus is
//! checked against by `tests/constitution.rs`.

use serde::Serialize;

/// The notice that ships with every report.
///
/// A newtype rather than a bare `&str` so it cannot be confused with — or
/// substituted by — ordinary report copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Disclaimer(&'static str);

/// The canonical text.
pub const DISCLAIMER_TEXT: &str = "本报告由固定规则生成，仅供自我探索与娱乐参考。\
它不是任何形式的医疗或心理健康建议，不能用于评估任何健康状况，也不能替代执业医师、\
心理咨询师或其他专业人士的意见。如果你近期持续感到难以承受，请联系专业人士或你信任的人。";

impl Disclaimer {
    /// The only disclaimer there is.
    #[must_use]
    pub const fn standard() -> Self {
        Self(DISCLAIMER_TEXT)
    }

    #[must_use]
    pub const fn text(&self) -> &'static str {
        self.0
    }
}

impl Default for Disclaimer {
    fn default() -> Self {
        Self::standard()
    }
}

impl std::fmt::Display for Disclaimer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Clinical vocabulary that must not appear in generated copy.
///
/// The line this draws: everyday emotional language (紧张、难过、压力大) is
/// fine and is what the corpus is written in. Language that asserts or implies
/// a health condition, an assessment of one, or a course of care is not — that
/// is the claim this product is not entitled to make.
///
/// Checked against the full rendered report, disclaimer included, by
/// `tests/constitution.rs`.
pub const BANNED_TERMS: &[&str] = &[
    "诊断",
    "确诊",
    "症状",
    "病症",
    "疾病",
    "治疗",
    "疗程",
    "疗效",
    "患者",
    "病人",
    "服药",
    "药物",
    "抑郁症",
    "焦虑症",
    "强迫症",
    "双相",
    "精神病",
    "心理疾病",
    "精神障碍",
    "人格障碍",
    "临床",
    "痊愈",
    "康复训练",
];

/// Returns every banned term found in `text`.
///
/// Used by the constitution tests; also usable as a lint over any copy added
/// later.
#[must_use]
pub fn banned_terms_in(text: &str) -> Vec<&'static str> {
    BANNED_TERMS.iter().copied().filter(|term| text.contains(term)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disclaimer_is_substantial_and_names_the_limits() {
        let d = Disclaimer::standard();
        assert!(d.text().chars().count() >= 60);
        assert!(d.text().contains("不能替代"));
        assert!(d.text().contains("娱乐"));
    }

    #[test]
    fn the_disclaimer_itself_is_clean() {
        assert_eq!(banned_terms_in(DISCLAIMER_TEXT), Vec::<&str>::new());
    }

    #[test]
    fn the_detector_actually_detects() {
        assert_eq!(banned_terms_in("这份报告可以诊断你的状态"), vec!["诊断"]);
        assert!(banned_terms_in("你最近可能有点累，也有点紧张").is_empty());
    }

    #[test]
    fn default_matches_standard() {
        assert_eq!(Disclaimer::default(), Disclaimer::standard());
    }
}
