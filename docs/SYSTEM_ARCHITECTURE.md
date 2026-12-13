# System Architecture

## 1. High-Level Architectural Split

Roomly enforces a strict separation between two architectural planes:

1. **Control Plane (Rust)**: Handles authentication, organizations, user profiles, room lifecycle, scheduling/capacity placement, persistent chat, file metadata/presigning, notifications, and analytics.
2. **Media Plane (Go / LiveKit + TURN)**: Handles ICE negotiation, DTLS-SRTP termination, RTP packet forwarding (SFU), simulcast/Dynacast layer switching, cascaded room relays, and egress recording workers.

**Golden Rule**: WebRTC RTP/SRTP media traffic **never** traverses the HTTP API Gateway or Rust control-plane services. Clients receive a room-scoped media token and connect directly to the assigned Media Node (or TURN relay) over UDP/TCP-TLS.

## 2. Plane Interaction Overview

```text
Clients (Web / Mobile)
  │
  ├── HTTPS / WSS ────────► API Gateway (Rust / Axum)
  │                           ├── gRPC ──► Domain Services (Identity, Org, Room, Scheduler, Chat, Storage, Media-Control)
  │                           ├── SQL  ──► PostgreSQL (schema-per-service)
  │                           └── Pub  ──► NATS JetStream (domain & chat events)
  │
  └── WebRTC (ICE/DTLS/SRTP) ► Media Plane (LiveKit SFU + Go Media Node Agent + coturn)
                                 ▲
                                 └── Control / Telemetry (LiveKit Twirp/gRPC + Node Agent gRPC) ──► Media-Control & Scheduler
```

## 3. Core Architectural Invariants

1. **Service-Per-Schema Ownership**: Each domain service owns its PostgreSQL schema. Cross-service reads or mutations happen strictly via gRPC contracts or NATS JetStream events—never direct SQL joins across schemas.
2. **No Active Room Migration by Default**: An active live room stays pinned to its assigned Media Node until ended. Node draining stops new allocations without disrupting ongoing classes.
3. **Durable Chat + Ephemeral Presence**: Chat messages are written transactionally to PostgreSQL (`chat.messages`) before WebSocket fan-out via NATS JetStream; Redis stores ephemeral presence, rate-limit counters, and connection hints.
4. **Outbox Pattern for Events**: Critical state transitions (room created, participant promoted, recording completed) write an outbox row in the same database transaction as domain state, ensuring at-least-once delivery to NATS JetStream.
5. **Direct-to-Object-Storage Media & Files**: File uploads, downloads, and recordings stream directly between clients/egress workers and S3-compatible storage using short-lived presigned URLs.

## 4. Failure Isolation & Graceful Degradation

| Component Failure | Blast Radius | Mitigation |
| :--- | :--- | :--- |
| Single API Gateway instance | Zero dropped rooms; active WebSockets reconnect | Stateless replicas behind L7 load balancer |
| Single Media Node | Only rooms hosted on that node | Heartbeat timeout marks node unhealthy; clients/hosts re-join to trigger fresh room placement on a healthy node |
| Chat / Notification outage | Media continues uninterrupted | Media Plane has zero runtime dependency on Chat or Notification services |
| Redis transient failure | Rate limiting falls back / presence rebuilds | Core auth & chat persistence remain backed by PostgreSQL |
| Recording worker failure | Live class continues uninterrupted | Recording state transitions to `failed` and alerts operators; media room remains live |

## 5. Related Diagrams
- [System Context (`diagrams/system-context.mmd`)](diagrams/system-context.mmd)
- [Container Architecture (`diagrams/container-architecture.mmd`)](diagrams/container-architecture.mmd)
- [Service Communication (`diagrams/service-communication.mmd`)](diagrams/service-communication.mmd)
- [Media Flow (`diagrams/media-flow.mmd`)](diagrams/media-flow.mmd)
- [Room Lifecycle (`diagrams/room-lifecycle.mmd`)](diagrams/room-lifecycle.mmd)
- [Deployment Architecture (`diagrams/deployment-architecture.mmd`)](diagrams/deployment-architecture.mmd)
