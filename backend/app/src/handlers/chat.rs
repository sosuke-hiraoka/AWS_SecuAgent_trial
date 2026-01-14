use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use tracing::{error, info};

use crate::dto::{
    ConversationListResponse, ConversationResponse, ConversationSummary, ErrorResponse,
    MessageResponse, SendMessageRequest, SendMessageResponse,
};
use crate::state::AppState;

/// メッセージを送信
pub async fn send_message(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SendMessageRequest>,
) -> impl IntoResponse {
    info!(
        "Sending message: screen_id={}, conversation_id={:?}",
        req.screen_id, req.conversation_id
    );

    let result = state
        .chat_service
        .send_message(req.conversation_id.as_deref(), &req.screen_id, &req.message)
        .await;

    match result {
        Ok((conversation_id, message)) => {
            let response = SendMessageResponse {
                conversation_id,
                message: MessageResponse::from(&message),
            };
            (
                StatusCode::OK,
                Json(serde_json::to_value(response).unwrap()),
            )
        }
        Err(e) => {
            error!("Failed to send message: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::to_value(ErrorResponse::new(&e.to_string())).unwrap()),
            )
        }
    }
}

/// 会話を取得
pub async fn get_conversation(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    info!("Getting conversation: {}", id);

    let result = state.chat_service.get_conversation(&id).await;

    match result {
        Ok(Some(conversation)) => {
            let response = ConversationResponse::from(&conversation);
            (
                StatusCode::OK,
                Json(serde_json::to_value(response).unwrap()),
            )
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::to_value(ErrorResponse::new("Conversation not found")).unwrap()),
        ),
        Err(e) => {
            error!("Failed to get conversation: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::to_value(ErrorResponse::new(&e.to_string())).unwrap()),
            )
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListConversationsQuery {
    pub screen_id: String,
}

/// 会話一覧を取得
pub async fn list_conversations(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListConversationsQuery>,
) -> impl IntoResponse {
    info!("Listing conversations: screen_id={}", query.screen_id);

    let result = state
        .chat_service
        .list_conversations(&query.screen_id)
        .await;

    match result {
        Ok(conversations) => {
            let response = ConversationListResponse {
                conversations: conversations
                    .iter()
                    .map(ConversationSummary::from)
                    .collect(),
            };
            (
                StatusCode::OK,
                Json(serde_json::to_value(response).unwrap()),
            )
        }
        Err(e) => {
            error!("Failed to list conversations: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::to_value(ErrorResponse::new(&e.to_string())).unwrap()),
            )
        }
    }
}

/// 会話を削除
pub async fn delete_conversation(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    info!("Deleting conversation: {}", id);

    let result = state.chat_service.delete_conversation(&id).await;

    match result {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(e) => {
            error!("Failed to delete conversation: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// ヘルスチェック
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}
