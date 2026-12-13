# ADR-0003: Go for Real-Time Media Infrastructure

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
The WebRTC ecosystem in Go (Pion WebRTC, LiveKit Server, LiveKit Egress) is battle-tested in production across large-scale SFU deployments, offering mature ICE/DTLS/SRTP, RTCP NACK/PLI/TWCC congestion control, and media pipeline tooling.

## Decision
Use **Go** for the Media Plane: LiveKit SFU, LiveKit Egress, and a custom Go `roomly-media-agent` sidecar/service that inspects host/LiveKit telemetry and reports capacity metrics to the Rust Scheduler.

## Alternatives Considered
- **Pure Rust SFU (`webrtc-rs` / `str0m`)**: Strong memory safety, but ecosystem maturity for full simulcast/SVC/Dynacast/Egress production parity lags Go/Pion and would force premature custom SFU maintenance.

## Consequences
- Immediate leverage of Go's mature WebRTC stack while restricting custom Go code to capacity telemetry, health/drain control, and future cascaded SFU relays.
- Clear language boundary: gRPC/HTTP telemetry + LiveKit Twirp/Webhooks between Rust Control Plane and Go Media Plane.
