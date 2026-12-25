use std::time::Duration;

use super::ClusterEvent;
use crate::realtime::{live_documents, relay};
use crate::sharing::live_sessions;
use crate::AppState;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);

pub async fn reload_settings(state: &AppState) {
    crate::admin::site_settings::forget_cached();
    crate::compile::latex::policy::reload(state).await;
    crate::compile::lsp::policy::reload(state).await;
    crate::compile::live::policy::reload(state).await;
}

pub async fn catch_up(state: &AppState) {
    reload_settings(state).await;
    crate::themes::cache::load(state).await;
    live_sessions::recheck_open_connections(state).await;
}

pub async fn reconnected(state: &AppState) {
    for room_id in live_documents::all_rooms(state).await {
        state.cluster.add_room_gap(room_id);
    }
    catch_up(state).await;
}

pub async fn fill_gaps(state: AppState) {
    loop {
        tokio::time::sleep(CHECK_INTERVAL).await;
        if !state.cluster.is_connected() {
            continue;
        }
        if state.cluster.take_event_gap() {
            state.cluster.publish_event(&ClusterEvent::CatchUp);
        }
        for room_id in state.cluster.take_room_gaps() {
            relay::share_whole_room(&state, &room_id).await;
        }
    }
}
