use std::collections::HashMap;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use futures_util::stream::{SplitSink, Stream, StreamExt};
use futures_util::{FutureExt, Sink, SinkExt};
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio::task::JoinSet;
use tokio_util::sync::PollSender;

use crate::realtime::connection::{self, ClientConnection, Ending};
use crate::realtime::presence::PresenceGuard;
use crate::realtime::project_frames::{self, FrameKind};
use crate::realtime::{rooms, yjs};
use crate::sharing::access::{self, Resource};
use crate::sharing::live_sessions::{ConnectionLogin, LiveClient};
use crate::AppState;

const PING_INTERVAL: Duration = Duration::from_secs(25);
const OUTBOUND_BUFFER: usize = 1024;
const INBOUND_BUFFER: usize = 256;

struct ProjectConnection {
    state: AppState,
    project_id: String,
    owner_id: String,
    user_id: Option<String>,
    username: Option<String>,
    read_only: bool,
    edited: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
enum FileEnd {
    Dropped = 0,
    Unavailable = 1,
}

struct FileLink {
    generation: u64,
    inbound: mpsc::Sender<Vec<u8>>,
    _cancel: oneshot::Sender<()>,
}

struct FileSink {
    file_id: String,
    outbound: PollSender<Vec<u8>>,
}

impl Sink<Vec<u8>> for FileSink {
    type Error = std::io::Error;

    fn poll_ready(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.outbound.poll_reserve(cx).map_err(|_| std::io::ErrorKind::BrokenPipe.into())
    }

    fn start_send(mut self: Pin<&mut Self>, item: Vec<u8>) -> Result<(), Self::Error> {
        let frame = project_frames::encode(FrameKind::Sync, &self.file_id, &item);
        self.outbound.send_item(frame).map_err(|_| std::io::ErrorKind::BrokenPipe.into())
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn poll_close(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.outbound.close();
        Poll::Ready(Ok(()))
    }
}

struct FileStream {
    inbound: mpsc::Receiver<Vec<u8>>,
    connection: ClientConnection,
    stopped: Arc<AtomicBool>,
    edited: Arc<AtomicBool>,
}

impl Stream for FileStream {
    type Item = Result<Vec<u8>, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            if self.stopped.load(Ordering::SeqCst) {
                return Poll::Ready(None);
            }
            let Some(bytes) = futures_util::ready!(self.inbound.poll_recv(cx)) else {
                return Poll::Ready(None);
            };
            if connection::admit_frame(&self.connection, &bytes, &self.edited) {
                return Poll::Ready(Some(Ok(bytes)));
            }
        }
    }
}

pub async fn project_socket_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    Path(project_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
    jar: axum_extra::extract::cookie::SignedCookieJar,
    login: ConnectionLogin,
) -> Response {
    let (user_id, device_token_id) = crate::desktop::socket_user(&state, &jar, &params).await;
    let Some((project, role)) = access::project_access(&state, &project_id, &user_id).await else {
        return access::forbidden().into_response();
    };
    let username = match &user_id {
        Some(id) => crate::accounts::lookup::user_by_id(&state, id).await.ok().flatten().map(|user| user.username),
        None => None,
    };

    ws.on_upgrade(move |socket| async move {
        let client = LiveClient {
            user_id: user_id.clone(),
            device_token_id,
            login_session_id: login.session_id,
            grants: login.grants,
            can_edit: role.can_edit(),
        };
        let session = access::register_session(&state, Resource::Project(project_id.clone()), client).await;
        let connection = Arc::new(ProjectConnection {
            state: state.clone(),
            project_id: project_id.clone(),
            owner_id: project.owner_id,
            user_id: user_id.clone(),
            username,
            read_only: !role.can_edit(),
            edited: Arc::new(AtomicBool::new(false)),
        });

        if let Ending::Revoked = serve(socket, connection.clone(), session.revoked).await {
            tracing::info!("revoked project collaboration socket for {project_id}");
        }
        access::unregister_session(&state, &session.resource, session.session_id).await;

        if let Some(editor_id) = user_id.as_deref().filter(|_| connection.edited.load(Ordering::SeqCst)) {
            crate::drive::projects::versions::save_when_leaving(&state, &project_id, editor_id).await;
        }
    })
}

async fn write_frames(mut sink: SplitSink<WebSocket, Message>, mut outbound: mpsc::Receiver<Vec<u8>>) {
    let mut ping = tokio::time::interval(PING_INTERVAL);
    ping.tick().await;
    loop {
        let message = tokio::select! {
            frame = outbound.recv() => match frame {
                Some(frame) => Message::Binary(frame.into()),
                None => break,
            },
            _ = ping.tick() => Message::Ping(Vec::new().into()),
        };
        if sink.send(message).await.is_err() {
            break;
        }
    }
    let _ = sink.close().await;
}

