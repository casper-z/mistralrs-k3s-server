use anyhow::{Context, Result};
use mistralrs::{
    GgufModelBuilder, Model, PagedAttentionMetaBuilder, TextMessageRole, TextMessages,
};
use tracing::{debug, info};

use crate::config::Config;
use crate::protocol::ChatMessage;

pub struct LlmService {
    model: Model,
}

impl LlmService {
    pub async fn new(config: &Config) -> Result<Self> {
        info!("Initializing LLM model (GGUF format)...");

        let model_path_str = config
            .model_path
            .to_str()
            .context("Model path contains invalid UTF-8")?;

        info!(
            "Loading GGUF model from: {}",
            model_path_str
        );
        info!("GGUF files: {:?}", config.gguf_files);

        // Build the model using GGUF format (streaming load, low RAM usage)
        // Chat template is embedded in GGUF, no need to specify
        let model = GgufModelBuilder::new(model_path_str, config.gguf_files.clone())
            .with_logging()
            .with_paged_attn(|| PagedAttentionMetaBuilder::default().build())?
            .build()
            .await?;

        info!("Model loaded successfully!");

        Ok(Self { model })
    }

    pub async fn chat_completion(
        &self,
        message: &str,
        history: &[ChatMessage],
        _temperature: f32,
        _max_tokens: u32,
        _top_p: f32,
    ) -> Result<ChatResponse> {
        debug!("Processing chat request: {}", message);

        // Build messages from history
        let mut messages = TextMessages::new();

        // Add system prompt if not in history
        let has_system = history.iter().any(|m| m.role == "system");
        if !has_system {
            messages = messages.add_message(
                TextMessageRole::System,
                "You are a helpful, friendly AI assistant. Respond naturally and concisely.",
            );
        }

        // Add conversation history
        for msg in history {
            let role = match msg.role.as_str() {
                "user" => TextMessageRole::User,
                "assistant" => TextMessageRole::Assistant,
                "system" => TextMessageRole::System,
                _ => TextMessageRole::User,
            };
            messages = messages.add_message(role, &msg.content);
        }

        // Add current message
        messages = messages.add_message(TextMessageRole::User, message);

        // Send request
        let response = self
            .model
            .send_chat_request(messages)
            .await
            .context("Failed to get chat response")?;

        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.as_ref())
            .context("No content in response")?
            .clone();

        let tok_per_sec = response.usage.avg_compl_tok_per_sec;

        Ok(ChatResponse {
            content,
            tok_per_sec,
        })
    }
}

pub struct ChatResponse {
    pub content: String,
    pub tok_per_sec: f32,
}
