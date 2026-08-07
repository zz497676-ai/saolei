//! The report as a structure, not as a blob.
//!
//! The RFC's original contract had a single `analysis_markdown: String`. That
//! shape cannot be asserted on (a test can only check its length), and it
//! commits every renderer to markdown — awkward when the same report has to
//! become an HTML page, a radar chart, and eventually a typeset PDF.
//!
//! So the report is structured data, and markdown is one *rendering* of it via
//! [`AssessmentReport::to_markdown`]. Adding `to_typst` later touches nothing
//! else.

use serde::Serialize;

use crate::compliance::Disclaimer;
use crate::score::{Archetype, DimensionScores};

/// When an action is meant to happen. Sorting the plan by this puts the
/// easiest wins first, which is the only ordering that gets read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Horizon {
    Today,
    ThisWeek,
    ThisMonth,
}

impl Horizon {
    /// Parses the label the corpus uses. Unknown labels yield `None` rather
    /// than panicking; the caller decides the fallback.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "今天" => Some(Self::Today),
            "本周" => Some(Self::ThisWeek),
            "本月" => Some(Self::ThisMonth),
            _ => None,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Today => "今天",
            Self::ThisWeek => "本周",
            Self::ThisMonth => "本月",
        }
    }
}

/// One titled block of the report body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReportSection {
    pub heading: String,
    pub body: String,
}

impl ReportSection {
    #[must_use]
    pub fn new(heading: impl Into<String>, body: impl Into<String>) -> Self {
        Self { heading: heading.into(), body: body.into() }
    }
}

/// One concrete, dated thing to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionItem {
    pub title: String,
    pub detail: String,
    pub horizon: Horizon,
}

/// The finished report.
///
/// Note that `disclaimer` is a required field, not an `Option` — see
/// [`crate::compliance`]. There is no way to build a report without one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssessmentReport {
    pub title: String,
    pub personality_type: String,
    pub tagline: String,
    pub scores: DimensionScores,
    pub sections: Vec<ReportSection>,
    pub action_plan: Vec<ActionItem>,
    pub disclaimer: Disclaimer,
}

impl AssessmentReport {
    /// Assembles a report from its parts, always with the standard disclaimer.
    #[must_use]
    pub fn new(
        archetype: Archetype,
        scores: DimensionScores,
        sections: Vec<ReportSection>,
        action_plan: Vec<ActionItem>,
    ) -> Self {
        Self {
            title: format!("《{}》——你的三维状态解读", archetype.name),
            personality_type: archetype.name.to_owned(),
            tagline: archetype.tagline.to_owned(),
            scores,
            sections,
            action_plan,
            disclaimer: Disclaimer::standard(),
        }
    }

    /// Substantive length in characters, whitespace excluded.
    ///
    /// Counts the body and the action plan only. The disclaimer is deliberately
    /// excluded: a boilerplate notice must not be able to pad the number that
    /// the length requirement is measured against.
    #[must_use]
    pub fn char_count(&self) -> usize {
        let count = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
        let sections: usize =
            self.sections.iter().map(|s| count(&s.heading) + count(&s.body)).sum();
        let actions: usize =
            self.action_plan.iter().map(|a| count(&a.title) + count(&a.detail)).sum();
        count(&self.title) + count(&self.tagline) + sections + actions
    }

    /// Renders the whole report as markdown, disclaimer included.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut out = String::with_capacity(8 * 1024);

        out.push_str("# ");
        out.push_str(&self.title);
        out.push_str("\n\n> ");
        out.push_str(&self.tagline);
        out.push_str("\n\n");

        out.push_str(&format!(
            "| 维度 | 得分 | 区间 |\n|---|---|---|\n\
             | 情绪 | {} | {} |\n| 社交 | {} | {} |\n| 精力 | {} | {} |\n\n",
            self.scores.emotion,
            self.scores.band(crate::Dimension::Emotion).label(),
            self.scores.social,
            self.scores.band(crate::Dimension::Social).label(),
            self.scores.energy,
            self.scores.band(crate::Dimension::Energy).label(),
        ));

        for section in &self.sections {
            out.push_str("## ");
            out.push_str(&section.heading);
            out.push_str("\n\n");
            out.push_str(&section.body);
            out.push_str("\n\n");
        }

        out.push_str("## 行动清单\n\n");
        for (i, action) in self.action_plan.iter().enumerate() {
            out.push_str(&format!(
                "{}. **{}**（{}）\n   {}\n\n",
                i + 1,
                action.title,
                action.horizon.label(),
                action.detail
            ));
        }

        out.push_str("---\n\n");
        out.push_str(self.disclaimer.text());
        out.push('\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Band;

    fn sample() -> AssessmentReport {
        AssessmentReport::new(
            Archetype::from_bands((Band::High, Band::Low, Band::Moderate)),
            DimensionScores { emotion: 80, social: 20, energy: 50 },
            vec![ReportSection::new("一节", "正文内容")],
            vec![ActionItem {
                title: "做一件事".to_owned(),
                detail: "具体怎么做".to_owned(),
                horizon: Horizon::Today,
            }],
        )
    }

    #[test]
    fn horizons_round_trip_through_their_labels() {
        for h in [Horizon::Today, Horizon::ThisWeek, Horizon::ThisMonth] {
            assert_eq!(Horizon::from_label(h.label()), Some(h));
        }
        assert_eq!(Horizon::from_label("明年"), None, "unknown labels must not panic");
    }

    #[test]
    fn a_report_always_carries_the_disclaimer() {
        assert_eq!(sample().disclaimer, Disclaimer::standard());
    }

    #[test]
    fn markdown_contains_every_part() {
        let md = sample().to_markdown();
        assert!(md.contains("安静的高分辨率"), "title");
        assert!(md.contains("一节") && md.contains("正文内容"), "sections");
        assert!(md.contains("做一件事") && md.contains("（今天）"), "action plan");
        assert!(md.contains("| 情绪 | 80 | 偏高 |"), "score table");
        assert!(md.contains(sample().disclaimer.text()), "disclaimer");
    }

    #[test]
    fn char_count_ignores_whitespace_and_the_disclaimer() {
        let mut r = sample();
        let before = r.char_count();
        r.sections.push(ReportSection::new("", "  \n\t  "));
        assert_eq!(r.char_count(), before, "whitespace must not count");

        // The rendered markdown carries the disclaimer; the counted body does
        // not — so boilerplate can never inflate the length requirement.
        let rendered = r.to_markdown().chars().filter(|c| !c.is_whitespace()).count();
        assert!(
            rendered > before + r.disclaimer.text().chars().count() / 2,
            "to_markdown must include text that char_count excludes"
        );
    }
}
