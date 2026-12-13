# ADR-0004: LiveKit Evaluation & Scaling Model

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
Roomly requires audio/video conferencing, screen sharing, simulcast/SVC, Dynacast, dynamic participant permissions, recording/egress, and scaling toward 500 concurrent rooms and up to 1,000 participants per room.

## Decision
Adopt **LiveKit Server + LiveKit Egress** as the initial SFU and recording engine rather than building a custom Pion SFU from scratch. Pair LiveKit with our own Rust **Capacity-Aware Scheduler** and Go **Media Node Agent**.

## Architectural Evaluation & Limits
1. **What LiveKit Provides Out of the Box**:
   - Simulcast + VP9/AV1 SVC + Dynacast (pauses unsubscribed layers).
   - Dynamic runtime track permission updates (`UpdateParticipant` API) ideal for Mode B Large Classrooms (raise hand -> approve speak).
   - Official React SDK (`livekit-client`, `@livekit/components-react`) and Egress recording to S3.
2. **Where LiveKit Does NOT Automatically Solve Our Requirements**:
   - **Single-Room Multi-Node Fan-Out**: Standard open-source LiveKit Redis routing assigns **one room to one SFU node**. Adding more nodes scales *concurrent rooms*, not a single 1,000-viewer room on modest NICs.
   - **Scenario-Aware Capacity Scheduling**: Built-in node selection relies on basic load averages rather than Roomly's scenario profiles (`interactive_meeting` vs `webinar`), packet-loss thresholds, and explicit allocation audit trails.

## Mitigation Plan
- Roomly's `scheduler` explicitly selects the target Media Node using live telemetry and benchmark profiles, passing the assigned node URL to clients and `media-control`.
- When benchmarks identify the single-node egress ceiling (e.g., ~400–600 viewers on a 1 Gbps–2.5 Gbps node), Stage 3 introduces a **Go Cascaded SFU Relay** (or optional LL-HLS egress tier for passive viewers) without changing the Control Plane APIs.
