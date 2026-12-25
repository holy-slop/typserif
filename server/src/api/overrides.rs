use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::db::{sql, timestamp_now};
use crate::AppState;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ApiOverrides {
    pub api_enabled: Option<bool>,
    pub rate_limit: Option<i64>,
    pub max_keys: Option<i64>,
    pub daily_quota: Option<i64>,
    pub allow_review: Option<bool>,
    pub allow_edits: Option<bool>,
    pub allow_shared: Option<bool>,
    pub allow_git: Option<bool>,
}

#[derive(FromRow)]
pub struct OverrideRow {
    api_enabled: Option<i64>,
    rate_limit: Option<i64>,
    max_keys: Option<i64>,
    daily_quota: Option<i64>,
    allow_review: Option<i64>,
    allow_edits: Option<i64>,
    allow_shared: Option<i64>,
    allow_git: Option<i64>,
}

impl From<OverrideRow> for ApiOverrides {
    fn from(row: OverrideRow) -> Self {
        let flag = |value: Option<i64>| value.map(|number| number != 0);
        Self {
            api_enabled: flag(row.api_enabled),
            rate_limit: row.rate_limit,
            max_keys: row.max_keys,
            daily_quota: row.daily_quota,
            allow_review: flag(row.allow_review),
            allow_edits: flag(row.allow_edits),
            allow_shared: flag(row.allow_shared),
            allow_git: flag(row.allow_git),
        }
    }
}

impl ApiOverrides {
    fn is_empty(&self) -> bool {
        let flags = [self.api_enabled, self.allow_review, self.allow_edits, self.allow_shared, self.allow_git];
        let numbers = [self.rate_limit, self.max_keys, self.daily_quota];
        flags.iter().all(Option::is_none) && numbers.iter().all(Option::is_none)
    }
}

pub async fn load(state: &AppState, user_id: &str) -> Result<ApiOverrides, sqlx::Error> {
    let row = sqlx::query_as::<_, OverrideRow>(sql(
        "SELECT api_enabled, rate_limit, max_keys, daily_quota, allow_review, allow_edits, allow_shared, allow_git FROM user_api_limits WHERE user_id = $1",
    ))
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?;
    Ok(row.map(ApiOverrides::from).unwrap_or_default())
}

pub async fn save(state: &AppState, user_id: &str, overrides: &ApiOverrides) -> Result<(), sqlx::Error> {
    if overrides.is_empty() {
        sqlx::query(sql("DELETE FROM user_api_limits WHERE user_id = $1")).bind(user_id).execute(&state.db).await?;
        return Ok(());
    }
    let number = |flag: Option<bool>| flag.map(i64::from);
    sqlx::query(sql(
        "INSERT INTO user_api_limits (user_id, api_enabled, rate_limit, max_keys, daily_quota, allow_review, allow_edits, allow_shared, allow_git, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (user_id) DO UPDATE SET api_enabled = excluded.api_enabled, rate_limit = excluded.rate_limit, \
         max_keys = excluded.max_keys, daily_quota = excluded.daily_quota, allow_review = excluded.allow_review, allow_edits = excluded.allow_edits, \
         allow_shared = excluded.allow_shared, allow_git = excluded.allow_git, updated_at = excluded.updated_at",
    ))
    .bind(user_id)
    .bind(number(overrides.api_enabled))
    .bind(overrides.rate_limit)
    .bind(overrides.max_keys)
    .bind(overrides.daily_quota)
    .bind(number(overrides.allow_review))
    .bind(number(overrides.allow_edits))
    .bind(number(overrides.allow_shared))
    .bind(number(overrides.allow_git))
    .bind(timestamp_now())
    .execute(&state.db)
    .await?;
    Ok(())
}
