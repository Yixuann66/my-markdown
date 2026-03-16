use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use futures;

/// AI Provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: String,
}

/// Stream of AI response chunks
pub type AIStream = Pin<Box<dyn futures::Stream<Item = String> + Send>>;

/// AI Provider trait - abstraction for different AI services
#[async_trait]
pub trait Provider: Send + Sync {
    /// Get provider name
    fn name(&self) -> &str;

    /// Get supported models
    fn models(&self) -> Vec<String>;

    /// Complete text with streaming support
    async fn complete_stream(&self, prompt: &str, model: &str) -> Result<AIStream, Box<dyn std::error::Error + Send + Sync>>;

    /// Complete text (non-streaming)
    async fn complete(&self, prompt: &str, model: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>>;

    /// Check if provider is configured
    fn is_configured(&self) -> bool;
}

/// Get provider by model name
pub fn get_provider(model: &str) -> Option<Box<dyn Provider>> {
    use crate::ai::providers::{OpenAIProvider, AnthropicProvider, DeepSeekProvider};

    if model.starts_with("gpt-") || model.starts_with("o1-") {
        Some(Box::new(OpenAIProvider::new()))
    } else if model.starts_with("claude-") {
        Some(Box::new(AnthropicProvider::new()))
    } else if model.starts_with("deepseek-") {
        Some(Box::new(DeepSeekProvider::new()))
    } else {
        None
    }
}
