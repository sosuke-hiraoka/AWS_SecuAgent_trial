use anyhow::Result;
use openai_tools::common::message::Message as OpenAIMessage;
use openai_tools::common::role::Role;
use openai_tools::responses::request::Responses;
use tracing::{debug, info};

use domain::{Message, MessageRole};

/// Azure OpenAIクライアント
///
/// # 必要な環境変数
///
/// - `AZURE_OPENAI_API_KEY` - Azure OpenAI APIキー
/// - `AZURE_OPENAI_BASE_URL` - エンドポイントURL
/// - `AZURE_OPENAI_MODEL` - モデル名（例: gpt-4o, gpt-4o-mini）
///
/// # AZURE_OPENAI_BASE_URLの形式
///
/// Responses APIのエンドポイントを指定します．モデルはリクエストボディで指定されるため，
/// URLにデプロイメント名は含めません．
///
/// ```text
/// https://{resource}.cognitiveservices.azure.com/openai/responses?api-version=2025-04-01-preview
/// ```
pub struct OpenAIClient {
    model_id: String,
    system_prompt: Option<String>,
}

impl OpenAIClient {
    /// 新しいAzure OpenAIクライアントを作成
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
        info!("Generating chat response with Azure OpenAI model: {}", self.model_id);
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

        // Azure OpenAI Responses APIを実行
        let mut client = Responses::azure()?;
        let response = client
            .model_id(&self.model_id)
            .messages(chat_messages)
            .complete()
            .await?;

        // 応答を抽出
        let content = response.output_text().unwrap_or_default();

        info!("Chat response generated successfully");
        debug!("Response length: {} chars", content.len());

        Ok(content)
    }
}

impl Default for OpenAIClient {
    fn default() -> Self {
        let model_id = std::env::var("AZURE_OPENAI_MODEL")
            .expect("AZURE_OPENAI_MODEL environment variable is required");
        Self::new(&model_id)
    }
}
