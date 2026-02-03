use serde::{Deserialize, Serialize};

/// WebSocket message from client
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ClientMessage {
    /// Chat completion request
    Chat {
        /// Message ID
        #[serde(default = "uuid::Uuid::new_v4")]
        id: uuid::Uuid,
        /// User message content
        message: String,
        /// Conversation history
        #[serde(default)]
        history: Vec<ChatMessage>,
        /// Stream response
        #[serde(default)]
        stream: bool,
    },
    /// Ping message
    Ping,
}

/// Chat message in conversation history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// WebSocket message to client
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ServerMessage {
    /// Chat response (complete)
    ChatComplete {
        /// Request ID
        id: uuid::Uuid,
        /// Response content
        content: String,
        /// Tokens per second
        tok_per_sec: f32,
    },
    /// Chat response chunk (streaming)
    ChatChunk {
        /// Request ID
        id: uuid::Uuid,
        /// Response content chunk
        content: String,
        /// Whether this is the final chunk
        is_final: bool,
    },
    /// Error message
    Error {
        /// Request ID (if applicable)
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<uuid::Uuid>,
        /// Error message
        error: String,
    },
    /// Status update
    Status {
        /// Status message
        message: String,
    },
    /// Pong response
    Pong,
}

impl ServerMessage {
    pub fn to_json(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}
