use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use super::{clean_title, EDITING};
use crate::accounts::client_info::ClientInfo;
use crate::api::access;
use crate::api::authentication::authenticate_write;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::templates::create::{create_item, CreateFromTemplateRequest, CreatedItem};
use crate::AppState;

pub async fn create_from_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    client: ClientInfo,
    Json(mut payload): Json<CreateFromTemplateRequest>,
) -> Result<(StatusCode, Json<CreatedItem>), Response> {
    let caller = authenticate_write(&state, &headers, EDITING).await?;
    clean_title(&payload.title)?;
    payload.folder_id = access::creation_folder(&state, &caller, payload.folder_id).await?;
    let created = create_item(&state, &caller.account_id, &caller.account_id, payload).await.map_err(IntoResponse::into_response)?;
    notify_devices(&state, &caller.account_id, DeviceEvent::structure()).await;
    caller.record(&state, &client, "api_key.template_create", &created.id).await;
    Ok((StatusCode::CREATED, Json(created)))
}
