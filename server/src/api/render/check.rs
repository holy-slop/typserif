use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::source::check_stored;
use super::stored::{document_input, project_input};
use crate::api::access::{self, Needed};
use crate::api::authentication::{authenticate_any, ApiScope};
use crate::api::permissions;
use crate::api::read::{database_error, not_found};
use crate::api::text::edits::{edited_text, TextEdit};
use crate::api::text::place::OffsetUnit;
use crate::compile::latex::is_drawing;
use crate::db::sql;
use crate::drive::documents::versions::current_text;
use crate::drive::projects::decode_text_blob;
use crate::realtime::live_documents::{live_text, project_file_room};
use crate::AppState;

const CHECKING: &[ApiScope] = &[ApiScope::Read, ApiScope::Render];

#[derive(Deserialize)]
pub struct DocumentCheck {
    #[serde(default)]
    edits: Vec<TextEdit>,
    #[serde(default)]
    offsets: OffsetUnit,
}

#[derive(Deserialize)]
pub struct FileEdits {
    file_id: String,
    edits: Vec<TextEdit>,
}

#[derive(Deserialize)]
pub struct ProjectCheck {
    #[serde(default)]
    files: Vec<FileEdits>,
    #[serde(default)]
    offsets: OffsetUnit,
}

struct ProjectText {
    path: String,
    text: String,
}

async fn project_texts(state: &AppState, project_id: &str) -> Result<HashMap<String, ProjectText>, Response> {
    let rows = sqlx::query_as::<_, (String, String, Option<Vec<u8>>)>(sql("SELECT id, path, content FROM project_files WHERE project_id = $1 AND kind = 'text'"))
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .map_err(database_error)?;
    let mut texts = HashMap::with_capacity(rows.len());
    for (file_id, path, content) in rows {
        let text = match live_text(state, &project_file_room(project_id, &file_id)).await {
            Some(text) => text,
            None => decode_text_blob(&content.unwrap_or_default()),
        };
        texts.insert(file_id, ProjectText { path, text });
    }
    Ok(texts)
}

pub async fn check_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<String>,
    Json(payload): Json<DocumentCheck>,
) -> Result<Response, Response> {
    let caller = authenticate_any(&state, &headers, CHECKING).await?;
    let opened = access::open_document(&state, &caller, &document_id, Needed::View).await?;
    let reader = opened.reader(&caller).for_unsaved_text();
    let document = opened.item;
    if is_drawing(&document) {
        return Err((StatusCode::BAD_REQUEST, "Drawings cannot be checked").into_response());
    }
    let mut text = current_text(&state, &document_id).await.unwrap_or_default();
    if !payload.edits.is_empty() {
        let max_bytes = permissions::load(&state).await.max_text_bytes as usize;
        text = edited_text(&text, &payload.edits, payload.offsets, max_bytes).map_err(IntoResponse::into_response)?;
    }
    Ok(check_stored(document_input(&state, &document, text, &reader).await).await)
}

pub async fn check_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<String>,
    Json(payload): Json<ProjectCheck>,
) -> Result<Response, Response> {
    let caller = authenticate_any(&state, &headers, CHECKING).await?;
    let opened = access::open_project(&state, &caller, &project_id, Needed::View).await?;
    let reader = opened.reader(&caller).for_unsaved_text();
    let mut texts = project_texts(&state, &project_id).await?;
    let max_bytes = permissions::load(&state).await.max_text_bytes as usize;
    for change in &payload.files {
        let file = texts.get_mut(&change.file_id).ok_or_else(|| not_found("Text file"))?;
        file.text = edited_text(&file.text, &change.edits, payload.offsets, max_bytes).map_err(IntoResponse::into_response)?;
    }
    let texts_by_path = texts.into_values().map(|file| (file.path, file.text)).collect();
    Ok(check_stored(project_input(&state, &opened.item, texts_by_path, &reader).await).await)
}
