use thiserror::Error;

/// ドメイン層のエラー
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("会話が見つかりません: {0}")]
    ConversationNotFound(String),

    #[error("無効なメッセージロール: {0}")]
    InvalidMessageRole(String),

    #[error("OpenAI APIエラー: {0}")]
    OpenAIError(String),

    #[error("データベースエラー: {0}")]
    DatabaseError(String),

    #[error("内部エラー: {0}")]
    Internal(String),
}
