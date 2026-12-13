# Functional Requirements

## 1. Identity, Authentication, and Users (`FR-ID`)
- `FR-ID-01`: Users can register with email, display name, and password hashed via Argon2id.
- `FR-ID-02`: Users can authenticate and receive a short-lived JWT access token and an opaque rotating refresh token.
- `FR-ID-03`: Refresh tokens are single-use; reuse of an already-rotated token revokes the entire session family.
- `FR-ID-04`: Users can list active sessions and revoke individual or all sessions.
- `FR-ID-05`: Users can update their profile (display name, avatar reference, preferred locale `en` or `fa`, timezone).

## 2. Organizations & Multi-Tenancy (`FR-ORG`)
- `FR-ORG-01`: Users can belong to one or more organizations with explicit roles (`owner`, `admin`, `member`).
- `FR-ORG-02`: Every room, file, and recording belongs to an organization tenant and enforces tenant isolation.
- `FR-ORG-03`: Organization admins can invite members and configure tenant defaults (max room duration, recording retention days).

## 3. Room Management & Permissions (`FR-ROOM`)
- `FR-ROOM-01`: Authorized users can create rooms specifying title, mode (`interactive_meeting`, `large_classroom`, `webinar`), scheduled start time, max participants, and recording policy.
- `FR-ROOM-02`: Rooms transition explicitly through states: `scheduled` -> `live` -> `ended` (or `cancelled`).
- `FR-ROOM-03`: Room participants hold contextual roles (`host`, `co_host`, `teacher`, `presenter`, `student`, `viewer`).
- `FR-ROOM-04`: Hosts/teachers can mute participants, revoke publish permissions, promote students to presenters, and remove/ban participants from a room.
- `FR-ROOM-05`: Students/viewers can submit raise-hand requests; hosts can approve or deny them, dynamically updating LiveKit track permissions.
- `FR-ROOM-06`: Room join requests validate authorization and issue short-lived, room-scoped LiveKit media tokens bound to the assigned Media Node.

## 4. Real-Time Media (`FR-MEDIA`)
- `FR-MEDIA-01`: Participants can publish and subscribe to audio, video, and screen-share tracks subject to room role permissions.
- `FR-MEDIA-02`: Clients support pre-join camera/microphone selection, level metering, and network readiness checks.
- `FR-MEDIA-03`: Media routing enables simulcast/SVC, Dynacast (pausing unsubscribed layers), and Opus DTX for audio efficiency.
- `FR-MEDIA-04`: Clients transparently reconnect after transient network drops and fall back to TURN/TLS when UDP is blocked.

## 5. Persistent Chat (`FR-CHAT`)
- `FR-CHAT-01`: Participants connect to a room-scoped WebSocket channel authenticated by short-lived token.
- `FR-CHAT-02`: Every message is persisted to PostgreSQL with a monotonically increasing per-room sequence number (`seq`) before broadcast.
- `FR-CHAT-03`: Reconnecting clients send `last_seen_seq` to recover missed messages without gaps or duplicates.
- `FR-CHAT-04`: Hosts/teachers can enable/disable room chat or delete individual messages.

## 6. Capacity Management & Scheduling (`FR-SCHED`)
- `FR-SCHED-01`: Media Nodes register with the Scheduler and periodically report live telemetry (CPU, RAM, ingress/egress Mbps, active rooms, participants, tracks, packet loss, jitter, RTT, drain state).
- `FR-SCHED-02`: The Scheduler computes remaining capacity per node using mode-specific benchmark profiles and configurable safety margins.
- `FR-SCHED-03`: New live rooms are assigned to healthy, non-draining nodes with sufficient headroom; overloaded nodes are excluded.
- `FR-SCHED-04`: Operators can place a node into `draining` state, preventing new room assignments while allowing active rooms to finish naturally.
- `FR-SCHED-05`: Every placement decision and node state transition is persisted for auditability.

## 7. Storage & Recording (`FR-STOR`)
- `FR-STOR-01`: Authorized participants can upload and download room files via S3 presigned URLs without streaming file payloads through Rust API servers.
- `FR-STOR-02`: File uploads enforce organization quotas, MIME allowlists, and maximum file size checks before presigning.
- `FR-STOR-03`: Hosts can start and stop room recordings; completed recordings are stored in S3 with metadata and retention expiration.
