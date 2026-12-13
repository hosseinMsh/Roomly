# Database Design

## 1. Schema-Per-Service Isolation in PostgreSQL

All control-plane persistent state resides in PostgreSQL 16, logically partitioned by schema so each service owns its tables and migrations cleanly:

| Schema | Owning Service | Core Tables |
| :--- | :--- | :--- |
| `identity` | Identity Service | `credentials`, `refresh_tokens`, `sessions`, `audit_logs` |
| `users` | User Service | `profiles` |
| `orgs` | Organization Service | `organizations`, `memberships`, `invitations` |
| `rooms` | Room Service | `rooms`, `room_participants`, `room_invitations`, `hand_raises` |
| `scheduler` | Scheduler Service | `media_nodes`, `capacity_profiles`, `node_heartbeats`, `allocation_decisions` |
| `chat` | Chat Service | `room_sequences`, `messages`, `message_deletions` |
| `storage` | Storage Service | `files`, `multipart_uploads`, `recordings` |
| `notifications` | Notification Service | `notifications`, `delivery_attempts` |
| `analytics` | Analytics Service | `room_metrics_snapshots`, `attendance_records` |
| `outbox` (or per-schema `*_outbox`) | Each emitting service | `outbox_events` (`id`, `aggregate_type`, `aggregate_id`, `event_type`, `payload`, `published_at`) |

## 2. Key Schema Design Details

### `identity.refresh_tokens`
- Stores **SHA-256 hash** of the refresh token (never raw token).
- Tracks `family_id`, `parent_token_id`, `revoked_at`, `replaced_by_id`, `expires_at`.
- Reuse detection: if a request presents a token where `revoked_at IS NOT NULL` or `replaced_by_id IS NOT NULL`, the entire `family_id` is immediately revoked and an audit event is recorded.

### `chat.messages`
- Composite uniqueness on `(room_id, seq)` where `seq` is atomically incremented via `chat.room_sequences` (`UPDATE ... SET last_seq = last_seq + 1 RETURNING last_seq`).
- Guarantees gap-free per-room ordering and deterministic reconnection catch-up (`WHERE room_id = $1 AND seq > $2 ORDER BY seq ASC LIMIT $3`).

### `rooms.rooms`
- `id` (UUIDv7), `org_id` (UUID), `host_user_id` (UUID), `slug` (unique per org), `title`, `mode` (`interactive_meeting | large_classroom | webinar`), `status` (`scheduled | live | ended | cancelled`), `assigned_node_id` (nullable), `max_participants`, `chat_enabled`, `recording_enabled`, `scheduled_start_at`, `started_at`, `ended_at`, `created_at`.

## 3. Migration Strategy

- All schema changes are managed through ordered SQL migration files (`backend/migrations/0001_*.sql`).
- Migrations are forward-only in production, backward-compatible during rolling upgrades (expand-and-contract).
- Executed automatically in local dev / CI and via dedicated migration job before deployment rollout in production.
