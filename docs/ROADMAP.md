# Project Roadmap

| Phase | Milestone | Acceptance Criteria |
| :--- | :--- | :--- |
| **Phase 0** | Repository Discovery | Workspace and local toolchains inspected; constraints documented |
| **Phase 1** | Documentation First | Complete `docs/` tree, ADRs, Mermaid diagrams, service specs, and ops guides |
| **Phase 2** | Git & Dev Foundation | Git initialized, `.gitignore`/conventions/CI workflows/CHANGELOG/TODO/README in place, first commit |
| **Phase 3** | Infrastructure Foundation | Docker Compose, Postgres, Redis, NATS, MinIO, LiveKit, coturn, Prometheus/Grafana configs validated |
| **Phase 4** | Backend Foundation | Rust workspace compiles cleanly with `roomly-common`, `roomly-proto`, error handling, tracing, health checks |
| **Phase 5** | Identity & User Services | Argon2id registration/login, JWT + refresh rotation + reuse detection, session revocation, user profile CRUD + tests |
| **Phase 6** | Room Management | Room CRUD, lifecycle transitions, RBAC roles, hand-raise queue, invitations, join authorization tests |
| **Phase 7** | Media Integration | LiveKit integration, Media Control service, Go media-node agent, scoped LiveKit token minting, track permissions |
| **Phase 8** | Chat | WebSocket room chat, PostgreSQL monotonic persistence, reconnection replay, moderation tests |
| **Phase 9** | Capacity Management | Node registration, heartbeat metrics, profile-based scoring, drain workflow, placement unit/integration tests |
| **Phase 10** | Recording & Storage | S3 presigned upload/download, MIME/size/quota validation, recording job lifecycle, retention cleanup |
| **Phase 11** | Frontend | React/TS/Vite mobile-first app with English/Persian RTL, dashboard, pre-join, meeting room, chat, screen share |
| **Phase 12** | Testing & Optimization | Reproducible load-test suite, signaling & media benchmark execution, bottleneck fixes |
| **Phase 13** | Production Readiness | Kubernetes manifests, TLS/secrets templates, alerting rules, backups, incident runbooks, security review |