async fn serve(socket: WebSocket, connection: Arc<ProjectConnection>, revoked: oneshot::Receiver<()>) -> Ending {
    let (sink, mut stream) = socket.split();
    let (outbound, outbound_receiver) = mpsc::channel(OUTBOUND_BUFFER);
    let mut writer = tokio::spawn(write_frames(sink, outbound_receiver));
    let mut files: HashMap<String, FileLink> = HashMap::new();
    let mut tasks: JoinSet<(String, u64, FileEnd)> = JoinSet::new();
    let mut next_generation = 0u64;
    tokio::pin!(revoked);

    let ending = loop {
        tokio::select! {
            _ = &mut revoked => break Ending::Revoked,
            _ = &mut writer => break Ending::Closed,
            Some(finished) = tasks.join_next(), if !tasks.is_empty() => {
                let Ok((file_id, generation, end)) = finished else { continue };
                if files.get(&file_id).is_some_and(|link| link.generation == generation) {
                    files.remove(&file_id);
                    let _ = outbound.send(project_frames::encode(FrameKind::Closed, &file_id, &[end as u8])).await;
                }
            }
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Binary(bytes))) => {
                    let Some(frame) = project_frames::decode(&bytes) else { continue };
                    match frame.kind {
                        FrameKind::Join if !files.contains_key(frame.file_id) => {
                            next_generation += 1;
                            let (inbound, inbound_receiver) = mpsc::channel(INBOUND_BUFFER);
                            let (cancel, cancelled) = oneshot::channel();
                            files.insert(frame.file_id.to_string(), FileLink { generation: next_generation, inbound, _cancel: cancel });
                            let file = serve_file(connection.clone(), frame.file_id.to_string(), inbound_receiver, cancelled, outbound.clone());
                            let (file_id, generation) = (frame.file_id.to_string(), next_generation);
                            tasks.spawn(async move {
                                let end = std::panic::AssertUnwindSafe(file).catch_unwind().await.unwrap_or(FileEnd::Dropped);
                                (file_id, generation, end)
                            });
                        }
                        FrameKind::Leave => {
                            files.remove(frame.file_id);
                        }
                        FrameKind::Sync => {
                            if let Some(link) = files.get(frame.file_id) {
                                let _ = link.inbound.send(frame.payload.to_vec()).await;
                            }
                        }
                        FrameKind::Join | FrameKind::Closed => {}
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break Ending::Closed,
                Some(Ok(_)) => {}
            },
        }
    };

    files.clear();
    while tasks.join_next().await.is_some() {}
    drop(outbound);
    writer.abort();
    ending
}

async fn serve_file(
    connection: Arc<ProjectConnection>,
    file_id: String,
    inbound: mpsc::Receiver<Vec<u8>>,
    cancelled: oneshot::Receiver<()>,
    outbound: mpsc::Sender<Vec<u8>>,
) -> FileEnd {
    let state = &connection.state;
    let Some(target) = yjs::project_file_target(state, &connection.project_id, &file_id, &connection.owner_id).await else {
        return FileEnd::Unavailable;
    };
    let room_id = target.room_id.clone();
    let broadcast = yjs::join_room(state, &room_id, target).await;

    let sink = Arc::new(Mutex::new(FileSink { file_id, outbound: PollSender::new(outbound) }));
    connection::ask_for_missing_edits(&broadcast, &sink).await;

    let stopped = Arc::new(AtomicBool::new(false));
    let stream = FileStream {
        inbound,
        connection: ClientConnection {
            state: state.clone(),
            room_id: room_id.clone(),
            user_id: connection.user_id.clone(),
            read_only: connection.read_only,
            presence: PresenceGuard::new(connection.user_id.clone(), connection.username.clone()),
        },
        stopped: stopped.clone(),
        edited: connection.edited.clone(),
    };
    let subscription = broadcast.subscribe(sink.clone(), stream);
    tokio::select! {
        result = subscription.completed() => {
            if let Err(error) = result {
                tracing::debug!("project collaboration for {room_id} closed: {error}");
            }
        }
        _ = cancelled => {}
    }

    stopped.store(true, Ordering::SeqCst);
    let _ = sink.lock().await.close().await;
    rooms::leave(state, &room_id).await;
    FileEnd::Dropped
}
