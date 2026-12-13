# Roomly Technical Documentation

Welcome to the engineering documentation for **Roomly**, a distributed, low-latency, bandwidth-efficient video conferencing, online classroom, and webinar platform.

> [!IMPORTANT]
> Autonomous coding agents working in this repository **must** read [AGENTS.md](../AGENTS.md) before modifying code, schemas, or architecture.

## Documentation Map

### Product & Requirements
- [Project Vision](PROJECT_VISION.md) — Mission, target use cases, and core quality priorities.
- [Product Requirements](PRODUCT_REQUIREMENTS.md) — Personas, room modes, multi-tenancy, and feature scope.
- [Functional Requirements](FUNCTIONAL_REQUIREMENTS.md) — Explicit numbered functional requirements across control plane, media plane, chat, and storage.
- [Non-Functional Requirements](NON_FUNCTIONAL_REQUIREMENTS.md) — Latency, availability, scalability targets, security, and observability SLOs.

### Architecture & Design
- [System Architecture](SYSTEM_ARCHITECTURE.md) — Control Plane vs. Media Plane separation, topology, and failure isolation.
- [Architecture Decisions](ARCHITECTURE_DECISIONS.md) — Summary index of architectural decisions and trade-offs.
- [Technology Stack](TECHNOLOGY_STACK.md) — Rust control plane, Go media plane, React/TypeScript frontend, and infrastructure stack.
- [Microservices Architecture](MICROSERVICES.md) — Bounded contexts, service boundaries, and deployment topology.
- [Media Architecture](MEDIA_ARCHITECTURE.md) — Interactive Meeting, Large Classroom, and Webinar modes; LiveKit SFU, simulcast, SVC, dynacast, cascaded SFU, and LL-HLS trade-offs.
- [Scalability](SCALABILITY.md) — Horizontal scaling strategy toward 500 rooms and 500,000 participants through benchmarked increments.
- [Capacity Planning](CAPACITY_PLANNING.md) — Scenario-based Media Node capacity profiles, safety margins, and scheduler formulas.
- [Network Architecture](NETWORK_ARCHITECTURE.md) — Ports, ICE/STUN/TURN fallback, WebRTC media separation from HTTP gateways, and QoS.
- [Database Design](DATABASE_DESIGN.md) — PostgreSQL schema isolation, migrations, indexing, and outbox pattern.
- [Data Ownership](DATA_OWNERSHIP.md) — Service-per-schema ownership matrix and strict anti-coupling rules.
- [API Design](API_DESIGN.md) — REST/HTTPS, WebSocket, and internal gRPC contract conventions.
- [Event-Driven Architecture](EVENT_DRIVEN_ARCHITECTURE.md) — NATS JetStream subjects, outbox publishing, and idempotent consumers.
- [Security](SECURITY.md) — Defense-in-depth, Argon2id, RBAC, rate limiting, and secret management.
- [Authentication](AUTHENTICATION.md) — Short-lived JWTs, refresh token rotation, session revocation, and room-scoped media tokens.
- [Storage](STORAGE.md) — S3-compatible object storage, presigned URLs, multipart uploads, and retention policies.

### Operations, Quality & Governance
- [Deployment](DEPLOYMENT.md) — Local Docker Compose and production Kubernetes topologies.
- [Observability](OBSERVABILITY.md) — Structured tracing, OpenTelemetry, Prometheus metrics, and Loki log aggregation.
- [Testing Strategy](TESTING_STRATEGY.md) — Unit, integration, property, browser, and progressive media load tests.
- [Benchmarking](BENCHMARKING.md) — Reproducible media and signaling benchmark methodology.
- [Development Guide](DEVELOPMENT_GUIDE.md) — Local environment setup, conventions, and workflows.
- [Contributing](CONTRIBUTING.md) — Branching, Conventional Commits, code review, and documentation sync rules.
- [Roadmap](ROADMAP.md) — Sequential engineering phases and acceptance criteria.
- [Project Status](PROJECT_STATUS.md) — Live phase tracker, test runs, and blockers.
- [Changelog](CHANGELOG.md) — Documentation and platform change history.
- [Release Process](RELEASE_PROCESS.md) — Versioning, validation gates, and rollout checklist.
- [Runbook](RUNBOOK.md) — Operational procedures and emergency triage index.

### Subdirectories
- [Architecture Decision Records (`adr/`)](adr/README.md)
- [Mermaid Architecture Diagrams (`diagrams/`)](diagrams/system-context.mmd)
- [Service Specifications (`services/`)](services/identity.md)
- [Operations Guides (`operations/`)](operations/local-development.md)
