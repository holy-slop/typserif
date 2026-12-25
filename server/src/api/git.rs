use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::access::{self, Needed};
use super::authentication::{authenticate, authenticate_write, ApiScope};
use super::read::projects::{project_detail, ProjectDetail};
use crate::accounts::client_info::ClientInfo;
use crate::drive::projects::versions::save_before_change;
use crate::git::links::LinkRequest;
use crate::git::new_project::{import_project, NewProjectRequest};
use crate::git::pull::{pull_project, PullRequest, PullResponse};
use crate::git::push::{push_project, PushRequest, PushResponse};
use crate::git::status::{project_changes, ChangesView};
use crate::AppState;

const SYNCING: &[ApiScope] = &[ApiScope::Git];

#[derive(Deserialize)]
pub struct RepositoryImport {
    name: String,
    folder_id: Option<String>,
    repo_url: String,
    branch: String,
    folder: Option<String>,
    excluded_paths: Option<Vec<String>>,
    host_key: Option<String>,
}

pub async fn import_repository(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Json(payload): Json<RepositoryImport>,
) -> Result<(StatusCode, Json<ProjectDetail>), Response> {
    let caller = authenticate_write(&state, &headers, SYNCING).await?;
    let folder_id = access::creation_folder(&state, &caller, payload.folder_id).await?;
    let link = LinkRequest {
        provider: None,
        repo_url: payload.repo_url,
        branch: payload.branch,
        folder: payload.folder,
        username: None,
        token: None,
        excluded_paths: payload.excluded_paths,
        replace_project_files: None,
        host_key: payload.host_key,
    };
    let request = NewProjectRequest { name: payload.name, folder_id, link };
    let project = import_project(&state, &caller.account_id, &caller.user_id, request).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.git_import", &project.id).await;
    Ok((StatusCode::CREATED, Json(project_detail(&state, &caller, &project.id).await?)))
}

pub async fn list_changes(State(state): State<AppState>, headers: HeaderMap, Path(project_id): Path<String>) -> Result<Json<ChangesView>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Git).await?;
    access::project(&state, &caller, &project_id, Needed::Edit).await?;
    project_changes(&state, &project_id, &caller.user_id, &caller.user_id).await.map(Json).map_err(IntoResponse::into_response)
}

pub async fn pull(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Json(payload): Json<PullRequest>,
) -> Result<Json<PullResponse>, Response> {
    let caller = authenticate_write(&state, &headers, SYNCING).await?;
    access::project(&state, &caller, &project_id, Needed::Edit).await?;
    save_before_change(&state, &project_id, caller.version_author(), "Before pulling from Git").await.map_err(IntoResponse::into_response)?;
    let pulled = pull_project(&state, &project_id, &caller.user_id, &caller.user_id, payload.resolution.unwrap_or_default())
        .await
        .map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.git_pull", &project_id).await;
    Ok(Json(pulled))
}

pub async fn push(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(project_id): Path<String>,
    Json(payload): Json<PushRequest>,
) -> Result<Json<PushResponse>, Response> {
    let caller = authenticate_write(&state, &headers, SYNCING).await?;
    access::project(&state, &caller, &project_id, Needed::Edit).await?;
    let pushed = push_project(&state, &project_id, &caller.user_id, &caller.user_id, payload).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.git_push", &project_id).await;
    Ok(Json(pushed))
}
