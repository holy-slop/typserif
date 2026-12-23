use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use tokio::sync::mpsc;

const ROOM_QUEUE_LENGTH: usize = 2048;
const EVENT_QUEUE_LENGTH: usize = 8192;
const RETRY_DELAY: Duration = Duration::from_secs(2);

struct RoomFrame {
    room_id: String,
    channel: String,
    payload: Vec<u8>,
}

struct Event {
    channel: String,
    payload: Vec<u8>,
}

#[derive(Default)]
struct Gaps {
    rooms: Mutex<HashSet<String>>,
    events: AtomicBool,
}

impl Gaps {
    fn add_room(&self, room_id: String) {
        if let Ok(mut rooms) = self.rooms.lock() {
            rooms.insert(room_id);
        }
    }
}

pub struct Outgoing {
    rooms: mpsc::Sender<RoomFrame>,
    events: mpsc::Sender<Event>,
    gaps: Arc<Gaps>,
}

impl Outgoing {
    pub fn start(client: redis::Client) -> Self {
        let (rooms, room_receiver) = mpsc::channel(ROOM_QUEUE_LENGTH);
        let (events, event_receiver) = mpsc::channel(EVENT_QUEUE_LENGTH);
        let gaps = Arc::new(Gaps::default());
        tokio::spawn(publish_rooms(client.clone(), room_receiver, gaps.clone()));
        tokio::spawn(publish_events(client, event_receiver));
        Self { rooms, events, gaps }
    }

    pub fn send_room(&self, room_id: &str, channel: String, payload: Vec<u8>) {
        let frame = RoomFrame { room_id: room_id.to_string(), channel, payload };
        if self.rooms.try_send(frame).is_err() {
            self.gaps.add_room(room_id.to_string());
        }
    }

    pub fn send_event(&self, channel: String, payload: Vec<u8>) {
        if self.events.try_send(Event { channel, payload }).is_err() {
            self.gaps.events.store(true, Ordering::Relaxed);
        }
    }

    pub fn add_room_gap(&self, room_id: String) {
        self.gaps.add_room(room_id);
    }

    pub fn take_room_gaps(&self) -> Vec<String> {
        self.gaps.rooms.lock().map(|mut rooms| rooms.drain().collect()).unwrap_or_default()
    }

    pub fn take_event_gap(&self) -> bool {
        self.events.capacity() > 0 && self.gaps.events.swap(false, Ordering::Relaxed)
    }
}

async fn publish(client: &redis::Client, connection: &mut Option<MultiplexedConnection>, channel: &str, payload: &[u8]) -> redis::RedisResult<()> {
    if connection.is_none() {
        *connection = Some(client.get_multiplexed_async_connection().await?);
    }
    let Some(active) = connection.as_mut() else { return Ok(()) };
    let published: redis::RedisResult<()> = active.publish(channel, payload.to_vec()).await;
    if published.is_err() {
        *connection = None;
    }
    published
}

async fn publish_rooms(client: redis::Client, mut frames: mpsc::Receiver<RoomFrame>, gaps: Arc<Gaps>) {
    let mut connection = None;
    while let Some(frame) = frames.recv().await {
        if let Err(error) = publish(&client, &mut connection, &frame.channel, &frame.payload).await {
            tracing::warn!("Could not share an open document through Redis: {error}");
            gaps.add_room(frame.room_id);
            while let Ok(waiting) = frames.try_recv() {
                gaps.add_room(waiting.room_id);
            }
            tokio::time::sleep(RETRY_DELAY).await;
        }
    }
}

async fn publish_events(client: redis::Client, mut events: mpsc::Receiver<Event>) {
    let mut connection = None;
    while let Some(event) = events.recv().await {
        while let Err(error) = publish(&client, &mut connection, &event.channel, &event.payload).await {
            tracing::warn!("Could not share a change through Redis, trying again: {error}");
            tokio::time::sleep(RETRY_DELAY).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stopped() -> (Outgoing, mpsc::Receiver<RoomFrame>, mpsc::Receiver<Event>) {
        let (rooms, room_receiver) = mpsc::channel(1);
        let (events, event_receiver) = mpsc::channel(1);
        (Outgoing { rooms, events, gaps: Arc::new(Gaps::default()) }, room_receiver, event_receiver)
    }

    #[test]
    fn a_full_room_queue_is_remembered_as_a_gap() {
        let (outgoing, _rooms, _events) = stopped();
        outgoing.send_room("first", "channel".to_string(), Vec::new());
        assert!(outgoing.take_room_gaps().is_empty());
        outgoing.send_room("second", "channel".to_string(), Vec::new());
        assert_eq!(outgoing.take_room_gaps(), ["second"]);
        assert!(outgoing.take_room_gaps().is_empty());
    }

    #[test]
    fn a_full_event_queue_asks_for_a_recheck_once_there_is_space() {
        let (outgoing, _rooms, mut events) = stopped();
        outgoing.send_event("channel".to_string(), Vec::new());
        outgoing.send_event("channel".to_string(), Vec::new());
        assert!(!outgoing.take_event_gap());
        assert!(events.try_recv().is_ok());
        assert!(outgoing.take_event_gap());
        assert!(!outgoing.take_event_gap());
    }
}
