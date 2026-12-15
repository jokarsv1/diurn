//! Optional Bring-Your-Own-AI (BYO-AI) provider abstraction.
//! Supports Ollama, LM Studio, any OpenAI-compatible endpoint, OpenAI, Anthropic, Gemini, and OpenRouter.
//! Never required for core calendar or offline natural-language features.

use crate::models::SecretString;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("BYO-AI is disabled (core calendar & NLP work 100% offline)")]
    Disabled,
    #[error("HTTP error calling BYO-AI provider: {0}")]
    Http(String),
    #[error("Invalid JSON response from BYO-AI provider: {0}")]
    InvalidResponse(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProviderKind {
    Disabled,
    Ollama,
    LmStudio,
    OpenAiCompatible,
    OpenAi,
    Anthropic,
    Gemini,
    OpenRouter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: AiProviderKind,
    pub base_url: String,
    pub model: String,
    pub timeout_secs: u64,
    pub max_tokens: u32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: AiProviderKind::Disabled,
            base_url: "http://localhost:11434/v1".to_string(),
            model: "llama3.2".to_string(),
            timeout_secs: 8,
            max_tokens: 384,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionedPrompt {
    pub id: String,
    pub version: String,
    pub schema_version: u32,
    pub temperature: f32,
    pub max_tokens: u32,
    pub system: String,
}

pub fn load_nl_fallback_prompt() -> VersionedPrompt {
    let raw = include_str!("../../../../prompts/nl_fallback_v1.toml");
    toml::from_str(raw).expect("versioned prompts/nl_fallback_v1.toml must be valid TOML")
}

pub struct ByoAiClient {
    config: AiConfig,
    api_key: Option<SecretString>,
    http: reqwest::Client,
}

impl ByoAiClient {
    pub fn new(config: AiConfig, api_key: Option<SecretString>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs.clamp(2, 30)))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            config,
            api_key,
            http,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.config.provider != AiProviderKind::Disabled
    }

    /// Sends a strict JSON-mode completion using the versioned prompt template.
    pub async fn complete_json(
        &self,
        system_prompt: &str,
        user_input: &str,
    ) -> Result<String, AiError> {
        if !self.is_enabled() {
            return Err(AiError::Disabled);
        }

        match self.config.provider {
            AiProviderKind::Disabled => Err(AiError::Disabled),
            AiProviderKind::Anthropic => {
                let url = format!("{}/messages", self.config.base_url.trim_end_matches('/'));
                let key = self
                    .api_key
                    .as_ref()
                    .map(|k| k.expose())
                    .unwrap_or_default();
                let payload = serde_json::json!({
                    "model": self.config.model,
                    "max_tokens": self.config.max_tokens,
                    "temperature": 0.0,
                    "system": system_prompt,
                    "messages": [{ "role": "user", "content": user_input }]
                });
                let resp = self
                    .http
                    .post(&url)
                    .header("x-api-key", key)
                    .header("anthropic-version", "2023-06-01")
                    .json(&payload)
                    .send()
                    .await
                    .map_err(|e| AiError::Http(e.to_string()))?;
                let body: serde_json::Value = resp
                    .json()
                    .await
                    .map_err(|e| AiError::Http(e.to_string()))?;
                body["content"][0]["text"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| AiError::InvalidResponse(body.to_string()))
            }
            AiProviderKind::Gemini => {
                let key = self
                    .api_key
                    .as_ref()
                    .map(|k| k.expose())
                    .unwrap_or_default();
                let url = format!(
                    "{}/models/{}:generateContent?key={}",
                    self.config.base_url.trim_end_matches('/'),
                    self.config.model,
                    key
                );
                let payload = serde_json::json!({
                    "systemInstruction": { "parts": [{ "text": system_prompt }] },
                    "contents": [{ "parts": [{ "text": user_input }] }],
                    "generationConfig": { "temperature": 0.0, "maxOutputTokens": self.config.max_tokens }
                });
                let resp = self
                    .http
                    .post(&url)
                    .json(&payload)
                    .send()
                    .await
                    .map_err(|e| AiError::Http(e.to_string()))?;
                let body: serde_json::Value = resp
                    .json()
                    .await
                    .map_err(|e| AiError::Http(e.to_string()))?;
                body["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| AiError::InvalidResponse(body.to_string()))
            }
            // Ollama, LM Studio, OpenAI, OpenRouter, or any OpenAI-compatible server
            _ => {
                let url = format!(
                    "{}/chat/completions",
                    self.config.base_url.trim_end_matches('/')
                );
                let payload = serde_json::json!({
                    "model": self.config.model,
                    "temperature": 0.0,
                    "max_tokens": self.config.max_tokens,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        { "role": "user", "content": user_input }
                    ]
                });
                let mut req = self.http.post(&url).json(&payload);
                if let Some(ref key) = self.api_key {
                    req = req.bearer_auth(key.expose());
                }
                let resp = req.send().await.map_err(|e| AiError::Http(e.to_string()))?;
                let body: serde_json::Value = resp
                    .json()
                    .await
                    .map_err(|e| AiError::Http(e.to_string()))?;
                body["choices"][0]["message"]["content"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| AiError::InvalidResponse(body.to_string()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_versioned_prompt_metadata() {
        let p = load_nl_fallback_prompt();
        assert_eq!(p.id, "nl_fallback");
        assert_eq!(p.version, "1.0.0");
        assert!(p.system.contains("start_iso"));
    }

    #[tokio::test]
    async fn disabled_provider_makes_zero_network_calls() {
        let client = ByoAiClient::new(AiConfig::default(), None);
        assert!(!client.is_enabled());
        let err = client.complete_json("sys", "hi").await.unwrap_err();
        assert!(matches!(err, AiError::Disabled));
    }
}
