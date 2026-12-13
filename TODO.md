# Roomly Implementation TODO Tracker

Every task has a concrete completion condition. Never mark an item done until implemented and verified.

## Phase 0–2: Discovery, Docs & Git Foundation
- [x] Inspect workspace and available host tools. (Verified: `rustc 1.99.1`, `protoc`, `node v26.10.0`, `pnpm 11.10.0`, `git 2.54.0`.)
- [x] Author complete `docs/` tree (`README.md`, architecture docs, ADRs 0001–0007, 6 Mermaid diagrams, 12 service specs, 6 ops runbooks).
- [x] Initialize Git repository with `.gitignore`, `.gitattributes`, `.editorconfig`, `.gitmessage`, `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `.env.example`, and CI workflow.

## Phase 3: Infrastructure Foundation
- [x] Create `infra/docker/docker-compose.yml` for Postgres, Redis, NATS JetStream, MinIO, LiveKit, coturn, Prometheus, Grafana, Loki.
- [x] Add LiveKit, coturn, Prometheus, Grafana, and NATS configuration files and validate syntax (`scripts/validate-infra.py`).

## Phase 4: Backend Foundation (Rust)
- [x] Create `proto/roomly/*.proto` gRPC contracts.
- [x] Create Rust workspace (`backend/Cargo.toml`) with `roomly-common` and `roomly-proto` (pure-Rust `protox` + `tonic-build`).
- [x] Implement structured errors, config loader, tracing setup, auth/JWT/Argon2id primitives, and PostgreSQL migrations (`backend/migrations/0001_initial_schema.sql`).
- [x] Pass `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test`.

## Phase 5: Identity, User & Organization Services
- [x] Implement Argon2id registration, login, short-lived JWT issuance, refresh token rotation with reuse revocation, and session management.
- [x] Implement user profiles (`en`/`fa` locale) and multi-tenant organization memberships.
- [x] Pass unit & security integration tests for auth, reuse detection, and tenant isolation.

## Phase 6: Room Management
- [x] Implement room creation (`interactive_meeting`, `large_classroom`, `webinar`), lifecycle transitions, roles, invitations, and hand-raise workflow.
- [x] Pass room lifecycle & RBAC tests.

## Phase 7: Media Integration
- [x] Implement `media-control` service (LiveKit Twirp/API client, room-scoped LiveKit JWT minting, role-to-grant mapping, webhook verification, TURN ephemeral credentials).
- [x] Implement Go `media/` (`roomly-media-agent`) collecting node CPU/RAM/NIC + LiveKit telemetry and exposing health/drain endpoints (static code & unit tests written; Go runtime execution deferred on host without `go` binary).

## Phase 8: Persistent Chat
- [x] Implement monotonic `seq` room chat persistence, NATS JetStream fan-out adapter, WebSocket endpoint, reconnection replay (`after_seq`), and moderation.
- [x] Pass ordering, isolation, and replay tests.

## Phase 9: Capacity Management & Scheduler
- [x] Implement benchmark profile capacity calculation, safety margins, node registration/heartbeat, drain workflow, and allocation audit logging.
- [x] Pass placement, overload rejection, drain, and stale-heartbeat tests.

## Phase 10: Storage & Recording
- [x] Implement S3 presigned PUT/GET, MIME/size/quota validation, multipart metadata, and recording job lifecycle + retention policy.
- [x] Pass storage validation and recording state tests.

## Phase 11: Frontend Application
- [x] Build React + TypeScript + Vite responsive mobile-first app with English LTR & Persian RTL (`fa`) support.
- [x] Build Auth, Org/Room Dashboard, Pre-Join Device Check, Meeting/Classroom/Webinar Room UI (LiveKit SDK), Participant Moderation, Persistent Chat, File Sharing, and Screen Share.
- [x] Pass `tsc --noEmit`, `eslint`, `vitest`, and production `vite build`.

## Phase 12–13: Benchmarking, Load Testing & Production Readiness
- [x] Build reproducible signaling & media load-testing tools under `benchmarks/` and record local signaling benchmark (`benchmarks/results/2026-12-13-signaling-local.md`).
- [x] Create Kubernetes manifests (`infra/k8s/base/`), Prometheus alert rules, backup script (`scripts/backup-postgres.sh`), and `scripts/verify-all.sh`.
- [x] Verify full Docker Compose `--profile app` stack (`postgres`, `redis`, `nats`, `minio`, `livekit`, `coturn`, `roomly-server`, `media-agent`, `frontend`) and Go `go test -race ./...` inside container.
- [ ] Run progressive real-media RTP benchmarks (`10`..`1000` participants) with `benchmarks/media_load.sh` (`livekit-cli`).
