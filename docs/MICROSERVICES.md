# Microservices Architecture

## 1. Bounded Contexts

Roomly decomposes the platform into 12 cohesive responsibilities across Control Plane (Rust) and Media Plane (Go):

| Service | Plane | Owns Schema / State | Primary Responsibility |
| :--- | :--- | :--- | :--- |
| `identity` | Control | `identity` | Credentials, Argon2id verification, JWT access tokens, refresh token rotation, session revocation, security audit log |
| `user` | Control | `users` | User profiles, display names, avatars, locale (`en`/`fa`) and preferences |
| `organization` | Control | `orgs` | Multi-tenant organizations, memberships, org-level quotas and policies |
| `room` | Control | `rooms` | Room CRUD, lifecycle transitions, participant roles, hand-raise queue, invitations, join authorization |
| `scheduler` | Control | `scheduler` | Media Node registry, live capacity calculation, benchmark profiles, placement decisions, node draining |
| `media-control` | Control | `media_control` | Bridge to LiveKit Server APIs: room provisioning, scoped LiveKit JWT minting, participant track permission updates, webhook ingestion |
| `chat` | Control | `chat` | Room-scoped WebSocket messaging, monotonic per-room message persistence, reconnection replay, moderation |
| `notification` | Control | `notifications` | Async delivery of invites, room reminders, speaker approvals, recording-ready alerts |
| `storage` | Control | `storage` | Presigned S3 URLs, multipart upload orchestration, file metadata, quotas, retention |
| `analytics` | Control | `analytics` | Attendance duration, QoE aggregations, room telemetry summaries |
| `media-sfu` | Media (Go) | LiveKit + Redis | Real-time WebRTC SFU packet routing + `roomly-media-agent` node capacity exporter |
| `recording` | Media (Go) | Egress workers | LiveKit Egress workers rendering composite/track recordings directly to S3 |

## 2. Deployment Granularity: Modular Workspace -> Independent Services

In Rust, all control-plane services live inside a unified Cargo workspace (`backend/`) with strict crate boundaries (`crates/roomly-*` and `services/*`):

- **Strict Isolation**: Each domain crate defines its own domain entities, repository traits, migrations (`identity_*`, `rooms_*`, etc.), and gRPC server/client definitions. No service imports another service's database models or queries another service's schema.
- **Flexible Deployment**:
  - **Local / Edge Dev**: Services can run via individual binaries or a composed gateway binary (`roomly-server`) for fast iteration while still communicating over explicit service interfaces / in-process gRPC channels.
  - **Production**: Each critical service (`gateway`, `identity`, `room`, `scheduler`, `chat`, `media-control`, `storage`, `worker`) compiles to a dedicated lightweight binary and scales horizontally on its own CPU/memory profile.

## 3. Inter-Service Communication Rules

1. **Synchronous (Internal)**: gRPC over HTTP/2 (`tonic`) with deadlines, propagated `traceparent`, and explicit typed errors.
2. **Asynchronous (Events)**: NATS JetStream subjects (`roomly.room.*`, `roomly.chat.*`, `roomly.media.*`, `roomly.recording.*`) backed by durable streams and idempotent consumers.
3. **Public Edge**: API Gateway (`axum`) exposes REST/HTTPS (`/api/v1/...`) and WebSocket (`/ws/v1/...`), translating external JWTs into internal verified caller context.
