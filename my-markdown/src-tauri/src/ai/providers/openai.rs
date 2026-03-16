use super::super::provider::{Provider, ProviderConfig};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::pin::Pin;

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    content: String,
}

pub struct OpenAIProvider {
    client: Client,
    config: ProviderConfig,
}

impl OpenAIProvider {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            config: ProviderConfig {
                api_key: std::env::var("OPENAI_API_KEY").ok(),
                base_url: Some("https://api.openai.com/v1".to_string()),
                model: "gpt-4".to_string(),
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
            format!("{}/chat/completions", base)
        } else {
            "https://api.openai.com/v1/chat/completions".to_string()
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
impl Provider for OpenAIProvider {
    fn name(&self) -> &str {
        "OpenAI"
    }

    fn models(&self) -> Vec<String> {
        vec![
            "gpt-4".to_string(),
            "gpt-4-turbo".to_string(),
            "gpt-3.5-turbo".to_string(),
            "o1-preview".to_string(),
            "o1-mini".to_string(),
        ]
    }

    async fn complete_stream(&self, prompt: &str, model: &str) -> Result<Pin<Box<dyn futures::Stream<Item = String> + Send>>, Box<dyn std::error::Error + Send + Sync>> {
        let result = self.complete(prompt, model).await?;
        Ok(Box::pin(OnceStream { value: Some(result) }))
    }

    async fn complete(&self, prompt: &str, model: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let request = ChatRequest {
            model: model.to_string(),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            stream: false,
        };

        let api_key = self.config.api_key.as_ref()
            .ok_or("OpenAI API key not configured")?;

        let response = self.client
            .post(&self.get_url())
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(format!("OpenAI API error: {} - {}", status, text).into());
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response.choices.first()
            .and_then(|c| Some(c.message.content.clone()))
            .unwrap_or_default())
    }

    fn is_configured(&self) -> bool {
        self.config.api_key.is_some()
    }
}
