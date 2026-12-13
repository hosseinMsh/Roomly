use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub message_id: Uuid,
    pub room_id: Uuid,
    pub seq: i64,
    pub sender_user_id: Uuid,
    pub sender_name: String,
    pub content: String,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendMessageInput {
    pub room_id: Uuid,
    pub sender_user_id: Uuid,
    pub sender_name: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatBusEvent {
    MessagePosted { message: ChatMessage },
    MessageDeleted { room_id: Uuid, message_id: Uuid },
}
