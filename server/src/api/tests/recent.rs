use axum::extract::{Path, Query, State};
use axum::http::StatusCode;

use super::server::TestServer;
use crate::accounts::signed_in::SignedInUser;
use crate::drive::organize::recent::{list_recent, record_opened, RecentItem, RecentQuery};

async fn add_file(server: &TestServer, owner_id: &str, folder_id: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    server
        .run(
            "INSERT INTO files (id, owner_id, folder_id, name, mime_type, data) VALUES ($1, $2, $3, 'paper.pdf', 'application/pdf', '')",
            &[&id, owner_id, folder_id],
        )
        .await;
    id
}

async fn open(server: &TestServer, user_id: &str, kind: &str, item_id: &str) -> Result<StatusCode, StatusCode> {
    record_opened(State(server.state.clone()), SignedInUser(user_id.to_string()), Path((kind.to_string(), item_id.to_string())))
        .await
        .map_err(|(status, _)| status)
}

async fn recent(server: &TestServer, user_id: &str, include_files: bool) -> Vec<RecentItem> {
    let query = Query(RecentQuery { limit: None, include_files });
    list_recent(State(server.state.clone()), SignedInUser(user_id.to_string()), query)
        .await
        .unwrap_or_else(|(status, message)| panic!("{status} {message}"))
        .0
}

#[tokio::test]
async fn files_are_listed_only_when_asked_for() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let folder = server.add_folder(&alice, None).await;
    let file = add_file(&server, &alice, &folder).await;

    assert_eq!(open(&server, &alice, "file", &file).await, Ok(StatusCode::NO_CONTENT));
    assert_eq!(open(&server, &alice, "folder", &folder).await, Err(StatusCode::BAD_REQUEST));
    assert!(recent(&server, &alice, false).await.is_empty());

    let items = recent(&server, &alice, true).await;
    assert_eq!(items.len(), 1);
    assert_eq!((items[0].kind, &items[0].id, &items[0].owner_id), ("file", &file, &alice));
    assert_eq!(items[0].mime_type.as_deref(), Some("application/pdf"));
}

#[tokio::test]
async fn files_that_are_no_longer_shared_are_left_out() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let folder = server.add_folder(&alice, None).await;
    let file = add_file(&server, &alice, &folder).await;
    assert_eq!(open(&server, &bob, "file", &file).await, Err(StatusCode::NOT_FOUND));

    server
        .run("INSERT INTO folder_collaborators (id, folder_id, user_id, role) VALUES ('share', $1, $2, 'viewer')", &[&folder, &bob])
        .await;
    assert_eq!(open(&server, &bob, "file", &file).await, Ok(StatusCode::NO_CONTENT));
    assert_eq!(recent(&server, &bob, true).await.len(), 1);

    server.run("DELETE FROM folder_collaborators WHERE folder_id = $1 AND user_id = $2", &[&folder, &bob]).await;
    assert!(recent(&server, &bob, true).await.is_empty());
}
