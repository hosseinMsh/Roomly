# Authentication & Token Lifecycle

## 1. Dual-Token Model (Control Plane)

1. **Access Token (JWT)**:
   - Lifetime: **15 minutes** (configurable).
   - Claims: `sub` (user_id), `sid` (session_id), `iat`, `exp`, `iss` (`roomly-identity`), `aud` (`roomly-api`).
   - Verified statelessly by API Gateway; checked against session revocation cache on sensitive actions.
2. **Refresh Token (Opaque 256-bit Random)**:
   - Lifetime: **30 days** (sliding/rotational).
   - Stored in PostgreSQL as `SHA-256(token)` under a `family_id`.
   - Every `/auth/refresh` call atomically revokes the presented token, issues a successor token in the same `family_id`, and returns a fresh JWT.
   - **Reuse Detection**: Presenting an already-used refresh token immediately invalidates the entire `family_id` session tree and logs a `REFRESH_TOKEN_REUSE_DETECTED` security audit event.

## 2. WebSocket Authentication

Browser WebSocket APIs do not support custom `Authorization` headers reliably across all clients. Roomly issues a single-use or ultra-short-lived (`60s`) signed WebSocket ticket (or short-lived JWT verified during HTTP Upgrade before switching protocols), binding the socket to `(user_id, room_id, role)` and never logging query tokens.

## 3. Room-Scoped Media Access Tokens

When a user calls `POST /api/v1/rooms/:room_id/join`:
1. `room` service checks org membership, room status (`live`), ban status, and participant role.
2. `scheduler` ensures a healthy Media Node is assigned.
3. `media-control` mints a LiveKit JWT valid for **5–10 minutes** scoped strictly to:
   - `video.room = room_id`
   - `sub = user_id`
   - `video.roomJoin = true`
   - `video.canPublish` / `video.canPublishSources` / `video.canSubscribe` derived from the user's room role (`host`/`teacher` vs `student`/`viewer`).
4. Client uses this token directly against the assigned Media Node's WebSocket signaling URL.
