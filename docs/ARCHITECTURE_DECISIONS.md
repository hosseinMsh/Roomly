# Architecture Decisions Summary

This document summarizes the key architectural decisions made for Roomly. Full rationale, alternatives considered, and trade-offs are maintained in [Architecture Decision Records (`adr/`)](adr/README.md).

| ADR | Title | Decision | Status |
| :--- | :--- | :--- | :--- |
| [ADR-0001](adr/0001-project-architecture.md) | Project Architecture | Strict separation of Control Plane and Media Plane; modular domain services with schema-per-service isolation | Accepted |
| [ADR-0002](adr/0002-rust-backend.md) | Rust Backend | Use Rust (`tokio`, `axum`, `tonic`, `sqlx`) for control-plane services for predictable tail latency, memory safety, and low footprint | Accepted |
| [ADR-0003](adr/0003-go-media-plane.md) | Go Media Plane | Use Go for Media Node telemetry agent, LiveKit integration, and custom media/egress bridges | Accepted |
| [ADR-0004](adr/0004-livekit-evaluation.md) | LiveKit Evaluation | Adopt LiveKit SFU + Egress for core WebRTC routing rather than writing a custom Pion SFU from scratch; pair with custom Go node telemetry and cascaded fan-out planning | Accepted |
| [ADR-0005](adr/0005-database-strategy.md) | Database Strategy | PostgreSQL as primary system of record with schema isolation per service; Redis strictly for ephemeral state (rate limits, presence, caching) | Accepted |
| [ADR-0006](adr/0006-event-messaging.md) | Event Messaging | Use gRPC (Tonic) for synchronous internal RPC and NATS JetStream for durable asynchronous domain events and chat distribution | Accepted |
| [ADR-0007](adr/0007-object-storage.md) | Object Storage | S3-compatible object storage (MinIO locally, S3/Ceph/R2 in prod) accessed via presigned URLs and multipart uploads | Accepted |

## Governance Rule

Major architectural decisions must never be changed silently in code. Any change to transport protocols, storage engines, media SFU choice, or service boundaries requires:
1. Updating or superseding the corresponding ADR under `docs/adr/`.
2. Updating affected service documents and Mermaid diagrams.
3. Recording the change in `CHANGELOG.md`.
