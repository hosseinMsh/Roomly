# Product Requirements Document (PRD)

## 1. User Personas

| Persona | Primary Needs | Key Capabilities |
| :--- | :--- | :--- |
| **Organization Admin** | Manage institution/company tenants, users, quotas, and audit logs | Organization settings, member invitations, role assignment, usage reports |
| **Teacher / Host** | Run stable classes or meetings with full classroom discipline | Create/schedule rooms, mute/unmute participants, approve raise-hand requests, share screen/files, start/stop recordings |
| **Presenter / Co-Host** | Co-teach or present slides/screen | Publish audio/video/screen, moderate chat, manage Q&A |
| **Student / Participant** | Join quickly on desktop or mobile, even over constrained networks | Pre-join device check, view active speakers, raise hand, persistent chat, download shared files |
| **Webinar Viewer** | Watch large sessions smoothly without consuming heavy bandwidth | Receive adaptive streams, participate in moderated chat/Q&A |
| **Platform Operator** | Monitor cluster health, drain nodes safely, investigate incidents | Media node capacity dashboards, node draining, Prometheus/Grafana alerts, structured logs |

## 2. Core Media Modes

Roomly provides three first-class room modes:

### Mode A — Interactive Meeting
- **Behavior**: All authorized participants can publish camera, microphone, and screen share, and subscribe to peer tracks.
- **Typical Scale**: 2–50 participants (up to 100 depending on active camera count and benchmark profile).
- **Bandwidth Strategy**: Dynacast pauses unsubscribed simulcast layers; active speaker prioritization promotes high-layer video only for visible tiles.

### Mode B — Large Classroom
- **Behavior**: Teacher(s) and co-hosts publish audio/video/screen; students join with receive-only media permissions by default and can raise their hand to request temporary publishing rights.
- **Typical Scale**: 20–300 participants.
- **Bandwidth Strategy**: Audio-first prioritization; teacher screen share uses high-clarity / low-framerate encoding for slides; student video stays off unless promoted.

### Mode C — Webinar
- **Behavior**: 1–5 presenters broadcast to a large audience of viewers. Viewers interact via persistent chat and moderated hand-raise / Q&A.
- **Typical Scale**: 100–1,000+ participants per room.
- **Bandwidth Strategy**: Selective subscription, single-SFU fan-out up to node egress limits, cascaded SFU distribution for multi-node rooms, and optional LL-HLS fallback evaluation for ultra-large view-only tiers.

## 3. Core Product Capabilities

1. **Identity & Multi-Tenant Organizations**: Registration, login, refresh token rotation, session revocation, user profiles, organization workspaces, and RBAC.
2. **Room Lifecycle & Scheduling**: Instant and scheduled rooms, waiting room / lobby option, password or invite-link protection, room expiration, and host-controlled termination.
3. **Real-Time Media**: Audio (Opus + DTX), Video (VP8/VP9/H.264 simulcast & SVC), Screen sharing, TURN fallback for restrictive NATs/firewalls, and automatic reconnection.
4. **Persistent Chat**: Room-scoped real-time messaging over WebSocket with PostgreSQL persistence, sequence ordering, reconnection catch-up, and host moderation.
5. **File Sharing & Recordings**: Direct-to-S3 presigned uploads/downloads for classroom handouts and automated room recording stored with configurable retention.
6. **Localization & Accessibility**: English default UI with full architectural support for Persian (`fa`) RTL layout, responsive mobile-first design, and keyboard accessibility.
