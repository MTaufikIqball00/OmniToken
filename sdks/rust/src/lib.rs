use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizeResult {
    pub original: String,
    pub optimized: String,
    pub estimated_original_tokens: u64,
    pub estimated_optimized_tokens: u64,
    pub estimated_savings_percent: f64,
    pub mode: String,
}

#[derive(Debug, Clone)]
pub struct OmniTokenClient {
    base_url: String,
    http: reqwest::Client,
    api_key: Option<String>,
}

impl OmniTokenClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
            api_key: None,
        }
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub async fn health(&self) -> Result<serde_json::Value, reqwest::Error> {
        self.http
            .get(format!("{}/health", self.base_url))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn optimize(&self, text: &str) -> Result<OptimizeResult, reqwest::Error> {
        let mut request = self
            .http
            .post(format!("{}/v1/optimize", self.base_url))
            .json(&serde_json::json!({
                "text": text,
                "policy": {
                    "enabled": true,
                    "max_reduction_percent": 40,
                    "preserve_critical_instructions": true
                }
            }));
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }
        request.send().await?.error_for_status()?.json().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_trailing_slash() {
        let client = OmniTokenClient::new("http://127.0.0.1:8080/");
        assert_eq!(client.base_url, "http://127.0.0.1:8080");
    }
}
