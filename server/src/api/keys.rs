use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    api::models::{ApiKeyView, CreateApiKeyRequest},
    AppState,
};
use crate::api::authentication::effective_rate_limit;
use crate::api::new_key::{CreatedKey, KeyPlan};
use crate::db::sql;

fn get_user_id(jar: &SignedCookieJar) -> Option<String> {
    jar.get("session_user_id").map(|c| c.value().to_string())
}

pub fn hash_key(key: &str) -> String {
    crate::security::hashing::sha256_hex(key.as_bytes())
}

pub fn generate_api_key() -> String {
    format!(
        "td_{}{}",
        Uuid::new_v4().to_string().replace("-", ""),
        Uuid::new_v4().to_string().replace("-", "")
    )
}

pub async fn list_keys(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<ApiKeyView>>, (StatusCode, String)> {
    let user_id = get_user_id(&jar)
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;

    let account_rate_limit = crate::api::limits::effective_limits(&state, &user_id).await.rate_limit;
    let mut keys = sqlx::query_as::<_, ApiKeyView>(
        sql("SELECT id, name, key_prefix, created_at, last_used_at, rate_limit, scopes, expires_at, include_shared, limited_items FROM api_keys WHERE user_id = $1 ORDER BY created_at DESC")
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    for key in &mut keys {
        key.custom_rate_limit = (key.rate_limit > 0).then_some(key.rate_limit);
        key.rate_limit = effective_rate_limit(key.rate_limit, account_rate_limit);
    }

    Ok(Json(keys))
}

pub async fn create_key(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateApiKeyRequest>,
) -> Result<(StatusCode, Json<CreatedKey>), (StatusCode, String)> {
    let user_id = get_user_id(&jar)
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;

    let plan = KeyPlan::checked(&state, &user_id, payload).await?;
    let created = plan.create(&state, &user_id).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn regenerate_key(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Path(key_id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = get_user_id(&jar)
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;

    let row: Option<(String,)> = sqlx::query_as(
        sql("SELECT name FROM api_keys WHERE id = $1 AND user_id = $2")
    )
    .bind(&key_id)
    .bind(&user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let (name,) = row.ok_or((StatusCode::NOT_FOUND, "API key not found".to_string()))?;

    let new_key = generate_api_key();
    let new_hash = hash_key(&new_key);
    let new_prefix = new_key[..11].to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        sql("UPDATE api_keys SET key_hash = $1, key_prefix = $2, created_at = $3, last_used_at = NULL WHERE id = $4 AND user_id = $5")
    )
    .bind(&new_hash)
    .bind(&new_prefix)
    .bind(&now)
    .bind(&key_id)
    .bind(&user_id)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(serde_json::json!({
        "id": key_id,
        "name": name,
        "key": new_key,
        "prefix": new_prefix,
        "created_at": now,
        "rate_limit": crate::api::limits::effective_limits(&state, &user_id).await.rate_limit,
    })))
}

pub async fn delete_key(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Path(key_id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user_id = get_user_id(&jar)
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;

    let result = sqlx::query(sql("DELETE FROM api_keys WHERE id = $1 AND user_id = $2"))
        .bind(&key_id)
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "API key not found".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
