//! The submitted answer sheet and its gatekeeper.
//!
//! This module exists so that everything downstream of it can stop being
//! defensive. [`AnswerSheet`] cannot be constructed from malformed input, so
//! scoring never has to ask "what if question 7 is missing?" — the same
//! inversion `nexus_core::MineLayout::validate_against` uses on the sweeper
//! side: validate once at the boundary, then trust the type.

use serde::{Deserialize, Serialize};

use crate::error::AssessmentError;
use crate::question::{question, Dimension, Question, QUESTIONS, QUESTION_COUNT};

/// One answer as it arrives from the client.
///
/// Note what is *absent*: no score, and no dimension. The client reports which
/// button was pressed and nothing more; everything else is derived here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAnswer {
    pub question_id: u8,
    /// Index into the question's `options`, `0..4`.
    pub choice_index: u8,
}

impl UserAnswer {
    #[must_use]
    pub const fn new(question_id: u8, choice_index: u8) -> Self {
        Self { question_id, choice_index }
    }
}

/// A complete, validated sheet: every question answered exactly once, every
/// choice in range.
///
/// The only way in is [`AnswerSheet::try_new`]. The inner `Vec` is private and
/// is stored sorted by question id, so two clients that submit the same answers
/// in different orders produce byte-identical reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerSheet {
    answers: Vec<UserAnswer>,
}

impl AnswerSheet {
    /// Validates raw client input.
    ///
    /// Rejects, in this order: wrong number of answers, unknown question ids,
    /// duplicates, out-of-range choices, and finally any question left
    /// unanswered.
    ///
    /// # Errors
    ///
    /// Returns the [`AssessmentError`] variant naming the specific question at
    /// fault, so the caller can highlight it rather than showing "invalid
    /// input".
    pub fn try_new(raw: Vec<UserAnswer>) -> Result<Self, AssessmentError> {
        if raw.len() != QUESTION_COUNT {
            return Err(AssessmentError::IncompleteSheet {
                expected: QUESTION_COUNT,
                found: raw.len(),
            });
        }

        let mut seen = [false; QUESTION_COUNT];
        for a in &raw {
            let q = question(a.question_id)
                .ok_or(AssessmentError::UnknownQuestion { id: a.question_id })?;

            // `id` is 1-based and `question()` just proved it is in the bank,
            // so this index is inside `seen` by construction.
            let slot = seen
                .get_mut(usize::from(a.question_id) - 1)
                .ok_or(AssessmentError::UnknownQuestion { id: a.question_id })?;
            if *slot {
                return Err(AssessmentError::DuplicateAnswer { id: a.question_id });
            }
            *slot = true;

            if usize::from(a.choice_index) >= q.options.len() {
                return Err(AssessmentError::ChoiceOutOfRange {
                    id: a.question_id,
                    index: a.choice_index,
                    available: q.options.len(),
                });
            }
        }

        // With the length fixed at 20 and duplicates rejected, a gap is
        // impossible — but an unanswered question is the failure a user would
        // actually hit, so name it explicitly rather than leaving it implied.
        for (i, answered) in seen.iter().enumerate() {
            if !answered {
                #[allow(clippy::cast_possible_truncation)]
                return Err(AssessmentError::MissingAnswer { id: (i + 1) as u8 });
            }
        }

        let mut answers = raw;
        answers.sort_by_key(|a| a.question_id);
        Ok(Self { answers })
    }

    /// Builds a sheet that answers every question with the same option index.
    ///
    /// The calibration shortcut behind the corpus tests: it lets a test sweep
    /// all band combinations without hand-writing sixty answers.
    ///
    /// # Errors
    ///
    /// Fails with [`AssessmentError::ChoiceOutOfRange`] if `choice_index` is
    /// not a valid option on every question.
    pub fn uniform(choice_index: u8) -> Result<Self, AssessmentError> {
        Self::try_new(QUESTIONS.iter().map(|q| UserAnswer::new(q.id, choice_index)).collect())
    }

