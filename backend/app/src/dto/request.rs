use serde::Deserialize;

/// メッセージ送信リクエスト
#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    /// 既存の会話ID（nullの場合は新規会話を作成）
    pub conversation_id: Option<String>,
    /// チャット画面ID
    pub screen_id: String,
    /// メッセージ内容
    pub message: String,
}
