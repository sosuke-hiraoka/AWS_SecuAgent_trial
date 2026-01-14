use anyhow::Result;
use openai_tools::chat::request::ChatCompletion;
use openai_tools::common::message::Message as OpenAIMessage;
use openai_tools::common::role::Role;
use tracing::{debug, info};

use domain::{Message, MessageRole};

/// OpenAIクライアント
pub struct OpenAIClient {
    model_id: String,
    system_prompt: Option<String>,
}

impl OpenAIClient {
    /// 新しいOpenAIクライアントを作成
    pub fn new(model_id: &str) -> Self {
        Self {
            model_id: model_id.to_string(),
            system_prompt: None,
        }
    }

    /// システムプロンプトを設定
    pub fn with_system_prompt(mut self, prompt: &str) -> Self {
        self.system_prompt = Some(prompt.to_string());
        self
    }

    /// チャット応答を生成
    pub async fn chat(&self, messages: &[Message]) -> Result<String> {
        info!("Generating chat response with model: {}", self.model_id);
        debug!("Input messages count: {}", messages.len());

        let mut chat_messages: Vec<OpenAIMessage> = Vec::new();

        // システムプロンプトを追加
        if let Some(ref system_prompt) = self.system_prompt {
            chat_messages.push(OpenAIMessage::from_string(Role::System, system_prompt));
        }

        // 会話履歴を変換
        for message in messages {
            let role = match message.role {
                MessageRole::User => Role::User,
                MessageRole::Assistant => Role::Assistant,
                MessageRole::System => Role::System,
            };

            chat_messages.push(OpenAIMessage::from_string(role, &message.content));
        }

        // ChatCompletionを実行
        let mut chat = ChatCompletion::new();
        let response = chat
            .model_id(&self.model_id)
            .messages(chat_messages)
            .chat()
            .await?;

        // 応答を抽出
        let content = response
            .choices
            .first()
            .and_then(|choice| choice.message.content.as_ref())
            .and_then(|content| content.text.as_ref())
            .cloned()
            .unwrap_or_default();

        info!("Chat response generated successfully");
        debug!("Response length: {} chars", content.len());

        Ok(content)
    }
}
