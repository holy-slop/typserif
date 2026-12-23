use axum::http::StatusCode;
use serde_json::{json, Value};

use super::device::{call, call_in, sign_in_device};
use super::server::TestServer;

fn ids(list: &Value) -> Vec<&str> {
    list.as_array().unwrap_or_else(|| panic!("no list in {list}")).iter().map(|item| item["id"].as_str().unwrap()).collect()
}

async fn add_item(server: &TestServer, id: &str, owner_id: &str, language: &str) {
    server.run("INSERT INTO documents (id, owner_id, title, language) VALUES ($1, $2, 'Paper', $3)", &[id, owner_id, language]).await;
}

#[tokio::test]
async fn one_request_lists_every_folder_and_item() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let token = sign_in_device(&server, &alice).await;
    let folder = server.add_folder(&alice, None).await;
    add_item(&server, "paper", &alice, "typst").await;
    add_item(&server, "sketch", &alice, "drawing").await;
    server.run("UPDATE documents SET folder_id = $1 WHERE id = 'paper'", &[&folder]).await;
    server.run("INSERT INTO projects (id, owner_id, name) VALUES ('thesis', $1, 'Thesis')", &[&alice]).await;

    let (status, list) = call(&server, &token, "GET", "/sync-list", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(ids(&list["folders"]), [folder.as_str()]);
    assert_eq!(ids(&list["documents"]), ["paper"]);
    assert_eq!(ids(&list["projects"]), ["thesis"]);
    assert_eq!(ids(&list["drawings"]), ["sketch"]);
    assert_eq!(list["documents"][0]["folder_id"], json!(folder));
    assert_eq!(list["documents"][0]["name"], "Paper");
}

#[tokio::test]
async fn the_list_holds_only_what_the_device_may_read() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let team = server.add_team(&alice).await;
    let token = sign_in_device(&server, &bob).await;
    add_item(&server, "private", &alice, "typst").await;
    add_item(&server, "shared", &alice, "typst").await;
    server.run("INSERT INTO collaborators (id, document_id, user_id, role) VALUES ('access', 'shared', $1, 'viewer')", &[&bob]).await;

    let (_, own) = call(&server, &token, "GET", "/sync-list", json!({})).await;
    assert!(ids(&own["documents"]).is_empty());
    let (_, shared) = call(&server, &token, "GET", "/sync-list?shared=true", json!({})).await;
    assert_eq!(ids(&shared["documents"]), ["shared"]);
    assert_eq!(call_in(&server, &team, &token, "GET", "/sync-list", json!({})).await.0, StatusCode::FORBIDDEN);
}
