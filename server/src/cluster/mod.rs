mod incoming;
mod listener;
mod outgoing;
mod recovery;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use self::outgoing::Outgoing;
use crate::desktop::devices::DeviceEvent;
use crate::AppState;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClusterEvent {
    RevalidateDocument { document_id: String },
    RevalidateProject { project_id: String },
    RevokeUser { user_id: String },
    RevokeDevice { device_token_id: String },
    RevokeLogin { login_session_id: String },
    DeviceNotification { user_id: String, event: DeviceEvent },
    PreviewFilesChanged { event: DeviceEvent },
    PreviewDrawingChanged { owner_id: String },
    ReloadThemes { owner_id: Option<String> },
    ReloadSettings,
    CatchUp,
    LoginFailure { scope: String, account: String, ip_address: String, max_failures: u32, lockout_seconds: u64 },
    LoginSuccess { scope: String, account: String },
}

pub struct Cluster {
    instance_id: String,
    channel_prefix: String,
    client: Option<redis::Client>,
    outgoing: Option<Outgoing>,
    connected: Arc<AtomicBool>,
}

impl Cluster {
    pub fn from_environment() -> Self {
        let instance_id = Uuid::new_v4().to_string();
        let channel_prefix = std::env::var("REDIS_CHANNEL_PREFIX")
            .ok()
            .filter(|prefix| !prefix.trim().is_empty())
            .unwrap_or_else(|| "typserif".to_string());
        let connected = Arc::new(AtomicBool::new(false));

        let client = std::env::var("REDIS_URL")
            .ok()
            .filter(|url| !url.trim().is_empty())
            .map(|url| redis::Client::open(url.trim()).expect("Invalid REDIS_URL"));

        let outgoing = client.clone().map(Outgoing::start);
        if outgoing.is_some() {
            tracing::info!("Real-time coordination through Redis is enabled for instance {instance_id}");
        }

        Self { instance_id, channel_prefix, client, outgoing, connected }
    }

    pub fn is_enabled(&self) -> bool {
        self.outgoing.is_some()
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn instance_id(&self) -> &str {
        &self.instance_id
    }

    fn room_channel_prefix(&self) -> String {
        format!("{}:room:", self.channel_prefix)
    }

    fn events_channel(&self) -> String {
        format!("{}:events", self.channel_prefix)
    }

    fn signed(&self, body: &[u8]) -> Vec<u8> {
        let mut payload = Vec::with_capacity(self.instance_id.len() + body.len());
        payload.extend_from_slice(self.instance_id.as_bytes());
        payload.extend_from_slice(body);
        payload
    }

    pub fn publish_room(&self, room_id: &str, frame: &[u8]) {
        if let Some(outgoing) = &self.outgoing {
            outgoing.send_room(room_id, format!("{}{room_id}", self.room_channel_prefix()), self.signed(frame));
        }
    }

    pub fn publish_event(&self, event: &ClusterEvent) {
        let Some(outgoing) = &self.outgoing else {
            return;
        };
        if let Ok(body) = serde_json::to_vec(event) {
            outgoing.send_event(self.events_channel(), self.signed(&body));
        }
    }

    fn add_room_gap(&self, room_id: String) {
        if let Some(outgoing) = &self.outgoing {
            outgoing.add_room_gap(room_id);
        }
    }

    fn take_room_gaps(&self) -> Vec<String> {
        self.outgoing.as_ref().map(Outgoing::take_room_gaps).unwrap_or_default()
    }

    fn take_event_gap(&self) -> bool {
        self.outgoing.as_ref().is_some_and(Outgoing::take_event_gap)
    }

    fn foreign_body<'a>(&self, payload: &'a [u8]) -> Option<&'a [u8]> {
        let (sender, body) = payload.split_at_checked(self.instance_id.len())?;
        (sender != self.instance_id.as_bytes()).then_some(body)
    }
}

pub fn start(state: AppState) {
    let Some(client) = state.cluster.client.clone() else {
        return;
    };
    let connected = state.cluster.connected.clone();
    tokio::spawn(recovery::fill_gaps(state.clone()));
    tokio::spawn(listener::run(client, state, connected));
}
