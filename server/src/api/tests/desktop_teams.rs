use axum::http::StatusCode;
use serde_json::json;

use super::device::{call, sign_in_device};
use super::server::{id_of, TestServer};

#[tokio::test]
async fn a_device_can_create_change_and_delete_a_team() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let token = sign_in_device(&server, &alice).await;

    let (status, team) = call(&server, &token, "POST", "/teams", json!({ "name": "Lab" })).await;
    assert_eq!(status, StatusCode::CREATED, "{team}");
    assert_eq!(team["role"], "owner");
    let path = format!("/teams/{}", id_of(&team));

    let (status, changed) = call(&server, &token, "PATCH", &path, json!({ "name": "Research lab", "description": "Papers" })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (_, detail) = call(&server, &token, "GET", &path, json!({})).await;
    assert_eq!((&detail["name"], &detail["description"]), (&json!("Research lab"), &json!("Papers")));

    assert_eq!(call(&server, &token, "DELETE", &path, json!({})).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&server, &token, "GET", &path, json!({})).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_device_has_only_the_rights_of_its_user() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let carol = server.add_user("carol").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "member").await;
    let member = sign_in_device(&server, &bob).await;
    let outsider = sign_in_device(&server, &carol).await;
    let path = format!("/teams/{team}");

    assert_eq!(call(&server, &member, "GET", &path, json!({})).await.0, StatusCode::OK);
    assert_eq!(call(&server, &member, "PATCH", &path, json!({ "name": "Mine" })).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&server, &member, "DELETE", &path, json!({})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&server, &outsider, "GET", &path, json!({})).await.0, StatusCode::NOT_FOUND);
    assert_eq!(call(&server, "wrong", "GET", &path, json!({})).await.0, StatusCode::UNAUTHORIZED);
}
