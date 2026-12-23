use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;

use super::server::TestServer;
use crate::drive::documents::thumbnails::get_thumbnail;
use crate::drive::documents::{list_documents, ListDocsQuery};

const THUMBNAIL: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";

async fn add_document(server: &TestServer, id: &str, owner_id: &str) {
    server.run("INSERT INTO documents (id, owner_id, title) VALUES ($1, $2, 'Paper')", &[id, owner_id]).await;
}

async fn thumbnail(server: &TestServer, user_id: &str, headers: HeaderMap) -> Result<Response, StatusCode> {
    get_thumbnail(State(server.state.clone()), Path("drawn".to_string()), server.jar(user_id), headers)
        .await
        .map_err(|(status, _)| status)
}

#[tokio::test]
async fn lists_only_say_which_documents_have_a_thumbnail() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    add_document(&server, "drawn", &alice).await;
    add_document(&server, "empty", &alice).await;
    server.run("UPDATE documents SET thumbnail_svg = $1 WHERE id = 'drawn'", &[THUMBNAIL]).await;

    let documents = list_documents(Query(ListDocsQuery { folder_id: None }), State(server.state.clone()), server.jar(&alice))
        .await
        .unwrap_or_else(|(status, message)| panic!("{status} {message}"))
        .0;
    let mut flags: Vec<(&str, i64)> = documents.iter().map(|document| (document.id.as_str(), document.has_thumbnail)).collect();
    flags.sort_unstable();
    assert_eq!(flags, [("drawn", 1), ("empty", 0)]);
}

#[tokio::test]
async fn thumbnails_are_private_and_sent_once() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    add_document(&server, "drawn", &alice).await;
    assert_eq!(thumbnail(&server, &alice, HeaderMap::new()).await.err(), Some(StatusCode::NOT_FOUND));

    server.run("UPDATE documents SET thumbnail_svg = $1 WHERE id = 'drawn'", &[THUMBNAIL]).await;
    assert_eq!(thumbnail(&server, &bob, HeaderMap::new()).await.err(), Some(StatusCode::NOT_FOUND));

    let first = thumbnail(&server, &alice, HeaderMap::new()).await.unwrap_or_else(|status| panic!("{status}"));
    assert_eq!(first.status(), StatusCode::OK);
    let mut known = HeaderMap::new();
    known.insert(header::IF_NONE_MATCH, first.headers()[header::ETAG].clone());
    let second = thumbnail(&server, &alice, known).await.unwrap_or_else(|status| panic!("{status}"));
    assert_eq!(second.status(), StatusCode::NOT_MODIFIED);
}
