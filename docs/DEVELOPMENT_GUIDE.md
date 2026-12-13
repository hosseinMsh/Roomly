# Development Guide

## 1. Prerequisites

- **Rust**: stable toolchain (`rustc`, `cargo`, `rustfmt`, `clippy`)
- **Protobuf Compiler**: `protoc`
- **Node.js**: v22+ and `pnpm`
- **Go**: Go 1.23+ (for `services/media-agent` and media tools)
- **Container Runtime**: Docker + Docker Compose v2 (for PostgreSQL, Redis, NATS, MinIO, LiveKit, coturn)

> [!NOTE]
> Check `docs/PROJECT_STATUS.md` and `docs/operations/local-development.md` for host-specific tool availability and fallback test modes when Docker or Go are not present on a developer workstation.

## 2. Repository Layout

```text
Roomly/
├── docs/               # Architecture, ADRs, diagrams, service specs, runbooks
├── proto/              # Shared gRPC / Protobuf contracts
├── backend/            # Rust Cargo workspace (control-plane crates & services)
├── media/              # Go Media Node telemetry agent & media utilities
├── frontend/           # React + TypeScript + Vite web client (LTR & RTL)
├── infra/              # Docker Compose, Kubernetes manifests, Prometheus/Grafana/Loki
├── benchmarks/         # Reproducible signaling and media load-test harnesses
└── scripts/            # Developer setup, lint, test, and migration scripts
```

## 3. Standard Developer Loop

1. Copy `.env.example` to `.env` (never commit `.env`).
2. Start local infrastructure: `docker compose -f infra/docker/docker-compose.yml up -d`.
3. Run database migrations & Rust checks:
   ```bash
   cd backend
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. Run Go checks:
   ```bash
   cd media
   gofmt -l .
   go vet ./...
   go test -race ./...
   ```
5. Run Frontend checks:
   ```bash
   cd frontend
   pnpm typecheck
   pnpm lint
   pnpm test
   ```
