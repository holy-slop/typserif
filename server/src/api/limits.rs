use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::admin::users::require_admin;
use crate::api::authentication::ApiScope;
use crate::api::overrides::{self, ApiOverrides, OverrideRow};
use crate::AppState;
use crate::db::sql;

const ENABLED_KEY: &str = "api.enabled";
const RATE_LIMIT_KEY: &str = "api.rate_limit";
const MAX_KEYS_KEY: &str = "api.max_keys";
const DAILY_QUOTA_KEY: &str = "api.daily_quota";

const MAX_RATE_LIMIT: i64 = 100_000;
const MAX_KEYS_LIMIT: i64 = 1_000;
const MAX_DAILY_QUOTA: i64 = 100_000_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ApiLimits {
    pub api_enabled: bool,
    pub rate_limit: i64,
    pub max_keys: i64,
    pub daily_quota: i64,
}

impl Default for ApiLimits {
    fn default() -> Self {
        Self { api_enabled: true, rate_limit: 60, max_keys: 10, daily_quota: 0 }
    }
}

impl ApiLimits {
    fn with_overrides(self, overrides: &ApiOverrides) -> Self {
        Self {
            api_enabled: overrides.api_enabled.unwrap_or(self.api_enabled),
            rate_limit: overrides.rate_limit.unwrap_or(self.rate_limit),
            max_keys: overrides.max_keys.unwrap_or(self.max_keys),
            daily_quota: overrides.daily_quota.unwrap_or(self.daily_quota),
        }
    }
}

#[derive(FromRow)]
struct AccountRow {
    id: String,
    username: String,
    email: String,
    is_admin: i64,
    key_count: i64,
    requests_today: i64,
    #[sqlx(flatten)]
    overrides: OverrideRow,
}

#[derive(Serialize)]
pub struct UserApiAccess {
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub is_admin: bool,
    pub overrides: ApiOverrides,
    pub effective: ApiLimits,
    pub key_count: i64,
    pub requests_today: i64,
}

#[derive(Serialize)]
pub struct ApiAccessOverview {
    pub defaults: ApiLimits,
    pub users: Vec<UserApiAccess>,
}

#[derive(Serialize)]
pub struct OwnApiLimits {
    #[serde(flatten)]
    pub limits: ApiLimits,
    pub key_count: i64,
    pub requests_today: i64,
    pub scopes: Vec<&'static str>,
    pub allow_shared: bool,
}

type ApiError = (StatusCode, String);

fn internal_error(error: sqlx::Error) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

fn validate(name: &str, value: Option<i64>, minimum: i64, maximum: i64) -> Result<(), ApiError> {
    match value {
        Some(number) if number < minimum || number > maximum => Err((
            StatusCode::BAD_REQUEST,
            format!("{name} must be between {minimum} and {maximum}"),
        )),
        _ => Ok(()),
    }
}

fn validate_limits(rate_limit: Option<i64>, max_keys: Option<i64>, daily_quota: Option<i64>) -> Result<(), ApiError> {
    validate("Rate limit", rate_limit, 1, MAX_RATE_LIMIT)?;
    validate("Maximum keys", max_keys, 0, MAX_KEYS_LIMIT)?;
    validate("Daily quota", daily_quota, 0, MAX_DAILY_QUOTA)
}

pub async fn load_defaults(state: &AppState) -> ApiLimits {
    let rows = crate::admin::site_settings::load_settings(state, "api.").await;

    let mut defaults = ApiLimits::default();
    for (key, value) in rows {
        match key.as_str() {
            ENABLED_KEY => defaults.api_enabled = value == "true",
            RATE_LIMIT_KEY => defaults.rate_limit = value.parse().unwrap_or(defaults.rate_limit),
            MAX_KEYS_KEY => defaults.max_keys = value.parse().unwrap_or(defaults.max_keys),
            DAILY_QUOTA_KEY => defaults.daily_quota = value.parse().unwrap_or(defaults.daily_quota),
            _ => {}
        }
    }
    defaults
}

pub async fn effective_limits(state: &AppState, user_id: &str) -> ApiLimits {
    let defaults = load_defaults(state).await;
    defaults.with_overrides(&overrides::load(state, user_id).await.unwrap_or_default())
}

