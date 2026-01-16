use std::sync::Arc;

use anyhow::Result;
use dotenv::dotenv;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use infra::{
    ChatServiceImpl, OpenAIClient, SqliteConversationRepository, create_pool, initialize_schema,
};

mod dto;
mod handlers;
mod routes;
mod state;

use routes::create_api_router;
use state::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    // .envファイルから環境変数を読み込む
    dotenv().ok();

    // ロギング初期化
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "app=debug,infra=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting chatbot API server...");

    // データベース設定
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./chatbot.db".to_string());
    let pool = create_pool(&database_url).await?;
    initialize_schema(&pool).await?;

    // Azure OpenAIクライアント設定
    // 必要な環境変数:
    //   - AZURE_OPENAI_API_KEY: APIキー
    //   - AZURE_OPENAI_BASE_URL: エンドポイントURL
    //     例: https://{resource}.cognitiveservices.azure.com/openai/responses?api-version=2025-04-01-preview
    //   - AZURE_OPENAI_MODEL: モデル名（デプロイメント名）
    let model_id = std::env::var("AZURE_OPENAI_MODEL")
        .expect("AZURE_OPENAI_MODEL environment variable is required");
    let system_prompt = std::env::var("SYSTEM_PROMPT")
        .unwrap_or_else(|_| "You are a helpful assistant.".to_string());
    let openai_client = OpenAIClient::new(&model_id).with_system_prompt(&system_prompt);

    // サービス構築
    let repository = Arc::new(SqliteConversationRepository::new(pool));
    let chat_service = Arc::new(ChatServiceImpl::new(repository, openai_client));
    let app_state = Arc::new(AppState::new(chat_service));

    // CORSレイヤー設定
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // ルーター構築
    let app = create_api_router(app_state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // サーバー起動
    let addr = std::env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
