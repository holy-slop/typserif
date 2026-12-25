use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use object_store::client::{HttpClient, HttpConnector};
use object_store::ClientOptions;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::Policy;

use crate::security::remote_hosts::resolve_remote_host;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

struct CheckedResolver;

async fn checked_addresses(host: String) -> Result<Addrs, Box<dyn Error + Send + Sync>> {
    let addresses = tokio::task::spawn_blocking(move || resolve_remote_host(&format!("{host}:0"))).await??;
    Ok(Box::new(addresses.into_iter()))
}

impl Resolve for CheckedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(checked_addresses(name.as_str().to_string()))
    }
}

#[derive(Debug)]
pub struct CheckedConnector;

impl HttpConnector for CheckedConnector {
    fn connect(&self, _options: &ClientOptions) -> object_store::Result<HttpClient> {
        reqwest::Client::builder()
            .dns_resolver(Arc::new(CheckedResolver))
            .redirect(Policy::none())
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .user_agent("Typserif-Backups")
            .build()
            .map(HttpClient::new)
            .map_err(|error| object_store::Error::Generic { store: "S3", source: Box::new(error) })
    }
}
