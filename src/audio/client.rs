//! HTTP client for `AllTalk` TTS service.

use crate::error::{AudioError, Result};

/// Client for the `AllTalk` TTS HTTP API.
#[derive(Debug, Clone)]
pub struct AllTalkClient {
    client: reqwest::Client,
    base_url: String,
}

impl AllTalkClient {
    /// Create a new client with the given base URL.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into(),
        }
    }

    /// Check if the service is healthy.
    pub async fn health(&self) -> Result<bool> {
        let url = format!("{}/api/ready", self.base_url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AudioError::Http(e.to_string()))?;

        Ok(response.status().is_success())
    }

    // TODO: Implement synthesize() and voices() in Phase 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_new() {
        let client = AllTalkClient::new("http://localhost:7851");
        assert_eq!(client.base_url, "http://localhost:7851");
    }
}
