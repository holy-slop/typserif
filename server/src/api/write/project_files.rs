use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{bad_request, check_size, SavedText, TextEdits, TextReplacement, EDITING};
use crate::accounts::client_info::ClientInfo;
use crate::api::access::{self, Needed};
use crate::api::authentication::authenticate_write;
use crate::api::text::item::TextItem;
use crate::api::text::{text_hash, with_unix_line_ends};
use crate::db::{sql, timestamp_now};
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::activity::mark_project_edited;
use crate::drive::models::ProjectEntrypoint;
use crate::drive::projects::file_changes::{path_error, project_file_path, remove_file, rename_file};
use crate::drive::projects::paths::clean_project_path;
use crate::drive::projects::versions::save_before_change;
use crate::drive::projects::{encode_text_blob, is_text_path};
use crate::AppState;

#[derive(Deserialize)]
pub struct NewFile {
    path: String,
    #[serde(default)]
    content: String,
}

#[derive(Deserialize)]
pub struct NewPath {
    path: String,
}

#[derive(Serialize)]
pub struct CreatedFile {
    id: String,
    path: String,
    hash: String,
}

pub async fn create_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Json(payload): Json<NewFile>,
) -> Result<(StatusCode, Json<CreatedFile>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let path = clean_project_path(&payload.path).map_err(IntoResponse::into_response)?;
    if !is_text_path(&path) {
        return Err(bad_request("Only text files can be created here, such as .typ, .tex, .bib or .md"));
    }
    let content = with_unix_line_ends(&payload.content);
    check_size(&state, &content).await?;
    let stored = encode_text_blob(&content);
    crate::accounts::storage::ensure_room(&state, &project.owner_id, stored.len() as i64).await.map_err(IntoResponse::into_response)?;

    let file_id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, 'text', $4, 'text/plain', $5)"))
        .bind(&file_id)
        .bind(&project_id)
        .bind(&path)
        .bind(stored)
        .bind(timestamp_now())
        .execute(&state.db)
        .await;
    inserted.map_err(|error| path_error(error).into_response())?;

    mark_project_edited(&state, &project_id, Some(&caller.user_id)).await;
    notify_devices(&state, &project.owner_id, DeviceEvent::project(&project_id)).await;
    caller.record(&state, &client, "api_key.file_create", &file_id).await;
    Ok((StatusCode::CREATED, Json(CreatedFile { id: file_id, path, hash: text_hash(&content) })))
}

pub async fn replace_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((project_id, file_id)): Path<(String, String)>,
    Json(payload): Json<TextReplacement>,
) -> Result<Json<SavedText>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let item = TextItem::project_file(&state, &caller, &project_id, &file_id, Needed::Edit).await?;
    let saved = item.replace(&state, &caller, &payload).await?;
    caller.record(&state, &client, "api_key.file_edit", &file_id).await;
    Ok(Json(saved))
}

pub async fn edit_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((project_id, file_id)): Path<(String, String)>,
    Json(payload): Json<TextEdits>,
) -> Result<Json<SavedText>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let item = TextItem::project_file(&state, &caller, &project_id, &file_id, Needed::Edit).await?;
    let saved = item.edit(&state, &caller, &payload).await?;
    caller.record(&state, &client, "api_key.file_edit", &file_id).await;
    Ok(Json(saved))
}

pub async fn rename(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((project_id, file_id)): Path<(String, String)>,
    Json(payload): Json<NewPath>,
) -> Result<Json<ProjectEntrypoint>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let entrypoint = rename_file(&state, &project, &file_id, &payload.path, Some(&caller.user_id)).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.file_rename", &file_id).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}

pub async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((project_id, file_id)): Path<(String, String)>,
) -> Result<Json<ProjectEntrypoint>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    project_file_path(&state, &project_id, &file_id).await.map_err(IntoResponse::into_response)?;
    save_before_change(&state, &project_id, caller.version_author(), "Before deleting a file").await.map_err(IntoResponse::into_response)?;
    let entrypoint = remove_file(&state, &project, &file_id, Some(&caller.user_id)).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.file_delete", &file_id).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}
