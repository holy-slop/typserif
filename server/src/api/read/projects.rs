use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::{database_error, not_found};
use crate::api::access::{self, Needed};
use crate::api::authentication::{authenticate, ApiCaller, ApiScope};
use crate::api::text::text_hash;
use crate::db::sql;
use crate::drive::models::Project;
use crate::drive::projects::decode_text_blob;
use crate::realtime::live_documents::{live_text, project_file_room};
use crate::AppState;

#[derive(Serialize, FromRow)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub entrypoint: String,
    pub folder_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, FromRow)]
pub struct ProjectFileSummary {
    pub id: String,
    pub path: String,
    pub kind: String,
    pub mime_type: String,
}

#[derive(Deserialize)]
pub struct FileQuery {
    pub format: Option<String>,
}

#[derive(Serialize)]
pub struct FileText {
    pub id: String,
    pub path: String,
    pub hash: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct ProjectDetail {
    #[serde(flatten)]
    pub summary: ProjectSummary,
    pub role: &'static str,
    pub files: Vec<ProjectFileSummary>,
}

impl From<Project> for ProjectSummary {
    fn from(project: Project) -> Self {
        Self {
            id: project.id,
            name: project.name,
            entrypoint: project.entrypoint,
            folder_id: project.folder_id,
            created_at: project.created_at,
            updated_at: project.updated_at,
        }
    }
}

pub async fn project_detail(state: &AppState, caller: &ApiCaller, project_id: &str) -> Result<ProjectDetail, Response> {
    let opened = access::open_project(state, caller, project_id, Needed::View).await?;
    let files = project_files(state, project_id).await?;
    Ok(ProjectDetail { summary: opened.item.into(), role: opened.role.as_str(), files })
}

pub async fn list_projects(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Vec<ProjectSummary>>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let mut projects = sqlx::query_as::<_, ProjectSummary>(sql(
        "SELECT id, name, entrypoint, folder_id, created_at, updated_at FROM projects WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC",
    ))
    .bind(&caller.account_id)
    .fetch_all(&state.db)
    .await
    .map_err(database_error)?;
    projects.retain(|project| caller.may_use_project(&project.id, project.folder_id.as_deref()));
    Ok(Json(projects))
}

pub async fn project_files(state: &AppState, project_id: &str) -> Result<Vec<ProjectFileSummary>, Response> {
    sqlx::query_as::<_, ProjectFileSummary>(sql("SELECT id, path, kind, mime_type FROM project_files WHERE project_id = $1 ORDER BY path ASC"))
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .map_err(database_error)
}

pub async fn get_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectDetail>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    project_detail(&state, &caller, &project_id).await.map(Json)
}

pub async fn get_project_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, file_id)): Path<(String, String)>,
    Query(query): Query<FileQuery>,
) -> Result<Response, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    access::project(&state, &caller, &project_id, Needed::View).await?;
    let row = sqlx::query_as::<_, (String, String, String, Option<Vec<u8>>)>(sql(
        "SELECT path, kind, mime_type, content FROM project_files WHERE id = $1 AND project_id = $2",
    ))
    .bind(&file_id)
    .bind(&project_id)
    .fetch_optional(&state.db)
    .await
    .map_err(database_error)?
    .ok_or_else(|| not_found("File"))?;

    let (path, kind, mime_type, content) = row;
    let content = content.unwrap_or_default();
    if kind == "binary" {
        return Ok(crate::security::user_content::response(&mime_type, content));
    }
    let text = match live_text(&state, &project_file_room(&project_id, &file_id)).await {
        Some(text) => text,
        None => decode_text_blob(&content),
    };
    if query.format.as_deref() == Some("json") {
        return Ok(Json(FileText { id: file_id, path, hash: text_hash(&text), content: text }).into_response());
    }
    Ok(crate::security::user_content::text_response(text))
}
