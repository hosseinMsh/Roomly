use crate::models::{ChatBusEvent, ChatMessage, SendMessageInput};
use crate::repo::ChatRepository;
use async_trait::async_trait;
use dashmap::DashMap;
use roomly_common::{AppError, AppResult};
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

#[async_trait]
pub trait ChatBus: Send + Sync {
    async fn publish(&self, room_id: Uuid, event: ChatBusEvent) -> AppResult<()>;
    fn subscribe_local(&self, room_id: Uuid) -> broadcast::Receiver<ChatBusEvent>;
}

/// Single-node / local dev broadcast bus with strict room isolation.
#[derive(Default)]
pub struct InMemoryChatBus {
    channels: DashMap<Uuid, broadcast::Sender<ChatBusEvent>>,
}

impl InMemoryChatBus {
    pub fn new() -> Self {
        Self::default()
    }

    fn sender_for(&self, room_id: Uuid) -> broadcast::Sender<ChatBusEvent> {
        self.channels
            .entry(room_id)
            .or_insert_with(|| broadcast::channel(512).0)
            .clone()
    }
}

#[async_trait]
impl ChatBus for InMemoryChatBus {
    async fn publish(&self, room_id: Uuid, event: ChatBusEvent) -> AppResult<()> {
        let _ = self.sender_for(room_id).send(event);
        Ok(())
    }

    fn subscribe_local(&self, room_id: Uuid) -> broadcast::Receiver<ChatBusEvent> {
        self.sender_for(room_id).subscribe()
    }
}

/// Distributed NATS-backed fan-out bus bridging room chat across multiple gateway replicas.
pub struct NatsChatBus {
    client: async_nats::Client,
    local_fallback: InMemoryChatBus,
}

impl NatsChatBus {
    pub fn new(client: async_nats::Client) -> Self {
        Self {
            client,
            local_fallback: InMemoryChatBus::new(),
        }
    }

    pub fn subject_for(room_id: Uuid) -> String {
        format!("roomly.chat.room.{room_id}")
    }
}

#[async_trait]
impl ChatBus for NatsChatBus {
    async fn publish(&self, room_id: Uuid, event: ChatBusEvent) -> AppResult<()> {
        let payload = serde_json::to_vec(&event)
            .map_err(|e| AppError::Internal(format!("chat event encode error: {e}")))?;
        self.client
            .publish(Self::subject_for(room_id), payload.into())
            .await
            .map_err(|e| AppError::unavailable("NATS_PUBLISH_FAILED", e.to_string()))?;
        let _ = self.local_fallback.publish(room_id, event).await;
        Ok(())
    }

    fn subscribe_local(&self, room_id: Uuid) -> broadcast::Receiver<ChatBusEvent> {
        self.local_fallback.subscribe_local(room_id)
    }
}

pub struct ChatAppService {
    repo: Arc<dyn ChatRepository>,
    bus: Arc<dyn ChatBus>,
}

impl ChatAppService {
    pub fn new(repo: Arc<dyn ChatRepository>, bus: Arc<dyn ChatBus>) -> Self {
        Self { repo, bus }
    }

    pub async fn send_message(&self, input: SendMessageInput) -> AppResult<ChatMessage> {
        let trimmed = input.content.trim();
        if trimmed.is_empty() || trimmed.len() > 4096 {
            return Err(AppError::bad_request(
                "INVALID_CHAT_MESSAGE",
                "Message content must be 1 to 4096 characters.",
            ));
        }

        // Persist transactionally with monotonic per-room sequence BEFORE broadcasting.
        let msg = self
            .repo
            .insert_message(
                input.room_id,
                input.sender_user_id,
                input.sender_name,
                trimmed.to_string(),
            )
            .await?;

        self.bus
            .publish(
                input.room_id,
                ChatBusEvent::MessagePosted {
                    message: msg.clone(),
                },
            )
            .await?;

        Ok(msg)
    }

    pub async fn history(
        &self,
        room_id: Uuid,
        after_seq: i64,
        limit: i64,
    ) -> AppResult<Vec<ChatMessage>> {
        self.repo.list_messages(room_id, after_seq, limit).await
    }

    pub async fn delete_message(&self, room_id: Uuid, message_id: Uuid) -> AppResult<()> {
        let deleted = self.repo.delete_message(room_id, message_id).await?;
        if !deleted {
            return Err(AppError::not_found(
                "MESSAGE_NOT_FOUND",
                "Message not found in room.",
            ));
        }
        self.bus
            .publish(
                room_id,
                ChatBusEvent::MessageDeleted {
                    room_id,
                    message_id,
                },
            )
            .await?;
        Ok(())
    }

    pub fn subscribe(&self, room_id: Uuid) -> broadcast::Receiver<ChatBusEvent> {
        self.bus.subscribe_local(room_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemoryChatRepo;

    #[tokio::test]
    async fn monotonic_ordering_room_isolation_and_replay() {
        let svc = ChatAppService::new(
            Arc::new(InMemoryChatRepo::new()),
            Arc::new(InMemoryChatBus::new()),
        );
        let room_a = Uuid::now_v7();
        let room_b = Uuid::now_v7();
        let user = Uuid::now_v7();

        let mut rx_a = svc.subscribe(room_a);
        let mut rx_b = svc.subscribe(room_b);

        let m1 = svc
            .send_message(SendMessageInput {
                room_id: room_a,
                sender_user_id: user,
                sender_name: "Ali".into(),
                content: "Salam!".into(),
            })
            .await
            .unwrap();
        let m2 = svc
            .send_message(SendMessageInput {
                room_id: room_a,
                sender_user_id: user,
                sender_name: "Ali".into(),
                content: "Can you hear me?".into(),
            })
            .await
            .unwrap();
        let mb = svc
            .send_message(SendMessageInput {
                room_id: room_b,
                sender_user_id: user,
                sender_name: "Ali".into(),
                content: "Room B message".into(),
            })
            .await
            .unwrap();

        assert_eq!(m1.seq, 1);
        assert_eq!(m2.seq, 2);
        assert_eq!(mb.seq, 1);

        // Room isolation on live subscriber
        assert!(matches!(
            rx_a.try_recv().unwrap(),
            ChatBusEvent::MessagePosted { message } if message.seq == 1
        ));
        assert!(matches!(
            rx_b.try_recv().unwrap(),
            ChatBusEvent::MessagePosted { message } if message.content == "Room B message"
        ));

        // Reconnection replay after seq=1 returns only seq=2 in Room A
        let replay = svc.history(room_a, 1, 50).await.unwrap();
        assert_eq!(replay.len(), 1);
        assert_eq!(replay[0].seq, 2);
    }
}
