use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;

use super::incoming::Incoming;
use super::{recovery, ClusterEvent};
use crate::accounts::login_guard::LockoutRules;
use crate::desktop::devices;
use crate::sharing::access::{self, Resource};
use crate::AppState;

const RECONNECT_DELAY: Duration = Duration::from_secs(3);

pub async fn run(client: redis::Client, state: AppState, connected: Arc<AtomicBool>) {
    let pattern = format!("{}:*", state.cluster.channel_prefix);
    let incoming = Incoming::start(&state);
    let mut was_connected = false;
    loop {
        match client.get_async_pubsub().await {
            Ok(mut pubsub) => match pubsub.psubscribe(&pattern).await {
                Ok(()) => {
                    connected.store(true, Ordering::Relaxed);
                    tracing::info!("Subscribed to Redis channels matching {pattern}");
                    if was_connected {
                        let state = state.clone();
                        tokio::spawn(async move { recovery::reconnected(&state).await });
                    }
                    was_connected = true;
                    let mut messages = pubsub.on_message();
                    while let Some(message) = messages.next().await {
                        incoming.receive(message.get_channel_name(), message.get_payload_bytes());
                    }
                }
                Err(error) => tracing::warn!("Redis subscribe failed: {error}"),
            },
            Err(error) => tracing::warn!("Could not connect to Redis: {error}"),
        }
        connected.store(false, Ordering::Relaxed);
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}

pub async fn apply_event(state: &AppState, event: ClusterEvent) {
    match event {
        ClusterEvent::RevalidateDocument { document_id } => {
            access::revalidate_local(state, Resource::Document(document_id)).await
        }
        ClusterEvent::RevalidateProject { project_id } => {
            access::revalidate_local(state, Resource::Project(project_id)).await
        }
        ClusterEvent::RevokeUser { user_id } => access::revoke_user_sessions_local(state, &user_id).await,
        ClusterEvent::RevokeDevice { device_token_id } => {
            access::revoke_device_sessions_local(state, &device_token_id).await
        }
        ClusterEvent::RevokeLogin { login_session_id } => {
            crate::sharing::live_sessions::revoke_login_local(state, &login_session_id).await
        }
        ClusterEvent::DeviceNotification { user_id, event } => devices::deliver_local(state, &user_id, event).await,
        ClusterEvent::PreviewFilesChanged { event } => crate::compile::live::changes::notify_device_event(&event),
        ClusterEvent::PreviewDrawingChanged { owner_id } => crate::compile::live::changes::notify_drawing_local(state, &owner_id).await,
        ClusterEvent::ReloadThemes { owner_id } => crate::themes::cache::reload(state, owner_id.as_deref()).await,
        ClusterEvent::LoginFailure { scope, account, ip_address, max_failures, lockout_seconds } => {
            let rules = LockoutRules { max_failures, lockout: Duration::from_secs(lockout_seconds) };
            state.login_guard.record_failure_local(&scope, &account, &ip_address, rules);
        }
        ClusterEvent::LoginSuccess { scope, account } => state.login_guard.record_success_local(&scope, &account),
        ClusterEvent::ReloadSettings => recovery::reload_settings(state).await,
        ClusterEvent::CatchUp => recovery::catch_up(state).await,
    }
}
