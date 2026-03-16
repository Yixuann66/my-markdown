use super::super::provider::{Provider, ProviderConfig};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::pin::Pin;

#[derive(Debug, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct AnthropicRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct ContentBlockResponse {
    #[serde(rename = "type")]
    block_type: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct AnthropicResponse {
    content: Vec<ContentBlockResponse>,
    usage: Usage,
}

pub struct AnthropicProvider {
    client: Client,
    config: ProviderConfig,
}

impl AnthropicProvider {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            config: ProviderConfig {
                api_key: std::env::var("ANTHROPIC_API_KEY").ok(),
                base_url: Some("https://api.anthropic.com".to_string()),
                model: "claude-3-5-sonnet-20241022".to_string(),
            },
        }
    }

    pub fn with_config(config: ProviderConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    fn get_url(&self) -> String {
        if let Some(base) = &self.config.base_url {
            format!("{}/v1/messages", base)
        } else {
            "https://api.anthropic.com/v1/messages".to_string()
        }
    }
}

// Custom stream that returns a single value then ends
struct OnceStream {
    value: Option<String>,
}

impl futures::Stream for OnceStream {
    type Item = String;

    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        if let Some(v) = self.value.take() {
            std::task::Poll::Ready(Some(v))
        } else {
            std::task::Poll::Ready(None)
        }
    }
}

#[async_trait]
impl Provider for AnthropicProvider {
    fn name(&self) -> &str {
        "Anthropic"
    }

    fn models(&self) -> Vec<String> {
        vec![
            "claude-3-5-sonnet-20241022".to_string(),
            "claude-3-5-haiku-20241022".to_string(),
            "claude-3-opus-20240229".to_string(),
        ]
    }

    async fn complete_stream(&self, prompt: &str, model: &str) -> Result<Pin<Box<dyn futures::Stream<Item = String> + Send>>, Box<dyn std::error::Error + Send + Sync>> {
        let result = self.complete(prompt, model).await?;
        Ok(Box::pin(OnceStream { value: Some(result) }))
    }

    async fn complete(&self, prompt: &str, model: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let request = AnthropicRequest {
            model: model.to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            max_tokens: 4096,
            stream: false,
        };

        let api_key = self.config.api_key.as_ref()
            .ok_or("Anthropic API key not configured")?;

        let response = self.client
            .post(&self.get_url())
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(format!("Anthropic API error: {} - {}", status, text).into());
        }

        let anthropic_response: AnthropicResponse = response.json().await?;
        Ok(anthropic_response.content.first()
            .map(|c| c.text.clone())
            .unwrap_or_default())
    }

    fn is_configured(&self) -> bool {
        self.config.api_key.is_some()
    }
}
