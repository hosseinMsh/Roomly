# Non-Functional Requirements

## 1. Latency & Media Quality SLOs

| Metric | Target | Measurement Scope |
| :--- | :--- | :--- |
| Audio glass-to-glass latency (same region) | < 150 ms p95 | WebRTC client-to-client via SFU |
| Video glass-to-glass latency (interactive) | < 250 ms p95 | Interactive Meeting & Classroom |
| Audio packet loss tolerance | < 1% steady state; intelligible up to 5% via FEC/PLC | RTP stats / SFU telemetry |
| Control-plane REST API latency | < 50 ms p95 (excluding Argon2id login) | API Gateway Prometheus histograms |
| WebSocket chat delivery latency | < 100 ms p95 | Message submit to peer delivery |
| Room join time (token + ICE connect) | < 2.0 s p95 | Client join click to first audio packet |

## 2. Availability & Resilience
- **Control Plane Availability Target**: 99.9% uptime via stateless horizontally scaled service replicas behind load balancers.
- **No Single Point of Failure (Production)**: PostgreSQL primary/standby HA, Redis Sentinel/Cluster, 3-node NATS JetStream cluster, multi-AZ S3 storage, and `>= 2` Media Nodes per region.
- **Graceful Shutdown**: All Rust and Go services handle `SIGTERM`, stop accepting new work, drain in-flight requests/WebSockets within a bounded timeout, and flush telemetry before exit.
- **Failure Isolation**: A Media Node crash affects only rooms pinned to that node; control plane, chat history, and other Media Nodes remain operational.

## 3. Scalability Targets (To Be Verified Incrementally)
- **Target Envelope**: 500 concurrent rooms, up to 1,000 participants per room, up to 500,000 concurrent platform participants.
- **Incremental Validation Gates**:
  1. Single-node media benchmarks: 10, 50, 100, 250, 500 participants.
  2. Multi-room node packing: 10, 50, 100 concurrent rooms across multiple Media Nodes.
  3. Large-room topology: 500–1,000 participants via cascaded SFU or hybrid delivery.
  4. Platform scale-out: linear capacity expansion by adding commodity Media Nodes.

## 4. Security & Privacy
- **Password Hashing**: Argon2id (`m >= 19 MiB`, `t >= 2`, `p >= 1`, calibrated per host).
- **Transport Security**: TLS 1.3 for HTTPS/WSS, DTLS-SRTP for WebRTC media, mTLS or private mesh encryption for internal gRPC in production.
- **Token Hygiene**: Access tokens `<= 15 min` TTL; media join tokens `<= 10 min` TTL and scoped to a single `room_id` and `participant_id`.
- **Rate Limiting**: Per-IP and per-account rate limits on auth endpoints, room joins, chat messages, and presigned upload requests.
- **Auditability**: Security-sensitive actions (login failures, token reuse detection, role changes, bans, recording toggles) emit immutable audit records.

## 5. Observability & Maintainability
- **Structured Logging**: JSON logs with `trace_id`, `span_id`, `service`, `room_id`, and `org_id`; zero secrets/tokens logged.
- **Distributed Tracing**: W3C `traceparent` propagation across HTTP, WebSocket handshake, gRPC, and NATS JetStream headers.
- **Metrics**: Prometheus `/metrics` endpoint on every Rust and Go service.
- **Code Quality**: Zero warnings in `cargo clippy -- -D warnings`, `go vet`, and `tsc --noEmit`.
