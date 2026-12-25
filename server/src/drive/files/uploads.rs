use axum::extract::{Multipart, Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::sql;
use crate::AppState;

#[derive(Deserialize)]
pub struct UploadFileQuery {
    pub folder_id: Option<String>,
}

#[derive(Serialize)]
pub struct StoredUpload {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub size_bytes: i64,
}

#[derive(Serialize)]
pub struct StoredUploads {
    pub files: Vec<StoredUpload>,
    pub font_families: Vec<String>,
}

pub async fn upload_file_global(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Query(query): Query<UploadFileQuery>,
    multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let owner_id = crate::sharing::access::owner_for_new_item(&state, &query.folder_id, &user_id).await?;
    let uploaded = store_uploads(&state, &owner_id, &query.folder_id, FontUploads::ToLibrary, multipart).await?;
    let ids: Vec<&str> = uploaded.files.iter().map(|file| file.id.as_str()).collect();
    let names: Vec<&str> = uploaded.files.iter().map(|file| file.name.as_str()).collect();
    Ok(Json(serde_json::json!({
        "files": names,
        "ids": ids,
        "font_families": uploaded.font_families
    })))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FontUploads {
    ToLibrary,
    AsFiles,
}

pub async fn store_uploads(
    state: &AppState,
    owner_id: &str,
    folder_id: &Option<String>,
    fonts: FontUploads,
    mut multipart: Multipart,
) -> Result<StoredUploads, (StatusCode, String)> {
    crate::sharing::access::require_owned_folder(state, folder_id, owner_id).await?;

    let mut uploaded_files = vec![];
    let mut library_fonts = vec![];

    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        let file_name = field.file_name().unwrap_or("unnamed").to_string();
        let content_type = field.content_type().unwrap_or("application/octet-stream").to_string();
        let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.to_vec();
        crate::integrations::virus_scan::check(&data, &file_name).await?;

        if fonts == FontUploads::ToLibrary && crate::fonts::is_font_name(&file_name) {
            if let Some(font) = crate::fonts::intake::read_font(&file_name, data.clone()) {
                library_fonts.push(font);
                continue;
            }
        }

        crate::accounts::storage::ensure_room(state, owner_id, data.len() as i64).await?;

        let file_id = Uuid::new_v4().to_string();

        let stored = state.file_storage.store(data).await?;
        sqlx::query(sql("INSERT INTO files (id, owner_id, folder_id, name, mime_type, data, size_bytes, storage_key) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"))
            .bind(&file_id)
            .bind(owner_id)
            .bind(folder_id)
            .bind(&file_name)
            .bind(&content_type)
            .bind(&stored.inline_data)
            .bind(stored.size_bytes)
            .bind(&stored.storage_key)
            .execute(&state.db)
            .await
            .map_err(crate::http::server_errors::hidden)?;

        uploaded_files.push(StoredUpload { id: file_id, name: file_name, mime_type: content_type, size_bytes: stored.size_bytes });
    }

    let scope = crate::fonts::FontScope::Account(owner_id.to_string());
    let font_families = if library_fonts.is_empty() {
        Vec::new()
    } else {
        crate::fonts::library::add_fonts(state, &scope, owner_id, "upload", library_fonts).await?
    };

    Ok(StoredUploads { files: uploaded_files, font_families })
}
