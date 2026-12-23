use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::*;

#[derive(Deserialize)]
pub struct FileNameQuery {
    pub name: String,
}

pub async fn pull_document_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<String>,
    Query(query): Query<FileNameQuery>,
) -> Result<Response, DesktopError> {
    let user_id = authenticate(&state, &headers).await?;
    let data = crate::drive::documents::assets::file_for_compile(&state, &document_id, &user_id, &query.name).await?;

    let version = format!("\"{}\"", content_hash(&data));
    let known_version = headers.get(header::IF_NONE_MATCH).and_then(|value| value.to_str().ok());
    if known_version == Some(version.as_str()) {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }
    Ok(([(header::CONTENT_TYPE, "application/octet-stream".to_string()), (header::ETAG, version)], data).into_response())
}
