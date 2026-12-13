# Service Specification: Chat (`chat`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `chat` (`room_sequences`, `messages`, `message_deletions`)
- **Responsibilities**:
  - Room-isolated WebSocket messaging edge (`/ws/v1/rooms/:room_id/chat`) and REST message history (`/api/v1/rooms/:room_id/messages`).
  - Atomic monotonic per-room `seq` allocation and PostgreSQL persistence **before** NATS JetStream broadcast (`roomly.chat.room.<room_id>`).
  - Reconnection replay (`after_seq`) and delivery acknowledgements.
  - Host/teacher moderation (delete message, toggle chat enabled).
- **Boundaries & Dependencies**:
  - Verifies room access and mute/chat permissions via Room Service / signed WS ticket.
  - Never relies solely on Redis Pub/Sub for message durability.
- **Security & Testing**:
  - Rate-limits messages per user/room; validates UTF-8 payload size (`<= 4096` chars); prevents cross-room subscription.
  - Required tests: concurrent `seq` monotonicity, room isolation, reconnect replay without duplicates, moderation deletion.
- **Extension Points**: Direct teacher-student Q&A threads, message reactions, pinned announcements.
