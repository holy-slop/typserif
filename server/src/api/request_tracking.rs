use std::time::Instant;

use axum::extract::{MatchedPath, Request, State};
use axum::middleware::Next;
use axum::response::Response;

use super::authentication::identify_key;
use super::usage_buffer::{note_result, watch, FinishedRequest};
use crate::compile::limits;
use crate::AppState;

pub async fn track_requests(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let (key_id, user_id) = match identify_key(&state, request.headers()).await {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let path = request.extensions().get::<MatchedPath>().map_or("unknown", MatchedPath::as_str);
    let endpoint = format!("{} {path}", request.method());
    let started_at = chrono::Utc::now();
    let started = Instant::now();

    let (response, accepted) = limits::for_owner(format!("user:{user_id}"), watch(next.run(request))).await;

    let status = response.status();
    note_result(FinishedRequest {
        key_id,
        user_id,
        endpoint,
        started_at,
        elapsed: started.elapsed(),
        accepted,
        failed: status.is_client_error() || status.is_server_error(),
    });
    response
}
