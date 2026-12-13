# Changelog

All notable changes to Roomly are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

### Added
- `roomly-room` crate implementing room lifecycle state machine, contextual roles, mode-based media grants, hand-raise queue/promotion, bans, and limited-use invitations.
- `roomly-identity` crate implementing Argon2id registration/login, rotating refresh tokens with reuse family revocation, session management, user profiles (`en`/`fa`), and multi-tenant organization RBAC (with PostgreSQL and in-memory repositories).
- gRPC Protobuf contracts (`proto/roomly/*.proto`) and `roomly-proto` crate compiled via `protox` + `tonic-build`.
- PostgreSQL initial migration (`backend/migrations/0001_initial_schema.sql`) covering isolated schemas and transactional outbox.
- `roomly-common` crate with `AppError`, `AppConfig`, Argon2id password hashing, HS256 JWT issuance/verification, rate limiting, tracing, and Prometheus metrics registry.
- Local infrastructure foundation (`infra/docker/docker-compose.yml`) for PostgreSQL 16, Redis 7, NATS JetStream, MinIO, LiveKit, `coturn`, Prometheus, Grafana, and Loki.
- Isolated PostgreSQL schema initialization (`infra/docker/postgres-init.sql`) and observability alert rules (`infra/observability/alerts.yml`).
- Complete initial `docs/` architecture documentation, product/functional/non-functional requirements, capacity planning, security, ADRs (`0001`–`0007`), 6 Mermaid architecture diagrams, 12 service specifications, and 6 operational runbooks.
- Repository foundation: `.gitignore`, `.gitattributes`, `.editorconfig`, `.gitmessage`, `README.md`, `CONTRIBUTING.md`, `TODO.md`, `.env.example`, and CI validation workflows.
