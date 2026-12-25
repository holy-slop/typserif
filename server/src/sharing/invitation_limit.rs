use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::http::StatusCode;

const INVITATIONS_PER_HOUR: u32 = 100;
const WINDOW: Duration = Duration::from_secs(60 * 60);

#[derive(Default)]
struct Invitations(HashMap<String, (u32, Instant)>);

impl Invitations {
    fn allow(&mut self, user_id: &str, now: Instant) -> bool {
        self.0.retain(|_, (_, started)| now.duration_since(*started) < WINDOW);
        let (count, _) = self.0.entry(user_id.to_string()).or_insert((0, now));
        *count += 1;
        *count <= INVITATIONS_PER_HOUR
    }
}

static INVITATIONS: LazyLock<Mutex<Invitations>> = LazyLock::new(Mutex::default);

pub fn check(user_id: &str) -> Result<(), (StatusCode, String)> {
    if INVITATIONS.lock().unwrap_or_else(PoisonError::into_inner).allow(user_id, Instant::now()) {
        Ok(())
    } else {
        Err((StatusCode::TOO_MANY_REQUESTS, "You invited many people in a short time. Try again in an hour".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invitations_are_limited_for_each_person() {
        let mut invitations = Invitations::default();
        let start = Instant::now();
        assert!((0..INVITATIONS_PER_HOUR).all(|_| invitations.allow("alice", start)));
        assert!(!invitations.allow("alice", start));
        assert!(invitations.allow("bob", start));
        assert!(invitations.allow("alice", start + WINDOW));
    }
}
