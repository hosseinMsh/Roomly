# Project Vision

## 1. Overview

**Roomly** is a distributed real-time communication platform engineered for online classrooms, team video conferences, and large-scale interactive webinars. Inspired by platforms such as Skyroom and Google Meet, Roomly separates control-plane orchestration (Rust) from real-time WebRTC media routing (Go / LiveKit) so that each plane can scale horizontally with predictable, measurable capacity.

## 2. Core Problem Statement

Real-time video platforms routinely fail in three ways:

1. **Tight coupling between signaling/business logic and media routing**, causing API spikes or database locks to degrade audio/video packets.
2. **Opaque server capacity**, where teams rely on arbitrary participant caps ("100 users per box") instead of measuring CPU, NIC egress, jitter, and packet loss per media scenario.
3. **Wasteful bandwidth and poor classroom controls**, where 200 silent students receive full-resolution video streams or lack structured permission escalation (raise hand, teacher mute, breakout/presenter promotion).

Roomly solves these by enforcing strict plane separation, scenario-driven capacity profiles, selective track subscription (`Dynacast` + simulcast/SVC), and deterministic room-level access control.

## 3. Target Use Cases

- **Online Classrooms**: Teachers and teaching assistants manage structured classes with audio/video, screen sharing, persistent chat, classroom file distribution, attendance logs, and raise-hand speaker promotion.
- **Interactive Video Conferences**: Peer-oriented multi-presenter meetings with low-latency audio/video, screen sharing, and dynamic grid layouts.
- **Large Webinars**: One-to-many broadcasts supporting up to 1,000 participants per room (and scalable across multi-node topologies) with moderated Q&A, chat, and optional recording.
- **Multi-Tenant Organizations**: Universities, training institutes, and enterprises operating isolated organizations with their own quotas, rooms, recordings, and administrative roles.

## 4. Long-Term Scalability Targets (Engineering Goals, Not Assumed Capacities)

| Dimension | Long-Term Target | Verification Requirement |
| :--- | :--- | :--- |
| Concurrent Rooms | 500 concurrent active rooms | Progressive multi-room load tests |
| Room Size | Up to 1,000 participants per room | Real media SFU + cascaded fan-out benchmarks |
| Platform Concurrency | Up to 500,000 concurrent participants | Distributed multi-cluster media & signaling benchmarks |

> [!IMPORTANT]
> These figures are **engineering targets**. Roomly will never claim any capacity milestone until reproducible load tests carrying real RTP/WebRTC media streams verify that latency, packet loss, CPU, and RAM stay within SLO bounds.

## 5. Priority Hierarchy

When trade-offs arise, Roomly prioritizes in the following strict order:

1. **Audio and video quality** (audio continuity always takes precedence over video resolution).
2. **Low end-to-end latency** (sub-250 ms glass-to-glass interactive media target).
3. **Low bandwidth consumption** (simulcast, SVC, Dynacast, adaptive bitrate, audio DTX).
4. **High availability** (stateless control-plane replicas, graceful media node draining, no single point of failure in production).
5. **Horizontal scalability** (adding commodity Media Nodes expands capacity predictably).
6. **Efficient CPU and RAM utilization** (Rust control plane + Go SFU without GC/runtime bloat).
7. **Security and isolation** (Argon2id, short-lived JWTs, room-scoped media grants, tenant isolation).
8. **Operational simplicity** (clear metrics, single-command local dev, reproducible deployments).
