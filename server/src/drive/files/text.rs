use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use super::details::{file_role, session_user};
use super::replace::{can_replace, existing_file, save_data};
use crate::api::text::text_hash;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const MARKDOWN_MIME: &str = "text/markdown";
const MAX_TEXT_BYTES: usize = 5 * 1024 * 1024;
const MARKDOWN_EXTENSIONS: [&str; 2] = [".md", ".markdown"];

#[derive(Serialize)]
pub struct TextFile {
    pub name: String,
    pub owner_id: String,
    pub folder_id: Option<String>,
    pub effective_role: String,
    pub content: String,
    pub hash: String,
}

#[derive(Deserialize)]
pub struct SaveTextRequest {
    pub content: String,
    pub base_hash: String,
}

#[derive(Serialize)]
pub struct SavedText {
    pub hash: String,
}

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "File not found".to_string())
}

fn is_markdown_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    MARKDOWN_EXTENSIONS.iter().any(|extension| lower.ends_with(extension))
}

struct StoredText {
    name: String,
    mime_type: String,
    content: String,
}

fn not_text() -> ApiError {
    (StatusCode::UNSUPPORTED_MEDIA_TYPE, "This file is not saved as UTF-8 text".to_string())
}

async fn load_text(state: &AppState, id: &str) -> Result<StoredText, ApiError> {
    let (name, mime_type, inline_data, storage_key) = sqlx::query_as::<_, (String, String, Vec<u8>, Option<String>)>(sql(
        "SELECT name, mime_type, data, storage_key FROM files WHERE id = $1 AND deleted_at IS NULL",
    ))
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .ok_or_else(not_found)?;

    let data = state.file_storage.load(inline_data, storage_key).await?;
    if data.len() > MAX_TEXT_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "This file is too large to edit here".to_string()));
    }
    let content = String::from_utf8(data).map_err(|_| not_text())?;
    if content.contains('\0') {
        return Err(not_text());
    }
    let mime_type = if is_markdown_name(&name) { MARKDOWN_MIME.to_string() } else { mime_type };
    Ok(StoredText { name, mime_type, content })
}

pub async fn read_text(State(state): State<AppState>, Path(id): Path<String>, jar: SignedCookieJar) -> Result<Json<TextFile>, ApiError> {
    let user_id = session_user(&jar)?;
    let file = existing_file(&state, &id).await?;
    let role = file_role(&state, &id, &file, &user_id).await.ok_or_else(not_found)?;
    let StoredText { name, content, .. } = load_text(&state, &id).await?;
    Ok(Json(TextFile {
        name,
        owner_id: file.owner_id,
        folder_id: file.folder_id,
        effective_role: role.to_string(),
        hash: text_hash(&content),
        content,
    }))
}

pub async fn save_text(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(request): Json<SaveTextRequest>,
) -> Result<Json<SavedText>, ApiError> {
    let user_id = session_user(&jar)?;
    let file = existing_file(&state, &id).await?;
    if !can_replace(&state, &file, &user_id).await {
        return Err(not_found());
    }

    let current = load_text(&state, &id).await?;
    let hash = text_hash(&request.content);
    let current_hash = text_hash(&current.content);
    if current_hash == hash {
        return Ok(Json(SavedText { hash }));
    }
    if current_hash != request.base_hash {
        return Err((StatusCode::CONFLICT, "This file was changed somewhere else".to_string()));
    }

    let data = request.content.into_bytes();
    crate::integrations::virus_scan::check(&data, "The file").await?;
    save_data(&state, &id, &file, &user_id, &current.mime_type, data).await?;
    Ok(Json(SavedText { hash }))
}

#[cfg(test)]
mod tests {
    use super::is_markdown_name;

    #[test]
    fn recognizes_markdown_names() {
        assert!(is_markdown_name("Notes.MD"));
        assert!(is_markdown_name("readme.markdown"));
        assert!(!is_markdown_name("md"));
        assert!(!is_markdown_name("main.typ"));
    }
}
