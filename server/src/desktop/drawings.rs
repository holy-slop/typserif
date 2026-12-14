use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;

use super::documents::CloudDocument;
use super::spaces::readable_space;
use super::authenticate;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);
type SharedRow = (String, String, Option<String>, String, String, Option<String>);
type OwnedRow = (String, String, Option<String>, String, Option<String>);

#[derive(Deserialize)]
pub struct DrawingQuery {
    folder_id: Option<String>,
    shared: Option<bool>,
}

fn shared_documents(rows: Vec<SharedRow>) -> Vec<CloudDocument> {
    rows.into_iter()
        .map(|(id, title, folder_id, updated_at, role, thumbnail_svg)| CloudDocument { id, title, folder_id, role, updated_at, thumbnail_svg })
        .collect()
}

fn owned_documents(rows: Vec<OwnedRow>) -> Vec<CloudDocument> {
    rows.into_iter()
        .map(|(id, title, folder_id, updated_at, thumbnail_svg)| CloudDocument { id, title, folder_id, role: "owner".to_string(), updated_at, thumbnail_svg })
        .collect()
}

pub async fn list_drawings(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<DrawingQuery>) -> Result<Json<Vec<CloudDocument>>, ApiError> {
    if query.shared == Some(true) {
        let user_id = authenticate(&state, &headers).await?;
        let rows = sqlx::query_as::<_, SharedRow>(sql(
            "SELECT d.id, d.title, d.folder_id, d.updated_at, c.role, d.thumbnail_svg FROM documents d \
             INNER JOIN collaborators c ON c.document_id = d.id AND c.user_id = $1 \
             WHERE d.deleted_at IS NULL AND d.language = 'drawing' ORDER BY d.updated_at DESC",
        ))
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
        return Ok(Json(shared_documents(rows)));
    }
    let account_id = readable_space(&state, &headers).await?;
    let rows = match &query.folder_id {
        Some(folder_id) => sqlx::query_as::<_, OwnedRow>(sql(
            "SELECT id, title, folder_id, updated_at, thumbnail_svg FROM documents \
             WHERE owner_id = $1 AND folder_id = $2 AND deleted_at IS NULL AND language = 'drawing' ORDER BY updated_at DESC",
        ))
        .bind(&account_id)
        .bind(folder_id)
        .fetch_all(&state.db)
        .await,
        None => sqlx::query_as::<_, OwnedRow>(sql(
            "SELECT id, title, folder_id, updated_at, thumbnail_svg FROM documents \
             WHERE owner_id = $1 AND folder_id IS NULL AND deleted_at IS NULL AND language = 'drawing' ORDER BY updated_at DESC",
        ))
        .bind(&account_id)
        .fetch_all(&state.db)
        .await,
    }
    .map_err(crate::http::server_errors::hidden)?;
    Ok(Json(owned_documents(rows)))
}
