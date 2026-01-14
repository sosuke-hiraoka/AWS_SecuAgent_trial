use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use domain::{Conversation, ConversationRepository, Message, MessageRole};

/// SQLite会話リポジトリ
pub struct SqliteConversationRepository {
    pool: SqlitePool,
}

impl SqliteConversationRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ConversationRepository for SqliteConversationRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Conversation>> {
        // 会話を取得
        let conversation_row = sqlx::query_as::<_, ConversationRow>(
            "SELECT id, screen_id, created_at, updated_at FROM conversations WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = conversation_row else {
            return Ok(None);
        };

        // メッセージを取得
        let message_rows = sqlx::query_as::<_, MessageRow>(
            "SELECT id, conversation_id, role, content, created_at FROM messages WHERE conversation_id = ? ORDER BY created_at ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        let messages: Vec<Message> = message_rows
            .into_iter()
            .map(|r| r.into_message())
            .collect::<Result<Vec<_>>>()?;

        Ok(Some(Conversation {
            id: row.id,
            screen_id: row.screen_id,
            messages,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
        }))
    }

    async fn find_by_screen_id(&self, screen_id: &str) -> Result<Vec<Conversation>> {
        let conversation_rows = sqlx::query_as::<_, ConversationRow>(
            "SELECT id, screen_id, created_at, updated_at FROM conversations WHERE screen_id = ? ORDER BY updated_at DESC",
        )
        .bind(screen_id)
        .fetch_all(&self.pool)
        .await?;

        let mut conversations = Vec::new();
        for row in conversation_rows {
            let message_rows = sqlx::query_as::<_, MessageRow>(
                "SELECT id, conversation_id, role, content, created_at FROM messages WHERE conversation_id = ? ORDER BY created_at ASC",
            )
            .bind(&row.id)
            .fetch_all(&self.pool)
            .await?;

            let messages: Vec<Message> = message_rows
                .into_iter()
                .map(|r| r.into_message())
                .collect::<Result<Vec<_>>>()?;

            conversations.push(Conversation {
                id: row.id,
                screen_id: row.screen_id,
                messages,
                created_at: parse_datetime(&row.created_at)?,
                updated_at: parse_datetime(&row.updated_at)?,
            });
        }

        Ok(conversations)
    }

    async fn save(&self, conversation: &Conversation) -> Result<()> {
        let created_at = conversation
            .created_at
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let updated_at = conversation
            .updated_at
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();

        sqlx::query(
            r#"
            INSERT INTO conversations (id, screen_id, created_at, updated_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET updated_at = excluded.updated_at
            "#,
        )
        .bind(&conversation.id)
        .bind(&conversation.screen_id)
        .bind(&created_at)
        .bind(&updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn add_message(&self, conversation_id: &str, message: &Message) -> Result<()> {
        let created_at = message.created_at.format("%Y-%m-%d %H:%M:%S").to_string();

        sqlx::query(
            "INSERT INTO messages (id, conversation_id, role, content, created_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&message.id)
        .bind(conversation_id)
        .bind(message.role.as_str())
        .bind(&message.content)
        .bind(&created_at)
        .execute(&self.pool)
        .await?;

        // 会話のupdated_atを更新
        sqlx::query("UPDATE conversations SET updated_at = ? WHERE id = ?")
            .bind(&created_at)
            .bind(conversation_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM conversations WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

// データベース行の型

#[derive(sqlx::FromRow)]
struct ConversationRow {
    id: String,
    screen_id: String,
    created_at: String,
    updated_at: String,
}

#[derive(sqlx::FromRow)]
struct MessageRow {
    id: String,
    conversation_id: String,
    role: String,
    content: String,
    created_at: String,
}

impl MessageRow {
    fn into_message(self) -> Result<Message> {
        let role = match self.role.as_str() {
            "user" => MessageRole::User,
            "assistant" => MessageRole::Assistant,
            "system" => MessageRole::System,
            _ => anyhow::bail!("Invalid message role: {}", self.role),
        };

        Ok(Message {
            id: self.id,
            conversation_id: self.conversation_id,
            role,
            content: self.content,
            created_at: parse_datetime(&self.created_at)?,
        })
    }
}

fn parse_datetime(s: &str) -> Result<DateTime<Utc>> {
    // SQLiteのdatetime形式をパース
    let naive = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")?;
    Ok(DateTime::from_naive_utc_and_offset(naive, Utc))
}
