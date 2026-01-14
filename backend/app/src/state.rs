use std::sync::Arc;

use domain::ChatService;

/// アプリケーション状態
#[derive(Clone)]
pub struct AppState {
    pub chat_service: Arc<dyn ChatService>,
}

impl AppState {
    pub fn new(chat_service: Arc<dyn ChatService>) -> Self {
        Self { chat_service }
    }
}
