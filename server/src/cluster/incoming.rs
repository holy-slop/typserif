use std::hash::{DefaultHasher, Hash, Hasher};

use tokio::sync::mpsc;

use super::{listener, ClusterEvent};
use crate::realtime::relay;
use crate::AppState;

const ROOM_WORKERS: usize = 8;
const ROOM_QUEUE_LENGTH: usize = 512;

type RoomFrame = (String, Vec<u8>);

pub struct Incoming {
    state: AppState,
    events: mpsc::UnboundedSender<ClusterEvent>,
    rooms: Vec<mpsc::Sender<RoomFrame>>,
}

fn worker_for(room_id: &str) -> usize {
    let mut hasher = DefaultHasher::new();
    room_id.hash(&mut hasher);
    (hasher.finish() % ROOM_WORKERS as u64) as usize
}

async fn apply_events(state: AppState, mut events: mpsc::UnboundedReceiver<ClusterEvent>) {
    while let Some(event) = events.recv().await {
        listener::apply_event(&state, event).await;
    }
}

async fn apply_frames(state: AppState, mut frames: mpsc::Receiver<RoomFrame>) {
    while let Some((room_id, frame)) = frames.recv().await {
        relay::apply_remote_frame(&state, &room_id, &frame).await;
    }
}

impl Incoming {
    pub fn start(state: &AppState) -> Self {
        let (events, event_receiver) = mpsc::unbounded_channel();
        tokio::spawn(apply_events(state.clone(), event_receiver));
        let rooms = (0..ROOM_WORKERS)
            .map(|_| {
                let (sender, receiver) = mpsc::channel(ROOM_QUEUE_LENGTH);
                tokio::spawn(apply_frames(state.clone(), receiver));
                sender
            })
            .collect();
        Self { state: state.clone(), events, rooms }
    }

    pub fn receive(&self, channel: &str, payload: &[u8]) {
        let cluster = &self.state.cluster;
        let Some(body) = cluster.foreign_body(payload) else {
            return;
        };
        if let Some(room_id) = channel.strip_prefix(&cluster.room_channel_prefix()) {
            let frame = (room_id.to_string(), body.to_vec());
            if self.rooms[worker_for(room_id)].try_send(frame).is_err() {
                cluster.add_room_gap(room_id.to_string());
            }
        } else if channel == cluster.events_channel() {
            if let Ok(event) = serde_json::from_slice::<ClusterEvent>(body) {
                let _ = self.events.send(event);
            }
        }
    }
}
