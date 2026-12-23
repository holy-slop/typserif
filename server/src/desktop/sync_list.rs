use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::spaces::readable_space;
use super::authenticate;
use crate::db::sql;
use crate::http::server_errors::hidden;
use crate::AppState;

type ApiError = (StatusCode, String);

const OWN_FOLDERS: &str = "SELECT id, name, parent_id FROM folders WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY name ASC";
const OWN_DOCUMENTS: &str = "SELECT id, title AS name, folder_id, updated_at, COALESCE(language, 'typst') AS language FROM documents \
     WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC";
const OWN_PROJECTS: &str = "SELECT id, name, folder_id, updated_at FROM projects \
     WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC";
const SHARED_DOCUMENTS: &str = "SELECT d.id, d.title AS name, d.folder_id, d.updated_at, COALESCE(d.language, 'typst') AS language FROM documents d \
     INNER JOIN collaborators c ON c.document_id = d.id AND c.user_id = $1 \
     WHERE d.deleted_at IS NULL ORDER BY d.updated_at DESC";
const SHARED_PROJECTS: &str = "SELECT p.id, p.name, p.folder_id, p.updated_at FROM projects p \
     INNER JOIN project_collaborators c ON c.project_id = p.id AND c.user_id = $1 \
     WHERE p.deleted_at IS NULL ORDER BY p.updated_at DESC";
const DRAWING_LANGUAGE: &str = "drawing";

#[derive(Deserialize)]
pub struct SyncListQuery {
    #[serde(default)]
    shared: bool,
}

#[derive(Serialize, FromRow)]
pub struct SyncFolder {
    id: String,
    name: String,
    parent_id: Option<String>,
}

#[derive(Serialize, FromRow)]
pub struct SyncItem {
    id: String,
    name: String,
    folder_id: Option<String>,
    updated_at: String,
    #[serde(skip)]
    #[sqlx(default)]
    language: String,
}

#[derive(Serialize)]
pub struct SyncList {
    folders: Vec<SyncFolder>,
    documents: Vec<SyncItem>,
    projects: Vec<SyncItem>,
    drawings: Vec<SyncItem>,
}

fn outside_folders(items: Vec<SyncItem>) -> Vec<SyncItem> {
    items.into_iter().map(|item| SyncItem { folder_id: None, ..item }).collect()
}

async fn items(state: &AppState, statement: &'static str, account_id: &str) -> Result<Vec<SyncItem>, ApiError> {
    sqlx::query_as::<_, SyncItem>(sql(statement)).bind(account_id).fetch_all(&state.db).await.map_err(hidden)
}

pub async fn sync_list(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<SyncListQuery>) -> Result<Json<SyncList>, ApiError> {
    let account_id = if query.shared { authenticate(&state, &headers).await? } else { readable_space(&state, &headers).await? };
    let folders = if query.shared {
        Vec::new()
    } else {
        sqlx::query_as::<_, SyncFolder>(sql(OWN_FOLDERS)).bind(&account_id).fetch_all(&state.db).await.map_err(hidden)?
    };
    let (documents, projects) = if query.shared {
        (outside_folders(items(&state, SHARED_DOCUMENTS, &account_id).await?), outside_folders(items(&state, SHARED_PROJECTS, &account_id).await?))
    } else {
        (items(&state, OWN_DOCUMENTS, &account_id).await?, items(&state, OWN_PROJECTS, &account_id).await?)
    };
    let (drawings, documents) = documents.into_iter().partition(|item| item.language == DRAWING_LANGUAGE);
    Ok(Json(SyncList { folders, documents, projects, drawings }))
}
