use axum::http::StatusCode;
use serde_json::json;

use super::server::{id_of, TestServer};

#[tokio::test]
async fn comments_are_placed_answered_and_resolved() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "edit,review").await;
    let id = server.add_document(&key, "h\u{e9} one two", None).await;
    let comments = format!("/documents/{id}/comments");

    let (status, comment) = server.call(&key, "POST", &comments, json!({ "quote": "one", "content": "Why?" })).await;
    assert_eq!(status, StatusCode::CREATED, "{comment}");
    assert_eq!(comment["via_key"], "Robot");
    let comment_id = id_of(&comment);
    let (status, _) = server.call(&key, "POST", &format!("/comments/{comment_id}/replies"), json!({ "content": "Because" })).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, listed) = server.get(&key, &comments).await;
    assert_eq!((&listed[0]["from"], &listed[0]["to"]), (&json!(3), &json!(6)));
    assert_eq!(listed.as_array().unwrap().len(), 2);

    let (status, _) = server.call(&key, "PATCH", &format!("/comments/{comment_id}"), json!({ "resolved": true })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(server.get(&key, &format!("{comments}?status=open")).await.1, json!([]));
    let (status, _) = server.call(&key, "DELETE", &format!("/comments/{comment_id}"), json!({})).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_review_key_suggests_and_an_edit_key_accepts() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let reviewer = server.add_key(&user, "review").await;
    let editor = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&editor, "one two", None).await;

    let suggestion = json!({ "quote": "two", "replacement": "2" });
    let (status, created) = server.call(&reviewer, "POST", &format!("/documents/{id}/suggestions"), suggestion).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let path = format!("/suggestions/{}", id_of(&created));
    assert_eq!(server.call(&reviewer, "PATCH", &path, json!({ "status": "accepted" })).await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.call(&reviewer, "POST", "/documents", json!({ "title": "No" })).await.0, StatusCode::FORBIDDEN);

    let (status, accepted) = server.call(&editor, "PATCH", &path, json!({ "status": "accepted" })).await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
    assert_eq!(server.get(&editor, &format!("/documents/{id}")).await.1["content"], "one 2");
    assert_eq!(server.call(&editor, "PATCH", &path, json!({ "status": "accepted" })).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_failed_accept_leaves_the_suggestion_open() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit,review").await;
    let id = server.add_document(&key, "one two", None).await;
    let suggestions = format!("/documents/{id}/suggestions");
    let (_, created) = server.call(&key, "POST", &suggestions, json!({ "quote": "two", "replacement": "2" })).await;
    let edit = json!({ "edits": [{ "from": 5, "to": 6, "expected": "w", "insert": "W" }] });
    server.call(&key, "PATCH", &format!("/documents/{id}/text"), edit).await;

    let (status, _) = server.call(&key, "PATCH", &format!("/suggestions/{}", id_of(&created)), json!({ "status": "accepted" })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(server.get(&key, &format!("{suggestions}?status=pending")).await.1.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn reviews_of_other_people_look_unknown() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let alice_key = server.add_key(&alice, "edit,review").await;
    let bob_key = server.add_key(&bob, "edit,review").await;
    let id = server.add_document(&alice_key, "text", None).await;
    let (_, comment) = server.call(&alice_key, "POST", &format!("/documents/{id}/comments"), json!({ "content": "Hi" })).await;

    let change = json!({ "resolved": true });
    let hidden = server.call(&bob_key, "PATCH", &format!("/comments/{}", id_of(&comment)), change.clone()).await;
    let unknown = server.call(&bob_key, "PATCH", "/comments/unknown", change).await;
    assert_eq!(hidden.0, StatusCode::NOT_FOUND);
    assert_eq!(hidden, unknown);
}
