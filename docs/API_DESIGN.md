# API Design

## 1. Public API Conventions (REST / HTTPS)

- **Base Path**: `/api/v1`
- **Content-Type**: `application/json; charset=utf-8`
- **Authentication**: `Authorization: Bearer <access_jwt>`
- **Correlation**: Every response includes `X-Request-Id` and W3C `traceparent` when tracing is active.
- **Pagination**: Cursor or bounded limit/offset (`?limit=50&cursor=...`, max `limit=100`).
- **Standard Error Envelope**:

```json
{
  "error": {
    "code": "ROOM_ACCESS_DENIED",
    "message": "You do not have permission to publish video in this webinar.",
    "request_id": "019412ab-...",
    "details": {}
  }
}
```

## 2. Core Public Endpoints

### Identity & User
- `POST /api/v1/auth/register` — Register user & create initial credential.
- `POST /api/v1/auth/login` — Authenticate and receive access JWT + refresh token.
- `POST /api/v1/auth/refresh` — Rotate refresh token and issue new access JWT.
- `POST /api/v1/auth/logout` — Revoke current session.
- `GET /api/v1/auth/sessions` — List active sessions for current user.
- `DELETE /api/v1/auth/sessions/:session_id` — Revoke specific session.
- `GET /api/v1/users/me` / `PATCH /api/v1/users/me` — Read/update user profile & `locale` (`en`/`fa`).

### Organizations
- `POST /api/v1/organizations` — Create organization.
- `GET /api/v1/organizations` — List user's organizations.
- `GET /api/v1/organizations/:org_id/members` — List members.
- `POST /api/v1/organizations/:org_id/members` — Add/invite member.

### Rooms & Media Access
- `POST /api/v1/organizations/:org_id/rooms` — Create room (`interactive_meeting | large_classroom | webinar`).
- `GET /api/v1/organizations/:org_id/rooms` — List organization rooms.
- `GET /api/v1/rooms/:room_id` — Get room details.
- `POST /api/v1/rooms/:room_id/start` — Transition `scheduled -> live` (triggers Scheduler node allocation + LiveKit provisioning).
- `POST /api/v1/rooms/:room_id/end` — Transition `live -> ended`.
- `POST /api/v1/rooms/:room_id/join` — Authorize caller, mint short-lived LiveKit token + TURN credentials + media node URL.
- `POST /api/v1/rooms/:room_id/hand-raise` — Submit or lower hand-raise request.
- `POST /api/v1/rooms/:room_id/participants/:user_id/role` — Update participant role / publish grants (Host/Teacher only).
- `POST /api/v1/rooms/:room_id/participants/:user_id/kick` — Remove participant from room.

### Chat, Files, Recording & Capacity
- `GET /api/v1/rooms/:room_id/messages?after_seq=0&limit=50` — Fetch persistent chat history.
- `WS /ws/v1/rooms/:room_id/chat?token=...` — Real-time room chat WebSocket (send/receive/ack/replay).
- `POST /api/v1/rooms/:room_id/files/presign-upload` — Validate file metadata and return S3 presigned PUT URL.
- `GET /api/v1/rooms/:room_id/files` — List room files.
- `GET /api/v1/rooms/:room_id/files/:file_id/download` — Return S3 presigned GET URL.
- `POST /api/v1/rooms/:room_id/recordings/start` & `POST /api/v1/rooms/:room_id/recordings/stop` — Recording controls.
- `GET /api/v1/admin/scheduler/nodes` & `POST /api/v1/admin/scheduler/nodes/:node_id/drain` — Capacity & drain admin APIs.

## 3. Internal gRPC Contracts (`proto/roomly/*.proto`)
- `identity.v1.IdentityService`
- `room.v1.RoomService`
- `scheduler.v1.SchedulerService`
- `media_control.v1.MediaControlService`
- `chat.v1.ChatService`
- `storage.v1.StorageService`
