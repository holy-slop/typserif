use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::api::key_items::KeyItem;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ApiKeyView {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub rate_limit: i64,
    pub scopes: String,
    pub expires_at: Option<String>,
    pub include_shared: i64,
    pub limited_items: i64,
    #[sqlx(default)]
    pub custom_rate_limit: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
    pub scopes: Option<Vec<String>>,
    pub expires_in_days: Option<i64>,
    pub rate_limit: Option<i64>,
    #[serde(default)]
    pub include_shared: bool,
    pub items: Option<Vec<KeyItem>>,
}
