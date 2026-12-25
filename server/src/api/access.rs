use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::authentication::ApiCaller;
use super::read::not_found;
use crate::db::sql;
use crate::drive::models::{Document, Project};
use crate::sharing::access::{document_role, inherited_role, project_access, strongest_role, AccessRole};
use crate::teams::membership;
use crate::AppState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Needed {
    View,
    Comment,
    Edit,
}

impl Needed {
    fn is_met_by(self, role: AccessRole) -> bool {
        match self {
            Self::View => true,
            Self::Comment => role.can_comment(),
            Self::Edit => role.can_edit(),
        }
    }

    fn check(self, role: AccessRole) -> Result<(), Response> {
        if self.is_met_by(role) {
            return Ok(());
        }
        Err((StatusCode::FORBIDDEN, "Your role on this item does not allow this").into_response())
    }
}

pub struct CompileReader {
    pub role: AccessRole,
    pub user: Option<String>,
}

impl CompileReader {
    pub fn for_unsaved_text(self) -> Self {
        let role = if self.role == AccessRole::Owner { AccessRole::Owner } else { AccessRole::Editor };
        Self { role, ..self }
    }
}

pub struct Opened<T> {
    pub item: T,
    pub role: AccessRole,
    pub is_shared: bool,
}

impl<T> Opened<T> {
    pub fn reader(&self, caller: &ApiCaller) -> CompileReader {
        if caller.items.is_some() {
            return CompileReader { role: AccessRole::Editor, user: Some(String::new()) };
        }
        if self.is_shared {
            return CompileReader { role: self.role, user: Some(caller.user_id.clone()) };
        }
        CompileReader { role: AccessRole::Owner, user: Some(caller.account_id.clone()) }
    }
}

struct SharedItem<'a> {
    id: &'a str,
    owner_id: &'a str,
    folder_id: &'a Option<String>,
    role_query: &'static str,
}

async fn shared_role(state: &AppState, caller: &ApiCaller, item: SharedItem<'_>) -> Option<AccessRole> {
    if !caller.include_shared || membership(state, item.owner_id, &caller.user_id).await.is_some() {
        return None;
    }
    let direct = sqlx::query_as::<_, (String,)>(sql(item.role_query))
        .bind(item.id)
        .bind(&caller.user_id)
        .fetch_optional(&state.db)
        .await
        .ok()?
        .and_then(|(role,)| AccessRole::from_share_role(&role));
    let inherited = inherited_role(state, item.folder_id, item.owner_id, &Some(caller.user_id.clone())).await;
    strongest_role(direct, inherited)
}

async fn find_document(state: &AppState, caller: &ApiCaller, document_id: &str) -> Option<Opened<Document>> {
    let (document, role) = document_role(state, document_id, &Some(caller.user_id.clone())).await?;
    if !caller.may_use_document(&document.id, document.folder_id.as_deref()) {
        return None;
    }
    if document.owner_id == caller.account_id {
        return Some(Opened { item: document, role, is_shared: false });
    }
    let shared = SharedItem {
        id: &document.id,
        owner_id: &document.owner_id,
        folder_id: &document.folder_id,
        role_query: "SELECT role FROM collaborators WHERE document_id = $1 AND user_id = $2",
    };
    let role = shared_role(state, caller, shared).await?;
    Some(Opened { item: document, role, is_shared: true })
}

async fn find_project(state: &AppState, caller: &ApiCaller, project_id: &str) -> Option<Opened<Project>> {
    let (project, role) = project_access(state, project_id, &Some(caller.user_id.clone())).await?;
    if !caller.may_use_project(&project.id, project.folder_id.as_deref()) {
        return None;
    }
    if project.owner_id == caller.account_id {
        return Some(Opened { item: project, role, is_shared: false });
    }
    let shared = SharedItem {
        id: &project.id,
        owner_id: &project.owner_id,
        folder_id: &project.folder_id,
        role_query: "SELECT role FROM project_collaborators WHERE project_id = $1 AND user_id = $2",
    };
    let role = shared_role(state, caller, shared).await?;
    Some(Opened { item: project, role, is_shared: true })
}

pub async fn open_document(state: &AppState, caller: &ApiCaller, document_id: &str, needed: Needed) -> Result<Opened<Document>, Response> {
    let opened = find_document(state, caller, document_id).await.ok_or_else(|| not_found("Document"))?;
    needed.check(opened.role)?;
    Ok(opened)
}

pub async fn open_project(state: &AppState, caller: &ApiCaller, project_id: &str, needed: Needed) -> Result<Opened<Project>, Response> {
    let opened = find_project(state, caller, project_id).await.ok_or_else(|| not_found("Project"))?;
    needed.check(opened.role)?;
    Ok(opened)
}

pub async fn document(state: &AppState, caller: &ApiCaller, document_id: &str, needed: Needed) -> Result<Document, Response> {
    open_document(state, caller, document_id, needed).await.map(|opened| opened.item)
}

pub async fn project(state: &AppState, caller: &ApiCaller, project_id: &str, needed: Needed) -> Result<Project, Response> {
    open_project(state, caller, project_id, needed).await.map(|opened| opened.item)
}

pub async fn document_history(state: &AppState, caller: &ApiCaller, document_id: &str) -> Result<(), Response> {
    let opened = open_document(state, caller, document_id, Needed::View).await?;
    if opened.is_shared { Needed::Edit.check(opened.role) } else { Ok(()) }
}

pub async fn creation_folder(state: &AppState, caller: &ApiCaller, folder_id: Option<String>) -> Result<Option<String>, Response> {
    require_writable_space(state, caller).await?;
    let folder_id = folder_id.filter(|id| !id.is_empty());
    if !caller.may_use_folder(folder_id.as_deref()) {
        return Err((StatusCode::FORBIDDEN, "This API key can only add items to its chosen folders").into_response());
    }
    Ok(folder_id)
}

async fn require_writable_space(state: &AppState, caller: &ApiCaller) -> Result<(), Response> {
    if caller.account_id == caller.user_id {
        return Ok(());
    }
    let can_write = membership(state, &caller.account_id, &caller.user_id).await.is_some_and(|role| role.can_change_content());
    if can_write { Ok(()) } else { Err((StatusCode::FORBIDDEN, "Viewers cannot change team content").into_response()) }
}

#[cfg(test)]
mod tests {
    use super::{AccessRole, Needed};

    #[test]
    fn roles_limit_what_a_key_can_do() {
        assert!(Needed::View.is_met_by(AccessRole::Viewer));
        assert!(!Needed::Comment.is_met_by(AccessRole::Viewer));
        assert!(Needed::Comment.is_met_by(AccessRole::Suggester));
        assert!(!Needed::Edit.is_met_by(AccessRole::Suggester));
        assert!(Needed::Edit.is_met_by(AccessRole::Editor) && Needed::Edit.is_met_by(AccessRole::Owner));
    }
}
