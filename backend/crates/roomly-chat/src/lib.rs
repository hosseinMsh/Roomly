#![forbid(unsafe_code)]

pub mod models;
pub mod repo;
pub mod service;

pub use models::{ChatBusEvent, ChatMessage, SendMessageInput};
pub use repo::{ChatRepository, InMemoryChatRepo, PgChatRepo};
pub use service::{ChatAppService, ChatBus, InMemoryChatBus, NatsChatBus};
