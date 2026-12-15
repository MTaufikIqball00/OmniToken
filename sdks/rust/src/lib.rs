use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Policy {
    pub enabled: bool,
    pub max_reduction_percent: u8,
    pub preserve_critical_instructions: bool,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            enabled: true,
            max_reduction_percent: 40,
            preserve_critical_instructions: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("build reqwest client");
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http,
            api_key: None,
        }
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Result<Self, reqwest::Error> {
        self.http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(timeout)
            .build()?;
        Ok(self)
    }

    fn apply_auth(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(key) = &self.api_key {
            builder.bearer_auth(key)
        } else {
            builder
        }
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
        self.optimize_with_policy(text, &Policy::default()).await
    }

    pub async fn optimize_with_policy(
        &self,
        text: &str,
        policy: &Policy,
    ) -> Result<OptimizeResult, reqwest::Error> {
        let request = self.apply_auth(
            self.http
                .post(format!("{}/v1/optimize", self.base_url))
                .json(&serde_json::json!({
                    "text": text,
                    "policy": policy
                })),
        );
        request.send().await?.error_for_status()?.json().await
    }

    pub async fn stats(&self) -> Result<serde_json::Value, reqwest::Error> {
        self.apply_auth(self.http.get(format!("{}/api/stats", self.base_url)))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn pricing(&self) -> Result<serde_json::Value, reqwest::Error> {
        self.apply_auth(self.http.get(format!("{}/api/pricing", self.base_url)))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn benchmark(
        &self,
        name: &str,
        original: &str,
        optimized: &str,
    ) -> Result<serde_json::Value, reqwest::Error> {
        self.apply_auth(
            self.http
                .post(format!("{}/api/benchmark", self.base_url))
                .json(&serde_json::json!({
                    "name": name,
                    "original": original,
                    "optimized": optimized
                })),
        )
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn purge_usage(&self) -> Result<serde_json::Value, reqwest::Error> {
        self.apply_auth(self.http.post(format!("{}/api/usage/purge", self.base_url)))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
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

    #[test]
    fn builder_sets_api_key_and_timeout() {
        let client = OmniTokenClient::new("http://127.0.0.1:8080///")
            .with_api_key("my-secret")
            .with_timeout(Duration::from_secs(15))
            .unwrap();
        assert_eq!(client.base_url, "http://127.0.0.1:8080");
        assert_eq!(client.api_key.as_deref(), Some("my-secret"));
    }

    #[test]
    fn policy_defaults_match_core_contract() {
        let policy = Policy::default();
        assert!(policy.enabled);
        assert_eq!(policy.max_reduction_percent, 40);
        assert!(policy.preserve_critical_instructions);
    }
}
