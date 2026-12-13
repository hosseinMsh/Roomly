# Changelog

All notable changes to Roomly are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

### Added
- Docker Compose full-stack signaling benchmark result (`benchmarks/results/2026-12-13-signaling-docker.md`) and `--skip-node-register` / `--media-api-url` flags in `benchmarks/signaling_load.py`.
- Root `AGENTS.md` (and `agent.md` pointer) defining architectural boundaries, database ownership rules, security invariants, Rust/Go/Frontend quality gates, and anti-hallucination rules for autonomous agents.
- Root `.dockerignore`, `frontend/nginx.conf`, and `--profile app` containerized stack (`roomly-server`, `media-agent`, `frontend`) in `infra/docker/docker-compose.yml`.
- Reproducible control-plane signaling load harness (`benchmarks/signaling_load.py`), real-media `livekit-cli` script (`benchmarks/media_load.sh`), and initial local signaling benchmark report (`benchmarks/results/2026-12-13-signaling-local.md`).
- Production Kubernetes manifests (`infra/k8s/base/`), PostgreSQL backup script (`scripts/backup-postgres.sh`), and repository verification script (`scripts/verify-all.sh`).
- Responsive mobile-first React + TypeScript + Vite frontend (`frontend/`) with LiveKit WebRTC SDK, pre-join device check, participant moderation, hand-raise controls, persistent WebSocket chat, direct-to-S3 file sharing, and English LTR / Persian (`fa`) RTL localization.
- `roomly-server` unified HTTP/WebSocket API Gateway (`axum`) and Tonic internal gRPC server with graceful shutdown, `/healthz`, `/readyz`, `/metrics`, and end-to-end integration tests.
- `roomly-scheduler` capacity-aware Media Node placement engine with scenario profiles, safety margins, node draining, and allocation audit logging.
- `roomly-media-control` LiveKit Twirp HTTP client, room-scoped LiveKit JWT minting, ephemeral `coturn` TURN credentials, and webhook signature verification.
- `roomly-chat` persistent monotonic-sequence room messaging, NATS JetStream / local broadcast bus, WebSocket fan-out, and `after_seq` reconnection replay.
- `roomly-storage` AWS SigV4 S3 presigned PUT/GET URL generation, MIME/size/quota enforcement, and recording lifecycle with retention expiration.
- Go `media/` (`roomly-media-agent`) collecting host CPU/RAM/NIC and media telemetry with `/healthz`, `/metrics`, and `/drain` endpoints.
- `roomly-room` crate implementing room lifecycle state machine, contextual roles, mode-based media grants, hand-raise queue/promotion, bans, and limited-use invitations.
- `roomly-identity` crate implementing Argon2id registration/login, rotating refresh tokens with reuse family revocation, session management, user profiles (`en`/`fa`), and multi-tenant organization RBAC (with PostgreSQL and in-memory repositories).
- gRPC Protobuf contracts (`proto/roomly/*.proto`) and `roomly-proto` crate compiled via `protox` + `tonic-build`.
- PostgreSQL initial migration (`backend/migrations/0001_initial_schema.sql`) covering isolated schemas and transactional outbox.
- `roomly-common` crate with `AppError`, `AppConfig`, Argon2id password hashing, HS256 JWT issuance/verification, rate limiting, tracing, and Prometheus metrics registry.
- Local infrastructure foundation (`infra/docker/docker-compose.yml`) for PostgreSQL 16, Redis 7, NATS JetStream, MinIO, LiveKit, `coturn`, Prometheus, Grafana, and Loki.
- Isolated PostgreSQL schema initialization (`infra/docker/postgres-init.sql`) and observability alert rules (`infra/observability/alerts.yml`).
- Complete initial `docs/` architecture documentation, product/functional/non-functional requirements, capacity planning, security, ADRs (`0001`–`0007`), 6 Mermaid architecture diagrams, 12 service specifications, and 6 operational runbooks.
- Repository foundation: `.gitignore`, `.gitattributes`, `.editorconfig`, `.gitmessage`, `README.md`, `CONTRIBUTING.md`, `TODO.md`, `.env.example`, and CI validation workflows.

### Fixed
- Updated `infra/docker/docker-compose.yml` to use `minio/minio:latest` (replacing uncached mirror tag) and scoped `roomly-server` dev auto-node registration (`media-local-1`) to in-memory mode (`pg_pool.is_none()`) so PostgreSQL runs use live `roomly-media-agent` heartbeats.
- Updated `backend/Dockerfile` to `rust:bookworm` + `curl`, `frontend/Dockerfile` to copy `pnpm-workspace.yaml` and Nginx config, MinIO healthcheck to `curl -fsS http://localhost:9000/minio/health/live`, removed scratch-incompatible `livekit` shell healthcheck, and remapped Prometheus to host port `9091` to avoid colliding with `roomly-server` gRPC (`9090`).
- Eliminated UUIDv7 timestamp-prefix collision in default organization slug generation under concurrent registration.
- Scoped registration rate-limit buckets by client IP rather than a single global counter.
