use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use super::text_hash;

#[derive(Debug, PartialEq, Eq)]
pub enum TextProblem {
    Changed { message: String, hash: String },
    Invalid(String),
    TooLarge(usize),
}

impl TextProblem {
    pub fn changed(message: &str, current: &str) -> Self {
        Self::Changed { message: message.to_string(), hash: text_hash(current) }
    }

    pub fn invalid(message: &str) -> Self {
        Self::Invalid(message.to_string())
    }
}

impl IntoResponse for TextProblem {
    fn into_response(self) -> Response {
        match self {
            Self::Changed { message, hash } => (StatusCode::CONFLICT, Json(json!({ "error": message, "hash": hash }))).into_response(),
            Self::Invalid(message) => (StatusCode::BAD_REQUEST, message).into_response(),
            Self::TooLarge(limit) => (StatusCode::PAYLOAD_TOO_LARGE, format!("Texts can be up to {limit} bytes")).into_response(),
        }
    }
}
