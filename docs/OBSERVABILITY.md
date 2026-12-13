# Observability

## 1. Three Pillars

### Structured Logging
- Every Rust service uses `tracing` + `tracing-subscriber` outputting JSON logs (`timestamp`, `level`, `service`, `trace_id`, `span_id`, `request_id`, `room_id`, `org_id`, `message`).
- Go media agents use structured JSON logging (`slog` / `zap`) with matching correlation keys.
- Shipped via Promtail/Vector to Loki in production.

### Metrics (Prometheus + Grafana)
- Every service exposes `/metrics` in Prometheus text format:
  - **Gateway / Control Plane**: `http_requests_total`, `http_request_duration_seconds`, `grpc_server_handling_seconds`, `auth_failures_total`, `db_pool_connections_active`.
  - **Chat**: `chat_ws_connections_active`, `chat_messages_persisted_total`, `chat_replay_requests_total`.
  - **Scheduler & Media Nodes**: `media_node_cpu_pct`, `media_node_egress_bps`, `media_node_active_rooms`, `media_node_active_participants`, `media_node_packet_loss_pct`, `media_node_jitter_ms`, `scheduler_allocations_total`, `scheduler_rejections_total`.

### Distributed Tracing (OpenTelemetry)
- W3C `traceparent` headers propagate from API Gateway -> gRPC domain services -> NATS JetStream messages -> Media Control calls.
- Configurable OTLP exporter (`OTEL_EXPORTER_OTLP_ENDPOINT`) enabled when collector is running, zero overhead no-op when disabled locally.

## 2. Health & Readiness Endpoints
- `GET /healthz` — Liveness probe (process event loop responsive).
- `GET /readyz` — Readiness probe (verifies PostgreSQL, Redis, and NATS connectivity; returns `503` during graceful shutdown drain).
