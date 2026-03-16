use crate::ai::{Provider, providers::OpenAIProvider};
use anyhow::Result;

pub struct AIService {
    providers: Vec<Box<dyn Provider>>,
}

impl AIService {
    pub fn new() -> Self {
        Self {
            providers: vec![
                Box::new(OpenAIProvider::new()),
            ],
        }
    }

    pub fn get_available_models(&self) -> Vec<(String, String)> {
        let mut models = Vec::new();
        for provider in &self.providers {
            if provider.is_configured() {
                for model in provider.models() {
                    models.push((provider.name().to_string(), model.clone()));
                }
            }
        }
        models
    }
}

impl Default for AIService {
    fn default() -> Self {
        Self::new()
    }
}