pub async fn requests_today(state: &AppState, user_id: &str) -> i64 {
    sqlx::query_as::<_, (i64,)>(
        sql("SELECT CAST(COALESCE(SUM(daily_usage.count), 0) AS BIGINT) FROM api_key_usage daily_usage \
         INNER JOIN api_keys k ON k.id = daily_usage.key_id \
         WHERE k.user_id = $1 AND daily_usage.date = $2")
    )
    .bind(user_id)
    .bind(today())
    .fetch_one(&state.db)
    .await
    .map(|(count,)| count)
    .unwrap_or(0)
}

pub async fn key_count(state: &AppState, user_id: &str) -> i64 {
    sqlx::query_as::<_, (i64,)>(sql("SELECT COUNT(*) FROM api_keys WHERE user_id = $1"))
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map(|(count,)| count)
        .unwrap_or(0)
}

pub async fn own_limits(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<OwnApiLimits>, ApiError> {
    let user_id = jar
        .get("session_user_id")
        .map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let permissions = crate::api::permissions::for_user(&state, &user_id).await.map_err(internal_error)?;
    Ok(Json(OwnApiLimits {
        allow_shared: permissions.allow_shared,
        scopes: ApiScope::ALL.into_iter().filter(|scope| permissions.allows(*scope)).map(ApiScope::as_str).collect(),
        limits: effective_limits(&state, &user_id).await,
        key_count: key_count(&state, &user_id).await,
        requests_today: requests_today(&state, &user_id).await,
    }))
}

pub async fn overview(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<ApiAccessOverview>, ApiError> {
    require_admin(&state, &jar).await?;
    let defaults = load_defaults(&state).await;

    let rows = sqlx::query_as::<_, AccountRow>(sql(
        "SELECT u.id, u.username, COALESCE(u.email, '') AS email, u.is_admin, \
                l.api_enabled, l.rate_limit, l.max_keys, l.daily_quota, l.allow_review, l.allow_edits, l.allow_shared, l.allow_git, \
                CAST((SELECT COUNT(*) FROM api_keys k WHERE k.user_id = u.id) AS BIGINT) AS key_count, \
                CAST((SELECT COALESCE(SUM(daily_usage.count), 0) FROM api_key_usage daily_usage \
                      INNER JOIN api_keys k ON k.id = daily_usage.key_id \
                      WHERE k.user_id = u.id AND daily_usage.date = $1) AS BIGINT) AS requests_today \
         FROM users u LEFT JOIN user_api_limits l ON l.user_id = u.id \
         WHERE u.account_kind = 'user' \
         ORDER BY u.username ASC",
    ))
    .bind(today())
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;

    let users = rows
        .into_iter()
        .map(|row| {
            let overrides = ApiOverrides::from(row.overrides);
            UserApiAccess {
                user_id: row.id,
                username: row.username,
                email: row.email,
                is_admin: row.is_admin != 0,
                effective: defaults.with_overrides(&overrides),
                overrides,
                key_count: row.key_count,
                requests_today: row.requests_today,
            }
        })
        .collect();

    Ok(Json(ApiAccessOverview { defaults, users }))
}

pub async fn update_defaults(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<ApiLimits>,
) -> Result<Json<ApiLimits>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    validate_limits(Some(payload.rate_limit), Some(payload.max_keys), Some(payload.daily_quota))?;

    let entries = [
        (ENABLED_KEY, payload.api_enabled.to_string()),
        (RATE_LIMIT_KEY, payload.rate_limit.to_string()),
        (MAX_KEYS_KEY, payload.max_keys.to_string()),
        (DAILY_QUOTA_KEY, payload.daily_quota.to_string()),
    ];

    crate::admin::site_settings::save_settings(&state, &entries).await.map_err(internal_error)?;

    crate::admin::audit::record(&state, &admin_id, &client, "settings.api_defaults", "", &format!("enabled {}, rate limit {}, max keys {}, daily quota {}", payload.api_enabled, payload.rate_limit, payload.max_keys, payload.daily_quota)).await;

    Ok(Json(payload))
}

pub async fn update_user_limits(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Path(user_id): Path<String>,
    Json(payload): Json<ApiOverrides>,
) -> Result<Json<ApiLimits>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    validate_limits(payload.rate_limit, payload.max_keys, payload.daily_quota)?;

    let user_exists = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM users WHERE id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    if user_exists.is_none() {
        return Err((StatusCode::NOT_FOUND, "User not found".to_string()));
    }

    overrides::save(&state, &user_id, &payload).await.map_err(internal_error)?;

    crate::admin::audit::record(&state, &admin_id, &client, "api.user_limits", &user_id, &format!("{:?}", payload)).await;

    Ok(Json(effective_limits(&state, &user_id).await))
}
