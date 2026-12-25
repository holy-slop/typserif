use std::collections::BTreeSet;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use super::database_error;
use super::documents::DocumentSummary;
use super::projects::ProjectSummary;
use crate::api::access::{open_document, open_project, Needed};
use crate::api::authentication::{authenticate, ApiScope};
use crate::db::sql;
use crate::AppState;

#[derive(Serialize)]
pub struct WithRole<T> {
    #[serde(flatten)]
    item: T,
    role: &'static str,
}

#[derive(Serialize)]
pub struct SharedItems {
    documents: Vec<WithRole<DocumentSummary>>,
    projects: Vec<WithRole<ProjectSummary>>,
}

const DIRECT_DOCUMENTS: &str = "SELECT document_id FROM collaborators WHERE user_id = $1";
const DIRECT_PROJECTS: &str = "SELECT project_id FROM project_collaborators WHERE user_id = $1";
const DOCUMENTS_IN_FOLDERS: &str = "WITH RECURSIVE shared_folders(id, owner_id) AS ( \
        SELECT f.id, f.owner_id FROM folders f INNER JOIN folder_collaborators c ON c.folder_id = f.id WHERE c.user_id = $1 AND f.deleted_at IS NULL \
        UNION SELECT f.id, f.owner_id FROM folders f INNER JOIN shared_folders s ON f.parent_id = s.id AND f.owner_id = s.owner_id WHERE f.deleted_at IS NULL \
    ) SELECT d.id FROM documents d INNER JOIN shared_folders s ON d.folder_id = s.id AND d.owner_id = s.owner_id WHERE d.deleted_at IS NULL";
const PROJECTS_IN_FOLDERS: &str = "WITH RECURSIVE shared_folders(id, owner_id) AS ( \
        SELECT f.id, f.owner_id FROM folders f INNER JOIN folder_collaborators c ON c.folder_id = f.id WHERE c.user_id = $1 AND f.deleted_at IS NULL \
        UNION SELECT f.id, f.owner_id FROM folders f INNER JOIN shared_folders s ON f.parent_id = s.id AND f.owner_id = s.owner_id WHERE f.deleted_at IS NULL \
    ) SELECT p.id FROM projects p INNER JOIN shared_folders s ON p.folder_id = s.id AND p.owner_id = s.owner_id WHERE p.deleted_at IS NULL";

async fn shared_ids(state: &AppState, user_id: &str, queries: [&'static str; 2]) -> Result<BTreeSet<String>, Response> {
    let mut ids = BTreeSet::new();
    for query in queries {
        let rows = sqlx::query_as::<_, (String,)>(sql(query)).bind(user_id).fetch_all(&state.db).await.map_err(database_error)?;
        ids.extend(rows.into_iter().map(|(id,)| id));
    }
    Ok(ids)
}

pub async fn list_shared(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<SharedItems>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    if !caller.include_shared {
        return Err((StatusCode::FORBIDDEN, "This API key does not include items shared with you").into_response());
    }

    let mut documents = Vec::new();
    for id in shared_ids(&state, &caller.user_id, [DIRECT_DOCUMENTS, DOCUMENTS_IN_FOLDERS]).await? {
        if let Ok(opened) = open_document(&state, &caller, &id, Needed::View).await {
            documents.push(WithRole { role: opened.role.as_str(), item: DocumentSummary::from(opened.item) });
        }
    }
    let mut projects = Vec::new();
    for id in shared_ids(&state, &caller.user_id, [DIRECT_PROJECTS, PROJECTS_IN_FOLDERS]).await? {
        if let Ok(opened) = open_project(&state, &caller, &id, Needed::View).await {
            projects.push(WithRole { role: opened.role.as_str(), item: ProjectSummary::from(opened.item) });
        }
    }
    Ok(Json(SharedItems { documents, projects }))
}
