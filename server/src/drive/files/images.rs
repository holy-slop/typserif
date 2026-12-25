use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::Serialize;

use super::details::{file_role, session_user};
use super::replace::existing_file;
use crate::db::sql;
use crate::sharing::access::inherited_role;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_FOLDER_DEPTH: usize = 64;

#[derive(Serialize)]
pub struct DriveImage {
    pub id: String,
    pub path: String,
    pub size_bytes: i64,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct DriveImages {
    pub file_path: String,
    pub images: Vec<DriveImage>,
}

struct Folder {
    parent_id: Option<String>,
    name: String,
}

struct FolderPaths<'a> {
    state: &'a AppState,
    owner_id: String,
    user: Option<String>,
    sees_all: bool,
    folders: HashMap<String, Folder>,
    readable: HashMap<String, bool>,
}

impl FolderPaths<'_> {
    async fn can_read(&mut self, folder_id: &str) -> bool {
        if self.sees_all {
            return true;
        }
        if let Some(known) = self.readable.get(folder_id) {
            return *known;
        }
        let allowed = inherited_role(self.state, &Some(folder_id.to_string()), &self.owner_id, &self.user).await.is_some();
        self.readable.insert(folder_id.to_string(), allowed);
        allowed
    }

    async fn path_of(&mut self, folder_id: Option<&str>, name: &str) -> String {
        let mut parts = vec![name.to_string()];
        let mut next = folder_id.map(str::to_string);
        while let Some(id) = next.take().filter(|_| parts.len() < MAX_FOLDER_DEPTH) {
            let Some(folder) = self.folders.get(&id) else { break };
            let (parent_id, folder_name) = (folder.parent_id.clone(), folder.name.clone());
            parts.push(if self.can_read(&id).await { folder_name } else { id });
            next = parent_id;
        }
        parts.reverse();
        parts.join("/")
    }
}

fn internal_error(error: sqlx::Error) -> ApiError {
    crate::http::server_errors::hidden(error)
}

async fn load_folders(state: &AppState, owner_id: &str) -> Result<HashMap<String, Folder>, ApiError> {
    let rows = sqlx::query_as::<_, (String, Option<String>, String)>(sql("SELECT id, parent_id, name FROM folders WHERE owner_id = $1 AND deleted_at IS NULL"))
        .bind(owner_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(rows.into_iter().map(|(id, parent_id, name)| (id, Folder { parent_id, name })).collect())
}

pub async fn list_images(State(state): State<AppState>, Path(id): Path<String>, jar: SignedCookieJar) -> Result<Json<DriveImages>, ApiError> {
    let not_found = || (StatusCode::NOT_FOUND, "File not found".to_string());
    let user_id = session_user(&jar)?;
    let file = existing_file(&state, &id).await?;
    file_role(&state, &id, &file, &user_id).await.ok_or_else(not_found)?;
    let (file_name,) = sqlx::query_as::<_, (String,)>(sql("SELECT name FROM files WHERE id = $1"))
        .bind(&id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;

    let sees_all = file.owner_id == user_id || crate::teams::content_role(&state, &file.owner_id, &user_id).await.is_some();
    let mut paths = FolderPaths {
        state: &state,
        folders: load_folders(&state, &file.owner_id).await?,
        owner_id: file.owner_id.clone(),
        user: Some(user_id),
        sees_all,
        readable: HashMap::new(),
    };

    type ImageRow = (String, String, i64, Option<String>, Option<String>);
    let rows: Vec<ImageRow> = sqlx::query_as(sql(
        "SELECT id, name, size_bytes, folder_id, updated_at FROM files \
         WHERE owner_id = $1 AND deleted_at IS NULL AND mime_type LIKE 'image/%' ORDER BY name ASC",
    ))
    .bind(&file.owner_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;

    let mut images = Vec::new();
    for (image_id, name, size_bytes, folder_id, updated_at) in rows {
        let usable = match folder_id.as_deref() {
            Some(folder) => paths.can_read(folder).await,
            None => sees_all,
        };
        if usable {
            images.push(DriveImage { id: image_id, path: paths.path_of(folder_id.as_deref(), &name).await, size_bytes, updated_at });
        }
    }
    let file_path = paths.path_of(file.folder_id.as_deref(), &file_name).await;
    Ok(Json(DriveImages { file_path, images }))
}
