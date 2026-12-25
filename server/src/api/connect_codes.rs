use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::keys::hash_key;
use super::models::CreateApiKeyRequest;
use super::new_key::KeyPlan;
use crate::accounts::client_info::ClientInfo;
use crate::accounts::one_time_codes;
use crate::db::sql;
use crate::http::server_errors::hidden;
use crate::AppState;

const GUARD_SCOPE: &str = "api-connect-code";

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct ConnectCode {
    pub code: String,
    pub expires_in_seconds: i64,
}

#[derive(Deserialize)]
pub struct ConnectRequest {
    pub code: String,
}

#[derive(Serialize)]
pub struct Connection {
    pub key: String,
    pub name: String,
    pub username: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<String>,
}

struct ApprovedConnection {
    user_id: String,
    request: CreateApiKeyRequest,
}

fn timestamp(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn refused() -> ApiError {
    (StatusCode::UNAUTHORIZED, "This code is wrong, was already used or has expired. Create a new one.".to_string())
}

pub async fn create_code(State(state): State<AppState>, jar: SignedCookieJar, Json(request): Json<CreateApiKeyRequest>) -> Result<Json<ConnectCode>, ApiError> {
    let user_id = jar
        .get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;
    let stored_request = serde_json::to_string(&request).map_err(hidden)?;
    KeyPlan::checked(&state, &user_id, request).await?;

    let now = Utc::now();
    sqlx::query(sql("DELETE FROM api_connect_codes WHERE user_id = $1 OR expires_at <= $2"))
        .bind(&user_id)
        .bind(timestamp(now))
        .execute(&state.db)
        .await
        .map_err(hidden)?;
    let code = one_time_codes::generate();
    sqlx::query(sql("INSERT INTO api_connect_codes (id, user_id, code_hash, request, created_at, expires_at) VALUES ($1, $2, $3, $4, $5, $6)"))
        .bind(Uuid::new_v4().to_string())
        .bind(&user_id)
        .bind(hash_key(&code))
        .bind(stored_request)
        .bind(timestamp(now))
        .bind(timestamp(now + TimeDelta::minutes(one_time_codes::LIFETIME_MINUTES)))
        .execute(&state.db)
        .await
        .map_err(hidden)?;
    Ok(Json(ConnectCode { code: one_time_codes::display(&code), expires_in_seconds: one_time_codes::LIFETIME_MINUTES * 60 }))
}

async fn redeem(state: &AppState, code: &str) -> Result<Option<ApprovedConnection>, ApiError> {
    let found = sqlx::query_as::<_, (String, String, String)>(sql("SELECT id, user_id, request FROM api_connect_codes WHERE code_hash = $1 AND expires_at > $2"))
        .bind(hash_key(code))
        .bind(timestamp(Utc::now()))
        .fetch_optional(&state.db)
        .await
        .map_err(hidden)?;
    let Some((id, user_id, request)) = found else {
        return Ok(None);
    };
    let removed = sqlx::query(sql("DELETE FROM api_connect_codes WHERE id = $1")).bind(id).execute(&state.db).await.map_err(hidden)?.rows_affected();
    if removed == 0 {
        return Ok(None);
    }
    Ok(Some(ApprovedConnection { user_id, request: serde_json::from_str(&request).map_err(hidden)? }))
}

pub async fn connect(State(state): State<AppState>, client: ClientInfo, Json(payload): Json<ConnectRequest>) -> Result<(StatusCode, Json<Connection>), ApiError> {
    state.login_guard.ensure_allowed(GUARD_SCOPE, &client.ip_address, &client.ip_address)?;
    let Some(ApprovedConnection { user_id, request }) = redeem(&state, &one_time_codes::normalize(&payload.code)).await? else {
        let settings = crate::accounts::auth_settings::load(&state).await;
        state.login_guard.record_failure(GUARD_SCOPE, &client.ip_address, &client.ip_address, settings.lockout_rules());
        return Err(refused());
    };
    state.login_guard.record_success(GUARD_SCOPE, &client.ip_address);

    let (username,) = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(hidden)?
        .ok_or_else(refused)?;
    let created = KeyPlan::checked(&state, &user_id, request).await?.create(&state, &user_id).await?;
    crate::admin::audit::record(&state, &user_id, &client, "api_key.connect", &created.id, &format!("API key {}", created.name)).await;
    Ok((
        StatusCode::CREATED,
        Json(Connection {
            key: created.key,
            name: created.name,
            username,
            scopes: created.scopes.split(',').map(str::to_string).collect(),
            expires_at: created.expires_at,
        }),
    ))
}
