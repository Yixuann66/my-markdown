use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct AIConfig {
    pub openai: Option<ProviderConfig>,
    pub anthropic: Option<ProviderConfig>,
    pub deepseek: Option<ProviderConfig>,
    pub ollama: Option<ProviderConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: String,
}

impl Default for AIConfig {
    fn default() -> Self {
        Self {
            openai: Some(ProviderConfig {
                api_key: None,
                base_url: Some("https://api.openai.com/v1".to_string()),
                model: "gpt-4".to_string(),
            }),
            anthropic: Some(ProviderConfig {
                api_key: None,
                base_url: Some("https://api.anthropic.com".to_string()),
                model: "claude-3-5-sonnet-20241022".to_string(),
            }),
            deepseek: Some(ProviderConfig {
                api_key: None,
                base_url: Some("https://api.deepseek.com".to_string()),
                model: "deepseek-chat".to_string(),
            }),
            ollama: Some(ProviderConfig {
                api_key: None,
                base_url: Some("http://localhost:11434".to_string()),
                model: "llama2".to_string(),
            }),
        }
    }
}

pub fn get_config_path() -> PathBuf {
    let mut path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("my-markdown");
    path.push("ai_config.yaml");
    path
}

pub fn load_config() -> Result<AIConfig, Box<dyn std::error::Error>> {
    let config_path = get_config_path();

    if !config_path.exists() {
        // Create default config
        let default_config = AIConfig::default();
        save_config(&default_config)?;
        return Ok(default_config);
    }

    let content = fs::read_to_string(config_path)?;
    let config: AIConfig = serde_yaml::from_str(&content)?;
    Ok(config)
}

pub fn save_config(config: &AIConfig) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = get_config_path();

    // Create directory if it doesn't exist
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = serde_yaml::to_string(config)?;
    fs::write(config_path, content)?;
    Ok(())
}
