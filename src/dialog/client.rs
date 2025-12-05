//! HTTP client for dialog-gen service.

use crate::error::{DialogGenError, Result};

/// Client for the dialog-gen HTTP API.
#[derive(Debug, Clone)]
pub struct DialogGenClient {
    client: reqwest::Client,
    base_url: String,
}

impl DialogGenClient {
    /// Create a new client with the given base URL.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into(),
        }
    }

    /// Check if the service is healthy.
    pub async fn health(&self) -> Result<bool> {
        let url = format!("{}/api/health", self.base_url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| DialogGenError::Http(e.to_string()))?;

        Ok(response.status().is_success())
    }

    // TODO: Implement generate() and edit() in Phase 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_new() {
        let client = DialogGenClient::new("http://localhost:8090");
        assert_eq!(client.base_url, "http://localhost:8090");
    }
}
