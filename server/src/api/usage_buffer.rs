use std::cell::Cell;
use std::collections::HashMap;
use std::future::Future;
use std::ops::AddAssign;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use crate::db::sql;
use crate::AppState;

const FLUSH_INTERVAL: Duration = Duration::from_secs(5);
const DETAIL_KEPT_HOURS: i64 = 25;
const ENDPOINTS_KEPT_DAYS: i64 = 90;

tokio::task_local! {
    static ACCEPTED: Cell<bool>;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Counts {
    accepted: i64,
    failed: i64,
    rejected: i64,
    total_ms: i64,
}

impl AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        self.accepted += other.accepted;
        self.failed += other.failed;
        self.rejected += other.rejected;
        self.total_ms += other.total_ms;
    }
}

#[derive(Hash, PartialEq, Eq, Clone)]
struct UsageSlot {
    key_id: String,
    user_id: String,
    date: String,
    minute: String,
}

#[derive(Hash, PartialEq, Eq)]
struct EndpointSlot {
    key_id: String,
    date: String,
    endpoint: String,
}

#[derive(Default)]
struct PendingUsage {
    counts: HashMap<UsageSlot, Counts>,
    endpoints: HashMap<EndpointSlot, Counts>,
    last_used: HashMap<String, String>,
}

pub struct FinishedRequest {
    pub key_id: String,
    pub user_id: String,
    pub endpoint: String,
    pub started_at: DateTime<Utc>,
    pub elapsed: Duration,
    pub accepted: bool,
    pub failed: bool,
}

impl FinishedRequest {
    fn outcome(&self) -> Counts {
        if !self.accepted {
            return Counts { rejected: 1, ..Counts::default() };
        }
        Counts { failed: i64::from(self.failed), total_ms: self.elapsed.as_millis() as i64, ..Counts::default() }
    }
}

static PENDING: LazyLock<Mutex<PendingUsage>> = LazyLock::new(|| Mutex::new(PendingUsage::default()));

fn pending() -> MutexGuard<'static, PendingUsage> {
    PENDING.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn date_of(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%d").to_string()
}

fn slot(key_id: &str, user_id: &str, time: DateTime<Utc>) -> UsageSlot {
    UsageSlot {
        key_id: key_id.to_string(),
        user_id: user_id.to_string(),
        date: date_of(time),
        minute: time.format("%Y-%m-%d %H:%M").to_string(),
    }
}

pub async fn watch<F: Future>(request: F) -> (F::Output, bool) {
    ACCEPTED
        .scope(Cell::new(false), async {
            let output = request.await;
            (output, ACCEPTED.with(Cell::get))
        })
        .await
}

pub fn note(key_id: &str, user_id: &str) {
    let now = Utc::now();
    let _ = ACCEPTED.try_with(|accepted| accepted.set(true));
    let mut pending = pending();
    *pending.counts.entry(slot(key_id, user_id, now)).or_default() += Counts { accepted: 1, ..Counts::default() };
    pending.last_used.insert(key_id.to_string(), now.to_rfc3339());
}

pub fn note_result(request: FinishedRequest) {
    let outcome = request.outcome();
    let mut pending = pending();
    *pending.counts.entry(slot(&request.key_id, &request.user_id, request.started_at)).or_default() += outcome;
    let endpoint = EndpointSlot { key_id: request.key_id, date: date_of(request.started_at), endpoint: request.endpoint };
    *pending.endpoints.entry(endpoint).or_default() += Counts { accepted: i64::from(request.accepted), ..outcome };
}

pub fn pending_today(user_id: &str) -> i64 {
    let today = date_of(Utc::now());
    pending().counts.iter().filter(|(slot, _)| slot.user_id == user_id && slot.date == today).map(|(_, counts)| counts.accepted).sum()
}

fn take_pending() -> PendingUsage {
    std::mem::take(&mut *pending())
}

async fn add_counts(state: &AppState, statement: &'static str, names: &[&str], counts: &Counts) {
    let mut query = sqlx::query(sql(statement));
    for name in names {
        query = query.bind(name.to_string());
    }
    let written = query.bind(counts.accepted).bind(counts.failed).bind(counts.rejected).bind(counts.total_ms).execute(&state.db).await;
    if let Err(error) = written {
        tracing::debug!("API usage could not be saved: {error}");
    }
}

