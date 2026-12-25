use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::{current_text, find_version, internal_error, require_editor};
use crate::accounts::signed_in::SignedInUser;
use crate::compile::handlers::{compile_input, CompileRequest};
use crate::compile::version_pages::{render_pages, PagesResult, CURRENT_VERSION};
use crate::AppState;

pub async fn get_version_pages(
    State(state): State<AppState>,
    Path((document_id, version_id)): Path<(String, String)>,
    SignedInUser(user_id): SignedInUser,
) -> PagesResult {
    require_editor(&state, &document_id, &user_id).await?;
    let text = if version_id == CURRENT_VERSION {
        current_text(&state, &document_id).await
    } else {
        find_version(&state, &document_id, &version_id).await.map_err(internal_error)?.map(|version| version.content)
    };
    let text = text.ok_or((StatusCode::NOT_FOUND, "Version not found".to_string()))?;
    let request = CompileRequest { text: Some(text), document_id: Some(document_id), project_id: None, files: None, known_pages: None };
    let input = compile_input(&state, &request, &Some(user_id))
        .await
        .ok_or((StatusCode::BAD_REQUEST, "This item has no pages to compare".to_string()))?;
    render_pages(input).await
}
