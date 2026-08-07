//! Scoring: answer sheet → three normalised scores → three bands → an archetype.
//!
//! All integer arithmetic, no floating point, no randomness. The same sheet
//! produces the same numbers on every machine and every run, which is what lets
//! `tests/constitution.rs` assert on report content at all.

use serde::Serialize;

use crate::answer::AnswerSheet;
use crate::question::{questions_in, Dimension, MAX_WEIGHT};

/// Which third of the range a dimension score falls into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Band {
    Low,
    Moderate,
    High,
}

impl Band {
    /// Every band, ascending.
    pub const ALL: [Self; 3] = [Self::Low, Self::Moderate, Self::High];

    /// Upper bound of [`Band::Low`], inclusive.
    pub const LOW_CEILING: u8 = 33;
    /// Upper bound of [`Band::Moderate`], inclusive.
    pub const MODERATE_CEILING: u8 = 66;

    /// Buckets a `0..=100` score. Values above 100 clamp to [`Band::High`].
    #[must_use]
    pub const fn from_score(score: u8) -> Self {
        if score <= Self::LOW_CEILING {
            Self::Low
        } else if score <= Self::MODERATE_CEILING {
            Self::Moderate
        } else {
            Self::High
        }
    }

    /// Chinese label for report headings.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "偏低",
            Self::Moderate => "中等",
            Self::High => "偏高",
        }
    }
}

/// How two dimensions sit relative to each other.
///
/// The interesting signal in a three-axis profile is rarely an absolute level —
/// it is the gap. "情绪远高于精力" is a specific, actionable pattern; "情绪偏高"
/// on its own is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    /// The first dimension leads the second by more than [`Relation::MARGIN`].
    Leads,
    /// The two are within [`Relation::MARGIN`] of each other.
    Balanced,
    /// The first trails the second by more than [`Relation::MARGIN`].
    Trails,
}

impl Relation {
    /// How far apart two scores must be before the gap is called a gap.
    pub const MARGIN: i16 = 15;

    #[must_use]
    pub const fn between(a: u8, b: u8) -> Self {
        let diff = a as i16 - b as i16;
        if diff > Self::MARGIN {
            Self::Leads
        } else if diff < -Self::MARGIN {
            Self::Trails
        } else {
            Self::Balanced
        }
    }
}

/// The three-axis result, `0..=100` each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DimensionScores {
    pub emotion: u8,
    pub social: u8,
    pub energy: u8,
}

impl DimensionScores {
    /// Scores a validated sheet.
    ///
    /// Each dimension is the sum of its chosen option weights, normalised
    /// against the maximum that dimension could reach.
    #[must_use]
    pub fn from_sheet(sheet: &AnswerSheet) -> Self {
        let (mut emotion, mut social, mut energy) = (0u32, 0u32, 0u32);
        for (question, choice_index) in sheet.resolved() {
            let weight = question
                .options
                .get(usize::from(choice_index))
                .map_or(0, |option| u32::from(option.weight));
            match question.dimension {
                Dimension::Emotion => emotion += weight,
                Dimension::Social => social += weight,
                Dimension::Energy => energy += weight,
            }
        }

        Self {
            emotion: normalise(emotion, Dimension::Emotion),
            social: normalise(social, Dimension::Social),
            energy: normalise(energy, Dimension::Energy),
        }
    }

    /// The score on one axis.
    #[must_use]
    pub const fn get(&self, dimension: Dimension) -> u8 {
        match dimension {
            Dimension::Emotion => self.emotion,
            Dimension::Social => self.social,
            Dimension::Energy => self.energy,
        }
    }

    /// The band on one axis.
    #[must_use]
    pub const fn band(&self, dimension: Dimension) -> Band {
        Band::from_score(self.get(dimension))
    }

    /// `(emotion, social, energy)` bands — the key the corpus is indexed by.
    #[must_use]
    pub const fn bands(&self) -> (Band, Band, Band) {
        (
            Band::from_score(self.emotion),
            Band::from_score(self.social),
            Band::from_score(self.energy),
        )
    }

