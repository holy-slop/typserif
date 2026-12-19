use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CollaboratorView {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
    /// Folder shares only: whether the person may add items to the folder.
    #[serde(serialize_with = "flag_as_bool")]
    pub can_create: i64,
    /// Folder shares only: whether the person may delete items in the folder.
    #[serde(serialize_with = "flag_as_bool")]
    pub can_delete: i64,
}

fn flag_as_bool<S: serde::Serializer>(flag: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(*flag != 0)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InviteRequest {
    pub email: String,
    pub role: String,
    /// Folder shares only, and only for editors: let the person add items to the folder.
    #[serde(default)]
    pub can_create: bool,
    /// Folder shares only, and only for editors: let the person delete items in the folder.
    #[serde(default)]
    pub can_delete: bool,
}
