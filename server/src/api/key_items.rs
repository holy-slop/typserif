use std::collections::HashSet;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};
use sqlx::AnyConnection;

use crate::db::sql;
use crate::AppState;

const MAX_ITEMS: usize = 100;
const MAX_CHOICES: usize = 20;

type ApiError = (StatusCode, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyItemKind {
    Document,
    Project,
    Folder,
}

impl KeyItemKind {
    const ALL: [KeyItemKind; 3] = [KeyItemKind::Folder, KeyItemKind::Document, KeyItemKind::Project];

    fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Project => "project",
            Self::Folder => "folder",
        }
    }

    fn choices_query(self) -> &'static str {
        match self {
            Self::Document => {
                "SELECT id, title FROM documents WHERE deleted_at IS NULL AND (owner_id = $1 OR owner_id IN (SELECT team_id FROM team_members WHERE user_id = $2) \
                 OR id IN (SELECT document_id FROM collaborators WHERE user_id = $3)) ORDER BY updated_at DESC"
            }
            Self::Project => {
                "SELECT id, name FROM projects WHERE deleted_at IS NULL AND (owner_id = $1 OR owner_id IN (SELECT team_id FROM team_members WHERE user_id = $2) \
                 OR id IN (SELECT project_id FROM project_collaborators WHERE user_id = $3)) ORDER BY updated_at DESC"
            }
            Self::Folder => {
                "SELECT id, name FROM folders WHERE deleted_at IS NULL AND (owner_id = $1 OR owner_id IN (SELECT team_id FROM team_members WHERE user_id = $2) \
                 OR id IN (SELECT folder_id FROM folder_collaborators WHERE user_id = $3)) ORDER BY name ASC"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyItem {
    pub kind: KeyItemKind,
    pub id: String,
}

#[derive(Serialize)]
pub struct ItemChoice {
    #[serde(flatten)]
    item: KeyItem,
    title: String,
}

#[derive(Deserialize)]
pub struct ChoiceQuery {
    #[serde(default)]
    q: String,
}

#[derive(Debug, Default)]
pub struct ItemLimits {
    pub chosen: Vec<KeyItem>,
    documents: HashSet<String>,
    projects: HashSet<String>,
    folders: HashSet<String>,
}

impl ItemLimits {
    fn new(chosen: Vec<KeyItem>, folders: HashSet<String>) -> Self {
        let ids = |kind: KeyItemKind| chosen.iter().filter(|item| item.kind == kind).map(|item| item.id.clone()).collect();
        Self { documents: ids(KeyItemKind::Document), projects: ids(KeyItemKind::Project), folders, chosen }
    }

    pub fn folder(&self, folder_id: Option<&str>) -> bool {
        folder_id.is_some_and(|id| self.folders.contains(id))
    }

    pub fn document(&self, document_id: &str, folder_id: Option<&str>) -> bool {
        self.documents.contains(document_id) || self.folder(folder_id)
    }

    pub fn project(&self, project_id: &str, folder_id: Option<&str>) -> bool {
        self.projects.contains(project_id) || self.folder(folder_id)
    }

    pub fn file(&self, document_id: Option<&str>, folder_id: Option<&str>) -> bool {
        document_id.is_some_and(|id| self.documents.contains(id)) || self.folder(folder_id)
    }
}

async fn chosen_items(state: &AppState, key_id: &str) -> Result<Vec<KeyItem>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String)>(sql("SELECT kind, item_id FROM api_key_items WHERE key_id = $1"))
        .bind(key_id)
        .fetch_all(&state.db)
        .await?;
    let items = rows.into_iter().filter_map(|(kind, id)| {
        let kind = KeyItemKind::ALL.into_iter().find(|known| known.as_str() == kind)?;
        Some(KeyItem { kind, id })
    });
    Ok(items.collect())
}

