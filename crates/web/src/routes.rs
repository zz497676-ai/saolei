//! Routing, request shapes and error mapping.
//!
//! [`router`] returns a fully wired `Router` without binding anything, so the
//! integration tests can drive it through `tower::ServiceExt::oneshot` — no
//! port, no race, no sleep.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nexus_assess::{
    AnswerSheet, AssessmentEngine, AssessmentError, AssessmentReport, Dimension, Disclaimer,
    RuleBasedEngine, UserAnswer, MIN_REPORT_CHARS, QUESTIONS, QUESTION_COUNT,
};
use serde::{Deserialize, Serialize};

/// The page. Embedded at compile time so the binary is the whole deployment —
/// no asset directory to forget to copy.
const INDEX_HTML: &str = include_str!("assets/index.html");

/// Shared handler state: one engine, cloned cheaply per request.
#[derive(Clone)]
pub struct AppState {
    engine: Arc<dyn AssessmentEngine>,
}

// `AssessmentEngine` is `Debug`, but `Arc<dyn Trait>` does not forward it, and
// the workspace warns on missing `Debug` impls.
impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("engine", &self.engine).finish()
    }
}

impl AppState {
    /// Wires up an arbitrary engine — the seam an LLM-polishing decorator
    /// would slot into.
    #[must_use]
    pub fn new(engine: Arc<dyn AssessmentEngine>) -> Self {
        Self { engine }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(Arc::new(RuleBasedEngine::new()))
    }
}

/// Builds the application.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/questions", get(questions))
        .route("/api/report", post(report))
        .route("/api/health", get(health))
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Wire types
// ---------------------------------------------------------------------------

/// What `GET /api/questions` returns.
#[derive(Debug, Serialize)]
struct QuestionsResponse {
    questions: &'static [nexus_assess::Question],
    axes: Vec<AxisInfo>,
    disclaimer: Disclaimer,
}

/// Enough about a dimension for the page to label the radar chart without
/// hardcoding Chinese strings in JavaScript.
#[derive(Debug, Serialize)]
struct AxisInfo {
    key: Dimension,
    label: &'static str,
    hint: &'static str,
}

/// What `POST /api/report` accepts.
#[derive(Debug, Deserialize)]
struct ReportRequest {
    answers: Vec<UserAnswer>,
}

/// What `POST /api/report` returns.
///
/// `markdown` and `char_count` are derived rather than stored: the page shows
/// the length, and the copy-to-clipboard button needs the markdown. Deriving
/// them here keeps a second renderer out of the browser.
#[derive(Debug, Serialize)]
struct ReportResponse {
    report: AssessmentReport,
    markdown: String,
    char_count: usize,
    min_chars: usize,
}

/// The error body. `question_id` is populated whenever the failure points at a
/// specific question, so the page can scroll to it instead of showing a
/// generic message.
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    question_id: Option<u8>,
    expected_questions: usize,
}

/// Newtype so [`AssessmentError`] can carry an HTTP representation without
/// `nexus-assess` ever learning what HTTP is.
#[derive(Debug)]
struct ApiError(AssessmentError);

impl From<AssessmentError> for ApiError {
    fn from(inner: AssessmentError) -> Self {
        Self(inner)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let question_id = match self.0 {
            AssessmentError::UnknownQuestion { id }
            | AssessmentError::DuplicateAnswer { id }
            | AssessmentError::MissingAnswer { id }
            | AssessmentError::ChoiceOutOfRange { id, .. } => Some(id),
            AssessmentError::IncompleteSheet { .. } => None,
        };

        // Every variant is a malformed submission, so they all map to 400.
        // A 500 here would be a lie: nothing on the server went wrong.
        let body = ErrorResponse {
            error: self.0.to_string(),
            question_id,
            expected_questions: QUESTION_COUNT,
        };
        (StatusCode::BAD_REQUEST, Json(body)).into_response()
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "questions": QUESTION_COUNT }))
}

async fn questions() -> Json<QuestionsResponse> {
    Json(QuestionsResponse {
        questions: &QUESTIONS,
        axes: Dimension::ALL
            .into_iter()
            .map(|key| AxisInfo { key, label: key.label(), hint: key.axis_hint() })
            .collect(),
        disclaimer: Disclaimer::standard(),
    })
}

async fn report(
    State(state): State<AppState>,
    Json(request): Json<ReportRequest>,
) -> Result<Json<ReportResponse>, ApiError> {
    // The gatekeeper runs before anything else touches the data.
    let sheet = AnswerSheet::try_new(request.answers)?;
    let report = state.engine.generate_report(&sheet)?;

    Ok(Json(ReportResponse {
        markdown: report.to_markdown(),
        char_count: report.char_count(),
        min_chars: MIN_REPORT_CHARS,
        report,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_embedded_and_self_contained() {
        assert!(INDEX_HTML.contains("<title>"), "the page must be a real document");
        // The binary is the whole deployment: no asset directory to copy, no
        // CDN to be offline, no build step. Every reference must be inline or a
        // data URI — the favicon is the only `<link>`, and it is base64.
        assert!(!INDEX_HTML.contains("<script src"), "no external scripts");
        assert!(!INDEX_HTML.contains("@import"), "no imported stylesheets");
        for attribute in ["href=\"http", "src=\"http", "href=\"//", "src=\"//"] {
            assert!(!INDEX_HTML.contains(attribute), "found a remote reference: {attribute}");
        }
    }

    #[test]
    fn every_error_variant_maps_to_a_bad_request() {
        let cases = [
            AssessmentError::IncompleteSheet { expected: 20, found: 3 },
            AssessmentError::DuplicateAnswer { id: 4 },
            AssessmentError::UnknownQuestion { id: 99 },
            AssessmentError::ChoiceOutOfRange { id: 7, index: 9, available: 4 },
            AssessmentError::MissingAnswer { id: 12 },
        ];
        for case in cases {
            let response = ApiError(case.clone()).into_response();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{case:?}");
        }
    }
}
