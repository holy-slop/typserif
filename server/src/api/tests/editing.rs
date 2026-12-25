use std::sync::Arc;

use axum::http::StatusCode;
use futures_util::future::join_all;
use serde_json::json;
use tokio::sync::RwLock;
use yrs::sync::Awareness;
use yrs::updates::decoder::Decode;
use yrs::{Doc, Transact, Update};

use super::server::TestServer;
use crate::drive::documents::stored_content;
use crate::drive::projects::decode_text_blob;
use crate::realtime::live_documents;

#[tokio::test]
async fn documents_are_created_edited_and_replaced() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&key, "\u{1F600} one two", None).await;

    let edit = json!({ "edits": [{ "from": 3, "to": 6, "expected": "one", "insert": "1" }] });
    let (status, answer) = server.call(&key, "PATCH", &format!("/documents/{id}/text"), edit.clone()).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (_, document) = server.get(&key, &format!("/documents/{id}")).await;
    assert_eq!(document["content"], "\u{1F600} 1 two");
    assert_eq!(document["role"], "owner");
    assert_eq!(document["hash"], answer["hash"]);

    let (status, problem) = server.call(&key, "PATCH", &format!("/documents/{id}/text"), edit).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem["hash"], document["hash"]);

    let replacement = |hash: &serde_json::Value| json!({ "content": "new\r\ntext", "base_hash": hash });
    let (status, _) = server.call(&key, "PUT", &format!("/documents/{id}/text"), replacement(&json!("old"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = server.call(&key, "PUT", &format!("/documents/{id}/text"), replacement(&document["hash"])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(server.get(&key, &format!("/documents/{id}")).await.1["content"], "new\ntext");
}

#[tokio::test]
async fn edits_at_the_same_time_never_overwrite_each_other() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&key, "start", None).await;
    let path = format!("/documents/{id}/text");
    let edit = json!({ "edits": [{ "from": 0, "to": 0, "expected": "", "insert": "x" }] });

    let answers = join_all((0..8).map(|_| server.call(&key, "PATCH", &path, edit.clone()))).await;
    let accepted = answers.iter().filter(|(status, _)| *status == StatusCode::OK).count();
    assert!(answers.iter().all(|(status, _)| [StatusCode::OK, StatusCode::CONFLICT].contains(status)), "{answers:?}");
    assert!(accepted > 1);
    let (_, document) = server.get(&key, &format!("/documents/{id}")).await;
    assert_eq!(document["content"], format!("{}start", "x".repeat(accepted)));
}

#[tokio::test]
async fn edits_reach_open_documents_and_the_database() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&key, "one two", None).await;
    let doc = Doc::new();
    let stored = stored_content(&server.state, &id).await.unwrap();
    doc.transact_mut().apply_update(Update::decode_v1(&stored).unwrap());
    let room = live_documents::document_room(&id);
    live_documents::register(&server.state, &room, Arc::new(RwLock::new(Awareness::new(doc)))).await;

    let edit = json!({ "edits": [{ "from": 4, "to": 7, "expected": "two", "insert": "2" }] });
    let (status, answer) = server.call(&key, "PATCH", &format!("/documents/{id}/text"), edit).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(live_documents::live_text(&server.state, &room).await.unwrap(), "one 2");
    assert_eq!(decode_text_blob(&stored_content(&server.state, &id).await.unwrap()), "one 2");

    let open_document = live_documents::room(&server.state, &room).await.unwrap();
    let open_document = open_document.read().await;
    let shown: Vec<serde_json::Value> = open_document.clients().values().map(|state| serde_json::from_str(state).unwrap()).collect();
    let app = shown.iter().find(|state| state["user"]["isApp"] == true).unwrap();
    assert_eq!(app["user"]["name"], "Robot");
    assert!(app["cursor"]["head"]["item"]["clock"].is_u64());
}

#[tokio::test]
async fn versions_carry_the_key_name_and_can_be_restored() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&key, "first", None).await;
    let (status, saved) = server.call(&key, "POST", &format!("/documents/{id}/versions"), json!({ "label": "Draft" })).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["version"]["via_key"], "Robot");

    let edit = json!({ "edits": [{ "from": 0, "to": 5, "expected": "first", "insert": "second" }] });
    server.call(&key, "PATCH", &format!("/documents/{id}/text"), edit).await;
    let version_id = saved["version"]["id"].as_str().unwrap();
    let (status, _) = server.call(&key, "POST", &format!("/documents/{id}/versions/{version_id}/restore"), json!({})).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(server.get(&key, &format!("/documents/{id}")).await.1["content"], "first");
    assert_eq!(server.get(&key, &format!("/documents/{id}/versions")).await.1.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn checks_try_edits_without_saving_them() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let key = server.add_key(&user, "read,edit").await;
    let id = server.add_document(&key, "= Title", None).await;
    let (status, valid) = server.call(&key, "POST", &format!("/documents/{id}/check"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{valid}");
    assert_eq!(valid, json!({ "valid": true, "pages": 1 }));

    let edits = json!({ "edits": [{ "from": 7, "to": 7, "expected": "", "insert": "\n#missing" }] });
    let (_, invalid) = server.call(&key, "POST", &format!("/documents/{id}/check"), edits).await;
    assert_eq!(invalid["valid"], false);
    assert_eq!(invalid["details"][0]["line"], 2);
    assert_eq!(server.get(&key, &format!("/documents/{id}")).await.1["content"], "= Title");
}