async fn folders_with_subfolders(state: &AppState, key_id: &str) -> Result<HashSet<String>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String,)>(sql(
        "WITH RECURSIVE reachable(id, owner_id) AS ( \
             SELECT f.id, f.owner_id FROM folders f INNER JOIN api_key_items i ON i.item_id = f.id \
             WHERE i.key_id = $1 AND i.kind = 'folder' AND f.deleted_at IS NULL \
             UNION SELECT c.id, c.owner_id FROM folders c \
             INNER JOIN reachable r ON c.parent_id = r.id AND c.owner_id = r.owner_id WHERE c.deleted_at IS NULL \
         ) SELECT id FROM reachable",
    ))
    .bind(key_id)
    .fetch_all(&state.db)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn load(state: &AppState, key_id: &str) -> Result<ItemLimits, sqlx::Error> {
    let chosen = chosen_items(state, key_id).await?;
    let folders = folders_with_subfolders(state, key_id).await?;
    Ok(ItemLimits::new(chosen, folders))
}

async fn choices(state: &AppState, user_id: &str) -> Result<Vec<ItemChoice>, sqlx::Error> {
    let mut found = Vec::new();
    for kind in KeyItemKind::ALL {
        let rows = sqlx::query_as::<_, (String, String)>(sql(kind.choices_query()))
            .bind(user_id)
            .bind(user_id)
            .bind(user_id)
            .fetch_all(&state.db)
            .await?;
        found.extend(rows.into_iter().map(|(id, title)| ItemChoice { item: KeyItem { kind, id }, title }));
    }
    Ok(found)
}

pub async fn checked_items(state: &AppState, user_id: &str, requested: Vec<KeyItem>) -> Result<HashSet<KeyItem>, ApiError> {
    if requested.is_empty() || requested.len() > MAX_ITEMS {
        return Err((StatusCode::BAD_REQUEST, format!("Choose between 1 and {MAX_ITEMS} items")));
    }
    let available: HashSet<KeyItem> = choices(state, user_id)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .into_iter()
        .map(|choice| choice.item)
        .collect();
    let requested: HashSet<KeyItem> = requested.into_iter().collect();
    if !requested.is_subset(&available) {
        return Err((StatusCode::NOT_FOUND, "One of the chosen items was not found".to_string()));
    }
    Ok(requested)
}

pub async fn store(connection: &mut AnyConnection, key_id: &str, items: &HashSet<KeyItem>) -> Result<(), sqlx::Error> {
    for item in items {
        sqlx::query(sql("INSERT INTO api_key_items (key_id, kind, item_id) VALUES ($1, $2, $3)"))
            .bind(key_id)
            .bind(item.kind.as_str())
            .bind(&item.id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

pub async fn list_choices(State(state): State<AppState>, jar: SignedCookieJar, Query(query): Query<ChoiceQuery>) -> Result<Json<Vec<ItemChoice>>, ApiError> {
    let user_id = jar
        .get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;
    let wanted = query.q.trim().to_lowercase();
    let mut found = choices(&state, &user_id).await.map_err(crate::http::server_errors::hidden)?;
    found.retain(|choice| choice.title.to_lowercase().contains(&wanted));
    found.truncate(MAX_CHOICES);
    Ok(Json(found))
}

#[cfg(test)]
mod tests {
    use super::{ItemLimits, KeyItem, KeyItemKind};

    fn item(kind: KeyItemKind, id: &str) -> KeyItem {
        KeyItem { kind, id: id.to_string() }
    }

    #[test]
    fn only_chosen_items_are_allowed() {
        let limits = ItemLimits::new(vec![item(KeyItemKind::Document, "one")], Default::default());
        assert!(limits.document("one", None) && limits.document("one", Some("folder")));
        assert!(!limits.document("two", None) && !limits.project("one", None) && !limits.folder(None));
    }

    #[test]
    fn folders_include_what_is_in_them() {
        let folders = ["folder".to_string(), "subfolder".to_string()].into_iter().collect();
        let limits = ItemLimits::new(vec![item(KeyItemKind::Folder, "folder")], folders);
        assert!(limits.document("one", Some("subfolder")) && limits.project("two", Some("folder")));
        assert!(limits.file(None, Some("folder")) && !limits.file(None, None));
        assert!(!limits.document("one", Some("other")));
    }

    #[test]
    fn an_empty_list_allows_nothing() {
        let limits = ItemLimits::default();
        assert!(!limits.document("one", Some("folder")) && !limits.file(None, None));
    }
}
