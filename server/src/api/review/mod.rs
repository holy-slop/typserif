pub mod comments;
pub mod suggestions;
mod targets;

use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use super::text::item::TextItem;
use super::text::place::{utf16_offset, Place};
use crate::api::authentication::ApiScope;
use crate::drive::projects::decode_text_blob;
use crate::realtime::text_positions::{Anchors, TextPositions};
use crate::AppState;

const READING: &[ApiScope] = &[ApiScope::Read, ApiScope::Review];
const REVIEWING: &[ApiScope] = &[ApiScope::Review];

#[derive(Deserialize)]
pub struct StatusQuery {
    pub status: Option<String>,
}

#[derive(Serialize)]
pub struct Located<T: Serialize> {
    #[serde(flatten)]
    pub item: T,
    pub from: Option<u32>,
    pub to: Option<u32>,
}

impl<T: Serialize> Located<T> {
    fn new(item: T, position: Option<(u32, u32)>) -> Self {
        Self { item, from: position.map(|(from, _)| from), to: position.map(|(_, to)| to) }
    }
}

struct AnchoredText {
    anchors: Anchors,
    text: String,
}

async fn anchored_text(state: &AppState, item: &TextItem, place: &Place) -> Result<Option<AnchoredText>, Response> {
    let current = item.current_state(state).await;
    let text = decode_text_blob(&current);
    let Some(range) = place.range_in(&text).map_err(IntoResponse::into_response)? else {
        return Ok(None);
    };
    let anchors = TextPositions::new(&current).anchors(utf16_offset(&text, range.start), utf16_offset(&text, range.end));
    let anchors = anchors.ok_or_else(|| crate::http::server_errors::hidden("a text position could not be encoded").into_response())?;
    Ok(Some(AnchoredText { anchors, text: text[range].to_string() }))
}
