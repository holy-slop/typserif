use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::Value;

use super::server::TestServer;
use crate::desktop::hash_token;

pub async fn sign_in_device(server: &TestServer, user_id: &str) -> String {
    let token = format!("tdd_{user_id}");
    server
        .run(
            "INSERT INTO device_tokens (id, user_id, name, token_hash, created_at) VALUES ($1, $2, 'Laptop', $3, $4)",
            &[user_id, user_id, &hash_token(&token), &crate::db::timestamp_now()],
        )
        .await;
    token
}

pub async fn call_in(server: &TestServer, workspace: &str, token: &str, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/desktop{path}"))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-Workspace", workspace)
        .header("Content-Type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    server.send(request).await
}

pub async fn call(server: &TestServer, token: &str, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    call_in(server, "personal", token, method, path, body).await
}
