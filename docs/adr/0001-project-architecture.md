# ADR-0001: Project Architecture & Plane Separation

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
Roomly must handle bursty application workflows (logins, chat, room permissions, file metadata) alongside latency-sensitive real-time RTP/SRTP audio and video streams scaling toward hundreds of rooms and thousands of concurrent viewers.

## Decision
Separate the platform into two distinct planes:
1. **Control Plane**: Domain-bounded services (`identity`, `user`, `organization`, `room`, `scheduler`, `chat`, `notification`, `media-control`, `storage`, `analytics`) with schema-per-service data isolation.
2. **Media Plane**: Dedicated Media Nodes (`media-sfu`, `recording`, `coturn`) handling WebRTC signaling/RTP directly with clients.

## Alternatives Considered
- **Monolithic App + Embedded WebRTC**: Simpler initially, but causes GC/HTTP/DB spikes to introduce audio/video jitter and prevents independent scaling of Media Nodes.
- **Full Mesh P2P WebRTC**: Impossible beyond ~4–6 participants due to client uplink explosion.

## Consequences
- Media Nodes scale horizontally based on NIC/CPU capacity without touching Control Plane state.
- Control Plane restarts or deployments do not drop established WebRTC peer connections.
- Requires explicit capacity scheduling (`scheduler`) and room-scoped media tokens (`media-control`).
