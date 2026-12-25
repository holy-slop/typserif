use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::LazyLock;

use super::{live_documents, relay};
use crate::AppState;

static SIGNAL_CLIENT: LazyLock<u64> = LazyLock::new(|| u64::from(uuid::Uuid::new_v4().as_fields().0));
static SIGNAL_CLOCK: AtomicU32 = AtomicU32::new(1);

pub async fn review_changed(state: &AppState, room_id: &str, project_id: Option<&str>) {
    let clock = SIGNAL_CLOCK.fetch_add(1, Ordering::Relaxed);
    let signal = format!("{{\"serverReviewVersion\":{clock}}}");
    for room in live_documents::open_rooms(state, room_id, project_id).await {
        relay::share_presence(state, &room, *SIGNAL_CLIENT, clock, signal.clone()).await;
    }
}
