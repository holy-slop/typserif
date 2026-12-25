use axum::extract::{Query, State};
use serde_json::{json, Value};

use super::server::TestServer;
use crate::api::usage::usage_report;
use crate::api::usage_buffer::flush;

async fn report(server: &TestServer, user: &str, query: Value) -> Value {
    let query = Query(serde_json::from_value(query).unwrap());
    let report = usage_report(State(server.state.clone()), server.jar(user), query).await.unwrap();
    serde_json::to_value(report.0).unwrap()
}

#[tokio::test]
async fn usage_counts_accepted_failed_and_refused_requests() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    let key = server.add_key(&alice, "read").await;
    server.get(&key, "/me").await;
    server.get(&key, "/documents/unknown").await;
    server.call(&key, "POST", "/documents", json!({ "title": "No" })).await;
    flush(&server.state).await;
    server.get(&key, "/me").await;
    flush(&server.state).await;

    for period in ["1hr", "1day", "1week", "1month"] {
        let found = report(&server, &alice, json!({ "period": period })).await;
        let counts = &found["keys"][0];
        assert_eq!((&counts["count"], &counts["failed"], &counts["rejected"]), (&json!(3), &json!(1), &json!(1)), "{period}: {found}");
        assert!(!found["points"].as_array().unwrap().is_empty());
    }
    let week = report(&server, &alice, json!({})).await;
    assert_eq!((&week["endpoints"][0]["endpoint"], &week["endpoints"][0]["count"]), (&json!("GET /v1/me"), &json!(2)));
    assert_eq!(report(&server, &bob, json!({})).await["keys"], json!([]));
}
