use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;

use super::{bad_request, check_size, clean_title, SavedText, TextEdits, TextReplacement, EDITING};
use crate::accounts::client_info::ClientInfo;
use crate::api::access::{self, Needed};
use crate::api::authentication::authenticate_write;
use crate::api::read::database_error;
use crate::api::read::documents::{document_source, DocumentSource};
use crate::api::text::item::TextItem;
use crate::api::text::with_unix_line_ends;
use crate::compile::latex::{parse_language, starter_text, DRAWING_LANGUAGE};
use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::documents::versions::{restore, save_manual_version, SaveVersionRequest, SaveVersionResponse};
use crate::drive::projects::encode_text_blob;
use crate::integrations::webhooks::{emit, EventDetails};
use crate::sharing::access::require_owned_folder;
use crate::AppState;

#[derive(Deserialize)]
pub struct NewDocument {
    title: String,
    folder_id: Option<String>,
    language: Option<String>,
    content: Option<String>,
}

pub async fn create_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Json(payload): Json<NewDocument>,
) -> Result<(StatusCode, Json<DocumentSource>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let folder_id = access::creation_folder(&state, &caller, payload.folder_id).await?;
    let title = clean_title(&payload.title)?;
    let language = parse_language(payload.language.as_deref()).map_err(IntoResponse::into_response)?;
    if language == DRAWING_LANGUAGE {
        return Err(bad_request("Drawings cannot be created through the API"));
    }
    require_owned_folder(&state, &folder_id, &caller.account_id).await.map_err(IntoResponse::into_response)?;

    let content = with_unix_line_ends(payload.content.as_deref().unwrap_or(starter_text(language)));
    check_size(&state, &content).await?;
    let stored = encode_text_blob(&content);
    crate::accounts::storage::ensure_room(&state, &caller.account_id, stored.len() as i64).await.map_err(IntoResponse::into_response)?;

    let document_id = Uuid::new_v4().to_string();
    sqlx::query(sql("INSERT INTO documents (id, owner_id, folder_id, title, content, language) VALUES ($1, $2, $3, $4, $5, $6)"))
        .bind(&document_id)
        .bind(&caller.account_id)
        .bind(&folder_id)
        .bind(title)
        .bind(stored)
        .bind(language)
        .execute(&state.db)
        .await
        .map_err(database_error)?;

    notify_devices(&state, &caller.account_id, DeviceEvent::structure()).await;
    let details = EventDetails { item_kind: "document", item_id: document_id.clone(), actor_id: caller.user_id.clone(), text: None };
    emit(&state, &caller.account_id, "created", details);
    caller.record(&state, &client, "api_key.document_create", &document_id).await;

    Ok((StatusCode::CREATED, Json(document_source(&state, &caller, &document_id).await?)))
}

pub async fn replace_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(document_id): Path<String>,
    Json(payload): Json<TextReplacement>,
) -> Result<Json<SavedText>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let item = TextItem::document(&state, &caller, &document_id, Needed::Edit).await?;
    let saved = item.replace(&state, &caller, &payload).await?;
    caller.record(&state, &client, "api_key.document_edit", &document_id).await;
    Ok(Json(saved))
}

pub async fn edit_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(document_id): Path<String>,
    Json(payload): Json<TextEdits>,
) -> Result<Json<SavedText>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let item = TextItem::document(&state, &caller, &document_id, Needed::Edit).await?;
    let saved = item.edit(&state, &caller, &payload).await?;
    caller.record(&state, &client, "api_key.document_edit", &document_id).await;
    Ok(Json(saved))
}

pub async fn save_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path(document_id): Path<String>,
    Json(payload): Json<SaveVersionRequest>,
) -> Result<Json<SaveVersionResponse>, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    access::document(&state, &caller, &document_id, Needed::Edit).await?;
    let saved = save_manual_version(&state, &document_id, caller.version_author(), payload.label).await.map_err(IntoResponse::into_response)?;
    caller.record(&state, &client, "api_key.version_create", &document_id).await;
    Ok(Json(saved))
}

pub async fn restore_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Path((document_id, version_id)): Path<(String, String)>,
) -> Result<StatusCode, Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    let document = access::document(&state, &caller, &document_id, Needed::Edit).await?;
    restore(&state, &document_id, &version_id, caller.version_author()).await.map_err(IntoResponse::into_response)?;
    notify_devices(&state, &document.owner_id, DeviceEvent::document(&document_id)).await;
    caller.record(&state, &client, "api_key.version_restore", &document_id).await;
    Ok(StatusCode::NO_CONTENT)
}
