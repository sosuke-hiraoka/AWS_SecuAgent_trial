use chrono::{DateTime, Utc};
use derive_new::new;
use serde::{Deserialize, Serialize};

use super::Message;

/// 会話
#[derive(Debug, Clone, Serialize, Deserialize, new)]
pub struct Conversation {
    pub id: String,
    pub screen_id: String,
    pub messages: Vec<Message>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Conversation {
    /// 新しい会話を作成
    pub fn create(screen_id: &str) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            screen_id: screen_id.to_string(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// メッセージを追加
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        self.updated_at = Utc::now();
    }

    /// 最新のメッセージを取得
    pub fn last_message(&self) -> Option<&Message> {
        self.messages.last()
    }
}
