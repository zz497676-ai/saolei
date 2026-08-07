//! End-to-end tests over the real `Router`.
//!
//! These drive the service through `tower::ServiceExt::oneshot` rather than
//! binding a socket: no port to collide on, no sleep, no flake.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use nexus_assess::{MIN_REPORT_CHARS, QUESTIONS, QUESTION_COUNT};
use nexus_web::{router, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn get(path: &str) -> (StatusCode, Value) {
    let response = router(AppState::default())
        .oneshot(Request::builder().uri(path).body(Body::empty()).expect("request"))
        .await
        .expect("service call");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn post_report(body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .uri("/api/report")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = router(AppState::default()).oneshot(request).await.expect("service call");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

/// A complete sheet answering every question with the same option.
fn sheet(choice: u8) -> Value {
    json!({
        "answers": QUESTIONS
            .iter()
            .map(|q| json!({ "question_id": q.id, "choice_index": choice }))
            .collect::<Vec<_>>()
    })
}

#[tokio::test]
async fn the_page_is_served_at_the_root() {
    let response = router(AppState::default())
        .oneshot(Request::builder().uri("/").body(Body::empty()).expect("request"))
        .await
        .expect("service call");
    assert_eq!(response.status(), StatusCode::OK);

    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    assert!(content_type.starts_with("text/html"), "got {content_type}");

    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let html = String::from_utf8_lossy(&bytes);
    assert!(html.contains("<title>"));
    assert!(html.contains("三维状态"), "the page should be the assessment, not a placeholder");
}

#[tokio::test]
async fn the_question_bank_is_served_whole() {
    let (status, body) = get("/api/questions").await;
    assert_eq!(status, StatusCode::OK);

    let questions = body["questions"].as_array().expect("questions array");
    assert_eq!(questions.len(), QUESTION_COUNT);
    assert_eq!(body["axes"].as_array().map(Vec::len), Some(3));
    assert!(body["disclaimer"].as_str().is_some_and(|d| d.contains("不能替代")));

    for q in questions {
        assert!(q["prompt"].as_str().is_some_and(|p| !p.is_empty()));
        assert_eq!(q["options"].as_array().map(Vec::len), Some(4));
        // Weights are how the score is computed. They travel to the client only
        // because the bank is a single struct; what matters is that the client
        // cannot *submit* one — see `the_client_cannot_dictate_its_own_score`.
        assert!(q["dimension"].as_str().is_some());
    }
}

#[tokio::test]
async fn a_complete_sheet_yields_a_full_report() {
    let (status, body) = post_report(sheet(2)).await;
    assert_eq!(status, StatusCode::OK, "body was {body}");

    let report = &body["report"];
    assert!(report["personality_type"].as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(report["sections"].as_array().map(Vec::len), Some(7));
    assert_eq!(report["action_plan"].as_array().map(Vec::len), Some(6));
    assert!(report["disclaimer"].as_str().is_some_and(|d| d.contains("不能替代")));

    for axis in ["emotion", "social", "energy"] {
        let score = report["scores"][axis].as_u64().expect(axis);
        assert!(score <= 100, "{axis} was {score}");
    }

    let count = body["char_count"].as_u64().unwrap_or(0) as usize;
    assert!(count >= MIN_REPORT_CHARS, "report was only {count} characters");
    assert_eq!(body["min_chars"].as_u64(), Some(MIN_REPORT_CHARS as u64));
    assert!(body["markdown"].as_str().is_some_and(|m| m.contains("## 行动清单")));
}

#[tokio::test]
async fn scoring_happens_on_the_server() {
    // Same shape of request, different answers -> different verdict. If the
    // client were trusted for anything beyond "which button", these would match.
    let (_, low) = post_report(sheet(0)).await;
    let (_, high) = post_report(sheet(3)).await;
    assert_ne!(low["report"]["personality_type"], high["report"]["personality_type"]);
    assert_eq!(low["report"]["scores"]["emotion"], json!(0));
    assert_eq!(high["report"]["scores"]["emotion"], json!(100));
}

#[tokio::test]
async fn the_client_cannot_dictate_its_own_score() {
    // Extra fields a hopeful client might send are ignored: the request type
    // only has `question_id` and `choice_index`.
    let payload = json!({
        "answers": QUESTIONS
            .iter()
            .map(|q| json!({ "question_id": q.id, "choice_index": 0, "score": 100, "weight": 99 }))
            .collect::<Vec<_>>()
    });
    let (status, body) = post_report(payload).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["report"]["scores"]["emotion"], json!(0), "injected score must be ignored");
}

#[tokio::test]
async fn malformed_submissions_get_a_400_naming_the_question() {
    let cases = [
        (json!({ "answers": [] }), None),
        (
            json!({ "answers": QUESTIONS.iter().map(|q| json!({
                "question_id": if q.id == 5 { 99 } else { q.id }, "choice_index": 0
            })).collect::<Vec<_>>() }),
            Some(99),
        ),
        (
            json!({ "answers": QUESTIONS.iter().map(|q| json!({
                "question_id": q.id, "choice_index": if q.id == 3 { 9 } else { 0 }
            })).collect::<Vec<_>>() }),
            Some(3),
        ),
    ];

    for (payload, expected_id) in cases {
        let (status, body) = post_report(payload).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body was {body}");
        assert!(body["error"].as_str().is_some_and(|e| !e.is_empty()));
        assert_eq!(body["expected_questions"].as_u64(), Some(QUESTION_COUNT as u64));
        assert_eq!(
            body["question_id"].as_u64().map(|v| v as u8),
            expected_id,
            "the page needs to know which question to scroll to"
        );
    }
}

#[tokio::test]
async fn the_same_submission_is_byte_identical_across_requests() {
    let (_, first) = post_report(sheet(1)).await;
    let (_, second) = post_report(sheet(1)).await;
    assert_eq!(first, second, "the delivery path must stay deterministic");
}

#[tokio::test]
async fn health_reports_the_bank_size() {
    let (status, body) = get("/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], json!("ok"));
    assert_eq!(body["questions"].as_u64(), Some(QUESTION_COUNT as u64));
}
