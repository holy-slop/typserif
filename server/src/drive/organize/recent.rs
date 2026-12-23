use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::item_kind::{can_open, require_open, ItemKind};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const KEPT_PER_USER: i64 = 50;
const DEFAULT_LIMIT: usize = 6;
const MAX_LIMIT: usize = 24;

#[derive(Deserialize)]
pub struct RecentQuery {
    pub limit: Option<usize>,
    #[serde(default)]
    pub include_files: bool,
}

#[derive(Serialize)]
pub struct RecentItem {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    pub owner_id: String,
    pub opened_at: String,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn record_opened(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, item_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let kind = ItemKind::parse(&kind)?;
    if kind == ItemKind::Folder {
        return Err((StatusCode::BAD_REQUEST, "Folders are not remembered".to_string()));
    }
    require_open(&state, kind, &item_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(&user_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO recent_items (user_id, item_kind, item_id, opened_at) VALUES ($1, $2, $3, $4)"))
        .bind(&user_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .bind(crate::db::timestamp_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    trim_history(&state, &user_id).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn trim_history(state: &AppState, user_id: &str) {
    let stale = sqlx::query_as::<_, (String, String)>(sql(
        "SELECT item_kind, item_id FROM recent_items WHERE user_id = $1 ORDER BY opened_at DESC LIMIT 1000 OFFSET $2",
    ))
    .bind(user_id)
    .bind(KEPT_PER_USER)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (kind, item_id) in stale {
        let _ = sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
            .bind(user_id)
            .bind(&kind)
            .bind(&item_id)
            .execute(&state.db)
            .await;
    }
}

#[derive(sqlx::FromRow)]
struct RecentRow {
    item_kind: String,
    item_id: String,
    opened_at: String,
    name: String,
    language: Option<String>,
    mime_type: Option<String>,
    owner_id: String,
}

const RECENT_ROWS: &str = "SELECT r.item_kind, r.item_id, r.opened_at, COALESCE(d.title, p.name, f.name) AS name, \
     d.language, f.mime_type, COALESCE(d.owner_id, p.owner_id, f.owner_id) AS owner_id \
     FROM recent_items r \
     LEFT JOIN documents d ON r.item_kind = 'document' AND d.id = r.item_id AND d.deleted_at IS NULL \
     LEFT JOIN projects p ON r.item_kind = 'project' AND p.id = r.item_id AND p.deleted_at IS NULL \
     LEFT JOIN files f ON r.item_kind = 'file' AND f.id = r.item_id AND f.deleted_at IS NULL \
     WHERE r.user_id = $1 AND COALESCE(d.id, p.id, f.id) IS NOT NULL ORDER BY r.opened_at DESC";

pub async fn list_recent(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Query(query): Query<RecentQuery>,
) -> Result<Json<Vec<RecentItem>>, ApiError> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let rows = sqlx::query_as::<_, RecentRow>(sql(RECENT_ROWS))
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?;

    let mut items = Vec::new();
    for row in rows {
        if items.len() >= limit {
            break;
        }
        let Ok(kind) = ItemKind::parse(&row.item_kind) else { continue };
        if kind == ItemKind::File && !query.include_files {
            continue;
        }
        if row.owner_id != user_id && !can_open(&state, kind, &row.item_id, &user_id).await {
            continue;
        }
        items.push(RecentItem {
            kind: kind.as_str(),
            id: row.item_id,
            name: row.name,
            language: row.language,
            mime_type: row.mime_type,
            owner_id: row.owner_id,
            opened_at: row.opened_at,
        });
    }
    Ok(Json(items))
}

pub async fn clear_recent(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<StatusCode, ApiError> {
    sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1"))
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}
