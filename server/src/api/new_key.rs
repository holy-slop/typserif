use std::collections::HashSet;

use axum::http::StatusCode;
use serde::Serialize;
use uuid::Uuid;

use super::authentication::{effective_rate_limit, ApiScope};
use super::key_items::{self, checked_items, KeyItem};
use super::keys::{generate_api_key, hash_key};
use super::models::CreateApiKeyRequest;
use super::permissions::{self, ApiPermissions};
use crate::db::sql;
use crate::http::server_errors::hidden;
use crate::AppState;

const PREFIX_LENGTH: usize = 11;
const MAX_NAME_LENGTH: usize = 100;
const MAX_KEY_LIFETIME_DAYS: i64 = 3650;

fn requested_scopes(requested: &Option<Vec<String>>, permissions: &ApiPermissions) -> Result<String, (StatusCode, String)> {
    let Some(requested) = requested else {
        return Ok(ApiScope::Render.as_str().to_string());
    };
    let mut scopes = Vec::new();
    for name in requested {
        let scope = ApiScope::parse(name).ok_or((StatusCode::BAD_REQUEST, format!("Unknown scope '{name}'")))?;
        if !permissions.allows(scope) {
            return Err((StatusCode::FORBIDDEN, format!("The '{}' scope is turned off on this server", scope.as_str())));
        }
        if !scopes.contains(&scope) {
            scopes.push(scope);
        }
    }
    if scopes.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Choose at least one scope".to_string()));
    }
    Ok(scopes.iter().map(|scope| scope.as_str()).collect::<Vec<_>>().join(","))
}

fn expiry_from_days(days: Option<i64>) -> Result<Option<String>, (StatusCode, String)> {
    match days {
        None | Some(0) => Ok(None),
        Some(days) if !(1..=MAX_KEY_LIFETIME_DAYS).contains(&days) => {
            Err((StatusCode::BAD_REQUEST, format!("Expiry must be between 1 and {MAX_KEY_LIFETIME_DAYS} days")))
        }
        Some(days) => Ok(Some(crate::accounts::sessions::format_time(chrono::Utc::now() + chrono::TimeDelta::days(days)))),
    }
}

fn clean_name(name: &str) -> Result<String, (StatusCode, String)> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH || name.chars().any(char::is_control) {
        return Err((StatusCode::BAD_REQUEST, format!("Key names are 1 to {MAX_NAME_LENGTH} characters on one line")));
    }
    Ok(name.to_string())
}

pub struct KeyPlan {
    name: String,
    scopes: String,
    expires_at: Option<String>,
    custom_rate_limit: i64,
    account_rate_limit: i64,
    include_shared: bool,
    items: Option<HashSet<KeyItem>>,
}

#[derive(Serialize)]
pub struct CreatedKey {
    pub id: String,
    pub name: String,
    pub key: String,
    pub prefix: String,
    pub created_at: String,
    pub scopes: String,
    pub expires_at: Option<String>,
    pub include_shared: i64,
    pub limited_items: i64,
    pub custom_rate_limit: Option<i64>,
    pub rate_limit: i64,
}

impl KeyPlan {
    pub async fn checked(state: &AppState, user_id: &str, request: CreateApiKeyRequest) -> Result<Self, (StatusCode, String)> {
        let name = clean_name(&request.name)?;
        let limits = super::limits::effective_limits(state, user_id).await;
        if !limits.api_enabled {
            return Err((StatusCode::FORBIDDEN, "API access is disabled for this account".to_string()));
        }
        if super::limits::key_count(state, user_id).await >= limits.max_keys {
            return Err((StatusCode::CONFLICT, format!("Maximum of {} API keys per account", limits.max_keys)));
        }

        let permissions = permissions::for_user(state, user_id).await.map_err(hidden)?;
        let scopes = requested_scopes(&request.scopes, &permissions)?;
        if request.include_shared && !permissions.allow_shared {
            return Err((StatusCode::FORBIDDEN, "Access to shared items is turned off on this server".to_string()));
        }
        let items = match request.items {
            Some(items) => Some(checked_items(state, user_id, items).await?),
            None => None,
        };
        let expires_at = expiry_from_days(request.expires_in_days)?;
        let custom_rate_limit = match request.rate_limit {
            Some(limit) if limit < 1 || limit > limits.rate_limit => {
                return Err((StatusCode::BAD_REQUEST, format!("Key rate limit must be between 1 and {}", limits.rate_limit)));
            }
            Some(limit) => limit,
            None => 0,
        };
        Ok(Self { name, scopes, expires_at, custom_rate_limit, account_rate_limit: limits.rate_limit, include_shared: request.include_shared, items })
    }

    pub async fn create(self, state: &AppState, user_id: &str) -> Result<CreatedKey, (StatusCode, String)> {
        let key = generate_api_key();
        let created = CreatedKey {
            id: Uuid::new_v4().to_string(),
            prefix: key[..PREFIX_LENGTH].to_string(),
            key,
            name: self.name,
            created_at: chrono::Utc::now().to_rfc3339(),
            scopes: self.scopes,
            expires_at: self.expires_at,
            include_shared: i64::from(self.include_shared),
            limited_items: i64::from(self.items.is_some()),
            custom_rate_limit: (self.custom_rate_limit > 0).then_some(self.custom_rate_limit),
            rate_limit: effective_rate_limit(self.custom_rate_limit, self.account_rate_limit),
        };

        let mut transaction = state.db.begin().await.map_err(hidden)?;
        sqlx::query(sql(
            "INSERT INTO api_keys (id, user_id, name, key_hash, key_prefix, created_at, rate_limit, scopes, expires_at, include_shared, limited_items) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        ))
        .bind(&created.id)
        .bind(user_id)
        .bind(&created.name)
        .bind(hash_key(&created.key))
        .bind(&created.prefix)
        .bind(&created.created_at)
        .bind(self.custom_rate_limit)
        .bind(&created.scopes)
        .bind(&created.expires_at)
        .bind(created.include_shared)
        .bind(created.limited_items)
        .execute(&mut *transaction)
        .await
        .map_err(hidden)?;
        if let Some(items) = &self.items {
            key_items::store(&mut transaction, &created.id, items).await.map_err(hidden)?;
        }
        transaction.commit().await.map_err(hidden)?;
        Ok(created)
    }
}
