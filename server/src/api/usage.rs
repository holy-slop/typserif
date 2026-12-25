use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use chrono::{TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::db::sql_owned;
use crate::AppState;

const TOP_ENDPOINTS: i64 = 10;
const SUMS: &str = "CAST(SUM(u.count) AS BIGINT) AS count, CAST(SUM(u.failed) AS BIGINT) AS failed, \
     CAST(SUM(u.rejected) AS BIGINT) AS rejected, CAST(SUM(u.total_ms) AS BIGINT) AS total_ms";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Period {
    #[serde(rename = "1hr")]
    Hour,
    #[serde(rename = "1day")]
    Day,
    #[default]
    #[serde(rename = "1week")]
    Week,
    #[serde(rename = "1month")]
    Month,
}

struct Source {
    table: &'static str,
    time_column: &'static str,
    bucket: &'static str,
}

impl Period {
    fn source(self) -> Source {
        match self {
            Self::Hour => Source { table: "api_key_usage_detail", time_column: "u.minute", bucket: "u.minute" },
            Self::Day => Source { table: "api_key_usage_detail", time_column: "u.minute", bucket: "SUBSTR(u.minute, 1, 13)" },
            Self::Week | Self::Month => Source { table: "api_key_usage", time_column: "u.date", bucket: "u.date" },
        }
    }

    fn is_daily(self) -> bool {
        matches!(self, Self::Week | Self::Month)
    }

    fn start(self) -> String {
        let (length, format) = match self {
            Self::Hour => (TimeDelta::minutes(59), "%Y-%m-%d %H:%M"),
            Self::Day => (TimeDelta::hours(23), "%Y-%m-%d %H:00"),
            Self::Week => (TimeDelta::days(6), "%Y-%m-%d"),
            Self::Month => (TimeDelta::days(29), "%Y-%m-%d"),
        };
        (Utc::now() - length).format(format).to_string()
    }
}

#[derive(Deserialize)]
pub struct UsageQuery {
    #[serde(default)]
    period: Period,
    #[serde(default)]
    key_id: String,
}

#[derive(Serialize, FromRow)]
pub struct UsagePoint {
    date: String,
    count: i64,
    failed: i64,
    rejected: i64,
    total_ms: i64,
}

#[derive(Serialize, FromRow)]
pub struct KeyUsage {
    id: String,
    name: String,
    count: i64,
    failed: i64,
    rejected: i64,
    total_ms: i64,
}

#[derive(Serialize, FromRow)]
pub struct EndpointUsage {
    endpoint: String,
    count: i64,
    failed: i64,
    rejected: i64,
    total_ms: i64,
}

#[derive(Serialize)]
pub struct UsageReport {
    points: Vec<UsagePoint>,
    keys: Vec<KeyUsage>,
    endpoints: Option<Vec<EndpointUsage>>,
}

fn rows_of_user(table: &str, time_column: &str) -> String {
    format!("FROM {table} u INNER JOIN api_keys k ON k.id = u.key_id WHERE k.user_id = $1 AND {time_column} >= $2 AND ($3 = '' OR k.id = $4)")
}

pub async fn usage_report(State(state): State<AppState>, jar: SignedCookieJar, Query(query): Query<UsageQuery>) -> Result<Json<UsageReport>, (StatusCode, String)> {
    let user_id = jar
        .get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not authenticated".to_string()))?;
    let start = query.period.start();
    let Source { table, time_column, bucket } = query.period.source();
    let rows = rows_of_user(table, time_column);

    let points = sqlx::query_as::<_, UsagePoint>(sql_owned(format!("SELECT {bucket} AS date, {SUMS} {rows} GROUP BY {bucket} ORDER BY 1")))
        .bind(&user_id)
        .bind(&start)
        .bind(&query.key_id)
        .bind(&query.key_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    let keys = sqlx::query_as::<_, KeyUsage>(sql_owned(format!("SELECT k.id, k.name, {SUMS} {rows} GROUP BY k.id, k.name ORDER BY 3 DESC, 2")))
        .bind(&user_id)
        .bind(&start)
        .bind(&query.key_id)
        .bind(&query.key_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    let endpoints = if query.period.is_daily() {
        let rows = rows_of_user("api_key_endpoint_usage", "u.date");
        let found = sqlx::query_as::<_, EndpointUsage>(sql_owned(format!("SELECT u.endpoint, {SUMS} {rows} GROUP BY u.endpoint ORDER BY 2 DESC, 1 LIMIT $5")))
            .bind(&user_id)
            .bind(&start)
            .bind(&query.key_id)
            .bind(&query.key_id)
            .bind(TOP_ENDPOINTS)
            .fetch_all(&state.db)
            .await
            .map_err(crate::http::server_errors::hidden)?;
        Some(found)
    } else {
        None
    };

    Ok(Json(UsageReport { points, keys, endpoints }))
}

#[cfg(test)]
mod tests {
    use super::Period;

    #[test]
    fn long_periods_use_daily_counts() {
        assert_eq!(Period::Week.source().table, "api_key_usage");
        assert_eq!(Period::Hour.source().table, "api_key_usage_detail");
        assert!(Period::Month.is_daily() && !Period::Day.is_daily());
        assert_eq!(Period::Month.start().len(), 10);
        assert!(Period::Day.start().ends_with(":00"));
    }
}
