use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use axum_extra::extract::cookie::{Cookie, Key, SignedCookieJar};
use serde_json::{json, Value};
use tempfile::TempDir;
use tower::ServiceExt;
use uuid::Uuid;

use crate::api::key_items::{self, KeyItem};
use crate::api::keys::hash_key;
use crate::db::sql;
use crate::AppState;

const MAX_ANSWER_BYTES: usize = 10 * 1024 * 1024;

pub struct TestServer {
    pub state: AppState,
    router: Router,
    _folder: TempDir,
}

#[derive(Default)]
pub struct KeyOptions {
    pub include_shared: bool,
    pub items: Option<Vec<KeyItem>>,
}

impl TestServer {
    pub async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let state = AppState::new(crate::db::test_pool(folder.path()).await, Key::generate());
        let settings = ["api.allow_review", "api.allow_edits", "api.allow_shared", "api.allow_git"].map(|key| (key, "true".to_string()));
        crate::admin::site_settings::save_settings(&state, &settings).await.unwrap();
        let limits = ["api.rate_limit", "api.write_rate_limit"].map(|key| (key, "10000".to_string()));
        crate::admin::site_settings::save_settings(&state, &limits).await.unwrap();
        Self { router: crate::http::routes::build_router(state.clone()), state, _folder: folder }
    }

    pub async fn run(&self, statement: &'static str, values: &[&str]) {
        let mut query = sqlx::query(sql(statement));
        for value in values {
            query = query.bind(value.to_string());
        }
        query.execute(&self.state.db).await.unwrap();
    }

    pub async fn add_user(&self, name: &str) -> String {
        let id = Uuid::new_v4().to_string();
        self.run("INSERT INTO users (id, username, password_hash) VALUES ($1, $2, 'none')", &[&id, name]).await;
        id
    }

    pub async fn add_team(&self, owner_id: &str) -> String {
        let id = Uuid::new_v4().to_string();
        self.run("INSERT INTO users (id, username, password_hash, account_kind) VALUES ($1, $2, 'none', 'team')", &[&id, &id]).await;
        self.run("INSERT INTO teams (id, name) VALUES ($1, 'Team')", &[&id]).await;
        self.add_member(&id, owner_id, "owner").await;
        id
    }

    pub async fn add_member(&self, team_id: &str, user_id: &str, role: &str) {
        self.run("INSERT INTO team_members (team_id, user_id, role) VALUES ($1, $2, $3)", &[team_id, user_id, role]).await;
    }

    pub async fn add_folder(&self, owner_id: &str, parent_id: Option<&str>) -> String {
        let id = Uuid::new_v4().to_string();
        self.run("INSERT INTO folders (id, owner_id, name) VALUES ($1, $2, 'Folder')", &[&id, owner_id]).await;
        if let Some(parent_id) = parent_id {
            self.run("UPDATE folders SET parent_id = $1 WHERE id = $2", &[parent_id, &id]).await;
        }
        id
    }

    pub async fn add_key(&self, user_id: &str, scopes: &str) -> String {
        self.add_key_with(user_id, scopes, KeyOptions::default()).await
    }

    pub async fn add_key_with(&self, user_id: &str, scopes: &str, options: KeyOptions) -> String {
        let id = Uuid::new_v4().to_string();
        let token = format!("td_{id}");
        self.run(
            "INSERT INTO api_keys (id, user_id, name, key_hash, key_prefix, scopes) VALUES ($1, $2, 'Robot', $3, 'td_', $4)",
            &[&id, user_id, &hash_key(&token), scopes],
        )
        .await;
        if options.include_shared {
            self.run("UPDATE api_keys SET include_shared = 1 WHERE id = $1", &[&id]).await;
        }
        if let Some(items) = options.items {
            self.run("UPDATE api_keys SET limited_items = 1 WHERE id = $1", &[&id]).await;
            let mut connection = self.state.db.acquire().await.unwrap();
            key_items::store(&mut connection, &id, &items.into_iter().collect()).await.unwrap();
        }
        token
    }

    pub fn jar(&self, user_id: &str) -> SignedCookieJar {
        SignedCookieJar::new(self.state.key.clone()).add(Cookie::new("session_user_id", user_id.to_string()))
    }

    pub async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), MAX_ANSWER_BYTES).await.unwrap();
        let answer = serde_json::from_slice(&body).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&body).into_owned()));
        (status, answer)
    }

    pub async fn call_in(&self, workspace: &str, token: &str, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(format!("/v1{path}"))
            .header("Authorization", format!("Bearer {token}"))
            .header("X-Workspace", workspace)
            .header("Content-Type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    pub async fn call(&self, token: &str, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.call_in("personal", token, method, path, body).await
    }

    pub async fn get(&self, token: &str, path: &str) -> (StatusCode, Value) {
        self.call(token, "GET", path, json!({})).await
    }

    pub async fn upload(&self, token: &str, path: &str, name: &str, content: &str) -> (StatusCode, Value) {
        let body = format!(
            "--edge\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n{content}\r\n--edge--\r\n"
        );
        let request = Request::builder()
            .method("POST")
            .uri(format!("/v1{path}"))
            .header("Authorization", format!("Bearer {token}"))
            .header("Content-Type", "multipart/form-data; boundary=edge")
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }

    pub async fn add_document(&self, token: &str, content: &str, folder_id: Option<&str>) -> String {
        let (status, created) = self.call(token, "POST", "/documents", json!({ "title": "Report", "content": content, "folder_id": folder_id })).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        id_of(&created)
    }
}

pub fn id_of(value: &Value) -> String {
    value["id"].as_str().unwrap_or_else(|| panic!("no id in {value}")).to_string()
}
