use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::{bad_request, max_text_bytes, EDITING};
use crate::accounts::client_info::ClientInfo;
use crate::api::access::{self, Needed};
use crate::api::authentication::authenticate_write;
use crate::api::read::projects::{project_files, ProjectFileSummary};
use crate::api::text::problem::TextProblem;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::activity::mark_project_edited;
use crate::drive::files::uploads::{self as drive_uploads, FontUploads, StoredUploads, UploadFileQuery};
use crate::drive::projects::is_text_path;
use crate::drive::projects::uploads::{read_uploads, store_uploads, ExistingFiles};
use crate::drive::projects::versions::save_before_change;
use crate::AppState;

#[derive(Deserialize)]
pub struct ProjectUploadQuery {
    #[serde(default)]
    replace: bool,
}

pub async fn upload_to_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Query(query): Query<ProjectUploadQuery>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<ProjectFileSummary>>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let uploads = read_uploads(&state, multipart).await.map_err(IntoResponse::into_response)?;
    if uploads.is_empty() {
        return Err(bad_request("Send at least one file"));
    }
    let limit = max_text_bytes(&state).await;
    if uploads.iter().any(|upload| is_text_path(&upload.path) && upload.data.len() > limit) {
        return Err(TextProblem::TooLarge(limit).into_response());
    }
    let existing_files = if query.replace { ExistingFiles::Replace } else { ExistingFiles::Refuse };
    if query.replace {
        save_before_change(&state, &project_id, caller.version_author(), "Before replacing files").await.map_err(IntoResponse::into_response)?;
    }
    let stored = store_uploads(&state, &project, uploads, existing_files).await.map_err(IntoResponse::into_response)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&project_id)).await;
    mark_project_edited(&state, &project_id, Some(&caller.user_id)).await;
    caller.record(&state, &client, "api_key.file_upload", &project_id).await;
    let files = project_files(&state, &project_id).await?.into_iter().filter(|file| stored.contains(&file.path)).collect();
    Ok((StatusCode::CREATED, Json(files)))
}

pub async fn upload_to_drive(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Query(query): Query<UploadFileQuery>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<StoredUploads>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let folder_id = access::creation_folder(&state, &caller, query.folder_id).await?;
    let fonts = if caller.items.is_some() { FontUploads::AsFiles } else { FontUploads::ToLibrary };
    let uploaded = drive_uploads::store_uploads(&state, &caller.account_id, &folder_id, fonts, multipart).await.map_err(IntoResponse::into_response)?;
    notify_devices(&state, &caller.account_id, DeviceEvent::structure()).await;
    let target = folder_id.unwrap_or_default();
    caller.record(&state, &client, "api_key.drive_upload", &target).await;
    Ok((StatusCode::CREATED, Json(uploaded)))
}
