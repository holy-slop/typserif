use std::collections::HashMap;

use axum::extract::{Path, State};

use super::{editable_project, history, internal_error, settings, snapshot, version_not_found};
use crate::accounts::signed_in::SignedInUser;
use crate::compile::version_pages::{render_pages, PagesResult, CURRENT_VERSION};
use crate::drive::projects::{complete_input, file_data, ProjectReader};
use crate::sharing::access;
use crate::AppState;

async fn add_files_left_out_of_versions(state: &AppState, project_id: &str, files: &mut HashMap<String, Vec<u8>>) {
    let settings = settings::load(state).await;
    for file in file_data::load(state, project_id).await {
        if file.is_binary && !settings.keeps_file(file.content.len()) {
            files.entry(file.path).or_insert(file.content);
        }
    }
}

pub async fn get_version_pages(
    State(state): State<AppState>,
    Path((project_id, version_id)): Path<(String, String)>,
    SignedInUser(user_id): SignedInUser,
) -> PagesResult {
    let mut project = editable_project(&state, &project_id, &user_id).await?;
    let version_files = if version_id == CURRENT_VERSION {
        snapshot::capture(&state, &project_id).await.map_err(internal_error)?.files
    } else {
        let version = history::find_row(&state, &project_id, &version_id).await.map_err(internal_error)?.ok_or_else(version_not_found)?;
        project.entrypoint = version.entrypoint;
        snapshot::load_version_files(&state, &version.id).await.map_err(internal_error)?
    };

    let text_paths = version_files.iter().filter(|file| !file.is_binary()).map(|file| file.path.clone()).collect();
    let mut files: HashMap<String, Vec<u8>> = version_files.into_iter().map(|file| (file.path, file.content)).collect();
    add_files_left_out_of_versions(&state, &project_id, &mut files).await;

    let reader_id = Some(user_id);
    let (_, role) = access::project_access(&state, &project_id, &reader_id).await.ok_or_else(access::forbidden)?;
    let mut input = complete_input(&state, &project, files, text_paths, ProjectReader::for_role(role, &reader_id)).await;
    crate::drive::drawing_images::resolve(&state, &mut input).await;
    render_pages(input).await
}
