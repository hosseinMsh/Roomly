# Technology Stack

## 1. Control Plane (Rust)

| Layer | Choice | Purpose |
| :--- | :--- | :--- |
| Language & Runtime | Rust (stable) + `tokio` | Predictable performance, memory safety, low CPU/RAM overhead |
| HTTP / WebSocket | `axum` + `tower` + `tower-http` | Public REST API gateway, WebSocket chat/signaling endpoint, middleware |
| Internal RPC | `tonic` + `prost` (gRPC / Protobuf) | Strongly typed synchronous service-to-service contracts |
| Serialization | `serde`, `serde_json` | JSON payloads, configuration, structured events |
| Persistence | `sqlx` (PostgreSQL) + migrations | Compile-time/runtime checked SQL queries and versioned migrations |
| Ephemeral Store | `redis` | Rate limiting, short-lived cache, presence hints |
| Event Bus | `async-nats` (NATS JetStream) | Durable async event streaming and room chat fan-out |
| Security | `argon2`, `jsonwebtoken`, `uuid`, `rand` | Password hashing, JWT signing/verification, cryptographic tokens |
| Observability | `tracing`, `tracing-subscriber`, `opentelemetry`, `metrics` / `prometheus` | Structured JSON logs, distributed traces, Prometheus metrics |

## 2. Media Plane (Go + WebRTC Infrastructure)

| Component | Choice | Purpose |
| :--- | :--- | :--- |
| SFU Engine | LiveKit Server (Go / Pion WebRTC) | Production-grade WebRTC SFU with simulcast, SVC, Dynacast, and webhook/Twirp APIs |
| Media Node Telemetry Agent | Custom Go service (`roomly-media-agent`) | Collects host CPU/RAM/NIC metrics + LiveKit room/track/QoE stats and reports capacity to Rust Scheduler |
| Recording / Egress | LiveKit Egress + Go integration | Composite room and track recording to S3-compatible storage |
| NAT Traversal | `coturn` (STUN/TURN) | UDP/TCP/TLS relay fallback for restrictive corporate/mobile NATs |

## 3. Frontend (TypeScript + React)

| Layer | Choice | Purpose |
| :--- | :--- | :--- |
| Framework | React 19 + TypeScript + Vite | Fast responsive SPA with strict type safety |
| Media Client | `livekit-client` + `@livekit/components-react` | WebRTC connection, adaptive stream, dynacast, device management |
| Styling & Layout | CSS design tokens + responsive mobile-first layout + logical CSS properties (`margin-inline`, `dir="rtl"`) | Seamless English LTR and Persian RTL support |
| i18n | Lightweight typed i18n dictionary (`en`, `fa`) | Instant locale switching with RTL directionality |
| Testing | Vitest + Testing Library + Playwright (browser integration) | Unit, component, and end-to-end verification |

## 4. Infrastructure & Observability

| Component | Local Dev | Production Target |
| :--- | :--- | :--- |
| Relational DB | PostgreSQL 16 (Docker) | Managed PostgreSQL / CloudNativePG HA |
| Cache / Rate Limits | Redis 7 | Redis Sentinel / Cluster |
| Event Streaming | NATS 2.10 (JetStream enabled) | 3-node NATS JetStream cluster |
| Object Storage | MinIO (S3-compatible) | AWS S3 / Ceph RGW / S3-compatible |
| Metrics & Dashboards | Prometheus + Grafana | Prometheus Operator / VictoriaMetrics + Grafana |
| Logs & Traces | Loki + OpenTelemetry Collector / Tempo (optional profile) | Loki + Tempo / OTel Collector |
| Orchestration | Docker Compose | Kubernetes (Control Plane Deployment + Media Node DaemonSet/NodePool) |
