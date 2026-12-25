use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::server::TestServer;
use crate::accounts::signed_in::ActingAccount;
use crate::packages::models::PublishPackageRequest;
use crate::packages::publish::publish_project;
use crate::packages::registry::delete_package;

const MANIFEST: &str = "[package]\nname = \"tools\"\nversion = \"1.0.0\"\nentrypoint = \"lib.typ\"\n";

async fn add_package_project(server: &TestServer, owner_id: &str) {
    server.run("INSERT INTO projects (id, owner_id, name, entrypoint) VALUES ('source', $1, 'Tools', 'lib.typ')", &[owner_id]).await;
    for (path, text) in [("typst.toml", MANIFEST), ("lib.typ", "#let one = 1")] {
        sqlx::query(crate::db::sql("INSERT INTO project_files (id, project_id, path, kind, content) VALUES ($1, 'source', $2, 'binary', $3)"))
            .bind(path)
            .bind(path)
            .bind(text.as_bytes().to_vec())
            .execute(&server.state.db)
            .await
            .unwrap();
    }
}

fn publish_request(version: &str) -> PublishPackageRequest {
    PublishPackageRequest { project_id: "source".to_string(), version: Some(version.to_string()), visibility: None, publisher_id: None }
}

#[tokio::test]
async fn a_deleted_version_cannot_be_published_again() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    add_package_project(&server, &alice).await;

    let package = publish_project(&server.state, &alice, publish_request("1.0.0")).await.unwrap_or_else(|(status, message)| panic!("{status} {message}"));
    let deleted = delete_package(State(server.state.clone()), Path(package.id), ActingAccount(alice.clone())).await;
    assert_eq!(deleted.unwrap(), StatusCode::NO_CONTENT);

    let (status, _) = publish_project(&server.state, &alice, publish_request("1.0.0")).await.err().unwrap();
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(publish_project(&server.state, &alice, publish_request("1.0.1")).await.is_ok());
}
