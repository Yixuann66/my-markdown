pub async fn proofread(
    provider: Box<dyn crate::ai::Provider>,
    text: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let models = provider.models();
    let default_model = models.first().map(|s| s.as_str()).unwrap_or("gpt-4");
    let prompt = format!(
        "Please proofread the following text. Fix any grammar, spelling, and punctuation errors. \
        Maintain the original meaning and style. Return only the corrected text:\n\n{}",
        text
    );
    provider.complete(&prompt, default_model).await
}