    /// Builds a sheet with one option index per dimension.
    ///
    /// # Errors
    ///
    /// Fails with [`AssessmentError::ChoiceOutOfRange`] if any index is not a
    /// valid option.
    pub fn per_dimension(emotion: u8, social: u8, energy: u8) -> Result<Self, AssessmentError> {
        Self::try_new(
            QUESTIONS
                .iter()
                .map(|q| {
                    let choice = match q.dimension {
                        Dimension::Emotion => emotion,
                        Dimension::Social => social,
                        Dimension::Energy => energy,
                    };
                    UserAnswer::new(q.id, choice)
                })
                .collect(),
        )
    }

    /// The validated answers, sorted by question id.
    #[must_use]
    pub fn answers(&self) -> &[UserAnswer] {
        &self.answers
    }

    /// Walks the sheet paired with the question each answer belongs to.
    ///
    /// Answers that somehow lost their question are skipped rather than
    /// panicking; `try_new` makes that unreachable, and this keeps the promise
    /// that no code path here can abort the process.
    pub fn resolved(&self) -> impl Iterator<Item = (&'static Question, u8)> + '_ {
        self.answers.iter().filter_map(|a| question(a.question_id).map(|q| (q, a.choice_index)))
    }
}

#[cfg(test)]
mod tests {
    // The no-panic rule guards the library, not the harness: a test's job is to
    // abort loudly when an invariant breaks.
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    fn complete() -> Vec<UserAnswer> {
        QUESTIONS.iter().map(|q| UserAnswer::new(q.id, 1)).collect()
    }

    #[test]
    fn a_complete_sheet_is_accepted() {
        let sheet = AnswerSheet::try_new(complete()).expect("a full sheet must validate");
        assert_eq!(sheet.answers().len(), QUESTION_COUNT);
        assert_eq!(sheet.resolved().count(), QUESTION_COUNT);
    }

    #[test]
    fn submission_order_does_not_matter() {
        let mut shuffled = complete();
        shuffled.reverse();
        let a = AnswerSheet::try_new(complete()).expect("in order");
        let b = AnswerSheet::try_new(shuffled).expect("reversed");
        assert_eq!(a, b, "the sheet must normalise ordering");
    }

    #[test]
    fn a_short_sheet_is_rejected() {
        let mut short = complete();
        short.pop();
        assert_eq!(
            AnswerSheet::try_new(short),
            Err(AssessmentError::IncompleteSheet { expected: 20, found: 19 })
        );
    }

    #[test]
    fn a_duplicate_is_rejected() {
        let mut dup = complete();
        dup.truncate(19);
        dup.push(UserAnswer::new(1, 0));
        assert_eq!(AnswerSheet::try_new(dup), Err(AssessmentError::DuplicateAnswer { id: 1 }));
    }

    #[test]
    fn an_unknown_question_is_rejected() {
        let mut bad = complete();
        bad.truncate(19);
        bad.push(UserAnswer::new(99, 0));
        assert_eq!(AnswerSheet::try_new(bad), Err(AssessmentError::UnknownQuestion { id: 99 }));
    }

    #[test]
    fn an_out_of_range_choice_is_rejected() {
        let mut bad = complete();
        if let Some(first) = bad.first_mut() {
            first.choice_index = 7;
        }
        assert_eq!(
            AnswerSheet::try_new(bad),
            Err(AssessmentError::ChoiceOutOfRange { id: 1, index: 7, available: 4 })
        );
    }

    #[test]
    fn none_of_the_rejections_panic() {
        // Every malformed shape returns an error rather than aborting — the
        // whole point of the gatekeeper.
        assert!(AnswerSheet::try_new(vec![]).is_err());
        assert!(AnswerSheet::try_new(vec![UserAnswer::new(0, 0); 20]).is_err());
        assert!(AnswerSheet::try_new(vec![UserAnswer::new(1, 200); 20]).is_err());
    }

    #[test]
    fn helper_constructors_agree_with_try_new() {
        assert_eq!(AnswerSheet::uniform(2).expect("uniform"), {
            let raw = QUESTIONS.iter().map(|q| UserAnswer::new(q.id, 2)).collect();
            AnswerSheet::try_new(raw).expect("manual")
        });
        assert!(AnswerSheet::uniform(9).is_err());
        assert!(AnswerSheet::per_dimension(0, 1, 2).is_ok());
    }
}
