use std::collections::HashMap;

use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use super::file_changes::{path_error, path_taken};
use super::paths::clean_project_path;
use super::zip_import::{archive, policy::load_policy, ArchiveFile};
use super::{editable_project, encode_text_blob, is_text_path};
use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::models::Project;
use crate::realtime::live_documents;
use crate::AppState;

struct StoredText {
    file_id: String,
    content: Option<Vec<u8>>,
}

async fn stored_text(state: &AppState, project_id: &str, path: &str) -> Result<Option<StoredText>, (StatusCode, String)> {
    let row = sqlx::query_as::<_, (String, Option<Vec<u8>>)>(sql("SELECT id, content FROM project_files WHERE project_id = $1 AND path = $2 AND kind = 'text'"))
        .bind(project_id)
        .bind(path)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(row.map(|(file_id, content)| StoredText { file_id, content }))
}

async fn uploaded_text_content(state: &AppState, project_id: &str, path: &str, text: &str) -> Result<Vec<u8>, (StatusCode, String)> {
    Ok(match stored_text(state, project_id, path).await? {
        Some(stored) => live_documents::merge_text_into_blob(stored.content.as_deref(), text),
        None => encode_text_blob(text),
    })
}

async fn update_open_document(state: &AppState, project_id: &str, path: &str, text: &str) -> Result<(), (StatusCode, String)> {
    let Some(stored) = stored_text(state, project_id, path).await? else {
        return Ok(());
    };
    let room_id = live_documents::project_file_room(project_id, &stored.file_id);
    if live_documents::room(state, &room_id).await.is_none() {
        return Ok(());
    }
    let content = live_documents::store_text(state, &room_id, stored.content.as_deref(), text).await;
    sqlx::query(sql("UPDATE project_files SET content = $1 WHERE id = $2"))
        .bind(content)
        .bind(&stored.file_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(())
}

pub struct ProjectUpload {
    pub path: String,
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExistingFiles {
    Replace,
    Refuse,
}

impl ExistingFiles {
    fn insert_statement(self) -> &'static str {
        match self {
            Self::Replace => {
                "INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) \
                 ON CONFLICT (project_id, path) DO UPDATE SET content = excluded.content, kind = excluded.kind, mime_type = excluded.mime_type, updated_at = excluded.updated_at"
            }
            Self::Refuse => "INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        }
    }
}

impl ProjectUpload {
    fn from_archive(folder: &Option<String>, file: ArchiveFile) -> Result<Self, (StatusCode, String)> {
        let path = clean_project_path(&within_folder(folder, &file.path))?;
        Ok(Self { mime_type: crate::templates::create::mime_type(&path).to_string(), path, data: file.data })
    }
}

fn within_folder(folder: &Option<String>, path: &str) -> String {
    match folder {
        Some(folder) => format!("{folder}/{path}"),
        None => path.to_string(),
    }
}

async fn stored_sizes(state: &AppState, project_id: &str) -> Result<HashMap<String, i64>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, (String, i64)>(sql("SELECT path, CAST(COALESCE(LENGTH(content), 0) AS BIGINT) FROM project_files WHERE project_id = $1"))
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(rows.into_iter().collect())
}

pub async fn store_uploads(
    state: &AppState,
    project: &Project,
    uploads: Vec<ProjectUpload>,
    existing_files: ExistingFiles,
) -> Result<Vec<String>, (StatusCode, String)> {
    let existing = stored_sizes(state, &project.id).await?;
    if existing_files == ExistingFiles::Refuse && uploads.iter().any(|upload| existing.contains_key(&upload.path)) {
        return Err(path_taken());
    }
    let mut added_bytes = 0i64;
    for upload in &uploads {
        let size = if is_text_path(&upload.path) { encode_text_blob(&String::from_utf8_lossy(&upload.data)).len() } else { upload.data.len() };
        added_bytes += size as i64 - existing.get(&upload.path).copied().unwrap_or(0);
    }
    crate::accounts::storage::ensure_room(state, &project.owner_id, added_bytes).await?;

    let mut rows = Vec::with_capacity(uploads.len());
    let mut replaced_texts = Vec::new();
    for upload in uploads {
        let (kind, content) = if is_text_path(&upload.path) {
            let text = String::from_utf8_lossy(&upload.data).into_owned();
            let content = if existing.contains_key(&upload.path) {
                let content = uploaded_text_content(state, &project.id, &upload.path, &text).await?;
                replaced_texts.push((upload.path.clone(), text));
                content
            } else {
                encode_text_blob(&text)
            };
            ("text", content)
        } else {
            ("binary", upload.data)
        };
        rows.push((upload.path, kind, content, upload.mime_type));
    }

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    let mut stored = Vec::with_capacity(rows.len());
    for (path, kind, content, mime_type) in rows {
        sqlx::query(sql(existing_files.insert_statement()))
            .bind(Uuid::new_v4().to_string())
            .bind(&project.id)
            .bind(&path)
            .bind(kind)
            .bind(content)
            .bind(&mime_type)
            .bind(crate::db::timestamp_now())
            .execute(&mut *transaction)
            .await
            .map_err(path_error)?;
        stored.push(path);
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    for (path, text) in replaced_texts {
        update_open_document(state, &project.id, &path, &text).await?;
    }
    Ok(stored)
}

fn is_zip_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".zip")
}

pub async fn read_uploads(state: &AppState, mut multipart: Multipart) -> Result<Vec<ProjectUpload>, (StatusCode, String)> {
    let mut folder = None;
    let mut uploads = vec![];
    let mut zip_policy = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        if field.name() == Some("folder") && field.file_name().is_none() {
            let text = field.text().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            folder = if text.trim().is_empty() { None } else { Some(clean_project_path(&text)?) };
            continue;
        }
        let name = field.file_name().unwrap_or("unnamed").to_string();
        let mime_type = field.content_type().unwrap_or("application/octet-stream").to_string();
        let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.to_vec();
        crate::integrations::virus_scan::check(&data, &name).await?;

        if is_zip_name(&name) {
            if zip_policy.is_none() {
                zip_policy = Some(load_policy(state).await);
            }
            let policy = zip_policy.clone().unwrap_or_default();
            if policy.enabled {
                let files = tokio::task::spawn_blocking(move || archive::unpack_keeping_folders(data, &policy))
                    .await
                    .map_err(crate::http::server_errors::hidden)??;
                for file in files {
                    uploads.push(ProjectUpload::from_archive(&folder, file)?);
                }
                continue;
            }
        }
        uploads.push(ProjectUpload { path: clean_project_path(&within_folder(&folder, &name))?, mime_type, data });
    }
    Ok(uploads)
}

pub async fn upload_project_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let project = editable_project(&state, &id, &user_id_opt).await?;
    let uploads = read_uploads(&state, multipart).await?;
    let uploaded = store_uploads(&state, &project, uploads, ExistingFiles::Replace).await?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;
    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(serde_json::json!({ "files": uploaded })))
}
