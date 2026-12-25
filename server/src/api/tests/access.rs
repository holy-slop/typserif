use axum::http::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

use super::server::{KeyOptions, TestServer};
use crate::api::key_items::{KeyItem, KeyItemKind};
use crate::api::overrides::{self, ApiOverrides};

fn ids(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["id"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn unknown_keys_and_missing_scopes_are_refused() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "render").await;
    assert_eq!(server.get("td_wrong", "/me").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(server.get(&key, "/documents").await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.get(&key, "/me").await.0, StatusCode::OK);

    let overrides = ApiOverrides { allow_edits: Some(false), ..ApiOverrides::default() };
    overrides::save(&server.state, &user, &overrides).await.unwrap();
    let editor = server.add_key(&user, "edit").await;
    assert_eq!(server.call(&editor, "POST", "/documents", json!({ "title": "No" })).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_key_for_one_folder_reaches_nothing_else() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let folder = server.add_folder(&user, None).await;
    let subfolder = server.add_folder(&user, Some(&folder)).await;
    let other_folder = server.add_folder(&user, None).await;
    let full_key = server.add_key(&user, "read,edit").await;
    let inside = server.add_document(&full_key, "apple inside", Some(&subfolder)).await;
    let outside = server.add_document(&full_key, "apple outside", Some(&other_folder)).await;
    let items = Some(vec![KeyItem { kind: KeyItemKind::Folder, id: folder.clone() }]);
    let key = server.add_key_with(&user, "read,edit,render,review", KeyOptions { items, ..KeyOptions::default() }).await;

    assert_eq!(server.get(&key, &format!("/documents/{inside}")).await.0, StatusCode::OK);
    assert_eq!(ids(&server.get(&key, "/documents").await.1), [inside.as_str()]);
    assert_eq!(ids(&server.get(&key, "/search?q=apple").await.1), [inside.as_str()]);
    assert_eq!(server.get(&key, "/folders").await.1.as_array().unwrap().len(), 2);
    for (method, path) in [("GET", ""), ("GET", "/versions"), ("GET", "/comments"), ("POST", "/render"), ("POST", "/check")] {
        let (status, _) = server.call(&key, method, &format!("/documents/{outside}{path}"), json!({})).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
    }

    let create = |folder_id: Option<&str>| json!({ "title": "New", "folder_id": folder_id });
    assert_eq!(server.call(&key, "POST", "/documents", create(None)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.call(&key, "POST", "/documents", create(Some(&other_folder))).await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.call(&key, "POST", "/documents", create(Some(&subfolder))).await.0, StatusCode::CREATED);
}

#[tokio::test]
async fn a_limited_key_cannot_read_other_files_by_compiling() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let full_key = server.add_key(&user, "read,edit,render").await;
    let (status, uploaded) = server.upload(&full_key, "/files", "secret.txt", "hidden").await;
    assert_eq!(status, StatusCode::CREATED, "{uploaded}");
    let id = server.add_document(&full_key, "#read(\"secret.txt\")", None).await;
    let items = Some(vec![KeyItem { kind: KeyItemKind::Document, id: id.clone() }]);
    let key = server.add_key_with(&user, "read,edit,render", KeyOptions { items, ..KeyOptions::default() }).await;

    let check = format!("/documents/{id}/check");
    assert_eq!(server.call(&full_key, "POST", &check, json!({})).await.1["valid"], true);
    assert_eq!(server.call(&key, "POST", &check, json!({})).await.1["valid"], false);
    let code = json!({ "code": "#read(\"secret.txt\")" });
    assert_eq!(server.call(&full_key, "POST", "/typst/check", code.clone()).await.1["valid"], true);
    assert_eq!(server.call(&key, "POST", "/typst/check", code).await.1["valid"], false);
    assert_eq!(server.get(&key, "/files").await.1, json!([]));
}

#[tokio::test]
async fn shared_items_need_a_key_that_includes_them() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let alice_key = server.add_key(&alice, "edit").await;
    let folder = server.add_folder(&alice, None).await;
    let shared = server.add_document(&alice_key, "shared", None).await;
    let in_folder = server.add_document(&alice_key, "in a folder", Some(&folder)).await;
    let public = server.add_document(&alice_key, "public", None).await;
    let share = Uuid::new_v4().to_string();
    server.run("INSERT INTO collaborators (id, document_id, user_id, role) VALUES ($1, $2, $3, 'viewer')", &[&share, &shared, &bob]).await;
    server.run("INSERT INTO folder_collaborators (id, folder_id, user_id, role) VALUES ($1, $2, $3, 'editor')", &[&share, &folder, &bob]).await;
    server.run("UPDATE documents SET public_role = 'editor' WHERE id = $1", &[&public]).await;

    let plain = server.add_key(&bob, "read,edit").await;
    let sharing = server.add_key_with(&bob, "read,edit", KeyOptions { include_shared: true, ..KeyOptions::default() }).await;
    assert_eq!(server.get(&plain, &format!("/documents/{shared}")).await.0, StatusCode::NOT_FOUND);
    assert_eq!(server.get(&plain, "/shared").await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.get(&sharing, &format!("/documents/{shared}")).await.1["role"], "viewer");
    assert_eq!(server.get(&sharing, &format!("/documents/{public}")).await.0, StatusCode::NOT_FOUND);
    assert_eq!(server.get(&sharing, "/shared").await.1["documents"].as_array().unwrap().len(), 2);

    let edit = json!({ "edits": [{ "from": 0, "to": 0, "expected": "", "insert": "x" }] });
    assert_eq!(server.call(&sharing, "PATCH", &format!("/documents/{shared}/text"), edit.clone()).await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.call(&sharing, "PATCH", &format!("/documents/{in_folder}/text"), edit).await.0, StatusCode::OK);
}

#[tokio::test]
async fn team_roles_apply_to_keys() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let eve = server.add_user("eve").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "viewer").await;
    let alice_key = server.add_key(&alice, "read,edit").await;
    let bob_key = server.add_key(&bob, "read,edit,render").await;
    let eve_key = server.add_key(&eve, "read").await;

    let (status, created) = server.call_in(&team, &alice_key, "POST", "/documents", json!({ "title": "Plan", "content": "text" })).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let path = format!("/documents/{}", created["id"].as_str().unwrap());
    assert_eq!(server.call_in(&team, &bob_key, "GET", &path, json!({})).await.1["role"], "viewer");
    assert_eq!(server.call_in(&team, &bob_key, "POST", &format!("{path}/check"), json!({})).await.1["valid"], true);
    assert_eq!(server.call_in(&team, &bob_key, "POST", "/documents", json!({ "title": "No" })).await.0, StatusCode::FORBIDDEN);
    assert_eq!(server.get(&bob_key, &path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(server.call_in(&team, &eve_key, "GET", &path, json!({})).await.0, StatusCode::FORBIDDEN);
}
