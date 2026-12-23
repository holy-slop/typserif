use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;

use crate::accounts::signed_in::SessionOrDevice;
use crate::db::sql;
use crate::sharing::access::{folder_role, AccessRole};
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct FolderStep {
    pub id: String,
    pub name: String,
}

#[derive(Serialize)]
pub struct FolderPath {
    pub owner_id: String,
    pub effective_role: String,
    pub folders: Vec<FolderStep>,
}

#[derive(sqlx::FromRow)]
struct Ancestor {
    id: String,
    name: String,
    owner_id: String,
    role: Option<String>,
}

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Folder not found".to_string())
}

fn is_shared(ancestor: &Ancestor) -> bool {
    ancestor.role.as_deref().and_then(AccessRole::from_share_role).is_some()
}

async fn load_ancestors(state: &AppState, folder_id: &str, user_id: &str) -> Result<Vec<Ancestor>, ApiError> {
    sqlx::query_as::<_, Ancestor>(sql(
        "WITH RECURSIVE ancestors(id, parent_id, name, owner_id, depth) AS ( \
             SELECT id, parent_id, name, owner_id, 0 FROM folders WHERE id = $1 AND deleted_at IS NULL \
             UNION ALL SELECT f.id, f.parent_id, f.name, f.owner_id, a.depth + 1 FROM folders f \
             INNER JOIN ancestors a ON f.id = a.parent_id AND f.owner_id = a.owner_id \
         ) SELECT a.id, a.name, a.owner_id, c.role FROM ancestors a \
         LEFT JOIN folder_collaborators c ON c.folder_id = a.id AND c.user_id = $2 ORDER BY a.depth DESC",
    ))
    .bind(folder_id)
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)
}

pub async fn read_folder_path(
    State(state): State<AppState>,
    SessionOrDevice(user_id): SessionOrDevice,
    Path(id): Path<String>,
) -> Result<Json<FolderPath>, ApiError> {
    let role = folder_role(&state, &id, &Some(user_id.clone())).await.ok_or_else(not_found)?;
    let ancestors = load_ancestors(&state, &id, &user_id).await?;
    let owner_id = ancestors.last().ok_or_else(not_found)?.owner_id.clone();
    let sees_whole_drive = owner_id == user_id || crate::teams::content_role(&state, &owner_id, &user_id).await.is_some();
    let folders = ancestors
        .into_iter()
        .skip_while(|ancestor| !sees_whole_drive && !is_shared(ancestor))
        .map(|ancestor| FolderStep { id: ancestor.id, name: ancestor.name })
        .collect();
    Ok(Json(FolderPath { owner_id, effective_role: role.as_str().to_string(), folders }))
}
