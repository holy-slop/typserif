use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use crate::api::access::{self, CompileReader, Needed};
use crate::api::authentication::{authenticate, ApiScope};
use crate::api::options::{bad_request, page_image, RenderFormat, ALL_FORMATS};
use crate::api::render::render_to_response;
use crate::compile::render::PageImage;
use crate::compile::compiler::ProjectInput;
use crate::compile::latex;
use crate::drive::documents::versions::current_text;
use crate::drive::models::{Document, Project};
use crate::drive::projects::{assemble_project, ProjectReader};
use crate::packages::imports::{attach_imported, reader_account};
use crate::AppState;

#[derive(Deserialize)]
pub struct StoredRenderRequest {
    pub format: Option<String>,
    pub page: Option<usize>,
    pub scale: Option<f32>,
}

fn output_choices(request: &StoredRenderRequest) -> Result<(RenderFormat, PageImage), Response> {
    let format = RenderFormat::choose(request.format.as_deref(), RenderFormat::Pdf, ALL_FORMATS).map_err(bad_request)?;
    let image = page_image(request.page, request.scale).map_err(bad_request)?;
    Ok((format, image))
}

fn not_found(label: &str) -> Response {
    (StatusCode::NOT_FOUND, format!("{label} not found")).into_response()
}

pub async fn document_input(state: &AppState, document: &Document, text: String, reader: &CompileReader) -> ProjectInput {
    let files = crate::drive::documents::assets::compile_files(state, document, reader.role, &reader.user, Some(&text)).await;
    let mut input = latex::document_input(document, text, files);
    attach_imported(state, &mut input, &reader_account(&document.owner_id, reader.role, &reader.user)).await;
    crate::drive::drawing_images::resolve(state, &mut input).await;
    input
}

pub async fn project_input(state: &AppState, project: &Project, texts: HashMap<String, String>, reader: &CompileReader) -> ProjectInput {
    let mut input = assemble_project(state, project, texts, ProjectReader::for_role(reader.role, &reader.user)).await;
    crate::drive::drawing_images::resolve(state, &mut input).await;
    input
}

pub async fn render_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<String>,
    Json(payload): Json<StoredRenderRequest>,
) -> Response {
    let caller = match authenticate(&state, &headers, ApiScope::Render).await {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let (format, image) = match output_choices(&payload) {
        Ok(choices) => choices,
        Err(response) => return response,
    };

    let opened = match access::open_document(&state, &caller, &document_id, Needed::View).await {
        Ok(opened) if !latex::is_drawing(&opened.item) => opened,
        _ => return not_found("Document"),
    };
    let reader = opened.reader(&caller);
    let document = opened.item;

    let text = current_text(&state, &document.id).await.unwrap_or_default();
    let source = (!latex::is_latex(&document)).then_some(text.as_str());
    let input = document_input(&state, &document, text.clone(), &reader).await;
    render_to_response(input, format, image, source).await
}

pub async fn render_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<String>,
    Json(payload): Json<StoredRenderRequest>,
) -> Response {
    let caller = match authenticate(&state, &headers, ApiScope::Render).await {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let (format, image) = match output_choices(&payload) {
        Ok(choices) => choices,
        Err(response) => return response,
    };

    let opened = match access::open_project(&state, &caller, &project_id, Needed::View).await {
        Ok(opened) => opened,
        Err(response) => return response,
    };
    let reader = opened.reader(&caller);

    let input = project_input(&state, &opened.item, HashMap::new(), &reader).await;
    render_to_response(input, format, image, None).await
}
