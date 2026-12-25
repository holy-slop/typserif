use axum::http::StatusCode;

use crate::drive::models::{Document, Project};
use crate::AppState;
use crate::db::sql;

pub use crate::sharing::live_sessions::{
    register_session, revalidate_local, revalidate_resource, revoke_device_sessions, revoke_device_sessions_local, revoke_user_sessions,
    revoke_user_sessions_local, unregister_session,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessRole {
    Owner,
    Editor,
    Suggester,
    Viewer,
}

impl AccessRole {
    pub fn from_share_role(role: &str) -> Option<Self> {
        match role {
            "editor" => Some(Self::Editor),
            "suggester" => Some(Self::Suggester),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn can_edit(self) -> bool {
        matches!(self, Self::Owner | Self::Editor)
    }

    pub fn can_suggest(self) -> bool {
        matches!(self, Self::Owner | Self::Editor | Self::Suggester)
    }

    pub fn can_comment(self) -> bool {
        self.can_suggest()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Editor => "editor",
            Self::Suggester => "suggester",
            Self::Viewer => "viewer",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Owner => 3,
            Self::Editor => 2,
            Self::Suggester => 1,
            Self::Viewer => 0,
        }
    }
}

pub fn strongest_role(first: Option<AccessRole>, second: Option<AccessRole>) -> Option<AccessRole> {
    match (first, second) {
        (Some(a), Some(b)) => Some(if a.rank() >= b.rank() { a } else { b }),
        (role, None) | (None, role) => role,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resource {
    Document(String),
    Project(String),
}

pub fn forbidden() -> (StatusCode, String) {
    (StatusCode::FORBIDDEN, "You do not have access to this item".to_string())
}

/// A user's access to a folder and the items directly inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderAccess {
    pub owner_id: String,
    pub role: AccessRole,
    /// Whether the user may add documents, drawings, projects, files and folders, which then belong to the folder's owner.
    pub can_create: bool,
    /// Whether the user may move items of the folder's owner from this folder to the owner's trash.
    pub can_delete: bool,
}

type FolderShareRow = (String, Option<String>, Option<i64>, Option<i64>);

/// The folder's owner gets everything. Others get the strongest of their team role and the folder shares on the folder and
/// its ancestors. Shares can only let editors create and delete; team roles never do.
pub async fn folder_access(state: &AppState, folder_id: &str, user_id: &str) -> Option<FolderAccess> {
    let ancestors = sqlx::query_as::<_, FolderShareRow>(
        sql("WITH RECURSIVE ancestors(id, parent_id, owner_id) AS ( \
             SELECT id, parent_id, owner_id FROM folders WHERE id = $1 AND deleted_at IS NULL \
             UNION ALL SELECT f.id, f.parent_id, f.owner_id FROM folders f \
             INNER JOIN ancestors a ON f.id = a.parent_id AND f.owner_id = a.owner_id \
         ) SELECT a.owner_id, c.role, CAST(c.can_create AS BIGINT), CAST(c.can_delete AS BIGINT) FROM ancestors a \
         LEFT JOIN folder_collaborators c ON c.folder_id = a.id AND c.user_id = $2")
    )
    .bind(folder_id)
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .ok()?;

    let owner_id = ancestors.first()?.0.clone();
    if owner_id == user_id {
        return Some(FolderAccess { owner_id, role: AccessRole::Owner, can_create: true, can_delete: true });
    }
    let mut access = FolderAccess { role: AccessRole::Viewer, can_create: false, can_delete: false, owner_id };
    let mut role = crate::teams::content_role(state, &access.owner_id, user_id).await;
    for (_, share_role, can_create, can_delete) in &ancestors {
        let Some(share_role) = share_role.as_deref().and_then(AccessRole::from_share_role) else {
            continue;
        };
        role = strongest_role(role, Some(share_role));
        if share_role.can_edit() {
            access.can_create |= can_create.unwrap_or(0) != 0;
            access.can_delete |= can_delete.unwrap_or(0) != 0;
        }
    }
    access.role = role?;
    Some(access)
}

pub async fn folder_role(state: &AppState, folder_id: &str, user_id: &Option<String>) -> Option<AccessRole> {
    folder_access(state, folder_id, user_id.as_deref()?).await.map(|access| access.role)
}

pub async fn folder_owner(state: &AppState, folder_id: &str) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT owner_id FROM folders WHERE id = $1 AND deleted_at IS NULL"))
        .bind(folder_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(owner_id,)| owner_id)
}

pub async fn inherited_role(
    state: &AppState,
    folder_id: &Option<String>,
    item_owner_id: &str,
    user_id: &Option<String>,
) -> Option<AccessRole> {
    let folder_id = folder_id.as_deref()?;
    if folder_owner(state, folder_id).await.as_deref() != Some(item_owner_id) {
        return None;
    }
    folder_role(state, folder_id, user_id).await.map(|role| match role {
        AccessRole::Owner => AccessRole::Editor,
        other => other,
    })
}

pub async fn require_owned_folder(
    state: &AppState,
    folder_id: &Option<String>,
    user_id: &str,
) -> Result<(), (StatusCode, String)> {
    let Some(folder_id) = folder_id.as_deref().filter(|id| !id.is_empty()) else {
        return Ok(());
    };
    if folder_owner(state, folder_id).await.as_deref() == Some(user_id) {
        Ok(())
    } else {
        Err((StatusCode::NOT_FOUND, "Folder not found".to_string()))
    }
}

/// The account that owns an item created in `folder_id` by `user_id`: the user in their own folders and at the top level,
/// the folder's owner when a folder share lets the user create there.
pub async fn owner_for_new_item(state: &AppState, folder_id: &Option<String>, user_id: &str) -> Result<String, (StatusCode, String)> {
    let Some(folder_id) = folder_id.as_deref().filter(|id| !id.is_empty()) else {
        return Ok(user_id.to_string());
    };
    match folder_access(state, folder_id, user_id).await {
        Some(access) if access.owner_id == user_id || access.can_create => Ok(access.owner_id),
        Some(_) => Err((StatusCode::FORBIDDEN, "You can't add items to this folder".to_string())),
        None => Err((StatusCode::NOT_FOUND, "Folder not found".to_string())),
    }
}

/// Lets `user_id` rename an item of `item_owner_id` that sits in `folder_id`: the owner may, and so may someone whose share
/// of that folder lets them add items there. Anything beyond the name (moving it, its links) stays with the owner, so callers
/// pass `only_renaming` = false when the request changes more.
pub async fn require_rename_access(
    state: &AppState,
    folder_id: Option<&str>,
    item_owner_id: &str,
    user_id: &str,
    only_renaming: bool,
    not_found: (StatusCode, String),
) -> Result<(), (StatusCode, String)> {
    if item_owner_id == user_id {
        return Ok(());
    }
    let Some(folder_id) = folder_id else {
        return Err(not_found);
    };
    match folder_access(state, folder_id, user_id).await {
        Some(access) if access.owner_id == item_owner_id && access.can_create && only_renaming => Ok(()),
        Some(access) if access.owner_id == item_owner_id && access.can_create => {
            Err((StatusCode::FORBIDDEN, "Only the owner can move or share this item".to_string()))
        }
        Some(access) if access.owner_id == item_owner_id => Err((StatusCode::FORBIDDEN, "You can't rename items in this folder".to_string())),
        _ => Err(not_found),
    }
}

pub async fn require_folder_access(
    state: &AppState,
    folder_id: &str,
    user_id: &str,
) -> Result<AccessRole, (StatusCode, String)> {
    folder_role(state, folder_id, &Some(user_id.to_string()))
        .await
        .ok_or((StatusCode::NOT_FOUND, "Folder not found".to_string()))
}

pub async fn document_role(
    state: &AppState,
    document_id: &str,
    user_id: &Option<String>,
) -> Option<(Document, AccessRole)> {
    let document = sqlx::query_as::<_, Document>(
        sql("SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, link_password_hash, link_expires_at, created_at, updated_at, language FROM documents WHERE id = $1 AND deleted_at IS NULL")
    )
    .bind(document_id)
    .fetch_optional(&state.db)
    .await
    .ok()??;

    let mut role = None;
    if let Some(uid) = user_id {
        if &document.owner_id == uid {
            return Some((document, AccessRole::Owner));
        }
        role = sqlx::query_as::<_, (String,)>(
            sql("SELECT role FROM collaborators WHERE document_id = $1 AND user_id = $2")
        )
        .bind(document_id)
        .bind(uid)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(role,)| AccessRole::from_share_role(&role));
        role = strongest_role(role, inherited_role(state, &document.folder_id, &document.owner_id, user_id).await);
        role = strongest_role(role, crate::teams::content_role(state, &document.owner_id, uid).await);
    }

    let public_role = crate::sharing::links::public_access(
        &document.id,
        document.public_role.as_deref(),
        document.link_password_hash.as_deref(),
        document.link_expires_at.as_deref(),
    );
    strongest_role(role, public_role).map(|role| (document, role))
}

pub async fn project_access(
    state: &AppState,
    project_id: &str,
    user_id: &Option<String>,
) -> Option<(Project, AccessRole)> {
    let (project, role) = crate::drive::projects::project_role(state, project_id, user_id).await?;
    let role = if role == "owner" {
        AccessRole::Owner
    } else {
        AccessRole::from_share_role(&role)?
    };
    Some((project, role))
}

pub(crate) async fn current_role(state: &AppState, resource: &Resource, user_id: &Option<String>) -> Option<AccessRole> {
    match resource {
        Resource::Document(id) => document_role(state, id, user_id).await.map(|(_, role)| role),
        Resource::Project(id) => project_access(state, id, user_id).await.map(|(_, role)| role),
    }
}
