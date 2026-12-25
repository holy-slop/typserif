use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::server::TestServer;
use crate::accounts::signed_in::SessionOrDevice;
use crate::drive::folders::path::{read_folder_path, FolderPath};

async fn path_of(server: &TestServer, user_id: &str, folder_id: &str) -> Result<FolderPath, StatusCode> {
    read_folder_path(State(server.state.clone()), SessionOrDevice(user_id.to_string()), Path(folder_id.to_string()))
        .await
        .map(|path| path.0)
        .map_err(|(status, _)| status)
}

fn folder_ids(path: &FolderPath) -> Vec<&str> {
    path.folders.iter().map(|folder| folder.id.as_str()).collect()
}

#[tokio::test]
async fn owners_and_team_members_get_the_whole_path() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "viewer").await;

    for (owner, reader, role) in [(&alice, &alice, "owner"), (&team, &alice, "owner"), (&team, &bob, "viewer")] {
        let parent = server.add_folder(owner, None).await;
        let child = server.add_folder(owner, Some(&parent)).await;
        let path = path_of(&server, reader, &child).await.unwrap_or_else(|status| panic!("{status}"));
        assert_eq!(folder_ids(&path), [parent.as_str(), child.as_str()]);
        assert_eq!((&path.owner_id, path.effective_role.as_str()), (owner, role));
    }
}

#[tokio::test]
async fn shared_folders_hide_the_folders_above_them() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let private = server.add_folder(&alice, None).await;
    let shared = server.add_folder(&alice, Some(&private)).await;
    let child = server.add_folder(&alice, Some(&shared)).await;
    server
        .run("INSERT INTO folder_collaborators (id, folder_id, user_id, role) VALUES ('share', $1, $2, 'editor')", &[&shared, &bob])
        .await;

    let path = path_of(&server, &bob, &child).await.unwrap_or_else(|status| panic!("{status}"));
    assert_eq!(folder_ids(&path), [shared.as_str(), child.as_str()]);
    assert_eq!(path.effective_role, "editor");
    assert_eq!(path_of(&server, &bob, &private).await.err(), Some(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn deleted_folders_have_no_path() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let folder = server.add_folder(&alice, None).await;
    server.run("UPDATE folders SET deleted_at = '2026-01-01 00:00:00' WHERE id = $1", &[&folder]).await;
    assert_eq!(path_of(&server, &alice, &folder).await.err(), Some(StatusCode::NOT_FOUND));
}
