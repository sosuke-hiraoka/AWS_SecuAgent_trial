use anyhow::Result;
use async_trait::async_trait;

use crate::models::{Conversation, Message};

/// チャットサービスのトレイト
#[async_trait]
pub trait ChatService: Send + Sync {
    /// メッセージを送信し、AIからの応答を取得
    ///
    /// # Arguments
    /// * `conversation_id` - 既存の会話ID（Noneの場合は新規会話を作成）
    /// * `screen_id` - チャット画面ID
    /// * `content` - ユーザーのメッセージ内容
    ///
    /// # Returns
    /// * アシスタントからの応答メッセージ
    async fn send_message(
        &self,
        conversation_id: Option<&str>,
        screen_id: &str,
        content: &str,
    ) -> Result<(String, Message)>;

    /// 会話を取得
    async fn get_conversation(&self, id: &str) -> Result<Option<Conversation>>;

    /// 画面IDで会話一覧を取得
    async fn list_conversations(&self, screen_id: &str) -> Result<Vec<Conversation>>;

    /// 会話を削除
    async fn delete_conversation(&self, id: &str) -> Result<()>;
}