    /// How `a` sits relative to `b`.
    #[must_use]
    pub const fn relation(&self, a: Dimension, b: Dimension) -> Relation {
        Relation::between(self.get(a), self.get(b))
    }
}

/// Normalises a raw weight sum to `0..=100`.
///
/// Returns 0 for a dimension with no questions rather than dividing by zero —
/// unreachable with the current bank, but the bank is data and data changes.
fn normalise(raw: u32, dimension: Dimension) -> u8 {
    let count = u32::try_from(questions_in(dimension)).unwrap_or(0);
    let max = count.saturating_mul(u32::from(MAX_WEIGHT));
    if max == 0 {
        return 0;
    }
    let pct = raw.saturating_mul(100) / max;
    u8::try_from(pct.min(100)).unwrap_or(100)
}

/// The named profile a band triple maps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Archetype {
    pub name: &'static str,
    pub tagline: &'static str,
}

impl Archetype {
    /// Maps the 27 band combinations onto their named profiles.
    #[must_use]
    pub const fn from_bands(bands: (Band, Band, Band)) -> Self {
        use Band::{High as H, Low as L, Moderate as M};
        let (name, tagline) = match bands {
            (L, L, L) => (
                "深海静默者",
                "情绪平稳、独来独往、节奏很慢——你活在一个低噪音的世界里，而这并不是缺陷。",
            ),
            (L, L, M) => {
                ("独行的匠人", "不太被外界牵动，也不需要观众，你的产出来自长时间独处后的专注。")
            }
            (L, L, H) => ("沉默的引擎", "别人靠热闹续命，你靠一个人待着续命，而且续得比谁都久。"),
            (L, M, L) => {
                ("省电模式的旁观者", "看得清、说得少、动得慢，你把有限的电量花在真正值得的地方。")
            }
            (L, M, M) => {
                ("平稳的摆渡人", "情绪不喧哗，社交不勉强，节奏不失控——你是很多人眼里的定海神针。")
            }
            (L, M, H) => {
                ("稳态推进器", "少有波澜，长期在线。别人在冲刺和崩溃之间摇摆，你只是稳稳地往前。")
            }
            (L, H, L) => ("低电量的社交家", "你喜欢人，也擅长人，但身体的续航跟不上你的热情。"),
            (L, H, M) => {
                ("不动声色的连接者", "你能把很多人串起来，自己却始终待在情绪的安全距离之外。")
            }
            (L, H, H) => (
                "钝感力的续航王",
                "热闹里最不容易累的那个，不是因为你更投入，而是因为你消耗得更少。",
            ),
            (M, L, L) => {
                ("慢火微光", "感受得到，但不外露；需要人，但更需要空间；能做事，但要慢慢来。")
            }
            (M, L, M) => ("书房里的观察者", "你在人群外侧看得最清楚，也最舒服。"),
            (M, L, H) => {
                ("独自燃烧的长跑者", "你不需要同伴来维持速度，孤独对你而言是燃料而非损耗。")
            }
            (M, M, L) => (
                "精打细算的普通人",
                "三条曲线都不极端，唯一紧张的是电量——你的课题是分配，不是改造。",
            ),
            (M, M, M) => (
                "均衡的中场",
                "没有哪一维把你拽向极端，这让你适应性极强，也让你容易忘了自己想要什么。",
            ),
            (M, M, H) => {
                ("稳中带劲的执行者", "不激烈、不孤僻、不喊累。你的可靠是一种被严重低估的天赋。")
            }
            (M, H, L) => ("热闹之后的空罐", "你在场时是快乐的来源，散场后的空落也全由你自己承担。"),
            (M, H, M) => ("温和的召集人", "你让人放松，因为你既热情又不逼人。"),
            (M, H, H) => ("不知疲倦的组织者", "有你在的局不会冷场，有你在的项目不会停摆。"),
            (H, L, L) => {
                ("易感的深潜者", "世界对你来说声音太大了。你需要的不是变强，是一个足够安静的房间。")
            }
            (H, L, M) => ("安静的高分辨率", "你能看见别人看不见的细节，代价是你也躲不开它们。"),
            (H, L, H) => {
                ("独处的高压锅", "感受强烈、精力充沛、又不向外释放——你需要一个出口，越早越好。")
            }
            (H, M, L) => ("敏感的节能者", "你的感官带宽很宽，可惜供电不足。取舍是你绕不开的功课。"),
            (H, M, M) => (
                "细腻的平衡木",
                "你在感受和运转之间维持着一个精巧的平衡，只是没人看见你为此花了多少力气。",
            ),
            (H, M, H) => ("高感知的马拉松选手", "既跑得远，又感受得深，这个组合并不常见。"),
            (H, H, L) => {
                ("燃烧过快的共情者", "你把情绪和时间大方地给出去，却常常忘了自己剩下多少。")
            }
            (H, H, M) => ("情绪的放大器", "你的在场会让一个空间的情绪浓度显著升高——好的坏的都是。"),
            (H, H, H) => {
                ("全开的感应天线", "三条曲线同时拉满。你活得比大多数人更用力，也更容易过载。")
            }
        };
        Self { name, tagline }
    }

