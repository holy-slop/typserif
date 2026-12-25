use std::collections::HashSet;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use super::documents::DocumentSummary;
use super::projects::ProjectSummary;
use crate::api::authentication::{authenticate, ApiCaller, ApiScope};
use crate::drive::stars::starred_items;
use crate::teams::membership;
use crate::AppState;

#[derive(Serialize)]
pub struct StarredSummary {
    pub documents: Vec<DocumentSummary>,
    pub projects: Vec<ProjectSummary>,
}

async fn usable_owners(state: &AppState, caller: &ApiCaller, owner_ids: HashSet<String>) -> HashSet<String> {
    if caller.include_shared {
        return owner_ids;
    }
    let mut usable = HashSet::new();
    for owner_id in owner_ids {
        if owner_id == caller.user_id || membership(state, &owner_id, &caller.user_id).await.is_some() {
            usable.insert(owner_id);
        }
    }
    usable
}

pub async fn list_starred(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<StarredSummary>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let starred = starred_items(&state, &caller.user_id).await.map_err(IntoResponse::into_response)?;

    let item_owners = starred.documents.iter().map(|document| &document.owner_id).chain(starred.projects.iter().map(|project| &project.owner_id));
    let owners = usable_owners(&state, &caller, item_owners.cloned().collect()).await;

    let documents = starred
        .documents
        .into_iter()
        .filter(|document| owners.contains(&document.owner_id) && caller.may_use_document(&document.id, document.folder_id.as_deref()))
        .map(DocumentSummary::from)
        .collect();
    let projects = starred
        .projects
        .into_iter()
        .filter(|project| owners.contains(&project.owner_id) && caller.may_use_project(&project.id, project.folder_id.as_deref()))
        .map(ProjectSummary::from)
        .collect();

    Ok(Json(StarredSummary { documents, projects }))
}
