use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::SignedCookieJar;

use crate::db::sql;
use crate::security::hashing::sha256_hex;
use crate::security::user_content;
use crate::sharing::access::document_role;
use crate::AppState;

type ApiError = (StatusCode, String);

const SVG_TYPE: &str = "image/svg+xml";
const CHECK_BEFORE_REUSE: &str = "private, no-cache";

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Thumbnail not found".to_string())
}

fn is_known(headers: &HeaderMap, version: &str) -> bool {
    headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|known| known.split(',').any(|candidate| candidate.trim() == version))
}

pub async fn get_thumbnail(
    State(state): State<AppState>,
    Path(document_id): Path<String>,
    jar: SignedCookieJar,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let user_id = jar.get("session_user_id").map(|cookie| cookie.value().to_string());
    document_role(&state, &document_id, &user_id).await.ok_or_else(not_found)?;

    let svg = sqlx::query_as::<_, (Option<String>,)>(sql("SELECT thumbnail_svg FROM documents WHERE id = $1"))
        .bind(&document_id)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .and_then(|(svg,)| svg)
        .ok_or_else(not_found)?;

    let version = format!("W/\"{}\"", sha256_hex(svg.as_bytes()));
    let mut response = if is_known(&headers, &version) {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        user_content::response(SVG_TYPE, svg.into_bytes())
    };
    let version = HeaderValue::from_str(&version).map_err(crate::http::server_errors::hidden)?;
    response.headers_mut().insert(header::ETAG, version);
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(CHECK_BEFORE_REUSE));
    Ok(response)
}
