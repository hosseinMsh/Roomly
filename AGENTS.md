# Roomly Engineering Governance & Agent Instructions (`AGENTS.md`)

This file defines mandatory architectural boundaries, engineering standards, security invariants, and verification rules for any human or autonomous AI agent working in the **Roomly** repository.

Read [docs/README.md](docs/README.md) and [docs/ARCHITECTURE_DECISIONS.md](docs/ARCHITECTURE_DECISIONS.md) before making structural changes.

---

## 1. Non-Negotiable Architectural Boundaries

1. **Control Plane vs. Media Plane Separation (`ADR-0001`)**:
   - **Control Plane (`backend/`, Rust)**: Authentication, users, organizations, rooms, capacity scheduling, persistent chat, S3 presigned storage, notifications, and analytics.
   - **Media Plane (`media/`, Go + LiveKit + `coturn`)**: WebRTC ICE/DTLS/SRTP packet forwarding, simulcast/SVC, Dynacast, node telemetry, and egress recording.
   - **Hard Rule**: WebRTC RTP/SRTP media traffic MUST NEVER pass through the HTTP/WebSocket API Gateway (`roomly-server`).
2. **Service-Per-Schema Data Ownership (`ADR-0005`, `docs/DATA_OWNERSHIP.md`)**:
   - PostgreSQL schemas (`identity`, `users`, `orgs`, `rooms`, `scheduler`, `media_control`, `chat`, `storage`, `notifications`, `analytics`) are strictly owned by their respective services.
   - **Hard Rule**: NEVER write cross-schema SQL `JOIN`s, cross-schema foreign keys, or direct mutations to another service's tables. Cross-service interactions MUST go through `proto/roomly/*.proto` gRPC contracts or NATS JetStream events (`ADR-0006`).
   - Keep `InMemory*Repo` and `Pg*Repo` implementations behaviorally identical whenever changing repository traits or domain invariants.
3. **Media Plane Pragmatism (`ADR-0003`, `ADR-0004`)**:
   - Do NOT write a custom WebRTC SFU from scratch unless a documented benchmark proves LiveKit cannot meet an explicit requirement.
   - Do NOT assume adding LiveKit nodes increases the single-room participant limit; open-source LiveKit places one room on one SFU node. Single-room scale above one node's NIC/CPU profile requires the documented Cascaded SFU or hybrid delivery path.
4. **ADR Governance**:
   - Never silently change a major architectural decision (database engine, messaging bus, SFU, storage mechanism, auth model). Update or supersede the relevant ADR in `docs/adr/`, update affected service specs/diagrams, and record the change in `CHANGELOG.md`.

---

## 2. Domain & Security Invariants

1. **Identity & Tokens (`roomly-identity`, `roomly-common`)**:
   - Hash passwords exclusively with **Argon2id** (`hash_password` / `verify_password`).
   - Store only **SHA-256 hashes** of refresh tokens and room invitations—never raw tokens.
   - Preserve single-use refresh token rotation with **family-wide revocation on reuse** (`REFRESH_TOKEN_REUSE_DETECTED`).
   - Access JWTs (`<= 15m`) and LiveKit join tokens (`<= 10m`) must have bounded lifetimes; LiveKit tokens must remain scoped to `(room_id, user_id)` and role grants.
   - Never log passwords, `Authorization` headers, refresh tokens, JWTs, LiveKit secrets, or presigned S3 query signatures.
   - Never commit `.env` or real credentials; update `.env.example` or `infra/k8s/base/secrets-template.yaml` with placeholders only.
2. **Capacity Scheduler (`roomly-scheduler`)**:
   - Never enforce a hardcoded universal `max_participants_per_node` limit across all room types.
   - Placement MUST evaluate live node telemetry (`cpu_utilization_pct`, `network_egress_bps`, `memory_used_bytes`, `packet_loss_pct`, `jitter_ms`, heartbeat freshness), `CapacityProfile` per `RoomMode`, and `SCHEDULER_SAFETY_MARGIN`.
   - Never place rooms on `draining`, `degraded`, `unhealthy`, or stale-heartbeat nodes.
   - Never auto-migrate active live rooms across Media Nodes unless explicit state/media migration is implemented and tested.
