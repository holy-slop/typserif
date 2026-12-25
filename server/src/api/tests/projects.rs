use axum::http::StatusCode;
use serde_json::{json, Value};

use super::server::{id_of, TestServer};

fn file_id(project: &Value, path: &str) -> Option<String> {
    let file = project["files"].as_array()?.iter().find(|file| file["path"] == path)?;
    Some(id_of(file))
}

struct Project {
    server: TestServer,
    key: String,
    path: String,
}

impl Project {
    async fn create() -> Self {
        let server = TestServer::start().await;
        let user = server.add_user("alice").await;
        let key = server.add_key(&user, "read,edit,review,git").await;
        let (status, project) = server.call(&key, "POST", "/projects", json!({ "name": "Thesis" })).await;
        assert_eq!(status, StatusCode::CREATED, "{project}");
        assert!(file_id(&project, "main.typ").is_some());
        Self { path: format!("/projects/{}", id_of(&project)), server, key }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.server.call(&self.key, method, &format!("{}{path}", self.path), body).await
    }

    async fn file(&self, path: &str) -> Option<String> {
        file_id(&self.call("GET", "", json!({})).await.1, path)
    }
}

#[tokio::test]
async fn files_are_created_edited_renamed_and_deleted() {
    let project = Project::create().await;
    let new_file = json!({ "path": "notes.typ", "content": "one" });
    assert_eq!(project.call("POST", "/files", new_file.clone()).await.0, StatusCode::CREATED);
    assert_eq!(project.call("POST", "/files", new_file).await.0, StatusCode::CONFLICT);
    let notes = project.file("notes.typ").await.unwrap();

    let edit = json!({ "edits": [{ "from": 0, "to": 3, "expected": "one", "insert": "two" }] });
    assert_eq!(project.call("PATCH", &format!("/files/{notes}/text"), edit).await.0, StatusCode::OK);
    let (_, text) = project.call("GET", &format!("/files/{notes}?format=json"), json!({})).await;
    assert_eq!(text["content"], "two");

    assert_eq!(project.call("PATCH", &format!("/files/{notes}"), json!({ "path": "main.typ" })).await.0, StatusCode::CONFLICT);
    assert_eq!(project.call("PATCH", &format!("/files/{notes}"), json!({ "path": "../up.typ" })).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(project.call("PATCH", &format!("/files/{notes}"), json!({ "path": "parts/notes.typ" })).await.0, StatusCode::OK);
    assert_eq!(project.call("PATCH", "", json!({ "entrypoint": "parts/notes.typ" })).await.0, StatusCode::OK);

    let (status, removed) = project.call("DELETE", &format!("/files/{notes}"), json!({})).await;
    assert_eq!((status, &removed["entrypoint"]), (StatusCode::OK, &json!("main.typ")));
    let (_, versions) = project.call("GET", "/versions", json!({})).await;
    assert_eq!((&versions[0]["label"], &versions[0]["via_key"]), (&json!("Before deleting a file"), &json!("Robot")));
    let restore = format!("/versions/{}/restore", id_of(&versions[0]));
    assert_eq!(project.call("POST", &restore, json!({})).await.0, StatusCode::NO_CONTENT);
    assert!(project.file("parts/notes.typ").await.is_some());
}

#[tokio::test]
async fn uploads_only_replace_files_when_asked() {
    let project = Project::create().await;
    let uploads = format!("{}/files/upload", project.path);
    let (status, files) = project.server.upload(&project.key, &uploads, "data.csv", "a,b").await;
    assert_eq!(status, StatusCode::CREATED, "{files}");
    assert_eq!(project.server.upload(&project.key, &uploads, "data.csv", "c,d").await.0, StatusCode::CONFLICT);
    let replacing = format!("{uploads}?replace=true");
    assert_eq!(project.server.upload(&project.key, &replacing, "data.csv", "c,d").await.0, StatusCode::CREATED);
    let data = project.file("data.csv").await.unwrap();
    assert_eq!(project.call("GET", &format!("/files/{data}?format=json"), json!({})).await.1["content"], "c,d");
}

#[tokio::test]
async fn check_errors_name_the_file_and_line() {
    let project = Project::create().await;
    project.call("POST", "/files", json!({ "path": "part.typ", "content": "fine" })).await;
    let main = project.file("main.typ").await.unwrap();
    let part = project.file("part.typ").await.unwrap();
    let include = json!({ "edits": [{ "from": 0, "to": 0, "expected": "", "insert": "#include \"part.typ\"\n" }] });
    assert_eq!(project.call("PATCH", &format!("/files/{main}/text"), include).await.0, StatusCode::OK);
    assert_eq!(project.call("POST", "/check", json!({})).await.1["valid"], true);

    let broken = json!({ "files": [{ "file_id": part, "edits": [{ "from": 4, "to": 4, "expected": "", "insert": "\n#missing" }] }] });
    let (_, report) = project.call("POST", "/check", broken).await;
    assert_eq!((&report["details"][0]["file"], &report["details"][0]["line"]), (&json!("part.typ"), &json!(2)), "{report}");
}

#[tokio::test]
async fn project_files_can_be_reviewed() {
    let project = Project::create().await;
    let main = project.file("main.typ").await.unwrap();
    let comment = json!({ "quote": "New Project", "content": "Better title?" });
    let (status, created) = project.call("POST", &format!("/files/{main}/comments"), comment).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let (_, comments) = project.call("GET", "/comments", json!({})).await;
    assert_eq!((&comments[0]["from"], &comments[0]["to"]), (&json!(2), &json!(13)));
    let suggestion = json!({ "quote": "New Project", "replacement": "Thesis" });
    assert_eq!(project.call("POST", &format!("/files/{main}/suggestions"), suggestion).await.0, StatusCode::CREATED);
    assert_eq!(project.call("GET", "/suggestions?status=pending", json!({})).await.1.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn git_needs_a_linked_project() {
    let project = Project::create().await;
    assert_eq!(project.call("GET", "/git/changes", json!({})).await.0, StatusCode::NOT_FOUND);
    assert_eq!(project.call("POST", "/git/push", json!({ "message": "Save" })).await.0, StatusCode::NOT_FOUND);
}