    /// Convenience: the archetype for a set of scores.
    #[must_use]
    pub const fn from_scores(scores: &DimensionScores) -> Self {
        Self::from_bands(scores.bands())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    fn bands_partition_the_whole_range() {
        assert_eq!(Band::from_score(0), Band::Low);
        assert_eq!(Band::from_score(33), Band::Low);
        assert_eq!(Band::from_score(34), Band::Moderate);
        assert_eq!(Band::from_score(66), Band::Moderate);
        assert_eq!(Band::from_score(67), Band::High);
        assert_eq!(Band::from_score(100), Band::High);
        assert_eq!(Band::from_score(255), Band::High, "out of range clamps, never panics");
    }

    #[test]
    fn uniform_sheets_land_on_predictable_bands() {
        let cases = [(0, Band::Low), (1, Band::Low), (2, Band::Moderate), (3, Band::High)];
        for (choice, expected) in cases {
            let sheet = AnswerSheet::uniform(choice).expect("uniform sheet");
            let scores = DimensionScores::from_sheet(&sheet);
            assert_eq!(
                scores.bands(),
                (expected, expected, expected),
                "choice {choice} should band as {expected:?} (scores were {scores:?})"
            );
        }
    }

    #[test]
    fn extremes_hit_the_endpoints() {
        let low = DimensionScores::from_sheet(&AnswerSheet::uniform(0).expect("min"));
        assert_eq!(low, DimensionScores { emotion: 0, social: 0, energy: 0 });
        let high = DimensionScores::from_sheet(&AnswerSheet::uniform(3).expect("max"));
        assert_eq!(high, DimensionScores { emotion: 100, social: 100, energy: 100 });
    }

    #[test]
    fn dimensions_are_scored_independently() {
        let sheet = AnswerSheet::per_dimension(0, 3, 2).expect("mixed sheet");
        let scores = DimensionScores::from_sheet(&sheet);
        assert_eq!(scores.emotion, 0);
        assert_eq!(scores.social, 100);
        assert_eq!(scores.energy, 66);
    }

    #[test]
    fn relations_read_the_gap_not_the_level() {
        assert_eq!(Relation::between(90, 20), Relation::Leads);
        assert_eq!(Relation::between(20, 90), Relation::Trails);
        assert_eq!(Relation::between(50, 50), Relation::Balanced);
        assert_eq!(Relation::between(60, 50), Relation::Balanced, "10 points is not a gap");
        assert_eq!(Relation::between(66, 50), Relation::Leads, "16 points is");
    }

    #[test]
    fn all_twenty_seven_archetypes_are_distinct() {
        let mut names = Vec::new();
        for e in Band::ALL {
            for s in Band::ALL {
                for n in Band::ALL {
                    let a = Archetype::from_bands((e, s, n));
                    assert!(!a.name.is_empty() && !a.tagline.is_empty());
                    names.push(a.name);
                }
            }
        }
        assert_eq!(names.len(), 27);
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 27, "every band combination needs its own archetype");
    }
}
