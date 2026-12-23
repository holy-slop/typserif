use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::server::TestServer;
use crate::accounts::signed_in::{ActingAccount, SignedInUser};
use crate::citations::sync::run_sync;
use crate::drive::snippets::list_snippets;
use crate::sharing::ownership::list_transfers;
use crate::trash::handlers::list_trash;
use crate::trash::{move_to_trash, TrashKind};

async fn add_document(server: &TestServer, id: &str, owner_id: &str) {
    server.run("INSERT INTO documents (id, owner_id, title) VALUES ($1, $2, 'Paper')", &[id, owner_id]).await;
}

async fn share_document(server: &TestServer, id: &str, user_id: &str, role: &str) {
    server.run("INSERT INTO collaborators (id, document_id, user_id, role) VALUES ($1, $2, $3, $4)", &[&format!("{id}-{user_id}"), id, user_id, role]).await;
}

#[tokio::test]
async fn deleted_items_are_listed_in_the_trash() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let folder = server.add_folder(&alice, None).await;
    add_document(&server, "paper", &alice).await;
    server.run("UPDATE documents SET folder_id = $1 WHERE id = 'paper'", &[&folder]).await;

    move_to_trash(&server.state, TrashKind::Folder, &folder, &alice, &alice).await.unwrap_or_else(|(status, message)| panic!("{status} {message}"));
    let trash = list_trash(State(server.state.clone()), ActingAccount(alice)).await.unwrap_or_else(|(status, message)| panic!("{status} {message}")).0;
    let items: Vec<(&str, &str)> = trash.items.iter().map(|item| (item.kind.as_str(), item.item_id.as_str())).collect();
    assert_eq!(items, [("folder", folder.as_str())]);
}

#[tokio::test]
async fn only_transfers_to_current_members_are_listed() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    for id in ["shared", "private"] {
        add_document(&server, id, &alice).await;
        server
            .run("INSERT INTO ownership_transfers (id, item_kind, item_id, from_user_id, to_user_id) VALUES ($1, 'document', $2, $3, $4)", &[id, id, &alice, &bob])
            .await;
    }
    share_document(&server, "shared", &bob, "editor").await;

    let transfers = list_transfers(State(server.state.clone()), SignedInUser(bob)).await.unwrap_or_else(|(status, message)| panic!("{status} {message}")).0;
    let incoming: Vec<(&str, Option<&str>)> = transfers.incoming.iter().map(|transfer| (transfer.id.as_str(), transfer.item_name.as_deref())).collect();
    assert_eq!(incoming, [("shared", Some("Paper"))]);
}

#[tokio::test]
async fn snippets_come_from_the_user_and_their_teams() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let team = server.add_team(&alice).await;
    server.add_member(&team, &bob, "viewer").await;
    for (id, account_id) in [("alice", &alice), ("bob", &bob), ("team", &team)] {
        server.run("INSERT INTO snippets (id, account_id, name, shortcut, body) VALUES ($1, $2, $3, 'x', 'text')", &[id, account_id, id]).await;
    }

    for (user_id, expected) in [(&alice, [("alice", true), ("team", true)]), (&bob, [("bob", true), ("team", false)])] {
        let snippets = list_snippets(State(server.state.clone()), SignedInUser(user_id.clone())).await.unwrap_or_else(|(status, message)| panic!("{status} {message}")).0;
        let found: Vec<(&str, bool)> = snippets.iter().map(|snippet| (snippet.id.as_str(), snippet.can_edit)).collect();
        assert_eq!(found, expected);
    }
}

#[tokio::test]
async fn a_zotero_sync_stops_when_its_creator_loses_access() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    add_document(&server, "paper", &alice).await;
    server
        .run(
            "INSERT INTO citation_syncs (id, document_id, created_by, library_id, library_name, file_name) VALUES ('sync', 'paper', $1, 'users/1', 'Library', 'refs.bib')",
            &[&bob],
        )
        .await;

    let (status, _) = run_sync(State(server.state.clone()), Path("sync".to_string()), SignedInUser(alice)).await.err().unwrap();
    assert_eq!(status, StatusCode::FORBIDDEN);
}
