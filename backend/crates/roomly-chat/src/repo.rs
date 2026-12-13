use crate::models::ChatMessage;
use async_trait::async_trait;
use chrono::Utc;
use roomly_common::{AppError, AppResult};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait ChatRepository: Send + Sync {
    async fn insert_message(
        &self,
        room_id: Uuid,
        sender_user_id: Uuid,
        sender_name: String,
        content: String,
    ) -> AppResult<ChatMessage>;

    async fn list_messages(
        &self,
        room_id: Uuid,
        after_seq: i64,
        limit: i64,
    ) -> AppResult<Vec<ChatMessage>>;

    async fn delete_message(&self, room_id: Uuid, message_id: Uuid) -> AppResult<bool>;
}

#[derive(Default)]
struct MemoryChatState {
    sequences: HashMap<Uuid, i64>,
    messages_by_room: HashMap<Uuid, Vec<ChatMessage>>,
}

#[derive(Default)]
pub struct InMemoryChatRepo {
    state: RwLock<MemoryChatState>,
}

impl InMemoryChatRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl ChatRepository for InMemoryChatRepo {
    async fn insert_message(
        &self,
        room_id: Uuid,
        sender_user_id: Uuid,
        sender_name: String,
        content: String,
    ) -> AppResult<ChatMessage> {
        let mut guard = self.state.write().await;
        let next_seq = {
            let seq = guard.sequences.entry(room_id).or_insert(0);
            *seq += 1;
            *seq
        };
        let msg = ChatMessage {
            message_id: Uuid::now_v7(),
            room_id,
            seq: next_seq,
            sender_user_id,
            sender_name,
            content,
            is_deleted: false,
            created_at: Utc::now(),
        };
        guard
            .messages_by_room
            .entry(room_id)
            .or_default()
            .push(msg.clone());
        Ok(msg)
    }

    async fn list_messages(
        &self,
        room_id: Uuid,
        after_seq: i64,
        limit: i64,
    ) -> AppResult<Vec<ChatMessage>> {
        let guard = self.state.read().await;
        let cap = limit.clamp(1, 200) as usize;
        Ok(guard
            .messages_by_room
            .get(&room_id)
            .map(|msgs| {
                msgs.iter()
                    .filter(|m| m.seq > after_seq)
                    .take(cap)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn delete_message(&self, room_id: Uuid, message_id: Uuid) -> AppResult<bool> {
        let mut guard = self.state.write().await;
        let Some(msgs) = guard.messages_by_room.get_mut(&room_id) else {
            return Ok(false);
        };
        if let Some(m) = msgs.iter_mut().find(|m| m.message_id == message_id) {
            m.is_deleted = true;
            m.content = "[deleted]".to_string();
            return Ok(true);
        }
        Ok(false)
    }
}

pub struct PgChatRepo {
    pool: PgPool,
}

impl PgChatRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx(err: sqlx::Error) -> AppError {
    AppError::Internal(format!("chat database error: {err}"))
}

#[async_trait]
impl ChatRepository for PgChatRepo {
    async fn insert_message(
        &self,
        room_id: Uuid,
        sender_user_id: Uuid,
        sender_name: String,
        content: String,
    ) -> AppResult<ChatMessage> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let seq_row = sqlx::query(
            "INSERT INTO chat.room_sequences (room_id, last_seq) VALUES ($1, 1)
             ON CONFLICT (room_id) DO UPDATE SET last_seq = chat.room_sequences.last_seq + 1
             RETURNING last_seq",
        )
        .bind(room_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        let seq: i64 = seq_row.get("last_seq");
        let message_id = Uuid::now_v7();
        let created_at = Utc::now();

        sqlx::query(
            "INSERT INTO chat.messages (message_id, room_id, seq, sender_user_id, sender_name, content, is_deleted, created_at) VALUES ($1,$2,$3,$4,$5,$6,FALSE,$7)",
        )
        .bind(message_id)
        .bind(room_id)
        .bind(seq)
        .bind(sender_user_id)
        .bind(&sender_name)
        .bind(&content)
        .bind(created_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;

        Ok(ChatMessage {
            message_id,
            room_id,
            seq,
            sender_user_id,
            sender_name,
            content,
            is_deleted: false,
            created_at,
        })
    }

    async fn list_messages(
        &self,
        room_id: Uuid,
        after_seq: i64,
        limit: i64,
    ) -> AppResult<Vec<ChatMessage>> {
        let cap = limit.clamp(1, 200);
        let rows = sqlx::query(
            "SELECT message_id, room_id, seq, sender_user_id, sender_name, content, is_deleted, created_at
             FROM chat.messages
             WHERE room_id = $1 AND seq > $2
             ORDER BY seq ASC
             LIMIT $3",
        )
        .bind(room_id)
        .bind(after_seq)
        .bind(cap)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows
            .into_iter()
            .map(|r| ChatMessage {
                message_id: r.get("message_id"),
                room_id: r.get("room_id"),
                seq: r.get("seq"),
                sender_user_id: r.get("sender_user_id"),
                sender_name: r.get("sender_name"),
                content: r.get("content"),
                is_deleted: r.get("is_deleted"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    async fn delete_message(&self, room_id: Uuid, message_id: Uuid) -> AppResult<bool> {
        let res = sqlx::query(
            "UPDATE chat.messages SET is_deleted = TRUE, content = '[deleted]' WHERE room_id = $1 AND message_id = $2",
        )
        .bind(room_id)
        .bind(message_id)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(res.rows_affected() > 0)
    }
}
