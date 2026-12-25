pub mod account;
pub mod documents;
pub mod files;
pub mod folders;
pub mod project_versions;
pub mod projects;
pub mod search;
pub mod shared;
pub mod starred;
pub mod teams;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

pub(super) fn database_error(error: sqlx::Error) -> Response {
    tracing::warn!("Public API query failed: {error}");
    (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response()
}

pub(super) fn not_found(label: &str) -> Response {
    (StatusCode::NOT_FOUND, format!("{label} not found")).into_response()
}
