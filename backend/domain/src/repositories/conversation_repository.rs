use anyhow::Result;
use async_trait::async_trait;

use crate::models::{Conversation, Message};

/// 会話リポジトリのトレイト
#[async_trait]
pub trait ConversationRepository: Send + Sync {
    /// IDで会話を取得
    async fn find_by_id(&self, id: &str) -> Result<Option<Conversation>>;

    /// 画面IDで会話一覧を取得
    async fn find_by_screen_id(&self, screen_id: &str) -> Result<Vec<Conversation>>;

    /// 会話を保存（新規作成または更新）
    async fn save(&self, conversation: &Conversation) -> Result<()>;

    /// 会話にメッセージを追加
    async fn add_message(&self, conversation_id: &str, message: &Message) -> Result<()>;

    /// 会話を削除
    async fn delete(&self, id: &str) -> Result<()>;
}
