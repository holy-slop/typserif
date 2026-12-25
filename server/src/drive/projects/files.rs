use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    drive::projects::paths::clean_project_path,
    desktop::devices::{notify_devices, DeviceEvent},
    drive::models::{CreateProjectFileRequest, ProjectFile},
    AppState,
};
use crate::db::sql;
use super::{can_edit_role, decode_text_blob, encode_text_blob, project_role, read_only};

pub async fn list_project_files(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<ProjectFile>>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    let files = sqlx::query_as::<_, ProjectFile>(
        sql("SELECT id, project_id, path, kind, mime_type, created_at, updated_at FROM project_files WHERE project_id = $1 ORDER BY path ASC")
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(files))
}

pub async fn create_project_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateProjectFileRequest>,
) -> Result<Json<ProjectFile>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let (project, role) = project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;
    if !can_edit_role(&role) {
        return Err(read_only());
    }

    let path = clean_project_path(&payload.path)?;
    let content = payload.content.unwrap_or_default();
    crate::accounts::storage::ensure_room(&state, &project.owner_id, content.len() as i64).await?;
    let file_id = Uuid::new_v4().to_string();

    sqlx::query(sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, 'text', $4, 'text/plain')"))
    .bind(&file_id)
    .bind(&id)
    .bind(&path)
    .bind(encode_text_blob(&content))
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let file = sqlx::query_as::<_, ProjectFile>(sql("SELECT id, project_id, path, kind, mime_type, created_at, updated_at FROM project_files WHERE id = $1"))
    .bind(&file_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(file))
}

pub async fn get_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    let file = sqlx::query_as::<_, (String, String, Option<Vec<u8>>)>(
        sql("SELECT kind, mime_type, content FROM project_files WHERE id = $1 AND project_id = $2")
    )
    .bind(&file_id)
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;

    let (kind, mime_type, content) = file;
    let bytes = content.unwrap_or_default();

    if kind == "binary" {
        Ok(crate::security::user_content::response(&mime_type, bytes))
    } else {
        Ok(crate::security::user_content::text_response(decode_text_blob(&bytes)))
    }
}
