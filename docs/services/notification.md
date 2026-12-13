# Service Specification: Notification (`notification`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `notifications` (`notifications`, `delivery_attempts`)
- **Responsibilities**:
  - Consume NATS JetStream domain events (`room.invited.v1`, `room.started.v1`, `recording.ready.v1`).
  - Dispatch emails/webhooks/in-app notifications idempotently using `event_id` deduplication.
- **Boundaries & Dependencies**:
  - Asynchronous consumer only; never blocks synchronous room join or media control paths.
- **Security & Testing**:
  - Redacts sensitive links in logs; verifies idempotent handling of duplicate NATS redeliveries.
- **Extension Points**: SMTP, WebPush, SMS, organization webhook integrations.
