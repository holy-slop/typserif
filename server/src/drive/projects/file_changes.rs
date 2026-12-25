use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;

use super::paths::clean_project_path;
use super::{editable_project, project_entrypoint_after_removal};
use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::models::{Project, ProjectEntrypoint, UpdateProjectFileRequest};
use crate::AppState;

pub fn path_taken() -> (StatusCode, String) {
    (StatusCode::CONFLICT, "The project already has a file at this path".to_string())
}

pub fn path_error(error: sqlx::Error) -> (StatusCode, String) {
    match error {
        sqlx::Error::Database(error) if error.is_unique_violation() => path_taken(),
        error => crate::http::server_errors::hidden(error),
    }
}

pub async fn update_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
    Json(payload): Json<UpdateProjectFileRequest>,
) -> Result<Json<ProjectEntrypoint>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let project = editable_project(&state, &id, &user_id_opt).await?;
    let entrypoint = rename_file(&state, &project, &file_id, &payload.path, user_id_opt.as_deref()).await?;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}

pub async fn rename_file(state: &AppState, project: &Project, file_id: &str, new_path: &str, user_id: Option<&str>) -> Result<String, (StatusCode, String)> {
    let path = clean_project_path(new_path)?;
    let old_path = project_file_path(state, &project.id, file_id).await?;

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("UPDATE project_files SET path = $1 WHERE id = $2 AND project_id = $3"))
        .bind(&path)
        .bind(file_id)
        .bind(&project.id)
        .execute(&mut *transaction)
        .await
        .map_err(path_error)?;

    let entrypoint = if old_path == project.entrypoint { path } else { project.entrypoint.clone() };
    if entrypoint != project.entrypoint {
        sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
            .bind(&entrypoint)
            .bind(&project.id)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    notify_devices(state, &project.owner_id, DeviceEvent::project(&project.id)).await;
    crate::drive::activity::mark_project_edited(state, &project.id, user_id).await;
    Ok(entrypoint)
}

pub async fn project_file_path(state: &AppState, project_id: &str, file_id: &str) -> Result<String, (StatusCode, String)> {
    sqlx::query_as::<_, (String,)>(sql("SELECT path FROM project_files WHERE id = $1 AND project_id = $2"))
        .bind(file_id)
        .bind(project_id)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .map(|(path,)| path)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))
}

pub async fn delete_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
) -> Result<Json<ProjectEntrypoint>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let project = editable_project(&state, &id, &user_id_opt).await?;
    let entrypoint = remove_file(&state, &project, &file_id, user_id_opt.as_deref()).await?;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}

pub async fn remove_file(state: &AppState, project: &Project, file_id: &str, user_id: Option<&str>) -> Result<String, (StatusCode, String)> {
    let old_path = project_file_path(state, &project.id, file_id).await?;

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("DELETE FROM project_files WHERE id = $1 AND project_id = $2"))
        .bind(file_id)
        .bind(&project.id)
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    let entrypoint = if old_path == project.entrypoint {
        let remaining_paths: Vec<String> = sqlx::query_as::<_, (String,)>(sql("SELECT path FROM project_files WHERE project_id = $1"))
            .bind(&project.id)
            .fetch_all(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?
            .into_iter()
            .map(|(path,)| path)
            .collect();
        project_entrypoint_after_removal(&project.entrypoint, &remaining_paths)
    } else {
        project.entrypoint.clone()
    };
    if entrypoint != project.entrypoint {
        sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
            .bind(&entrypoint)
            .bind(&project.id)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    notify_devices(state, &project.owner_id, DeviceEvent::project(&project.id)).await;
    crate::drive::activity::mark_project_edited(state, &project.id, user_id).await;
    Ok(entrypoint)
}
