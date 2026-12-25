use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::Json;
use futures_util::future::join_all;
use serde_json::{json, Value};

use super::server::TestServer;
use crate::api::connect_codes::create_code;
use crate::api::overrides::{self, ApiOverrides};

async fn code(server: &TestServer, user: &str, request: Value) -> Result<String, StatusCode> {
    let request = Json(serde_json::from_value(request).unwrap());
    let answer = create_code(State(server.state.clone()), server.jar(user), request).await;
    answer.map(|Json(created)| created.code).map_err(|(status, _)| status)
}

async fn connect(server: &TestServer, code: &str) -> (StatusCode, Value) {
    let body = Body::from(json!({ "code": code }).to_string());
    server.send(Request::builder().method("POST").uri("/v1/connect").header("Content-Type", "application/json").body(body).unwrap()).await
}

#[tokio::test]
async fn a_code_becomes_one_limited_key() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let folder = server.add_folder(&user, None).await;
    let request = json!({ "name": "Agent", "scopes": ["read", "review"], "expires_in_days": 30, "items": [{ "kind": "folder", "id": folder }] });
    let code = code(&server, &user, request).await.unwrap();

    let (status, connection) = connect(&server, &code.to_lowercase().replace('-', " ")).await;
    assert_eq!(status, StatusCode::CREATED, "{connection}");
    assert_eq!((&connection["username"], &connection["scopes"]), (&json!("alice"), &json!(["read", "review"])));
    assert!(connection["expires_at"].is_string());
    let key = connection["key"].as_str().unwrap();
    let (_, account) = server.get(key, "/me").await;
    assert_eq!(account["key"]["items"][0]["id"], folder);
    assert_eq!(server.call(key, "POST", "/documents", json!({ "title": "No" })).await.0, StatusCode::FORBIDDEN);

    assert_eq!(connect(&server, &code).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_code_used_twice_at_once_gives_one_key() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let code = code(&server, &user, json!({ "name": "Agent" })).await.unwrap();
    let answers = join_all((0..4).map(|_| connect(&server, &code))).await;
    assert_eq!(answers.iter().filter(|(status, _)| *status == StatusCode::CREATED).count(), 1);
}

#[tokio::test]
async fn old_and_replaced_codes_do_not_work() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let first = code(&server, &user, json!({ "name": "First" })).await.unwrap();
    let second = code(&server, &user, json!({ "name": "Second" })).await.unwrap();
    assert_eq!(connect(&server, &first).await.0, StatusCode::UNAUTHORIZED);
    server.run("UPDATE api_connect_codes SET expires_at = $1", &["2020-01-01 00:00:00"]).await;
    assert_eq!(connect(&server, &second).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn permissions_count_when_the_code_is_used() {
    let server = TestServer::start().await;
    let user = server.add_user("alice").await;
    let request = json!({ "name": "Agent", "scopes": ["edit"] });
    let approved = code(&server, &user, request.clone()).await.unwrap();
    let overrides = ApiOverrides { allow_edits: Some(false), ..ApiOverrides::default() };
    overrides::save(&server.state, &user, &overrides).await.unwrap();
    assert_eq!(connect(&server, &approved).await.0, StatusCode::FORBIDDEN);
    assert_eq!(code(&server, &user, request).await.unwrap_err(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn guessing_codes_is_stopped() {
    let server = TestServer::start().await;
    let mut last = StatusCode::OK;
    for _ in 0..100 {
        last = connect(&server, "AAAA-AAAA").await.0;
        if last == StatusCode::TOO_MANY_REQUESTS {
            break;
        }
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}
