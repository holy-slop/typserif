use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::database_error;
use crate::api::authentication::{authenticate, ApiCaller, ApiScope};
use crate::compile::latex::DRAWING_LANGUAGE;
use crate::db::sql;
use crate::drive::content_search::{find_in_text, MAXIMUM_RESULTS, MINIMUM_QUERY_LENGTH};
use crate::drive::projects::decode_text_blob;
use crate::AppState;

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

#[derive(Serialize)]
pub struct SearchResult {
    pub kind: &'static str,
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub match_count: usize,
    pub snippet: Option<String>,
}

#[derive(FromRow)]
struct DocumentRow {
    id: String,
    folder_id: Option<String>,
    title: String,
    language: Option<String>,
    content: Option<Vec<u8>>,
}

#[derive(FromRow)]
struct FileRow {
    id: String,
    project_id: String,
    folder_id: Option<String>,
    path: String,
    content: Option<Vec<u8>>,
}

struct Candidate {
    kind: &'static str,
    id: String,
    project_id: Option<String>,
    title: String,
    content: Option<Vec<u8>>,
}

impl Candidate {
    fn matched(self, needle: &str) -> Option<SearchResult> {
        let found = self.content.and_then(|content| find_in_text(&decode_text_blob(&content), needle));
        if found.is_none() && !self.title.to_lowercase().contains(needle) {
            return None;
        }
        Some(SearchResult {
            kind: self.kind,
            id: self.id,
            project_id: self.project_id,
            title: self.title,
            match_count: found.as_ref().map_or(0, |found| found.count),
            snippet: found.map(|found| found.snippet),
        })
    }
}

async fn documents(state: &AppState, caller: &ApiCaller) -> Result<Vec<Candidate>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DocumentRow>(sql("SELECT id, folder_id, title, language, content FROM documents WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC"))
        .bind(&caller.account_id)
        .fetch_all(&state.db)
        .await?;
    let usable = rows.into_iter().filter(|row| caller.may_use_document(&row.id, row.folder_id.as_deref()));
    let candidates = usable.map(|row| {
        let is_drawing = row.language.as_deref() == Some(DRAWING_LANGUAGE);
        Candidate { kind: "document", id: row.id, project_id: None, title: row.title, content: row.content.filter(|_| !is_drawing) }
    });
    Ok(candidates.collect())
}

async fn projects(state: &AppState, caller: &ApiCaller) -> Result<Vec<Candidate>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, Option<String>, String)>(sql("SELECT id, folder_id, name FROM projects WHERE owner_id = $1 AND deleted_at IS NULL ORDER BY updated_at DESC"))
        .bind(&caller.account_id)
        .fetch_all(&state.db)
        .await?;
    let usable = rows.into_iter().filter(|(id, folder_id, _)| caller.may_use_project(id, folder_id.as_deref()));
    Ok(usable.map(|(id, _, title)| Candidate { kind: "project", id, project_id: None, title, content: None }).collect())
}

async fn project_files(state: &AppState, caller: &ApiCaller) -> Result<Vec<Candidate>, sqlx::Error> {
    let rows = sqlx::query_as::<_, FileRow>(sql(
        "SELECT f.id, f.project_id, p.folder_id, f.path, f.content FROM project_files f INNER JOIN projects p ON p.id = f.project_id \
         WHERE p.owner_id = $1 AND p.deleted_at IS NULL AND f.kind = 'text' ORDER BY p.updated_at DESC, f.path ASC",
    ))
    .bind(&caller.account_id)
    .fetch_all(&state.db)
    .await?;
    let usable = rows.into_iter().filter(|row| caller.may_use_project(&row.project_id, row.folder_id.as_deref()));
    let candidates = usable.map(|row| Candidate { kind: "project_file", id: row.id, project_id: Some(row.project_id), title: row.path, content: row.content });
    Ok(candidates.collect())
}

pub async fn search(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<SearchQuery>) -> Result<Json<Vec<SearchResult>>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let needle = query.q.trim().to_lowercase();
    if needle.chars().count() < MINIMUM_QUERY_LENGTH {
        return Err((StatusCode::BAD_REQUEST, format!("Search for at least {MINIMUM_QUERY_LENGTH} characters")).into_response());
    }
    let mut candidates = documents(&state, &caller).await.map_err(database_error)?;
    candidates.extend(projects(&state, &caller).await.map_err(database_error)?);
    candidates.extend(project_files(&state, &caller).await.map_err(database_error)?);

    let find = move || candidates.into_iter().filter_map(|candidate| candidate.matched(&needle)).take(MAXIMUM_RESULTS).collect::<Vec<_>>();
    let results = tokio::task::spawn_blocking(find).await.map_err(|error| crate::http::server_errors::hidden(error).into_response())?;
    Ok(Json(results))
}

#[cfg(test)]
mod tests {
    use super::Candidate;
    use crate::drive::projects::encode_text_blob;

    fn candidate(title: &str, text: &str) -> Candidate {
        Candidate { kind: "document", id: "id".to_string(), project_id: None, title: title.to_string(), content: Some(encode_text_blob(text)) }
    }

    #[test]
    fn titles_and_text_are_searched() {
        let by_text = candidate("Notes", "One Apple and one apple").matched("apple").unwrap();
        assert_eq!(by_text.match_count, 2);
        assert!(by_text.snippet.is_some());
        let by_title = candidate("Apple notes", "Nothing here").matched("apple").unwrap();
        assert_eq!(by_title.match_count, 0);
        assert!(by_title.snippet.is_none());
        assert!(candidate("Notes", "Nothing here").matched("apple").is_none());
    }
}
