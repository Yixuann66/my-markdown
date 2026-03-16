use crate::ai::{provider, agents};
use serde::{Deserialize, Serialize};
use tauri::Emitter;
use futures::StreamExt;

#[derive(Debug, Serialize, Deserialize)]
pub struct AIRequest {
    pub text: String,
    pub model: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AIResponse {
    pub result: String,
}

#[tauri::command]
pub async fn complete_text(request: AIRequest, app: tauri::AppHandle) -> Result<(), String> {
    let provider = provider::get_provider(&request.model)
        .ok_or_else(|| format!("Provider for model {} not found", request.model))?;

    let mut stream: std::pin::Pin<Box<dyn futures::Stream<Item = String> + std::marker::Send>> =
        provider.complete_stream(&request.text, &request.model).await
            .map_err(|e| e.to_string())?;

    use futures::StreamExt;
    while let Some(chunk) = stream.next().await {
        app.emit("ai:chunk", chunk)
            .map_err(|e| format!("Emit error: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
pub async fn proofread(request: AIRequest) -> Result<AIResponse, String> {
    let provider = provider::get_provider(&request.model)
        .ok_or_else(|| format!("Provider for model {} not found", request.model))?;

    let result = agents::proofread(provider, &request.text).await
        .map_err(|e| e.to_string())?;

    Ok(AIResponse { result })
}

#[tauri::command]
pub async fn summarize(request: AIRequest) -> Result<AIResponse, String> {
    let provider = provider::get_provider(&request.model)
        .ok_or_else(|| format!("Provider for model {} not found", request.model))?;

    let result = agents::summarize(provider, &request.text).await
        .map_err(|e| e.to_string())?;

    Ok(AIResponse { result })
}

#[tauri::command]
pub async fn format_markdown(request: AIRequest) -> Result<AIResponse, String> {
    let provider = provider::get_provider(&request.model)
        .ok_or_else(|| format!("Provider for model {} not found", request.model))?;

    let result = agents::format_markdown(provider, &request.text).await
        .map_err(|e| e.to_string())?;

    Ok(AIResponse { result })
}
