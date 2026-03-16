pub async fn format_markdown(
    provider: Box<dyn crate::ai::Provider>,
    text: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let models = provider.models();
    let default_model = models.first().map(|s| s.as_str()).unwrap_or("gpt-4");
    let prompt = format!(
        "Please format the following Markdown text. Improve structure, add appropriate headings, \
        fix formatting issues, and ensure proper Markdown syntax. Return only the formatted Markdown:\n\n{}",
        text
    );
    provider.complete(&prompt, default_model).await
}