3. **Persistent Chat (`roomly-chat`)**:
   - Never rely solely on Redis Pub/Sub for message durability.
   - Persist every message with an atomic monotonic per-room `seq` **before** publishing to NATS JetStream / WebSocket subscribers.
   - Preserve room-level isolation and `after_seq` reconnection replay.
4. **Object Storage (`roomly-storage`)**:
   - Never proxy/buffer uploaded file binaries or recordings through Rust HTTP servers.
   - Enforce MIME allowlist, size limits, filename sanitization, and organization storage quotas before issuing AWS SigV4 presigned URLs.

---

## 3. Language-Specific Code Quality Rules

### General
- All source code, identifiers, comments, logs, API payloads, and documentation MUST be in **English**.
- Avoid duplicated business logic—extract shared helpers/traits cleanly.
- Keep functions focused with shallow nesting and early returns; avoid speculative abstractions.
- Maintain existing comments/docstrings unless the underlying behavior changes.

### Rust (`backend/`)
- Every crate MUST keep `#![forbid(unsafe_code)]`.
- Production request/service paths MUST return structured `AppError` (`AppResult<T>`)—**never** use `.unwrap()` or `.expect()` outside `#[cfg(test)]` or `tests/`.
- All database schema updates MUST be added as forward-only SQL migrations in `backend/migrations/`.
- Mandatory checks before committing any Rust change:
  ```bash
  cd backend
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  ```

### Go (`media/`)
- Restrict custom Go code to Media Node telemetry (`roomly-media-agent`), health/drain endpoints, and justified media-plane bridges.
- Use structured JSON logging (`log/slog`) and graceful shutdown (`SIGINT`/`SIGTERM`).
- Mandatory checks on Go-equipped hosts:
  ```bash
  cd media
  test -z "$(gofmt -l .)"
  go vet ./...
  go test -race ./...
  ```

### Frontend (`frontend/`)
- Preserve responsive mobile-first design (`100dvh` meeting layout, `aspect-ratio: 16/9` media tiles, `>= 44px` touch targets).
- Use CSS logical properties (`margin-inline`, `padding-inline`, `inset-inline-start`) so **English (`ltr`)** and **Persian (`fa`, `rtl`)** work seamlessly.
- Follow accessibility and Modern Web Guidance standards: semantic `<button>` / `<form>` / `<label for>`, native `<dialog>` with `showModal()`, `:user-invalid` validation, `KeyboardEvent.isComposing` guard on chat `Enter` submit, and visible `:focus-visible` outlines.
- Mandatory checks before committing any frontend change:
  ```bash
  cd frontend
  pnpm typecheck
  pnpm lint
  pnpm test
  pnpm build
  ```

---

## 4. Honesty, Benchmarking & Operational Constraints for Agents

1. **Zero Fabricated Claims**:
   - NEVER claim a test, Docker build, migration, or benchmark passed unless you executed it *after your final edit* and observed passing output.
   - If a tool is missing on the host (e.g., `docker`, `go`, `psql`, `livekit-server`), explicitly state that the check was skipped due to host tooling absence and rely on CI/target hosts for runtime verification.
   - NEVER claim the platform meets the long-term `500 rooms / 1,000 per room / 500,000 concurrent` target until progressive load tests with real media traffic prove it.
   - NEVER conflate synthetic signaling benchmarks (`benchmarks/signaling_load.py`) with real WebRTC RTP media benchmarks (`benchmarks/media_load.sh`).
2. **Git & Project Tracking Discipline**:
   - Work incrementally: inspect -> small focused edit -> format -> lint -> test -> update docs -> commit.
   - Use Conventional Commits matching `.gitmessage` (e.g. `feat(room): ...`, `fix(scheduler): ...`, `docs(architecture): ...`).
   - Update `TODO.md`, `CHANGELOG.md`, and `docs/PROJECT_STATUS.md` after meaningful milestones.
   - NEVER force-push, rewrite existing commit history, push to remote repositories, spend money, or expose private services without explicit user approval.
3. **Full Verification Command**:
   Run `./scripts/verify-all.sh` before wrapping up any multi-component task.
