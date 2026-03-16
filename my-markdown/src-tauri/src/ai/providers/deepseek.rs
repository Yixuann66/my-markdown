use super::super::provider::{Provider, ProviderConfig};
use async_trait::async_trait;

pub struct DeepSeekProvider {
    openai_provider: super::openai::OpenAIProvider,
}

impl DeepSeekProvider {
    pub fn new() -> Self {
        let config = ProviderConfig {
            api_key: std::env::var("DEEPSEEK_API_KEY").ok(),
            base_url: Some("https://api.deepseek.com".to_string()),
            model: "deepseek-chat".to_string(),
        };

        Self {
            openai_provider: super::openai::OpenAIProvider::with_config(config),
        }
    }
}

#[async_trait]
impl Provider for DeepSeekProvider {
    fn name(&self) -> &str {
        "DeepSeek"
    }

    fn models(&self) -> Vec<String> {
        vec![
            "deepseek-chat".to_string(),
            "deepseek-coder".to_string(),
        ]
    }

    async fn complete_stream(&self, prompt: &str, model: &str) -> Result<std::pin::Pin<Box<dyn futures::Stream<Item = String> + std::marker::Send>>, Box<dyn std::error::Error + std::marker::Send + std::marker::Sync>> {
        self.openai_provider.complete_stream(prompt, model).await
    }

    async fn complete(&self, prompt: &str, model: &str) -> Result<String, Box<dyn std::error::Error + std::marker::Send + std::marker::Sync>> {
        self.openai_provider.complete(prompt, model).await
    }

    fn is_configured(&self) -> bool {
        self.openai_provider.is_configured()
    }
}
