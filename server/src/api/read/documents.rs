use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::{database_error, not_found};
use crate::api::access::{self, Needed};
use crate::api::authentication::{authenticate, ApiCaller, ApiScope};
use crate::api::text::text_hash;
use crate::db::sql;
use crate::drive::models::Document;
use crate::drive::people::PersonSummary;
use crate::drive::documents::versions::{current_text, find_version, list_versions, VersionView};
use crate::AppState;

#[derive(Serialize, FromRow)]
pub struct DocumentSummary {
    pub id: String,
    pub title: String,
    pub folder_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct DocumentSource {
    #[serde(flatten)]
    pub summary: DocumentSummary,
    pub role: &'static str,
    pub hash: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct VersionSummary {
    pub id: String,
    pub author: Option<PersonSummary>,
    pub editors: Vec<PersonSummary>,
    pub kind: String,
    pub label: Option<String>,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub via_key: Option<String>,
}

#[derive(Deserialize)]
pub struct DocumentListQuery {
    pub folder_id: Option<String>,
}

impl From<VersionView> for VersionSummary {
    fn from(version: VersionView) -> Self {
        Self {
            id: version.id,
            author: version.author,
            editors: version.editors,
            kind: version.kind,
            label: version.label,
            created_at: version.created_at,
            updated_at: version.updated_at,
            via_key: version.via_key,
        }
    }
}

impl From<Document> for DocumentSummary {
    fn from(document: Document) -> Self {
        Self {
            id: document.id,
            title: document.title,
            folder_id: document.folder_id,
            created_at: document.created_at,
            updated_at: document.updated_at,
        }
    }
}

pub async fn document_source(state: &AppState, caller: &ApiCaller, document_id: &str) -> Result<DocumentSource, Response> {
    let opened = access::open_document(state, caller, document_id, Needed::View).await?;
    let content = current_text(state, document_id).await.unwrap_or_default();
    Ok(DocumentSource { summary: opened.item.into(), role: opened.role.as_str(), hash: text_hash(&content), content })
}

pub async fn list_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DocumentListQuery>,
) -> Result<Json<Vec<DocumentSummary>>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let documents = match query.folder_id.filter(|id| !id.is_empty()) {
        Some(folder_id) => sqlx::query_as::<_, DocumentSummary>(sql(
            "SELECT id, title, folder_id, created_at, updated_at FROM documents \
             WHERE owner_id = $1 AND folder_id = $2 AND deleted_at IS NULL ORDER BY updated_at DESC",
        ))
        .bind(&caller.account_id)
        .bind(folder_id)
        .fetch_all(&state.db)
        .await,
        None => sqlx::query_as::<_, DocumentSummary>(sql(
            "SELECT id, title, folder_id, created_at, updated_at FROM documents WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC",
        ))
        .bind(&caller.account_id)
        .fetch_all(&state.db)
        .await,
    };
    let mut documents = documents.map_err(database_error)?;
    documents.retain(|document| caller.may_use_document(&document.id, document.folder_id.as_deref()));
    Ok(Json(documents))
}

pub async fn get_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<String>,
) -> Result<Json<DocumentSource>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    document_source(&state, &caller, &document_id).await.map(Json)
}

pub async fn get_document_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<String>,
) -> Result<Json<Vec<VersionSummary>>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    access::document_history(&state, &caller, &document_id).await?;
    let versions = list_versions(&state, &document_id).await.map_err(database_error)?;
    Ok(Json(versions.into_iter().map(VersionSummary::from).collect()))
}

pub async fn get_document_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((document_id, version_id)): Path<(String, String)>,
) -> Result<Json<VersionView>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    access::document_history(&state, &caller, &document_id).await?;
    find_version(&state, &document_id, &version_id)
        .await
        .map_err(database_error)?
        .map(Json)
        .ok_or_else(|| not_found("Version"))
}
