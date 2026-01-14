use chrono::{DateTime, Utc};
use domain::{Conversation, Message};
use serde::Serialize;

/// メッセージ送信レスポンス
#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    pub conversation_id: String,
    pub message: MessageResponse,
}

/// メッセージレスポンス
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub id: String,
    pub role: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

impl From<&Message> for MessageResponse {
    fn from(message: &Message) -> Self {
        Self {
            id: message.id.clone(),
            role: message.role.to_string(),
            content: message.content.clone(),
            created_at: message.created_at,
        }
    }
}

/// 会話レスポンス
#[derive(Debug, Serialize)]
pub struct ConversationResponse {
    pub id: String,
    pub screen_id: String,
    pub messages: Vec<MessageResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Conversation> for ConversationResponse {
    fn from(conversation: &Conversation) -> Self {
        Self {
            id: conversation.id.clone(),
            screen_id: conversation.screen_id.clone(),
            messages: conversation
                .messages
                .iter()
                .map(MessageResponse::from)
                .collect(),
            created_at: conversation.created_at,
            updated_at: conversation.updated_at,
        }
    }
}

/// 会話一覧レスポンス
#[derive(Debug, Serialize)]
pub struct ConversationListResponse {
    pub conversations: Vec<ConversationSummary>,
}

/// 会話サマリー
#[derive(Debug, Serialize)]
pub struct ConversationSummary {
    pub id: String,
    pub screen_id: String,
    pub message_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Conversation> for ConversationSummary {
    fn from(conversation: &Conversation) -> Self {
        Self {
            id: conversation.id.clone(),
            screen_id: conversation.screen_id.clone(),
            message_count: conversation.messages.len(),
            created_at: conversation.created_at,
            updated_at: conversation.updated_at,
        }
    }
}

/// エラーレスポンス
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

impl ErrorResponse {
    pub fn new(message: &str) -> Self {
        Self {
            error: message.to_string(),
        }
    }
}
