//! The constitution, as tests that can fail.
//!
//! The RFC states three rules. A rule that only lives in a document drifts; a
//! rule with a test behind it does not. Each test here is one clause:
//!
//! | Clause | Test |
//! |---|---|
//! | 交付延迟预算 | [`delivery_stays_far_inside_the_budget`] |
//! | 报告篇幅下限 | [`every_band_combination_meets_the_length_floor`] |
//! | 免责声明必达 | [`every_delivery_path_carries_the_disclaimer`] |
//! | 不作健康宣称 | [`no_report_uses_clinical_language`] |
//!
//! Plus the two properties everything else rests on: determinism, and a
//! gatekeeper that rejects rather than panics.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::time::Instant;

use nexus_assess::{
    banned_terms_in, AnswerSheet, AssessmentEngine, Band, Dimension, RuleBasedEngine, UserAnswer,
    MIN_REPORT_CHARS, QUESTIONS,
};

/// Answer indices that land a dimension squarely in each band.
///
/// With weights 0..=3 and every question answered the same way, the normalised
/// score is 33 (Low), 66 (Moderate) or 100 (High) — verified in
/// `score::tests::uniform_sheets_land_on_predictable_bands`.
const BAND_CHOICES: [(u8, Band); 3] = [(1, Band::Low), (2, Band::Moderate), (3, Band::High)];

/// Every one of the 27 band combinations, with the sheet that produces it.
fn all_combinations() -> Vec<((Band, Band, Band), AnswerSheet)> {
    let mut out = Vec::with_capacity(27);
    for (e_choice, e_band) in BAND_CHOICES {
        for (s_choice, s_band) in BAND_CHOICES {
            for (n_choice, n_band) in BAND_CHOICES {
                let sheet = AnswerSheet::per_dimension(e_choice, s_choice, n_choice)
                    .expect("calibration sheets are valid by construction");
                out.push(((e_band, s_band, n_band), sheet));
            }
        }
    }
    out
}

#[test]
fn the_calibration_sheets_really_do_cover_all_27_combinations() {
    let combos = all_combinations();
    assert_eq!(combos.len(), 27);

    let engine = RuleBasedEngine::new();
    let mut seen = Vec::new();
    for (expected, sheet) in &combos {
        let report = engine.generate_report(sheet).expect("infallible");
        let actual = (
            Band::from_score(report.scores.emotion),
            Band::from_score(report.scores.social),
            Band::from_score(report.scores.energy),
        );
        assert_eq!(actual, *expected, "calibration drifted for {expected:?}");
        seen.push(report.personality_type);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 27, "each combination must yield a distinct archetype");
}

/// 宪法 3, part one: length.
#[test]
fn every_band_combination_meets_the_length_floor() {
    let engine = RuleBasedEngine::new();
    for (bands, sheet) in all_combinations() {
        let report = engine.generate_report(&sheet).expect("infallible");
        let n = report.char_count();
        assert!(
            n >= MIN_REPORT_CHARS,
            "{bands:?} produced only {n} characters, below the {MIN_REPORT_CHARS} floor"
        );
    }
}

/// 宪法 3, part two: latency.
///
/// The RFC budgets 3000ms end to end. Assembly is pure computation, so the bar
/// here is two orders of magnitude tighter — if this ever regresses to
/// hundreds of milliseconds, something has started doing I/O.
#[test]
fn delivery_stays_far_inside_the_budget() {
    let engine = RuleBasedEngine::new();
    let sheets: Vec<AnswerSheet> = all_combinations().into_iter().map(|(_, s)| s).collect();

    let started = Instant::now();
    for sheet in &sheets {
        let report = engine.generate_report(sheet).expect("infallible");
        std::hint::black_box(report.to_markdown());
    }
    let elapsed = started.elapsed();

    let per_report = elapsed / u32::try_from(sheets.len()).unwrap_or(1);
    assert!(
        per_report.as_millis() < 50,
        "one report took {per_report:?}; the delivery path must stay pure computation"
    );
}

