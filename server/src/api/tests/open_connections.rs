use super::device::sign_in_device;
use super::server::TestServer;
use crate::sharing::access::Resource;
use crate::sharing::live_sessions::{recheck_open_connections, register_session, LiveClient};

#[tokio::test]
async fn a_recheck_closes_connections_that_lost_access() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice").await;
    let bob = server.add_user("bob").await;
    sign_in_device(&server, &alice).await;
    server.run("INSERT INTO documents (id, owner_id, title) VALUES ('paper', $1, 'Paper')", &[&alice]).await;
    let resource = Resource::Document("paper".to_string());
    let client = |user_id: &str, device_token_id: Option<&str>| LiveClient {
        user_id: Some(user_id.to_string()),
        device_token_id: device_token_id.map(str::to_string),
        login_session_id: None,
        grants: Vec::new(),
        can_edit: true,
    };

    let mut allowed = register_session(&server.state, resource.clone(), client(&alice, Some(&alice))).await;
    let mut signed_out_device = register_session(&server.state, resource.clone(), client(&alice, Some("removed"))).await;
    let mut removed_person = register_session(&server.state, resource, client(&bob, None)).await;
    recheck_open_connections(&server.state).await;

    assert!(allowed.revoked.try_recv().is_err());
    assert!(signed_out_device.revoked.try_recv().is_ok());
    assert!(removed_person.revoked.try_recv().is_ok());
}
