# Event-Driven Architecture

## 1. Messaging Backbone: NATS JetStream

Roomly uses NATS JetStream for durable, at-least-once asynchronous events across services and real-time chat fan-out across WebSocket gateway replicas.

### JetStream Streams & Subjects

| Stream | Subject Pattern | Retention / Limits | Consumers |
| :--- | :--- | :--- | :--- |
| `ROOMLY_ROOMS` | `roomly.rooms.>` | 7 days / WorkQueue or Limits | `media-control`, `notification`, `analytics`, `scheduler` |
| `ROOMLY_CHAT` | `roomly.chat.room.*` | 24 hours (authoritative history is in PostgreSQL) | All Chat WebSocket gateway replicas |
| `ROOMLY_MEDIA` | `roomly.media.>` | 7 days | `room`, `analytics`, `recording` |
| `ROOMLY_STORAGE` | `roomly.storage.>` | 7 days | `notification`, `analytics` |

## 2. Standard Event Envelope

Every NATS event carries a canonical JSON envelope and W3C `traceparent` header:

```json
{
  "event_id": "019412bc-7a30-7000-8000-000000000001",
  "event_type": "room.started.v1",
  "occurred_at": "2026-12-13T08:00:00Z",
  "org_id": "...",
  "room_id": "...",
  "trace_id": "...",
  "payload": {}
}
```

## 3. Transactional Outbox & Idempotent Consumers

1. **Outbox Guarantee**: State-mutating services insert an `outbox_events` record in the **same PostgreSQL transaction** as the business update. A background relay publishes pending outbox rows to NATS JetStream with `Nats-Msg-Id: <event_id>` for server-side deduplication.
2. **Idempotent Consumption**: Consumers track processed `event_id` values (or apply idempotent state transitions keyed by version/timestamp) so redeliveries never double-notify, double-charge quotas, or corrupt room state.
