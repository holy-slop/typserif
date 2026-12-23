use std::io::Write;

use axum::extract::ws::{Message, WebSocket};
use flate2::write::GzEncoder;
use flate2::Compression;
use futures_util::stream::SplitSink;
use futures_util::SinkExt;

use super::messages::ServerMessage;

const MIN_COMPRESSED_BYTES: usize = 16 * 1024;

pub struct Sender {
    socket: SplitSink<WebSocket, Message>,
    compresses: bool,
}

fn compressed(text: &str) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::with_capacity(text.len() / 4), Compression::fast());
    encoder.write_all(text.as_bytes())?;
    encoder.finish()
}

async fn packed(text: String) -> Option<Message> {
    tokio::task::spawn_blocking(move || match compressed(&text) {
        Ok(bytes) => Message::Binary(bytes.into()),
        Err(_) => Message::Text(text.into()),
    })
    .await
    .ok()
}

impl Sender {
    pub fn new(socket: SplitSink<WebSocket, Message>, compresses: bool) -> Self {
        Self { socket, compresses }
    }

    pub async fn send(&mut self, message: ServerMessage<'_>) -> bool {
        let Some(text) = message.to_text() else {
            return true;
        };
        let outgoing = if self.compresses && text.len() >= MIN_COMPRESSED_BYTES {
            packed(text).await
        } else {
            Some(Message::Text(text.into()))
        };
        match outgoing {
            Some(outgoing) => self.socket.send(outgoing).await.is_ok(),
            None => false,
        }
    }

    pub async fn ping(&mut self) -> bool {
        self.socket.send(Message::Ping(Default::default())).await.is_ok()
    }

    pub async fn close(&mut self) {
        let _ = self.socket.close().await;
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    #[tokio::test]
    async fn packed_messages_unpack_to_the_same_text() {
        let text = "<path d=\"M 0 0\"/>".repeat(5000);
        let Some(Message::Binary(bytes)) = packed(text.clone()).await else {
            panic!("a large message is sent as bytes");
        };
        let mut unpacked = String::new();
        flate2::read::GzDecoder::new(bytes.as_ref()).read_to_string(&mut unpacked).expect("the message unpacks");
        assert_eq!(unpacked, text);
        assert!(bytes.len() < text.len() / 4);
    }
}
