use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use super::EDITING;
use crate::accounts::client_info::ClientInfo;
use crate::api::access::{self, Needed};
use crate::api::authentication::authenticate_write;
use crate::drive::documents::versions::SaveVersionRequest;
use crate::drive::projects::versions::{restore, save_manual_version, SaveProjectVersionResponse};
use crate::AppState;

pub async fn save_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Json(payload): Json<SaveVersionRequest>,
) -> Result<Json<SaveProjectVersionResponse>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let saved = save_manual_version(&state, &project_id, caller.version_author(), payload.label).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.version_create", &project_id).await;
    Ok(Json(saved))
}

pub async fn restore_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((project_id, version_id)): Path<(String, String)>,
) -> Result<StatusCode, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let project = access::project(&state, &caller, &project_id, Needed::Edit).await?;
    restore(&state, &project, &version_id, caller.version_author()).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.version_restore", &project_id).await;
    Ok(StatusCode::NO_CONTENT)
}
