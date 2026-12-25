use axum::http::StatusCode;
use axum::Json;

use crate::compile::compiler::ProjectInput;
use crate::compile::handlers::failure_diagnostics;
use crate::compile::render;

pub const CURRENT_VERSION: &str = "current";

pub type PagesResult = Result<Json<Vec<String>>, (StatusCode, String)>;

pub async fn render_pages(input: ProjectInput) -> PagesResult {
    render::preview(input).await.map(|preview| Json(preview.svgs)).map_err(|failure| {
        let messages: Vec<String> = failure_diagnostics(failure).into_iter().map(|diagnostic| diagnostic.message).collect();
        (StatusCode::UNPROCESSABLE_ENTITY, messages.join("\n"))
    })
}
