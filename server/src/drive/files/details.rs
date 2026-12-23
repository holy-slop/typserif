use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::Serialize;

use super::replace::{can_replace, existing_file, ExistingFile};
use crate::db::sql;
use crate::sharing::access::AccessRole;
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct FileDetails {
    pub id: String,
    pub name: String,
    pub owner_id: String,
    pub folder_id: Option<String>,
    pub effective_role: String,
    pub updated_at: Option<String>,
}

pub fn session_user(jar: &SignedCookieJar) -> Result<String, ApiError> {
    jar.get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))
}

pub async fn file_role(state: &AppState, id: &str, file: &ExistingFile, user_id: &str) -> Option<&'static str> {
    let team_role = crate::teams::content_role(state, &file.owner_id, user_id).await;
    if file.owner_id == user_id || team_role == Some(AccessRole::Owner) {
        return Some("owner");
    }
    if can_replace(state, file, user_id).await {
        return Some("editor");
    }
    let can_read = team_role.is_some()
        || super::can_read_shared_file(state, id, &file.owner_id, &file.document_id, &file.folder_id, user_id).await;
    can_read.then_some("viewer")
}

pub async fn read_details(State(state): State<AppState>, Path(id): Path<String>, jar: SignedCookieJar) -> Result<Json<FileDetails>, ApiError> {
    let not_found = || (StatusCode::NOT_FOUND, "File not found".to_string());
    let user_id = session_user(&jar)?;
    let file = existing_file(&state, &id).await?;
    let role = file_role(&state, &id, &file, &user_id).await.ok_or_else(not_found)?;
    let (name, updated_at) = sqlx::query_as::<_, (String, Option<String>)>(sql("SELECT name, updated_at FROM files WHERE id = $1 AND deleted_at IS NULL"))
        .bind(&id)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .ok_or_else(not_found)?;
    Ok(Json(FileDetails { id, name, owner_id: file.owner_id, folder_id: file.folder_id, effective_role: role.to_string(), updated_at }))
}
