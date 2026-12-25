use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::accounts::client_info::ClientInfo;
use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::api::authentication::ApiScope;
use crate::api::overrides::{self, ApiOverrides};
use crate::AppState;

const ALLOW_REVIEW_KEY: &str = "api.allow_review";
const ALLOW_EDITS_KEY: &str = "api.allow_edits";
const ALLOW_SHARED_KEY: &str = "api.allow_shared";
const ALLOW_GIT_KEY: &str = "api.allow_git";
const WRITE_RATE_LIMIT_KEY: &str = "api.write_rate_limit";
const MAX_TEXT_BYTES_KEY: &str = "api.max_text_bytes";

const MAX_WRITE_RATE_LIMIT: i64 = 10_000;
const MIN_TEXT_BYTES: i64 = 1024;
const MAX_TEXT_BYTES: i64 = 20 * 1024 * 1024;

type ApiError = (StatusCode, String);

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ApiPermissions {
    pub allow_review: bool,
    pub allow_edits: bool,
    pub allow_shared: bool,
    pub allow_git: bool,
    pub write_rate_limit: i64,
    pub max_text_bytes: i64,
}

impl Default for ApiPermissions {
    fn default() -> Self {
        Self { allow_review: false, allow_edits: false, allow_shared: false, allow_git: false, write_rate_limit: 30, max_text_bytes: 2 * 1024 * 1024 }
    }
}

impl ApiPermissions {
    pub fn allows(&self, scope: ApiScope) -> bool {
        match scope {
            ApiScope::Render | ApiScope::Read => true,
            ApiScope::Review => self.allow_review,
            ApiScope::Edit => self.allow_edits,
            ApiScope::Git => self.allow_git,
        }
    }

    fn with_overrides(self, overrides: &ApiOverrides) -> Self {
        Self {
            allow_review: overrides.allow_review.unwrap_or(self.allow_review),
            allow_edits: overrides.allow_edits.unwrap_or(self.allow_edits),
            allow_shared: overrides.allow_shared.unwrap_or(self.allow_shared),
            allow_git: overrides.allow_git.unwrap_or(self.allow_git),
            ..self
        }
    }

    fn validate(&self) -> Result<(), ApiError> {
        if !(1..=MAX_WRITE_RATE_LIMIT).contains(&self.write_rate_limit) {
            return Err((StatusCode::BAD_REQUEST, format!("Changes per minute must be between 1 and {MAX_WRITE_RATE_LIMIT}")));
        }
        if !(MIN_TEXT_BYTES..=MAX_TEXT_BYTES).contains(&self.max_text_bytes) {
            return Err((StatusCode::BAD_REQUEST, format!("The largest text must be between {MIN_TEXT_BYTES} and {MAX_TEXT_BYTES} bytes")));
        }
        Ok(())
    }
}

pub async fn load(state: &AppState) -> ApiPermissions {
    let settings = load_settings(state, "api.").await;
    let defaults = ApiPermissions::default();
    let flag = |key: &str, fallback: bool| settings.get(key).map_or(fallback, |value| value == "true");
    let number = |key: &str, fallback: i64| settings.get(key).and_then(|value| value.parse().ok()).unwrap_or(fallback);
    ApiPermissions {
        allow_review: flag(ALLOW_REVIEW_KEY, defaults.allow_review),
        allow_edits: flag(ALLOW_EDITS_KEY, defaults.allow_edits),
        allow_shared: flag(ALLOW_SHARED_KEY, defaults.allow_shared),
        allow_git: flag(ALLOW_GIT_KEY, defaults.allow_git),
        write_rate_limit: number(WRITE_RATE_LIMIT_KEY, defaults.write_rate_limit),
        max_text_bytes: number(MAX_TEXT_BYTES_KEY, defaults.max_text_bytes),
    }
}

pub async fn for_user(state: &AppState, user_id: &str) -> Result<ApiPermissions, sqlx::Error> {
    let overrides = overrides::load(state, user_id).await?;
    Ok(load(state).await.with_overrides(&overrides))
}

pub async fn get_permissions(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<ApiPermissions>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load(&state).await))
}

pub async fn update_permissions(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Json(payload): Json<ApiPermissions>,
) -> Result<Json<ApiPermissions>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    payload.validate()?;
    let entries = [
        (ALLOW_REVIEW_KEY, payload.allow_review.to_string()),
        (ALLOW_EDITS_KEY, payload.allow_edits.to_string()),
        (ALLOW_SHARED_KEY, payload.allow_shared.to_string()),
        (ALLOW_GIT_KEY, payload.allow_git.to_string()),
        (WRITE_RATE_LIMIT_KEY, payload.write_rate_limit.to_string()),
        (MAX_TEXT_BYTES_KEY, payload.max_text_bytes.to_string()),
    ];
    save_settings(&state, &entries).await.map_err(crate::http::server_errors::hidden)?;
    let details = format!(
        "review {}, edits {}, shared items {}, git {}, changes per minute {}, largest text {} bytes",
        payload.allow_review, payload.allow_edits, payload.allow_shared, payload.allow_git, payload.write_rate_limit, payload.max_text_bytes
    );
    crate::admin::audit::record(&state, &admin_id, &client, "settings.api_permissions", "", &details).await;
    Ok(Json(payload))
}

#[cfg(test)]
mod tests {
    use super::{ApiOverrides, ApiPermissions, ApiScope};

    #[test]
    fn writing_is_off_by_default() {
        let permissions = ApiPermissions::default();
        assert!(permissions.allows(ApiScope::Render) && permissions.allows(ApiScope::Read));
        assert!(!permissions.allows(ApiScope::Review) && !permissions.allows(ApiScope::Edit) && !permissions.allows(ApiScope::Git));
        assert!(!permissions.allow_shared);
    }

    #[test]
    fn one_person_can_differ_from_the_defaults() {
        let defaults = ApiPermissions { allow_review: true, ..ApiPermissions::default() };
        let overrides = ApiOverrides { allow_review: Some(false), allow_git: Some(true), ..ApiOverrides::default() };
        let permissions = defaults.with_overrides(&overrides);
        assert!(!permissions.allow_review && permissions.allow_git && !permissions.allow_edits);
    }

    #[test]
    fn each_switch_opens_one_scope() {
        let permissions = ApiPermissions { allow_review: true, ..ApiPermissions::default() };
        assert!(permissions.allows(ApiScope::Review) && !permissions.allows(ApiScope::Edit));
    }
}
