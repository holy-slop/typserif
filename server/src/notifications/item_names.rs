use std::collections::HashMap;

use super::delivery::StoredNotification;
use crate::db::sql_owned;
use crate::AppState;

pub struct ItemNames {
    projects: HashMap<String, String>,
    documents: HashMap<String, (String, Option<String>)>,
}

fn unique_ids(notifications: &[StoredNotification], projects: bool) -> Vec<&str> {
    let mut ids: Vec<&str> = notifications
        .iter()
        .filter(|notification| (notification.item_kind == "project") == projects)
        .map(|notification| notification.item_id.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn placeholders(count: usize) -> String {
    (1..=count).map(|index| format!("${index}")).collect::<Vec<_>>().join(", ")
}

async fn project_names(state: &AppState, ids: &[&str]) -> HashMap<String, String> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let statement = format!("SELECT id, name FROM projects WHERE id IN ({})", placeholders(ids.len()));
    let mut query = sqlx::query_as::<_, (String, String)>(sql_owned(statement));
    for id in ids {
        query = query.bind(id.to_string());
    }
    query.fetch_all(&state.db).await.unwrap_or_default().into_iter().collect()
}

async fn document_names(state: &AppState, ids: &[&str]) -> HashMap<String, (String, Option<String>)> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let statement = format!("SELECT id, title, language FROM documents WHERE id IN ({})", placeholders(ids.len()));
    let mut query = sqlx::query_as::<_, (String, String, Option<String>)>(sql_owned(statement));
    for id in ids {
        query = query.bind(id.to_string());
    }
    let rows = query.fetch_all(&state.db).await.unwrap_or_default();
    rows.into_iter().map(|(id, title, language)| (id, (title, language))).collect()
}

impl ItemNames {
    pub async fn load(state: &AppState, notifications: &[StoredNotification]) -> Self {
        Self {
            projects: project_names(state, &unique_ids(notifications, true)).await,
            documents: document_names(state, &unique_ids(notifications, false)).await,
        }
    }

    pub fn name_and_path(&self, notification: &StoredNotification) -> (String, String) {
        if notification.item_kind == "project" {
            self.project(notification)
        } else {
            self.document(notification)
        }
    }

    fn project(&self, notification: &StoredNotification) -> (String, String) {
        let name = self.projects.get(&notification.item_id).cloned();
        let mut path = format!("/project/{}", notification.item_id);
        if let Some(file_id) = &notification.file_id {
            path.push_str(&format!("?file={file_id}"));
            if let Some(comment_id) = &notification.comment_id {
                path.push_str(&format!("&comment={comment_id}"));
            }
        }
        (name.unwrap_or_else(|| "a project".to_string()), path)
    }

    fn document(&self, notification: &StoredNotification) -> (String, String) {
        let found = self.documents.get(&notification.item_id);
        let is_drawing = found.is_some_and(|(_, language)| language.as_deref() == Some("drawing"));
        let base = if is_drawing { "/drawing" } else { "/doc" };
        let mut path = format!("{base}/{}", notification.item_id);
        if let Some(comment_id) = &notification.comment_id {
            path.push_str(&format!("?comment={comment_id}"));
        }
        (found.map(|(title, _)| title.clone()).unwrap_or_else(|| "a document".to_string()), path)
    }
}
