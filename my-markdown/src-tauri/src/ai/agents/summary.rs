pub async fn summarize(
    provider: Box<dyn crate::ai::Provider>,
    text: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let models = provider.models();
    let default_model = models.first().map(|s| s.as_str()).unwrap_or("gpt-4");
    let prompt = format!(
        "Please provide a concise summary of the following text. Keep it under 200 words:\n\n{}",
        text
    );
    provider.complete(&prompt, default_model).await
}
