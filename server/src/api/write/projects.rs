use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::{bad_request, clean_title, EDITING};
use crate::accounts::client_info::ClientInfo;
use crate::api::access::{self, Needed};
use crate::api::authentication::authenticate_write;
use crate::api::read::projects::{project_detail, ProjectDetail};
use crate::compile::latex::{parse_language, DRAWING_LANGUAGE};
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::models::{CreateProjectRequest, ProjectEntrypoint};
use crate::drive::projects::entrypoints::change_entrypoint;
use crate::drive::projects::handlers::new_project;
use crate::AppState;

const STARTER_FILES_BYTES: i64 = 1024;

#[derive(Deserialize)]
pub struct NewProject {
    name: String,
    folder_id: Option<String>,
    language: Option<String>,
}

pub async fn create_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Json(payload): Json<NewProject>,
) -> Result<(StatusCode, Json<ProjectDetail>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let folder_id = access::creation_folder(&state, &caller, payload.folder_id).await?;
    let language = parse_language(payload.language.as_deref()).map_err(IntoResponse::into_response)?;
    if language == DRAWING_LANGUAGE {
        return Err(bad_request("Projects use typst or latex"));
    }
    crate::accounts::storage::ensure_room(&state, &caller.account_id, STARTER_FILES_BYTES).await.map_err(IntoResponse::into_response)?;
    let request = CreateProjectRequest {
        name: clean_title(&payload.name)?.to_string(),
        folder_id,
        template: None,
        language: Some(language.to_string()),
    };
    let project = new_project(&state, &caller.account_id, &caller.user_id, &request).await.map_err(IntoResponse::into_response)?;
    notify_devices(&state, &caller.account_id, DeviceEvent::structure()).await;
    caller.record(&state, &client, "api_key.project_create", &project.id).await;

    Ok((StatusCode::CREATED, Json(project_detail(&state, &caller, &project.id).await?)))
}

pub async fn set_entrypoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Json(payload): Json<ProjectEntrypoint>,
) -> Result<Json<ProjectEntrypoint>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let entrypoint = change_entrypoint(&state, &project, &payload.entrypoint, Some(&caller.user_id)).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.project_edit", &project_id).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}