/// 宪法 1: the disclaimer reaches the reader on every path.
#[test]
fn every_delivery_path_carries_the_disclaimer() {
    let engine = RuleBasedEngine::new();
    for (bands, sheet) in all_combinations() {
        let report = engine.generate_report(&sheet).expect("infallible");
        let text = report.disclaimer.text();

        assert!(text.contains("不能替代"), "{bands:?}: disclaimer lost its substance");
        assert!(report.to_markdown().contains(text), "{bands:?}: markdown dropped it");

        let json = serde_json::to_string(&report).expect("report is serializable");
        assert!(json.contains("disclaimer"), "{bands:?}: JSON dropped the field");
    }
}

/// 宪法 1, second half: no health claims anywhere in the corpus.
#[test]
fn no_report_uses_clinical_language() {
    let engine = RuleBasedEngine::new();
    for (bands, sheet) in all_combinations() {
        let report = engine.generate_report(&sheet).expect("infallible");
        let found = banned_terms_in(&report.to_markdown());
        assert!(found.is_empty(), "{bands:?} used clinical vocabulary: {found:?}");
    }
}

/// The question bank is read by users too — hold it to the same standard.
#[test]
fn the_question_bank_uses_clinical_language_nowhere() {
    for q in &QUESTIONS {
        assert!(banned_terms_in(q.prompt).is_empty(), "question {} needs rewording", q.id);
        for option in &q.options {
            assert!(banned_terms_in(option.label).is_empty(), "question {} option", q.id);
        }
    }
}

/// Determinism is what makes every other assertion here possible.
#[test]
fn the_same_sheet_always_produces_the_same_bytes() {
    let engine = RuleBasedEngine::new();
    for (bands, sheet) in all_combinations() {
        let first = engine.generate_report(&sheet).expect("infallible");
        let second = engine.generate_report(&sheet).expect("infallible");
        assert_eq!(first, second, "{bands:?} is not deterministic");
        assert_eq!(first.to_markdown(), second.to_markdown());
    }

    // Order of submission must not matter either.
    let forward: Vec<UserAnswer> = QUESTIONS.iter().map(|q| UserAnswer::new(q.id, 2)).collect();
    let mut backward = forward.clone();
    backward.reverse();
    let a = engine.generate_report(&AnswerSheet::try_new(forward).expect("valid")).expect("ok");
    let b = engine.generate_report(&AnswerSheet::try_new(backward).expect("valid")).expect("ok");
    assert_eq!(a, b);
}

/// 宪法 2: malformed input produces errors, never aborts.
#[test]
fn malformed_input_is_rejected_rather_than_fatal() {
    let full: Vec<UserAnswer> = QUESTIONS.iter().map(|q| UserAnswer::new(q.id, 0)).collect();

    let cases: Vec<(&str, Vec<UserAnswer>)> = vec![
        ("empty", vec![]),
        ("short", full.iter().copied().take(19).collect()),
        ("long", full.iter().copied().chain(full.iter().copied()).collect()),
        ("duplicate", {
            let mut v: Vec<UserAnswer> = full.iter().copied().take(19).collect();
            v.push(UserAnswer::new(1, 0));
            v
        }),
        ("unknown id", vec![UserAnswer::new(200, 0); 20]),
        ("choice out of range", vec![UserAnswer::new(1, 250); 20]),
    ];

    for (name, raw) in cases {
        assert!(AnswerSheet::try_new(raw).is_err(), "{name} should have been rejected");
    }
}

/// Every axis has to actually move the output, or the questions are decoration.
#[test]
fn each_dimension_independently_changes_the_report() {
    let engine = RuleBasedEngine::new();
    let baseline =
        engine.generate_report(&AnswerSheet::per_dimension(1, 1, 1).expect("valid")).expect("ok");

    for dimension in Dimension::ALL {
        let (e, s, n) = match dimension {
            Dimension::Emotion => (3, 1, 1),
            Dimension::Social => (1, 3, 1),
            Dimension::Energy => (1, 1, 3),
        };
        let varied = engine
            .generate_report(&AnswerSheet::per_dimension(e, s, n).expect("valid"))
            .expect("ok");
        assert_ne!(
            baseline.to_markdown(),
            varied.to_markdown(),
            "changing {dimension:?} left the report identical"
        );
        assert_ne!(baseline.scores.get(dimension), varied.scores.get(dimension));
    }
}
