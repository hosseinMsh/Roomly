# Service Specification: Media Control (`media-control`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `media_control` (`livekit_rooms`, `webhook_events`)
- **Responsibilities**:
  - Translate Room Service authorization decisions into LiveKit Server Twirp/HTTP API calls (`CreateRoom`, `DeleteRoom`, `UpdateParticipant`, `MutePublishedTrack`, `RemoveParticipant`).
  - Mint short-lived (`<= 10m`) LiveKit access JWTs scoped to `(room_id, user_id, publish_sources, can_subscribe)` and `coturn` ephemeral TURN credentials.
  - Receive and verify LiveKit signed webhooks (`room_started`, `room_finished`, `participant_joined`, `participant_left`, `egress_ended`) and emit normalized `roomly.media.*` NATS events.
- **Boundaries & Dependencies**:
  - Holds LiveKit API key/secret; never exposes LiveKit API secrets to frontend clients or other services.
- **Security & Testing**:
  - Webhook HMAC/JWT signature verification mandatory.
  - Required tests: JWT grant mapping per role (`teacher` vs `student` vs `viewer`), webhook signature rejection on tampered payloads, idempotent webhook processing.
- **Extension Points**: Cascaded SFU track-relay orchestration for >500-viewer webinars.
