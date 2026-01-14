use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use tracing::info;

use domain::{ChatService, Conversation, ConversationRepository, Message};

use crate::openai::OpenAIClient;

/// ChatServiceの実装
pub struct ChatServiceImpl {
    repository: Arc<dyn ConversationRepository>,
    openai_client: OpenAIClient,
}

impl ChatServiceImpl {
    pub fn new(repository: Arc<dyn ConversationRepository>, openai_client: OpenAIClient) -> Self {
        Self {
            repository,
            openai_client,
        }
    }
}

#[async_trait]
impl ChatService for ChatServiceImpl {
    async fn send_message(
        &self,
        conversation_id: Option<&str>,
        screen_id: &str,
        content: &str,
    ) -> Result<(String, Message)> {
        // 会話を取得または作成
        let (conversation_id, mut messages) = match conversation_id {
            Some(id) => {
                let conversation = self.repository.find_by_id(id).await?;
                match conversation {
                    Some(c) => (c.id, c.messages),
                    None => {
                        // 新規会話を作成
                        let new_conv = Conversation::create(screen_id);
                        self.repository.save(&new_conv).await?;
                        (new_conv.id, Vec::new())
                    }
                }
            }
            None => {
                // 新規会話を作成
                let new_conv = Conversation::create(screen_id);
                self.repository.save(&new_conv).await?;
                (new_conv.id, Vec::new())
            }
        };

        info!("Processing message for conversation: {}", conversation_id);

        // ユーザーメッセージを作成して保存
        let user_message = Message::user(&conversation_id, content);
        self.repository
            .add_message(&conversation_id, &user_message)
            .await?;
        messages.push(user_message);

        // OpenAI APIを呼び出して応答を取得
        let response_content = self.openai_client.chat(&messages).await?;

        // アシスタントメッセージを作成して保存
        let assistant_message = Message::assistant(&conversation_id, &response_content);
        self.repository
            .add_message(&conversation_id, &assistant_message)
            .await?;

        Ok((conversation_id, assistant_message))
    }

    async fn get_conversation(&self, id: &str) -> Result<Option<Conversation>> {
        self.repository.find_by_id(id).await
    }

    async fn list_conversations(&self, screen_id: &str) -> Result<Vec<Conversation>> {
        self.repository.find_by_screen_id(screen_id).await
    }

    async fn delete_conversation(&self, id: &str) -> Result<()> {
        self.repository.delete(id).await
    }
}
