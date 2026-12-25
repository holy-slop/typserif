use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use super::server::TestServer;
use crate::api::key_items::list_choices;
use crate::api::keys::{create_key, list_keys};
use crate::api::limits::overview;
use crate::api::overrides::{self, ApiOverrides};

async fn create(server: &TestServer, user: &str, request: Value) -> Result<Value, (StatusCode, String)> {
    let payload = Json(serde_json::from_value(request).unwrap());
    create_key(State(server.state.clone()), server.jar(user), payload).await.map(|(_, Json(created))| serde_json::to_value(created).unwrap())
}

#[tokio::test]
async fn keys_are_created_with_chosen_items() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let folder = server.add_folder(&alice, None).await;
    let items = json!([{ "kind": "folder", "id": folder }]);

    let created = create(&server, &alice, json!({ "name": "CI", "scopes": ["read", "git"], "items": items, "include_shared": true })).await.unwrap();
    let (status, account) = server.get(created["key"].as_str().unwrap(), "/me").await;
    assert_eq!(status, StatusCode::OK, "{account}");
    assert_eq!(account["key"]["items"], items);
    assert_eq!(account["key"]["include_shared"], true);

    let refused = create(&server, &bob, json!({ "name": "CI", "items": items })).await.unwrap_err();
    assert_eq!(refused.0, StatusCode::NOT_FOUND);
    assert_eq!(create(&server, &alice, json!({ "name": "two\nlines" })).await.unwrap_err().0, StatusCode::BAD_REQUEST);
    assert!(list_keys(State(server.state.clone()), server.jar(&alice)).await.is_ok_and(|keys| keys.0.len() == 1));

    let query = Query(serde_json::from_value(json!({ "q": "fold" })).unwrap());
    let choices = list_choices(State(server.state.clone()), server.jar(&alice), query).await.unwrap();
    assert_eq!(serde_json::to_value(choices.0).unwrap()[0]["id"], folder);
}

#[tokio::test]
async fn one_person_can_have_different_permissions() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    server.run("UPDATE users SET is_admin = 1 WHERE id = $1", &[&alice]).await;
    let key = server.add_key(&alice, "edit").await;
    let overrides = ApiOverrides { allow_edits: Some(false), ..ApiOverrides::default() };
    overrides::save(&server.state, &alice, &overrides).await.unwrap();
    assert_eq!(server.call(&key, "POST", "/documents", json!({ "title": "No" })).await.0, StatusCode::FORBIDDEN);

    let listed = overview(State(server.state.clone()), server.jar(&alice)).await.unwrap();
    let listed = serde_json::to_value(listed.0).unwrap();
    assert_eq!(listed["users"][0]["overrides"]["allow_edits"], false);
    overrides::save(&server.state, &alice, &ApiOverrides::default()).await.unwrap();
    assert_eq!(server.call(&key, "POST", "/documents", json!({ "title": "Yes" })).await.0, StatusCode::CREATED);
}
