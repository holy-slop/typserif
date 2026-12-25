pub mod documents;
pub mod project_files;
pub mod project_versions;
pub mod projects;
pub mod templates;
pub mod uploads;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use super::text::edits::{plan_edits, plan_replacement, TextEdit};
use super::text::item::TextItem;
use super::text::place::OffsetUnit;
use super::text::problem::TextProblem;
use super::text::{text_hash, with_unix_line_ends};
use crate::api::authentication::{ApiCaller, ApiScope};
use crate::AppState;

const EDITING: &[ApiScope] = &[ApiScope::Edit];
const MAX_TITLE_LENGTH: usize = 200;

#[derive(Deserialize)]
pub struct TextReplacement {
    pub content: String,
    pub base_hash: String,
}

#[derive(Deserialize)]
pub struct TextEdits {
    pub edits: Vec<TextEdit>,
    #[serde(default)]
    pub offsets: OffsetUnit,
}

impl TextEdits {
    fn added_bytes(&self) -> usize {
        let inserted: usize = self.edits.iter().map(|edit| edit.insert.len()).sum();
        let removed: usize = self.edits.iter().map(|edit| edit.expected.len()).sum();
        inserted.saturating_sub(removed)
    }
}

#[derive(Serialize)]
pub struct SavedText {
    pub id: String,
    pub hash: String,
}

async fn max_text_bytes(state: &AppState) -> usize {
    crate::api::permissions::load(state).await.max_text_bytes as usize
}

async fn check_size(state: &AppState, text: &str) -> Result<(), Response> {
    let limit = max_text_bytes(state).await;
    if text.len() > limit { Err(TextProblem::TooLarge(limit).into_response()) } else { Ok(()) }
}

fn bad_request(message: &str) -> Response {
    (StatusCode::BAD_REQUEST, message.to_string()).into_response()
}

fn clean_title(title: &str) -> Result<&str, Response> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > MAX_TITLE_LENGTH {
        return Err(bad_request("Titles are 1 to 200 characters"));
    }
    Ok(title)
}

impl TextItem {
    async fn replace(&self, state: &AppState, caller: &ApiCaller, payload: &TextReplacement) -> Result<SavedText, Response> {
        let max_bytes = max_text_bytes(state).await;
        let content = with_unix_line_ends(&payload.content);
        let added_bytes = content.len().saturating_sub(self.stored_bytes());
        let text = self.change(state, caller, added_bytes, |text| plan_replacement(text, &payload.base_hash, &content, max_bytes)).await?;
        Ok(SavedText { id: self.id().to_string(), hash: text_hash(&text) })
    }

    async fn edit(&self, state: &AppState, caller: &ApiCaller, payload: &TextEdits) -> Result<SavedText, Response> {
        let max_bytes = max_text_bytes(state).await;
        let text = self.change(state, caller, payload.added_bytes(), |text| plan_edits(text, &payload.edits, payload.offsets, max_bytes)).await?;
        Ok(SavedText { id: self.id().to_string(), hash: text_hash(&text) })
    }
}
