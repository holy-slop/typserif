use axum::http::StatusCode;
use serde_json::{json, Value};

use super::device::{call, call_in, sign_in_device};
use super::server::{id_of, TestServer};

async fn add_document(server: &TestServer, owner_id: &str) -> String {
    let key = server.add_key(owner_id, "edit").await;
    server.add_document(&key, "text", None).await
}

async fn add_package(server: &TestServer, owner_id: &str) {
    server.run("INSERT INTO packages (id, owner_id, namespace, name, visibility) VALUES ('pack', $1, 'space', 'tools', 'private')", &[owner_id]).await;
}

#[tokio::test]
async fn a_device_can_duplicate_and_inspect_a_document() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let token = sign_in_device(&server, &alice).await;
    let outsider = sign_in_device(&server, &bob).await;
    let document = add_document(&server, &alice).await;

    let (status, copy) = call(&server, &token, "POST", &format!("/documents/{document}/duplicate"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{copy}");
    let (status, details) = call(&server, &token, "GET", &format!("/item-info/document/{}", id_of(&copy)), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{details}");
    assert_eq!((&details["name"], &details["your_role"]), (&json!("Report (copy)"), &json!("owner")));

    assert_eq!(call(&server, &outsider, "POST", &format!("/documents/{document}/duplicate"), json!({})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&server, &outsider, "GET", &format!("/item-info/document/{document}"), json!({})).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn team_viewers_cannot_duplicate_team_documents() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "viewer").await;
    let owner = sign_in_device(&server, &alice).await;
    let viewer = sign_in_device(&server, &bob).await;
    let key = server.add_key(&alice, "edit").await;
    let (_, document) = server.call_in(&team, &key, "POST", "/documents", json!({ "title": "Plan", "content": "text" })).await;
    let path = format!("/documents/{}/duplicate", id_of(&document));

    let (status, copy) = call_in(&server, &team, &owner, "POST", &path, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{copy}");
    let (_, details) = call(&server, &owner, "GET", &format!("/item-info/document/{}", id_of(&copy)), json!({})).await;
    assert_eq!(details["owner"]["is_team"], true);
    assert_eq!(call_in(&server, &team, &viewer, "POST", &path, json!({})).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ownership_moves_only_after_the_receiver_accepts() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let sender = sign_in_device(&server, &alice).await;
    let receiver = sign_in_device(&server, &bob).await;
    let document = add_document(&server, &alice).await;
    let offer = json!({ "item_kind": "document", "item_id": document, "to_user_id": bob });
    assert_eq!(call(&server, &sender, "POST", "/transfers", offer.clone()).await.0, StatusCode::BAD_REQUEST);

    server.run("INSERT INTO collaborators (id, document_id, user_id, role) VALUES ('share', $1, $2, 'editor')", &[&document, &bob]).await;
    let (status, transfer) = call(&server, &sender, "POST", "/transfers", offer).await;
    assert_eq!(status, StatusCode::OK, "{transfer}");
    let (_, waiting) = call(&server, &receiver, "GET", "/transfers", json!({})).await;
    assert_eq!(waiting["incoming"][0]["item_id"], json!(document));

    let accept = format!("/transfers/{}/accept", id_of(&transfer));
    assert_eq!(call(&server, &sender, "POST", &accept, json!({})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&server, &receiver, "POST", &accept, json!({})).await.0, StatusCode::NO_CONTENT);
    let (_, details) = call(&server, &receiver, "GET", &format!("/item-info/document/{document}"), json!({})).await;
    assert_eq!(details["owner"]["id"], json!(bob));
}

#[tokio::test]
async fn a_device_manages_its_own_public_links() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let token = sign_in_device(&server, &alice).await;
    let outsider = sign_in_device(&server, &bob).await;
    let document = add_document(&server, &alice).await;
    let path = format!("/public-links/document/{document}");
    let settings = json!({ "slug": "my-report", "pdf_enabled": true, "slides_enabled": false, "speaker_enabled": false });

    assert_ne!(call(&server, &outsider, "PUT", &path, settings.clone()).await.0, StatusCode::OK);
    let (status, link) = call(&server, &token, "PUT", &path, settings).await;
    assert_eq!(status, StatusCode::OK, "{link}");
    let slugs = |answer: &Value| answer["links"].as_array().unwrap().iter().map(|link| link["slug"].clone()).collect::<Vec<_>>();
    assert_eq!(slugs(&call(&server, &token, "GET", "/public-links", json!({})).await.1), [json!("my-report")]);
    assert!(slugs(&call(&server, &outsider, "GET", "/public-links", json!({})).await.1).is_empty());

    assert_eq!(call(&server, &token, "DELETE", &path, json!({})).await.0, StatusCode::NO_CONTENT);
    assert!(slugs(&call(&server, &token, "GET", "/public-links", json!({})).await.1).is_empty());
}

#[tokio::test]
async fn a_device_can_change_snippets() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let token = sign_in_device(&server, &alice).await;
    let outsider = sign_in_device(&server, &bob).await;
    let snippet = |name: &str| json!({ "name": name, "shortcut": "thm", "body": "Theorem", "language": "any" });

    assert_eq!(call(&server, &token, "POST", "/snippets", snippet("First")).await.0, StatusCode::CREATED);
    let (_, saved) = call(&server, &token, "GET", "/snippets", json!({})).await;
    let path = format!("/snippets/{}", id_of(&saved[0]));
    assert_eq!(call(&server, &outsider, "PUT", &path, snippet("Taken")).await.0, StatusCode::FORBIDDEN);
    assert!(call(&server, &token, "PUT", &path, snippet("Second")).await.0.is_success());
    assert_eq!(call(&server, &token, "GET", "/snippets", json!({})).await.1[0]["name"], "Second");
    assert!(call(&server, &token, "DELETE", &path, json!({})).await.0.is_success());
}

#[tokio::test]
async fn only_people_who_can_publish_for_a_team_change_its_package_access() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "viewer").await;
    let owner = sign_in_device(&server, &alice).await;
    let viewer = sign_in_device(&server, &bob).await;
    add_package(&server, &team).await;

    let (status, access) = call(&server, &owner, "PUT", "/packages/pack/access/visibility", json!({ "visibility": "public" })).await;
    assert_eq!(status, StatusCode::OK, "{access}");
    assert_eq!(access["visibility"], "public");
    assert_eq!(call(&server, &viewer, "GET", "/packages/pack/access", json!({})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&server, &viewer, "PUT", "/packages/pack/access/visibility", json!({ "visibility": "private" })).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_device_can_mark_a_drawing_as_a_template() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let token = sign_in_device(&server, &alice).await;
    let drawing = add_document(&server, &alice).await;
    server.run("UPDATE documents SET language = 'drawing' WHERE id = $1", &[&drawing]).await;
    let path = format!("/drawings/{drawing}/template");

    assert_eq!(call(&server, &token, "PUT", &path, json!({})).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&server, &token, "GET", &path, json!({})).await.1, json!(true));
    assert_eq!(call(&server, &token, "GET", "/drawings/templates", json!({})).await.1[0]["id"], json!(drawing));
    assert_eq!(call(&server, &token, "DELETE", &path, json!({})).await.0, StatusCode::NO_CONTENT);
    assert_eq!(call(&server, &token, "GET", &path, json!({})).await.1, json!(false));
}