async fn write(state: &AppState, usage: PendingUsage) {
    for (key_id, last_used) in usage.last_used {
        let _ = sqlx::query(sql("UPDATE api_keys SET last_used_at = $1 WHERE id = $2"))
            .bind(last_used)
            .bind(key_id)
            .execute(&state.db)
            .await;
    }
    let mut daily: HashMap<(String, String), Counts> = HashMap::new();
    for (slot, counts) in &usage.counts {
        *daily.entry((slot.key_id.clone(), slot.date.clone())).or_default() += *counts;
        let statement = "INSERT INTO api_key_usage_detail (key_id, minute, count, failed, rejected, total_ms) VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (key_id, minute) DO UPDATE SET count = api_key_usage_detail.count + excluded.count, failed = api_key_usage_detail.failed + excluded.failed, \
             rejected = api_key_usage_detail.rejected + excluded.rejected, total_ms = api_key_usage_detail.total_ms + excluded.total_ms";
        add_counts(state, statement, &[&slot.key_id, &slot.minute], counts).await;
    }
    for ((key_id, date), counts) in &daily {
        let statement = "INSERT INTO api_key_usage (key_id, date, count, failed, rejected, total_ms) VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (key_id, date) DO UPDATE SET count = api_key_usage.count + excluded.count, failed = api_key_usage.failed + excluded.failed, \
             rejected = api_key_usage.rejected + excluded.rejected, total_ms = api_key_usage.total_ms + excluded.total_ms";
        add_counts(state, statement, &[key_id, date], counts).await;
    }
    for (slot, counts) in &usage.endpoints {
        let statement = "INSERT INTO api_key_endpoint_usage (key_id, date, endpoint, count, failed, rejected, total_ms) VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (key_id, date, endpoint) DO UPDATE SET count = api_key_endpoint_usage.count + excluded.count, failed = api_key_endpoint_usage.failed + excluded.failed, \
             rejected = api_key_endpoint_usage.rejected + excluded.rejected, total_ms = api_key_endpoint_usage.total_ms + excluded.total_ms";
        add_counts(state, statement, &[&slot.key_id, &slot.date, &slot.endpoint], counts).await;
    }
}

pub async fn flush(state: &AppState) {
    let usage = take_pending();
    if !usage.counts.is_empty() {
        write(state, usage).await;
    }
}

async fn prune(state: &AppState) {
    let oldest_minute = (Utc::now() - TimeDelta::hours(DETAIL_KEPT_HOURS)).format("%Y-%m-%d %H:%M").to_string();
    let _ = sqlx::query(sql("DELETE FROM api_key_usage_detail WHERE minute < $1")).bind(oldest_minute).execute(&state.db).await;
    let oldest_date = date_of(Utc::now() - TimeDelta::days(ENDPOINTS_KEPT_DAYS));
    let _ = sqlx::query(sql("DELETE FROM api_key_endpoint_usage WHERE date < $1")).bind(oldest_date).execute(&state.db).await;
}

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut ticks: u64 = 0;
        loop {
            tokio::time::sleep(FLUSH_INTERVAL).await;
            flush(&state).await;
            ticks += 1;
            if ticks.is_multiple_of(12) {
                prune(&state).await;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finished(accepted: bool, failed: bool) -> FinishedRequest {
        FinishedRequest {
            key_id: "key".to_string(),
            user_id: "user".to_string(),
            endpoint: "GET /v1/me".to_string(),
            started_at: Utc::now(),
            elapsed: Duration::from_millis(20),
            accepted,
            failed,
        }
    }

    #[test]
    fn refused_requests_are_not_failures() {
        assert_eq!(finished(false, true).outcome(), Counts { rejected: 1, ..Counts::default() });
        assert_eq!(finished(true, true).outcome(), Counts { failed: 1, total_ms: 20, ..Counts::default() });
        assert_eq!(finished(true, false).outcome(), Counts { total_ms: 20, ..Counts::default() });
    }

    #[tokio::test]
    async fn a_noted_request_counts_as_accepted() {
        let (_, accepted) = watch(async { note("watched-key", "watched-user") }).await;
        assert!(accepted);
        let (_, accepted) = watch(async {}).await;
        assert!(!accepted);
    }
}
